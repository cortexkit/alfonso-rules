//! What stops a build besides the words themselves, which `sentences-build` checks.
//!
//! `tests/refused` has a small `words` folder for each of them, and in `refused.txt` the messages.

use std::{fs, path::Path};

// The crate itself uses the rest of it.
#[allow(dead_code)]
#[path = "../../src/listed.rs"]
pub(crate) mod listed;
#[path = "../../src/lists.rs"]
mod lists;
// The build itself uses the rest of it.
#[allow(dead_code)]
#[path = "../../build/words.rs"]
mod words;

#[test]
fn a_broken_list_is_refused_with_its_line() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/refused");
    let mut wrong = Vec::new();
    let mut count = 0;
    for case in fs::read_dir(tests).unwrap() {
        let path = case.unwrap().path();
        if !path.is_dir() {
            continue;
        }
        let Err(problems) = words::build(&path, sentences_build::shared_terms(), false) else {
            wrong.push(format!("{} isn’t refused", path.display()));
            continue;
        };
        let start = format!("{}/", path.display());
        // A case is only as large as it has to be, so it has no general sentences.
        let said: String = problems
            .iter()
            .map(|problem| format!("{problem}\n").replace(&start, ""))
            .filter(|line| !line.starts_with("general/"))
            .collect();
        let expected = path.join("refused.txt");
        if std::env::var_os("UPDATE").is_some() {
            fs::write(&expected, &said).unwrap();
        }
        if !fs::read_to_string(&expected).is_ok_and(|before| before == said) {
            wrong.push(format!("{}\n{said}", path.display()));
        }
        count += 1;
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(count >= 6);
}
