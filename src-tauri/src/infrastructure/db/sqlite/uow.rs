// Unit of Work entry point. The `SqliteUow` and `SqliteTxContext` types are
// defined in `repositories.rs` alongside the repository implementations; this
// module exists as a namespace boundary for the UoW port.

pub use crate::infrastructure::db::sqlite::repositories::SqliteUow;
