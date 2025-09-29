mod cli;
mod json;

use anyhow::Result;
use clap::Parser;
use cli::Args;

fn main() -> Result<()> {
    let args = Args::parse();

    // Read JSON from file or stdin
    let json = json::read_json_input(args.file.as_deref())?;

    // Query JSON
    let result = json::query_json(&json, args.query.as_deref());

    match result {
        Some(value) => json::print_json(value, !args.no_pretty)?,
        None => eprintln!(
            "Error: Query path '{}' not found",
            args.query.as_deref().unwrap_or("")
        ),
    }

    Ok(())
}
