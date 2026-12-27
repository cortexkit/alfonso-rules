//! A folder without a list becomes functions. `tests/page` is such a folder, and `words.rs` in it is what a build writes for it. The
//! test program `page` compiles and calls them.

use sentences_build::{Folder, Schema, Sources, build};

use crate::{folder, same_as_file};

#[test]
fn the_functions_are_those_of_the_files() {
    let built = build(&Sources {
        terms: vec![folder("terms")],
        folders: vec![Folder {
            path: folder("page"),
            name: "page".to_owned(),
            schema: Schema::FromEnglish,
        }],
        names: Vec::new(),
    });
    let source = built
        .unwrap_or_else(|problems| panic!("{problems:#?}"))
        .source();
    assert!(
        same_as_file(&folder("page/words.rs"), &source),
        "run this test with UPDATE=1 and read what changed in tests/page/words.rs"
    );
}

#[test]
fn a_shared_choice_crosses_folders_but_a_partial_language_does_not() {
    let area = |name: &str, path: &str| Folder {
        path: folder(path),
        name: name.to_owned(),
        schema: Schema::FromEnglish,
    };
    let mut sources = Sources {
        terms: vec![folder("terms")],
        folders: vec![area("page", "page"), area("extra", "page/extra")],
        names: Vec::new(),
    };
    let source = build(&sources).unwrap().source();
    assert_eq!(source.matches("pub enum Device").count(), 1);
    assert_eq!(source.matches("device: super::Device").count(), 3);

    sources.folders.push(area("missing", "page/missing"));
    let problems = build(&sources).unwrap_err();
    let [problem] = problems.as_slice() else {
        panic!("{problems:?}")
    };
    assert_eq!(problem.at.file, folder("page/missing/tr.ftl"));
    assert_eq!(problem.at.line, 1);
    assert!(problem.says.ends_with("missing: first, second"));
}
