pub mod cli;
pub mod json;

// Re-export main functions for library use
pub use cli::Args;
pub use json::{print_json, query_json, read_json, read_json_from_stdin, read_json_input};
