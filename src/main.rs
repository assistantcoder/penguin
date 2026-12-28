use clap::{Parser, Subcommand};
mod collector;
#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    commands: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    ///run all your penguin scripts on .pn files with no build need
    Run { path: String },
    ///build all your penguin scripts on .pn files
    Build {
        path: String,
        #[arg(short, long)]
        ir_emit: bool,
    },
    ///check all your penguin scripts on .pn files
    Check { path: String },
}
fn main() {
    let cli = Cli::parse();
    match cli.commands {
        Commands::Build { path, ir_emit } => collector::build(path, ir_emit),
        Commands::Check { path } => collector::check(path),
        _ => todo!(),
    }
}
