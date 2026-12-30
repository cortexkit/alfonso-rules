//! Display of a local program that gets a saved password, without authorizing the request.

use super::{APP, page, text};
use approval_words::{App, Device, Headline, SignedWords};
use phone_approval::{Action, Age, Approval, Came, Event, Names, Now, Opening, Page, Reading};
use phone_signed::{Facts, Lasts, OwnFonso, Part, Request, Wants};
use sentences::{Language, Of, Piece};
use serde_json::{Value, json};

const HERE: &str = "fed-computer:11111111111111111111111111111111";
const LANGUAGES: [Language; 6] = [
    Language::English,
    Language::German,
    Language::Spanish,
    Language::French,
    Language::Turkish,
    Language::SimplifiedChinese,
];

fn routes() -> Value {
    serde_json::from_str(include_str!(
        "../../../phone-signed/fixtures/secret-program-input-v1/routes.json"
    ))
    .unwrap()
}

fn names() -> Names {
    Names {
        computer: "studio".into(),
        computers: phone_signed::Place {
            this_vault: Some(HERE.into()),
            own_fonsos: vec![OwnFonso {
                agent_id: "agent-A".into(),
                name: "Juniper".into(),
            }],
            ..Default::default()
        },
        ..Default::default()
    }
}

fn open(card: &Value, names: Names) -> Page {
    let now = Now {
        steady: 3_000,
        real: 1_700_000_001_000,
    };
    let age = Age {
        asked: now.steady,
        clock_ahead: None,
    };
    let mut approval = Approval::new(now);
    let actions = approval.handle(
        Event::Open(Opening {
            id: card["elicitationId"].as_str().unwrap().into(),
            computer: "paired-route".into(),
            card: Some(Came {
                computer: "paired-route".into(),
                card: serde_json::value::to_raw_value(card).unwrap().into(),
                age,
            }),
            names,
            own_device: None,
        }),
        now,
    );
    if let Some(number) = actions.into_iter().find_map(|action| match action {
        Action::Read(number, _) => Some(number),
        _ => None,
    }) {
        approval.handle(
            Event::Read(
                number,
                Reading::Answered(json!({"result": card}).to_string().into_bytes(), age),
            ),
            now,
        );
    }
    approval.page().expect("program page")
}

fn signed(page_: &Page, app: &App<'_>) -> SignedWords {
    page(page_, app).signed.expect("signed words")
}

fn requests(page: &Page) -> &[Request] {
    let Some(Facts::SecretUse(use_)) = page.signed.as_ref().unwrap().facts.as_deref() else {
        panic!("expected a signed secret use")
    };
    &use_.requests
}

fn requests_mut(page: &mut Page) -> &mut Vec<Request> {
    let facts = page.signed.as_mut().unwrap().facts.as_mut().unwrap();
    let Facts::SecretUse(use_) = std::sync::Arc::make_mut(facts) else {
        panic!("expected a signed secret use")
    };
    &mut use_.requests
}

fn listed(card: &Value, names: &Names, app: &App<'_>) -> String {
    let raw = serde_json::value::to_raw_value(card).unwrap().into();
    let reading = phone_approval::glance(&raw, names);
    assert!(reading.glance().protected);
    let words = approval_words::glance(&reading, app);
    assert!(words.card.is_none());
    let Headline::App(line) = words.line else {
        panic!("the list took text from the card")
    };
    text(&line)
}

#[test]
fn recorded_program_routes_use_shared_page_and_list_headings() {
    let routes = routes();
    for (route, device) in [
        ("paired-phone", Device::AndroidPhone),
        ("paired-desktop", Device::Computer),
        ("local-desktop", Device::Computer),
    ] {
        for (get, list) in [("get", "list"), ("getOld", "listOld")] {
            let card = &routes[route][get]["reply"]["result"];
            let list_card = &routes[route][list]["reply"]["result"]["records"][0];
            let local = names();
            let page = open(card, local.clone());
            assert_eq!(requests(&page)[0].only_no, None);
            let lengths = &page.signed.as_ref().unwrap().lengths;
            assert_eq!(lengths.len(), 1);
            assert_eq!(lengths[0].lasts, Some(Lasts::Once));
            for language in LANGUAGES {
                let app = App {
                    device,
                    language,
                    ..APP
                };
                let show = signed(&page, &app);
                let heading = text(&show.question.title);
                let line = text(show.question.line.as_ref().unwrap());
                assert!(
                    heading.contains("Juniper")
                        && heading.contains("restic")
                        && heading.contains("studio"),
                    "{route}/{get}/{language:?}: {heading}"
                );
                assert!(
                    line.contains("restic-repo") && line.contains("CortexKit"),
                    "{line}"
                );
                assert_eq!(
                    listed(list_card, &local, &app),
                    heading,
                    "{route}/{list}/{language:?}"
                );
                assert!(!heading.contains("restic-repo"));
                let request = &show.requests[0];
                let words = request.program.as_ref().unwrap();
                assert_eq!(text(&words.computer_name), "studio");
                assert!(
                    request.why.is_some()
                        && request.expects.is_some()
                        && request.undoable.is_some()
                );
                assert!(request.signs_in.is_none() && request.destination.is_none());
                assert!(show.yes.is_none());
                assert_eq!(show.lengths.len(), 1);
                assert_eq!(show.covers.len(), 1);
                assert!(text(show.reach.as_ref().unwrap()).contains("studio"));
            }
        }
    }
}

#[test]
fn recorded_argument_sets_keep_the_signed_values_and_their_own_labels() {
    let rows: Vec<Value> = serde_json::from_str(include_str!(
        "../../../phone-signed/fixtures/secret-program-input-v1/statements.json"
    ))
    .unwrap();
    let routes = routes();
    let labels = [
        [
            "Program",
            "Actual program file",
            "Arguments",
            "Arguments: none",
            "Folder",
            "Computer",
        ],
        [
            "Programm",
            "Tatsächliche Programmdatei",
            "Argumente",
            "Argumente: keine",
            "Ordner",
            "Computer",
        ],
        [
            "Programa",
            "Archivo real del programa",
            "Argumentos",
            "Argumentos: ninguno",
            "Carpeta",
            "Equipo",
        ],
        [
            "Programme",
            "Fichier réel du programme",
            "Arguments",
            "Arguments\u{00a0}: aucun",
            "Dossier",
            "Ordinateur",
        ],
        [
            "Program",
            "Asıl program dosyası",
            "Argümanlar",
            "Argümanlar: yok",
            "Klasör",
            "Bilgisayar",
        ],
        ["程序", "实际程序文件", "参数", "参数：无", "文件夹", "电脑"],
    ];
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["argumentLines"][2], "\"\"");
    assert_eq!(rows[0]["argumentLines"][5], "שלום");
    assert_eq!(rows[1]["argumentLines"], json!([]));
    for row in rows {
        let statement = &row["statement"];
        let mut card = routes["paired-phone"]["get"]["reply"]["result"].clone();
        card["secretUse"]["items"][0]["statement_b64url"] = row["b64url"].clone();
        let page = open(&card, names());
        let Wants::Program {
            path,
            file,
            argument_lines,
            folder,
            program,
            ..
        } = &requests(&page)[0].says.as_ref().unwrap().wants
        else {
            panic!("expected a program for {}", row["case"])
        };
        assert_eq!(json!(path), statement["run"]["path"]);
        assert_eq!(json!(file), statement["run"]["file"]);
        assert_eq!(json!(argument_lines), row["argumentLines"]);
        assert_eq!(json!(folder), statement["workdir"]);

        for (language, [path, file, arguments, none, folder, computer]) in
            LANGUAGES.into_iter().zip(labels)
        {
            let show = signed(&page, &App { language, ..APP });
            let words = show.requests[0].program.as_ref().unwrap();
            assert_eq!(text(&words.path), path);
            assert_eq!(text(&words.file), file);
            assert_eq!(
                text(&words.arguments),
                if argument_lines.is_empty() {
                    none
                } else {
                    arguments
                }
            );
            assert_eq!(text(&words.folder), folder);
            assert_eq!(text(&words.computer), computer);
            let line = show.question.line.unwrap();
            assert!(
                line.pieces.iter().any(
                    |piece| matches!(piece, Piece::Quote { text, .. } if text == "restic-repo")
                )
            );
            assert_eq!(
                line.pieces.iter().filter(|piece| matches!(piece, Piece::Name { text, of: Of::Program, .. } if text == program)).count(),
                2
            );
        }
    }
}

#[test]
fn the_program_header_uses_only_the_phones_own_name_for_the_signed_requester() {
    let routes = routes();
    let card = &routes["paired-phone"]["get"]["reply"]["result"];
    assert_eq!(card["subject"]["label"], "Cedar");
    let known = open(card, names());
    let mut without = names();
    without.computers.own_fonsos.clear();
    let unknown = open(card, without);
    for language in LANGUAGES {
        let app = App { language, ..APP };
        assert!(text(&page(&known, &app).head.title).contains("Juniper"));
        let heading = text(&page(&unknown, &app).head.title);
        assert!(!heading.contains("Cedar"), "{heading}");
        assert!(signed(&unknown, &app).asker_note.is_none());
    }
    let Some(phone_approval::Who::Fonso(unknown)) = unknown.who else {
        panic!("lost the signed requester id")
    };
    assert_eq!(unknown.id, "agent-A");
    assert!(unknown.needs_id);
    assert!(unknown.name.is_none());
}

#[test]
fn program_headings_name_only_a_known_requester_and_use_the_page_computer() {
    let routes = routes();
    let card = &routes["paired-phone"]["get"]["reply"]["result"];
    let mut page = open(card, names());
    let use_ = requests_mut(&mut page)[0].says.as_mut().unwrap();
    let Wants::Program { name, .. } = &mut use_.wants else {
        unreachable!()
    };
    *name = "Garden backup".into();
    let show = signed(&page, &APP);
    assert_eq!(
        text(&show.question.title),
        "Juniper wants to run restic on studio"
    );
    assert_eq!(
        text(show.question.line.as_ref().unwrap()),
        "restic gets the password named “Garden backup”. CortexKit can’t check what restic does with it."
    );

    let mut unknown = names();
    unknown.computers.own_fonsos.clear();
    let show = signed(&open(card, unknown.clone()), &APP);
    let title = text(&show.question.title);
    assert_eq!(
        title,
        "A Fonso this phone doesn’t know wants to run restic on studio"
    );
    assert_eq!(listed(card, &unknown, &APP), title);
    assert!(show.requests[0].program.is_some());

    requests_mut(&mut page)[0].says.as_mut().unwrap().asks.part = Part::Worker;
    assert_eq!(
        text(&signed(&page, &APP).question.title),
        "One of Juniper’s workers wants to run restic on studio"
    );
    requests_mut(&mut page)[0].says.as_mut().unwrap().asks.fonso = None;
    assert_eq!(
        text(&signed(&page, &APP).question.title),
        "A worker wants to run restic on studio"
    );
    requests_mut(&mut page)[0].says.as_mut().unwrap().asks.part = Part::Itself;
    assert_eq!(
        text(&signed(&page, &APP).question.title),
        "A program on studio wants to run restic"
    );
}

fn assert_no_program(page: &Page) {
    let show = signed(page, &APP);
    assert!(show.yes.is_none());
    assert!(show.question.line.is_none());
    assert!(!text(&show.question.title).contains("restic"));
    assert!(show.requests.iter().all(|one| one.program.is_none()));
}

#[test]
fn a_future_role_cannot_be_described_as_the_fonso_itself() {
    let routes = routes();
    let card = &routes["paired-phone"]["get"]["reply"]["result"];
    let mut page = open(card, names());
    let role = Part::Other("future_role".into());
    requests_mut(&mut page)[0].says.as_mut().unwrap().asks.part = role;
    assert_no_program(&page);
}

#[test]
fn program_words_are_absent_when_its_names_cannot_be_shown_in_full() {
    let routes = routes();
    let card = &routes["paired-phone"]["get"]["reply"]["result"];
    for computer in ["".to_owned(), "s".repeat(401), "stu\u{200b}dio".into()] {
        let local = Names {
            computer,
            ..names()
        };
        assert_no_program(&open(card, local.clone()));
        assert!(!listed(card, &local, &APP).contains("restic"));
    }
    let mut local = names();
    local.computers.own_fonsos[0].name = "J".repeat(401);
    assert_no_program(&open(card, local.clone()));
    assert!(!listed(card, &local, &APP).contains("restic"));

    let mut page = open(card, names());
    let use_ = requests_mut(&mut page)[0].says.as_mut().unwrap();
    let Wants::Program { name, .. } = &mut use_.wants else {
        unreachable!()
    };
    *name = "p".repeat(401);
    assert_no_program(&page);

    let use_ = requests_mut(&mut page)[0].says.as_mut().unwrap();
    let Wants::Program { name, program, .. } = &mut use_.wants else {
        unreachable!()
    };
    *name = "Garden backup".into();
    *program = "r".repeat(401);
    assert_no_program(&page);
}

#[test]
fn program_words_are_absent_on_partial_multi_item_and_mixed_cards() {
    let routes = routes();
    let mut card = routes["paired-phone"]["get"]["reply"]["result"].clone();
    card["secretUse"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "request_id": "missing" }));
    let mut page = open(&card, names());
    assert_eq!(requests(&page).len(), 2);
    assert!(requests(&page)[1].says.is_none());
    assert_no_program(&page);
    assert!(!listed(&card, &names(), &APP).contains("restic"));

    let both = requests_mut(&mut page);
    both[1] = both[0].clone();
    assert_no_program(&page);

    let other = requests_mut(&mut page)[1].says.as_mut().unwrap();
    other.wants = Wants::Sudo {
        name: "other".into(),
        secret_version: "version".into(),
        user: "root".into(),
        command: "some command".into(),
        folder: "/home/alice".into(),
        purpose: String::new(),
        expects: String::new(),
        undoable: phone_signed::Undoable::Unknown,
    };
    assert_no_program(&page);
}
