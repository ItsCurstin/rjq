use clap::Parser;

/// rjq CLI
#[derive(Parser, Debug)]
#[command(name = "rjq")]
#[command(about = "A mini JSON query CLI that supports file input or stdin", long_about = None)]
pub struct Args {
    /// Path to the JSON file (if not provided, reads from stdin)
    #[arg(short, long)]
    pub file: Option<String>,

    /// Query path, e.g., .name or .languages[0]
    #[arg(short, long)]
    pub query: Option<String>,

    /// Disable pretty-printing (optional)
    #[arg(long)]
    pub no_pretty: bool,
}
