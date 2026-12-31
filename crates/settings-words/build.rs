//! Checks the words of all settings against the published English and writes them as a table.

use std::{env, error::Error, fs, path::Path, process::exit};

#[path = "build/published.rs"]
mod published;
#[path = "build/words.rs"]
mod words;

fn main() -> Result<(), Box<dyn Error>> {
    let texts = Path::new("fixtures/settings-texts.json");
    let terms = sentences_build::shared_terms();
    for read in [texts, Path::new("words"), Path::new("build"), &terms] {
        println!("cargo::rerun-if-changed={}", read.display());
    }
    let out = env::var("OUT_DIR")?;
    match words::build(Path::new("words"), texts, terms) {
        Ok(source) => fs::write(Path::new(&out).join("words.rs"), source)?,
        Err(problems) => {
            for problem in problems {
                println!("cargo::error={problem}");
            }
            exit(1);
        }
    }
    Ok(())
}
