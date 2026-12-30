use super::*;
use sha2::{Digest, Sha256};

/// The stable id each kind has in the pinned JSON. The table names no
/// ids, so these come from the variants: the Shell kind takes the id of
/// the words the panel shows for it ("Commands"), the rest lowercase
/// their variant. The phone app pins the JSON and matches these ids.
fn kind_id(kind: Kind) -> &'static str {
    match kind {
        Kind::Thinking => "thinking",
        Kind::Commentary => "commentary",
        Kind::Shell => "commands",
        Kind::Edits => "edits",
        Kind::Reads => "reads",
        Kind::Workers => "workers",
        Kind::Sent => "sent",
        Kind::Arrivals => "arrivals",
        Kind::Rides => "rides",
        Kind::Housekeeping => "housekeeping",
        Kind::Other => "other",
    }
}

/// The stable id each level has in the pinned JSON, from its variant.
/// Wasteful to look up anywhere else: the levels' saved file names the
/// variants themselves.
fn level_id(level: Level) -> &'static str {
    match level {
        Level::Conversation => "conversation",
        Level::Activity => "activity",
        Level::Work => "work",
        Level::Everything => "everything",
    }
}

fn stretches_id(stretches: Stretches) -> &'static str {
    match stretches {
        Stretches::Hidden => "hidden",
        Stretches::Collapsed => "collapsed",
        Stretches::Older => "older",
        Stretches::Open => "open",
    }
}

fn width_id(width: Width) -> &'static str {
    match width {
        Width::Focused => "focused",
        Width::Comfortable => "comfortable",
        Width::Wide => "wide",
    }
}

/// The whole table as the pinned JSON holds it: kinds in the table's
/// order, then levels in order with each level's default values keyed
/// by kind id, then the stretch choices, the widths, and the level a
/// new chat pane opens with. A level's sentence uses the literal
/// placeholder `{agent}` where it names the chat's Fonso; the
/// Activity sentence names none.
/// A kind's `short` is whether the settings keep it to its short form.
fn export_text() -> String {
    use serde_json::{Map, Value};
    let kinds: Vec<Value> = Kind::ALL
        .iter()
        .map(|&kind| {
            serde_json::json!({
                "id": kind_id(kind),
                "label": kind.label(crate::Language::English),
                "short_form": kind.short_form(crate::Language::English),
                "can_stand_apart": kind.can_stand_apart(),
            })
        })
        .collect();
    let levels: Vec<Value> = Level::ALL
        .iter()
        .map(|&level| {
            let view = level.view();
            let mut defaults = Map::new();
            for &kind in &Kind::ALL {
                let shown = view.kind(kind);
                defaults.insert(
                    kind_id(kind).to_string(),
                    serde_json::json!({
                        "show": shown.show,
                        "group": shown.group,
                        "short": shown.collapse,
                    }),
                );
            }
            serde_json::json!({
                "id": level_id(level),
                "name": level.name(crate::Language::English),
                "sentence": level.says("{agent}", crate::Language::English),
                "defaults": Value::Object(defaults),
                "stretches": stretches_id(view.stretches),
                "bubbles": view.bubbles,
                "time": view.time,
                "tokens": view.tokens,
                "seal": view.seal,
                "lines": view.lines,
            })
        })
        .collect();
    let stretches: Vec<Value> = Stretches::ALL
        .iter()
        .map(|&choice| {
            serde_json::json!({
                "id": stretches_id(choice),
                "label": choice.label(crate::Language::English),
            })
        })
        .collect();
    let widths: Vec<Value> = Width::ALL
        .iter()
        .map(|&width| {
            serde_json::json!({
                "id": width_id(width),
                "label": width.label(crate::Language::English),
                "points": width.points(),
                "default": width == Width::default(),
            })
        })
        .collect();
    let mut text = serde_json::to_string_pretty(&serde_json::json!({
        "kinds": kinds,
        "levels": levels,
        "stretches": stretches,
        "widths": widths,
        "default_level": level_id(Level::default()),
    }))
    .expect("the table serialises to JSON");
    text.push('\n');
    text
}

/// The files the fixture's manifest lists, in the manifest's order.
/// Both pinned JSON files and this manifest are checked below; the
/// tool table's own test owns `tool-kinds.json` but this manifest
/// covers it, so regenerating either JSON file rewrites the manifest
/// from the files that are there.
const MANIFEST_FILES: [&str; 3] = ["README.md", "chat-levels.json", "tool-kinds.json"];

fn write_manifest(dir: &std::path::Path) {
    let mut out = String::new();
    for name in MANIFEST_FILES {
        let Ok(bytes) = std::fs::read(dir.join(name)) else {
            continue;
        };
        out.push_str(&format!("{}  {name}\n", hex::encode(Sha256::digest(bytes))));
    }
    std::fs::write(dir.join("SHA256SUMS"), out).expect("the manifest writes");
}

fn check_manifest(dir: &std::path::Path) {
    let manifest = std::fs::read_to_string(dir.join("SHA256SUMS")).expect("the manifest reads");
    assert!(
        manifest.ends_with('\n'),
        "SHA256SUMS ends each line, last one included"
    );
    let mut names = Vec::new();
    for line in manifest.lines() {
        let (expected, name) = line
            .split_once("  ")
            .expect("SHA256SUMS lines are '<hash>  <name>'");
        let bytes = std::fs::read(dir.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(hex::encode(Sha256::digest(bytes)), expected, "{name}");
        names.push(name.to_string());
    }
    let wanted: Vec<String> = MANIFEST_FILES.iter().map(|name| name.to_string()).collect();
    assert_eq!(names, wanted, "SHA256SUMS lists exactly {MANIFEST_FILES:?}");
}

// The phone app pins a copy of this table (`fixtures/chat-levels-v1/`)
// and tests its own table against that copy, so this test keeps the
// checked-in JSON equal to the table, byte for byte. With
// `REGENERATE_CHAT_LEVELS=1` the test writes the JSON and refreshes the
// manifest instead, so a change to the table regenerates the fixture.
#[test]
fn exported_chat_levels_match_the_pinned_json() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/chat-levels-v1");
    let text = export_text();
    if std::env::var("REGENERATE_CHAT_LEVELS").is_ok() {
        std::fs::write(dir.join("chat-levels.json"), &text).expect("the JSON writes");
        write_manifest(&dir);
        return;
    }
    let pinned =
        std::fs::read_to_string(dir.join("chat-levels.json")).expect("the pinned JSON reads");
    assert_eq!(
        pinned, text,
        "chat-levels.json differs from the table; regenerate it with REGENERATE_CHAT_LEVELS=1"
    );
    check_manifest(&dir);
}

#[test]
fn the_simple_read_depends_on_values_not_the_level_name() {
    let mut conversation = Level::Conversation.view();
    assert!(conversation.shows_no_work());
    conversation.kind_mut(Kind::Shell).show = true;
    assert!(!conversation.shows_no_work());
    conversation.kind_mut(Kind::Shell).show = false;
    conversation.stretches = Stretches::Open;
    assert!(!conversation.shows_no_work());
    assert!(!Level::Activity.view().shows_no_work());
}

#[test]
fn the_three_widths_have_their_points() {
    assert_eq!(Width::ALL.map(Width::points), [560., 720., 960.]);
    assert_eq!(Detail::default().width, Width::Comfortable);
}

#[test]
fn tuning_saves_one_whole_set_and_reset_leaves_nothing_changed() {
    let mut levels = Levels::default();
    let mut tuned = Level::Work.view();
    tuned.time = true;
    assert!(levels.set(Level::Work, tuned.clone()));
    assert!(!levels.set(Level::Work, tuned.clone()));
    let disk = levels.to_text().unwrap();
    let wire: serde_json::Value = serde_json::from_str(&disk).unwrap();
    assert_eq!(wire.as_object().unwrap().len(), 1);
    assert_eq!(wire["work"]["kinds"]["shell"]["show"], true);
    assert_eq!(wire["work"]["time"], true);
    let mut opened = Levels::from_text(&disk);
    assert!(opened.changed(Level::Work));
    assert_eq!(opened.view(Level::Work), tuned);
    assert_eq!(opened.view(Level::Activity), Level::Activity.view());
    assert!(opened.reset(Level::Work));
    assert!(!opened.reset(Level::Work));
    assert_eq!(opened.to_text().unwrap(), "{}");
}

#[test]
fn damaged_or_unknown_levels_files_apply_no_changes() {
    let mut levels = Levels::default();
    let mut tuned = Level::Work.view();
    tuned.time = true;
    levels.set(Level::Work, tuned);
    let valid = levels.to_text().unwrap();
    let unknown_level = valid.replacen('{', "{\"custom\": null,", 1);
    let unknown_kind = valid.replacen("\"shell\"", "\"unknown\"", 1);
    let renamed_switch = valid.replacen("\"time\"", "\"duration\"", 1);
    let partial = r#"{"work":{"time":true}}"#;
    for file in [&unknown_level, &unknown_kind, &renamed_switch, partial, "{"] {
        assert_eq!(Levels::from_text(file), Levels::default());
    }
}

// The four levels and the items each shows.
#[test]
fn each_level_shows_its_own_kinds() {
    let conversation = Level::Conversation.view();
    assert!(conversation.bubbles);
    assert_eq!(conversation.stretches, Stretches::Hidden);
    assert!(Kind::ALL.iter().all(|kind| !conversation.kind(*kind).show));

    let activity = Level::Activity.view();
    assert_eq!(activity.stretches, Stretches::Collapsed);
    let shown: Vec<Kind> = Kind::ALL
        .into_iter()
        .filter(|kind| activity.kind(*kind).show)
        .collect();
    assert_eq!(
        shown,
        [
            Kind::Shell,
            Kind::Edits,
            Kind::Reads,
            Kind::Workers,
            Kind::Sent,
            Kind::Arrivals,
            Kind::Other
        ]
    );
    assert!(!activity.seal && !activity.time && !activity.tokens);

    let work = Level::Work.view();
    assert!(!work.bubbles && work.seal && !work.time);
    assert_eq!(work.stretches, Stretches::Older);
    assert!(!work.kind(Kind::Housekeeping).show);
    assert!(work.kind(Kind::Thinking).show && work.kind(Kind::Thinking).collapse);

    let everything = Level::Everything.view();
    assert!(everything.time && everything.tokens && everything.seal);
    assert_eq!(everything.stretches, Stretches::Open);
    assert!(Kind::ALL.iter().all(|kind| {
        let view = everything.kind(*kind);
        view.show && !view.collapse
    }));
    // Work notes and messages to and from others stand outside their stretch.
    let apart: Vec<Kind> = Kind::ALL
        .into_iter()
        .filter(|kind| !everything.kind(*kind).group)
        .collect();
    assert_eq!(apart, [Kind::Commentary, Kind::Sent, Kind::Arrivals]);
}

#[test]
fn moving_saved_notes_once_preserves_other_choices_and_later_grouping() {
    let mut levels = Levels::default();
    assert!(!levels.notes_stay_in_place());
    for level in Level::ALL {
        let mut view = level.view();
        assert!(!view.kind(Kind::Commentary).group);
        view.kind_mut(Kind::Commentary).group = true;
        view.time = !view.time;
        levels.set(level, view);
    }
    let mut levels = Levels::from_text(&levels.to_text().unwrap());
    assert!(levels.notes_stay_in_place());
    assert!(!levels.notes_stay_in_place());
    for level in Level::ALL {
        let mut expected = level.view();
        expected.time = !expected.time;
        assert_eq!(levels.view(level), expected);
    }
    let mut chosen = Level::Work.view();
    chosen.kind_mut(Kind::Commentary).group = true;
    levels.set(Level::Work, chosen.clone());
    let mut reopened = Levels::from_text(&levels.to_text().unwrap());
    assert_eq!(reopened.view(Level::Work), chosen);
    assert!(reopened.notes_stay_in_place());
    assert!(!reopened.changed(Level::Work));
}
