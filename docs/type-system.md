# gd2rust — Type System

GDScript has optional static typing: type annotations are hints, not requirements. Rust has
mandatory static typing. The type inferrer bridges this gap by resolving or inferring a
definite Rust type for every value in the program.

---

## GDScript Type Annotation Rules

### Present annotations

When GDScript source includes a type annotation, it is used directly:

```gdscript
var health: int = 100       # annotation: int  → Rust: i64
var name: String = "hero"   # annotation: String → Rust: GString
var node: Node2D            # annotation: Node2D → Rust: Gd<Node2D> (Option when nullable)
```

### Inferred with `:=`

```gdscript
var speed := 200.0   # right-hand side is float literal → Rust: f64
var lives := 3       # int literal → Rust: i64
var label := $Label  # get_node → Rust: Gd<Label>
```

### Unannotated `var`

```gdscript
var x = some_func()  # type unknown until some_func's return type is resolved
```

The inferrer attempts to propagate the return type of `some_func()`. If it cannot, it falls
back to `Variant`.

---

## Inference Strategy

The type inferrer runs two passes over the typed AST:

### Pass 1 — Declaration Scan

Walk all top-level items (class vars, function signatures, signals, inner classes) and
register them in the `TypeEnv`. This makes cross-referencing between methods possible in
pass 2 without ordering constraints.

### Pass 2 — Body Inference

Walk each function body:

1. **Literal typing** — integer literals → `i64`, float literals → `f64`, string literals
   → `GString`, boolean literals → `bool`
2. **Assignment propagation** — `var x := expr`: infer type of `expr`, assign to `x`
3. **Function call return types** — look up the callee in `TypeEnv` or the Godot class DB
4. **Attribute access** — `self.field` → look up field type; `node.position` → look up
   in class DB for `Node2D.position: Vector2`
5. **Binary/unary operators** — apply type promotion rules (e.g., `int + float → float`)
6. **Control-flow merging** — when a variable is assigned in multiple branches, take the
   common type; fall back to `Variant` if branches disagree

### Godot Class DB

The bundled `godot_class_db.json` (generated from `godot --dump-extension-api`) contains
every built-in class, its properties, methods, and their types. The inferrer loads this
once at startup and uses it for attribute access and method-call resolution.

---

## Type Fallback: `Variant`

When the inferrer cannot determine a definite type it emits `Variant` and records a
diagnostic warning:

```
warning: could not infer type for `x` at player.gd:42 — falling back to Variant
```

`Variant` fields and variables require explicit `.to_variant()` / `Variant::from(...)` calls
in the generated code wherever type conversions are needed. The code generator handles
these automatically, but the result is less idiomatic and slower than a typed equivalent.

---

## Primitive Type Map

| GDScript | Rust | Notes |
|----------|------|-------|
| `int` | `i64` | Godot integers are always 64-bit |
| `float` | `f64` | Godot floats are 64-bit (double precision) |
| `bool` | `bool` | |
| `String` | `GString` | Godot's reference-counted UTF-32 string |
| `StringName` | `StringName` | Interned string; used for node/signal names |
| `NodePath` | `NodePath` | Scene-tree path |
| `Variant` | `Variant` | Fallback / explicit dynamic value |

### Vector / Math Types

| GDScript | Rust |
|----------|------|
| `Vector2` | `Vector2` |
| `Vector2i` | `Vector2i` |
| `Vector3` | `Vector3` |
| `Vector3i` | `Vector3i` |
| `Vector4` | `Vector4` |
| `Color` | `Color` |
| `Rect2` | `Rect2` |
| `Rect2i` | `Rect2i` |
| `Transform2D` | `Transform2D` |
| `Transform3D` | `Transform3D` |
| `Basis` | `Basis` |
| `Quaternion` | `Quaternion` |
| `Plane` | `Plane` |
| `AABB` | `Aabb` |

### Collection Types

| GDScript | Rust | Notes |
|----------|------|-------|
| `Array` | `Array<Variant>` | Untyped dynamic array |
| `Array[T]` | `Array<T>` | Typed array; `T` must be a Godot-exported type |
| `Dictionary` | `Dictionary` | Key-value store; both keys and values are `Variant` |
| `PackedByteArray` | `PackedByteArray` | |
| `PackedInt32Array` | `PackedInt32Array` | |
| `PackedInt64Array` | `PackedInt64Array` | |
| `PackedFloat32Array` | `PackedFloat32Array` | |
| `PackedFloat64Array` | `PackedFloat64Array` | |
| `PackedStringArray` | `PackedStringArray` | |
| `PackedVector2Array` | `PackedVector2Array` | |
| `PackedVector3Array` | `PackedVector3Array` | |
| `PackedColorArray` | `PackedColorArray` | |

### Class / Object Types

Any GDScript class `Foo` maps to `Gd<Foo>`. The transpiler resolves `Foo` by checking, in
order:

1. Godot built-in classes (from the class DB)
2. User-defined classes in the current project (found by scanning `class_name` declarations
   across all `.gd` files in the input set)
3. GDExtension classes registered by third-party plugins (requires user-supplied class DB
   supplement)

If `Foo` cannot be resolved, it is kept as `Gd<Object>` and a warning is emitted.

#### Nullable / Optional

GDScript allows `null` to be assigned to any object variable. By default the transpiler
treats class-typed fields as non-null (`Gd<T>`). Where the inferrer detects possible `null`
assignment (e.g., `@onready var x = null` before `_ready`), it uses `Option<Gd<T>>`.

---

## Numeric Coercions

GDScript silently coerces `int` ↔ `float`. Rust does not. The code generator inserts
explicit casts wherever the inferrer detects a mismatch:

```gdscript
var speed: float = 10   # int literal assigned to float var
```

```rust
let speed: f64 = 10_i64 as f64;
```

Division:

```gdscript
var half = 5 / 2   # GDScript → 2 (int division)
```

```rust
let half: i64 = 5_i64 / 2_i64;  // integer division preserved
```

```gdscript
var half = 5.0 / 2   # GDScript → 2.5 (float division)
```

```rust
let half: f64 = 5.0_f64 / 2_i64 as f64;
```

---

## Enum Types

```gdscript
enum State { IDLE, RUN, JUMP }
var state: State = State.IDLE
```

```rust
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum State {
    Idle = 0,
    Run = 1,
    Jump = 2,
}
```

GDScript enums with explicit values are preserved. When the enum is used as a Godot
exported property, `i64` is used as the wire type with a conversion layer.

---

## Inference Limitations

| Situation | Handling |
|-----------|---------|
| Dynamic `get(prop_name)` calls | `Variant` fallback |
| `typeof(x) == TYPE_INT` guards | Not propagated (narrowing not yet implemented) |
| Recursive functions with no annotation | `Variant` fallback + warning |
| External script references (`load("res://foo.gd")`) | `Gd<Object>` + warning |
| Signals as first-class values | `Signal` type |
| Callables with inferred signatures | `Callable` (untyped) |
