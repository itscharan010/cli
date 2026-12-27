use clap::Parser;
use std::io::BufRead;
use std::io::BufReader;

#[derive(Parser)]
struct Cli {
    // #[arg(short = 'o', long = "output")]
    pattern: String,
    path: std::path::PathBuf,
}

fn main() -> std::io::Result<()> {
    let args = Cli::parse();
    let file = std::fs::File::open(&args.path)?;
    let mut reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        if line.contains(&args.pattern) {
            println!("{}", line)
        }
    }

    Ok(())
}
