//! What an automation could do after an update that it can't now.

use cause_words::Reader;
use phone_install::{AccessOperation, More, Recipient};

use super::{Around, fonso, review::plain};
use crate::{
    Sentence,
    names::{exact, is_whole},
    words::install as w,
};

/// One right. It's never joined with another one, and no limit of it is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RightSays {
    /// What it allows.
    pub words: Sentence,
    /// The exact name of what it's about, on a line of its own below. Always draw it: the words above can be the publisher's, and those could
    /// say too little. Without it, the sentence already has the whole name.
    pub exact: Vec<String>,
}

/// The words for one entry of the review. Mostly that's one right. A template can allow more in several ways at once, and each is a right of
/// its own. If one of them can't be said in the person's language, the general sentence stands there, with all of the computer's English below it.
pub fn rights(more: &More, around: &Around<'_>) -> Vec<RightSays> {
    let (More::TemplateSettingsChanged(says) | More::TemplateChanged(says)) = more else {
        return vec![right(more, around)];
    };
    let reader = Reader {
        language: around.app.language,
        names: &(),
    };
    let said: Result<Vec<_>, _> = (says.words.iter())
        .map(|one| cause_words::phrase(one, "basal", None, &reader))
        .collect();
    match said {
        Ok(said) if !said.is_empty() => (said.into_iter())
            .map(|words| RightSays {
                words,
                exact: Vec::new(),
            })
            .collect(),
        _ => vec![right(more, around)],
    }
}

fn right(more: &More, around: &Around<'_>) -> RightSays {
    let l = around.app.language;
    let value = |text: &str| exact(l, text);
    let words = match more {
        More::OperationAdded(operation) => w::pkg_grows_operation(l, called(operation, around)),
        More::OperationMutates(operation) => w::pkg_grows_change_data(l, called(operation, around)),
        More::OperationSpends(operation) => w::pkg_grows_spend_with(l, called(operation, around)),
        More::DelegateAdded(operation) => w::pkg_grows_use_on_behalf(l, called(operation, around)),
        More::ModelSpend { text } => match text.as_ref().map(plain) {
            Some(text) if !text.is_empty() => w::pkg_grows_spend_with(l, value(&text)),
            _ => w::pkg_more_spend_money(l),
        },
        More::AdditionalBoards => w::pkg_more_target_board(l),
        More::ReadAdditionalBoards => w::pkg_more_target_board_read(l),
        More::AdditionalStatus => w::pkg_more_target_status(l),
        More::MoreFonsosPerRun { most } => w::pkg_more_max_targets(l, *most),
        More::DifferentFonso => w::pkg_more_aud_agent(l),
        More::NewWorkspace => w::pkg_more_aud_ws(l),
        More::AllWorkspaces => w::pkg_more_aud_global(l),
        More::AdditionalSummaryRecipient => w::pkg_more_sink_digest(l),
        More::AdditionalRoom => w::pkg_more_sink_room(l),
        More::EndWaits => w::pkg_more_sink_wait(l),
        More::WakeForSummary => w::pkg_more_digest_wake(l),
        More::SummaryWithMessage => w::pkg_more_digest_piggy(l),
        More::SilentSummary => w::pkg_more_digest_silent(l),
        More::OwnerNotices => w::pkg_more_notice_sink(l),
        More::AttentionNotices => w::pkg_more_notice_louder(l),
        More::BreakThrough(recipient) => match recipient {
            Recipient::Running => w::pkg_more_break_self(l),
            Recipient::Audience => w::pkg_more_break_audience(l),
            Recipient::Named { name } => w::pkg_more_break(l, fonso(name, around)),
        },
        More::RoomMentions { room } => w::pkg_grows_mentions(l, value(room)),
        More::ReadFacts => w::pkg_more_facts(l),
        More::FactsAbout(recipient) => match recipient {
            Recipient::Running => w::pkg_more_facts_target_self(l),
            Recipient::Audience => w::pkg_more_facts_target_audience(l),
            Recipient::Named { name } => w::pkg_more_facts_target(l, fonso(name, around)),
        },
        More::ReadFactsText => w::pkg_more_facts_text(l),
        More::Claim {
            recipient,
            source_kind,
        } => {
            let kind = value(source_kind);
            match recipient {
                Recipient::Running => w::pkg_grows_claims_self(l, kind),
                Recipient::Audience => w::pkg_grows_claims_audience(l, kind),
                Recipient::Named { name } => w::pkg_grows_claims(l, fonso(name, around), kind),
            }
        }
        More::FolderAdded { folder } => w::pkg_grows_folder(l, value(folder)),
        More::FolderWider { folder } => w::pkg_grows_folder_wider(l, value(folder)),
        More::FolderWrite { folder } => w::pkg_grows_folder_write(l, value(folder)),
        More::SiteAdded { host } => w::pkg_grows_site(l, value(host)),
        More::SiteMethod { host, method } => {
            w::pkg_grows_site_method(l, value(method), value(host))
        }
        More::KeyAdded => w::pkg_more_secret_added(l),
        More::KeyWider => w::pkg_more_secret_changed(l),
        More::PrivateProvider { provider } => w::pkg_grows_private_provider(l, value(provider)),
        More::SpendingLimitRemoved => w::pkg_more_cap_removed(l),
        More::MoreSpendingPerRun => w::pkg_more_cap_run(l),
        More::MoreSpending => w::pkg_more_cap_usd(l),
        More::ShorterSpendingWindow => w::pkg_more_cap_window(l),
        More::EventTrigger { source } => w::pkg_grows_event(l, value(source)),
        More::TemplateSettingsChanged(_) => w::pkg_more_template_params(l),
        More::TemplateChanged(_) => w::pkg_more_template_body(l),
    };
    RightSays {
        words,
        exact: exact_names(more, around),
    }
}

/// The publisher's words for an operation, or its name if there are none.
fn called(operation: &AccessOperation, around: &Around<'_>) -> sentences::Filling {
    let text = operation.text.as_ref().map(plain);
    let text = text.filter(|text| !text.is_empty());
    exact(
        around.app.language,
        &text.unwrap_or_else(|| name(operation)),
    )
}

fn name(operation: &AccessOperation) -> String {
    format!("{}.{}", operation.service, operation.name)
}

/// What the sentence can't show whole: an operation behind a publisher's words, a very long text, and the id of a Fonso, whose name another
/// one can have, too.
fn exact_names(more: &More, around: &Around<'_>) -> Vec<String> {
    let cut = |texts: &[&String]| {
        let texts = texts.iter().filter(|text| !is_whole(text));
        texts.map(|text| (*text).clone()).collect::<Vec<_>>()
    };
    let whom = |recipient: &Recipient| match recipient {
        Recipient::Named { name } if (around.app.fonso)(name).is_some() => Some(name.clone()),
        Recipient::Named { name } => cut(&[name]).pop(),
        Recipient::Running | Recipient::Audience => None,
    };
    match more {
        More::OperationAdded(operation)
        | More::OperationMutates(operation)
        | More::OperationSpends(operation)
        | More::DelegateAdded(operation) => vec![name(operation)],
        More::TemplateSettingsChanged(says) | More::TemplateChanged(says) => {
            says.text.iter().map(plain).collect()
        }
        More::ModelSpend { text } => text
            .as_ref()
            .map(plain)
            .map_or_else(Vec::new, |text| cut(&[&text])),
        More::BreakThrough(recipient) | More::FactsAbout(recipient) => {
            whom(recipient).into_iter().collect()
        }
        More::Claim {
            recipient,
            source_kind,
        } => (whom(recipient).into_iter())
            .chain(cut(&[source_kind]))
            .collect(),
        More::RoomMentions { room: text }
        | More::FolderAdded { folder: text }
        | More::FolderWider { folder: text }
        | More::FolderWrite { folder: text }
        | More::SiteAdded { host: text }
        | More::PrivateProvider { provider: text }
        | More::EventTrigger { source: text } => cut(&[text]),
        More::SiteMethod { host, method } => cut(&[method, host]),
        More::AdditionalBoards
        | More::ReadAdditionalBoards
        | More::AdditionalStatus
        | More::MoreFonsosPerRun { .. }
        | More::DifferentFonso
        | More::NewWorkspace
        | More::AllWorkspaces
        | More::AdditionalSummaryRecipient
        | More::AdditionalRoom
        | More::EndWaits
        | More::WakeForSummary
        | More::SummaryWithMessage
        | More::SilentSummary
        | More::OwnerNotices
        | More::AttentionNotices
        | More::ReadFacts
        | More::ReadFactsText
        | More::KeyAdded
        | More::KeyWider
        | More::SpendingLimitRemoved
        | More::MoreSpendingPerRun
        | More::MoreSpending
        | More::ShorterSpendingWindow => Vec::new(),
    }
}
