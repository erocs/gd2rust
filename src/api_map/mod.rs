//! `ApiMap` trait — translates GDScript built-in function and method calls into
//! target-language equivalents.
//!
//! See `docs/api/api-map.md` for the full API specification.
//!
//! Implemented once per backend and injected into the Code Generator.
//! The concrete Rust + gdext implementation lives in `backends/rust_gdext/`.
//!
//! The Code Generator delegates every call expression to `ApiMap` first; `None` means
//! emit a regular call unchanged.
//!
//! # Types
//! - [`MappedCall`] — `{ expression: String, required_imports: Vec<String> }`
//!   - `new(expression)` — no imports
//!   - `with_import(expression, import)` — single import; Code Generator deduplicates
//!
//! # Trait
//! ```text
//! pub trait ApiMap: Send + Sync {
//!     fn map_free_call(&self, name: &str, arg_types: &[InferredType]) -> Option<MappedCall>;
//!     fn map_method_call(&self, receiver_type: &InferredType, method: &str,
//!                        arg_types: &[InferredType]) -> Option<MappedCall>;
//! }
//! ```
//!
//! ## Routing in the Code Generator
//! 1. Bare `Name` callee → `map_free_call(name, arg_types)`
//! 2. `Attribute(receiver, method)` → `map_method_call(receiver.inferred_type, method, arg_types)`
//! 3. Both return `None` → emit as-is
//!
//! # `RustGdextApiMap` — free call mappings (reference)
//! | GDScript              | Rust output                                 |
//! |-----------------------|---------------------------------------------|
//! | `print(x)`            | `godot_print!("{}", {x})`                   |
//! | `printerr(x)`         | `godot_error!("{}", {x})`                   |
//! | `push_warning(x)`     | `godot_warn!("{}", {x})`                    |
//! | `len(x)`              | `{x}.len()`                                 |
//! | `range(n)`            | `0..{n}`                                    |
//! | `range(a,b)`          | `{a}..{b}`                                  |
//! | `range(a,b,step)`     | `({a}..{b}).step_by({step})`               |
//! | `abs/min/max/clamp`   | method calls (`.abs()`, `.min()`, …)        |
//! | `floor/ceil/round/sqrt` | method calls                              |
//! | `pow(x,y)` float/int  | `.powf({y})` / `.pow({y} as u32)`          |
//! | `sin/cos/tan/atan2`   | method calls                                |
//! | `str(x)`              | `{x}.to_string()`                           |
//! | `int(x)` / `float(x)` | `{x} as i64` / `{x} as f64`               |
//! | `typeof(x)`           | `{x}.get_type()`                            |
//! | `is_instance_valid(x)`| `{x}.is_instance_valid()`                   |
//! | `deg_to_rad/rad_to_deg` | `.to_radians()` / `.to_degrees()`         |
//! | `lerp(a,b,t)`         | `{a} + ({b} - {a}) * {t}`                  |
//! | `randi()`             | `rand::random::<i64>()` + `use rand;`       |
//! | `randf()`             | `rand::random::<f64>()` + `use rand;`       |
//! | `randi_range(a,b)`    | `rand::thread_rng().gen_range({a}..={b})` + `use rand::Rng;` |
//!
//! # `RustGdextApiMap` — method call mappings (reference)
//! ## Node self-methods (receiver is a `Node` subclass)
//! | GDScript method       | Rust output                               |
//! |-----------------------|-------------------------------------------|
//! | `get_node("Path")`    | `self.base().get_node_as::<Node>("Path")` |
//! | `add_child(n)`        | `self.base_mut().add_child({n})`          |
//! | `queue_free()`        | `self.base_mut().queue_free()`            |
//! | `emit_signal(n, ...)` | `self.base_mut().emit_signal({n}.into(), &[...])` |
//!
//! ## Singleton methods
//! | GDScript                     | Rust output                                        |
//! |------------------------------|----------------------------------------------------|
//! | `Input.is_action_pressed(a)` | `Input::singleton().is_action_pressed({a}.into())` |
//! | `Input.get_axis(neg, pos)`   | `Input::singleton().get_axis({neg}.into(), {pos}.into())` |
//! | `Input.get_vector(…)`        | `Input::singleton().get_vector(…)`                 |

use crate::shared::InferredType;

/// The result of a successful GDScript built-in call translation.
///
/// Contains the complete target-language call expression and any import
/// statements the Code Generator must hoist to the top of the output file.
#[derive(Debug, Clone, PartialEq)]
pub struct MappedCall {
    /// The complete target-language call expression, ready to embed in source.
    pub expression: String,
    /// Any `use` / `using` statements the expression requires.
    /// The Code Generator deduplicates and emits these at the top of the file.
    pub required_imports: Vec<String>,
}

impl MappedCall {
    /// Create a `MappedCall` with no required imports.
    pub fn new(expression: impl Into<String>) -> Self {
        Self { expression: expression.into(), required_imports: Vec::new() }
    }

    /// Create a `MappedCall` with a single required import.
    pub fn with_import(expression: impl Into<String>, import: impl Into<String>) -> Self {
        Self { expression: expression.into(), required_imports: vec![import.into()] }
    }
}

/// Translates GDScript built-in function and method calls into
/// target-language equivalents.
///
/// Implement this trait once per backend and inject it into the Code Generator.
/// The Code Generator delegates every call expression to `ApiMap` first;
/// `None` means emit a regular call unchanged.
pub trait ApiMap: Send + Sync {
    /// Attempt to translate a free (non-method) GDScript function call.
    fn map_free_call(&self, name: &str, arg_types: &[InferredType]) -> Option<MappedCall>;

    /// Attempt to translate a method call on a typed receiver.
    fn map_method_call(
        &self,
        receiver_type: &InferredType,
        method: &str,
        arg_types: &[InferredType],
    ) -> Option<MappedCall>;

    /// Returns true if `name` is a known Godot engine class (not a user-defined class).
    /// Used to avoid emitting `use godot::classes::UserClass;` for user-defined types.
    fn is_godot_builtin_class(&self, _name: &str) -> bool { false }

    /// Attempt to translate a GDScript property setter `receiver.prop = val` to a Rust
    /// expression. Returns `None` if the default `receiver.set_{prop}(val)` convention applies.
    /// `receiver_str` and `val_str` are already-generated Rust expressions.
    fn map_property_setter(
        &self,
        receiver_type: &InferredType,
        prop: &str,
        receiver_str: &str,
        val_str: &str,
    ) -> Option<String> {
        let _ = (receiver_type, prop, receiver_str, val_str);
        None
    }

    /// Returns the getter call string (e.g. `"get_velocity()"`) for a named property
    /// of `class` (walking the Godot inheritance chain), or `None` if unknown.
    fn resolve_property_getter(&self, _class: &str, _prop: &str) -> Option<String> {
        None
    }

    /// Returns the setter method name (e.g. `"set_velocity"`) for a named property
    /// of `class` (walking the Godot inheritance chain), or `None` if unknown or read-only.
    fn resolve_property_setter(&self, _class: &str, _prop: &str) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests;
