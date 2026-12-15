# Vust — Vue-inspired WebAssembly Framework for Rust

> ⚠️ **Warning**: This is just a project created for fun in a single evening; do not use it in production.

**Vust** (`vust`) is a Vue.js-inspired WebAssembly web framework written in Rust. Unlike existing Rust frontend frameworks (Leptos, Dioxus, Yew) that rely on fine-grained signal closures, runtime dependency graphs, or full Virtual DOM diffing, Vust models components around **explicit Rust traits**, **typed contiguous state structs**, and **compile-time bitmask dirty-tracking**.

## Core Philosophy

- **Zero closure/clone hell**: Event handlers receive `&mut Self::State` directly from the runtime; they never capture cloned `Signal`s or `Rc`/`Arc` handles.
- **Explicit SFC-like separation via Traits**: Every component implements a single trait with three distinct methods: `script` (state initialization & logic), `template` (declarative view reading `&Self::State`), and `style` (scoped CSS).
- **Compile-time over runtime**: Static HTML cloning (`<template>`), direct node indexing (`Vec<web_sys::Node>`), and O(1) bitmask checks (`dirty_flags: u64`) replace runtime VDOM diffing and heap-allocated subscriber graphs.

## Architecture

This repository is a multi-crate Cargo workspace:

```
vust/
├── Cargo.toml              # Workspace root & shared dependencies
├── rust-toolchain.toml     # Pinned stable toolchain + wasm32-unknown-unknown
├── crates/
│   ├── vust/               # Umbrella crate (`use vust::prelude::*;`, `mount_to_body`)
│   ├── vust-core/          # Pure Rust core: `Component` trait, `ReactiveState`, `View`, bitmask & scheduler. NO `web-sys` dependencies.
│   ├── vust-macro/         # `proc-macro = true`: `#[component]`, `view!`, `scoped_css!`, `#[derive(ReactiveState)]`
│   └── vust-dom/           # Browser WASM backend (`web-sys`, `wasm-bindgen`): `<template>` cloning, DOM patching, scoped style injection
└── examples/               # Runnable demo apps & E2E verification
```

### Strict Dependency Boundaries

- **`vust-core`** MUST remain platform-agnostic (zero `wasm-bindgen` or `web-sys` dependencies) so all reactivity, bitmask, and lifecycle logic can be tested natively with `cargo test`.
- **`vust-macro`** ONLY contains procedural macros and compile-time codegen (`syn`, `quote`, `proc-macro2`).
- **`vust-dom`** handles all browser FFI, `<template>` instantiation, event listener binding, and DOM mutations.

## Quick Start

### Prerequisites

- Rust 1.80+ with `wasm32-unknown-unknown` target
- `cargo install wasm-bindgen-cli` (for manual builds)

### Create a new project

```bash
cargo new my-vust-app
cd my-vust-app
```

Add to `Cargo.toml`:

```toml
[dependencies]
vust = { path = "../path/to/vust-rs/crates/vust" }
wasm-bindgen = "0.2"
```

### Write your first component (`src/main.rs`)

```rust
use vust::prelude::*;

pub struct Counter;

#[state]
pub struct CounterState {
    count: i32,
    step: i32,
}

impl CounterState {
    pub fn increment(&mut self) {
        self.set_count(self.count + self.step);
    }

    pub fn decrement(&mut self) {
        self.set_count(self.count - self.step);
    }

    pub fn reset(&mut self) {
        self.set_count(0);
        self.set_step(1);
    }
}

#[component]
impl Component for Counter {
    type State = CounterState;

    fn script(_props: Self::Props) -> Self::State {
        CounterState { count: 0, step: 1 }
    }

    fn template(state: &Self::State) -> View<Self::State> {
        view! {
            main.card {
                h1 { "Vust Counter" }
                p.readout { "Count: " strong { state.count } }
                p.preview { "Next step: " (state.count + state.step) }

                div.controls {
                    button [on_click = CounterState::increment] { "+" }
                    button [on_click = CounterState::decrement] { "-" }
                    button.secondary [on_click = CounterState::reset] { "Reset" }
                }
            }
        }
    }

    fn style() -> &'static str {
        scoped_css! {
            ".card" {
                font_family: "system-ui, sans-serif",
                max_width: 340 px,
                margin: "4rem auto",
                padding: 1.5 rem,
                border_radius: 12 px,
                background: "#f3efe6",
                color: "#16130f",
                box_shadow: "0 4px 16px rgba(0, 0, 0, 0.08)",
            }
            h1 { margin: "0 0 1rem", font_size: 1.4 rem }
            ".readout" { font_size: 1.25 rem, margin: "0.5rem 0" }
            ".controls" { display: flex, gap: 0.5 rem, margin_top: 1 rem }
            button {
                flex: 1, padding: "0.5rem 0.75rem", font_size: 1 rem,
                font_weight: 600, border: none, border_radius: 8 px,
                background: "#d45d2a", color: "#faf8f5", cursor: pointer
            }
            "button.secondary" { background: "#c24e43" }
        }
    }
}

fn main() {
    vust::app!(Counter);
}
```

### Run with built-in dev server

```bash
cargo run
```

This compiles the WASM module, generates JS bindings via `wasm-bindgen`, and serves everything at `http://127.0.0.1:8080`.

### Build for production

```bash
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --out-dir ./dist --web target/wasm32-unknown-unknown/release/my_app.wasm
```

Then serve the `dist/` folder with any static file server.

## Component API

### `#[state]` — Reactive State

```rust
#[state]
pub struct MyState {
    pub count: i32,        // Field becomes reactive
    pub name: String,      // All fields are reactive by default
}
```

The macro generates:
- Getters: `self.count() -> i32`
- Setters: `self.set_count(val)` (sets dirty bit automatically)
- Dirty mask constants: `MyState::MASK_COUNT`, `MyState::MASK_NAME`

### `#[component]` — Component Definition

```rust
#[component]
impl Component for MyComponent {
    type Props = ();
    type State = MyState;

    fn script(_props: Self::Props) -> Self::State { MyState { count: 0, name: "".into() } }

    fn template(state: &Self::State) -> View<Self::State> { view! { ... } }

    fn style() -> &'static str { scoped_css! { ... } }
}
```

### `view!` — Template Syntax

```rust
view! {
    div.container {
        h1 { "Title" }
        p { "Static text " strong { state.dynamic_value } }
        ul {
            for item in state.items {
                li { (item) }
            }
        }
        input [
            r#type = "text",
            bind_value = state.input_value,
            on_input = MyState::on_input,
        ];
    }
}
```

**Supported features:**
- Element tags: `div`, `span`, `button`, `input`, etc.
- Classes: `div.my-class { ... }`
- IDs: `div#my-id { ... }`
- Static attributes: `input [type = "text"];`
- Dynamic attributes: `input [bind_value = state.value];`
- Boolean attributes: `input [bool_disabled = state.is_disabled];`
- Event handlers: `button [on_click = MyState::handle_click] { "Click" }`
- Event modifiers: `button [on_click.prevent = ...]`, `on_click.stop`, `on_click.once`, `on_click.capture`
- Text interpolation: `p { "Hello " strong { state.name } "!" }`
- Expression interpolation: `p { "Count: " (state.count + 1) }`
- Conditionals: `if state.show { div { "Visible" } } else { div { "Hidden" } }`
- Loops: `for item in state.items { li { (item) } }`

### `scoped_css!` — Scoped Styles

```rust
fn style() -> &'static str {
    scoped_css! {
        ".card" { max_width: 340 px, margin: "2rem auto" }
        h1 { font_size: 1.5 rem }
        "button.primary" { background: "#007bff" }
    }
}
```

Generates deterministic `[data-v-<hash>]` attribute selectors for style encapsulation.

## Dev Server (`vust-server`)

The `vust::app!` macro uses `vust-server` when compiling for non-WASM targets:

- Compiles `wasm32-unknown-unknown` automatically
- Runs `wasm-bindgen` with `--target web`
- Serves files from `<package_dir>/vust-dist/` (containing `index.html`, `*.js`, `*.wasm`)
- Adds proper headers: `Content-Length`, `Content-Type: application/wasm`, `Access-Control-Allow-Origin: *`

## Testing

```bash
# Native unit tests (vust-core)
cargo test -p vust-core

# Macro syntax tests (trybuild)
cargo test -p vust-macro

# WASM target check
cargo check -p vust-dom --target wasm32-unknown-unknown

# Full workspace check
cargo check --workspace
```

## Design Principles

| Principle | Implementation |
|-----------|----------------|
| **Explicit state** | Plain `struct` with `#[derive(ReactiveState)]`, no signals |
| **No VDOM** | Static HTML template + indexed dynamic nodes + bitmask |
| **Compile-time CSS** | `scoped_css!` macro generates scoped selectors at build time |
| **Zero-cost abstractions** | Macros expand to typed `View`, `Binding`, `EventHandler` structs |
| **Platform-agnostic core** | `vust-core` compiles on stable Rust without `web-sys` |

## License

MIT OR Apache-2.0