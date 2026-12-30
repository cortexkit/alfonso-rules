//! Fill the recovery transfer phrases only with the names and ids in the statement.

use cause_words::{Phrase, Reader, Value, phrase};
use phone_signed::TransferNames;
use sentences::{Language, Sentence};

use crate::{CheckTitle, CheckWords, Heading, parts::FillSentence, w};

/// A recovery transfer's details, in reading order: giver, receiver, what the key opens, and what cannot be undone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryTransferWords {
    /// What kind of approval this is.
    pub title: Sentence,
    /// The two signed roles followed by the two consequences, with their labels.
    pub rows: [Heading; 4],
}

pub(crate) struct Description {
    pub question: Sentence,
    pub details: RecoveryTransferWords,
    pub give: Sentence,
}

fn say(lang: Language, code: &str, values: &[(&str, &str)]) -> Option<Sentence> {
    let phrase_values = values
        .iter()
        .fold(Phrase::new(code), |phrase, &(key, value)| {
            phrase.with_value(key, Value::String(value.to_owned()))
        });
    phrase(
        &phrase_values,
        "cingulate",
        None,
        &Reader {
            language: lang,
            names: &(),
        },
    )
    .ok()
}

pub(crate) fn question(lang: Language, names: &TransferNames) -> Option<Sentence> {
    say(
        lang,
        "give_recovery_key_question",
        &[("sender", &names.sender), ("receiver", &names.receiver)],
    )
}

pub(crate) fn decline(lang: Language) -> Option<Sentence> {
    say(lang, "decline", &[])
}

fn party(lang: Language, role: &str, name: &str, id: &str) -> Option<(Sentence, Sentence)> {
    // The ellipsis marks a shortened fingerprint; it is not part of the id in the facts.
    let shortened;
    let id = if id.len() == 8 {
        shortened = format!("…{id}");
        &shortened
    } else {
        id
    };
    Some((
        say(lang, role, &[])?,
        say(lang, "computer_with_id", &[("computer", name), ("id", id)])?,
    ))
}

pub(crate) fn description(lang: Language, names: &TransferNames) -> Option<Description> {
    let (from, sender) = party(
        lang,
        "recovery_transfer_from",
        &names.sender,
        &names.sender_id,
    )?;
    let (to, receiver) = party(
        lang,
        "recovery_transfer_to",
        &names.receiver,
        &names.receiver_id,
    )?;
    Some(Description {
        question: question(lang, names)?,
        details: RecoveryTransferWords {
            title: say(lang, "recovery_transfer", &[])?,
            rows: [
                Heading::new(from, Some(sender)),
                Heading::new(to, Some(receiver)),
                Heading::new(
                    say(lang, "recovery_transfer_opens", &[])?,
                    Some(say(lang, "recovery_key_opens", &[])?),
                ),
                Heading::new(
                    say(lang, "recovery_transfer_later", &[])?,
                    Some(say(
                        lang,
                        "recovery_key_stays",
                        &[("receiver", &names.receiver)],
                    )?),
                ),
            ],
        },
        give: say(lang, "give_recovery_key", &[])?,
    })
}

pub(crate) fn prompt(lang: Language, names: &TransferNames) -> Option<CheckWords> {
    // Both consequences must still be readable when signing, even though only the
    // identities fit on the system prompt. Never use a less strict renderer here.
    let description = description(lang, names)?;
    decline(lang)?;
    let [from, to, _, _] = description.details.rows;
    let words = [from.line?, to.title, to.line?]
        .into_iter()
        .fold(from.title, |left, right| {
            w::approval::parts(lang, left.fill(), right.fill())
        });
    Some(CheckWords {
        title: CheckTitle::App(description.question),
        line: words,
    })
}
