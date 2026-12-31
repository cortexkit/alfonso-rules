//! Every text as a person reads it: `tests/pages` has a file for each part and each language. A setting stands above its choices, with the
//! published English beside each line. What only an older version of the part says stands below the newest texts of the setting.
//!
//! After a change of words, run this test with `UPDATE=1` and read what changed in the files.

use std::{collections::BTreeMap, collections::BTreeSet, fmt::Write as _, fs, path::Path};

use sentences::Language;

use crate::{Kind, needed};

#[test]
fn pages() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pages");
    let update = std::env::var_os("UPDATE").is_some();
    let mut pages: BTreeMap<String, String> = BTreeMap::new();
    let mut needed = needed();
    let mut places = BTreeMap::new();
    for (at, one) in needed.iter().enumerate() {
        let place = (one.part.clone(), one.path.clone());
        places.entry(place).or_insert(at);
    }
    needed.sort_by_key(|one| places.get(&(one.part.clone(), one.path.clone())).copied());
    for language in Language::ALL {
        let mut before = None;
        for (at, one) in needed.iter().enumerate() {
            let name = format!("{}.{}.txt", one.part, language.tag());
            let page = pages.entry(name).or_default();
            let place = (one.part.as_str(), one.path.as_str());
            if before != Some(place) {
                let above = if page.is_empty() { "" } else { "\n" };
                let path = if one.path.is_empty() {
                    "groups"
                } else {
                    &one.path
                };
                writeln!(page, "{above}{path}").unwrap();
                before = Some(place);
            }
            let is_same = |other: &&crate::Text| {
                (&other.part, other.kind, &other.path, &other.english)
                    == (&one.part, one.kind, &one.path, &one.english)
            };
            let label = match one.kind {
                Kind::Choice => "    - ".to_owned(),
                Kind::Safety => {
                    if needed[..at].iter().any(|other| is_same(&other)) {
                        continue;
                    }
                    let levels: Vec<&str> = needed
                        .iter()
                        .filter(is_same)
                        .map(|one| one.of.as_str())
                        .collect();
                    format!("    {}: ", levels.join(", "))
                }
                _ => "    ".to_owned(),
            };
            let label = if one.is_older {
                format!("{label}older: ")
            } else {
                label
            };
            let said = one.said(language);
            if language == Language::English || said == one.english {
                writeln!(page, "{label}{said}").unwrap();
            } else {
                writeln!(page, "{label}{said} | {}", one.english).unwrap();
            }
        }
    }
    if update {
        fs::remove_dir_all(&folder).ok();
        fs::create_dir_all(&folder).unwrap();
        for (name, page) in &pages {
            fs::write(folder.join(name), page).unwrap();
        }
    }
    let mut other = Vec::new();
    for (name, page) in &pages {
        if fs::read_to_string(folder.join(name)).ok().as_ref() != Some(page) {
            other.push(name.as_str());
        }
    }
    assert!(
        other.is_empty(),
        "other words than on the recorded pages (UPDATE=1 writes them anew): {other:?}"
    );
    let files: BTreeSet<String> = fs::read_dir(&folder)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    assert!(
        files.iter().eq(pages.keys()),
        "a page that no part has any more: {files:?}"
    );
}
