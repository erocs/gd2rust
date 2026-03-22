use super::*;
use crate::ast::StmtKind;

// ── narrowing_tests.rs — Phase 11 ────────────────────────────────────────────
//
// Verifies flow-sensitive type narrowing in the TypeInferrer:
//   - `if x is SomeType:` binds x to Class("SomeType") inside then-body
//   - `if x != null:` on an Optional field unwraps to the inner class in then-body
//   - `if x == null:` → x is narrowed in the else-body
//   - `if x is not SomeType:` → x is narrowed in the else-body
//   - narrowing does not persist after the if block ends
//   - nested narrowing applies both conditions simultaneously
//   - a not-null check on a non-nullable type is harmless (no error, no crash)
//
// Before Phase 11, `annotate_if_stmt` pushes no shadow bindings, so Name
// expressions inside if-then bodies resolve to the outer type only.
// These tests fail until `narrow_types_from_condition()` is wired in.
// ─────────────────────────────────────────────────────────────────────────────

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Find the first `IfStmt` in a function's body (panics if absent).
fn first_if<'a>(func: &'a crate::ast::Func) -> &'a crate::ast::IfStmt {
    func.body.iter()
        .find_map(|s| if let StmtKind::If(i) = &s.kind { Some(i) } else { None })
        .expect("expected IfStmt in func body")
}

/// Find the first `VarDecl` directly in a statement list (non-recursive).
fn first_var_decl(stmts: &[crate::ast::Stmt]) -> &crate::ast::VarDecl {
    stmts.iter()
        .find_map(|s| if let StmtKind::VarDecl(v) = &s.kind { Some(v) } else { None })
        .expect("expected VarDecl in statement list")
}

// ── is-narrowing: no error ────────────────────────────────────────────────────

#[test]
fn test_is_narrowing_produces_no_error() {
    // `if x is Node:` where x: Object must not produce type errors.
    let result = infer_str(
        "extends Node\nfunc f(x: Object) -> void:\n    if x is Node:\n        pass\n"
    );
    assert!(
        no_errors(&result),
        "is-narrowing must not produce errors: {:?}", result.diagnostics
    );
}

// ── is-narrowing: Name expr gets narrowed type in then-body ───────────────────

#[test]
fn test_is_narrowing_name_expr_narrowed_in_then_body() {
    // Inside `if x is Node:`, the Name expression `x` must infer as
    // Class("Node"), not as the outer type Object.
    let result = infer_str(
        "extends Node\nfunc f(x: Object) -> void:\n    if x is Node:\n        var y = x\n"
    );
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    let if_stmt = first_if(func);
    let vd = first_var_decl(&if_stmt.then_body);
    let init = vd.initializer.as_ref().expect("expected initializer on var y");
    assert_eq!(
        init.inferred_type,
        Some(InferredType::Class("Node".to_string())),
        "x inside `if x is Node:` must be narrowed to Class(\"Node\"); got {:?}",
        init.inferred_type
    );
}

// ── is-narrowing: VarDecl itself gets narrowed type ───────────────────────────

#[test]
fn test_is_narrowing_var_decl_type_is_narrowed() {
    // The `var y = x` VarDecl inside the then-body must have
    // `inferred_type = Class("Node")`.
    let result = infer_str(
        "extends Node\nfunc f(x: Object) -> void:\n    if x is Node:\n        var y = x\n"
    );
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    let if_stmt = first_if(func);
    let vd = first_var_decl(&if_stmt.then_body);
    assert_eq!(
        vd.inferred_type,
        Some(InferredType::Class("Node".to_string())),
        "var y = x inside `if x is Node:` must infer as Class(\"Node\"); got {:?}",
        vd.inferred_type
    );
}

// ── != null narrowing: no error ────────────────────────────────────────────────

#[test]
fn test_not_null_narrowing_no_error() {
    // `if target != null:` on an Optional-typed field must not produce errors.
    // (Requires Phase 11 optional inference so that `var target: Node = null`
    // produces Optional(Class("Node")) before narrowing fires.)
    let result = infer_str(
        "extends Node\nvar target: Node = null\nfunc f() -> void:\n    if target != null:\n        pass\n"
    );
    assert!(
        no_errors(&result),
        "!= null narrowing must not produce errors: {:?}", result.diagnostics
    );
}

// ── != null narrowing: Optional unwrapped in then-body ────────────────────────

#[test]
fn test_not_null_narrowing_unwraps_optional_in_then_body() {
    // Inside `if target != null:` where `var target: Node = null` (Optional),
    // the reference to `target` must resolve to Class("Node"), not Optional.
    let result = infer_str(
        "extends Node\nvar target: Node = null\nfunc f() -> void:\n    if target != null:\n        var t = target\n"
    );
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    let if_stmt = first_if(func);
    let vd = first_var_decl(&if_stmt.then_body);
    let init = vd.initializer.as_ref().expect("expected initializer");
    assert_eq!(
        init.inferred_type,
        Some(InferredType::Class("Node".to_string())),
        "target inside `if target != null:` must be unwrapped to Class(\"Node\"); got {:?}",
        init.inferred_type
    );
}

// ── == null: else-branch narrowing ────────────────────────────────────────────

#[test]
fn test_eq_null_else_branch_is_narrowed() {
    // `if target == null: pass; else: var t = target` — the else-body must
    // see `target` as Class("Node"), not Optional.
    let result = infer_str(
        "extends Node\nvar target: Node = null\nfunc f() -> void:\n    if target == null:\n        pass\n    else:\n        var t = target\n"
    );
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    let if_stmt = first_if(func);
    let else_body = if_stmt.else_body.as_ref().expect("expected else-body");
    let vd = first_var_decl(else_body);
    let init = vd.initializer.as_ref().expect("expected initializer");
    assert_eq!(
        init.inferred_type,
        Some(InferredType::Class("Node".to_string())),
        "target in else-branch of `if target == null:` must be Class(\"Node\"); got {:?}",
        init.inferred_type
    );
}

// ── is not: else-branch narrowing ────────────────────────────────────────────

#[test]
fn test_is_not_narrows_else_branch() {
    // `if x is not Node: pass; else: var y = x` — the else-body must see
    // `x` as Class("Node").
    let result = infer_str(
        "extends Node\nfunc f(x: Object) -> void:\n    if x is not Node:\n        pass\n    else:\n        var y = x\n"
    );
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    let if_stmt = first_if(func);
    let else_body = if_stmt.else_body.as_ref().expect("expected else-body");
    let vd = first_var_decl(else_body);
    let init = vd.initializer.as_ref().expect("expected initializer");
    assert_eq!(
        init.inferred_type,
        Some(InferredType::Class("Node".to_string())),
        "x in else-branch of `if x is not Node:` must be Class(\"Node\"); got {:?}",
        init.inferred_type
    );
}

// ── Narrowing does not leak outside if block ──────────────────────────────────

#[test]
fn test_narrowing_does_not_persist_after_if_block() {
    // After `if x is Node: pass`, a `var z = x` at the same level as the if
    // must resolve `x` to its outer type (Object / Class("Object")), not
    // to the narrowed Class("Node").
    let result = infer_str(
        "extends Node\nfunc f(x: Object) -> void:\n    if x is Node:\n        pass\n    var z = x\n"
    );
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    // The VarDecl at the top level of the function body is *after* the IfStmt
    let vd = first_var_decl(&func.body);
    let init = vd.initializer.as_ref().expect("expected initializer");
    assert_ne!(
        init.inferred_type,
        Some(InferredType::Class("Node".to_string())),
        "narrowing must not persist after the if block ends; x should be Object, got {:?}",
        init.inferred_type
    );
}

// ── Nested is-narrowing ───────────────────────────────────────────────────────

#[test]
fn test_nested_is_narrowing_no_error() {
    // Two nested `if x is A: if y is B:` — both shadows must stack without
    // producing errors.
    let result = infer_str(
        "extends Node\nfunc f(x: Object, y: Object) -> void:\n    if x is Node:\n        if y is Resource:\n            var a = x\n            var b = y\n"
    );
    assert!(
        no_errors(&result),
        "nested is-narrowing must not produce errors: {:?}", result.diagnostics
    );
}

// ── Not-null check on a non-nullable type is harmless ─────────────────────────

#[test]
fn test_not_null_on_non_nullable_is_harmless() {
    // `if n != null:` where n: int — no crash, no error.
    let result = infer_str(
        "extends Node\nfunc f(n: int) -> void:\n    if n != null:\n        pass\n"
    );
    assert!(
        no_errors(&result),
        "!= null on a non-nullable type must not produce errors: {:?}", result.diagnostics
    );
}
