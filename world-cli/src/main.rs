//! World CLI — inspect and validate effect journals.

mod commands;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "world", about = "World effect journal tooling")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Journal operations
    Journal {
        #[command(subcommand)]
        command: JournalCommands,
    },
}

#[derive(Subcommand)]
enum JournalCommands {
    /// Print summary information about a journal file
    Info {
        /// Path to JSON-lines journal file
        path: PathBuf,
    },
    /// Dump all journal entries as formatted JSON
    Dump {
        /// Path to JSON-lines journal file
        path: PathBuf,
    },
    /// Validate journal integrity hashes
    Validate {
        /// Path to JSON-lines journal file
        path: PathBuf,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Journal { command } => match command {
            JournalCommands::Info { path } => commands::journal_info(&path)?,
            JournalCommands::Dump { path } => commands::journal_dump(&path)?,
            JournalCommands::Validate { path } => commands::journal_validate(&path)?,
        },
    }

    Ok(())
}
