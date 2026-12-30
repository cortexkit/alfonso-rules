use phone_approval::{
    Action, By, Checked, Draws, Ending, Event, Reading, State, Tap, client_features,
};
use serde_json::{Value, json};

use crate::support::{OTHER, OWN, Phone, SECOND, answer_of, answered, check_of, id, sample_card};
use crate::texts::opening_of;

pub(super) const DRAWS: Draws = Draws {
    folder_choice: true,
    program_input: false,
};
const NARROW: &str = "allow_scope_1";
const SUGGESTED: &str = "allow_scope";
const WIDE: &str = "allow_scope_3";

pub(super) fn invented() -> Value {
    sample_card("folder-choice-v1-invented/phone-get-reply.json", "")
}

pub(super) fn choose(phone: &mut Phone, id: &str) -> Vec<Action> {
    phone.does(Event::ChooseFolder {
        version: phone.page().version,
        option: id.into(),
    })
}

fn shown_tap(phone: &Phone) -> Tap {
    let page = phone.page();
    Tap {
        version: page.version,
        choices: page.choices,
        option: page.folder_choice.unwrap().chosen.id,
    }
}

fn check_chosen(phone: &Phone, id: &str, folder: &str) {
    let chosen = phone.page().folder_choice.unwrap().chosen;
    assert_eq!((chosen.id.as_str(), chosen.folder.as_str()), (id, folder));
}

#[test]
fn the_suggested_folder_is_chosen_first_and_only_offered_folders_can_be_selected() {
    let mut phone = Phone::with_draws(&invented(), DRAWS);
    check_chosen(&phone, SUGGESTED, "/home/ada/Work/orchard");
    for id in ["allow_once", "deny", "/home/ada", "missing"] {
        assert_eq!(choose(&mut phone, id), []);
        check_chosen(&phone, SUGGESTED, "/home/ada/Work/orchard");
    }
    assert_eq!(choose(&mut phone, NARROW), []);
    check_chosen(&phone, NARROW, "/home/ada/Work/orchard/plans");
    assert!(matches!(phone.state(), State::Open { .. }));
}

#[test]
fn a_new_read_keeps_an_exact_choice_but_not_its_id_alone() {
    let mut card = invented();
    let mut phone = Phone::new_with_draws(DRAWS);
    phone.opens(Some(&card), id(&card));
    assert_eq!(choose(&mut phone, NARROW), []);
    card["title"] = json!("Change a file");
    phone.reads(&card);
    check_chosen(&phone, NARROW, "/home/ada/Work/orchard/plans");

    card["options"][1]["folder"] = json!("/home/ada/Work/orchard/another");
    phone.hears(&card);
    check_chosen(&phone, SUGGESTED, "/home/ada/Work/orchard");

    let with_folders = card.clone();
    assert_eq!(choose(&mut phone, WIDE), []);
    for option in card["options"].as_array_mut().unwrap() {
        option.as_object_mut().unwrap().remove("folder");
    }
    phone.hears(&card);
    assert!(phone.page().folder_choice.is_none());
    phone.hears(&with_folders);
    check_chosen(&phone, SUGGESTED, "/home/ada/Work/orchard");
}

#[test]
fn a_tap_on_an_old_folder_cannot_send_for_a_new_folder_under_the_same_id() {
    let mut card = invented();
    let mut phone = Phone::with_draws(&card, DRAWS);
    let tap = shown_tap(&phone);
    // Keep the new path readable and distinct while it still lies strictly between its neighbors.
    card["options"][2]["folder"] = json!("/home/ada/Work/orchard/planning");
    card["options"][1]["folder"] = json!("/home/ada/Work/orchard/planning/plans");
    phone.hears(&card);
    phone.waits(SECOND);
    check_chosen(&phone, SUGGESTED, "/home/ada/Work/orchard/planning");
    assert_ne!(phone.page().version, tap.version);
    assert_eq!(phone.does(Event::Tap(tap)), []);
    assert!(answer_of(&phone.taps(SUGGESTED)).is_some());
}

#[test]
fn a_queued_answer_cannot_leave_for_a_changed_folder() {
    let mut card = invented();
    let mut phone = Phone::with_draws(&card, DRAWS);
    let (answer, _) = answer_of(&phone.taps(SUGGESTED)).unwrap();
    assert!(phone.approval.may_leave(answer));
    card["options"][2]["folder"] = json!("/home/ada/Work/orchard/planning");
    card["options"][1]["folder"] = json!("/home/ada/Work/orchard/planning/plans");
    phone.hears(&card);
    assert!(!phone.approval.may_leave(answer));
}

#[test]
fn the_confirmation_sends_the_id_for_the_narrower_suggested_or_wider_folder() {
    let card = invented();
    for (id, folder) in [
        (NARROW, "/home/ada/Work/orchard/plans"),
        (SUGGESTED, "/home/ada/Work/orchard"),
        (WIDE, "/home/ada/Work"),
    ] {
        let mut phone = Phone::with_draws(&card, DRAWS);
        assert_eq!(choose(&mut phone, id), []);
        check_chosen(&phone, id, folder);
        let other = if id == SUGGESTED { NARROW } else { SUGGESTED };
        assert_eq!(phone.taps(other), [], "an unchosen folder has no button");
        let (_, params) = answer_of(&phone.does(Event::Tap(shown_tap(&phone)))).unwrap();
        assert_eq!(params["choiceId"], id);
        assert!(params.get("folder").is_none());
        assert_eq!(phone.taps(id), []);
    }
    for id in ["allow_once", "deny"] {
        let mut phone = Phone::with_draws(&card, DRAWS);
        assert_eq!(choose(&mut phone, WIDE), []);
        let (_, params) = answer_of(&phone.taps(id)).unwrap();
        assert_eq!(params["choiceId"], id);
    }
}

#[test]
fn the_folder_can_be_chosen_when_the_computer_is_away_but_not_answered() {
    let card = invented();
    let mut phone = Phone::with_draws(&card, DRAWS);
    phone.lists(&[]);
    phone.does(Event::Read(phone.reading.unwrap(), Reading::Failed));
    assert_eq!(phone.state(), State::Away);
    assert_eq!(choose(&mut phone, WIDE), []);
    check_chosen(&phone, WIDE, "/home/ada/Work");
    assert_eq!(phone.taps(WIDE), []);
    phone.does(Event::LookAgain);
    phone.reads(&card);
    assert!(matches!(phone.state(), State::Open { .. }));
    check_chosen(&phone, WIDE, "/home/ada/Work");
}

#[test]
fn a_folder_yes_waits_for_the_same_identity_check_as_an_ordinary_yes() {
    let mut card = invented();
    card["options"][1]["require_presence"] = json!(true);
    let mut phone = Phone::with_draws(&card, DRAWS);
    assert_eq!(choose(&mut phone, NARROW), []);
    let actions = phone.taps(NARROW);
    assert!(matches!(actions.as_slice(), [Action::Check(..)]));
    let check = check_of(&actions).unwrap();
    let (_, params) = answer_of(&phone.is_checked(check, Checked::Verified)).unwrap();
    assert_eq!(params["choiceId"], NARROW);
    assert_eq!(params["userPresence"], "verified");

    let mut phone = Phone::with_draws(&card, DRAWS);
    assert_eq!(choose(&mut phone, NARROW), []);
    let check = check_of(&phone.taps(NARROW)).unwrap();
    let settled = answered(&card, WIDE, Some(OTHER));
    phone.hears(&settled);
    assert!(matches!(phone.state(), State::Settled(_)));
    assert!(phone.page().folder_choice.is_none());
    assert_eq!(phone.is_checked(check, Checked::Verified), []);
}

#[test]
fn a_settled_card_keeps_the_chosen_label_and_the_device_that_gave_the_yes() {
    let card = invented();
    let mut phone = Phone::with_draws(&card, DRAWS);
    assert_eq!(choose(&mut phone, NARROW), []);
    assert!(answer_of(&phone.taps(NARROW)).is_some());
    let mut settled = answered(&card, NARROW, Some(OWN));
    let mut option = card["options"][1].clone();
    option.as_object_mut().unwrap().remove("folder");
    settled["options"] = json!([option]);
    settled.as_object_mut().unwrap().remove("suggestedIs");
    phone.hears(&settled);
    assert!(phone.page().folder_choice.is_none());
    let State::Settled(settled) = phone.state() else {
        panic!("the card has ended")
    };
    assert_eq!(settled.by, By::ThisPhone);
    let Ending::Allowed(Some(label)) = settled.how else {
        panic!("the answer's label is shown")
    };
    assert_eq!(label.text, card["options"][1]["label"]);
}

#[test]
fn malformed_folder_members_do_not_take_the_ordinary_buttons_away() {
    for field in ["home", "suggestedIs", "paths", "pattern", "operation"] {
        let mut card = invented();
        card[field] = json!({"unreadable": true});
        let mut phone = Phone::with_draws(&card, DRAWS);
        assert!(answer_of(&phone.taps(SUGGESTED)).is_some(), "{field}");
    }
    let mut card = invented();
    card["options"][1]["folder"] = json!(false);
    let mut phone = Phone::with_draws(&card, DRAWS);
    assert!(phone.page().folder_choice.is_none());
    assert!(answer_of(&phone.taps(NARROW)).is_some());
}

#[test]
fn a_folder_tag_does_not_replace_a_permission_button() {
    let mut card = invented();
    card["options"][1]["grant"] = json!({});
    let mut phone = Phone::with_draws(&card, DRAWS);
    assert!(phone.page().folder_choice.is_none());
    assert!(phone.offer(NARROW).pale.is_some());
    assert_eq!(phone.taps(NARROW), []);
    assert!(answer_of(&phone.taps(SUGGESTED)).is_some());
}

#[test]
fn the_opt_in_is_the_same_for_all_calls_and_defaults_to_the_old_list() {
    let program = Draws {
        program_input: true,
        ..Draws::default()
    };
    for (draws, more) in [
        (Draws::default(), &[][..]),
        (DRAWS, &["folder-choice"]),
        (program, &["secret-program-input"]),
    ] {
        let mut expected = Vec::from(phone_approval::CLIENT_FEATURES);
        expected.extend(more);
        // The host builds the list and watch calls. It supplies the controller's same drawing options.
        let list = json!({ "clientFeatures": client_features(draws), "cursor": "next" });
        let watch = json!({ "clientFeatures": client_features(draws) });
        let mut phone = Phone::new_with_draws(draws);
        let card = invented();
        let actions = phone.does(Event::Open(phone_approval::Opening {
            computer: crate::support::STUDIO.into(),
            id: id(&card).into(),
            card: Some(phone.came(&card)),
            names: crate::support::names(),
            own_device: None,
        }));
        let [Action::Read(_, get)] = actions.as_slice() else {
            panic!("expected a get")
        };
        assert_eq!(get.operation, "consent.get");
        let get: Value = serde_json::from_str(&get.params).unwrap();
        phone.reads(&card);
        phone.waits(SECOND);
        assert_eq!(phone.page().folder_choice.is_some(), draws.folder_choice);
        let (_, answer) = answer_of(&phone.taps("deny")).unwrap();

        let mut phone = Phone::new_with_draws(draws);
        let mut ordinary = crate::support::card();
        ordinary["transientPreview"] = json!({"label": "Draft", "bytes": 12});
        phone.opens(None, id(&ordinary));
        let (_, preview) = opening_of(&phone.reads(&ordinary)).unwrap();
        for request in [list, watch, get, answer, preview] {
            assert_eq!(request["clientFeatures"], json!(expected));
        }
    }
}

const RECORDED: &str = "folder-choice-v1/cards.json";
const RECORDED_ANSWERS: &str = "folder-choice-v1/answers.json";

#[test]
fn every_recorded_folder_can_be_chosen_and_answered() {
    for (case, count) in [
        ("phone-with", 6),
        ("paired_app-with", 6),
        ("rtl-folder", 2),
        ("windows-drive", 2),
        ("windows-share", 2),
    ] {
        let card = sample_card(RECORDED, &format!("/{case}/get/reply/result"));
        let options = card["options"].as_array().unwrap();
        let folders: Vec<_> = (options.iter())
            .filter_map(|it| Some((it["id"].as_str()?, it["folder"].as_str()?)))
            .collect();
        assert_eq!(folders.len(), count, "{case}");
        let phone = Phone::with_draws(&card, DRAWS);
        let suggested = card["pattern"].as_str().unwrap();
        let suggested = &suggested[..suggested.len() - "/**".len()];
        check_chosen(&phone, SUGGESTED, suggested);
        for (id, folder) in folders {
            let mut phone = Phone::with_draws(&card, DRAWS);
            choose(&mut phone, id);
            check_chosen(&phone, id, folder);
            let (_, params) = answer_of(&phone.does(Event::Tap(shown_tap(&phone)))).unwrap();
            assert_eq!(params["choiceId"], id, "{case}");
        }
    }
}

#[test]
fn a_recorded_card_without_the_feature_has_its_three_answers() {
    let card = sample_card(RECORDED, "/phone-without/get/reply/result");
    for draws in [Draws::default(), DRAWS] {
        for id in ["allow_once", SUGGESTED, "deny"] {
            let mut phone = Phone::with_draws(&card, draws);
            assert!(phone.page().folder_choice.is_none());
            let (_, params) = answer_of(&phone.taps(id)).unwrap();
            assert_eq!(params["choiceId"], id);
        }
    }
}

#[test]
fn the_recorded_answers_end_the_card_with_the_folder_that_was_chosen() {
    for case in ["narrower", "suggested", "wider"] {
        let at = |pointer: &str| sample_card(RECORDED_ANSWERS, &format!("/{case}{pointer}"));
        let request = at("/answer/request/params");
        let reply = at("/answer/reply");
        let settled = reply["result"]["elicitation"].clone();
        let id = request["choiceId"].as_str().unwrap();

        let mut card = sample_card(RECORDED, "/phone-with/get/reply/result");
        card["elicitationId"] = settled["elicitationId"].clone();
        let mut phone = Phone::with_draws(&card, DRAWS);
        choose(&mut phone, id);
        let (_, params) = answer_of(&phone.does(Event::Tap(shown_tap(&phone)))).unwrap();
        for member in ["choiceId", "elicitationId"] {
            assert_eq!(params[member], request[member], "{case}");
        }
        phone.hears(&settled);
        let State::Settled(ended) = phone.state() else {
            panic!("{case}: the card has ended")
        };
        let Ending::Allowed(Some(label)) = ended.how else {
            panic!("{case}: the answer's label is shown")
        };
        let chosen = (card["options"].as_array().unwrap().iter()).find(|it| it["id"] == id);
        assert_eq!(label.text, chosen.unwrap()["label"], "{case}");
    }
}
