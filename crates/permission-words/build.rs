//! Checks the complete set of page words and writes the typed functions.

use std::{env, error::Error, fs, path::Path};

use sentences_build::{Folder, Schema, Sources, build, shared_terms};

fn main() -> Result<(), Box<dyn Error>> {
    let words = Path::new("words");
    let shared = shared_terms();
    println!("cargo::rerun-if-changed={}", words.display());
    println!("cargo::rerun-if-changed={}", shared.display());
    let sources = Sources {
        terms: vec![shared],
        folders: ["permissions", "history", "folders"]
            .into_iter()
            .map(|name| Folder {
                path: words.join(name),
                name: name.to_owned(),
                schema: Schema::FromEnglish,
            })
            .collect(),
        names: Vec::new(),
    };
    let table = build(&sources).map_err(|problems| {
        problems
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    fs::write(
        Path::new(&env::var("OUT_DIR")?).join("words.rs"),
        table.source(),
    )?;
    Ok(())
}
