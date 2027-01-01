//! What stands on the page, as facts and keys. The sentences are in [`words`](crate::words).

use approval_words::Device;
use sentences::Millis;

use crate::{
    Private,
    facts::{
        AccessLimit, Assignment, Computer, Conflict, Field, Fonso, Invalid, Limit, Mailbox,
        MailboxId, Refusal, Revision, Rule, Source, WhyNot,
    },
};

/// The row “Mail” on the Fonso's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// It's there.
    pub is_shown: bool,
    /// How many addresses the Fonso has, as far as that was ever read.
    pub addresses: Option<usize>,
}

/// The page on top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    /// What the Fonso has.
    List(ListPage),
    /// The list to pick from.
    Pick(PickPage),
    /// The rule of an address, before it's assigned or afterwards.
    Rule(Box<RulePage>),
    /// The question before an address is taken away. It's a sheet above the page of the address.
    Unassign(UnassignPage),
}

/// What is known of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// It's as the computers have it now.
    Current,
    /// It's being read. What stands there is from before.
    Now,
    /// It couldn't be read.
    Failed,
    /// It's from this moment, and nobody can be asked now.
    Since(Millis),
}

/// One line about a change or about why nothing can be changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// A change is under way.
    Changing,
    /// Its answer was lost, and the crate asks what became of it.
    Uncertain,
    /// Nobody could say what became of it.
    ResultUnknown,
    /// It wasn't done, and why.
    Refused(Refusal),
    /// The address is different from what stood there.
    Conflict(Conflict),
    /// The address can't be taken any more.
    WhyNot {
        /// Why.
        why: WhyNot,
        /// The computer that has it.
        on: Computer,
        /// Where it's read.
        source: Source,
    },
    /// What stands there is from this moment, and nobody can be asked now.
    NotCheckedSince(Millis),
}

/// What the Fonso has. The title, one sentence, then the amber box, `note` and `full`, the rows, and the button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListPage {
    /// The Fonso.
    pub fonso: Fonso,
    /// What is known of the list.
    pub reading: Reading,
    /// For the amber box. It's there as long as [`Limit::waiting`] has a computer.
    pub limit: Limit,
    /// The rows, or `None` if the list was never read.
    pub rows: Option<Vec<AssignedRow>>,
    /// About a change.
    pub note: Option<Note>,
    /// More addresses don't fit than this.
    pub full: Option<usize>,
    /// Asks once more what became of a change.
    pub check_again: Option<Button>,
    /// Reads the list once more.
    pub try_again: Option<Button>,
    /// Goes to the list to pick from.
    pub assign: Button,
}

/// An address that the Fonso has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssignedRow {
    /// The address, and how it stands. Its assignment id is that by which an app keeps the row between two readings.
    pub assignment: Assignment,
    /// Goes to the page of this address.
    pub open: Button,
    /// What can be done about its problem.
    pub actions: Vec<Button>,
}

/// The list to pick from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickPage {
    /// The Fonso.
    pub fonso: Fonso,
    /// What stands in the search field.
    pub query: Private,
    /// The addresses that have that in them.
    pub rows: Vec<PickRow>,
    /// There are addresses, also if none of them has that.
    pub has_any: bool,
    /// Some are still being read.
    pub is_reading: bool,
    /// Nobody has said where the Fonso works, so none can be taken.
    pub is_home_unknown: bool,
    /// The computers that don't answer.
    pub not_answering: Vec<Computer>,
    /// The computers on which the program Mail is closed.
    pub mail_closed: Vec<Computer>,
    /// The computers on which macOS doesn't let Alfonso read the mail.
    pub not_allowed: Vec<Computer>,
    /// The computers that couldn't give all of their addresses.
    pub incomplete: Vec<Computer>,
    /// The accounts that can't be told apart.
    pub twice: Vec<Twice>,
    /// Goes to Sign-ins & keys for an account of Google.
    pub connect: Button,
    /// The Mac on which another account can be added for Apple Mail. That's only possible there.
    pub add_there: Option<Computer>,
}

/// Accounts of one program Mail with the same address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Twice {
    /// The Mac.
    pub computer: Computer,
    /// What all of them are called, if it's the same.
    pub name: Option<Private>,
    /// How many.
    pub count: usize,
}

/// An address to pick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickRow {
    /// What to hand back when it's pressed, and by what it's known again.
    pub key: AddressKey,
    /// The address.
    pub mailbox: Mailbox,
    /// What its account is called, if another one of the same program Mail has the same address.
    pub account: Option<Private>,
    /// The Fonso that has it now.
    pub owner: Option<Fonso>,
    /// Why it can't be taken. Then it's gray.
    pub why_not: Option<WhyNot>,
}

/// A yes of this device wouldn't count on the computer that is asked for a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotCounted {
    /// Why not.
    pub why: approval_standing::Note,
    /// The computer.
    pub computer: Computer,
    /// This device.
    pub device: Device,
}

/// The rule of an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RulePage {
    /// The Fonso.
    pub fonso: Fonso,
    /// The address. For one that isn't assigned yet it stands only here and in the list to pick from.
    pub mailbox: Mailbox,
    /// The state of the assignment that stands here.
    pub key: Option<Revision>,
    /// It isn't assigned yet.
    pub is_new: bool,
    /// A yes of this device doesn't count. It stands at the top of the page, and the page has no button that needs a check.
    pub not_counted: Option<NotCounted>,
    /// The Fonso that has the address now and loses it. A box above the rule.
    pub moves_from: Option<Fonso>,
    /// The wider access that ends. A box above the rule.
    pub limit: Option<AccessLimit>,
    /// Hand it back once the end of the boxes was in sight. `None` if there's no box, or once that has happened.
    pub boxes: Option<BoxesKey>,
    /// How the address stands. Only for one that is assigned, and while nothing is edited.
    pub assignment: Option<Assignment>,
    /// The computers that haven't confirmed the limit, for an address that waits for them.
    pub confirmation: Limit,
    /// What can be done about its problem.
    pub actions: Vec<Button>,
    /// The fields can be edited now.
    pub edits: bool,
    /// The field for senders.
    pub from: Option<FromField>,
    /// The field for the subject.
    pub subject: Option<SubjectField>,
    /// What “Add a rule” can add.
    pub missing: Vec<Field>,
    /// The rule as it stands there, for the sentence that says what it means.
    pub rule: Rule,
    /// The Mac on which Mail has to be open. Only before an address of Apple Mail is assigned.
    pub only_while_open: Option<Computer>,
    /// The other computers on which access changes.
    pub also_on: Vec<Computer>,
    /// The new rule lets more mail in.
    pub is_wider: bool,
    /// One line above the button.
    pub note: Option<Note>,
    /// Asks once more what became of a change.
    pub check_again: Option<Button>,
    /// Opens the help about what counts.
    pub what_counts: Button,
    /// Assigns, moves or saves. Missing as long as there's nothing to save, and where a yes of this device doesn't count.
    pub main: Option<Button>,
    /// Goes to the question before the address is taken away.
    pub unassign: Option<Button>,
}

/// The field for senders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FromField {
    /// The complete ones. Each can be taken away.
    pub addresses: Vec<Private>,
    /// What the text field behind them shows.
    pub typed: Private,
    /// What is wrong.
    pub issue: Option<Issue>,
}

/// The field for the subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubjectField {
    /// What the text field shows.
    pub typed: Private,
    /// What is wrong.
    pub issue: Option<Issue>,
}

/// What is wrong in a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Issue {
    /// It can't be sent like this.
    Invalid(Invalid),
    /// The service didn't take it.
    Refused(Refusal),
}

/// The question before an address is taken away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnassignPage {
    /// The Fonso.
    pub fonso: Fonso,
    /// The address.
    pub mailbox: Mailbox,
    /// The computer that looks into it doesn't answer, so it hears of it later.
    pub hears_later: Option<Computer>,
    /// A yes of this device doesn't count, and this change needs one.
    pub not_counted: Option<NotCounted>,
    /// One line above the buttons.
    pub note: Option<Note>,
    /// Asks once more what became of a change.
    pub check_again: Option<Button>,
    /// Yes.
    pub unassign: Option<Button>,
    /// No.
    pub cancel: Button,
}

/// What a button does, for its words and its look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Go to the list to pick from.
    AssignAddress,
    /// Go to the page of an address.
    Open,
    /// Assign the address.
    Assign,
    /// Assign it, which ends wider access.
    LimitAndAssign,
    /// Take it from another Fonso.
    Move,
    /// Save the rule.
    Save,
    /// Go to the question before the address is taken away. Quiet, in the color of a no.
    AskUnassign,
    /// Take it away. In the color of a no.
    Unassign,
    /// Close the question.
    Cancel,
    /// Sign in to Google again.
    SignIn,
    /// Connect Gmail again.
    ConnectGmail,
    /// Open Gmail.
    OpenGmail,
    /// The person has looked into the mailbox, and the warning about missed mail can go.
    Checked,
    /// Go to Sign-ins & keys.
    ConnectAccount,
    /// Open the help.
    WhatCounts,
    /// Ask once more what became of a change.
    CheckAgain,
    /// Read the list once more.
    TryAgain,
}

/// A button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// What to hand back when it's pressed.
    pub key: ButtonKey,
    /// What it does.
    pub press: Press,
    /// Whether it can be pressed. When it can't, it's gray and stays where it is.
    pub works: bool,
    /// Its press is under way. It keeps its words, and the app shows that it's busy.
    pub waits: bool,
    /// The check of the person follows. The app draws its sign on the button.
    pub checks: bool,
}

/// What a button does, with everything that it does it to. A button for another warning or another sign-in is another button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum What {
    AssignAddress,
    Open(String),
    Change,
    AskUnassign,
    Unassign,
    Cancel,
    SignIns {
        computer: String,
        credential: Option<Private>,
    },
    OpenGmail(Private),
    Checked {
        key: Revision,
        gap: String,
    },
    Help,
    CheckAgain,
    TryAgain,
}

/// What to hand back when a button is pressed. It belongs to the page on which the button stood: a press for a page that says something else by
/// now does nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButtonKey {
    pub(crate) page: u64,
    pub(crate) what: What,
}

/// What to hand back when an address is picked. Its `Debug` says nothing about the address.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AddressKey {
    pub(crate) visit: u64,
    pub(crate) id: MailboxId,
}

/// What to hand back once the end of the boxes was in sight. Other boxes have another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoxesKey(pub(crate) u64);

impl Page {
    /// Every button that stands on it.
    pub fn buttons(&self) -> Vec<&Button> {
        match self {
            Self::List(page) => page
                .rows
                .iter()
                .flatten()
                .flat_map(|row| std::iter::once(&row.open).chain(&row.actions))
                .chain(&page.check_again)
                .chain(&page.try_again)
                .chain([&page.assign])
                .collect(),
            Self::Pick(page) => vec![&page.connect],
            Self::Rule(page) => page
                .actions
                .iter()
                .chain(&page.check_again)
                .chain([&page.what_counts])
                .chain(&page.main)
                .chain(&page.unassign)
                .collect(),
            Self::Unassign(page) => page
                .check_again
                .iter()
                .chain(&page.unassign)
                .chain([&page.cancel])
                .collect(),
        }
    }
}
