use clap::{Parser, Subcommand, builder};
mod collector;
#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    commands: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    ///run all your penguinos scripts on .pnos files with no build need
    Run { path: String },
    ///build all your penguinos scripts on .pnos files
    Build {
        path: String,
        #[arg(short, long)]
        ir_emit: bool,
    },
    ///check all your penguinos scripts on .pnos files
    Check { path: String },
}
fn main() {
    let cli = Cli::parse();
    println!("{cli:?}");
    match cli.commands {
        Commands::Build { path, ir_emit } => collector::build(path, ir_emit),
        _ => todo!(),
    }
}
