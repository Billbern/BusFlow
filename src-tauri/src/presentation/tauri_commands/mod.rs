pub mod app_state;
pub mod business_cmd;
pub mod customer_cmd;
pub mod document_cmd;
pub mod payment_cmd;
pub mod product_cmd;
pub mod search_cmd;
pub mod settings_cmd;
pub mod stock_cmd;
pub mod trace_cmd;
pub mod backup_cmd;
pub mod pdf_cmd;

pub use app_state::AppState;

use crate::application::commands::CommandResult;
use tauri::State;
