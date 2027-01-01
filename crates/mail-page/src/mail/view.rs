//! What stands on the page, made anew from what is known each time that somebody looks.

use std::collections::BTreeMap;

use super::{
    Mail,
    change::{Editor, Stage},
};
use crate::{
    Private,
    facts::{
        self, Action, Assignment, Availability, Field, Names, Revision, Rule, SavedAssignment,
        Source, Status, Target,
    },
    page::{
        AddressKey, AssignedRow, BoxesKey, Button, ButtonKey, FromField, Issue, ListPage,
        NotCounted, Note, Page, PickPage, PickRow, Press, Reading, RulePage, SubjectField, Twice,
        UnassignPage, What,
    },
};

/// Everything on a page that a press can mean. If something of it is different, it's another page. A time or a line about a problem isn't part
/// of it, otherwise a press would get lost whenever a computer has looked. What a single button of the list does stands in its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Stands {
    List,
    Pick,
    Rule(Box<RuleStands>),
    Unassign {
        address: Private,
        fonso: Private,
        checks: Option<bool>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RuleStands {
    /// What it's about, which differs for two sources of the same address.
    place: (Private, Source, String),
    key: Option<Revision>,
    rule: Rule,
    fonso: Private,
    moves_from: Option<(String, Private)>,
    limit: Vec<Source>,
    also_on: Vec<String>,
    is_wider: bool,
    main: Option<(Press, bool)>,
}

impl Stands {
    pub fn of(page: &Page) -> Self {
        match page {
            Page::List(_) => Self::List,
            Page::Pick(_) => Self::Pick,
            Page::Rule(page) => Self::Rule(Box::new(RuleStands {
                place: (
                    page.mailbox.address.clone(),
                    page.mailbox.source,
                    page.mailbox.computer.id.clone(),
                ),
                key: page.key.clone(),
                rule: page.rule.clone(),
                fonso: page.fonso.name.clone(),
                moves_from: page
                    .moves_from
                    .as_ref()
                    .map(|one| (one.id.clone(), one.name.clone())),
                limit: page
                    .limit
                    .as_ref()
                    .map(|limit| limit.to.clone())
                    .unwrap_or_default(),
                also_on: page.also_on.iter().map(|one| one.id.clone()).collect(),
                is_wider: page.is_wider,
                main: page
                    .main
                    .as_ref()
                    .map(|button| (button.press, button.checks)),
            })),
            Page::Unassign(page) => Self::Unassign {
                address: page.mailbox.address.clone(),
                fonso: page.fonso.name.clone(),
                checks: page.unassign.as_ref().map(|button| button.checks),
            },
        }
    }
}

/// Makes buttons for one page.
#[derive(Clone, Copy)]
struct Buttons {
    page: u64,
}

impl Buttons {
    fn make(self, what: What, press: Press, works: bool) -> Button {
        Button {
            key: ButtonKey {
                page: self.page,
                what,
            },
            press,
            works,
            waits: false,
            checks: false,
        }
    }
}

impl Mail {
    pub(super) fn build(&self, page: u64) -> Page {
        let buttons = Buttons { page };
        match &self.editor {
            Some(editor) if editor.sheet.is_some() => {
                Page::Unassign(self.unassign_page(editor, buttons))
            }
            Some(editor) => Page::Rule(Box::new(self.rule_page(editor, buttons))),
            None if self.picker.is_some() => Page::Pick(self.pick_page(buttons)),
            None => Page::List(self.list_page(buttons)),
        }
    }

    /// What is known of the list of addresses.
    fn reading(&self) -> Reading {
        if self.current().is_some() {
            Reading::Current
        } else if self.registry.computer.is_some() {
            Reading::Now
        } else {
            self.own
                .as_ref()
                .map_or(Reading::Failed, |own| Reading::Since(own.at))
        }
    }

    /// About the change under way. `is_here`: its button stands on this page and shows by itself that it waits.
    fn change_note(&self, is_here: bool) -> Option<Note> {
        match self.stage()? {
            Stage::Sending | Stage::Reading(_) => (!is_here).then_some(Note::Changing),
            Stage::Checking(_) => Some(Note::Uncertain),
            Stage::Unknown => Some(Note::ResultUnknown),
        }
    }

    fn check_again_button(&self, buttons: Buttons) -> Option<Button> {
        (self.stage() == Some(Stage::Unknown))
            .then(|| buttons.make(What::CheckAgain, Press::CheckAgain, self.can_check_again()))
    }

    fn list_page(&self, buttons: Buttons) -> ListPage {
        let is_current = self.current().is_some();
        let rows = self.own.as_ref().map(|own| {
            own.all
                .rows
                .iter()
                .map(|row| {
                    let assignment = self.assignment(row);
                    AssignedRow {
                        open: buttons.make(
                            What::Open(row.key.assignment_id.clone()),
                            Press::Open,
                            is_current,
                        ),
                        actions: self.actions(row, &assignment, buttons),
                        assignment,
                    }
                })
                .collect()
        });
        let has_serving = self.computers.iter().any(super::Computer::serves);
        ListPage {
            fonso: self.fonso.clone(),
            reading: self.reading(),
            limit: self
                .own
                .as_ref()
                .map(|own| own.all.limit.clone())
                .unwrap_or_default(),
            rows,
            note: self
                .change_note(false)
                .or_else(|| self.refused.clone().map(Note::Refused)),
            full: self.is_full().then_some(facts::LIMITS.assignments),
            check_again: self.check_again_button(buttons),
            try_again: (self.registry.computer.is_none() && has_serving)
                .then(|| buttons.make(What::TryAgain, Press::TryAgain, true)),
            assign: buttons.make(What::AssignAddress, Press::AssignAddress, self.can_change()),
        }
    }

    /// What can be done about a problem. On a phone nothing that happens at the computer itself.
    fn actions(
        &self,
        row: &SavedAssignment,
        assignment: &Assignment,
        buttons: Buttons,
    ) -> Vec<Button> {
        let is_current = self.current().is_some();
        let opens = |on: &facts::Computer| {
            self.computer(&on.id)
                .is_some_and(|one| one.answers && one.signs_in)
        };
        let mut all = Vec::new();
        match assignment.action() {
            Some(Action::SignIn { on, credential }) if opens(&on) => all.push(buttons.make(
                What::SignIns {
                    computer: on.id,
                    credential: Some(credential),
                },
                Press::SignIn,
                is_current,
            )),
            Some(Action::ConnectGmail { on }) if opens(&on) => all.push(buttons.make(
                What::SignIns {
                    computer: on.id,
                    credential: None,
                },
                Press::ConnectGmail,
                is_current,
            )),
            Some(Action::OpenGmail) => all.push(buttons.make(
                What::OpenGmail(row.mailbox.address.clone()),
                Press::OpenGmail,
                is_current,
            )),
            _ => {}
        }
        if let Some(Status::Missed(gap)) = &assignment.state {
            let mut button = buttons.make(
                What::Checked {
                    key: row.key.clone(),
                    gap: gap.id.clone(),
                },
                Press::Checked,
                is_current && self.gap_seen.is_none() && self.can_see_gap(row),
            );
            button.waits = self
                .gap_seen
                .as_ref()
                .is_some_and(|(_, seen)| *seen == gap.id);
            all.push(button);
        }
        all
    }

    fn pick_page(&self, buttons: Buttons) -> PickPage {
        let shown = self
            .picker
            .as_ref()
            .map(|picker| picker.shown.as_slice())
            .unwrap_or_default();
        let query = self
            .picker
            .as_ref()
            .map(|picker| picker.query.clone())
            .unwrap_or_default();
        let mut twice = BTreeMap::new();
        for row in shown {
            if let Availability::Twice { accounts } = &row.address.availability {
                let computer = &row.address.mailbox.computer;
                let name = accounts
                    .first()
                    .filter(|name| accounts.iter().all(|one| one == *name));
                twice
                    .entry((computer.id.clone(), name.cloned()))
                    .or_insert_with(|| Twice {
                        computer: computer.clone(),
                        name: name.cloned(),
                        count: accounts.len(),
                    });
            }
        }
        let missing = self.missing();
        let home = self.home();
        let at_home = self.home.as_deref().and_then(|home| self.computer(home));
        PickPage {
            fonso: self.fonso.clone(),
            rows: shown
                .iter()
                .filter(|row| facts::is_match(&row.address.mailbox.address, &query))
                .map(|row| PickRow {
                    key: AddressKey {
                        visit: buttons.page,
                        id: row.address.id.clone(),
                    },
                    mailbox: row.address.mailbox.clone(),
                    account: row.account.clone(),
                    owner: self.other_owner(&row.address),
                    why_not: row.why_not.clone(),
                })
                .collect(),
            has_any: !shown.is_empty(),
            query,
            is_reading: missing.is_reading,
            is_home_unknown: home.is_none(),
            not_answering: missing.not_answering,
            mail_closed: missing.mail_closed,
            not_allowed: missing.not_allowed,
            incomplete: missing.incomplete,
            twice: twice.into_values().collect(),
            connect: buttons.make(
                What::SignIns {
                    computer: self.home.clone().unwrap_or_default(),
                    credential: None,
                },
                Press::ConnectAccount,
                at_home.is_some_and(|one| one.answers && one.signs_in),
            ),
            add_there: home.filter(|_| at_home.is_some_and(|one| one.gives(Source::AppleMail))),
        }
    }

    fn rule_page(&self, editor: &Editor, buttons: Buttons) -> RulePage {
        let is_new = editor.is_new();
        let is_dirty = editor.is_dirty();
        let mailbox = editor.target.mailbox().clone();
        let says = editor.rule.says.as_ref();
        let limit = says.and_then(|says| says.limit.clone());
        let checks = says.is_some_and(|says| says.checks);
        let row = match &editor.target {
            Target::Existing(row) => Some(row),
            Target::New(_) => None,
        };
        let assignment = row
            .filter(|_| !is_dirty && !editor.is_sent)
            .map(|row| self.assignment(row));
        let actions = row
            .zip(assignment.as_ref())
            .map(|(row, assignment)| self.actions(row, assignment, buttons))
            .unwrap_or_default();
        let moves_from = match &editor.target {
            Target::New(address) => self.other_owner(address),
            Target::Existing(_) => None,
        };
        let has_button = if is_new {
            self.standing().is_none()
        } else {
            (is_dirty || editor.is_sent) && !(checks && self.standing().is_some())
        };
        let main = has_button.then(|| {
            let press = match (is_new, &moves_from, &limit) {
                (false, ..) => Press::Save,
                (true, Some(_), _) => Press::Move,
                (true, None, Some(_)) => Press::LimitAndAssign,
                (true, None, None) => Press::Assign,
            };
            let mut button = buttons.make(What::Change, press, self.wish().is_some());
            button.waits = self.waits(editor);
            button.checks = checks;
            button
        });
        let issue = |field: Field| {
            editor
                .rule
                .refusal
                .as_ref()
                .filter(|refusal| refusal.field() == Some(field))
                .map(|refusal| Issue::Refused(refusal.clone()))
                .or_else(|| editor.draft.issue(field, facts::LIMITS).map(Issue::Invalid))
        };
        let boxes = editor
            .boxes()
            .filter(|_| !editor.is_seen())
            .map(|_| BoxesKey(self.boxes));
        RulePage {
            fonso: self.fonso.clone(),
            key: row.map(|row| row.key.clone()),
            is_new,
            not_counted: self.not_counted(),
            moves_from,
            limit,
            boxes,
            assignment,
            confirmation: self
                .own
                .as_ref()
                .map(|own| own.all.limit.clone())
                .unwrap_or_default(),
            actions,
            edits: !editor.is_sent,
            from: editor.draft.from.as_ref().map(|addresses| FromField {
                addresses: addresses.clone(),
                typed: editor.draft.typed_from.clone(),
                issue: issue(Field::From),
            }),
            subject: editor.draft.subject.as_ref().map(|typed| SubjectField {
                typed: typed.clone(),
                issue: issue(Field::Subject),
            }),
            missing: editor.draft.missing(),
            rule: editor.draft.preview(),
            only_while_open: (is_new && mailbox.source == Source::AppleMail)
                .then(|| mailbox.computer.clone()),
            mailbox,
            also_on: says.map(|says| says.also_on.clone()).unwrap_or_default(),
            is_wider: says.is_some_and(|says| says.wider),
            note: self.rule_note(editor),
            check_again: self.check_again_button(buttons),
            what_counts: buttons.make(What::Help, Press::WhatCounts, true),
            main,
            unassign: (!is_new && !is_dirty && !editor.is_sent).then(|| {
                buttons.make(
                    What::AskUnassign,
                    Press::AskUnassign,
                    self.sent.is_none() && self.is_there(editor).is_ok(),
                )
            }),
        }
    }

    fn not_counted(&self) -> Option<NotCounted> {
        let computer = self.registry.computer.as_deref()?;
        Some(NotCounted {
            why: self.standing()?,
            computer: self.called().computer(computer),
            device: self.on.device,
        })
    }

    /// The press of this page is under way.
    fn waits(&self, editor: &Editor) -> bool {
        editor.is_waiting()
            || (editor.is_sent && matches!(self.stage(), Some(Stage::Sending | Stage::Reading(_))))
    }

    fn not_checked(&self) -> Option<Note> {
        match self.reading() {
            Reading::Since(at) => Some(Note::NotCheckedSince(at)),
            _ => None,
        }
    }

    fn rule_note(&self, editor: &Editor) -> Option<Note> {
        let in_the_way = || {
            let Target::New(address) = &editor.target else {
                return None;
            };
            let computer = &address.mailbox.computer;
            match self.is_there(editor) {
                Err(Some(why)) => Some(Note::WhyNot {
                    why,
                    on: computer.clone(),
                    source: address.mailbox.source,
                }),
                Err(None) if !self.answers(&computer.id) => {
                    Some(Note::Refused(facts::Refusal::Unreachable(computer.clone())))
                }
                // It's being read again, or it's gone from the list.
                _ => None,
            }
        };
        if editor.is_sent {
            // Nothing else is about the change that is under way, and it could be read as its end.
            return self.change_note(true);
        }
        self.change_note(false)
            .or_else(|| {
                let refusal = editor.rule.refusal.as_ref()?;
                (refusal.field().is_none()).then(|| Note::Refused(refusal.clone()))
            })
            .or_else(in_the_way)
            .or_else(|| editor.conflict.map(Note::Conflict))
            .or_else(|| self.not_checked())
            .or_else(|| self.refused.clone().map(Note::Refused))
    }

    fn unassign_page(&self, editor: &Editor, buttons: Buttons) -> UnassignPage {
        let mailbox = editor.target.mailbox().clone();
        let sheet = editor.sheet.as_ref();
        let checks = sheet
            .and_then(|sheet| sheet.says.as_ref())
            .is_some_and(|says| says.checks);
        let not_counted = self.not_counted().filter(|_| checks);
        let computer = &mailbox.computer;
        UnassignPage {
            fonso: self.fonso.clone(),
            hears_later: (self.current().is_some() && !self.answers(&computer.id))
                .then(|| computer.clone()),
            note: self
                .change_note(editor.is_sent)
                .or_else(|| {
                    sheet
                        .and_then(|sheet| sheet.refusal.clone())
                        .map(Note::Refused)
                })
                .or_else(|| editor.conflict.map(Note::Conflict))
                .or_else(|| self.not_checked()),
            check_again: self.check_again_button(buttons),
            unassign: not_counted.is_none().then(|| {
                let mut button =
                    buttons.make(What::Unassign, Press::Unassign, self.wish().is_some());
                button.waits = self.waits(editor);
                button.checks = checks;
                button
            }),
            not_counted,
            mailbox,
            cancel: buttons.make(What::Cancel, Press::Cancel, true),
        }
    }
}
