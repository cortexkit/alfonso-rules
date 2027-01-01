//! One typed line about a card. Unlike opening a page, this does not build its options or lay out its text.

use phone_signed::{Decision, Destination, Facts, Named, Part, Reading, Wants};
use service_answers::{ApprovalState, Json};

use crate::media::{self, MediaKind};
use crate::raw::Object;
use crate::served::{GlanceReading, Served};
use crate::{CardText, Fonso, Kind, Millis, Names, Place, Who};

/// A card as a list can describe it. On a signed card, the outer fields that say whether it is open and when it expires
/// are not signed. Only a deadline from a signed statement is given here. The caller can keep the computer's separate
/// list data for ordering and countdowns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glance {
    /// What this card is about.
    pub line: GlanceLine,
    /// Who filed it, as far as the card safely says.
    pub asker: GlanceAsker,
    /// Where it counts. The local name of the computer comes from the caller.
    pub place: Place,
    /// When it ends, by the computer's clock. `None` if there is no trustworthy deadline in the card.
    pub expires_at_ms: Option<Millis>,
    /// The card's lifecycle state, when it isn't an unsigned part of a signed card.
    pub state: Option<ApprovalState>,
    /// The card's own words aren't evidence. A caller must not fall back to them to fill out this line.
    pub protected: bool,
}

/// What goes above the line in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlanceAsker {
    /// Who asks, from the card or, for a signed request, by a signed id resolved using names known to the app.
    Person {
        /// The Fonso, its worker, or the program that asks.
        person: Who,
    },
    /// The software that made the signed permission record.
    Issuer {
        /// The issuer that signed the permission.
        module: String,
    },
    /// The computer itself asks.
    Computer,
    /// “Approval needed.” The card doesn't reliably identify who asks.
    ApprovalNeeded,
}

/// The main line of a list row. Apart from requesters' own text, the caller chooses how to say these facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlanceLine {
    /// The requester's own title or question, as plain text.
    Question(CardText),
    /// “Run one command outside the sandbox?”
    Sandbox,
    /// “Spending limit reached.” This request lacks a typed amount.
    Spending,
    /// A media spending request, described by the Spending Tracker's typed facts, not the card's text.
    /// Only a marked media card that passes every strict rule has this line; one that doesn't fit has [`GlanceLine::Unreadable`].
    Media {
        /// What it makes.
        kind: MediaKind,
        /// The typed output, such as “one 10-second video”.
        output: CardText,
        /// The estimate in US dollar billionths.
        estimate_nanos: u64,
        /// The amount reserved if different from the estimate. This isn't a spending cap.
        reservation_nanos: Option<u64>,
    },
    /// The question for allowing, retaining or installing permissions, with the number for a batch.
    Permission {
        /// What a yes does. When `count` is above one all the permissions share it: `phone-signed` only builds
        /// `Facts::Permissions` in `several` (`crates/phone-signed/src/grant.rs`), which refuses a batch whose
        /// permissions don't all have the same `decision` with `OnlyNo::Contradiction("records")`.
        decision: Decision,
        /// The number of permissions it covers.
        count: usize,
    },
    /// What a Fonso wants to do with a saved secret.
    Secret(SecretGlance),
    /// “A change to CortexKit’s settings.”
    Settings,
    /// “Install the flow ‹name›?”
    Install {
        /// The name of the automation, taken from signed material when the card is signed.
        flow: String,
    },
    /// “Give the plugin ‹name› more access?” The signed identity may also name a module.
    VaultAccess {
        /// Whose access would change.
        who: phone_signed::Who,
        /// Whether it would be admitted for the first time.
        new_plugin: bool,
    },
    /// Ask about giving the recovery key, with the two roles as signed.
    RecoveryTransfer(phone_signed::TransferNames),
    /// “Make a recovery passkey file.”
    RecoveryFile,
    /// “This version of Alfonso can’t read this request.”
    Unreadable,
}

/// The facts that give a signed secret request the same heading as its page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SecretGlance {
    /// “Ada wants to use a secret.” A saved key or several separate requests.
    Use {
        /// How many requests it files.
        count: usize,
    },
    /// “Sign in to example.com with the saved login ‹work›?”
    Login {
        /// The name of the saved login.
        name: String,
        /// The sites where the login is allowed.
        origins: Vec<String>,
    },
    /// “Ada wants to run a command as the administrator.”
    Sudo {
        /// Which user the command runs as.
        user: String,
    },
    /// “Ada wants to log in to ‹example.com›.”
    Ssh {
        /// The host that the Fonso would log in to.
        host: String,
    },
    /// “Ada wants to run restic on studio.” The computer is the glance's place.
    Program {
        /// The basename from the signed requested path.
        program: String,
        /// Whether the requester is a worker or asks on its own behalf.
        part: Part,
        /// The Fonso resolved from its signed id using only names the caller knows.
        fonso: Option<Named>,
    },
}

/// Reads only the facts a list needs. In a partially readable card it returns a specific line only if that part is safe to show.
pub fn glance(raw: &Json, names: &Names) -> GlanceReading {
    let mut glance = Glance {
        line: GlanceLine::Unreadable,
        asker: GlanceAsker::ApprovalNeeded,
        place: Place::On(names.computer.clone()),
        expires_at_ms: None,
        state: None,
        protected: false,
    };
    if phone_signed::is_recovery_transfer(raw) {
        glance.protected = true;
        glance.place = Place::On(String::new());
        if let Reading::Here(signed) = phone_signed::read(raw, &names.computers)
            && let Some(facts) = signed.facts()
        {
            glance.read_signed(facts, names);
        }
        return GlanceReading::without_served(glance);
    }
    let Some(mut card) = Object::read(raw) else {
        return GlanceReading::without_served(glance);
    };
    let kind = Kind::from(card.need::<String>("kind").unwrap_or_default());
    let signed = signed_candidate(&card, &kind);
    let served = if signed || kind == Kind::RecoveryFile {
        None
    } else {
        Served::read(raw, &card)
    };
    if media::is_marked(&card) {
        // Strict reading is only for marked media cards. An unreadable one says nothing with the card's own words.
        glance.protected = true;
        if let Some(facts) = media::read(&card, &kind) {
            glance.asker = GlanceAsker::Person {
                person: Who::Fonso(Fonso::from(&names.computers.fonso(&facts.agent_id, None))),
            };
            glance.line = GlanceLine::Media {
                kind: facts.kind,
                output: facts.output.clone(),
                estimate_nanos: facts.estimate_nanos,
                reservation_nanos: facts.maximum_nanos,
            };
        }
        return GlanceReading { glance, served };
    }
    if signed {
        glance.protected = true;
        if let Reading::Here(signed) = phone_signed::read(raw, &names.computers)
            && let Some(facts) = signed.facts()
        {
            glance.read_signed(facts, names);
        }
        return GlanceReading::without_served(glance);
    }
    glance.state = card.glance("state");
    glance.expires_at_ms = card.glance("expiresAtMs");
    if kind == Kind::RecoveryFile {
        glance.protected = true;
        glance.asker = GlanceAsker::Computer;
        glance.line = GlanceLine::RecoveryFile;
        return GlanceReading::without_served(glance);
    }
    if card.glance::<String>("appliesTo").as_deref() == Some("every_computer") {
        glance.place = Place::EveryComputer {
            asked_on: names.computer.clone(),
        };
    }
    glance.line = ordinary_line(&card, &kind);
    let spender = if matches!(glance.line, GlanceLine::Spending | GlanceLine::Media { .. }) {
        card.object("scope")
            .and_then(|scope| scope.glance::<String>("agent_id"))
    } else {
        None
    };
    glance.asker = GlanceAsker::Person {
        person: spender.map_or_else(
            || crate::card::ordinary_who(&mut card, names),
            |id| Who::Fonso(Fonso::from(&names.computers.fonso(&id, None))),
        ),
    };
    GlanceReading { glance, served }
}

/// A damaged or contradictory signed card must not pass for an ordinary request.
pub(crate) fn signed_candidate(card: &Object<'_>, kind: &Kind) -> bool {
    matches!(
        kind,
        Kind::Permission | Kind::Settings | Kind::SecretUse | Kind::VaultAccess
    ) || ["grant", "configPlan", "secretUse", "vaultAccess"]
        .iter()
        .any(|name| card.has(name))
        || (matches!(kind, Kind::Install)
            && (card.has("flowInstall")
                || card.glance::<String>("kind").as_deref() == Some("flow_install"))
            && !card
                .object("flowInstall")
                .is_some_and(|install| !install.has("secrets")))
        || (card.has("flowInstall") && !matches!(kind, Kind::Install))
}

impl Glance {
    fn read_signed(&mut self, facts: &Facts, names: &Names) {
        match facts {
            Facts::RecoveryTransfer(transfer) => {
                if let Some(names) = transfer.names.as_ref().filter(|_| transfer.listable) {
                    self.place = Place::On(names.sender.clone());
                    self.line = GlanceLine::RecoveryTransfer(names.clone());
                }
            }
            Facts::Permission(permission) => {
                self.asker = GlanceAsker::Issuer {
                    module: permission.issuer.clone(),
                };
                self.line = GlanceLine::Permission {
                    decision: permission.decision,
                    count: 1,
                };
                if let [row] = permission.rows.as_slice()
                    && permission.decision == Decision::Use
                    && let Some(Destination::Login { origins }) = &row.subject.destination
                {
                    self.line = GlanceLine::Secret(SecretGlance::Login {
                        name: row.subject.name.id.clone(),
                        origins: origins.clone(),
                    });
                }
            }
            Facts::Permissions(permissions) => {
                if let Some(first) = permissions.first() {
                    self.asker = GlanceAsker::Issuer {
                        module: first.issuer.clone(),
                    };
                    self.line = GlanceLine::Permission {
                        decision: first.decision,
                        count: permissions.len(),
                    };
                }
            }
            Facts::Settings(_) => {
                self.asker = GlanceAsker::Computer;
                // Only the plan's digest is signed, not the list of settings in the card.
                self.line = GlanceLine::Settings;
            }
            Facts::Install(install) => {
                self.line = GlanceLine::Install {
                    flow: install.automation.flow_id.clone(),
                };
                self.expires_at_ms = install.requests.iter().map(|one| one.ends_at_ms).min();
            }
            Facts::VaultAccess(access) => {
                self.expires_at_ms = Some(access.ends_at_ms);
                self.line = GlanceLine::VaultAccess {
                    who: access.who.clone(),
                    new_plugin: matches!(access.change, phone_signed::VaultChange::TakesIn { .. }),
                };
            }
            Facts::SecretUse(use_) => {
                let good = || {
                    use_.requests
                        .iter()
                        .filter_map(|request| request.says.as_ref())
                };
                let Some(first) = good().next() else { return };
                // A missing statement is not a request the list can count. The card's outer list can contain anything.
                let count = good().count();
                self.expires_at_ms = good().map(|one| one.ends_at_ms).min();
                if let [request] = use_.requests.as_slice()
                    && let Wants::Program { program, .. } = &first.wants
                {
                    if request.only_no.is_none() {
                        let fonso = first
                            .asks
                            .fonso
                            .as_ref()
                            .map(|one| names.computers.fonso(&one.id, None));
                        if let Some(named) = fonso.as_ref().filter(|one| !one.needs_id) {
                            let known = Fonso::from(named);
                            self.asker = GlanceAsker::Person {
                                person: if first.asks.part == Part::Worker {
                                    Who::Worker {
                                        of: known,
                                        title: None,
                                    }
                                } else {
                                    Who::Fonso(known)
                                },
                            };
                        }
                        self.line = GlanceLine::Secret(SecretGlance::Program {
                            program: program.clone(),
                            part: first.asks.part.clone(),
                            fonso,
                        });
                    }
                    return;
                }
                let first_id = first.asks.fonso.as_ref().map(|named| &named.id);
                if let Some(id) = first_id.filter(|id| {
                    good().all(|one| {
                        one.asks
                            .fonso
                            .as_ref()
                            .is_some_and(|named| &named.id == *id)
                            && one.asks.part == first.asks.part
                    })
                }) {
                    let fonso = Fonso::from(&names.computers.fonso(id, None));
                    let who = match first.asks.part {
                        phone_signed::Part::Itself => Who::Fonso(fonso),
                        phone_signed::Part::Worker => Who::Worker {
                            of: fonso,
                            title: None,
                        },
                        phone_signed::Part::Other(_) => Who::NotNamed,
                    };
                    self.asker = GlanceAsker::Person { person: who };
                }
                let summary = if count != 1 {
                    SecretGlance::Use { count }
                } else {
                    match &first.wants {
                        Wants::Secret {
                            name,
                            goes_to: Destination::Login { origins },
                            ..
                        } => SecretGlance::Login {
                            name: name.clone(),
                            origins: origins.clone(),
                        },
                        Wants::Secret { .. } | Wants::Program { .. } => {
                            SecretGlance::Use { count: 1 }
                        }
                        Wants::Sudo { user, .. } => SecretGlance::Sudo { user: user.clone() },
                        Wants::Ssh { host, .. } => SecretGlance::Ssh { host: host.clone() },
                    }
                };
                self.line = GlanceLine::Secret(summary);
            }
        }
    }
}

fn ordinary_line(card: &Object<'_>, kind: &Kind) -> GlanceLine {
    if *kind == Kind::SandboxEscape {
        return GlanceLine::Sandbox;
    }
    if matches!(kind, Kind::Other(_)) {
        return GlanceLine::Unreadable;
    }
    if *kind == Kind::Install
        && let Some(install) = card.object("flowInstall")
    {
        let flow = install
            .glance::<String>("flow_id")
            .or_else(|| install.glance("flow"));
        if let Some(flow) = flow.filter(|flow| {
            !crate::hidden::is_blank(flow) && crate::hidden::is_faithful(flow, false)
        }) {
            return GlanceLine::Install { flow };
        }
    }
    let text = |value: Option<String>| value.filter(|text| !crate::hidden::is_blank(text));
    let title = text(card.glance("title")).map(|text| CardText::card(text, "title"));
    let prompt = text(card.glance("prompt")).map(|text| CardText::card(text, "prompt"));
    let target = card.object("target");
    if *kind == Kind::Consent
        && card.glance::<String>("requesterLabel").as_deref() == Some("reserved:astrocyte")
        && target
            .as_ref()
            .and_then(|target| target.glance::<String>("kind"))
            .as_deref()
            == Some("spend")
    {
        // Not marked as media: an ordinary request, in the list as on the page. Only "limit" and a missing `spend_kind`
        // have the spending line; a newer spending kind has the card's own question.
        let scope = card.object("scope");
        let spend_kind = scope
            .as_ref()
            .and_then(|scope| scope.glance::<String>("spend_kind"));
        if spend_kind.as_deref() == Some("limit")
            || scope.as_ref().is_none_or(|scope| !scope.has("spend_kind"))
        {
            return GlanceLine::Spending;
        }
    }
    let tool_names_its_target = *kind == Kind::ToolPermission && target.is_some();
    let title_asks = title_asks(title.as_ref(), prompt.as_ref());
    let chosen = if tool_names_its_target || title_asks {
        title.or(prompt)
    } else {
        prompt.or(title)
    };
    chosen.map_or(GlanceLine::Unreadable, GlanceLine::Question)
}

/// Whether the title is the card's question, and the prompt says more about it. A card on which both ask has its question in the prompt.
pub(crate) fn title_asks(title: Option<&CardText>, prompt: Option<&CardText>) -> bool {
    let asks =
        |text: Option<&CardText>| text.is_some_and(|text| text.text.trim_end().ends_with('?'));
    asks(title) && !asks(prompt)
}
