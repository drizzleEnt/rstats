use clap::Parser;
use std::fs;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to file
    #[arg(short, long)]
    path: String,

    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    
    if args.verbose {
        println!("rstats starting ...");
    }

    let text = fs::read_to_string(&args.path)?;

    println!("text: {}", text.len());
    Ok(())
}
