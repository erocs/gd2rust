use super::*;

// ── scope: variable removed after pop ────────────────────────────────────

#[test]
fn test_builder_variable_not_visible_after_pop_scope() {
    let mut b = TypeEnvBuilder::new();
    b.push_scope();
    b.insert_local("temp".to_string(), InferredType::Float);
    b.pop_scope();
    let env = b.build();
    assert!(env.lookup("temp").is_none(), "temp was in a popped scope and must not be visible");
}

// ── scope: inner shadows outer ───────────────────────────────────────────

#[test]
fn test_builder_inner_scope_shadows_outer() {
    let mut b = TypeEnvBuilder::new();
    b.insert_local("x".to_string(), InferredType::Int);
    b.push_scope();
    b.insert_local("x".to_string(), InferredType::Float);
    let env = b.build();
    // The inner binding (Float) must shadow the outer one (Int).
    assert_eq!(env.lookup("x"), Some(&InferredType::Float));
}

// ── scope: outer still visible from inner ────────────────────────────────

#[test]
fn test_builder_outer_variable_visible_in_inner_scope() {
    let mut b = TypeEnvBuilder::new();
    b.insert_local("outer_var".to_string(), InferredType::Bool);
    b.push_scope();
    let env = b.build();
    assert_eq!(env.lookup("outer_var"), Some(&InferredType::Bool));
}

// ── pop on empty stack panics ────────────────────────────────────────────

#[test]
#[should_panic]
fn test_builder_pop_scope_on_empty_stack_panics() {
    let mut b = TypeEnvBuilder::new();
    b.pop_scope(); // no matching push — must panic
}
