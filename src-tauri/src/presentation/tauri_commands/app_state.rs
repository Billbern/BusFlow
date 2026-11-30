use std::sync::RwLock;

/// Holds the active business context for single-business v0.1.
/// Set during first-run setup; read by every business-scoped command.
pub struct AppState {
    pub business_id: RwLock<String>,
}
