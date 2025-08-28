use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(author = "mbithi")]
pub struct Args {
    #[arg(short, long, help = "a file containing your refresh token (required)")]
    pub config: String,
    #[command(subcommand)]
    pub commands: Option<ArgCommands>,
}

#[derive(Subcommand, Debug)]
pub enum ArgCommands {
    /// Edit Mode
    Edit,
    /// Withdraw your funds
    Withdraw,
}
