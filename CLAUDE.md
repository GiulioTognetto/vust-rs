# CLAUDE.md — Vust Web Framework

## Project Vision
**Vust** (`vust`) is a Vue.js-inspired WebAssembly web framework written in Rust.
Unlike existing Rust frontend frameworks (Leptos, Dioxus, Yew) that rely on fine-grained signal closures, runtime dependency graphs, or full Virtual DOM diffing, Vust models components around **explicit Rust traits**, **typed contiguous state structs**, and **compile-time bitmask dirty-tracking**.

Core philosophy:
- **Zero closure/clone hell:** Event handlers receive `&mut Self::State` directly from the runtime; they never capture cloned `Signal`s or `Rc`/`Arc` handles.
- **Explicit SFC-like separation via Traits:** Every component implements a single trait with three distinct methods: `script` (state initialization & logic), `template` (declarative view reading `&Self::State`), and `style` (scoped CSS).
- **Compile-time over runtime:** Static HTML cloning (`<template>`), direct node indexing (`Vec<web_sys::Node>`), and O(1) bitmask checks (`dirty_flags: u64`) replace runtime VDOM diffing and heap-allocated subscriber graphs.

---

## Workspace Architecture

This repository is a multi-crate Cargo workspace (`edition = "2024"`, `resolver = "2"`):

```text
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

* `vust-core` MUST remain platform-agnostic (zero `wasm-bindgen` or `web-sys` dependencies) so all reactivity, bitmask, and lifecycle logic can be tested natively with `cargo test`.
* `vust-macro` ONLY contains procedural macros and compile-time codegen (`syn`, `quote`, `proc-macro2`).
* `vust-dom` handles all browser FFI, `<template>` instantiation, event listener binding, and DOM mutations.

---

## Core Design & API Conventions

### 1. The `Component` Trait (`vust-core`)

Components are unit structs implementing `vust_core::component::Component`:

```rust
pub trait Component: Sized + 'static {
    type Props: Default + 'static;
    type State: ReactiveState;

    fn script(props: Self::Props) -> Self::State;
    fn template(state: &Self::State) -> View<Self::State>;
    fn style() -> &'static str {
        ""
    }
}

```

### 2. Bitmask Reactivity (`ReactiveState`)

* Component state is a standard Rust `struct` annotated with `#[derive(ReactiveState)]`.
* Each reactive field maps to a bit position (`1 << N`) in a `dirty: u64` bitmask (or `[u64; N]` for >64 fields).
* Generated setters mutate the field and set the corresponding dirty bit (`self.dirty |= 1 << 0`).
* After each event/tick, the runtime checks `state.dirty_flags()`, updates only the bound DOM nodes whose mask intersects `dirty_flags`, and calls `state.clear_dirty()`.

### 3. Template & Scoped CSS Macros (`vust-macro`)

* `view!` parses HTML-like syntax at compile time into:
1. A static HTML template string with comment/element markers for dynamic slots.
2. A flat list of `Binding<Self::State>` (`node_index`, `DirtyMask`, `eval: fn(&S) -> String`).
3. A flat list of `EventHandler<Self::State>` (`node_index`, `event_name`, `callback: fn(&mut S)`).


* `scoped_css!` parses CSS at compile time and appends a deterministic `[data-v-<hash>]` attribute selector to rules.
* `#[component]` on `impl Component for MyComp` computes the component's `ScopeId` hash once so `view!` and `scoped_css!` emit matching scope attributes.

---

## Coding Standards & Rules for AI Assistants

1. **No Signal/Closure Abstractions:** Do not introduce `create_signal`, `Rc<RefCell<...>>`, or Leptos/Solid-style reactive closures into `vust-core`. Keep state mutation explicit via `&mut Self::State`.
2. **Minimize WASM ↔ JS FFI Calls:** Prefer batching DOM updates, cloning static `<template>` elements once, and indexing dynamic nodes in a flat `Vec<web_sys::Node>` rather than repeated `querySelector` or per-field `web-sys` calls.
3. **Clean Code:** Write idiomatic, minimal Rust without redundant comments restating obvious code. Keep public APIs documented with concise doc-comments (`///`).
4. **Testing Discipline:**
* Core state/reactivity changes must include native unit tests in `vust-core` (`cargo test -p vust-core`).
* Macro syntax and error diagnostics must be tested with `trybuild` in `vust-macro/tests/`.
* DOM rendering changes must be verified against `wasm32-unknown-unknown` (`cargo check --target wasm32-unknown-unknown`).



---

## Common Commands

* **Check workspace (native):** `cargo check --workspace`
* **Check WASM target:** `cargo check -p vust-dom --target wasm32-unknown-unknown`
* **Run core unit tests:** `cargo test -p vust-core`
* **Run macro tests:** `cargo test -p vust-macro`
* **Lint:** `cargo clippy --workspace --all-targets`

```

Quando aprirai Claude Code nella directory del progetto, leggerà automaticamente questo file all'avvio di ogni sessione e manterrà coerenza su architettura, confini tra crate e scelte tecniche.