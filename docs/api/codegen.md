# API: Code Generator (`codegen`)

Traverses a fully-annotated `ast::File` and emits target-language source text. Delegates
all type name translation to `TypeMap` and all built-in call translation to `ApiMap`. Does
not consult the `ClassRegistry` — all structural decisions are already encoded on the AST.

---

## `GeneratedSource`

The output of one code generation run for a single class file.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedSource {
    /// The class name this source file implements.
    pub class_name: String,
    /// The generated source text. Not yet formatted.
    /// May contain the sentinel `__GdClass` if the GDScript file has no `class_name`
    /// declaration. The pipeline replaces this sentinel with a PascalCase name derived
    /// from the source file stem before writing to disk.
    pub source: String,
    /// Imports/`use` statements collected during generation.
    /// Deduplicated and prepended to `source` before writing.
    pub imports: Vec<String>,
    /// Names of other user-defined classes this class references.
    /// The emitter uses this to add inter-crate dependencies to the build file.
    /// e.g. if Player has a field of type Enemy, this contains ["Enemy"].
    /// Empty for classes that only reference built-in Godot types.
    pub crate_deps: Vec<String>,
}

impl GeneratedSource {
    /// Return the full source with imports prepended, ready to write to disk.
    pub fn into_full_source(self) -> String;
}
```

---

## `CodegenError`

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum CodegenError {
    /// A node has inferred_type = None (inferrer did not run or was skipped).
    UnannotatedNode {
        description: String,
        span: Span,
    },
    /// An expression produced output that is syntactically invalid in the target.
    /// Should not occur in normal use — indicates a codegen bug.
    InvalidOutput {
        description: String,
        span: Span,
    },
    /// A valid GDScript construct has no implementation in the current backend yet.
    /// Emits a `// TODO: <description>` comment at the relevant site so the rest of
    /// the file remains syntactically valid. Non-fatal — `is_fatal()` returns false.
    UnsupportedConstruct {
        description: String,
        span: Span,
    },
}

impl CodegenError {
    pub fn into_diagnostic(self) -> Diagnostic;

    /// True for errors that make the generated source unusable (UnannotatedNode,
    /// InvalidOutput). False for UnsupportedConstruct, which produces a TODO comment
    /// but leaves the file otherwise valid.
    ///
    /// The pipeline uses this to decide whether to gate `emit()`:
    ///   errors.iter().any(|e| e.is_fatal())
    pub fn is_fatal(&self) -> bool;
}
```

---

## `generate()`

```rust
/// Generate target-language source for a single annotated class file.
///
/// Always returns a GeneratedSource. Errors are collected in the Vec alongside it,
/// following the same recovery pattern as lex() and parse(). Callers check
/// `errors.iter().any(|e| e.is_fatal())` to determine whether the output is usable.
///
/// `file`           — fully-annotated output of `infer()`; all inferred_* fields must
///                    be Some(_). Missing annotations produce UnannotatedNode errors.
/// `type_env`       — TypeEnv from the same infer() call
/// `type_map`       — backend TypeMap implementation
/// `api_map`        — backend ApiMap implementation
/// `transpile_names`— set of user class names being transpiled in this run.
///                    Used to populate crate_deps: only classes in this set are
///                    recorded as inter-crate dependencies.
///
/// The source is not yet formatted — pipe through rustfmt / dotnet format before writing.
pub fn generate(
    file: &ast::File,
    type_env: &TypeEnv,
    type_map: &dyn TypeMap,
    api_map: &dyn ApiMap,
    transpile_names: &HashSet<String>,
) -> (GeneratedSource, Vec<CodegenError>);
```

### Contract

- Always returns a `GeneratedSource`; errors are in the `Vec`, never swallowed
- Fatal errors (`UnannotatedNode`, `InvalidOutput`) mean the source is not usable —
  the pipeline gates `emit()` using `errors.iter().any(|e| e.is_fatal())`
- `UnsupportedConstruct` is non-fatal — a `// TODO` comment is emitted at the site
  and generation continues; the rest of the file is valid
- `Func.is_virtual` is read directly from the AST — `ClassRegistry` is not consulted
- `Func.is_coroutine` is read directly from the AST — coroutine functions receive
  `#[coroutine]` in Rust
- Virtual methods are emitted in `#[godot_api] impl <virtual_trait> for <ClassName>`
- Non-virtual exported methods are emitted in the `#[godot_api] impl <ClassName>` block
- Private methods (name starts with `_`, not virtual) are emitted as plain `fn`
- `init()` is **always** emitted, even when no fields require custom initialisation
- All type names come from `type_map.map_type()`
- Return type annotations are omitted when `type_map.map_void()` returns `None`
- Bare `Name` call expressions are first offered to `api_map.map_free_call()`;
  `Attribute(receiver, method)` calls are offered to `api_map.map_method_call()`;
  if both return `None` the call is emitted unchanged
- **Property getter/setter codegen**: when `receiver.prop` is read and the receiver
  is an `@export`-declared Godot class field (inferred as `Optional(Class(T))`), the
  generated code unwraps the option: `self.field.clone().unwrap().get_prop()`.
  When `.prop` is assigned, `api_map.map_property_setter()` is consulted first; if
  `None` is returned, the write is emitted as `receiver.set_prop(val as f32)`
- **Class field vs inherited property**: assignments to `self.field` where `field` is
  declared on the current class emit `self.field = …`; assignments to inherited Godot
  node properties emit `self.base_mut().set_{prop}(…)`
- **Local variable scope**: codegen tracks in-scope names (function parameters and
  `var` declarations in the function body). A local name that shadows a class field is
  emitted as a plain Rust local variable, not `self.field`
- **Auto-import of non-prelude Godot classes**: when a type not in `godot::prelude::*`
  is referenced (e.g. `DisplayServer`), a `use godot::classes::…` import is collected
  into `GeneratedSource.imports`
- **Godot float constants**: `PI` → `std::f64::consts::PI`, `TAU` →
  `std::f64::consts::TAU`, `INF` → `f64::INFINITY`, `NAN` → `f64::NAN`
- **Godot class enum constants**: `ClassName.CONSTANT_NAME` is emitted as the
  snake_cased singleton call pattern; an `UnsupportedConstruct` TODO is emitted if the
  mapping is unknown
- **Optional Gd\<T\> auto-unwrap**: when a method is called on a receiver inferred as
  `Optional(Class(T))` the receiver is emitted as `self.field.clone().unwrap()`
- `GeneratedSource.crate_deps` contains only class names present in `transpile_names`;
  user classes not being transpiled are excluded. Populated from class-scope field
  types including `Optional(Class(T))` fields.

---

## Design Notes

### `TypeEnv` role in `generate()`

`TypeEnv` is accepted by `generate()` to maintain a consistent interface with the rest of the
pipeline. In phase 1, codegen reads all type information it needs directly from the AST's
`inferred_type` fields (populated by `infer()`). The `type_env` parameter is currently unused
by the codegen implementation but is kept in the signature for forward compatibility (e.g. future
phases may use it for local variable scoping or overload resolution).

### `class_name` fallback when `class_name` declaration is absent

A GDScript file may `extends` a base class without declaring a `class_name`. In this case
the codegen emits the sentinel string `__GdClass` wherever the class name would appear
(struct declaration, impl blocks). The pipeline detects this sentinel and replaces it
with a PascalCase name derived from the source file stem using `stem_to_pascal_case()`
before the source is passed to `emit()`.

### `static func` emission

A `static func` in GDScript maps to an associated function (no `self` parameter) in the Rust
impl block. It receives the same `#[func]` attribute as non-virtual instance methods. Example:

```gdscript
static func create() -> Node:
    return Node.new()
```

Emits:

```rust
#[func]
pub fn create() -> Gd<Node> { ... }
```

### `crate_deps` scope

`crate_deps` is populated from class-scope field types (i.e. `var` declarations at class
level), including fields inferred as `Optional(Class(T))` (i.e. `@export` fields of Godot
class type). Method parameter and return types are not scanned.

---

## Example Usage in Tests

```rust
fn full_pipeline(source: &str) -> GeneratedSource {
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    let infer_result = infer(file, &registry);
    assert!(!infer_result.diagnostics.iter().any(|d| d.is_error()));
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &HashSet::new(), // no user classes in transpile set for these tests
    );
    assert!(!errors.iter().any(|e| e.is_fatal()), "fatal codegen errors: {:?}", errors);
    src
}

/// Parse without running the type inferrer — all inferred_type slots remain None.
fn parse_only(source: &str) -> ast::File {
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    file
}

#[test]
fn test_codegen_struct_emitted() {
    let src = full_pipeline("class_name Player\nextends CharacterBody2D\n");
    assert!(src.source.contains("pub struct Player"));
    assert!(src.source.contains("Base<CharacterBody2D>"));
}

#[test]
fn test_codegen_export_field() {
    let src = full_pipeline("extends Node\n@export var speed: float = 200.0\n");
    assert!(src.source.contains("#[export]"));
    assert!(src.source.contains("speed: f64"));
}

#[test]
fn test_codegen_virtual_method_in_trait_impl() {
    let src = full_pipeline(
        "extends Node2D\nfunc _ready():\n    pass\n"
    );
    assert!(src.source.contains("impl INode2D for"));
    assert!(src.source.contains("fn ready("));
    // must NOT appear in the regular godot_api impl
    assert!(!src.source.contains("#[func]\n    pub fn ready"));
}

#[test]
fn test_codegen_public_method_in_api_impl() {
    let src = full_pipeline(
        "extends Node\nfunc take_damage(amount: int) -> void:\n    pass\n"
    );
    assert!(src.source.contains("#[func]"));
    assert!(src.source.contains("pub fn take_damage"));
    assert!(src.source.contains("amount: i64"));
}

#[test]
fn test_codegen_signal_declaration() {
    let src = full_pipeline(
        "extends Node\nsignal health_changed(old_val: int, new_val: int)\n"
    );
    assert!(src.source.contains("#[signal]"));
    assert!(src.source.contains("fn health_changed"));
    assert!(src.source.contains("old_val: i64"));
}

#[test]
fn test_codegen_print_uses_free_call_map() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    print(\"hello\")\n"
    );
    assert!(src.source.contains("godot_print!"));
    assert!(!src.source.contains("print(\"hello\")"));
}

#[test]
fn test_codegen_coroutine_function_decorated() {
    let src = full_pipeline(
        "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n"
    );
    assert!(src.source.contains("#[coroutine]"));
}

#[test]
fn test_codegen_non_coroutine_not_decorated() {
    let src = full_pipeline(
        "extends Node\nfunc regular():\n    pass\n"
    );
    assert!(!src.source.contains("#[coroutine]"));
}

#[test]
fn test_codegen_void_return_omits_arrow() {
    // Rust void functions should not emit `-> ()` or `-> void`
    let src = full_pipeline(
        "extends Node\nfunc do_thing() -> void:\n    pass\n"
    );
    assert!(!src.source.contains("->"));
}

#[test]
fn test_codegen_imports_deduplicated() {
    // Two print calls should not produce duplicate imports
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    print(\"a\")\n    print(\"b\")\n"
    );
    let import_count = src.imports.iter()
        .filter(|i| i.contains("godot"))
        .count();
    // godot::prelude::* should appear exactly once
    assert!(import_count <= 1);
}

#[test]
fn test_codegen_fatal_error_on_unannotated_node() {
    // Manually construct an AST with missing inferred_type (don't run infer())
    let file = parse_only("extends Node\nvar x: int\n");
    let type_env = TypeEnvBuilder::new().build();
    let (_, errors) = generate(
        &file,
        &type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &HashSet::new(),
    );
    assert!(errors.iter().any(|e| e.is_fatal()));
    assert!(matches!(errors[0], CodegenError::UnannotatedNode { .. }));
}

#[test]
fn test_codegen_unsupported_construct_is_non_fatal() {
    // UnsupportedConstruct errors must not be fatal — generation continues
    // and the source contains a TODO comment.
    // (Exact trigger is phase-dependent; this documents the contract.)
    // When a construct is unsupported, is_fatal() must return false.
    let unsupported = CodegenError::UnsupportedConstruct {
        description: "lambda not yet supported".into(),
        span: Span::dummy(),
    };
    assert!(!unsupported.is_fatal());
}

#[test]
fn test_codegen_unannotated_node_is_fatal() {
    let fatal = CodegenError::UnannotatedNode {
        description: "missing type".into(),
        span: Span::dummy(),
    };
    assert!(fatal.is_fatal());
}

#[test]
fn test_codegen_crate_deps_populated_for_user_class_field() {
    // Player has a field of type Enemy — crate_deps should list "Enemy"
    // (requires Enemy to be a user-defined class in the registry, not a built-in)
    let registry = {
        let config = RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]);
        ClassRegistry::build(config).unwrap()
    };
    let (tokens, _) = lex(
        "extends Node\nvar target: Enemy\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(src.crate_deps.contains(&"Enemy".to_string()));
}

#[test]
fn test_codegen_crate_deps_empty_for_builtin_types_only() {
    let src = full_pipeline("extends Node\nvar speed: float\n");
    assert!(src.crate_deps.is_empty());
}

// Note: a test for UnsupportedConstruct emitting a `// TODO` comment is
// phase-specific — it lives in tests.rs and is marked #[ignore] until
// a concrete unsupported construct is identified for the current phase.
```
