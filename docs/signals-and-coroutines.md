# gd2rust — Signals and Coroutines

Signals and `await` are two of the most idiomatic GDScript features and two of the most
complex to transpile. This document covers both in detail.

---

## Signals

### Defining a Signal

GDScript:

```gdscript
signal health_changed(old_val: int, new_val: int)
signal died
```

Rust (`gdext`):

```rust
#[godot_api]
impl Player {
    #[signal]
    fn health_changed(old_val: i64, new_val: i64);

    #[signal]
    fn died();
}
```

`#[signal]` functions are declarations only — the body is never called. `gdext` generates
the actual signal plumbing at compile time.

### Emitting a Signal

GDScript:

```gdscript
health_changed.emit(old_health, health)
died.emit()
```

In `gdext` there is no typed emit method generated at compile time (as of gdext 0.x). The
transpiler emits the signal via `emit_signal` on `base_mut()`:

```rust
self.base_mut().emit_signal(
    StringName::from("health_changed"),
    &[old_health.to_variant(), self.health.to_variant()],
);

self.base_mut().emit_signal(
    StringName::from("died"),
    &[],
);
```

#### Why `to_variant()`?

`emit_signal` accepts `&[Variant]`. Every argument must be boxed into a `Variant` — this
is Godot's runtime dispatch protocol. The code generator calls `.to_variant()` on each
argument, relying on `gdext`'s blanket `ToVariant` implementations for all built-in types
and `Gd<T>`.

For custom types, `ToVariant` must be implemented manually (or the transpiler falls back to
passing the value as `Variant` if it already is one).

### Connecting to a Signal

GDScript:

```gdscript
enemy.died.connect(_on_enemy_died)
```

Rust:

```rust
enemy.connect(
    StringName::from("died"),
    Callable::from_object_method(&self.base(), "_on_enemy_died"),
);
```

> **Note:** `Callable::from_object_method` requires `&self.base()` because the callable
> holds a weak reference to the object. Always use `base()` (not `base_mut()`) here.

### Disconnecting

```gdscript
enemy.died.disconnect(_on_enemy_died)
```

```rust
enemy.disconnect(
    StringName::from("died"),
    Callable::from_object_method(&self.base(), "_on_enemy_died"),
);
```

### One-shot Connection

```gdscript
timer.timeout.connect(_on_timeout, CONNECT_ONE_SHOT)
```

```rust
timer.connect_ex(StringName::from("timeout"),
    Callable::from_object_method(&self.base(), "_on_timeout"))
    .flags(ConnectFlags::ONE_SHOT.ord() as u32)
    .done();
```

---

## Coroutines (`await`)

`await` in GDScript suspends the current function until a signal fires or a coroutine
returns. In Rust there is no built-in equivalent. The transpiler uses the
[`gdext_coroutines`](https://github.com/Bromeon/gdext-coroutines) crate.

### Dependency

The project emitter adds to `Cargo.toml`:

```toml
[dependencies]
godot = { git = "https://github.com/godot-rust/gdext" }
gdext_coroutines = "0.1"   # version pinned to tested range
```

### `await signal`

GDScript:

```gdscript
await health_changed
```

Rust:

```rust
// inside a #[coroutine] fn
co_await!(self.base().to_gd().health_changed());
```

### `await timer.timeout`

GDScript:

```gdscript
await get_tree().create_timer(1.5).timeout
```

Rust:

```rust
let timer = self.base().get_tree().unwrap().create_timer(1.5).unwrap();
co_await!(timer.timeout());
```

### `await` on another coroutine / async func

GDScript:

```gdscript
func load_level() -> void:
    await fetch_data()
    show_level()
```

Rust:

```rust
#[coroutine]
pub fn load_level(&mut self) {
    co_await!(self.fetch_data());
    self.show_level();
}
```

The `#[coroutine]` attribute (from `gdext_coroutines`) transforms the async-like `co_await!`
calls into a state-machine that Godot drives frame-by-frame.

### Functions That Contain `await`

Any GDScript function that contains at least one `await` expression is annotated with
`#[coroutine]` in the generated Rust. Its Godot-facing signature is unchanged — callers do
not need to know it is a coroutine.

---

## Limitations

### Signal-Chained `await`

```gdscript
await signal_a
await signal_b   # only reached after signal_a fires
```

This is supported — the `#[coroutine]` state machine handles sequential `co_await!` calls
correctly.

### Awaiting in Loops

```gdscript
for enemy in enemies:
    await enemy.died
```

Supported but generates a loop inside a coroutine. Each iteration suspends until
`enemy.died` fires. Performance characteristics differ from GDScript (each suspension
creates a frame boundary).

### Recursive Coroutines

```gdscript
func countdown(n: int) -> void:
    if n == 0:
        return
    await get_tree().create_timer(1.0).timeout
    countdown(n - 1)
```

Not directly supported — `#[coroutine]` functions cannot call themselves recursively in the
current `gdext_coroutines` design. The transpiler emits a warning and restructures the
recursion as an iterative loop where possible.

### `await` on `Callable` Results

```gdscript
var result = await some_callable.call()
```

Not supported. `Callable.call()` returns `Variant`, and there is no typed signal to await.
The transpiler emits a `// TODO: manual await conversion needed` comment and preserves the
original line as a GDScript comment for reference.

### Error Propagation Across `await`

GDScript does not have `Result`-based error handling. The generated coroutines do not
propagate errors across suspension points — failures inside a `co_await!` call are logged
to the Godot console rather than returned.

---

## Summary

| GDScript Pattern | Transpiled As | Crate |
|-----------------|---------------|-------|
| `signal foo(p: T)` | `#[signal] fn foo(p: T);` | `gdext` |
| `foo.emit(v)` | `emit_signal("foo", &[v.to_variant()])` | `gdext` |
| `foo.connect(cb)` | `connect("foo", Callable::from_object_method(...))` | `gdext` |
| `await signal_expr` | `co_await!(signal_expr)` | `gdext_coroutines` |
| async function | `#[coroutine] fn` | `gdext_coroutines` |
