//! The calls that go to a computer.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::events::Call;
use crate::text::Challenge;

/// What this version can show, in the words of the service that keeps the cards.
///
/// The same list has to go along with **every** call about approvals: `consent.list_pending` with each of its pages,
/// `consent.watch_pending`, `consent.get` and `consent.answer`, a no included. The service leaves out what the caller hasn't
/// declared, and it refuses an answer, also a no, that doesn't declare what the card came under. So with one list everywhere,
/// each card that came can also be declined.
///
/// These are the features of the default page. Some, such as `grant-card` and `secret-use-approval`, can bring cards whose yes is a
/// signature. Their yes requires the caller to send [`Event::Signing`](crate::Event::Signing). Until then the card shows its facts,
/// "Preparing" and only the no.
pub const CLIENT_FEATURES: [&str; 28] = [
    "option-group",
    "sandbox-escape-approval",
    "sandbox-escape-always",
    // Its button may say in clearer words what it allows. An app that compares the old words doesn't declare this.
    "sandbox-escape-always-label",
    "served-time",
    // Cards with a text to read first. With the second one they say whether that text is complete.
    "transient-preview",
    "transient-preview-once",
    // Choices on an ordinary card that count on several computers. Without the first one Approvals leaves out every option that
    // asks for a check of the person, so such a choice would be missing, and nobody would see that it is.
    "option-presence",
    "option-grant",
    // Permissions.
    "grant-card",
    "grant-card-groups",
    "grant-card-secrets",
    "grant-card-alternatives",
    // Keys for another port than 443 or for an address of digits. The vault takes such a key only when no app of the person lacks this.
    "secret-rule-port",
    "grant-card-batch",
    // The same with up to 64 permissions instead of 32. Whoever files such a card sees first that no app of the person lacks this.
    "grant-card-batch-64",
    // Settings.
    "config-plan",
    "config-plan-files",
    // Saved keys, `sudo` and SSH. Without the second one no new computer shows any of them.
    "secret-use-approval",
    "secret-use-envelope",
    // An hour that counts from the yes: given by the vault itself for a worker, and for a Fonso as a permission that this device
    // finishes when it signs. The vault offers the second one only when no app of the person lacks it.
    "secret-hour",
    "grant-hour",
    // A yes to a saved login that also presses the button on the page.
    "secret-sign-in",
    // Automations that ask for something to sign.
    "flow-install-grants",
    "flow-install-entry-statements",
    "flow-install-fleet-statements",
    // Programs that want into the vault.
    "vault-access-approval",
    // A file that brings the vault back. The card has a page of its own, outside of this crate.
    "vault-recovery-passkey",
];

/// Optional parts of the approval page that the host draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Draws {
    /// The folder group and its separate confirmation button, not just ordinary options.
    pub folder_choice: bool,
    /// The card on which a saved password goes to a program for one run: the whole warning, the program's file, every argument by itself
    /// and the purpose, all of it before a yes can be pressed. Without this, a computer files no such card for this app.
    pub program_input: bool,
}

/// The features to declare on host-owned calls such as list and watch. Use the same `draws` as the approval controller.
pub fn client_features(draws: Draws) -> Vec<String> {
    feature_names(draws)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

pub(crate) fn feature_names(draws: Draws) -> Vec<&'static str> {
    let mut features = Vec::from(CLIENT_FEATURES);
    if draws.folder_choice {
        features.push("folder-choice");
    }
    if draws.program_input {
        features.push("secret-program-input");
    }
    features
}

const SERVICE: &str = "cingulate";

pub(crate) fn read(computer: &str, id: &str, draws: Draws) -> Call {
    let params = json!({ "elicitationId": id, "clientFeatures": feature_names(draws) });
    Call {
        computer: computer.to_owned(),
        service: SERVICE,
        operation: "consent.get",
        params: params.to_string(),
    }
}

/// Opens the text that has to be read before a yes. It changes nothing but which challenge the computer takes from this device.
pub(crate) fn open_text(computer: &str, id: &str, draws: Draws) -> Call {
    let params = json!({ "elicitationId": id, "clientFeatures": feature_names(draws) });
    Call {
        computer: computer.to_owned(),
        service: SERVICE,
        operation: "consent.preview_open",
        params: params.to_string(),
    }
}

/// Asks which permissions a yes with these ticks would give. It takes what an answer takes, and stores nothing.
pub(crate) fn picked_grants(
    computer: &str,
    id: &str,
    selections: &BTreeMap<String, Vec<String>>,
    digest: &str,
    draws: Draws,
) -> Call {
    let params = json!({
        "elicitationId": id, "picksDigest": digest, "selections": selections,
        "clientFeatures": feature_names(draws),
    });
    Call {
        computer: computer.to_owned(),
        service: SERVICE,
        operation: "consent.picked_grants",
        params: params.to_string(),
    }
}

/// What an answer says beside the option.
#[derive(Default)]
pub(crate) struct Beside {
    /// What was chosen, and the digest that came with it, exactly as it came. Never for a no: the service refuses that.
    pub picks: Option<(BTreeMap<String, Vec<String>>, String)>,
    /// the device has checked the person, and the card asks for that.
    pub is_verified: bool,
    /// Whether programs are allowed in the project's other worktrees, too. Only for that yes, and only if the card has some: the
    /// service refuses it on every other answer, and that yes without it.
    pub worktrees: Option<bool>,
    /// The person has read the text that came with this. Only for a yes: the service refuses it on a no.
    pub challenge: Option<Challenge>,
    /// The members that a signature adds. Beside one there's never `userPresence`: the signature itself says that it was the
    /// person.
    pub signature: Option<Map<String, Value>>,
    pub sealed: Option<(u64, String, crate::Sealed)>,
}

pub(crate) fn answer(computer: &str, id: &str, option: &str, beside: Beside, draws: Draws) -> Call {
    let mut params = Map::new();
    params.insert("elicitationId".into(), id.into());
    params.insert("choiceId".into(), option.into());
    params.insert("clientFeatures".into(), json!(feature_names(draws)));
    if let Some((selections, digest)) = &beside.picks {
        params.insert("selections".into(), json!(selections));
        params.insert("picksDigest".into(), digest.as_str().into());
    }
    if let Some(worktrees) = beside.worktrees {
        params.insert("includeWorktrees".into(), worktrees.into());
    }
    if let Some(challenge) = beside.challenge {
        params.insert("previewChallenge".into(), challenge.into_text().into());
    }
    if let Some((round, id, sealed)) = beside.sealed {
        params.insert("expectedRound".into(), round.into());
        params.insert(
            "inputs".into(),
            json!([{"id": id, "enc": sealed.enc, "ciphertext": sealed.ciphertext}]),
        );
    }
    if let Some(signature) = beside.signature {
        params.extend(signature);
    } else if beside.is_verified {
        params.insert("userPresence".into(), "verified".into());
    }
    Call {
        computer: computer.to_owned(),
        service: SERVICE,
        operation: "consent.answer",
        params: Value::Object(params).to_string(),
    }
}

/// An answer to a card whose yes is a signature. Its members are finished, and only the features are added.
pub(crate) fn signed_answer(computer: &str, mut members: Map<String, Value>, draws: Draws) -> Call {
    members.insert("clientFeatures".into(), json!(feature_names(draws)));
    Call {
        computer: computer.to_owned(),
        service: SERVICE,
        operation: "consent.answer",
        params: Value::Object(members).to_string(),
    }
}
