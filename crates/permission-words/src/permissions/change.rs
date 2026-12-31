use approval_words::outside;
use phone_approval::NotHere;
use phone_permissions::{
    Asking, Change, Choice, Effect, HolderKey, LeftOut, Mail, NotSigned, Note, Question, RowKey,
    Sheet, SheetPart, SheetState, SignedChange, WhyLeftOut,
};
use sentences::{Filling, Of};

use super::{holder_name, identity, not_allowed, note, rows};
use crate::{App, Heading, Language, Reading, Reason, Sentence, names, words::permissions as w};

/// A permission that ends with the selected revoke action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedEndSays {
    /// The full mail rule, or the description filed for another kind of permission.
    pub words: Reading,
    /// The affected computers when the action itself covers more of them.
    pub places: Option<Sentence>,
}

/// Recompute these lines when the person selects a different scope. An unpaired
/// target still counts: the phone cannot assume the same link holds there.
pub fn linked_ends(
    q: &Question,
    choice: &Choice,
    around: &super::Around<'_>,
) -> Vec<LinkedEndSays> {
    if !q.choices.contains(choice) || q.change != Change::Revoke {
        return Vec::new();
    }
    let lang = around.app.language;
    let covers_all = |end: &phone_permissions::LinkedEnd| {
        let covers = |one: &std::sync::Arc<phone_permissions::ComputerName>| {
            end.on.iter().any(|at| at.key == one.key)
        };
        match choice {
            Choice::Only(_) => true,
            Choice::These { computers } => computers.iter().all(covers),
            Choice::Everywhere if !q.fleet_targets.is_empty() => q
                .fleet_targets
                .iter()
                .all(|target| target.paired.as_ref().is_some_and(covers)),
            Choice::Everywhere => q.choices.iter().all(|one| match one {
                Choice::Only(computer) => covers(computer),
                _ => true,
            }),
        }
    };
    q.also_ends_for(choice)
        .into_iter()
        .map(|end| {
            let words = match &end.row.mail {
                Some(rule) => Reading {
                    text: card_words::Text::Ours(vec![card_words::Paragraph {
                        lines: rows::mail(rule, around.app, true),
                    }]),
                    as_written: None,
                },
                None => Reading::of_a_row(lang, end.row.words.as_str(), end.row.names_actions),
            };
            let places = if around.several_computers && !covers_all(&end) {
                names::listed(
                    lang,
                    end.on.iter().map(|one| names::computer_alone(lang, one)),
                )
                .map(|list| names::alone(lang, list))
            } else {
                None
            };
            LinkedEndSays { words, places }
        })
        .collect()
}

/// Words around the choice of which computers to change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionSays {
    /// What the person is about to do.
    pub title: Sentence,
    /// Who it is for.
    pub whom: Sentence,
    /// The id or folder that distinguishes the name, when required.
    pub identity: Option<Sentence>,
    /// What the rule covers, as the computer filed it or as structured for mail.
    pub paragraphs: Vec<Reading>,
    /// What follows if the person says yes.
    pub afterwards: Vec<Sentence>,
    /// The computers a yes won't reach.
    pub silent: Option<Sentence>,
    /// Computers outside this list that can have the rule too.
    pub elsewhere: Vec<Sentence>,
    /// The choices and their buttons, in rules order.
    pub choices: Vec<ChoiceSays>,
}

/// One available choice in the question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceSays {
    /// What the rules should do with a yes.
    pub choice: Choice,
    /// Where it applies and, if helpful, what remains elsewhere.
    pub label: Heading,
    /// The action with its scope in the label.
    pub button: Sentence,
}

/// Words for the question before revoking a permission or lifting a refusal.
pub fn question(q: &Question, app: &App<'_>) -> QuestionSays {
    let l = app.language;
    let read = q.read.as_ref();
    let mut paragraphs = vec![Reading::filed(
        read.and_then(|read| read.subject.as_ref()),
        q.subject.as_str(),
    )];
    if let Some(held) = &q.held_by {
        paragraphs.push(Reading::own(held.as_str()));
    }
    if let Some(sentence) = q
        .sentence
        .as_ref()
        .filter(|_| !matches!(q.mail, Some(Mail::Rule(_))))
    {
        paragraphs.push(match read.and_then(|read| read.scope.as_ref()) {
            Some(scope) => Reading::filed(Some(scope), sentence.as_str()),
            None => Reading::of_a_row(l, sentence.as_str(), q.names_actions),
        });
    }
    if let Some(mail) = &q.mail {
        paragraphs.extend(rows::mail(mail, app, true).into_iter().map(Reading::app));
    }
    if let Some(note) = &q.removal_note {
        paragraphs.push(Reading::filed(
            read.and_then(|read| read.removal_note.as_ref()),
            note.as_str(),
        ));
    }
    let mut afterwards = Vec::new();
    if q.asks_again {
        afterwards.push(asks_again(l, &q.holder, q.holder_name.as_deref(), q.change));
    }
    if !q.counts_again.is_empty() {
        afterwards.push(w::perm_ask_counts_again(l));
    }
    // A computer that doesn't answer the phone can still receive a fleet
    // revocation. Only promise that access stays on it for a local change.
    let silent = names::listed(
        l,
        q.silent
            .iter()
            .filter(|one| {
                !q.fleet_targets.iter().any(|target| {
                    target
                        .paired
                        .as_ref()
                        .is_some_and(|paired| paired.key == one.key)
                })
            })
            .map(|one| names::computer(l, one)),
    )
    .map(|ones| match q.change {
        Change::Revoke => w::perm_still_allowed(l, ones),
        Change::AllowAgain => w::perm_still_refused(l, ones),
    });
    let effect = if q.change == Change::Revoke {
        Effect::Allowed
    } else {
        Effect::Refused
    };
    QuestionSays {
        title: match q.change {
            Change::Revoke => w::perm_ask_revoke(l),
            Change::AllowAgain => w::perm_ask_again(l),
        },
        whom: w::perm_ask_for(l, holder_name(&q.holder, q.holder_name.as_deref(), l)),
        identity: identity(&q.holder, q.needs_id, l),
        paragraphs,
        afterwards,
        silent,
        elsewhere: q
            .elsewhere
            .iter()
            .map(|one| rows::elsewhere(one, effect, app, true))
            .collect(),
        choices: q.choices.iter().map(|one| choice(one, q, l)).collect(),
    }
}

fn asks_again(l: Language, holder: &HolderKey, name: Option<&str>, change: Change) -> Sentence {
    let who = |name| Filling::name(name, Of::Fonso, None);
    match change {
        Change::Revoke => match (holder, name.and_then(who)) {
            (HolderKey::Fonso(_), Some(name)) => w::perm_ask_must_ask(l, name),
            (HolderKey::FonsoAndWorkers(_), Some(name)) => {
                w::perm_ask_must_ask_with_workers(l, name)
            }
            (HolderKey::Fonso(_), None) => w::perm_ask_must_ask_unknown(l),
            (HolderKey::FonsoAndWorkers(_), None) => w::perm_ask_must_ask_with_workers_unknown(l),
            _ => w::perm_ask_must_ask_something(l),
        },
        Change::AllowAgain => match (holder, name.and_then(who)) {
            (HolderKey::Fonso(_) | HolderKey::FonsoAndWorkers(_), Some(name)) => {
                w::perm_ask_will_ask(l, name)
            }
            _ => w::perm_ask_will_ask_unknown(l),
        },
    }
}

fn choice(choice: &Choice, q: &Question, l: Language) -> ChoiceSays {
    let all = || {
        q.choices.iter().filter_map(|one| match one {
            Choice::Only(one) => Some(one),
            _ => None,
        })
    };
    let name = |one| names::computer(l, one);
    let (label, button) = match choice {
        Choice::Everywhere => (
            Heading::new(
                w::perm_all_computers(l),
                // The individual choices name reachable copies, not the scope of
                // a single revoke that also reaches unpaired computers.
                if q.fleet_targets.is_empty() {
                    names::listed(l, all().map(|one| names::computer_alone(l, one)))
                } else {
                    names::listed(
                        l,
                        q.fleet_targets
                            .iter()
                            .map(|one| names::which_listed(l, one)),
                    )
                }
                .map(|one| names::alone(l, one)),
            ),
            if q.change == Change::Revoke {
                w::perm_yes_all(l)
            } else {
                w::perm_yes_again_all(l)
            },
        ),
        Choice::These { computers } => (
            Heading::new(
                w::perm_these_computers(l),
                names::listed(l, computers.iter().map(|one| names::computer_alone(l, one)))
                    .map(|one| names::alone(l, one)),
            ),
            if q.change == Change::Revoke {
                w::perm_yes_these(l)
            } else {
                w::perm_yes_again_these(l)
            },
        ),
        Choice::Only(one) => {
            let others = if q.fleet_targets.is_empty() {
                names::listed(
                    l,
                    all()
                        .filter(|other| other.key != one.key)
                        .map(|other| name(other)),
                )
            } else {
                names::listed(
                    l,
                    q.fleet_targets
                        .iter()
                        .filter(|other| {
                            other
                                .paired
                                .as_ref()
                                .is_none_or(|paired| paired.key != one.key)
                        })
                        .map(|other| names::which_listed(l, other)),
                )
            };
            let text = others.map(|others| match q.change {
                Change::Revoke => w::perm_keeps(l, others),
                Change::AllowAgain => w::perm_still_not(l, others),
            });
            (
                Heading::new(w::perm_only_on(l, name(one)), text),
                if q.change == Change::Revoke {
                    w::perm_yes_on(l, name(one))
                } else {
                    w::perm_yes_again_on(l, name(one))
                },
            )
        }
    };
    ChoiceSays {
        choice: choice.clone(),
        label,
        button,
    }
}

/// Words in place of a question that cannot be answered yet or any more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskingSays {
    /// Shared reason, if one sentence describes it.
    pub status: Option<Sentence>,
    /// Individual rows that aren't part of the question.
    pub left_out: Vec<LeftOutSays>,
    /// Why [`status`](Self::status) is so, by the word of the computer.
    pub reasons: Vec<Reason>,
}

/// What was left out of the signed change, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOutSays {
    /// The row the person pressed, if it is still visible elsewhere.
    pub row: RowKey,
    /// What it was about.
    pub subject: Reading,
    /// Any structured email scope, with distinguishing computer ids.
    pub scope: Vec<Sentence>,
    /// Why the change can't include it.
    pub reason: Sentence,
}

/// The place of a question while it isn't asking for an answer. Ready questions and sheets have their own functions.
pub fn asking(asking: &Asking, app: &App<'_>) -> AskingSays {
    let l = app.language;
    let mut left_out = Vec::new();
    let status = match asking {
        Asking::Reading => Some(w::perm_reading(l)),
        Asking::Ask(_) | Asking::Sign(_) => None,
        Asking::NothingLeft(rows) if !rows.is_empty() => {
            left_out = rows.iter().map(|row| left(row, app)).collect();
            left_out
                .first()
                .map(|one| &one.reason)
                .filter(|reason| left_out.iter().all(|one| &one.reason == *reason))
                .cloned()
        }
        Asking::NothingLeft(_) | Asking::Over => Some(w::perm_ask_over(l)),
        Asking::CantSign { .. } => Some(w::perm_ask_cant_sign(l)),
        Asking::NotHere => Some(w::perm_ask_gone(l)),
        Asking::NoAnswer { computer, .. } => {
            Some(w::perm_ask_no_answer(l, names::computer(l, computer)))
        }
        Asking::NotAllowed { computer, .. } => Some(not_allowed(computer, app)),
        Asking::CantRead {
            computer, module, ..
        } => Some(w::perm_unread(
            l,
            names::computer(l, computer),
            names::service(l, module),
        )),
    };
    if status.is_some() && left_out.len() > 1 {
        left_out.clear();
    }
    let reasons = match asking {
        Asking::CantSign { computer, why }
        | Asking::NoAnswer { computer, why }
        | Asking::NotAllowed { computer, why } => Reason::list(why.as_ref(), computer, None),
        Asking::CantRead {
            computer,
            module,
            why,
        } => Reason::list(why.as_ref(), computer, Some(&module.id)),
        Asking::Reading
        | Asking::Ask(_)
        | Asking::Sign(_)
        | Asking::NothingLeft(_)
        | Asking::Over
        | Asking::NotHere => Vec::new(),
    };
    AskingSays {
        status,
        left_out,
        reasons,
    }
}

fn left(one: &LeftOut, app: &App<'_>) -> LeftOutSays {
    let l = app.language;
    LeftOutSays {
        row: one.row.row.clone(),
        subject: Reading::of_a_row(l, one.row.words.as_str(), one.row.names_actions),
        scope: one
            .row
            .mail
            .as_ref()
            .map_or_else(Vec::new, |one| rows::mail(one, app, true)),
        reason: match &one.why {
            WhyLeftOut::Changed => w::perm_ask_changed(l),
            WhyLeftOut::ModuleAway { module, computer } => {
                w::perm_ask_module_away(l, names::computer(l, computer), names::service(l, module))
            }
            WhyLeftOut::NotReady => w::perm_ask_not_ready(l),
            WhyLeftOut::NotBefore(Some(at)) => w::perm_ask_not_before(l, Filling::time(*at)),
            WhyLeftOut::NotBefore(None) => w::perm_ask_not_yet(l),
            WhyLeftOut::NotPossible => w::perm_ask_cant_sign(l),
        },
    }
}

/// Words around the signed parts of a permission change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetSays {
    /// What the person is about to confirm or allow again.
    pub title: Sentence,
    /// Who it is for.
    pub whom: Sentence,
    /// The id or folder that distinguishes the name, when required.
    pub identity: Option<Sentence>,
    /// Everything included in the signature, in order.
    pub parts: Vec<SheetPartSays>,
    /// The number covered when some have to wait for another signature.
    pub some: Option<Sentence>,
    /// What follows if the person says yes.
    pub afterwards: Vec<Sentence>,
    /// Why more can follow than that: what isn't known now of the computers where a refusal is lifted.
    pub not_known: Vec<Heading>,
    /// What isn't in the signature and why.
    pub left_out: Vec<LeftOutSays>,
    /// The offered action, or verification in progress in the action's place.
    pub button: Option<Sentence>,
    /// Whether that action is waiting on the identity check.
    pub under_way: bool,
    /// Why the device can't sign.
    pub blocked: Option<Sentence>,
    /// Why the previous signature did not complete.
    pub not_signed: Option<Sentence>,
    /// The line below the button before the person scrolls to the end.
    pub scroll: Option<Sentence>,
}

/// The computer's own text, its scope, and its end for one signed part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetPartSays {
    /// What the signature covers, including any details the computer says must stand below it.
    pub paragraphs: Vec<Reading>,
    /// Where it will count.
    pub where_: Option<Sentence>,
    /// When it ends on its own.
    pub ends: Option<Sentence>,
}

/// A note as it stands above the button that lifts a refusal. In the list it says that rows are missing. Here it has to say what can follow from
/// that: a permission from before, which the phone can't see, counts again.
fn not_known(one: &Note, sheet: &Sheet, app: &App<'_>) -> Heading {
    let l = app.language;
    let says = note(one, app);
    let title = match one {
        Note::Silent { computer, .. } => w::perm_note_quiet(l, names::computer(l, computer)),
        Note::NotYetRead { .. }
        | Note::NotAllowed { .. }
        | Note::StillStarting { .. }
        | Note::ModuleOff { .. } => says.title,
        // No list stands here in which something could be missing or old.
        Note::ModuleUnread {
            computer, module, ..
        } => w::perm_unread(l, names::computer(l, computer), names::service(l, module)),
        // These have their own word on whether what can't be read counts.
        Note::NotKept { .. } | Note::ModuleIncomplete { .. } | Note::RowsUnreadable { .. } => {
            return says;
        }
    };
    let holder = (sheet.holder_name.as_deref())
        .filter(|_| matches!(sheet.holder, HolderKey::Fonso(_)))
        .and_then(|name| Filling::name(name, Of::Fonso, None));
    Heading {
        title,
        text: Some(holder.map_or_else(
            || w::perm_sheet_older_unknown(l),
            |fonso| w::perm_sheet_older(l, fonso),
        )),
        reasons: says.reasons,
    }
}

/// The complete signed-change sheet, with no action offered when the app knows it can't sign.
pub fn sheet(sheet: &Sheet, cannot_sign: Option<&NotHere>, app: &App<'_>) -> SheetSays {
    let l = app.language;
    let signing = sheet.state == SheetState::Signing;
    let confirm = sheet.change == SignedChange::Confirm;
    let mut afterwards = Vec::new();
    if sheet.belongs_together {
        afterwards.push(if confirm {
            w::perm_sheet_whole_confirm(l)
        } else {
            w::perm_sheet_whole_again(l)
        });
    }
    if !confirm {
        if let [part] = sheet.parts.as_slice() {
            afterwards.extend(match &part.computers {
                None => Some(w::perm_sheet_goes_away_all(l)),
                Some(some) => outside::listed_computers(l, some)
                    .map(|names| w::perm_sheet_goes_away_on(l, names)),
            });
        }
        if sheet.asks_again {
            afterwards.push(asks_again(
                l,
                &sheet.holder,
                sheet.holder_name.as_deref(),
                Change::AllowAgain,
            ));
        }
        if !sheet.counts_again.is_empty() {
            afterwards.push(w::perm_ask_counts_again(l));
        }
    }
    let blocked = cannot_sign.map(|why| match why {
        NotHere::NotAccepted => {
            w::perm_here_not_accepted(l, names::computer(l, &sheet.computer), app.device.into())
        }
        _ => {
            // Without a name the sentence takes its own form for that.
            let computer = names::computer_text(l, &sheet.computer);
            outside::cannot_sign(l, why, computer.as_deref(), None, app.device)
        }
    });
    let show_button = blocked.is_none();
    SheetSays {
        title: if confirm {
            w::perm_sheet_confirm_title(l, sheet.parts.len() as u64)
        } else if sheet.asks_again {
            sheet
                .holder_name
                .as_deref()
                .and_then(|name| Filling::name(name, Of::Fonso, None))
                .filter(|_| {
                    matches!(
                        sheet.holder,
                        HolderKey::Fonso(_) | HolderKey::FonsoAndWorkers(_)
                    )
                })
                .map_or_else(
                    || w::perm_sheet_again_unknown(l),
                    |name| w::perm_sheet_again(l, name),
                )
        } else {
            w::perm_ask_again(l)
        },
        whom: w::perm_ask_for(
            l,
            holder_name(&sheet.holder, sheet.holder_name.as_deref(), l),
        ),
        identity: identity(&sheet.holder, sheet.needs_id, l),
        parts: sheet.parts.iter().map(|one| part(one, l)).collect(),
        some: sheet
            .waiting
            .filter(|total| (*total as usize) > sheet.parts.len())
            .map(|total| w::perm_sheet_some(l, sheet.parts.len() as u64, total.into())),
        afterwards,
        not_known: (sheet.not_known.iter())
            .map(|one| not_known(one, sheet, app))
            .collect(),
        left_out: sheet.left_out.iter().map(|one| left(one, app)).collect(),
        button: show_button.then(|| {
            if signing {
                outside::verifying(l)
            } else if confirm {
                w::perm_sheet_confirm_yes(l, app.check.into())
            } else {
                w::perm_sheet_again_yes(l, app.check.into())
            }
        }),
        under_way: show_button && signing,
        blocked,
        not_signed: match sheet.state {
            SheetState::Ready | SheetState::Signing => None,
            SheetState::NotSigned(why) => Some(match why {
                NotSigned::NotVerified => w::perm_not_verified(l),
                NotSigned::Time(state) => outside::time(l, state, app.device),
                NotSigned::NotPossible => w::perm_sheet_not_signed(l, app.device.into()),
            }),
        },
        scroll: (show_button && !signing).then(|| {
            if confirm {
                w::perm_sheet_scroll(l)
            } else {
                w::perm_sheet_scroll_again(l)
            }
        }),
    }
}

fn part(part: &SheetPart, lang: Language) -> SheetPartSays {
    SheetPartSays {
        paragraphs: part
            .lines
            .iter()
            .flat_map(|one| std::iter::once(&one.text).chain(&one.leaves_out))
            .map(|one| Reading::own(one))
            .collect(),
        where_: match &part.computers {
            None => Some(w::perm_all_computers(lang)),
            Some(computers) => outside::computers(lang, computers, true),
        },
        ends: part.ends_at_ms.map(|at| outside::until(lang, at)),
    }
}
