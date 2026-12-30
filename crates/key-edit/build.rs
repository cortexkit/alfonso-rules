//! Check and compile the six languages into the page's words.

use std::{env, error::Error, fs, path::Path};

use sentences_build::{Folder, Schema, Sources, build, shared_terms};

fn main() -> Result<(), Box<dyn Error>> {
    let words = Path::new("words");
    let shared = shared_terms();
    println!("cargo::rerun-if-changed={}", words.display());
    println!("cargo::rerun-if-changed={}", shared.display());
    let table = build(&Sources {
        terms: vec![shared],
        folders: vec![Folder {
            path: words.join("edit"),
            name: "edit".to_owned(),
            schema: Schema::FromEnglish,
        }],
        names: Vec::new(),
    })
    .map_err(|problems| {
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
