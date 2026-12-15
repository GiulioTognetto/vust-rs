use crate::reactivity::DirtyMask;

/// Indica quale parte di un nodo DOM reale deve essere aggiornata da un `Binding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingTarget {
    /// Aggiorna `node.set_text_content(...)` su un nodo commento/testo.
    Text,
    /// Aggiorna un attributo HTML (`el.set_attribute(name, ...)`).
    Attribute(&'static str),
    /// Aggiorna un attributo booleano (es. `:disabled`, `:checked`): rimuove l'attributo se `"false"` o vuoto.
    BooleanAttribute(&'static str),
}

/// Collega uno o più campi dello `State` a un singolo nodo dinamico.
pub struct Binding<S> {
    /// Indice nell'array piatto dei nodi dinamici estratti al mount.
    pub node_index: usize,
    /// Target DOM da aggiornare.
    pub target: BindingTarget,
    /// Maschera dei bit dei campi da cui dipende questa espressione.
    pub mask: DirtyMask,
    /// Funzione pura che calcola il valore aggiornato leggendo `&S`.
    pub eval: fn(&S) -> String,
}