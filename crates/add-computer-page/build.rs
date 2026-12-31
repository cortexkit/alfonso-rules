//! Checks the page's words in every language and generates typed functions.

use std::{env, error::Error, fs, path::Path};

use sentences_build::{Folder, Schema, Sources, build, shared_terms};

fn main() -> Result<(), Box<dyn Error>> {
    let words = Path::new("words");
    let shared = shared_terms();
    println!("cargo::rerun-if-changed={}", words.display());
    println!("cargo::rerun-if-changed={}", shared.display());
    let table = build(&Sources {
        terms: vec![shared, words.join("terms")],
        folders: vec![Folder {
            path: words.join("add"),
            name: "add".to_owned(),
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
    let out = env::var("OUT_DIR")?;
    fs::write(Path::new(&out).join("words.rs"), table.source())?;
    Ok(())
}
