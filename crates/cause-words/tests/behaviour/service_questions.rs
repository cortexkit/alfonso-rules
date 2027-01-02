//! The questions of "Verify it's you" that Service Connections asks, in a window that shows at most 200 characters.
//!
//! The service sends a phrase only with whole names, and nobody may cut a name or a text here. A translation can be longer than the English,
//! so with very long names it may not fit although the English does. Then an app shows the filed English, whole. The numbers below say how
//! much room each language leaves for the names, so that a longer translation is noticed.

use cause_words::{Phrase, Reader, Where, phrase, system_question, system_reason};
use cortexkit_causes::{CauseList, PhraseDefinition, Text, ValueType};
use sentences::{Language, text};
use serde_json::{Map, Value, json};

const WINDOW: usize = 200;

/// How many characters all names of a question can have together, in the order of `Language::ALL`. It counts for both forms, for one name and
/// for two where the question lists names, and for one tool and for a million.
const ROOM: [(&str, [usize; 6]); 23] = [
    ("ask_accept_program", [161, 145, 156, 152, 155, 184]),
    (
        "ask_accept_program_and_tools",
        [135, 118, 122, 119, 125, 168],
    ),
    ("ask_accept_program_for", [151, 135, 147, 142, 145, 178]),
    ("ask_add_server", [150, 134, 135, 132, 129, 166]),
    ("ask_add_server_for", [165, 159, 161, 158, 158, 178]),
    ("ask_approve_tools", [170, 157, 164, 163, 163, 183]),
    ("ask_let_all_read", [116, 86, 83, 91, 82, 157]),
    ("ask_let_all_use_tool", [153, 117, 134, 131, 123, 172]),
    ("ask_let_email", [167, 137, 147, 147, 138, 178]),
    ("ask_let_use_plugin", [190, 161, 180, 175, 176, 190]),
    ("ask_let_use_program", [162, 141, 153, 145, 146, 181]),
    ("ask_let_use_tool", [162, 139, 143, 141, 139, 178]),
    ("ask_lift_deny", [149, 121, 129, 125, 125, 172]),
    ("ask_lift_deny_email", [160, 124, 138, 136, 130, 175]),
    ("ask_mark_read", [131, 102, 125, 126, 112, 176]),
    ("ask_remove_server", [134, 136, 152, 140, 143, 176]),
    ("ask_remove_unreadable", [141, 134, 137, 127, 126, 181]),
    ("ask_stop_plugin", [187, 152, 173, 164, 168, 188]),
    ("ask_take_back_email", [158, 132, 137, 129, 121, 177]),
    ("ask_take_back_tool", [147, 129, 128, 118, 116, 174]),
    ("ask_turn_on_and_mark_read", [137, 114, 128, 132, 120, 179]),
    ("ask_turn_on_tool", [172, 162, 160, 161, 170, 186]),
    ("ask_unblock_tool", [127, 98, 100, 112, 95, 169]),
];

fn questions() -> Vec<PhraseDefinition> {
    let list = CauseList::parse(include_str!("../../words/plexus/causes.json")).unwrap();
    let mut questions = list.phrases;
    questions.retain(|phrase| phrase.r#as.as_str() == "system_reason");
    questions
}

/// Names of so many characters together, each made of another letter. The first one takes what the others leave.
struct Names {
    all: Vec<String>,
    phrase: Phrase,
}

fn filled(question: &PhraseDefinition, listed: usize, count: u64, characters: usize) -> Names {
    let names = question.values.iter().map(|value| match value.value_type {
        ValueType::Count => 0,
        ValueType::Names => listed,
        _ => 1,
    });
    let how_many: usize = names.sum();
    let mut all: Vec<String> = ('a'..='z').take(how_many).map(String::from).collect();
    if let Some(first) = all.first_mut() {
        *first = first.repeat(characters + 1 - how_many);
    }
    let mut left = all.iter();
    let mut values = Map::new();
    for value in &question.values {
        let mut next = || json!(left.next().unwrap());
        let filled = match value.value_type {
            ValueType::Count => json!(count),
            ValueType::Names => {
                let names: Vec<_> = (0..listed).map(|_| next()).collect();
                json!({"names": names, "total": listed})
            }
            ValueType::Thing => json!({"id": "x1", "name": next()}),
            _ => next(),
        };
        values.insert(value.name.clone(), filled);
    }
    let source = json!({"code": question.code, "module": "plexus", "values": values});
    let Text::Phrase(phrase) = Text::from_json(&source).unwrap() else {
        unreachable!()
    };
    Names { all, phrase }
}

/// Both forms, as a window shows them.
fn forms(phrase: &Phrase, language: Language) -> [String; 2] {
    let reader = Reader {
        language,
        names: &(),
    };
    [system_reason, system_question].map(|form| {
        let sentence = form(phrase, "plexus", &reader).unwrap();
        assert_eq!(sentence.language, language, "{}", phrase.code);
        text(&sentence)
    })
}

/// Every way to ask it that has words of its own: one name or two in a list, and each form for a number.
fn ways(question: &PhraseDefinition) -> Vec<(usize, u64)> {
    let has = |kind: ValueType| question.values.iter().any(|value| value.value_type == kind);
    let lists: &[usize] = if has(ValueType::Names) { &[1, 2] } else { &[1] };
    let counts: &[u64] = if has(ValueType::Count) {
        &[1, 3, 1_000_000]
    } else {
        &[1]
    };
    let all = lists
        .iter()
        .flat_map(|list| counts.iter().map(|count| (*list, *count)));
    all.collect()
}

#[test]
fn both_forms_fit_into_a_window_with_as_many_characters_of_names_as_they_leave_room_for() {
    let mut rooms = Vec::new();
    for question in questions() {
        let rooms_here = Language::ALL.map(|language| {
            let ways = ways(&question);
            let room = ways.iter().flat_map(|&(listed, count)| {
                let names = filled(&question, listed, count, 10);
                let taken: usize = names.all.iter().map(|name| name.chars().count()).sum();
                forms(&names.phrase, language).map(|form| WINDOW + taken - form.chars().count())
            });
            let room = room.min().unwrap();
            for (listed, count) in ways {
                let names = filled(&question, listed, count, room);
                for form in forms(&names.phrase, language) {
                    assert!(form.chars().count() <= WINDOW, "{form}");
                    for name in &names.all {
                        assert!(form.contains(name), "{form} has no {name}");
                    }
                }
            }
            room
        });
        rooms.push((question.code, rooms_here));
    }
    let rooms: Vec<_> = rooms
        .iter()
        .map(|(code, rooms)| (code.as_str(), *rooms))
        .collect();
    assert_eq!(rooms, ROOM, "{rooms:?}");
}

/// The value is the same, so only the words around it can tell one tool from several.
#[test]
fn one_tool_and_several_have_the_right_words() {
    let approve = |tools: Value| json!({"code": "ask_approve_tools", "module": "plexus", "values": {"plugin": "Files", "tools": tools}});
    let accept = |count: u64| {
        json!({"code": "ask_accept_program_and_tools", "module": "plexus", "values": {
            "command": "npx files", "count": count, "plugin": "Files"
        }})
    };
    let one = json!({"names": ["edit"], "total": 1});
    let two = json!({"names": ["edit", "move"], "total": 2});
    for (language, one_named, two_named, one_counted, three_counted) in [
        (
            Language::English,
            "the tool edit in",
            "the tools edit and move in",
            "approve 1 tool",
            "approve 3 tools",
        ),
        (
            Language::Turkish,
            "“edit” aracını onaylamak",
            "şu araçları onaylamak: edit ve move",
            "1 aracı onaylamak",
            "3 aracı onaylamak",
        ),
        (
            Language::Spanish,
            "la herramienta «edit» de",
            "las herramientas edit y move de",
            "aprobar 1 herramienta",
            "aprobar 3 herramientas",
        ),
        (
            Language::German,
            "das Werkzeug „edit“ in",
            "die Werkzeuge edit und move in",
            "1 Werkzeug genehmigen",
            "3 Werkzeuge genehmigen",
        ),
        (
            Language::French,
            "l’outil «\u{202f}edit\u{202f}» dans",
            "les outils edit et move dans",
            "approuver 1 outil",
            "approuver 3 outils",
        ),
        (
            Language::SimplifiedChinese,
            "以下工具：edit",
            "以下工具：edit 和 move",
            "批准 1 个工具",
            "批准 3 个工具",
        ),
    ] {
        for (source, words, ends) in [
            (approve(one.clone()), one_named, false),
            (approve(two.clone()), two_named, false),
            (accept(1), one_counted, true),
            (accept(3), three_counted, true),
        ] {
            let Text::Phrase(phrase) = Text::from_json(&source).unwrap() else {
                unreachable!()
            };
            let [reason, _] = forms(&phrase, language);
            assert!(reason.contains(words), "{reason} has no {words}");
            assert!(!ends || reason.ends_with(words), "{reason}");
        }
    }
}

/// The CortexKit service puts its own sentence behind a question of Connected Devices when the yes also changes who may approve on this computer.
#[test]
fn a_question_and_what_it_does_to_the_approving_devices_fit_into_one_window() {
    let pairs = [
        ("start_as_new_computer", "note_approvers_start_anew"),
        ("show_add_computer_code", "note_approvers_place_adder"),
    ];
    for (language, (question, note)) in Language::ALL
        .into_iter()
        .flat_map(|language| pairs.map(|pair| (language, pair)))
    {
        let reader = Reader {
            language,
            names: &(),
        };
        let [question, note] = [(question, "callosum"), (note, "subc")].map(|(code, module)| {
            let said = phrase(&Phrase::new(code), module, Some(&Where::Here), &reader).unwrap();
            assert_eq!(said.language, language, "{code}");
            text(&said)
        });
        let both = format!("{question} {note}");
        let length = both.chars().count();
        assert!(length <= WINDOW, "{length} characters: {both}");
    }
}
