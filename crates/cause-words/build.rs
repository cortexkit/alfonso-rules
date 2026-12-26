//! Checks the words and writes them as a table.

use std::{env, error::Error, fs, path::Path, process::exit};

#[path = "src/listed.rs"]
#[allow(dead_code)]
mod listed;
#[path = "src/lists.rs"]
mod lists;
#[path = "build/words.rs"]
mod words;

fn main() -> Result<(), Box<dyn Error>> {
    let terms = sentences_build::shared_terms();
    println!("cargo::rerun-if-changed=words");
    println!("cargo::rerun-if-changed={}", terms.display());
    let out = env::var("OUT_DIR")?;
    let with_example = env::var_os("CARGO_FEATURE_EXAMPLE").is_some();
    match words::build(Path::new("words"), terms, with_example) {
        Ok(built) => {
            fs::write(Path::new(&out).join("words.rs"), built.table.source())?;
            fs::write(Path::new(&out).join("names.txt"), built.names)?;
            fs::write(
                Path::new(&out).join("lists.rs"),
                format!("&{:?}", built.lists),
            )?;
        }
        Err(problems) => {
            for problem in problems {
                println!("cargo::error={problem}");
            }
            exit(1);
        }
    }
    Ok(())
}
