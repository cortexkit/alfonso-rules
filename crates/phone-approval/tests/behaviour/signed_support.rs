//! Cards whose yes is a signature, made for one test, and the hand that signs.

use std::sync::LazyLock;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer as _, signature::Verifier as _};
use phone_approval::{
    Action, Allow, Event, NotHere, Sign, SignEnd, Signed, Signer, Signing, SigningHere, Switch,
    ToTheVault, VaultName, VaultNews, VaultStage, Yes,
};
use phone_signed::{Pairing, PublicKey, Session};
/// A file that `phone-signed` keeps.
pub use phone_signed_fakes::sample as recorded;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::support::{
    MINUTE, Names, Phone, SECOND, START, STUDIO, from_the_vault, names, own_fonso, with,
};

/// The vault of the computer that has the card, and the one of another computer.
pub const HERE: &str = "fed-computer:11111111111111111111111111111111";
pub const HOME: &str = "fed-computer:22222222222222222222222222222222";
/// How this phone is paired with every computer.
pub const PAIRING: &str = "11111111111111111111111111111111";

pub fn decode(text: &Value) -> Vec<u8> {
    let text = text.as_str().unwrap_or_else(|| panic!("no text: {text}"));
    URL_SAFE_NO_PAD.decode(text).expect("it's base64")
}

pub fn encode(bytes: &[u8]) -> Value {
    URL_SAFE_NO_PAD.encode(bytes).into()
}

/// What stands in a statement or an envelope.
pub fn parts(encoded: &Value) -> Value {
    serde_json::from_slice(&decode(encoded)).expect("it's JSON")
}

/// The text of a statement that says this.
pub fn canonical(value: &Value) -> Vec<u8> {
    let bytes = serde_json::to_vec(value).expect("it's JSON");
    cingulate_grant::canonicalize(&bytes).expect("it has a canonical form")
}

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// The text that is signed for several things, written by hand as the contract has it.
pub fn list_text(digests: &[String], key: &str) -> Vec<u8> {
    let digests: Vec<String> = digests.iter().map(|one| format!("\"{one}\"")).collect();
    let digests = digests.join(",");
    let signer = format!(r#"{{"fingerprint":"{key}","key":"device"}}"#);
    format!(r#"{{"digests":[{digests}],"kind":"signature-list/v1","signer":{signer}}}"#)
        .into_bytes()
}

/// The digests in a call or an answer, if they are as the contract wants them.
pub fn digests_in(of: &Value) -> Vec<String> {
    let digests = of["digests"].as_array().expect("a list").iter();
    let digests: Vec<String> = digests
        .map(|one| one.as_str().expect("a text").to_owned())
        .collect();
    assert!((2..=32).contains(&digests.len()), "{of}");
    assert!(digests.is_sorted_by(|one, next| one < next), "{of}");
    digests
}

// ---- Keys ----

/// The approval key as it would lie in the phone.
pub struct Key(SigningKey);

impl Key {
    pub fn new(seed: u8) -> Self {
        Self(SigningKey::from_slice(&[seed; 32]).expect("it's a key"))
    }

    pub fn public(&self) -> PublicKey {
        let point = self.0.verifying_key().to_encoded_point(false);
        PublicKey::new(point.as_bytes()).expect("it's a key")
    }

    /// Whether this is a signature of these bytes by this key.
    pub fn fits(&self, bytes: &[u8], signature: &[u8]) -> bool {
        let signature = Signature::from_der(signature);
        signature.is_ok_and(|signature| self.0.verifying_key().verify(bytes, &signature).is_ok())
    }

    pub fn sign(&self, bytes: &[u8]) -> Vec<u8> {
        let signature: Signature = self.0.sign(bytes);
        signature.to_der().as_bytes().to_vec()
    }
}

/// The key of the phone in these tests. The vault's own samples were signed with it, too.
pub fn own_key() -> Key {
    Key::new(7)
}

pub fn pairing() -> Pairing {
    Pairing::new(PAIRING).expect("32 digits")
}

pub fn session(count: u32) -> Session {
    Session::new(&"01".repeat(32), pairing(), &format!("pairing:{count}")).expect("it's sound")
}

/// Everything that a signature can name.
pub fn signer() -> Signer {
    Signer {
        key: own_key().public(),
        pairing: Some(pairing()),
        session: Some(session(1)),
    }
}

// ---- Cards ----

/// What a Fonso asks for on an older computer: a saved key, for one of four lengths. The vault keeps it for ten minutes.
pub fn request(number: u32) -> Value {
    json!({
        "v": "ck-secret-use-statement/v1", "agent_id": "agent-lark", "coverage": "scope",
        "durations": ["once", "hour", "session", "permanent"], "member_id": HERE,
        "request_expires_at_ms": START + 9 * MINUTE, "request_id": request_id(number),
        "scope": {"epoch": 7, "kind": "head", "owner": "reserved:example", "ref": "H"},
        "secret": {"incarnation": "00000000000000000000000000000149", "kind": "agent_api_key", "name": format!("key {number}")},
        "use": {"host": "x.test", "location": "header:X-Api-Key", "path_prefix": "/repos"},
    })
}

/// The same on a new computer. Its yes goes only to the card.
pub fn fleet_request(number: u32) -> Value {
    with(request(number), |says| {
        says["v"] = json!("ck-secret-use-statement/v4");
        says["mode"] = json!("fleet");
        says["durations"] = json!(["once", "session"]);
    })
}

/// The same for a key that lies in the vault of another computer.
pub fn request_at_home(number: u32) -> Value {
    with(request(number), |says| {
        says["v"] = json!("ck-secret-use-statement/v2");
        says["member_id"] = json!(HOME);
        says["asking_member_id"] = json!(HERE);
    })
}

pub fn request_id(number: u32) -> String {
    format!("01HF7YAT{number:018}")
}

/// Members whose words nobody has signed. None of them may reach the page.
fn unsigned(kind: &str, body: Value) -> Value {
    let mut card = json!({
        "elicitationId": "el_1", "kind": kind, "state": "pending",
        "createdAtMs": START, "expiresAtMs": START + 10 * MINUTE,
        "title": "UNSIGNED title", "prompt": "UNSIGNED prompt", "noAnswer": "UNSIGNED silence",
        "target": {"kind": "app", "label": "UNSIGNED target"},
        "facts": [{"label": "UNSIGNED fact", "value": "UNSIGNED value"}],
        "requesterLabel": "reserved:UNSIGNED", "requesterName": "UNSIGNED name", "default": "decline",
        "options": [
            {"id": "allow", "label": "UNSIGNED yes", "effect": "grant"},
            {"id": "decline", "label": "UNSIGNED no", "effect": "decline"},
        ],
    });
    for (name, value) in body.as_object().expect("an object") {
        card[name] = value.clone();
    }
    card
}

fn items(statements: &[Value]) -> Vec<Value> {
    let item = |says: &Value| json!({"request_id": says["request_id"], "statement_b64url": encode(&canonical(says))});
    statements.iter().map(item).collect()
}

/// A Fonso's card with these requests.
pub fn uses(statements: &[Value]) -> Value {
    unsigned(
        "secret_use",
        json!({"secretUse": {"items": items(statements)}}),
    )
}

/// The card for a change of settings, in this round.
pub fn settings(round: u64) -> Value {
    let mut card = unsigned(
        "config_plan",
        json!({"configPlan": {
            "plan_digest": "sha256:ab", "base_revision": "42",
            "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null},
            "changes": [{
                "module_id": "lamp", "path": "/brightness", "old": 1, "new": 4,
                "old_source": "default", "new_source": "user", "apply": "live",
            }],
        }}),
    );
    card["options"][0] = json!({"id": "approve", "label": "UNSIGNED yes", "effect": "choose"});
    if round > 0 {
        card["round"] = json!(round);
    }
    card
}

/// The same settings filed again, because the last approval couldn't be checked.
pub fn unverified(round: u64) -> Value {
    with(settings(round), |card| {
        card["unverified"] = json!({"code": "key", "reported_at_ms": START});
    })
}

fn flow() -> Value {
    json!({
        "flow_id": "daily-fetch", "install_id": "install-A", "version": 7,
        "code_hash": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    })
}

/// What an automation asks the vault for. On a new computer the card hears no envelope.
pub fn connection(number: u32, is_fleet: bool) -> Value {
    let mut says = json!({
        "v": "ck-secret-flow-connect-statement/v1", "durations": ["version"], "flow": flow(), "member_id": HERE,
        "connect": {"connect_ref": format!("mail-{number}"), "name": "work-mail", "provider": "example-mail"},
        "request_expires_at_ms": START + 9 * MINUTE, "request_id": request_id(number),
        "use": {"host": "x.test", "location": "header:X-Api-Key", "methods": ["GET"], "path_prefix": "/repos"},
    });
    if is_fleet {
        says["v"] = json!("ck-secret-flow-connect-statement/v2");
        says["mode"] = json!("fleet");
    }
    says
}

/// The owner's sample of a permission on the card of an automation.
static PERMISSION: LazyLock<Value> = LazyLock::new(|| {
    let sample = recorded("flow-install-grants-v1/two-keys.json");
    let card = &sample["routes"]["paired-phone"]["get"]["reply"]["result"];
    card["flowInstall"]["secrets"][0]["grant"].clone()
});

/// One permission of an automation, made at this time.
pub fn permission(number: u32, made: i64) -> Value {
    let grant_id = format!("{number:032x}");
    let payload = with(parts(&PERMISSION["payload_b64url"]), |payload| {
        payload["grant_id"] = json!(grant_id)
    });
    let payload = canonical(&payload);
    let record = with(parts(&PERMISSION["record_b64url"]), |record| {
        record["id"] = json!(grant_id);
        record["issued_at_ms"] = json!(made);
        record["deliver_until_ms"] = json!(made + 60 * MINUTE);
        record["payload_digest"] = json!(digest(&payload));
    });
    json!({
        "request_id": request_id(100_000 + number),
        "grant": {
            "record_b64url": encode(&canonical(&record)), "payload_b64url": encode(&payload),
            "rows": PERMISSION["rows"],
        },
    })
}

/// The card of an automation with these permissions and requests.
pub fn install(permissions: &[Value], statements: &[Value]) -> Value {
    let mut secrets = permissions.to_vec();
    secrets.extend(items(statements));
    let mut card = unsigned(
        "flow_install",
        json!({"flowInstall": {"flow": "daily-fetch", "flow_identity": flow(), "secrets": secrets}}),
    );
    // Everything that the vault is asked for is one signed thing.
    if permissions.len() + usize::from(!statements.is_empty()) > 1 {
        card["signatureList"] = json!(true);
    }
    card["title"] = json!("Install daily-fetch");
    card["facts"] = json!([{"label": "Runs", "value": "Each day"}]);
    card["explanation"] = json!({"label": "What it does", "text": "It fetches."});
    card["source"] = json!({"language": "typescript", "text": "fetch()"});
    card
}

/// The owner's sample of a plugin's request.
static ACCESS: LazyLock<Value> = LazyLock::new(|| {
    let all = recorded("vault-statements-v1.1/statements.json");
    let cases = all["cases"].as_array().or(all["statements"].as_array());
    let sample = (cases.expect("a list").iter())
        .find(|case| case["name"] == "vault-access-grant")
        .expect("it's there");
    parts(&sample["statement_b64url"])
});

/// What a plugin asks for that wants into the vault.
pub fn access_request(made: i64) -> Value {
    with(ACCESS.clone(), |says| {
        says["computer"] = json!(HERE);
        says["issued_at_ms"] = json!(made);
        // The vault gives every such request an hour.
        says["expires_at_ms"] = json!(made + 60 * MINUTE);
    })
}

/// The card with this request.
pub fn access_card(says: &Value) -> Value {
    let encoded = encode(&canonical(says));
    unsigned(
        "vault_access",
        json!({"vaultAccess": {"statement_b64url": encoded}}),
    )
}

pub fn access() -> Value {
    access_card(&access_request(START))
}

// ---- The phone ----

/// The names that a phone has which is paired with both computers.
pub fn all_names() -> Names {
    let vault = |id: &str, name: &str| VaultName {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let mut names = Names {
        vaults: vec![vault(HERE, "studio"), vault(HOME, "home")],
        ..names()
    };
    let others = [
        ("agent-cedar", "Cedar"),
        ("agent-marble", "Marble"),
        ("agent-wren", "Wren"),
    ];
    let others = others.map(|(id, name)| own_fonso(id, name));
    names.computers.own_fonsos.extend(others);
    from_the_vault(names, HERE)
}

impl Phone {
    /// A phone with this card open and read, that may sign for it, long enough for a tap.
    pub fn signs(card: &Value) -> Self {
        let mut phone = Self::with(card);
        phone.does(Event::Names(all_names()));
        phone.is_ready();
        phone.waits(SECOND);
        phone
    }

    pub fn is_ready(&mut self) -> Vec<Action> {
        self.may_sign(SigningHere::Ready(Box::new(signer())))
    }

    pub fn cannot(&mut self, why: NotHere) -> Vec<Action> {
        self.may_sign(SigningHere::Not(why))
    }

    /// Says it with a clock of the computer that agrees with the phone's.
    pub fn may_sign(&mut self, here: SigningHere) -> Vec<Action> {
        let clock = Some(self.now.real - self.now.steady);
        self.may_sign_at(here, clock)
    }

    pub fn may_sign_at(&mut self, here: SigningHere, clock: Option<i64>) -> Vec<Action> {
        let about = self.approval.signs_for().expect("it could be signed");
        let second = self.second.clone();
        self.does(Event::Signing(Signing {
            about,
            here,
            clock,
            second,
        }))
    }

    pub fn signed(&self) -> Signed {
        self.page().signed.expect("a signed card is open")
    }

    pub fn yes(&self) -> Yes {
        let signed = self.signed();
        signed
            .yes
            .unwrap_or_else(|| panic!("no yes: {:?}", signed.no_yes))
    }

    /// The ids of the lengths.
    pub fn lengths(&self) -> Vec<String> {
        let lengths = self.signed().lengths;
        lengths.into_iter().map(|choice| choice.id).collect()
    }

    /// A tap on the yes exactly as the page shows it.
    pub fn allows(&mut self) -> Vec<Action> {
        let yes = self.yes();
        let allow = Allow {
            version: self.page().version,
            length: yes.choice.id,
            things: yes.things,
        };
        self.does(Event::Allow(allow))
    }

    /// The yes, with a second tap if it takes one.
    pub fn allows_for_sure(&mut self) -> Sign {
        let actions = self.allows();
        let actions = if self.yes().is_armed {
            assert_eq!(actions, [], "a first tap does nothing");
            self.waits(SECOND);
            self.allows()
        } else {
            actions
        };
        sign_of(&actions).expect("a signature is asked for")
    }

    pub fn switches(&mut self, number: u32, on: bool) {
        let version = self.page().version;
        let thing = request_id(number);
        assert_eq!(self.does(Event::Switch { version, thing, on }), []);
    }

    pub fn chooses(&mut self, length: &str) {
        let version = self.page().version;
        let length = length.to_owned();
        assert_eq!(self.does(Event::Length { version, length }), []);
    }

    /// The person holds the finger on the sensor.
    pub fn gives(&mut self, sign: &Sign) -> Vec<Action> {
        let signature = own_key().sign(&sign.bytes);
        self.does(Event::Signed(sign.id, SignEnd::Signature(signature)))
    }

    /// Everything from the tap to the signature.
    pub fn allows_and_signs(&mut self) -> Vec<Action> {
        let sign = self.allows_for_sure();
        let actions = self.gives(&sign);
        assert_eq!(sign_of(&actions), None, "a card takes one signature");
        actions
    }

    pub fn vault_says(&mut self, stage: VaultStage) -> Vec<Action> {
        let id = self.page().id;
        self.does(Event::Vault(VaultNews {
            computer: STUDIO.to_owned(),
            id,
            round: 0,
            stage,
        }))
    }
}

pub fn sign_of(actions: &[Action]) -> Option<Sign> {
    actions.iter().find_map(|action| match action {
        Action::Sign(sign) => Some((**sign).clone()),
        _ => None,
    })
}

pub fn handed_of(actions: &[Action]) -> Option<ToTheVault> {
    actions.iter().find_map(|action| match action {
        Action::ToTheVault(yes) => Some((**yes).clone()),
        _ => None,
    })
}

/// Which things are on, in their order.
pub fn on(things: &[Switch]) -> Vec<bool> {
    things.iter().map(|thing| thing.is_on).collect()
}
