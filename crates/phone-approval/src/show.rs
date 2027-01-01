//! Makes the page out of what the machine knows.

use approval_standing::{Note as KeyNote, Standing};
use phone_signed::{Pairing, PermissionLine, TransferEnd};
use service_answers::ApprovalState;

use crate::card::{Card, Effect, QUICK_SESSION};
use crate::open::{OpenCard, Stage, Why};
use crate::page::{
    AtVault, By, CardText, Choosing, End, Ending, Fonso, Kind, Line, Outcome, Page, Place, Settled,
    Silence, State, Who, Without,
};
use crate::programs::{ALWAYS, Programs, ProgramsAre};
use crate::served::PageReading;
use crate::vault::VaultStage;

impl OpenCard {
    pub fn reading(&self) -> PageReading<'_> {
        let served = self
            .held
            .as_ref()
            .and_then(|held| held.card.served.as_ref());
        PageReading {
            page: self.page(),
            served: match self.stage {
                _ if self.transfer_rules() => None,
                Stage::Gone(..) | Stage::Unreadable | Stage::HasItsOwnPage => None,
                _ => served,
            },
        }
    }

    pub fn page(&self) -> Page {
        let card = self
            .held
            .as_ref()
            .map(|held| &held.card)
            .filter(|_| !self.transfer_replaced_while_locked());
        let terms = card.map(|card| &card.terms);
        let open = card.filter(|card| self.has_buttons() && card.is_pending());
        let options = open.map_or_else(Vec::new, |_| self.offers());
        let state = self.state();
        let folder_choice = if open.is_some() {
            self.shown_folders(&options).cloned()
        } else if card.is_some_and(Card::is_pending) && state == State::Away {
            // The folder can still be selected while the computer is away, but no answer is offered.
            self.shown_folders(&self.offers()).cloned()
        } else {
            None
        };
        let is_signed = card.is_some_and(|card| card.signed.is_some());
        let programs = card.and_then(|card| self.programs(card));
        let has_lookalikes = terms
            .and_then(|terms| terms.what.command.as_ref())
            .is_some_and(|command| command.marked.has_lookalikes())
            || programs.as_ref().is_some_and(Programs::has_lookalikes);
        let who = if is_signed {
            self.who_asks()
        } else {
            card.map(|_| self.who())
        };
        Page {
            id: self.id.clone(),
            version: self.version,
            choices: self.choices,
            state,
            place: self.place(),
            filed_by: card.and_then(|card| filed_by(card, who.as_ref())),
            who,
            what: terms.map(|terms| match self.field_shown() {
                None => terms.what.clone(),
                Some(field) => {
                    let mut what = terms.what.clone();
                    std::sync::Arc::make_mut(&mut what).field = Some(field);
                    what
                }
            }),
            end: (self.held.as_ref().filter(|_| open.is_some())).map_or(End::Never, |held| {
                if self.transfer_rules() && self.transfer.ready {
                    self.transfer.expiry.map_or(End::Never, End::At)
                } else {
                    self.end_of_all(held.end)
                }
            }),
            continue_until: (self.held.as_ref().filter(|_| open.is_some()))
                .and_then(|held| held.continue_until),
            silence: open.map_or(Silence::NotSaid, silence),
            sections: open.map_or_else(Vec::new, |card| self.choosing(card)),
            ticks_allow: open.and_then(|_| self.lasting.shown()),
            text: self.to_read_shown(),
            programs,
            has_lookalikes,
            options,
            folder_choice,
            only_decline: open
                .and_then(|card| self.only_decline(card))
                .filter(|why| !is_signed || *why == crate::OnlyDecline::Input),
            signed: card.and_then(|_| self.signed_page(open.is_some())),
            key_note: self.key_note(),
            line: if self.transfer.lock.is_some() {
                None
            } else if self.is_refused {
                Some(Line::PhoneNotAccepted)
            } else {
                self.line.clone()
            },
        }
    }

    /// Whether the answers stand on the page now, also when none of them can be tapped.
    fn has_buttons(&self) -> bool {
        matches!(
            self.stage,
            Stage::Open
                | Stage::Checking { .. }
                | Stage::Signing(_)
                | Stage::GivingWay {
                    had_buttons: true,
                    ..
                }
                | Stage::Sending {
                    is_overdue: false,
                    ..
                }
        )
    }

    /// What stands above the answers about this phone's key.
    pub fn key_note(&self) -> Option<KeyNote> {
        let is_it = self.settings_wait() && self.has_buttons();
        match self.standing.note().filter(|_| is_it)? {
            // "Answer here" would be wrong where nothing can be answered.
            KeyNote::Waits if self.offers().is_empty() && !self.offers_a_yes() => None,
            note => Some(note),
        }
    }

    /// Whether the card is one that this phone's key can't answer on its computer, whatever the person taps.
    pub fn key_is_not_listed(&self) -> bool {
        self.standing == Standing::NotListed && self.settings_wait()
    }

    /// Whether the card is a change of settings that waits. Only such a page says anything about this phone's key.
    pub fn settings_wait(&self) -> bool {
        (self.held.as_ref()).is_some_and(|held| {
            held.card.terms.what.kind == Kind::Settings && held.card.is_pending()
        })
    }

    pub fn state(&self) -> State {
        if self.transfer.lock.is_some()
            && (self.transfer_replaced_while_locked()
                || !matches!(&self.stage, Stage::Sending { is_overdue: false, option, .. } if option == "allow"))
        {
            return State::NotKnown;
        }
        match &self.stage {
            Stage::Looking(Why::NotKnown) if self.has_failed => State::NotKnown,
            Stage::Looking(Why::NotKnown) => State::Unsure,
            Stage::Looking(_) if self.has_failed => State::Away,
            Stage::Looking(_) => State::Looking,
            Stage::Open => State::Open {
                without: self.without(),
            },
            Stage::Checking { option, .. } => State::Checking {
                option: option.clone(),
            },
            Stage::Sending {
                is_overdue: true, ..
            } => {
                if self.has_failed {
                    State::NotKnown
                } else {
                    State::Unsure
                }
            }
            Stage::Sending { option, .. } => State::Sending {
                option: option.clone(),
            },
            Stage::Signing(ceremony) => State::Signing {
                length: ceremony.choice.id.clone(),
            },
            Stage::GivingWay {
                had_buttons: true, ..
            } => State::GivesWay,
            Stage::GivingWay { .. } => State::Looking,
            Stage::AtTheVault(stage) => self.at_the_vault(stage),
            Stage::HasItsOwnPage => State::HasItsOwnPage,
            Stage::Over => State::Over,
            Stage::Unreadable => State::Unreadable,
            Stage::Gone(why, _) => State::Gone(*why),
            Stage::Settled => match &self.held {
                Some(held) => State::Settled(self.settled(&held.card)),
                None => State::Unreadable,
            },
        }
    }

    fn at_the_vault(&self, stage: &VaultStage) -> State {
        State::AtTheVault(match stage {
            VaultStage::Asking => AtVault::Asking,
            VaultStage::Unsure => AtVault::Unsure,
            VaultStage::Telling => AtVault::Telling,
            VaultStage::Allowed { heard: false, .. } => AtVault::NotHeard,
            VaultStage::Allowed { heard: true, .. } => {
                let card = self.held.as_ref().map(|held| &held.card);
                return State::Settled(Settled {
                    how: Ending::Allowed(None),
                    by: By::ThisPhone,
                    at: card.and_then(|card| card.answer.at),
                    lasting: Vec::new(),
                    outcome: card
                        .filter(|card| card.was_allowed())
                        .and_then(|card| self.outcome(card)),
                    replaced_by: None,
                });
            }
            // The other ends lead to another state at once.
            _ => AtVault::MayBeAllowed,
        })
    }

    fn without(&self) -> Option<Without> {
        let held = self.held.as_ref()?;
        if held.card.transfer().is_some() {
            // The signed part of the page tells why neither button is shown.
            return None;
        }
        if self.key_is_not_listed() {
            return Some(Without::KeyNotListed);
        }
        if !self.offers().is_empty() || self.offers_a_yes() {
            return None;
        }
        let terms = &held.card.terms;
        let is_ordinary = held.card.signed.is_none();
        Some(
            if is_ordinary && terms.only_decline.is_none() && terms.options.is_empty() {
                Without::OnlyInforms
            } else {
                Without::Elsewhere
            },
        )
    }

    fn choosing(&self, card: &Card) -> Vec<Choosing> {
        (card.terms.sections.iter())
            .map(|section| Choosing {
                section: section.clone(),
                chosen: self.chosen.of(section),
                rows: self.chosen.rows(section),
                fits: self.chosen.fits(section),
            })
            .collect()
    }

    /// The programs that can be allowed for good, or were.
    fn programs(&self, card: &Card) -> Option<Programs> {
        let always = card.terms.always.as_ref()?;
        let option = card
            .option(ALWAYS)
            .filter(|option| option.effect == Effect::Grant)?;
        if !card.is_pending() {
            let was_it = card.was_allowed() && card.answer.choice.as_deref() == Some(&option.id);
            return was_it.then(|| always.shown(ProgramsAre::Allowed, card.answer.with_worktrees));
        }
        if self.only_decline(card).is_some() {
            // Nothing on this card can be allowed, and the page says why.
            return None;
        }
        let are = always.why_not().unwrap_or(ProgramsAre::Offered);
        Some(always.shown(are, self.has_worktrees))
    }

    pub fn place(&self) -> Place {
        if self.transfer_rules() {
            return Place::On(
                self.transfer_names()
                    .map_or_else(String::new, |names| names.sender.clone()),
            );
        }
        let name = self.names.computer.clone();
        match &self.held {
            Some(held) if held.card.terms.every_computer => Place::EveryComputer { asked_on: name },
            _ => Place::On(name),
        }
    }

    /// The question that the check of the person asks. For a command the prompt is a warning and the title is the question.
    pub fn question(&self) -> Option<CardText> {
        let what = &self.held.as_ref()?.card.terms.what;
        if what.media.is_some() {
            // What the check says about a media card is the app's own sentence from the typed facts.
            return Some(CardText::as_written(String::new()));
        }
        match what.kind {
            Kind::SandboxEscape => what.title.clone().or_else(|| what.prompt.clone()),
            _ if crate::glance::title_asks(what.title.as_ref(), what.prompt.as_ref()) => {
                what.title.clone()
            }
            _ => what.prompt.clone(),
        }
    }

    pub fn who(&self) -> Who {
        let Some(held) = &self.held else {
            return Who::NotNamed;
        };
        if let Some(media) = &held.card.terms.what.media {
            return Who::Fonso(Fonso::from(
                &self.names.computers.fonso(&media.agent_id, None),
            ));
        }
        who(
            &held.card.asker,
            held.card.author.as_ref(),
            held.card.requester_name.as_ref(),
            &self.names,
        )
    }

    fn settled(&self, card: &Card) -> Settled {
        if let Some(transfer) = card.transfer() {
            let (how, by) = match &transfer.end {
                Some(TransferEnd::AllowedByDevice { .. })
                    if self.transfer.result == Some(crate::transfer::TransferResult::Recorded) =>
                {
                    (Ending::ApprovalRecorded, By::ThisPhone)
                }
                Some(TransferEnd::AllowedByDevice { device, .. }) => {
                    let own = self.own_device.as_deref().and_then(Pairing::new);
                    let by = if self.transfer.result
                        == Some(crate::transfer::TransferResult::Elsewhere)
                        || own.is_some_and(|own| own != *device)
                    {
                        By::AnotherDevice
                    } else {
                        By::Somebody
                    };
                    (Ending::Allowed(None), by)
                }
                Some(TransferEnd::AllowedAtComputer { .. }) => {
                    (Ending::Allowed(None), By::AnotherDevice)
                }
                Some(TransferEnd::Declined) if self.transfer.result.is_some() => {
                    (Ending::Declined(None), By::Somebody)
                }
                Some(TransferEnd::Declined) => {
                    (Ending::Declined(None), self.transfer_declined_by(card))
                }
                Some(TransferEnd::Withdrawn) => (Ending::Withdrawn, By::Nobody),
                Some(TransferEnd::Expired) => (Ending::Expired, By::Nobody),
                None => (Ending::Unclear(None), By::Somebody),
            };
            return Settled {
                how,
                by,
                at: None,
                lasting: Vec::new(),
                outcome: None,
                replaced_by: None,
            };
        }
        let by = self.ended_by(card);
        let how = match card.state {
            ApprovalState::Answered => answered_with(card),
            ApprovalState::Expired => Ending::Expired,
            // A Fonso that has passed a request on can still decline it. For the person it's over either way.
            _ if by == By::Fonso => Ending::Declined(None),
            _ if card.answer.access_was_added => Ending::AccessAdded,
            _ if card.answer.person_stopped => Ending::PersonStopped,
            _ => Ending::Withdrawn,
        };
        let has_outcome = matches!(how, Ending::Allowed(_) | Ending::Unclear(_));
        Settled {
            how,
            by,
            at: card.answer.at,
            lasting: allowed_for_good(card),
            outcome: self.outcome(card).filter(|_| has_outcome),
            replaced_by: self.replaced_by(card),
        }
    }

    /// What the computer says about what became of it.
    fn outcome(&self, card: &Card) -> Option<Outcome> {
        let Some(said) = card.answer.execution.as_deref() else {
            let awaits =
                (self.held.as_ref()).is_some_and(|held| held.awaits_report_until.is_some());
            return awaits.then_some(Outcome::Awaited);
        };
        Some(match said {
            "executed" => Outcome::Done,
            "approved_not_executed" => Outcome::NotDone(card.answer.execution_reason.clone()),
            "outcome_unknown" => Outcome::NotKnown,
            other => Outcome::Other(other.to_owned()),
        })
    }
}

/// A program or nobody as [`Who`] says it already.
fn filed_by(card: &Card, who: Option<&Who>) -> Option<CardText> {
    let is_for_another = matches!(
        who,
        Some(Who::Fonso(_) | Who::Worker { .. } | Who::QuickSession { .. })
    );
    (is_for_another && card.signed.is_none() && card.terms.what.kind != Kind::SandboxEscape)
        .then(|| card.requester_name.clone())
        .flatten()
        .filter(|name| !crate::hidden::is_blank(name))
        .map(CardText::as_written)
}

pub(crate) fn who(
    asker: &crate::card::Asker,
    author: Option<&String>,
    program: Option<&String>,
    names: &crate::Names,
) -> Who {
    // The author stands there only by its name. Without one, the program that has filed the card says more.
    let author = author.filter(|id| {
        names
            .computers
            .own_fonsos
            .iter()
            .any(|known| &known.agent_id == *id)
    });
    let Some(id) = asker.fonso.as_ref().or(author) else {
        if let Some(who) = asker.label.as_deref().and_then(quick_session) {
            return who;
        }
        return program.map_or(Who::NotNamed, |name| {
            Who::Program(CardText::as_written(name.clone()))
        });
    };
    // A computer that doesn't know the name puts the id there, or the name of the program that has filed the card.
    let label = asker
        .label
        .as_ref()
        .filter(|label| *label != id && Some(*label) != program);
    let fonso = Fonso::from(&names.computers.fonso(id, label.map(String::as_str)));
    if asker.by_worker {
        Who::Worker {
            of: fonso,
            title: asker.worker_title.clone().map(CardText::as_written),
        }
    } else {
        Who::Fonso(fonso)
    }
}

/// The sentences of the permission behind the option that it was allowed with.
fn allowed_for_good(card: &Card) -> Vec<PermissionLine> {
    let choice = card.answer.choice.as_deref().filter(|_| card.was_allowed());
    let option = choice.and_then(|choice| card.option(choice));
    match option.and_then(|option| option.grant.as_ref()) {
        Some(Ok(grant)) => grant.lines().to_vec(),
        _ => Vec::new(),
    }
}

/// Only an option that the card itself has, and that says that it allows, is shown as allowed.
fn answered_with(card: &Card) -> Ending {
    let choice = card.answer.choice.as_deref();
    let option = choice.and_then(|choice| card.option(choice));
    // Nobody has signed the words of a signed card's options, and a readable media card's choice has the app's own words.
    let label = option.filter(|option| {
        card.signed.is_none() && option.grant.is_none() && card.terms.what.media.is_none()
    });
    let label = label.map(|option| option.shown_label());
    match card.answered_with() {
        Some(Effect::Grant) => Ending::Allowed(label),
        Some(Effect::Decline) => Ending::Declined(label),
        // Such a choice says how it goes on, and that can also be an end.
        Some(Effect::Choose | Effect::Unknown) | None => Ending::Unclear(label),
    }
}

fn silence(card: &Card) -> Silence {
    if card.signed.is_some() {
        // These words aren't signed either.
        return Silence::NotSaid;
    }
    if card.terms.media_marked {
        // The choice's label on a media card is the app's own word for `deny`; a filed `noAnswer` still stands.
        return card.no_answer.as_ref().map_or(Silence::NotSaid, |words| {
            Silence::Words(CardText::card(words.clone(), "no_answer"))
        });
    }
    if let Some(words) = &card.no_answer {
        return Silence::Words(CardText::card(words.clone(), "no_answer"));
    }
    let default = (card.default.as_deref()).and_then(|id| card.option(id));
    match default {
        Some(option) if option.effect == Effect::Decline => Silence::Option(option.shown_label()),
        _ => Silence::NotSaid,
    }
}

/// Without a Fonso, the label is often the raw id of a program, and nobody should read that. Only the one of a quick session is
/// for people. Nothing else on the card says that it is one.
fn quick_session(label: &str) -> Option<Who> {
    let rest = label.strip_prefix(QUICK_SESSION)?;
    let project = rest.strip_prefix(" in project ").map(str::to_owned);
    (rest.is_empty() || project.is_some()).then(|| Who::QuickSession {
        project: project.map(CardText::as_written),
    })
}
