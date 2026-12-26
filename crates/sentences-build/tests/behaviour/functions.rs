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
