/// Bitmask a 64 bit usata per tracciare quali campi dello `State` sono cambiati.
/// Ogni campo della struct `State` occupa una posizione binaria:
/// - campo 0 -> `1 << 0` (0b0001)
/// - campo 1 -> `1 << 1` (0b0010)
/// - campo 2 -> `1 << 2` (0b0100)
/// Fino a 64 campi tracciabili in un singolo intero senza allocazioni sull'heap.
pub type DirtyMask = u64;

/// Costante che indica l'assenza di modifiche.
pub const CLEAN_MASK: DirtyMask = 0;

/// Costante che indica che tutti i campi vanno considerati sporchi (usata al primo render).
pub const ALL_DIRTY_MASK: DirtyMask = u64::MAX;

/// Contratto implementato dallo stato di ogni componente (manualmente o tramite `#[derive(State)]`).
pub trait ReactiveState: 'static {
    /// Restituisce la bitmask dei campi modificati dall'ultimo ciclo di sincronizzazione.
    fn dirty_flags(&self) -> DirtyMask;

    /// Azzera tutti i flag dopo che il renderer ha applicato gli aggiornamenti al DOM.
    fn clear_dirty(&mut self);
}

/// Implementazione no-op per componenti senza stato (`type State = ()`).
impl ReactiveState for () {
    #[inline]
    fn dirty_flags(&self) -> DirtyMask {
        CLEAN_MASK
    }

    #[inline]
    fn clear_dirty(&mut self) {}
}