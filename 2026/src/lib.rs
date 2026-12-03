use clap::Parser;

#[derive(Parser)]
struct Cli {
    /// The path to the file to read
    path: std::path::PathBuf,
}

/// Reads the file given as the first command-line argument and returns its contents.
pub fn read_input() -> String {
    let args = Cli::parse();
    std::fs::read_to_string(&args.path)
        .expect("Could not read file")
        .trim_end()
        .to_string()
}
