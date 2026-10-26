use clap::Parser;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "joaju-chem",
    about = "Chemical structure and SMILES depiction engine for Typst and SVG in Rust",
    version
)]
struct Cli {
    /// Input file containing SMILES or code block (reads from stdin if omitted or '-')
    #[arg(value_name = "INPUT")]
    input: Option<PathBuf>,

    /// Output SVG file path (writes to stdout if omitted or '-')
    #[arg(short, long, value_name = "OUTPUT")]
    output: Option<PathBuf>,

    /// Target engine format ('openchemlib' or 'openbabel')
    #[arg(short, long, value_name = "ENGINE")]
    engine: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let raw = match cli.input.as_deref() {
        Some(p) if p != std::path::Path::new("-") => fs::read_to_string(p)?,
        _ => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            buf
        }
    };

    let (_fmt, svg) =
        joaju_chem::render_chem(&raw, cli.engine.as_deref()).map_err(io::Error::other)?;

    match cli.output.as_deref() {
        Some(p) if p != std::path::Path::new("-") => fs::write(p, &svg)?,
        _ => {
            io::stdout().write_all(svg.as_bytes())?;
            io::stdout().flush()?;
        }
    }

    Ok(())
}
