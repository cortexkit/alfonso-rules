//! From a choice to the bytes, and from the signature to the answer.

use std::fmt;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::canonicalize;
use cingulate_statements::{Device, Duration, Envelope, EnvelopeError, Statement, StatementSet};
use cortexkit_fleet_records::signing_input;
use serde_json::{Map, Value, json};

use crate::{
    card::{SignedCard, What},
    checks::{Check, MAX_PICKED, MAX_THINGS, Thing, digest, signer},
    choice::ChoiceGrant,
    entry::Entry,
    json::MAX_INTEGER,
    keys::{ApprovalKey, Pairing, PublicKey, Session},
    statement::{Names, VaultCall, Way, Window, rules, vault},
    time::{Now, TimeState, Timing},
};

/// What the vault takes as the name of a card. It's only for its own list, so another one is left out.
const MAX_CARD_REF: usize = 64;

/// What a signature of this phone names it by. The statement decides which of them it needs, and says so if it's missing.
#[derive(Clone, Copy, Debug)]
pub struct SignsAs<'a> {
    /// The approval key. It makes every signature, also where the bytes name the pairing.
    pub key: &'a ApprovalKey,
    /// The pairing with the computer **whose vault it is**, for the older ones of the vault's statements. See
    /// [`SignedCard::vault_first`].
    ///
    /// The vault wants its own pairing in the envelope. Approvals, on the card's computer, wants the one with itself in the
    /// very same bytes. When the two are different computers, that only works because this phone has **one key for all its
    /// pairings,** and the fingerprint comes from that key alone. A phone with a second one couldn't answer such a card.
    pub pairing: Option<&'a Pairing>,
    /// The session with the card's computer, for settings.
    pub session: Option<&'a Session>,
}

const SETTINGS_STATEMENT: &str = "ck-config-consent/v3";
const MAX_STATEMENT_BYTES: usize = 4_096;

/// Everything that is signed for one yes. All of it is made before the person is asked, and they are asked once.
#[derive(Clone)]
pub struct ToSign {
    key: ApprovalKey,
    check: Check,
    /// The answer without what the signature adds.
    answer: Map<String, Value>,
    form: Form,
    vault: Option<First>,
    transfer_envelope_sha256: Option<String>,
}

/// Without the bytes and the half-made answer. The same bytes with a signature are a permission, so they don't belong into
/// any log.
impl fmt::Debug for ToSign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToSign")
            .field("is_over_several", &self.check.is_over_several())
            .field("is_for_the_vault", &self.is_for_the_vault())
            .finish_non_exhaustive()
    }
}

/// What goes to the vault first.
#[derive(Clone)]
struct First {
    call: VaultCall,
    id: Option<String>,
    /// The call's parameters without the signature.
    params: Map<String, Value>,
    requests: Vec<String>,
    all_or_nothing: bool,
    window: Window,
}

/// A yes that goes to a vault first and then to its card: both calls, finished.
///
/// **Both texts go out as they are, each time.** A vault counts an envelope once and answers a repeat with what it said the
/// first time, so whoever sends them again sends the same bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct ForTheVault {
    /// Which call of the vault.
    pub call: VaultCall,
    /// Which vault: `fed-computer:` and 32 digits. `None` if it's the one of the card's computer.
    pub vault: Option<String>,
    /// The parameters of that call, as JSON.
    pub params: String,
    /// The ids of the requests that were signed, in their order. The vault answers in the same one.
    pub requests: Vec<String>,
    /// The card may only hear of the yes when the vault has granted all of them.
    pub all_or_nothing: bool,
    /// The parameters of the card's own `consent.answer`, as JSON, `clientFeatures` included.
    pub answer: String,
    /// The end of the first of the requests to end, by the clock of the vault's computer.
    pub ends_at_ms: i64,
}

/// Without the texts, which hold a signature.
impl fmt::Debug for ForTheVault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ForTheVault")
            .field("call", &self.call)
            .field("vault", &self.vault)
            .field("requests", &self.requests.len())
            .field("all_or_nothing", &self.all_or_nothing)
            .field("ends_at_ms", &self.ends_at_ms)
            .finish_non_exhaustive()
    }
}

/// Where the signature of the only thing stands in the answer. A signature over several always stands in the same place.
#[derive(Clone, Debug)]
enum Form {
    /// Beside the card's one permission.
    One,
    /// With the id of this permission.
    Named(String),
    Beside,
    /// There are several permissions and nothing else.
    List,
}

/// Why there's nothing to sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CantSign {
    /// The card doesn't offer this choice, or nothing at all.
    NotOffered,
    /// Not at this time.
    Time(TimeState),
    /// Settings need the facts of the session with this computer.
    NoSession,
    /// The vault's older statements need the pairing with its computer.
    NoPairing,
    /// What would be signed doesn't fit into the form. That doesn't happen with a card of a real computer.
    Form,
}

/// Why there's no answer. Then nothing is sent, and the signature is thrown away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoAnswer {
    /// The public key isn't the one that the bytes were made for.
    OtherKey,
    /// This yes takes the other way: [`ToSign::for_the_vault`] and not [`ToSign::answer`], or the other way round.
    OtherWay,
    /// It isn't a signature of these bytes by this key.
    Wrong,
}

impl SignedCard {
    /// Makes the bytes for a yes. One signature over them is all that it needs.
    ///
    /// `now` should be the time of the computer that will check them: it stands in the statements. For a yes that goes to a
    /// vault first that's the vault's, see [`SignedCard::vault_first`], and for all others the card's. Connected Devices
    /// takes a yes to settings only up to 30 seconds before the card was made or after it ends, and a vault takes one for
    /// 120 seconds.
    ///
    /// A clock that is up to five minutes behind the first moment that a vault takes doesn't stop anything. The envelope
    /// then names that moment.
    pub fn prepare(&self, choice: &str, by: SignsAs<'_>, now: Now) -> Result<ToSign, CantSign> {
        let key = by.key;
        let offer = self.offer(choice).ok_or(CantSign::NotOffered)?;
        match self.timing(choice, now).map(|timing| timing.state) {
            Some(TimeState::Open) => {}
            Some(state) => return Err(CantSign::Time(state)),
            None => return Err(CantSign::NotOffered),
        }
        let time = whole(now.ms)?;
        let mut answer = self.answer(&offer.option);
        let mut vault = None;
        let mut transfer_envelope_sha256 = None;
        let (things, form) = match &offer.what {
            What::Single(entry) => (vec![permission(entry, key)], Form::One),
            What::Chosen(entry) => (vec![permission(entry, key)], named(entry)),
            What::Hour(hour) => {
                let begins = hour.begins(now.ms);
                let (record, digest) = hour.at(begins)?;
                answer.insert("issuedAtMs".to_owned(), whole(begins)?.into());
                let thing = Thing {
                    digest,
                    alone: signing_input(&record, &signer(key)),
                };
                (vec![thing], Form::Named(hour.grant_id().to_owned()))
            }
            What::Each(entries) => {
                let form = match entries.as_slice() {
                    [only] => named(only),
                    _ => Form::List,
                };
                let all = entries.iter().map(|entry| permission(entry, key));
                (all.collect(), form)
            }
            What::Vault { set, duration, .. } => {
                let (envelope, _) = secret_use(set, *duration, by, self.made_at_ms, now)?;
                let request_id = (set.statements().first())
                    .ok_or(CantSign::Form)?
                    .request_id();
                let summary = json!({
                    "decision": "allow",
                    "duration": duration.as_str(),
                    "items": [{"request_id": request_id, "decision": "allow"}],
                    "envelope_sha256": envelope.sha256(),
                });
                answer.insert("secretUseAnswer".to_owned(), summary);
                answer.insert("envelope_b64url".to_owned(), envelope.b64url().into());
                (vec![whole_thing(envelope.bytes())], Form::Beside)
            }
            What::Statements {
                set,
                duration,
                permissions,
            } => {
                let (envelope, way) = secret_use(set, *duration, by, self.made_at_ms, now)?;
                let ids: Vec<String> = (set.statements().iter())
                    .map(|statement| statement.request_id().to_owned())
                    .collect();
                let mut things = vec![whole_thing(envelope.bytes())];
                things.extend(permissions.iter().map(|entry| permission(entry, key)));
                let on_the_card = match way {
                    // No contract says how an envelope that only the card hears of stands beside permissions.
                    Way::Card if !permissions.is_empty() => return Err(CantSign::Form),
                    Way::Card => true,
                    Way::VaultFirst {
                        call,
                        envelope_on_the_card,
                    } => {
                        let mut first = self.for_vault(call, set.statements(), &envelope)?;
                        // An automation needs all that it asks for. A Fonso can do something with a part of it.
                        first.all_or_nothing = *duration == Duration::Version;
                        first.requests = ids;
                        vault = Some(first);
                        envelope_on_the_card
                    }
                };
                if on_the_card {
                    answer.insert("envelope_b64url".to_owned(), envelope.b64url().into());
                }
                (things, Form::Beside)
            }
            What::Access(statement) => {
                let (names, way) = rules(statement).ok_or(CantSign::Form)?;
                let window = Window::of(std::slice::from_ref(statement), self.made_at_ms)
                    .ok_or(CantSign::Form)?;
                let time = whole(window.time_for(now.ms))?;
                let envelope = (Envelope::vault_access(statement, device(names, by)?, time))
                    .map_err(|_| CantSign::Form)?;
                let Way::VaultFirst { call, .. } = way else {
                    return Err(CantSign::Form);
                };
                let mut first = self.for_vault(call, std::slice::from_ref(statement), &envelope)?;
                first.requests = vec![statement.request_id().to_owned()];
                first.all_or_nothing = true;
                vault = Some(first);
                (vec![whole_thing(envelope.bytes())], Form::Beside)
            }
            What::RecoveryTransfer(transfer) => {
                let envelope = Envelope::recovery_transfer(
                    &transfer.statement,
                    device(Names::Pairing, by)?,
                    time,
                )
                .map_err(|_| CantSign::Form)?;
                transfer_envelope_sha256 = Some(envelope.sha256().to_owned());
                answer.insert("envelope_b64url".to_owned(), envelope.b64url().into());
                (vec![whole_thing(envelope.bytes())], Form::Beside)
            }
            What::Plan {
                round,
                plan_digest,
                base_revision,
                ..
            } => {
                let session = by.session.ok_or(CantSign::NoSession)?;
                let statement = json!({
                    "v": SETTINGS_STATEMENT,
                    "computer": session.computer,
                    "device_fingerprint": session.pairing.as_str(),
                    "pairing_id": session.pairing_id,
                    "elicitation_id": self.id,
                    "round": round.to_string(),
                    "plan_digest": plan_digest,
                    "base_revision": base_revision,
                    "decision": "approved",
                    "issued_at_ms": time.to_string(),
                });
                let bytes = (serde_json::to_vec(&statement).ok())
                    .and_then(|bytes| canonicalize(&bytes).ok())
                    .filter(|bytes| bytes.len() <= MAX_STATEMENT_BYTES)
                    .ok_or(CantSign::Form)?;
                answer.insert(
                    "statement".to_owned(),
                    URL_SAFE_NO_PAD.encode(&bytes).into(),
                );
                (vec![whole_thing(&bytes)], Form::Beside)
            }
        };
        Ok(ToSign {
            key: key.clone(),
            check: Check::over(things, MAX_THINGS, key)?,
            answer,
            form,
            vault,
            transfer_envelope_sha256,
        })
    }

    /// The parts of the vault's call that don't depend on the kind of the card.
    fn for_vault(
        &self,
        call: VaultCall,
        statements: &[Statement],
        envelope: &Envelope,
    ) -> Result<First, CantSign> {
        let mut params = Map::new();
        params.insert("envelope_b64url".to_owned(), envelope.b64url().into());
        // The vault shows with its permission which card it came from, and only this call takes that.
        let card_ref = Some(self.id.as_str()).filter(|id| {
            id.len() <= MAX_CARD_REF && id.bytes().all(|sign| sign.is_ascii_graphic())
        });
        if let (VaultCall::SecretApprove, Some(id)) = (call, card_ref) {
            params.insert("card_ref".to_owned(), id.into());
        }
        Ok(First {
            call,
            id: statements.first().and_then(vault).map(str::to_owned),
            params,
            requests: Vec::new(),
            all_or_nothing: false,
            window: Window::of(statements, self.made_at_ms).ok_or(CantSign::Form)?,
        })
    }
}

/// Makes the bytes for a choice on an ordinary card that gives these permissions: the one behind the option, if it has one, and
/// those behind the ticks. One signature over them is all that it needs.
///
/// [`ToSign::answer`] then has only what the signature adds to the answer. All else in it is the card's own: the option, the
/// ticks and their digest. **Such an answer has no `userPresence`,** because the signature stands for the check.
///
/// Every permission here has to be on the screen with all its rows and computers.
pub fn sign_choice(grants: &[&ChoiceGrant], by: SignsAs<'_>, now: Now) -> Result<ToSign, CantSign> {
    match choice_timing(grants, now).state {
        TimeState::Open => {}
        state => return Err(CantSign::Time(state)),
    }
    let form = match grants {
        [] => return Err(CantSign::NotOffered),
        [only] => named(&only.entry),
        _ => Form::List,
    };
    let things = (grants.iter())
        .map(|grant| permission(&grant.entry, by.key))
        .collect();
    Ok(ToSign {
        key: by.key.clone(),
        check: Check::over(things, MAX_PICKED, by.key)?,
        answer: Map::new(),
        form,
        vault: None,
        transfer_envelope_sha256: None,
    })
}

/// The same for a single everyday permission, by the phone's second key, which asks nobody. [`CantSign::NotOffered`] if a tap isn't
/// [enough](ChoiceGrant::takes_a_tap) for it.
///
/// It takes one permission and not several: a list of them needs the first key, whatever each of them says.
pub fn sign_by_tap(grant: &ChoiceGrant, second: &PublicKey, now: Now) -> Result<ToSign, CantSign> {
    if !grant.takes_a_tap() {
        return Err(CantSign::NotOffered);
    }
    let by = SignsAs {
        key: second.fingerprint(),
        pairing: None,
        session: None,
    };
    sign_choice(&[grant], by, now)
}

/// Whether these permissions can be signed now.
pub fn choice_timing(grants: &[&ChoiceGrant], now: Now) -> Timing {
    let state = grants.iter().fold(TimeState::Open, |state, grant| {
        state.or(|| TimeState::of_record(&grant.entry.facts, now.ms))
    });
    Timing { state, by: now.by }
}

/// The envelope over all statements of a set, and which way it goes.
fn secret_use(
    set: &StatementSet,
    duration: Duration,
    by: SignsAs<'_>,
    card_made_at: Option<i64>,
    now: Now,
) -> Result<(Envelope, Way), CantSign> {
    let statements = set.statements();
    let (names, way) = statements.first().and_then(rules).ok_or(CantSign::Form)?;
    let window = Window::of(statements, card_made_at).ok_or(CantSign::Form)?;
    let time = whole(window.time_for(now.ms))?;
    let all: Vec<usize> = (0..statements.len()).collect();
    let envelope = Envelope::secret_use(set, &all, duration, device(names, by)?, time);
    Ok((envelope.map_err(|_: EnvelopeError| CantSign::Form)?, way))
}

fn device<'a>(names: Names, by: SignsAs<'a>) -> Result<Device<'a>, CantSign> {
    Ok(match names {
        Names::ApprovalKey => Device::ApprovalKey(by.key.as_str()),
        Names::Pairing => Device::Pairing(by.pairing.ok_or(CantSign::NoPairing)?.as_str()),
    })
}

/// A time as it can stand in what is signed.
fn whole(ms: i64) -> Result<u64, CantSign> {
    (u64::try_from(ms).ok())
        .filter(|&ms| ms <= MAX_INTEGER)
        .ok_or(CantSign::Form)
}

/// A permission. Alone it's signed in the form of its library, and in a list it's named by the digest of its record.
pub(crate) fn permission(entry: &Entry, key: &ApprovalKey) -> Thing {
    Thing {
        digest: entry.digest.clone(),
        alone: signing_input(&entry.record, &signer(key)),
    }
}

/// Something whose own bytes are what is signed.
fn whole_thing(bytes: &[u8]) -> Thing {
    Thing {
        digest: digest(bytes),
        alone: bytes.to_vec(),
    }
}

fn named(entry: &Entry) -> Form {
    Form::Named(entry.facts.grant_id.clone())
}

impl ToSign {
    /// The digest of the exact outgoing recovery transfer envelope, when this prepares one.
    pub fn transfer_envelope_sha256(&self) -> Option<&str> {
        self.transfer_envelope_sha256.as_deref()
    }

    /// Exactly the bytes to sign, with ECDSA on P-256 and SHA-256. The signature is made over them and not over their digest.
    pub fn bytes(&self) -> &[u8] {
        self.check.bytes()
    }

    /// Whether this yes goes to a vault first. Then [`ToSign::for_the_vault`] has the answer, and otherwise
    /// [`ToSign::answer`].
    pub fn is_for_the_vault(&self) -> bool {
        self.vault.is_some()
    }

    /// The members of `consent.answer`, without `clientFeatures`. After [`sign_choice`] only those of the signature.
    ///
    /// `signature` is the one over [`ToSign::bytes`], in the DER form that Android gives. It's checked with `key`, and written
    /// with the smaller one of its two possible `s`.
    pub fn answer(
        &self,
        signature: &[u8],
        key: &PublicKey,
    ) -> Result<Map<String, Value>, NoAnswer> {
        if self.vault.is_some() {
            return Err(NoAnswer::OtherWay);
        }
        let signature = self.signed(signature, key)?;
        let mut answer = self.answer.clone();
        let signer = self.key.as_str();
        match &self.form {
            Form::One => {
                let signature = json!({"signer": signer, "signature_b64url": signature});
                answer.insert("grantSignature".to_owned(), signature);
            }
            Form::Named(grant_id) => {
                let signature = json!([
                    {"grant_id": grant_id, "signer": signer, "signature_b64url": signature}
                ]);
                answer.insert("grantSignatures".to_owned(), signature);
            }
            Form::Beside => {
                answer.insert("signature_b64url".to_owned(), signature.into());
            }
            Form::List => {
                (self.check).add_to_the_cards(&mut answer, &signature, &self.key);
            }
        }
        Ok(answer)
    }

    /// Both calls of a yes that goes to a vault first, with the exact same envelope wherever one stands.
    ///
    /// `signature` and `key` are as in [`ToSign::answer`]. When an automation also has permissions, the signature is over all of
    /// them and the envelope, and both calls carry it with the same list. `client_features` are the features that this app
    /// declares everywhere. They go into the card's answer, because nobody adds anything to a finished text.
    pub fn for_the_vault(
        &self,
        signature: &[u8],
        key: &PublicKey,
        client_features: &[&str],
    ) -> Result<ForTheVault, NoAnswer> {
        let vault = self.vault.as_ref().ok_or(NoAnswer::OtherWay)?;
        let signature = self.signed(signature, key)?;
        let mut answer = self.answer.clone();
        (self.check).add_to_the_cards(&mut answer, &signature, &self.key);
        answer.insert("clientFeatures".to_owned(), client_features.into());
        let mut params = vault.params.clone();
        self.check.add_to_the_vaults(&mut params);
        params.insert("signature_b64url".to_owned(), signature.into());
        Ok(ForTheVault {
            call: vault.call,
            vault: vault.id.clone(),
            params: Value::Object(params).to_string(),
            requests: vault.requests.clone(),
            all_or_nothing: vault.all_or_nothing,
            answer: Value::Object(answer).to_string(),
            ends_at_ms: vault.window.until_ms,
        })
    }

    fn signed(&self, signature: &[u8], key: &PublicKey) -> Result<String, NoAnswer> {
        if *key.fingerprint() != self.key {
            return Err(NoAnswer::OtherKey);
        }
        self.check.signed(signature, key)
    }
}
