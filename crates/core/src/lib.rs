//! Pure rules: no clock, no network, no storage. The same input always gives the same result.
pub mod day;
pub mod facts;
pub mod geo;
pub mod habits;
pub mod samples;
pub mod segment;
pub mod sim;
pub mod time;

/// Raise this when rules change, so saved days are worked out again.
pub const RULES_VERSION: i64 = 2;
