use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(author = "mbithi")]
pub struct Args {
    #[arg(short, long, help = "a file containing your refresh token (required)")]
    pub config: Option<String>,
    #[arg(short, long, help = "sleep seconds")]
    pub sleep: Option<u32>,
    #[command(subcommand)]
    pub commands: Option<ArgCommands>,
}

#[derive(Subcommand, Debug)]
pub enum ArgCommands {
    /// Edit Mode
    Edit,
    /// Withdraw your funds
    Withdraw,
    /// Signup
    Signup {
        #[arg(long, help = "Email Address")]
        email: String,
        #[arg(long, help = "Password to login with")]
        password: String,
        #[arg(long, short, help = "Save refresh token to a file")]
        token_file: String,
    },
    /// Email Login
    Login {
        #[arg(long, help = "Email Address")]
        email: String,
        #[arg(long, help = "Password to login with")]
        password: String,
        #[arg(long, short, help = "Save refresh token to a file")]
        token_file: String,
    },
}
