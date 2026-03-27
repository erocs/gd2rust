# API: ApiMap Trait (`api_map`)

`ApiMap` translates GDScript built-in function and method calls into target-language
equivalents. It is implemented once per backend and injected into the Code Generator.
The Code Generator delegates every call expression to `ApiMap.map_call()` first; if
`None` is returned the call is emitted as a regular method call.

---

## `MappedCall`

The result of a successful built-in call translation.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct MappedCall {
    /// The complete target-language call expression, ready to embed in source.
    /// e.g. `godot_print!("{}", x)` or `x.abs()`
    pub expression: String,

    /// Any `use` / `using` statements the expression requires.
    /// The Code Generator deduplicates and emits these at the top of the file.
    pub required_imports: Vec<String>,
}

impl MappedCall {
    pub fn new(expression: impl Into<String>) -> Self;
    pub fn with_import(expression: impl Into<String>, import: impl Into<String>) -> Self;
}
```

---

## `ApiMap` Trait

```rust
pub trait ApiMap: Send + Sync {
    /// Attempt to translate a free (non-method) GDScript function call.
    ///
    /// `name`      — the bare function name: "print", "len", "range", "abs", etc.
    /// `arg_types` — inferred types of the arguments, in order.
    ///               Used to disambiguate overloaded mappings (e.g. `pow(int,int)`
    ///               vs `pow(float,float)`).
    ///
    /// Returns Some(MappedCall) if this is a known built-in with a translation.
    /// Returns None to signal the Code Generator to emit a regular call.
    fn map_free_call(
        &self,
        name: &str,
        arg_types: &[InferredType],
    ) -> Option<MappedCall>;

    /// Attempt to translate a method call on a typed receiver.
    ///
    /// `receiver_type` — the inferred type of the object the method is called on.
    ///               For singleton access (e.g. `Input.get_axis`), this is
    ///               `InferredType::Class("Input")`.
    ///               For self-methods (e.g. `get_node`, `move_and_slide`), this is
    ///               the class type of `self`.
    /// `method`    — the method name.
    /// `arg_types` — inferred types of the arguments, in order.
    ///
    /// Returns Some(MappedCall) if this is a known built-in with a translation.
    /// Returns None to signal the Code Generator to emit a regular method call.
    fn map_method_call(
        &self,
        receiver_type: &InferredType,
        method: &str,
        arg_types: &[InferredType],
    ) -> Option<MappedCall>;

    /// Returns true if `name` is a Godot built-in class (one loaded from the API DB),
    /// rather than a user-defined class. Default implementation returns false.
    ///
    /// The Code Generator uses this to avoid emitting spurious inter-crate dependency
    /// entries and user-class imports for Godot built-ins like `Node`, `Sprite2D`, etc.
    fn is_godot_builtin_class(&self, _name: &str) -> bool {
        false
    }

    /// Attempt to translate a GDScript property setter assignment on a Godot object.
    ///
    /// Called when the Code Generator sees `receiver.prop = value` and the receiver's
    /// inferred type is a Godot built-in class (not a user class).
    ///
    /// `receiver_type` — the inferred type of the receiver object
    /// `prop`          — the property name being assigned (e.g. "position")
    /// `receiver_str`  — already-emitted Rust expression for the receiver
    /// `val_str`       — already-emitted Rust expression for the right-hand side value
    ///
    /// Returns `Some(stmt)` if a translation is known; the Code Generator emits that
    /// statement instead of the raw assignment.
    /// Returns `None` to fall back to a regular `receiver.set_prop(val as f32)` call.
    fn map_property_setter(
        &self,
        receiver_type: &InferredType,
        prop: &str,
        receiver_str: &str,
        val_str: &str,
    ) -> Option<String> {
        None
    }
}
```

### Routing in the Code Generator

When the Code Generator encounters a `Call` expression:

1. If `callee` is a bare `Name` → calls `map_free_call(name, arg_types)`
2. If `callee` is `Attribute(receiver_expr, method_name)` → calls
   `map_method_call(receiver_expr.inferred_type, method_name, arg_types)`
3. If both return `None` → emit as a regular call with no special translation

When the Code Generator encounters an `Assign` where the LHS receiver is a Godot built-in class:

4. `Attribute(receiver, prop)` on LHS → calls `map_property_setter(receiver_type, prop, receiver_str, val_str)`
5. If `None` → emit as `receiver.set_{prop}(val as f32)`

---

## Rust + gdext Implementation (`backends/rust_gdext/api_map.rs`)

```rust
pub struct RustGdextApiMap;

impl ApiMap for RustGdextApiMap { ... }
```

### `map_free_call` — built-in free function mappings

| GDScript call | Mapped expression | Import required |
|---------------|------------------|-----------------|
| `print()` | `godot_print!("")` | — |
| `print(x)` | `godot_print!("{}", {x})` | — |
| `print(x, y, ...)` | `godot_print!("{} {}", {x}, {y}, ...)` | — |
| `printerr(x)` | `godot_error!("{}", {x})` | — |
| `push_error(x)` | `godot_error!("{}", {x})` | — |
| `push_warning(x)` | `godot_warn!("{}", {x})` | — |
| `len(x)` | `{x}.len()` | — |
| `range(n)` | `0..{n}` | — |
| `range(a, b)` | `{a}..{b}` | — |
| `range(a, b, step)` | `({a}..{b}).step_by({step})` | — |
| `abs(x)` | `{x}.abs()` | — |
| `min(a, b)` | `{a}.min({b})` | — |
| `max(a, b)` | `{a}.max({b})` | — |
| `clamp(x, lo, hi)` | `{x}.clamp({lo}, {hi})` | — |
| `floor(x)` | `{x}.floor()` | — |
| `ceil(x)` | `{x}.ceil()` | — |
| `round(x)` | `{x}.round()` | — |
| `sqrt(x)` | `{x}.sqrt()` | — |
| `pow(x, y)` (any types) | `({x} as f64).powf({y} as f64)` | — |
| `sin(x)` | `{x}.sin()` | — |
| `cos(x)` | `{x}.cos()` | — |
| `tan(x)` | `{x}.tan()` | — |
| `atan2(y, x)` | `{y}.atan2({x})` | — |
| `str(x)` | `{x}.to_string()` | — |
| `int(x)` | `{x} as i64` | — |
| `float(x)` | `{x} as f64` | — |
| `typeof(x)` | `{x}.get_type()` | — |
| `is_instance_valid(x)` | `{x}.is_instance_valid()` | — |
| `is_nan(x)` | `{x}.is_nan()` | — |
| `sign(x)` | `{x}.signum()` | — |
| `deg_to_rad(x)` | `{x}.to_radians()` | — |
| `rad_to_deg(x)` | `{x}.to_degrees()` | — |
| `lerp(a, b, t)` | `{a} + ({b} - {a}) * {t}` | — |
| `snapped(x, step)` | `({x} / {step}).round() * {step}` | — |
| `wrapi(x, min, max)` | `/* wrapi */ {x}.rem_euclid({max} - {min}) + {min}` | — |
| `wrapf(x, min, max)` | `/* wrapf */ {x}.rem_euclid({max} - {min}) + {min}` | — |
| `randi()` | `rand::random::<i64>()` | `use rand;` |
| `randf()` | `rand::random::<f64>()` | `use rand;` |
| `randi_range(a, b)` | `rand::thread_rng().gen_range({a}..={b})` | `use rand::Rng;` |
| `randf_range(a, b)` | `rand::thread_rng().gen_range({a}..={b})` | `use rand::Rng;` |
| `seed(x)` | `/* seed not directly supported; see docs */` | — |

### `map_method_call` — node self-method mappings

These fire when `receiver_type` is the class type of `self` (i.e. a subclass of `Node`).

> **Dispatch note:** Node self-methods fire for any `Class(x)` receiver that is not a recognized singleton name. If the receiver *is* a recognized singleton (e.g. `Class("Input")`) but the method is not a known singleton method, dispatch falls through to the node self-method table. Example: `Class("Input").queue_free()` → `Some("self.base_mut().queue_free()")`.

#### Hardcoded overrides

Only methods that cannot be derived from the JSON are listed here (renames and chaining not expressible in the extension API schema):

| GDScript method | Mapped expression | Reason hardcoded |
|-----------------|------------------|-----------------|
| `get_node("Path")` | `self.base().get_node_as::<Node>("Path")` | Renamed in gdext |
| `get_node_or_null("Path")` | `self.base().try_get_node_as::<Node>("Path")` | Renamed in gdext |

#### Registry fallthrough

All other Node/Node2D/Node3D methods are resolved automatically from the Godot extension API JSON via `ClassRegistry::resolve_method`. The fallthrough applies these coercions based on the JSON parameter and return types:

| JSON param/return type | Rust coercion |
|------------------------|--------------|
| `StringName`, `NodePath`, `String` parameter | `arg.into()` |
| `Node` or any Node-subclass parameter | `&arg` |
| `float` parameter with `meta: "float"` | `arg as f32` |
| Any class return type (`Option<Gd<T>>` in gdext) | `.unwrap()` appended |
| `is_vararg: true` method | Fixed params coerced normally; trailing args collected into `&[arg.to_variant(), ...]` |

Examples of methods handled by the fallthrough:

| GDScript | Generated expression |
|----------|---------------------|
| `has_node(path)` | `self.base().has_node({0}.into())` |
| `add_child(node)` | `self.base_mut().add_child(&{0})` |
| `connect(signal, callable)` | `self.base_mut().connect({0}.into(), {1})` |
| `set_name(name)` | `self.base_mut().set_name({0}.into())` |
| `rotate_x(angle)` | `self.base_mut().rotate_x(({0}) as f32)` |
| `get_parent()` | `self.base().get_parent().unwrap()` |
| `get_slide_collision(idx)` | `self.base_mut().get_slide_collision({0}).unwrap()` |
| `emit_signal(name, a, b)` | `self.base_mut().emit_signal({0}.into(), &[{1}.to_variant(), {2}.to_variant()])` |

#### Property getter resolution

When a method call of the form `get_X()` is not found in the JSON methods array, the fallthrough strips the `get_` prefix and looks up property `X` in the class registry. If found, it emits the property's canonical getter method name. This handles cases where GDScript exposes `get_flip_h()` but gdext names the getter `is_flipped_h()`.

| GDScript call | Resolved getter | Class |
|--------------|----------------|-------|
| `get_flip_h()` | `self.base().is_flipped_h()` | Sprite2D, AnimatedSprite2D |
| `get_flip_v()` | `self.base().is_flipped_v()` | Sprite2D, AnimatedSprite2D |

### `map_method_call` — singleton mappings

These fire when `receiver_type` is `InferredType::Class("Input")` etc.

| GDScript | `receiver_type` | Mapped expression |
|----------|----------------|------------------|
| `Input.is_action_pressed(a)` | `Class("Input")` | `Input::singleton().is_action_pressed({a}.into())` |
| `Input.is_action_just_pressed(a)` | `Class("Input")` | `Input::singleton().is_action_just_pressed({a}.into())` |
| `Input.is_action_just_released(a)` | `Class("Input")` | `Input::singleton().is_action_just_released({a}.into())` |
| `Input.get_axis(neg, pos)` | `Class("Input")` | `Input::singleton().get_axis({neg}.into(), {pos}.into())` |
| `Input.get_vector(nl, pl, nu, pu)` | `Class("Input")` | `Input::singleton().get_vector({nl}.into(), {pl}.into(), {nu}.into(), {pu}.into())` |
| `Input.get_action_strength(a)` | `Class("Input")` | `Input::singleton().get_action_strength({a}.into())` |

---

## Example Usage in Tests

```rust
#[test]
fn test_map_free_print() {
    let am = RustGdextApiMap;
    let result = am.map_free_call("print", &[InferredType::Int]).unwrap();
    assert!(result.expression.contains("godot_print!"));
}

#[test]
fn test_map_free_len() {
    let am = RustGdextApiMap;
    let result = am.map_free_call("len", &[InferredType::UntypedArray]).unwrap();
    assert!(result.expression.contains(".len()"));
}

#[test]
fn test_map_free_range_two_args() {
    let am = RustGdextApiMap;
    let result = am.map_free_call("range", &[InferredType::Int, InferredType::Int]).unwrap();
    assert!(result.expression.contains(".."));
}

#[test]
fn test_unknown_free_call_returns_none() {
    let am = RustGdextApiMap;
    assert!(am.map_free_call("my_custom_func", &[]).is_none());
}

#[test]
fn test_map_input_singleton_via_method_call() {
    let am = RustGdextApiMap;
    let result = am.map_method_call(
        &InferredType::Class("Input".into()),
        "is_action_pressed",
        &[InferredType::GdString],
    ).unwrap();
    assert!(result.expression.contains("Input::singleton()"));
    assert!(result.expression.contains("is_action_pressed"));
}

#[test]
fn test_map_self_method_get_node() {
    let am = RustGdextApiMap;
    // receiver is the player's own class type
    let result = am.map_method_call(
        &InferredType::Class("Player".into()),
        "get_node",
        &[InferredType::GdString],
    ).unwrap();
    assert!(result.expression.contains("self.base()"));
    assert!(result.expression.contains("get_node_as"));
}

#[test]
fn test_unknown_method_call_returns_none() {
    let am = RustGdextApiMap;
    assert!(am.map_method_call(
        &InferredType::Class("Player".into()),
        "take_damage",
        &[InferredType::Int],
    ).is_none());
}
```
