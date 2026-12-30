use std::sync::Arc;

use super::text;
use approval_words::{CheckTitle, Device, SignWords, sign};
use phone_approval::{Fonso, Place, VaultPlace, Who as PageWho};
use phone_signed::{
    Automation, Decision, Destination, Facts, Install, InstallPermission, Lasts, Reach, RunsOn,
    SecretUse, Settings, VaultAccess, VaultChange, VaultEntries, VaultGrant, VaultRight, Wants,
    Who as VaultWho,
};
use sentences::{Language, Of, Piece, Sentence, TimeForm};

use super::devices::{permission, secret_request};
use super::no_naked_quotes;

fn app() -> approval_words::App<'static> {
    approval_words::App {
        language: Language::English,
        check: approval_words::CheckBy::FaceId,
        device: Device::IPhone,
        computer: &|id| (id == "fed-computer:v1").then(|| "vault-pc".to_owned()),
        ..super::APP
    }
}

fn choice(lasts: Option<Lasts>, reach: Reach) -> phone_signed::Choice {
    phone_signed::Choice {
        id: "choice".into(),
        lasts,
        workers: None,
        reach,
        reaches_far: false,
        grant_id: None,
    }
}

fn sign_words_struct(facts: Option<Facts>) -> SignWords {
    SignWords {
        facts: facts.map(Arc::new),
        // Who asks. In these facts Tally gets everything, so this name must never appear.
        who: Some(PageWho::Fonso(Fonso {
            id: "agent_maple".into(),
            name: Some("Maple".into()),
            needs_id: false,
        })),
        place: Place::On("studio".into()),
        vault: None,
        choice: choice(None, Reach::ListedComputers),
    }
}

fn prompt_for(facts: Option<Facts>, chosen: phone_signed::Choice) -> approval_words::CheckWords {
    sign(
        &SignWords {
            choice: chosen,
            ..sign_words_struct(facts)
        },
        &app(),
    )
    .expect("ordinary signing has a prompt")
}

fn app_title(words: &approval_words::CheckWords) -> String {
    match &words.title {
        CheckTitle::App(sentence) => text(sentence),
        CheckTitle::Card(_) => panic!("signature prompt used an unsigned card title"),
    }
}

fn assert_clean_line(line: &Sentence) {
    no_naked_quotes(line);
    let rendered = text(line);
    assert!(
        !rendered.contains('{') && !rendered.contains('}'),
        "{rendered}"
    );
    assert!(!rendered.contains("Maple"), "{rendered}");
    // Every segment between separators is non-empty, so cutting at any separator stays readable.
    assert!(
        rendered.split(" · ").all(|part| !part.is_empty()),
        "{rendered}"
    );
}

fn settings_facts() -> Facts {
    Facts::Settings(Settings {
        round: 1,
        unverified: None,
        plan_digest: "ab".repeat(32),
        base_revision: "4".into(),
        changes: Vec::new(),
        effect: None,
        projects: Vec::new(),
        policies: Vec::new(),
        starts: Vec::new(),
        files: Vec::new(),
        safety_level: None,
        replaces: None,
        not_shown: Vec::new(),
    })
}

#[test]
fn sign_permission_facts() {
    let words = prompt_for(
        Some(Facts::Permission(permission(Decision::Use, 1))),
        choice(Some(Lasts::HourFromNow), Reach::ThisComputer),
    );
    let title = app_title(&words);
    assert_eq!(title, "Allow this access?");
    assert_eq!(
        text(&words.line),
        "Tally · For an hour after you allow it · on studio"
    );
    assert_clean_line(&words.line);
    assert_eq!(
        words.line.pieces.first(),
        Some(&Piece::Name {
            text: "Tally".into(),
            of: Of::Fonso,
            id: Some("agent_tally".into()),
        })
    );
    // Parts are laid out flat in the order who, how long, where: cut from the end loses where first.
    assert_eq!(
        words.line.pieces,
        vec![
            Piece::Name {
                text: "Tally".into(),
                of: Of::Fonso,
                id: Some("agent_tally".into()),
            },
            Piece::Words(" · For an hour after you allow it · on ".into()),
            Piece::Name {
                text: "studio".into(),
                of: Of::Computer,
                id: None,
            },
        ]
    );

    let kept = prompt_for(
        Some(Facts::Permission(permission(Decision::KeepExisting, 1))),
        choice(
            Some(Lasts::Until { ends_at_ms: 42_000 }),
            Reach::ThisComputer,
        ),
    );
    assert_eq!(app_title(&kept), "Keep this permission?");
    assert_eq!(text(&kept.line), "Tally · Until <at 42000> · on studio");
    assert!(kept.line.pieces.contains(&Piece::Time {
        at: 42_000,
        form: TimeForm::Moment
    }));
}

#[test]
fn sign_permissions_facts() {
    let every = prompt_for(
        Some(Facts::Permissions(vec![
            permission(Decision::Use, 1),
            permission(Decision::Use, 1),
        ])),
        choice(None, Reach::ListedComputers),
    );
    assert_eq!(app_title(&every), "Allow these 2 permissions?");
    assert_eq!(text(&every.line), "Tally · on studio");
    assert_clean_line(&every.line);

    let everywhere = sign(
        &SignWords {
            place: Place::EveryComputer {
                asked_on: "studio".into(),
            },
            ..sign_words_struct(Some(Facts::Permissions(vec![
                permission(Decision::KeepExisting, 1),
                permission(Decision::KeepExisting, 1),
            ])))
        },
        &app(),
    )
    .expect("ordinary signing has a prompt");
    assert_eq!(app_title(&everywhere), "Keep these 2 permissions?");
    assert_eq!(text(&everywhere.line), "Tally · on every computer");
    assert_clean_line(&everywhere.line);
}

#[test]
fn sign_settings_facts() {
    let words = prompt_for(Some(settings_facts()), choice(None, Reach::ThisComputer));
    assert_eq!(app_title(&words), "Approve this settings change");
    assert_eq!(text(&words.line), "on studio");
    assert_clean_line(&words.line);
}

#[test]
fn sign_install_facts() {
    let install = Install {
        automation: Automation {
            flow_id: "daily-briefing".into(),
            install_id: "inst-1".into(),
            version: 3,
            code_hash: "ab".repeat(32),
            computer: None,
        },
        runs_on: RunsOn::ThisComputer,
        permissions: vec![InstallPermission {
            // `InstallPermission::request_id` is not signed; it must never appear in the prompt.
            request_id: "unsigned-request-marker".into(),
            permission: permission(Decision::Use, 1),
        }],
        requests: Vec::new(),
        vault: None,
    };
    let words = prompt_for(
        Some(Facts::Install(install)),
        choice(Some(Lasts::WhileInstalled), Reach::EachPart),
    );
    assert_eq!(
        app_title(&words),
        "Install the automation “daily-briefing”?"
    );
    assert_eq!(
        text(&words.line),
        "As long as this version is installed · on studio"
    );
    assert_clean_line(&words.line);
    let title_sentence = match &words.title {
        CheckTitle::App(sentence) => sentence,
        CheckTitle::Card(_) => panic!("card title"),
    };
    no_naked_quotes(title_sentence);
    assert!(
        !text(title_sentence).contains("unsigned-request-marker")
            && !text(&words.line).contains("unsigned-request-marker")
    );
    let rendered = text(&words.line);
    assert!(rendered.find("As long as").unwrap() < rendered.find(" · on studio").unwrap());
}

#[test]
fn sign_secret_use_facts() {
    let key_words = prompt_for(
        Some(Facts::SecretUse(SecretUse {
            requests: vec![secret_request()],
        })),
        choice(Some(Lasts::Once), Reach::ThisComputer),
    );
    assert_eq!(app_title(&key_words), "Tally wants to use a secret");
    assert_eq!(text(&key_words.line), "Tally · Once · on studio");
    assert_clean_line(&key_words.line);

    let mut login_request = secret_request();
    if let Some(use_) = &mut login_request.says {
        use_.wants = Wants::Secret {
            name: "harbour".into(),
            secret_version: "1".into(),
            goes_to: Destination::Login {
                origins: vec!["https://example.com".into()],
            },
        };
    }
    let login_words = sign(
        &SignWords {
            choice: choice(
                Some(Lasts::Once),
                Reach::OnlyVault {
                    vault: "fed-computer:v1".into(),
                },
            ),
            vault: Some(VaultPlace {
                id: Some("fed-computer:v1".into()),
                name: Some("vault-pc".into()),
            }),
            ..sign_words_struct(Some(Facts::SecretUse(SecretUse {
                requests: vec![login_request],
            })))
        },
        &app(),
    )
    .expect("ordinary signing has a prompt");
    assert_eq!(
        app_title(&login_words),
        "Sign in to example.com with the saved login “harbour”?"
    );
    assert_eq!(text(&login_words.line), "Tally · Once · on vault-pc");
    assert_clean_line(&login_words.line);
}

#[test]
fn sign_vault_access_facts() {
    let access = VaultAccess {
        request_id: "req-1".into(),
        vault: None,
        who: VaultWho::Plugin("mailer".into()),
        change: VaultChange::Gives(VaultGrant {
            entries: VaultEntries::One("apikey:one".into()),
            right: VaultRight::Read,
        }),
        change_digest: "cd".repeat(32),
        made_at_ms: 1,
        ends_at_ms: 2,
    };
    let words = prompt_for(
        Some(Facts::VaultAccess(access.clone())),
        choice(None, Reach::ListedComputers),
    );
    assert_eq!(app_title(&words), "Give the plugin “mailer” more access?");
    assert_eq!(text(&words.line), "Until you revoke it · on studio");
    assert_clean_line(&words.line);

    let hostile = prompt_for(
        Some(Facts::VaultAccess(VaultAccess {
            who: VaultWho::Plugin("mailer”\n\u{202e}שלום\u{200b}".into()),
            ..access.clone()
        })),
        choice(None, Reach::ListedComputers),
    );
    assert_eq!(
        app_title(&hostile),
        "Give the plugin “\u{2068}mailer’ שלום\u{2069}” more access?"
    );
    let CheckTitle::App(title) = hostile.title else {
        panic!("a vault check has an app title");
    };
    no_naked_quotes(&title);

    let takes_in = VaultAccess {
        change: VaultChange::TakesIn {
            asked_name: "mailer".into(),
            label: None,
            gets: Vec::new(),
        },
        ..access
    };
    let enrolled = prompt_for(
        Some(Facts::VaultAccess(takes_in)),
        choice(None, Reach::ListedComputers),
    );
    assert_eq!(app_title(&enrolled), "Add the plugin “mailer”?");
}

#[test]
fn sign_without_facts_still_never_uses_a_card_title() {
    let words = prompt_for(None, choice(Some(Lasts::HourFromNow), Reach::ThisComputer));
    assert_eq!(app_title(&words), "Verify it’s you");
    assert_eq!(
        text(&words.line),
        "For an hour after you allow it · on studio"
    );
}

#[test]
fn a_prompt_for_different_holders_names_none_of_them() {
    let mut second = permission(Decision::Use, 1);
    second.rows[0].holder = phone_signed::Holder::Fonso {
        name: phone_signed::Named {
            id: "agent_ada".into(),
            name: Some("Ada".into()),
            named_by: "vault".into(),
            needs_id: false,
        },
        workers: None,
    };
    let words = prompt_for(
        Some(Facts::Permissions(vec![
            permission(Decision::Use, 1),
            second,
        ])),
        choice(None, Reach::ListedComputers),
    );
    assert_eq!(text(&words.line), "on studio");
    assert_clean_line(&words.line);
}
