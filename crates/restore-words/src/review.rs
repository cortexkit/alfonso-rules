use automation_review::{
    Buttons, Card, Choice, Detail, Key, Notice, Outcome, Page, Reminder, Reminders, Row, Status,
};
use cause_words::Names;
use sentences::{Filling, Language, Of, Sentence};

use crate::{CauseWords, NoticeWords, On, words::review as w};

/// Words specific to this computer's restore review, not the Automations page itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AutomationWords {
    /// There is no card before a current review is read, or after it is released.
    pub card: Option<ReviewCardWords>,
    /// Choice or review notices can stand without a card.
    pub notice: Option<ReviewNoticeWords>,
}

/// One pending review. Use its key only with the facts machine that supplied the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewCardWords {
    /// Displayed key for opening details or making a choice.
    pub key: Key,
    /// Names the paired computer, never the lost computer.
    pub heading: Sentence,
    /// What is known about the automations and, when available, the choice.
    pub intro: Option<Sentence>,
    /// The link to the app's own list of automations that can go on.
    pub can_go_on: CountedLink,
    /// The link to the reminders from before the restore.
    pub reminders: CountedLink,
    /// Choices to draw, if any. Labels do not authorize a press or a send.
    pub buttons: Option<ReviewButtons>,
    /// What the available choices mean for future and missed runs.
    pub advice: Option<Sentence>,
    /// The currently open detail, if any.
    pub detail: Option<ReviewDetailWords>,
}

/// A details label with its separate count from the service, not a count of the app's rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountedLink {
    /// The label in the card.
    pub label: Sentence,
    /// How many there are according to the displayed status.
    pub count: usize,
}

/// A label and the choice to pass back on an explicit press accepted by the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceWords {
    /// The button label.
    pub label: Sentence,
    /// The choice, independent of the label and language.
    pub choice: Choice,
}

/// The button group supplied by the review machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReviewButtons {
    /// Both choices are offered.
    Choices {
        /// Switch back on the number reported in the status.
        switch_back_on: ChoiceWords,
        /// Keep all automations off.
        keep_all_off: ChoiceWords,
    },
    /// Only Done is offered. It passes back `KeepAllOff`.
    Done(ChoiceWords),
}

/// Details for the review. Joining app-owned automation rows is not a words function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReviewDetailWords {
    /// Title and introduction above the app's own rows.
    CanGoOn {
        /// The sheet title.
        title: Sentence,
        /// Why the rows are off and what switching them on does.
        intro: Sentence,
        /// How many there are. If the app lists fewer, it shows [`some_not_listed`] below them.
        count: usize,
    },
    /// Reminders in service order, with even unreadable slots represented.
    Reminders(RemindersWords),
}

/// The reminders detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemindersWords {
    /// The sheet title.
    pub title: Sentence,
    /// Why the reminders are shown here.
    pub intro: Sentence,
    /// The list has not been confirmed complete.
    pub incomplete: Option<Sentence>,
    /// The available next offset, if any. The machine handles requests for the next page.
    pub next_offset: Option<usize>,
    /// One render row per returned entry.
    pub rows: Vec<ReminderWords>,
}

/// A reminder shows what the backup recorded, never a delivery claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReminderWords {
    /// Automation id, not a display name.
    pub flow_id: Option<String>,
    /// The associated Fonso's id, if supplied.
    pub agent_id: Option<String>,
    /// The app's heading with a local moment, if the reminder was readable.
    pub heading: Option<Sentence>,
    /// The optional title supplied by the computer, as an external quote.
    pub title: Option<Sentence>,
    /// The optional reminder text, as an external quote.
    pub note: Option<Sentence>,
    /// What is known about this reminder's outcome.
    pub outcome: Sentence,
}

/// The choice or review notice and the actions or result facts supplied separately.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewNoticeWords {
    /// The sentence and any structured reasons from a definite refusal.
    pub notice: NoticeWords,
    /// The actual recorded choice, not necessarily the one requested.
    pub confirmed: Option<Choice>,
    /// Label to use for an explicit receipt check, only when offered.
    pub check_again: Option<Sentence>,
}

/// Restore copy that can accompany an app-owned overview row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AutomationRowWords {
    /// The restore label, only for a held row.
    pub label: Option<Sentence>,
    /// Structured reasons beside that row.
    pub causes: Vec<CauseWords>,
}

/// Word a computer's review. Displayed counts, keys and choices come only from the review page.
pub fn automations(
    page: &Page,
    language: Language,
    paired_name: &str,
    names: &dyn Names,
) -> AutomationWords {
    let on = On {
        language,
        computer: paired_name,
        names,
    };
    AutomationWords {
        card: match &page.status {
            Status::Pending(card) => Some(on.review_card(card, page.notice.as_ref())),
            Status::NeverAsked | Status::Unavailable | Status::Empty => None,
        },
        notice: page.notice.as_ref().map(|notice| on.review_notice(notice)),
    }
}

/// The choice counts for every automation, also for those that the app can't list. `None` when it lists all of them.
pub fn some_not_listed(language: Language, listed: usize, count: usize) -> Option<Sentence> {
    (listed < count).then(|| w::some_not_listed(language, count as u64, listed as u64))
}

/// Word the restore facts of an app-owned automation row, without offering Resume or joining rows.
pub fn automation_row(
    row: &Row,
    language: Language,
    paired_name: &str,
    names: &dyn Names,
) -> AutomationRowWords {
    let on = On {
        language,
        computer: paired_name,
        names,
    };
    AutomationRowWords {
        label: row
            .restore_pending
            .then(|| w::row_off(language, on.paired())),
        causes: on.causes(row.causes.as_ref(), "basal", false),
    }
}

impl On<'_> {
    fn review_card(&self, card: &Card, notice: Option<&Notice>) -> ReviewCardWords {
        let l = self.language;
        let intro = if matches!(notice, Some(Notice::Unknown { .. })) {
            None
        } else if card.count == 0 {
            Some(w::zero(l))
        } else if card.buttons == Some(Buttons::Choices) {
            Some(w::choose(l))
        } else {
            Some(w::off(l))
        };
        ReviewCardWords {
            key: card.key.clone(),
            heading: w::brought_back(l, self.paired()),
            intro,
            can_go_on: CountedLink {
                label: w::can_go_on_label(l),
                count: card.count,
            },
            reminders: CountedLink {
                label: w::reminders_label(l),
                count: card.missed,
            },
            buttons: card.buttons.map(|buttons| match buttons {
                Buttons::Choices => ReviewButtons::Choices {
                    switch_back_on: ChoiceWords {
                        label: w::switch_back_on(l, card.count as u64),
                        choice: Choice::SwitchBackOn,
                    },
                    keep_all_off: ChoiceWords {
                        label: w::keep_all_off(l),
                        choice: Choice::KeepAllOff,
                    },
                },
                Buttons::Done => ReviewButtons::Done(ChoiceWords {
                    label: w::done(l),
                    choice: Choice::KeepAllOff,
                }),
            }),
            advice: (card.buttons == Some(Buttons::Choices)).then(|| w::advice(l)),
            detail: card.detail.as_ref().map(|detail| match detail {
                Detail::CanGoOn => ReviewDetailWords::CanGoOn {
                    title: w::can_go_on_title(l),
                    intro: w::can_go_on_intro(l, self.paired()),
                    count: card.count,
                },
                Detail::Reminders(list) => ReviewDetailWords::Reminders(self.reminders(list)),
            }),
        }
    }

    fn review_notice(&self, notice: &Notice) -> ReviewNoticeWords {
        let l = self.language;
        let (text, detail) = match notice {
            Notice::Changed => (w::changed(l), None),
            Notice::Waiting => (w::checking(l), None),
            Notice::Confirmed(Choice::SwitchBackOn) => (w::confirmed_on(l), None),
            Notice::Confirmed(Choice::KeepAllOff) => (w::confirmed_off(l), None),
            Notice::Unknown { .. } => (w::unconfirmed(l), None),
            Notice::NotSent(causes) => (w::not_sent(l), causes.as_ref()),
            Notice::Refused { causes, .. } => (w::refused(l), causes.as_ref()),
        };
        ReviewNoticeWords {
            notice: NoticeWords {
                text,
                causes: self.causes(detail, "basal", true),
            },
            confirmed: match notice {
                Notice::Confirmed(choice) => Some(*choice),
                _ => None,
            },
            check_again: matches!(notice, Notice::Unknown { can_check: true })
                .then(|| w::check_again(l)),
        }
    }

    fn reminders(&self, list: &Reminders) -> RemindersWords {
        let l = self.language;
        RemindersWords {
            title: w::reminders_label(l),
            intro: w::reminders_intro(l, self.paired()),
            incomplete: (!list.complete).then(|| w::incomplete(l)),
            next_offset: list.next_offset,
            rows: list.rows.iter().map(|row| self.reminder(row)).collect(),
        }
    }

    fn reminder(&self, row: &Reminder) -> ReminderWords {
        let l = self.language;
        let Reminder::Readable {
            flow_id,
            agent_id,
            note,
            title,
            at_ms,
            outcome,
        } = row
        else {
            return ReminderWords {
                flow_id: None,
                agent_id: None,
                heading: None,
                title: None,
                note: None,
                outcome: w::outcome_unknown(l),
            };
        };
        let agent = agent_id
            .as_deref()
            .and_then(|id| Filling::name(&self.names.name(Of::Fonso, id)?, Of::Fonso, Some(id)));
        let moment = Filling::time(*at_ms);
        let quote = |text: Option<&str>| {
            let filling = Filling::quotes(l, text)?;
            Some(Sentence {
                language: l,
                pieces: filling.pieces().to_vec(),
            })
        };
        ReminderWords {
            flow_id: Some(flow_id.clone()),
            agent_id: agent_id.clone(),
            heading: Some(match agent {
                Some(agent) => w::reminder_named(l, agent, moment),
                None => w::reminder(l, moment),
            }),
            title: quote(title.as_deref()),
            note: quote(note.as_deref()),
            outcome: match outcome {
                Outcome::NotStarted => w::not_started(l),
                Outcome::StartedUnknown => w::started_unknown(l),
                Outcome::Unknown => w::outcome_unknown(l),
            },
        }
    }
}
