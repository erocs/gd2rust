# API: Class Registry (`class_registry`)

The `ClassRegistry` is built once before any per-file transpilation and passed as a
read-only reference to the Type Inferrer. It is the sole source of knowledge about
Godot built-in classes, user-defined classes, and third-party GDExtension classes.

---

## Entry Types

### `ClassSource`

Where a class entry originated.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassSource {
    /// Godot built-in class from extension_api.json.
    Builtin,
    /// User-defined class found in a .gd source file.
    UserDefined { file: PathBuf },
    /// Class from a third-party GDExtension supplement.
    Extension { file: PathBuf },
}
```

### `ParamEntry`

A single parameter with a name and resolved type.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct ParamEntry {
    pub name: String,
    pub ty: InferredType,
}
```

### `MethodEntry`

A method belonging to a class, as recorded in the registry.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct MethodEntry {
    pub name: String,
    pub params: Vec<ParamEntry>,
    pub return_type: InferredType,
    pub is_virtual: bool,
    /// True if this virtual method *must* be overridden by subclasses (abstract).
    /// Always false for non-virtual methods.
    /// Sourced from the `is_required` field on virtual methods in extension_api.json.
    pub is_required: bool,
    pub is_static: bool,
}
```

### `PropertyEntry`

A property (field) belonging to a class.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct PropertyEntry {
    pub name: String,
    pub ty: InferredType,
    pub is_readonly: bool,
}
```

### `SignalEntry`

A signal declared on a class.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct SignalEntry {
    pub name: String,
    pub params: Vec<ParamEntry>,
}
```

### `ClassEntry`

A fully resolved class record.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct ClassEntry {
    pub name: String,
    /// None only for the root class (Object).
    pub parent: Option<String>,
    pub methods: Vec<MethodEntry>,
    pub properties: Vec<PropertyEntry>,
    pub signals: Vec<SignalEntry>,
    pub source: ClassSource,
    /// True if this class is a Godot singleton (Input, Engine, OS, etc.).
    /// Determined by membership in the top-level `singletons[]` array in
    /// extension_api.json — there is no flag on the class entry itself.
    pub is_singleton: bool,
}
```

---

## `extension_api.json` Parsing Rules

These rules govern how raw JSON data is converted into registry entries.

### Singleton detection

The top-level `singletons[]` array in extension_api.json is the **only** indicator
that a class is a singleton. The class entry itself has no singleton flag. The
registry builder must collect all singleton names into a `HashSet<String>` before
processing `classes[]`, then set `ClassEntry::is_singleton = true` for matches.

### Virtual methods

All methods — virtual and non-virtual — are in the same `methods[]` array on each
class. Detect virtuals by `method.is_virtual == true`. Virtual methods also carry
`is_required: bool`; non-virtual methods do not have this field (treat as `false`).
If the JSON incorrectly sets `is_required: true` on a non-virtual method, normalize
it to `false` — `is_required` is always `false` for non-virtual methods.

### Readonly properties

A property is readonly if its JSON object has **no `setter` key** (the key is absent,
not an empty string). `is_readonly = prop.get("setter").is_none()`.

### `*Extension` class filtering

Classes whose name ends in `Extension` (e.g. `TextServerExtension`,
`PhysicsServer3DExtension`) contain virtual methods with raw C pointer argument types
(`void*`, `int32_t*`, `AudioFrame*`, etc.). GDScript cannot implement these methods.
These methods (those containing C pointer–typed arguments) must be **skipped entirely**
during JSON ingestion — do not include the **methods** in the class's `methods` list.
The class itself must still be registered and queryable via `is_known()` and `get()`.

### Type string parsing

See `InferredType` in `shared-types.md` for the full mapping table. Summary of
non-obvious cases:

| JSON type string | Rule |
|---|---|
| `"typedarray::NN/NN:Name"` | Strip the `NN/NN:` numeric prefix, then parse `Name` as the element type |
| `"typeddictionary::K;V"` | Map to `Dictionary` — gdext's `Dictionary` is untyped |
| `"A,B,..."` / `"A,-B"` | Union hint — take the first non-`-`-prefixed name as `Class(A)`; discard the rest |
| `"void*"`, `"int32_t*"`, etc. | Raw C pointer — method must be skipped (see Extension filtering above) |
| `"Object"` | Map to `Variant` — `Object` without qualification is the dynamic base |

---

## `RegistryConfig`

Input configuration for the registry builder.

```rust
#[derive(Debug)]
pub struct RegistryConfig {
    /// Path to the bundled extension_api.json.
    /// Defaults to the version embedded in the binary.
    pub builtin_db: Option<PathBuf>,

    /// Additive extension_api.json files from third-party plugins.
    pub extension_apis: Vec<PathBuf>,

    /// .gd source files to shallow-scan for user class declarations.
    pub source_files: Vec<PathBuf>,
}

impl RegistryConfig {
    /// Config using only the bundled DB; no source files.
    /// Useful for tests that only exercise built-in classes.
    pub fn builtin_only() -> Self;

    /// Config using only the bundled DB plus the given source files.
    pub fn with_sources(source_files: Vec<PathBuf>) -> Self;
}
```

---

## `RegistryError`

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum RegistryError {
    /// A class declares `extends T` but T is not in any DB or source file.
    UnknownBase {
        class_name: String,
        base_name: String,
        span: Option<Span>,
    },
    /// The DB JSON file could not be read or parsed.
    DbLoadFailed {
        path: PathBuf,
        reason: String,
    },
    /// A source file could not be shallow-scanned.
    ScanFailed {
        file: PathBuf,
        reason: String,
    },
}
```

---

## `ClassRegistry`

```rust
pub struct ClassRegistry { /* private */ }

impl ClassRegistry {
    /// Build the registry from the provided config.
    /// Returns Err if any `extends` target is unresolvable or a DB fails to load.
    pub fn build(config: RegistryConfig) -> Result<Self, Vec<RegistryError>>;

    // ── Lookup ──────────────────────────────────────────────────────────────

    /// Look up a class by name. Returns None if not registered.
    pub fn get(&self, class_name: &str) -> Option<&ClassEntry>;

    /// True if the class is in the registry (built-in, user-defined, or extension).
    pub fn is_known(&self, class_name: &str) -> bool;

    // ── Inheritance ──────────────────────────────────────────────────────────

    /// Return the full inheritance chain from `class_name` up to Object (inclusive),
    /// ordered from most-derived to most-base.
    /// Returns an empty Vec if the class is not known.
    pub fn inheritance_chain(&self, class_name: &str) -> Vec<&ClassEntry>;

    /// True if `candidate` is the same class as `target` or a subclass of it.
    pub fn is_subclass_of(&self, candidate: &str, target: &str) -> bool;

    // ── Method resolution ────────────────────────────────────────────────────

    /// Look up a method by name, walking up the inheritance chain.
    /// Returns the first match found (most-derived class wins).
    pub fn resolve_method(&self, class_name: &str, method_name: &str) -> Option<&MethodEntry>;

    /// True if the named method is virtual anywhere in the inheritance chain.
    pub fn is_virtual_method(&self, class_name: &str, method_name: &str) -> bool;

    /// Return the gdext virtual method trait name for a class.
    /// Derived as "I" + class_name (e.g. "CharacterBody2D" → "ICharacterBody2D").
    /// Returns None if the class is not known.
    /// A known class with zero virtual methods still returns Some("I" + class_name).
    pub fn virtual_trait_name(&self, class_name: &str) -> Option<String>;

    // ── Property resolution ──────────────────────────────────────────────────

    /// Look up a property by name, walking up the inheritance chain.
    pub fn resolve_property(
        &self,
        class_name: &str,
        prop_name: &str,
    ) -> Option<&PropertyEntry>;

    // ── Signal resolution ────────────────────────────────────────────────────

    /// Look up a signal by name, walking up the inheritance chain.
    pub fn resolve_signal(
        &self,
        class_name: &str,
        signal_name: &str,
    ) -> Option<&SignalEntry>;

    // ── Iteration ────────────────────────────────────────────────────────────

    /// Iterate over all registered class names.
    pub fn class_names(&self) -> impl Iterator<Item = &str>;

    /// Iterate over user-defined classes only.
    pub fn user_classes(&self) -> impl Iterator<Item = &ClassEntry>;

    // ── Metadata ─────────────────────────────────────────────────────────────

    /// The Godot version string from the DB header used to build this registry.
    /// e.g. "4.6.1". Used by the pipeline runner to warn when the DB version
    /// does not match the gdext version pin in the emitted Cargo.toml.
    pub fn godot_version(&self) -> &str;
}
```

---

## Test Helpers (`class_registry::test_utils`)

```rust
/// Build a minimal ClassRegistry containing only the named built-in classes
/// and all their transitive ancestors from the bundled DB.
/// For example, `registry_with(&["Node2D"])` also includes `Node` and `Object`.
/// Useful for unit tests that need e.g. just Node and CharacterBody2D.
pub fn registry_with(class_names: &[&str]) -> ClassRegistry;

/// Build a ClassEntry with only the given methods marked virtual.
pub fn class_entry(name: &str, parent: &str, virtual_methods: &[&str]) -> ClassEntry;
```

---

## Example Usage in Tests

```rust
#[test]
fn test_virtual_method_detection() {
    let registry = registry_with(&["Node", "CharacterBody2D"]);
    assert!(registry.is_virtual_method("CharacterBody2D", "_physics_process"));
    assert!(!registry.is_virtual_method("CharacterBody2D", "move_and_slide"));
}

#[test]
fn test_virtual_trait_name() {
    let registry = registry_with(&["CharacterBody2D"]);
    assert_eq!(
        registry.virtual_trait_name("CharacterBody2D"),
        Some("ICharacterBody2D".to_string())
    );
}

#[test]
fn test_inheritance_chain() {
    let registry = registry_with(&["Node", "Node2D", "CharacterBody2D"]);
    let chain: Vec<&str> = registry
        .inheritance_chain("CharacterBody2D")
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert!(chain.contains(&"CharacterBody2D"));
    assert!(chain.contains(&"Node"));
}

#[test]
fn test_unknown_base_is_error() {
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
    ]);
    let result = ClassRegistry::build(config);
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(matches!(errors[0], RegistryError::UnknownBase { .. }));
}
```
