# gd2rust — GDScript-to-Rust Mapping

This document is the authoritative reference for how each GDScript construct maps to
`gdext` Rust code. The transpiler generates exactly the patterns shown here.

---

## Class Declaration

### `extends`

```gdscript
extends CharacterBody2D
```

```rust
#[derive(GodotClass)]
#[class(base = CharacterBody2D)]
pub struct MyClass {
    base: Base<CharacterBody2D>,
    // ... other fields
}
```

### `class_name`

```gdscript
class_name Player
extends CharacterBody2D
```

The struct is named `Player`. The `class_name` is also registered with Godot via the
`GodotClass` derive macro's implicit class name (which matches the Rust struct name).

### No `extends` (implicit `RefCounted`)

```gdscript
class_name Utility
```

```rust
#[derive(GodotClass)]
#[class(base = RefCounted)]
pub struct Utility {
    base: Base<RefCounted>,
}
```

---

## Variables

### Untyped instance variable

```gdscript
var health = 100
```

```rust
health: i64,  // inferred from literal
```

### Typed instance variable

```gdscript
var health: int = 100
```

```rust
health: i64,
```

With default in `init`:

```rust
#[godot_api]
impl IRefCounted for MyClass {
    fn init(base: Base<RefCounted>) -> Self {
        Self { health: 100, base }
    }
}
```

### `@export` variable

```gdscript
@export var speed: float = 200.0
```

```rust
#[export]
speed: f64,
```

### `@export_range`

```gdscript
@export_range(0.0, 100.0) var volume: float = 50.0
```

```rust
#[export(range = (0.0, 100.0))]
volume: f64,
```

### `@export_range` with step

```gdscript
@export_range(0, 10, 1) var lives: int = 3
```

```rust
#[export(range = (0, 10, 1))]
lives: i64,
```

### `@onready`

```gdscript
@onready var label: Label = $Label
```

`@onready` assignments are moved into `fn ready()`. The field type is wrapped in
`Option<Gd<Label>>`, initialized to `None`, and populated in `ready`:

```rust
label: Option<Gd<Label>>,

fn ready(&mut self) {
    self.label = Some(self.base().get_node_as::<Label>("Label"));
}
```

### `const`

```gdscript
const MAX_SPEED: float = 500.0
```

```rust
const MAX_SPEED: f64 = 500.0;
```

Top-level consts are emitted as Rust `const` items outside the struct.

### Static variable

```gdscript
static var instance_count: int = 0
```

```rust
static INSTANCE_COUNT: std::sync::atomic::AtomicI64 =
    std::sync::atomic::AtomicI64::new(0);
```

> **Note:** Godot's static vars are per-class-script globals. The transpiler uses
> `AtomicI64` for thread-safety; non-primitive static vars emit a `std::sync::Mutex`.

---

## Functions

### Public (exported) method

```gdscript
func take_damage(amount: int) -> void:
    health -= amount
```

```rust
#[godot_api]
impl MyClass {
    #[func]
    pub fn take_damage(&mut self, amount: i64) {
        self.health -= amount;
    }
}
```

### Private helper (not exported)

```gdscript
func _clamp_health() -> void:
    health = clamp(health, 0, 100)
```

Methods whose names begin with `_` and are not recognized virtual methods are emitted as
plain Rust methods with no `#[func]`:

```rust
fn clamp_health(&mut self) {
    self.health = self.health.clamp(0, 100);
}
```

### Static method

```gdscript
static func create() -> Player:
    return Player.new()
```

```rust
#[godot_api]
impl MyClass {
    #[func]
    pub fn create() -> Gd<Player> {
        Gd::<Player>::default()
    }
}
```

### Return types

| GDScript | Rust |
|----------|------|
| `-> void` | (no return type / `-> ()`) |
| `-> int` | `-> i64` |
| `-> float` | `-> f64` |
| `-> bool` | `-> bool` |
| `-> String` | `-> GString` |
| `-> NodePath` | `-> NodePath` |
| `-> Vector2` | `-> Vector2` |
| `-> SomeClass` | `-> Gd<SomeClass>` |
| `-> Variant` | `-> Variant` |

---

## Virtual Methods

Virtual methods map to trait implementations. The trait is `I<BaseName>`.

| GDScript | Rust trait method |
|----------|------------------|
| `_ready()` | `INode::ready(&mut self)` |
| `_process(delta)` | `INode::process(&mut self, delta: f64)` |
| `_physics_process(delta)` | `INode3D::physics_process(&mut self, delta: f64)` |
| `_input(event)` | `INode::input(&mut self, event: Gd<InputEvent>)` |
| `_unhandled_input(event)` | `INode::unhandled_input(&mut self, event: Gd<InputEvent>)` |
| `_draw()` | `INode2D::draw(&mut self)` |
| `_enter_tree()` | `INode::enter_tree(&mut self)` |
| `_exit_tree()` | `INode::exit_tree(&mut self)` |
| `_notification(what)` | `IObject::on_notification(&mut self, what: ObjectNotification)` |
| `_init()` | `init(base: Base<T>) -> Self` |

These are emitted in a separate `impl IBaseName for MyClass` block.

---

## Signals

### Signal definition

```gdscript
signal health_changed(old_val: int, new_val: int)
```

```rust
#[godot_api]
impl MyClass {
    #[signal]
    fn health_changed(old_val: i64, new_val: i64);
}
```

### Signal emission

```gdscript
health_changed.emit(old_health, health)
```

```rust
self.base_mut().emit_signal(
    "health_changed".into(),
    &[old_health.to_variant(), self.health.to_variant()],
);
```

See `docs/signals-and-coroutines.md` for full detail.

---

## Annotations

| GDScript | Rust |
|----------|------|
| `@export` | `#[export]` on field |
| `@export_range(lo, hi)` | `#[export(range = (lo, hi))]` |
| `@export_range(lo, hi, step)` | `#[export(range = (lo, hi, step))]` |
| `@export_enum("A","B")` | `#[export(enum = (A, B))]` |
| `@tool` | `#[class(tool)]` on struct |
| `@onready` | field becomes `Option<Gd<T>>`; assigned in `fn ready()` |
| `@warning_ignore(...)` | `#[allow(...)]` (best-effort mapping) |

---

## `@tool`

```gdscript
@tool
extends Node
```

```rust
#[derive(GodotClass)]
#[class(tool, base = Node)]
pub struct MyTool {
    base: Base<Node>,
}
```

---

## Await / Coroutines

```gdscript
await get_tree().create_timer(1.0).timeout
```

Transformed using the `gdext_coroutines` crate:

```rust
// inside an async fn or #[coroutine] block
co_await!(get_tree().create_timer(1.0).timeout());
```

See `docs/signals-and-coroutines.md` for the full transformation strategy.

---

## Control Flow

| GDScript | Rust |
|----------|------|
| `if cond:` | `if cond {` |
| `elif cond:` | `} else if cond {` |
| `else:` | `} else {` |
| `for x in arr:` (arr is `Array` or `Array[T]`) | `for x in arr.iter_shared() {` |
| `for x in arr:` (arr is any other iterable) | `for x in arr {` |
| `for i in range(n):` | `for i in 0..n {` |
| `for i in range(a, b):` | `for i in a..b {` |
| `while cond:` | `while cond {` |
| `break` | `break` |
| `continue` | `continue` |
| `return val` | `return val;` |
| `pass` | `// pass` (empty block) |
| `match val:` | `match val {` |

### `match` patterns

```gdscript
match state:
    "idle":
        pass
    "run":
        move()
    _:
        push_error("unknown state")
```

```rust
match state.to_string().as_str() {
    "idle" => {}
    "run" => self.move_(),
    _ => godot_error!("unknown state"),
}
```

---

## Operators

| GDScript | Rust |
|----------|------|
| `and` | `&&` |
| `or` | `\|\|` |
| `not` | `!` |
| `is` | `.is_instance_of::<T>()` |
| `as` | `.cast::<T>()` |
| `in` | `.contains(...)` (context-dependent) |
| `**` | `.powf(...)` or `i64::pow(...)` |
| `==` on `String` | `.to_string() == ...` |

---

## Built-in Types

| GDScript | Rust (`gdext`) |
|----------|---------------|
| `int` | `i64` |
| `float` | `f64` |
| `bool` | `bool` |
| `String` | `GString` |
| `StringName` | `StringName` |
| `NodePath` | `NodePath` |
| `Vector2` | `Vector2` |
| `Vector2i` | `Vector2i` |
| `Vector3` | `Vector3` |
| `Vector3i` | `Vector3i` |
| `Vector4` | `Vector4` |
| `Color` | `Color` |
| `Rect2` | `Rect2` |
| `Transform2D` | `Transform2D` |
| `Transform3D` | `Transform3D` |
| `Basis` | `Basis` |
| `Quaternion` | `Quaternion` |
| `Plane` | `Plane` |
| `AABB` | `Aabb` |
| `Array` | `Array<Variant>` |
| `Array[T]` | `Array<T>` |
| `Dictionary` | `Dictionary` |
| `PackedByteArray` | `PackedByteArray` |
| `PackedInt32Array` | `PackedInt32Array` |
| `PackedFloat32Array` | `PackedFloat32Array` |
| `PackedFloat64Array` | `PackedFloat64Array` |
| `PackedStringArray` | `PackedStringArray` |
| `PackedVector2Array` | `PackedVector2Array` |
| `PackedVector3Array` | `PackedVector3Array` |
| `PackedColorArray` | `PackedColorArray` |
| `Callable` | `Callable` |
| `Signal` | `Signal` |
| `Variant` | `Variant` |
| `Object` | `Gd<Object>` |
| Any class `Foo` | `Gd<Foo>` |

---

## Common Built-in Calls

| GDScript | Rust |
|----------|------|
| `print(x)` | `godot_print!("{}", x)` |
| `printerr(x)` | `godot_error!("{}", x)` |
| `push_warning(x)` | `godot_warn!("{}", x)` |
| `push_error(x)` | `godot_error!("{}", x)` |
| `len(arr)` | `arr.len()` |
| `range(n)` | `0..n` |
| `range(a, b)` | `a..b` |
| `abs(x)` | `x.abs()` |
| `min(a, b)` | `a.min(b)` |
| `max(a, b)` | `a.max(b)` |
| `clamp(x, lo, hi)` | `x.clamp(lo, hi)` |
| `floor(x)` | `x.floor()` |
| `ceil(x)` | `x.ceil()` |
| `round(x)` | `x.round()` |
| `sqrt(x)` | `x.sqrt()` |
| `pow(x, y)` | `x.powf(y)` |
| `sin(x)` | `x.sin()` |
| `cos(x)` | `x.cos()` |
| `str(x)` | `x.to_string()` |
| `int(x)` | `x as i64` |
| `float(x)` | `x as f64` |
| `typeof(x)` | `x.get_type()` |
| `is_instance_valid(x)` | `x.is_instance_valid()` |
| `get_node("Path")` | `self.base().get_node_as::<Node>("Path")` |
| `$NodePath` | `self.base().get_node_as::<Node>("NodePath")` |
| `%UniqueNode` | `self.base().get_node_as::<Node>("%UniqueNode")` |
| `Input.is_action_pressed("x")` | `Input::singleton().is_action_pressed("x".into())` |
| `Input.get_axis("a","b")` | `Input::singleton().get_axis("a".into(), "b".into())` |
