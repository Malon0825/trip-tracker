//! Storage and everything the app can do. One entry point, `App::api`, serves the screens, the background job and the PC test server.
pub mod ai;
mod api;
pub mod backup;
pub mod crypt;
mod db;
pub mod logs;
pub mod places;
pub mod sync;
pub use db::{App, R};
