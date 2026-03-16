# gd2rust — Overview

## What Is This?

`gd2rust` is a source-to-source transpiler that converts GDScript (`.gd`) files into Rust
GDExtension code that compiles into a native shared library (`.dll` / `.so` / `.dylib`).

The generated Rust code uses the [`gdext`](https://github.com/godot-rust/gdext) crate and
produces a GDExtension plugin that Godot loads exactly like any other extension — no changes
to the game's scene tree or export pipeline are needed.

---

## Goals

| Goal | Notes |
|------|-------|
| **IP protection** | Compiled Rust is not trivially decompiled; GDScript ships as plain text or lightly-bytecoded PCK files that are trivially extracted |
| **Performance** | Hot paths (AI, physics helpers, procedural generation) benefit from Rust's zero-cost abstractions and inlining |
| **Drop-in replacement** | The generated GDExtension registers the same class names, method names, signals, and properties as the original GDScript |
| **Incremental adoption** | Transpile one file at a time; the rest of the project stays in GDScript |

---

## Non-Goals

- **Full GDScript runtime emulation** — we target the common subset, not every exotic edge case
- **Godot 3 / GDScript 1** — target is Godot 4.x only
- **GUI / IDE integration** — command-line tool only (at least for now)
- **Two-way sync** — transpilation is one-way; the Rust source becomes the source of truth
- **WASM / web as a primary target** — see note below

### Note on Web Exports

`gd2rust` is designed for native builds where IP protection and performance are the
priority. However, the recommended workflow for web-targeted builds (demos, game jams,
itch.io) is to **ship the original GDScript directly** and bypass the transpiler entirely:

```
Native release  →  gd2rust  →  Rust GDExtension (.dll / .so)
Web export      →  GDScript unchanged  →  Godot web build (.wasm + .pck)
```

This is intentional. Web/WASM offers weaker obfuscation than native binaries (WASM is
reasonably decompilable), and demos or jam builds are typically short-lived projects where
IP protection matters less than reach and frictionless play.

**The transpiler is designed to not interfere with this split.** Because `gd2rust` only
adds a GDExtension alongside the project — it does not modify `.gd` source files or the
scene tree — the same project can export to web using vanilla GDScript while native builds
swap in the compiled Rust extension.

WASM output is tracked as a future stretch goal (see `docs/roadmap.md`) for cases where a
team explicitly wants the same Rust logic on all platforms. The pipeline stages (Lexer,
Parser, Type Inferrer, Code Gen) are platform-agnostic; only the Project Emitter and build
configuration need changes for a WASM target.

---

## Target Audience

Game developers who:

1. Ship commercial Godot 4 titles and want to protect proprietary logic from casual extraction
2. Have identified GDScript hot paths that need native-speed execution
3. Are comfortable with Rust (or want to learn it in a Godot context)

You do **not** need to be a Rust expert to use `gd2rust` — the generated code is idiomatic
`gdext` and the transpiler handles all the boilerplate. However, you will need to read and
occasionally edit the output, so basic Rust literacy is assumed.

---

## High-Level Pipeline

```
  .gd file(s)
      │
      ▼
  ┌─────────┐
  │  Lexer  │  tokenize; handle indentation (INDENT / DEDENT tokens)
  └────┬────┘
       │ token stream
       ▼
  ┌──────────┐
  │  Parser  │  produce untyped AST
  └────┬─────┘
       │ AST
       ▼
  ┌───────────────┐
  │ Type Inferrer │  resolve / infer Rust types for every node
  └──────┬────────┘
         │ typed AST
         ▼
  ┌───────────────┐
  │  Code Gen     │  emit Rust source using gdext patterns
  └──────┬────────┘
         │ Rust source files
         ▼
  ┌─────────────────┐
  │ Project Emitter │  write Cargo.toml, lib.rs, .gdextension manifest
  └─────────────────┘
         │
         ▼
  Cargo workspace  ──►  cargo build  ──►  .dll / .so
```

---

## Output Structure

For a project containing `player.gd` and `enemy.gd`, the emitter produces:

```
my_game_ext/
├── Cargo.toml          # workspace root
├── my_game_ext.gdextension
├── player/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs      # Player struct + impls
└── enemy/
    ├── Cargo.toml
    └── src/
        └── lib.rs      # Enemy struct + impls
```

Each crate is a `cdylib` that re-exports its class through the workspace's root `lib.rs`
via a `gdext` entry point macro.

---

## Quick Example

**Input** (`player.gd`):

```gdscript
extends CharacterBody2D

@export var speed: float = 200.0

func _physics_process(delta: float) -> void:
    var direction := Input.get_axis("move_left", "move_right")
    velocity.x = direction * speed
    move_and_slide()
```

**Output** (`player/src/lib.rs`):

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base = CharacterBody2D)]
pub struct Player {
    #[export]
    speed: f64,
    base: Base<CharacterBody2D>,
}

#[godot_api]
impl ICharacterBody2D for Player {
    fn init(base: Base<CharacterBody2D>) -> Self {
        Self { speed: 200.0, base }
    }

    fn physics_process(&mut self, delta: f64) {
        let direction = Input::singleton()
            .get_axis("move_left".into(), "move_right".into());
        self.base_mut().set_velocity(Vector2::new(direction * self.speed as f32, 0.0));
        self.base_mut().move_and_slide();
    }
}
```
