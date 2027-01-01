//! The recorded answers of the three services.

use std::path::PathBuf;

use serde_json::Value;

pub const REGISTRY: &str = "mail-assignments-v1-lift";
/// The same answers, as a paired phone gets them.
pub const FROM_A_PHONE: &str = "mail-assignments-phone-v1";
pub const GMAIL: &str = "mail-source-v1-pretag";
pub const APPLE: &str = "shared-cereb-mail-source-v1";

pub fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

fn read(path: PathBuf) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// Every recording of one folder that is a file of its own.
pub fn all(name: &str) -> Vec<(String, Value)> {
    let mut all: Vec<_> = std::fs::read_dir(folder(name))
        .unwrap()
        .map(|file| file.unwrap().path())
        .filter(|path| path.extension().is_some_and(|end| end == "json"))
        .map(|path| {
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            (name, read(path))
        })
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

/// An answer of Fonsos and Projects.
pub fn registry(name: &str) -> Value {
    read(folder(REGISTRY).join(format!("{name}.json")))
}

/// The body of an answer of Service Connections.
pub fn gmail(name: &str) -> Value {
    read(folder(GMAIL).join(format!("{name}.json")))["reply"]["body"].clone()
}

/// Everything that Browser and Computer Use was asked by an app.
pub fn apple(file: &str) -> Vec<Value> {
    let all: Vec<Value> =
        serde_json::from_value(read(folder(APPLE).join(format!("{file}.json")))).unwrap();
    all.into_iter()
        .filter(|sample| sample["caller"] == "desktop")
        .collect()
}

pub fn apple_reply(file: &str, case: &str) -> Value {
    apple(file)
        .into_iter()
        .find(|sample| sample["case"] == case)
        .unwrap_or_else(|| panic!("{case}"))["reply"]
        .clone()
}

pub fn matching() -> Value {
    read(folder("matching.json"))
}
