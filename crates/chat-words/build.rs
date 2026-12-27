//! Checks the chat word files and compiles them to typed renderers.

use std::{env, error::Error, fs, path::Path};

use sentences_build::{Folder, Schema, Sources, build, shared_terms};

mod known;

fn main() -> Result<(), Box<dyn Error>> {
    let words = Path::new("words");
    let shared = shared_terms();
    println!("cargo::rerun-if-changed={}", words.display());
    println!("cargo::rerun-if-changed={}", shared.display());
    let sources = Sources {
        terms: vec![shared, words.join("times/terms")],
        folders: ["facts", "times", "rows", "steps", "served", "list"]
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
    let out = env::var("OUT_DIR")?;
    fs::write(Path::new(&out).join("words.rs"), table.source())?;
    fs::write(
        Path::new(&out).join("served.rs"),
        known::emit(&words.join("served/known.json"))?,
    )?;
    Ok(())
}
