//! "This goes on by itself": people wait because of these words, and where they don't stand people send again.

use std::{fs, path::Path};

use sentences::Language;

/// The causes for which the program has recorded that it goes on without the person.
const GOES_ON: [&str; 8] = [
    "model_list_waits",
    "no_network",
    "program_starting",
    "restarting",
    "waits_for_account",
    "waits_for_place",
    "waits_for_plan",
    "waits_for_sign_in",
];

/// The phrases that promise within a sentence of their own that something goes on by itself. What they wait for is recorded, too.
const PROMISED: [&str; 4] = [
    "change_waits_more",
    "spend_limit_too_little_left_more",
    "work_waits_for_any_room_more",
    "work_waits_for_room_more",
];

/// Automations itself goes on with this one, as soon as the package that the sentence names is there.
const GOES_ON_WITH_ITS_PACKAGE: (&str, &str) = ("basal", "restore_waits_for_package");

/// The one form that a language has for it.
fn goes_on(language: Language) -> &'static str {
    match language {
        Language::English => "This goes on by itself",
        Language::Turkish => "bu kendiliğinden devam edecek",
        Language::Spanish => "Esto continuará por sí solo",
        Language::German => "Das geht von selbst weiter",
        Language::French => "Cela continuera tout seul",
        Language::SimplifiedChinese => "会自动继续",
    }
}

#[test]
fn only_what_is_recorded_as_waiting_says_that_it_goes_on_by_itself() {
    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pages");
    for language in Language::ALL {
        let end = format!(".{}.txt", language.tag());
        let mut waiting = Vec::new();
        for page in fs::read_dir(&pages).unwrap() {
            let path = page.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            let Some(module) = name.strip_suffix(&end) else {
                continue;
            };
            let page = fs::read_to_string(&path).unwrap();
            for cause in page.trim_end().split("\n\n") {
                if cause == "Phrases" {
                    continue;
                }
                let (code, forms) = cause.split_once('\n').unwrap();
                if code
                    .strip_suffix(" (sentence)")
                    .is_some_and(|code| PROMISED.contains(&code))
                {
                    continue;
                }
                if (module, code) == GOES_ON_WITH_ITS_PACKAGE {
                    continue;
                }
                let waits = module == "llm-runner" && GOES_ON.contains(&code);
                for line in forms.lines() {
                    // What to do and the like stand deeper. They never promise it.
                    let is_sentence = !line.starts_with("        ");
                    let says = line.contains(goes_on(language));
                    assert_eq!(
                        says,
                        waits && is_sentence,
                        "{language:?} {module}/{code}: {line}"
                    );
                }
                if waits {
                    waiting.push(code.to_owned());
                }
            }
        }
        assert_eq!(waiting, GOES_ON, "{language:?}");
    }
}
