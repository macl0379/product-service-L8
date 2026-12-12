// Product CRUD is now database-backed. Keep AI, health and categories unchanged.
mod catalogue;
mod health;
mod ai;
mod inventory;
mod categories;

pub use catalogue::*;
pub use health::*;
pub use ai::*;
pub use inventory::*;
pub use categories::*;
