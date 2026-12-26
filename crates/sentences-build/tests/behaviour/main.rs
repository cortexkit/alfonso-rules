//! What the crate promises: what stops a build, what a table says, and the functions for a folder without a list.

mod functions;
mod refused;
mod said;

use std::{
    fs,
    path::{Path, PathBuf},
};

fn folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(name)
}

/// Compares with the file, or writes it if the variable `UPDATE` is set. Whoever does that reads the difference
/// afterwards.
fn same_as_file(path: &Path, now: &str) -> bool {
    if std::env::var_os("UPDATE").is_some() {
        fs::write(path, now).unwrap();
    }
    fs::read_to_string(path).is_ok_and(|before| before == now)
}
