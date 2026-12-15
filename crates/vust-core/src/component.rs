use crate::reactivity::ReactiveState;
use crate::view::View;

/// Trait fondamentale di Vust: modella un Single-File Component in Rust puro.
pub trait Component: Sized + 'static {
    /// Proprietà passate dal componente genitore.
    type Props: Default + 'static;

    /// Struttura dello stato reattivo del componente.
    type State: ReactiveState;

    /// Inizializza lo stato del componente a partire dalle `Props`.
    fn script(props: Self::Props) -> Self::State;

    /// Descrive l'albero dichiarativo leggendo lo stato immutabile.
    fn template(state: &Self::State) -> View<Self::State>;

    /// Restituisce il foglio di stile (globale o scoped) del componente.
    fn style() -> &'static str {
        ""
    }
}

/// Calcola a compile-time un hash FNV-1a a 32 bit dal nome del componente
/// per generare attributi di scoping deterministici (es. `data-v-8f3a1c2b`).
pub const fn scope_hash(type_name: &str) -> u32 {
    let bytes = type_name.as_bytes();
    let mut hash: u32 = 0x811c_9dc5;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u32;
        hash = hash.wrapping_mul(0x0100_0193);
        i += 1;
    }
    hash
}