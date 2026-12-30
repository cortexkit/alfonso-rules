//! The comparison of what a card allows with what it says.

use card_words::said::{Allowed, LeftOut, Shown, Text, left_out, says_a_part};
use sentences::{Language, Of, Piece, Sentence};

const PLAN: &str = "/home/ada/notes/plan.md";

fn plan() -> Allowed<'static> {
    Allowed {
        paths: vec![PLAN],
        home: Some("/home/ada"),
        ..Allowed::default()
    }
}

fn is_named_by(text: Text<'_>) -> bool {
    let shown = Shown {
        question: vec![text],
        ..Shown::default()
    };
    left_out(&plan(), &shown) == LeftOut::default()
}

fn asks(before: &str, path: &str, after: &str) -> Sentence {
    let words = |text: &str| Piece::Words(text.to_owned());
    let path = Piece::Name {
        text: path.to_owned(),
        of: Of::Address,
        id: None,
    };
    Sentence {
        language: Language::Turkish,
        pieces: vec![words(before), path, words(after)],
    }
}

#[test]
fn a_whole_path_counts_also_with_a_tilde() {
    for text in [
        PLAN,
        "~/notes/plan.md",
        "Juniper wants to read /home/ada/notes/plan.md",
        "Juniper wants to read ~/notes/plan.md",
        "Juniper wants to read “~/notes/plan.md” on studio",
        "/home/ada/other.md\n/home/ada/notes/plan.md",
    ] {
        assert!(is_named_by(Text::Filed(text)), "{text}");
    }
    // In another language the path can stand in the middle, as a piece of its own.
    assert!(is_named_by(Text::Ours(&asks(
        "Juniper, ",
        "~/notes/plan.md",
        " dosyasını okumak istiyor"
    ))));
}

#[test]
fn direction_markup_around_a_rendered_name_is_not_part_of_the_name() {
    let path = "/notes/خطة.md";
    let isolated = format!("\u{2068}{path}\u{2069}");
    let with_its_own_isolate = "\u{2068}/notes/\u{2068}خطة.md\u{2069}";
    let name = asks("", &isolated, "");
    let inside = asks("", with_its_own_isolate, "");
    let extra_space = asks("", &format!("\u{2068}{path} \u{2069}"), "");
    let allowed = Allowed {
        paths: vec![path],
        ..Allowed::default()
    };
    let left = |text| {
        left_out(
            &allowed,
            &Shown {
                question: vec![text],
                ..Shown::default()
            },
        )
        .paths
    };
    assert!(left(Text::Ours(&name)).is_empty());
    assert_eq!(left(Text::Ours(&inside)), [path]);
    assert_eq!(left(Text::Filed(&isolated)), [path]);
    assert_eq!(left(Text::Ours(&extra_space)), [path]);

    let allowed = Allowed {
        paths: vec![&isolated],
        ..Allowed::default()
    };
    let rendered = asks("", &isolated, "");
    let shown = Shown {
        question: vec![Text::Ours(&rendered)],
        ..Shown::default()
    };
    assert_eq!(left_out(&allowed, &shown).paths, [&isolated]);
}

#[test]
fn a_part_of_another_path_or_a_shortened_one_does_not() {
    for text in [
        "",
        "Juniper wants to read a file",
        "Juniper wants to read /home/ada/notes/plan.md.bak",
        "Juniper wants to read /home/ada/notes/plan.md/old",
        "Juniper wants to read /srv/home/ada/notes/plan.md",
        "Juniper wants to read ~/…/plan.md",
        "Juniper wants to read plan.md",
        "Juniper wants to read ~/Notes/plan.md",
        // The name could go on behind the space.
        "Juniper wants to read ~/notes/plan.md today",
        "Juniper wants to read “~/notes/plan.md today”",
    ] {
        assert!(!is_named_by(Text::Filed(text)), "{text}");
    }
    assert!(!is_named_by(Text::Ours(&asks(
        "",
        "~/notes/plan.md.bak",
        ""
    ))));
}

#[test]
fn a_name_counts_only_with_its_own_folder_in_a_row() {
    let says = |path, question, row| {
        let allowed = Allowed {
            paths: vec![path],
            home: Some("/home/ada"),
            ..Allowed::default()
        };
        let shown = Shown {
            question: vec![Text::Filed(question)],
            rows: vec![Text::Filed(row)],
            ..Shown::default()
        };
        left_out(&allowed, &shown).paths.is_empty()
    };
    assert!(says(PLAN, "Juniper wants to read plan.md", "~/notes"));
    assert!(says(
        PLAN,
        "Juniper wants to read plan.md",
        "/home/ada/notes"
    ));
    assert!(says("/plan.md", "Juniper wants to read plan.md", "/"));
    assert!(says(
        "/home/ada/notes",
        "Juniper wants to read notes",
        "/home/ada"
    ));
    assert!(says(
        r"C:\work\a.txt",
        "Juniper wants to read a.txt",
        r"C:\work"
    ));
    assert!(says(r"C:\a.txt", "Juniper wants to read a.txt", r"C:\"));
    assert!(!says(PLAN, "Juniper wants to read plan.md", "~/other"));
    assert!(!says(PLAN, "Juniper wants to read plan.md", "~/notes/old"));
    assert!(!says(
        PLAN,
        "Juniper wants to read my plan.md.bak",
        "~/notes"
    ));
    assert!(!says(PLAN, "Juniper wants to read a file", "~/notes"));
    // The row has to have the folder and the question the name, not the other way round.
    assert!(!says(PLAN, "Juniper wants to read ~/notes", "plan.md"));
}

#[test]
fn a_tilde_counts_only_for_the_folder_that_the_card_names() {
    let says = |path, home, text| {
        let allowed = Allowed {
            paths: vec![path],
            home,
            ..Allowed::default()
        };
        let shown = Shown {
            rows: vec![Text::Filed(text)],
            ..Shown::default()
        };
        left_out(&allowed, &shown).paths.is_empty()
    };
    assert!(says(
        r"C:\Users\zoe\a.txt",
        Some(r"C:\Users\zoe"),
        r"~\a.txt"
    ));
    assert!(says("/home/ada", Some("/home/ada"), "~"));
    assert!(!says(PLAN, None, "~/notes/plan.md"));
    assert!(!says("/home/adam/a.txt", Some("/home/ada"), "~m/a.txt"));
    assert!(!says("/home/zoe/a.txt", Some("/home/ada"), "~/a.txt"));
    // `~` for the whole disk would hide where the file is.
    assert!(!says("/etc/passwd", Some("/"), "~/etc/passwd"));
    assert!(!says("/etc/passwd", Some("/"), "~etc/passwd"));
    assert!(!says("/etc/passwd", Some(""), "~/etc/passwd"));
}

#[test]
fn everything_in_a_folder_is_said_by_a_row_or_a_button_only() {
    let allowed = Allowed {
        paths: vec!["/home/ada/notes"],
        pattern: Some("/home/ada/notes/**"),
        home: Some("/home/ada"),
        ..Allowed::default()
    };
    let mut shown = Shown {
        question: vec![Text::Filed("Juniper wants to read ~/notes")],
        buttons: vec![Text::Filed("Always allow")],
        ..Shown::default()
    };
    let left = left_out(&allowed, &shown);
    assert_eq!((left.paths, left.pattern), (vec![], allowed.pattern));
    shown.buttons = vec![Text::Filed("Always allow reading everything in ~/notes")];
    assert_eq!(left_out(&allowed, &shown), LeftOut::default());
    shown.buttons.clear();
    shown.rows = vec![Text::Filed("~/notes/**")];
    assert_eq!(left_out(&allowed, &shown), LeftOut::default());
}

#[test]
fn a_root_names_its_own_whole_contents() {
    for (folder, pattern, names_contents) in [
        (r"C:\", r"C:\**", true),
        ("C:/", "C:/**", true),
        ("/", "/**", true),
        (r"\\server\share", r"\\server\share\**", true),
        (r"\\server\share\", r"\\server\share\**", true),
        (r"C:\", r"D:\**", false),
        ("C:", r"C:\**", false),
        (r"C:\Users", r"C:\**", false),
    ] {
        let allowed = Allowed {
            pattern: Some(pattern),
            ..Allowed::default()
        };
        let button = format!("Always allow changes to everything in {folder}");
        let shown = Shown {
            buttons: vec![Text::Filed(&button)],
            ..Shown::default()
        };
        assert_eq!(
            left_out(&allowed, &shown).pattern,
            (!names_contents).then_some(pattern),
            "{folder:?} naming {pattern:?}"
        );
    }
}

#[test]
fn the_everything_phrase_in_a_row_names_only_wildcard_patterns() {
    use Text::{Everything, Filed};

    for pattern in ["*", "**"] {
        let allowed = Allowed {
            command: Some("*"),
            paths: vec!["/all"],
            pattern: Some(pattern),
            ..Allowed::default()
        };
        let mut shown = Shown {
            question: vec![Everything],
            buttons: vec![Everything],
            rows: vec![Filed("Everything")],
        };
        assert_eq!(left_out(&allowed, &shown).pattern, Some(pattern));
        shown.rows = vec![Everything];
        let left = left_out(&allowed, &shown);
        assert_eq!(left.pattern, None);
        assert_eq!(left.command, Some("*"));
        assert_eq!(left.paths, ["/all"]);
        let other = Allowed {
            pattern: Some("/all/**"),
            ..allowed
        };
        assert_eq!(left_out(&other, &shown).pattern, Some("/all/**"));
    }
}

#[test]
fn what_is_left_out_comes_back_as_it_was_filed_and_in_its_order() {
    let allowed = Allowed {
        command: Some("cargo test\ncargo doc"),
        paths: vec!["/b", "/a", "/c"],
        ..Allowed::default()
    };
    let mut shown = Shown {
        rows: vec![Text::Filed("/a\n/d")],
        ..Shown::default()
    };
    let left = left_out(&allowed, &shown);
    assert_eq!(
        (left.command, left.paths),
        (allowed.command, vec!["/b", "/c"])
    );
    shown.rows = vec![
        Text::Filed("cargo test\ncargo doc"),
        Text::Filed("/a\n/b\n/c"),
    ];
    assert_eq!(left_out(&allowed, &shown), LeftOut::default());
}

/// "This request also covers" is only true if the card has said nothing of it.
#[test]
fn a_part_of_what_is_left_out_can_stand_on_the_card_already() {
    let says = |allowed: Allowed<'_>, texts: &[&str]| {
        let shown = Shown {
            question: texts.iter().map(|text| Text::Filed(text)).collect(),
            ..Shown::default()
        };
        let left = left_out(&allowed, &shown);
        assert_ne!(left, LeftOut::default(), "{texts:?}");
        says_a_part(&left, &shown)
    };
    assert!(!says(plan(), &["Juniper wants to read a file"]));
    assert!(!says(plan(), &["Juniper wants to read explan.mdx"]));
    assert!(says(plan(), &["Juniper wants to read plan.md."]));
    assert!(says(plan(), &["Juniper wants to read “Plan.md” now"]));
    assert!(says(plan(), &["Juniper wants to read /home/ada/no…"]));
    assert!(says(plan(), &["Juniper wants to read …tes/plan.md, again"]));

    let turned = Allowed {
        paths: vec!["/home/ada/a\u{202e}.txt"],
        ..plan()
    };
    assert!(
        says(turned, &["Juniper wants to read a\u{fffd}.txt"]),
        "it's the same file"
    );

    let two = || Allowed {
        paths: vec![PLAN, "/home/ada/keys/deploy.pem"],
        ..plan()
    };
    assert!(!says(two(), &["Juniper wants to change two files"]));
    assert!(
        says(two(), &["Juniper wants to change plan.md"]),
        "one is enough"
    );

    let command = || Allowed {
        command: Some("/usr/bin/git push --force origin main"),
        ..Allowed::default()
    };
    assert!(!says(command(), &["Juniper wants to run a command"]));
    assert!(says(command(), &["Juniper wants to run git"]));
    assert!(says(
        command(),
        &["Juniper wants to run a command: push --force…"]
    ));

    let folder = || Allowed {
        pattern: Some("/home/ada/notes/**"),
        ..Allowed::default()
    };
    assert!(!says(folder(), &["Juniper wants to read a file"]));
    assert!(says(folder(), &["Juniper wants to read a file in notes"]));
    let disk = Allowed {
        pattern: Some("/**"),
        ..Allowed::default()
    };
    assert!(!says(disk, &["Juniper wants to read a file"]));
}
