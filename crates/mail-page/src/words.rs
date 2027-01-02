//! The words of the pages. Each function gives finished [`Sentence`]s, and the app draws their pieces.
//!
//! An address is a piece of its own, [`Of::Address`], and is drawn from left to right in every language. What the person has typed for the subject
//! stands between quotation marks.

use std::fmt;

use approval_words::Heading;
use chrono::{NaiveDate, TimeZone};
use sentences::{Filling, Language, Millis, Of, Sentence};

use crate::{
    facts::{
        AccessLimit, Action, Assignment, Availability, Computer, Conflict, Field, Fonso, Invalid,
        Limit, PermissionState, Refusal, Rule, SignIn, Source, Status, Waiting, WaitingFor, WhyNot,
    },
    page::{
        AssignedRow, Button, Issue, ListPage, Note, Page, PickPage, PickRow, Press, Reading, Row,
        RulePage, Twice, UnassignPage,
    },
};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use generated::mail as w;

/// Now, and where the person is. They decide whether a moment is today. The time of day is a piece that the app writes, as the device is set.
#[derive(Debug)]
pub struct Clock<'a, Zone> {
    /// The moment on the clock that shows the time of day.
    pub now: Millis,
    /// The device's time zone.
    pub zone: &'a Zone,
}

impl<Zone: TimeZone> Clock<'_, Zone> {
    fn day(&self, at: Millis) -> Option<NaiveDate> {
        let at = self.zone.timestamp_millis_opt(at).earliest()?;
        Some(at.naive_local().date())
    }

    /// One of three sentences: today, tomorrow, or any other day.
    fn when(
        &self,
        l: Language,
        at: Millis,
        today: fn(Language, Filling) -> Sentence,
        tomorrow: fn(Language, Filling) -> Sentence,
        later: fn(Language, Filling) -> Sentence,
    ) -> Sentence {
        let (now, then) = (self.day(self.now), self.day(at));
        if now.is_some() && now == then {
            today(l, Filling::clock(at))
        } else if then.is_some() && now.and_then(|day| day.succ_opt()) == then {
            tomorrow(l, Filling::clock(at))
        } else {
            later(l, Filling::time(at))
        }
    }
}

/// How a line looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// As the other small text.
    Quiet,
    /// In the color of a warning.
    Warning,
    /// The same, for something that needs the person.
    Stopped,
}

/// A line with its look.
#[derive(Clone, PartialEq, Eq)]
pub struct Line {
    /// The words.
    pub text: Sentence,
    /// The look.
    pub tone: Tone,
}

/// The row on the Fonso's page.
#[derive(Clone, PartialEq, Eq)]
pub struct RowWords {
    /// Its label.
    pub label: Sentence,
    /// How many addresses. `None` as long as nobody knows.
    pub value: Option<Sentence>,
}

/// A page in words, with the same parts as [`Page`].
#[derive(Clone, PartialEq, Eq)]
pub enum PageWords {
    /// What the Fonso has.
    List(ListWords),
    /// The list to pick from.
    Pick(PickWords),
    /// The rule of an address.
    Rule(Box<RuleWords>),
    /// The question before an address is taken away.
    Unassign(UnassignWords),
}

/// What the Fonso has, in words.
#[derive(Clone, PartialEq, Eq)]
pub struct ListWords {
    /// The title.
    pub title: Sentence,
    /// Above the rows. Missing without a row.
    pub told: Option<Sentence>,
    /// In the amber box.
    pub limit: Option<Sentence>,
    /// That it's being read, couldn't be read, or from when it is.
    pub reading: Option<Sentence>,
    /// About a change.
    pub note: Option<Sentence>,
    /// That no more addresses fit.
    pub full: Option<Sentence>,
    /// The rows.
    pub rows: Vec<AssignedWords>,
    /// In the place of the rows, if there's none.
    pub empty: Option<Sentence>,
    /// The words of [`ListPage::check_again`].
    pub check_again: Option<Sentence>,
    /// The words of [`ListPage::try_again`].
    pub try_again: Option<Sentence>,
    /// The words of [`ListPage::assign`].
    pub assign: Sentence,
}

/// An address that the Fonso has, in words.
#[derive(Clone, PartialEq, Eq)]
pub struct AssignedWords {
    /// The address.
    pub address: Sentence,
    /// The rule, and then a problem or when somebody has looked the last time.
    pub lines: Vec<Line>,
    /// The words of [`AssignedRow::actions`].
    pub actions: Vec<Sentence>,
}

/// The list to pick from, in words.
#[derive(Clone, PartialEq, Eq)]
pub struct PickWords {
    /// The title.
    pub title: Sentence,
    /// In the empty search field.
    pub search: Sentence,
    /// The rows.
    pub rows: Vec<PickRowWords>,
    /// In the place of the rows, if none has what the person is looking for.
    pub no_match: Option<Sentence>,
    /// Below the rows: what is missing and why.
    pub below: Vec<Sentence>,
    /// The words of [`PickPage::connect`].
    pub connect: Sentence,
    /// Below that button.
    pub add_there: Option<Sentence>,
}

/// An address to pick, in words.
#[derive(Clone, PartialEq, Eq)]
pub struct PickRowWords {
    /// The address.
    pub address: Sentence,
    /// Below it: why it can't be taken, who has it now, or where it is.
    pub line: Option<Sentence>,
}

/// A field of the rule, in words.
#[derive(Clone, PartialEq, Eq)]
pub struct FieldWords {
    /// Its label.
    pub label: Sentence,
    /// What is wrong, below it.
    pub issue: Option<Sentence>,
    /// For a screen reader, on the button that takes it away.
    pub remove: Sentence,
}

/// The rule of an address, in words.
#[derive(Clone, PartialEq, Eq)]
pub struct RuleWords {
    /// The title.
    pub title: Sentence,
    /// The address, below the title.
    pub address: Sentence,
    /// At the top of the page: a yes of this device doesn't count.
    pub not_counted: Option<Heading>,
    /// How the address stands.
    pub status: Vec<Line>,
    /// The words of [`RulePage::actions`].
    pub actions: Vec<Sentence>,
    /// The box about the Fonso that has the address now.
    pub moves_from: Option<Sentence>,
    /// The box about wider access: the sentence in bold, and the one below it.
    pub limit: Option<(Sentence, Sentence)>,
    /// The heading above the rule.
    pub receiving: Sentence,
    /// The words of [`RulePage::what_counts`].
    pub what_counts: Sentence,
    /// The field for senders.
    pub from: Option<FieldWords>,
    /// In the empty text field behind the senders.
    pub add_address: Sentence,
    /// For a screen reader, on the button that takes a sender away. In the order of [`FromField::addresses`](crate::page::FromField::addresses).
    pub remove_addresses: Vec<Sentence>,
    /// The field for the subject.
    pub subject: Option<FieldWords>,
    /// Adds a field, if one is missing.
    pub add_rule: Option<Sentence>,
    /// What it can add.
    pub missing: Vec<Sentence>,
    /// What the rule means.
    pub means: Sentence,
    /// Below that, in small text.
    pub below: Vec<Sentence>,
    /// One line above the button.
    pub note: Option<Sentence>,
    /// The words of [`RulePage::check_again`].
    pub check_again: Option<Sentence>,
    /// The words of [`RulePage::main`].
    pub main: Option<Sentence>,
    /// What stands on that button in place of its words while the end of the boxes lies below the edge of the screen. Such a press only
    /// scrolls on. `None` if there's no box, or once [`RulePage::boxes`] was handed back.
    ///
    /// Show it only after the page was drawn once: most pages fit, and their button must not change its words a moment after opening.
    pub scroll: Option<Sentence>,
    /// For a screen reader, if the button has the sign of the check.
    pub verify: Option<Sentence>,
    /// The words of [`RulePage::unassign`].
    pub unassign: Option<Sentence>,
}

/// The question before an address is taken away, in words.
#[derive(Clone, PartialEq, Eq)]
pub struct UnassignWords {
    /// The title.
    pub title: Sentence,
    /// The paragraphs.
    pub texts: Vec<Sentence>,
    /// A yes of this device doesn't count, and this change needs one.
    pub not_counted: Option<Heading>,
    /// One line above the buttons.
    pub note: Option<Sentence>,
    /// The words of [`UnassignPage::check_again`].
    pub check_again: Option<Sentence>,
    /// The words of [`UnassignPage::unassign`].
    pub unassign: Option<Sentence>,
    /// The words of [`UnassignPage::cancel`].
    pub cancel: Sentence,
}

/// The sentences have addresses in them, also such that no Fonso has, so none of them gets into a log.
macro_rules! silent {
    ($($name:ident),+ $(,)?) => {
        $(impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($name), "(..)"))
            }
        })+
    };
}
silent!(
    Line,
    RowWords,
    PageWords,
    ListWords,
    AssignedWords,
    PickWords,
    PickRowWords,
    FieldWords,
    RuleWords,
    UnassignWords,
);

/// The row on the Fonso's page.
pub fn row(language: Language, row: Row) -> RowWords {
    RowWords {
        label: w::mail(language),
        value: row.addresses.map(|count| match count {
            0 => w::none_assigned(language),
            count => w::addresses(language, number(count)),
        }),
    }
}

/// Below the name of Gmail or Apple Mail in an app's list of what the Fonso can use. Service Connections marks such a plugin with `limited`, and the
/// plugin's own state says “on” all the same.
///
/// Show it only for a plugin that is on: one that's off reads nothing. A tap opens this page, if the computer offers it to this device.
pub fn only_assigned(language: Language) -> Sentence {
    w::only_assigned(language)
}

/// The page on top.
pub fn page<Zone: TimeZone>(language: Language, page: &Page, clock: &Clock<'_, Zone>) -> PageWords {
    let say = Say { l: language, clock };
    match page {
        Page::List(page) => PageWords::List(say.list(page)),
        Page::Pick(page) => PageWords::Pick(say.pick(page)),
        Page::Rule(page) => PageWords::Rule(Box::new(say.rule(page))),
        Page::Unassign(page) => PageWords::Unassign(say.unassign(page)),
    }
}

/// “What counts?”, one paragraph each.
pub fn help(language: Language, name: &Fonso) -> Vec<Sentence> {
    let l = language;
    vec![
        w::help_recipient(l),
        w::help_from(l),
        w::help_subject(l),
        w::help_quotes(l, fonso(l, name)),
        w::help_moved(l),
        w::help_google(l),
        w::help_tools(l),
    ]
}

/// The label of a field.
pub fn field(language: Language, field: Field) -> Sentence {
    match field {
        Field::From => w::from(language),
        Field::Subject => w::subject(language),
    }
}

/// The words of a button that solves a problem, also of those that there are only on a computer.
pub fn action(language: Language, action: &Action) -> Sentence {
    match action {
        Action::SignIn { .. } => w::sign_in(language),
        Action::ConnectGmail { .. } => w::connect_gmail_again(language),
        Action::OpenGmail => w::open_gmail(language),
        Action::OpenMail => w::open_mail(language),
        Action::AskMacOs => w::turn_on(language),
        Action::OpenMacSettings => w::open_system_settings(language),
    }
}

/// An address by itself.
pub fn address(language: Language, address: &str) -> Sentence {
    Sentence {
        language,
        pieces: an_address(address).pieces().to_vec(),
    }
}

fn number(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

fn an_address(address: &str) -> Filling {
    Filling::name(address, Of::Address, None).unwrap_or_else(|| Filling::unnamed("?", "?"))
}

fn computer(l: Language, computer: &Computer) -> Filling {
    let id = Some(computer.id.as_str());
    match &computer.mark {
        Some(mark) => Filling::name_with_mark(&computer.name, mark, Of::Computer, id),
        None => Filling::name(&computer.name, Of::Computer, id),
    }
    .unwrap_or_else(|| {
        Filling::unnamed(
            &sentences::text(&w::a_computer(l)),
            &sentences::text(&w::a_computer_first(l)),
        )
    })
}

fn fonso(l: Language, fonso: &Fonso) -> Filling {
    Filling::name(&fonso.name, Of::Fonso, Some(&fonso.id)).unwrap_or_else(|| {
        Filling::unnamed(
            &sentences::text(&w::a_fonso(l)),
            &sentences::text(&w::a_fonso_first(l)),
        )
    })
}

/// Several computers and how many they are, for a sentence that has a form for one and a form for many. `first`: the sentence begins with them.
fn computers<'a>(
    l: Language,
    all: impl IntoIterator<Item = &'a Computer>,
    first: bool,
) -> Option<(Filling, u64)> {
    let names: Vec<Filling> = all
        .into_iter()
        .enumerate()
        .map(|(at, one)| {
            if first && at == 0 && one.name.trim().is_empty() {
                Filling::words(w::a_computer_first(l))
            } else {
                computer(l, one)
            }
        })
        .collect();
    let count = number(names.len());
    Some((Filling::named_list(l, names, 0)?, count))
}

struct Say<'a, 'b, Zone> {
    l: Language,
    clock: &'a Clock<'b, Zone>,
}

impl<Zone: TimeZone> Say<'_, '_, Zone> {
    fn computer(&self, one: &Computer) -> Filling {
        computer(self.l, one)
    }

    fn fonso(&self, one: &Fonso) -> Filling {
        fonso(self.l, one)
    }

    fn list(&self, page: &ListPage) -> ListWords {
        let l = self.l;
        let rows = page.rows.as_deref().unwrap_or_default();
        ListWords {
            title: w::mail(l),
            told: (!rows.is_empty()).then(|| w::told(l, self.fonso(&page.fonso))),
            limit: self.limit(&page.limit, &page.fonso),
            reading: match page.reading {
                Reading::Current => None,
                Reading::Now => page.rows.is_none().then(|| w::reading(l)),
                Reading::Failed => Some(w::read_failed(l)),
                Reading::Since(at) => Some(w::not_checked_since(l, Filling::time(at))),
            },
            note: page.note.as_ref().map(|note| self.note(note, &page.fonso)),
            full: page.full.map(|max| w::at_most_addresses(l, number(max))),
            rows: rows
                .iter()
                .map(|row| self.assigned(row, &page.limit, &page.fonso))
                .collect(),
            empty: page
                .rows
                .as_ref()
                .filter(|rows| rows.is_empty())
                .map(|_| w::none_assigned(l)),
            check_again: self.maybe(page.check_again.as_ref(), &page.fonso),
            try_again: self.maybe(page.try_again.as_ref(), &page.fonso),
            assign: self.button(&page.assign, &page.fonso),
        }
    }

    fn assigned(&self, row: &AssignedRow, limit: &Limit, name: &Fonso) -> AssignedWords {
        let assignment = &row.assignment;
        let mut lines = vec![quiet(self.summary(&assignment.rule))];
        lines.extend(self.problem(assignment, limit, name));
        if assignment.state == Some(Status::Ok) {
            lines.extend(self.last_checked(assignment));
        }
        AssignedWords {
            address: address(self.l, &assignment.mailbox.address),
            lines,
            actions: self.buttons(&row.actions, name),
        }
    }

    fn last_checked(&self, assignment: &Assignment) -> Option<Line> {
        let at = assignment.last_checked?;
        Some(quiet(w::last_checked(self.l, Filling::time(at))))
    }

    /// Whose mail counts, in one line.
    fn summary(&self, rule: &Rule) -> Sentence {
        let l = self.l;
        match (self.senders(rule), self.typed(rule)) {
            (None, None) => w::rule_all(l),
            (Some(from), None) => w::rule_from(l, from),
            (None, Some(subject)) => w::rule_subject(l, subject),
            (Some(from), Some(subject)) => w::rule_both(l, from, subject),
        }
    }

    /// What the rule means, in whole sentences.
    fn means(&self, rule: &Rule, name: &Fonso) -> Sentence {
        let (l, name) = (self.l, self.fonso(name));
        match (self.senders(rule), self.typed(rule)) {
            (None, None) => w::means_all(l, name),
            (Some(from), None) => w::means_from(l, name, from),
            (None, Some(subject)) => w::means_subject(l, name, subject),
            (Some(from), Some(subject)) => w::means_both(l, name, from, subject),
        }
    }

    fn senders(&self, rule: &Rule) -> Option<Filling> {
        Filling::alternatives(
            self.l,
            rule.from.iter().map(|one| one.as_str()),
            Of::Address,
        )
    }

    /// A rule that counts a subject never reads as one that doesn't, also if nothing of the subject can be shown.
    fn typed(&self, rule: &Rule) -> Option<Filling> {
        let subject = rule.subject.as_ref()?;
        Some(Filling::quote(self.l, subject, None).unwrap_or_else(|| Filling::unnamed("?", "?")))
    }

    fn problem(&self, assignment: &Assignment, limit: &Limit, name: &Fonso) -> Option<Line> {
        let l = self.l;
        let on = &assignment.mailbox.computer;
        let there = || self.computer(on);
        let mut tone = Tone::Warning;
        let text = match assignment.state.as_ref()? {
            Status::Ok => return None,
            Status::Pending => self.pending(limit),
            Status::Starting => w::starting(l),
            Status::Unknown => w::unknown(l),
            Status::MailClosed => w::mail_closed(l, there()),
            Status::SignInNeeded(how) => {
                tone = Tone::Stopped;
                match (how, assignment.mailbox.source) {
                    (SignIn::Again { on, .. }, _) => w::sign_in_again(l, self.computer(on)),
                    (SignIn::Removed, Source::AppleMail) => w::mail_lost_account(l, there()),
                    (SignIn::Removed, Source::Gmail) => w::gmail_gone(l),
                }
            }
            Status::LimitReached { resumes: None } => w::limit_reached(l),
            Status::LimitReached { resumes: Some(at) } => self.clock.when(
                l,
                *at,
                w::limit_reached_today,
                w::limit_reached_tomorrow,
                w::limit_reached_later,
            ),
            Status::Unreachable => w::cant_reach(l, there()),
            Status::NotAnswering => w::not_answering(l, there()),
            Status::Missed(gap) => match gap.span {
                Some((from, to)) => w::missed_between(l, Filling::time(from), Filling::time(to)),
                None => w::missed(l),
            },
            Status::FonsoElsewhere(works) => {
                let say = match assignment.mailbox.source {
                    Source::Gmail => w::elsewhere_now_gmail,
                    Source::AppleMail => w::elsewhere_now_apple,
                };
                say(l, there(), self.fonso(name), self.computer(works))
            }
            Status::PermissionMissing(state) => {
                tone = Tone::Stopped;
                match state {
                    _ if !on.here => w::not_allowed(l, there()),
                    Some(PermissionState::Denied) => w::denied_here(l),
                    _ => w::not_allowed_here(l),
                }
            }
            Status::TooOld => w::too_old(l, there()),
            Status::ClockWrong => w::clock_wrong(l, there()),
        };
        Some(Line { text, tone })
    }

    fn pending(&self, limit: &Limit) -> Sentence {
        let l = self.l;
        let (kind, waiting) = first_to_solve(&limit.waiting);
        let first = kind == Some(WaitingFor::Confirmation);
        match (kind, computers(l, waiting, first)) {
            (Some(WaitingFor::Unreachable), Some((all, _))) => w::pending_off(l, all),
            (Some(WaitingFor::Update), Some((all, _))) => w::pending_update(l, all),
            (Some(WaitingFor::Confirmation), Some((all, count))) => {
                w::pending_confirmation(l, all, count)
            }
            _ => w::pending(l),
        }
    }

    /// The amber box.
    fn limit(&self, limit: &Limit, name: &Fonso) -> Option<Sentence> {
        let (kind, waiting) = first_to_solve(&limit.waiting);
        let kind = kind?;
        let (all, count) = computers(self.l, waiting, kind == WaitingFor::Confirmation)?;
        let say = match kind {
            WaitingFor::Unreachable => w::limit_unreachable,
            WaitingFor::Update => w::limit_update,
            WaitingFor::Confirmation => w::limit_confirmation,
        };
        Some(say(self.l, all, count, self.fonso(name)))
    }

    fn note(&self, note: &Note, name: &Fonso) -> Sentence {
        let l = self.l;
        match note {
            Note::Changing => w::changing(l),
            Note::Uncertain => w::uncertain(l),
            Note::ResultUnknown => w::result_unknown(l),
            Note::Refused(refusal) => self.refusal(refusal),
            Note::Conflict(Conflict::AddressChanged) => w::address_changed(l),
            Note::Conflict(Conflict::AssignmentChanged) => w::assignment_changed(l),
            Note::Conflict(Conflict::Ended) => w::assignment_ended(l),
            Note::WhyNot { why, on, source } => self.why_not(why, on, *source, name),
            Note::NotCheckedSince(at) => w::not_checked_since(l, Filling::time(*at)),
        }
    }

    fn refusal(&self, refusal: &Refusal) -> Sentence {
        let l = self.l;
        match refusal {
            Refusal::AddressTaken { owner } => w::taken(l, self.fonso(owner)),
            Refusal::Changed => w::changed(l),
            Refusal::Expired => w::review_ended(l),
            Refusal::NotVerified => w::not_verified(l),
            Refusal::TooMany(max) => w::at_most_addresses(l, number(*max)),
            Refusal::NotAnAddress => w::refused_from(l),
            Refusal::SubjectTooLong(max) => w::at_most_characters(l, number(*max)),
            Refusal::Unreachable(on) => w::refused_unreachable(l, self.computer(on)),
            Refusal::CantReachOthers(on) => w::cant_reach_others(l, self.computer(on)),
            Refusal::TooOld(on) => w::refused_too_old(l, self.computer(on)),
            Refusal::Other => w::refused(l),
        }
    }

    fn pick(&self, page: &PickPage) -> PickWords {
        let l = self.l;
        let mut below = Vec::new();
        if page.is_home_unknown {
            below.push(w::home_unknown(l, self.fonso(&page.fonso)));
        }
        below.extend(page.twice.iter().map(|one| self.twice(one)));
        if let Some((all, count)) = computers(l, &page.not_answering, true) {
            below.push(w::pick_not_answering(l, all, count));
        }
        if let Some((all, count)) = computers(l, &page.mail_closed, false) {
            below.push(w::pick_closed_there(l, all, count));
        }
        if let Some((all, count)) = computers(l, &page.not_allowed, false) {
            below.push(w::pick_not_allowed_there(l, all, count));
        }
        if let Some((all, _)) = computers(l, &page.incomplete, false) {
            below.push(w::pick_incomplete(l, all));
        }
        if page.is_reading {
            below.push(w::reading_addresses(l));
        }
        PickWords {
            title: w::assign_address_title(l),
            search: w::search(l),
            rows: page
                .rows
                .iter()
                .map(|row| PickRowWords {
                    address: address(l, &row.mailbox.address),
                    line: self.pick_line(row, &page.fonso),
                })
                .collect(),
            no_match: (page.has_any && page.rows.is_empty()).then(|| w::no_match(l)),
            below,
            connect: self.button(&page.connect, &page.fonso),
            add_there: page
                .add_there
                .as_ref()
                .map(|on| w::add_there(l, self.computer(on))),
        }
    }

    fn pick_line(&self, row: &PickRow, name: &Fonso) -> Option<Sentence> {
        let l = self.l;
        let on = &row.mailbox.computer;
        if let Some(why) = &row.why_not {
            return Some(self.why_not(why, on, row.mailbox.source, name));
        }
        if let Some(owner) = &row.owner {
            return Some(w::gets_it_now(l, self.fonso(owner)));
        }
        if let Some(account) = row
            .account
            .as_ref()
            .and_then(|account| Filling::name(account, Of::Other, None))
        {
            return Some(w::account_on(l, account, self.computer(on)));
        }
        (row.mailbox.source == Source::AppleMail).then(|| self.computer_alone(on))
    }

    fn computer_alone(&self, on: &Computer) -> Sentence {
        if on.name.trim().is_empty() {
            return w::a_computer_first(self.l);
        }
        Sentence {
            language: self.l,
            pieces: self.computer(on).pieces().to_vec(),
        }
    }

    /// Why an address on this computer can't be taken.
    fn why_not(&self, why: &WhyNot, on: &Computer, source: Source, name: &Fonso) -> Sentence {
        let l = self.l;
        match why {
            WhyNot::Has => w::has_it(l, self.fonso(name)),
            WhyNot::UseGmail | WhyNot::Source(Availability::UseGmail) => w::use_gmail(l),
            WhyNot::UseHome(home) => w::use_home(l, self.computer(home)),
            WhyNot::Elsewhere { home } => {
                let say = match source {
                    Source::Gmail => w::elsewhere_gmail,
                    Source::AppleMail => w::elsewhere_apple,
                };
                say(l, self.computer(on), self.fonso(name), self.computer(home))
            }
            // The reason is the same for all of them and stands once below the list.
            WhyNot::HomeUnknown => self.computer_alone(on),
            WhyNot::Source(availability) => match availability {
                Availability::Twice { .. } => w::twice(l, self.computer(on)),
                Availability::MailClosed => w::pick_mail_closed(l, self.computer(on)),
                Availability::NotReadable => w::pick_not_readable(l),
                Availability::Unreachable => w::pick_unreachable(l, self.computer(on)),
                Availability::TooOld => w::pick_too_old(l, self.computer(on)),
                Availability::NotYet => w::pick_not_yet(l),
                Availability::Available | Availability::UseGmail | Availability::Unknown => {
                    w::pick_unknown(l)
                }
            },
        }
    }

    fn twice(&self, one: &Twice) -> Sentence {
        let l = self.l;
        let on = self.computer(&one.computer);
        let name = one
            .name
            .as_ref()
            .and_then(|name| Filling::quote(l, name, None));
        match (name, one.count) {
            (Some(name), 2) => w::twice_two(l, on, name),
            (Some(name), count) => w::twice_many(l, on, number(count), name),
            (None, _) => w::twice_other(l, on),
        }
    }

    fn rule(&self, page: &RulePage) -> RuleWords {
        let l = self.l;
        let name = &page.fonso;
        let mut below = Vec::new();
        if let Some(on) = &page.only_while_open {
            below.push(w::only_while_open(l, self.computer(on)));
        }
        if let Some(at) = page.limit.as_ref().and_then(|limit| limit.from_ms) {
            below.push(self.clock.when(
                l,
                at,
                w::limit_starts_today,
                w::limit_starts_tomorrow,
                w::limit_starts_later,
            ));
        }
        below.extend(computers(l, &page.also_on, false).map(|(all, _)| w::also_on(l, all)));
        if page.is_wider {
            below.push(w::wider(l));
        }
        RuleWords {
            title: if page.is_new {
                w::assign_to(l, self.fonso(name))
            } else {
                w::mail(l)
            },
            address: address(l, &page.mailbox.address),
            not_counted: page.not_counted.as_ref().map(|one| self.not_counted(one)),
            status: page
                .assignment
                .as_ref()
                .map(|one| self.status(one, &page.confirmation, name))
                .unwrap_or_default(),
            actions: self.buttons(&page.actions, name),
            moves_from: page
                .moves_from
                .as_ref()
                .map(|owner| w::moves_from(l, self.fonso(owner))),
            limit: page
                .limit
                .as_ref()
                .and_then(|limit| self.limits(limit, name)),
            receiving: w::receiving(l),
            what_counts: self.button(&page.what_counts, name),
            from: page
                .from
                .as_ref()
                .map(|from| self.field(Field::From, from.issue.as_ref())),
            add_address: w::add_address(l),
            remove_addresses: page
                .from
                .iter()
                .flat_map(|from| &from.addresses)
                .map(|one| w::remove_address(l, an_address(one)))
                .collect(),
            subject: page
                .subject
                .as_ref()
                .map(|subject| self.field(Field::Subject, subject.issue.as_ref())),
            add_rule: (!page.missing.is_empty()).then(|| w::add_rule(l)),
            missing: page.missing.iter().map(|one| field(l, *one)).collect(),
            means: self.means(&page.rule, name),
            below,
            note: page.note.as_ref().map(|note| self.note(note, name)),
            check_again: self.maybe(page.check_again.as_ref(), name),
            main: self.maybe(page.main.as_ref(), name),
            scroll: page
                .main
                .as_ref()
                .filter(|_| page.boxes.is_some())
                .map(|main| match main.press {
                    Press::Move => w::scroll_to_move(l),
                    Press::Save => w::scroll_to_save(l),
                    _ => w::scroll_to_assign(l),
                }),
            verify: page
                .main
                .as_ref()
                .filter(|main| main.checks)
                .map(|_| w::verify(l)),
            unassign: self.maybe(page.unassign.as_ref(), name),
        }
    }

    fn not_counted(&self, one: &crate::page::NotCounted) -> Heading {
        approval_words::standing::verify(one.why, &one.computer.name, one.device, self.l)
    }

    /// How an assigned address stands, on its own page.
    fn status(&self, assignment: &Assignment, limit: &Limit, name: &Fonso) -> Vec<Line> {
        let mut lines = Vec::new();
        lines.extend(self.problem(assignment, limit, name));
        // Beside these, a time would say that it's fine.
        let says_time = !matches!(
            assignment.state,
            Some(
                Status::Pending
                    | Status::LimitReached { .. }
                    | Status::Missed(_)
                    | Status::FonsoElsewhere(_)
            )
        );
        if says_time {
            let checked = self.last_checked(assignment);
            let less = checked.is_some() && assignment.checks_less_often;
            lines.extend(checked);
            lines.extend(less.then(|| quiet(w::less_often(self.l))));
        }
        lines
    }

    fn limits(&self, limit: &AccessLimit, name: &Fonso) -> Option<(Sentence, Sentence)> {
        let has = |source| limit.to.contains(&source);
        let say = match (has(Source::Gmail), has(Source::AppleMail)) {
            (true, true) => w::limits_both,
            (true, false) => w::limits_gmail,
            (false, true) => w::limits_apple,
            (false, false) => return None,
        };
        Some((
            say(self.l, self.fonso(name)),
            w::limits_not(self.l, self.fonso(name)),
        ))
    }

    fn field(&self, which: Field, issue: Option<&Issue>) -> FieldWords {
        let l = self.l;
        let label = field(l, which);
        FieldWords {
            issue: issue.map(|issue| match issue {
                Issue::Invalid(Invalid::From) => w::invalid_from(l),
                Issue::Invalid(Invalid::TooMany(max)) => w::at_most_addresses(l, number(*max)),
                Issue::Invalid(Invalid::SubjectTooLong(max)) => {
                    w::at_most_characters(l, number(*max))
                }
                Issue::Refused(refusal) => self.refusal(refusal),
            }),
            remove: w::remove_rule(l, Filling::words(label.clone())),
            label,
        }
    }

    fn unassign(&self, page: &UnassignPage) -> UnassignWords {
        let l = self.l;
        let name = &page.fonso;
        let mut texts = vec![w::unassign_text(l, self.fonso(name))];
        if let Some(on) = &page.hears_later {
            texts.push(w::hears_later(l, self.computer(on)));
        }
        UnassignWords {
            title: w::unassign_title(l, an_address(&page.mailbox.address)),
            texts,
            not_counted: page.not_counted.as_ref().map(|one| self.not_counted(one)),
            note: page.note.as_ref().map(|note| self.note(note, name)),
            check_again: self.maybe(page.check_again.as_ref(), name),
            unassign: self.maybe(page.unassign.as_ref(), name),
            cancel: self.button(&page.cancel, name),
        }
    }

    fn maybe(&self, button: Option<&Button>, name: &Fonso) -> Option<Sentence> {
        button.map(|button| self.button(button, name))
    }

    fn buttons(&self, all: &[Button], name: &Fonso) -> Vec<Sentence> {
        all.iter().map(|one| self.button(one, name)).collect()
    }

    fn button(&self, button: &Button, name: &Fonso) -> Sentence {
        let l = self.l;
        match button.press {
            Press::AssignAddress => w::assign_address(l),
            // The whole row is this button, and it has no words of its own.
            Press::Open => Sentence {
                language: l,
                pieces: Vec::new(),
            },
            Press::Assign => w::assign(l),
            Press::LimitAndAssign => w::limit_and_assign(l),
            Press::Move => w::move_to(l, self.fonso(name)),
            Press::Save => w::save(l),
            Press::AskUnassign => w::unassign_ask(l),
            Press::Unassign => w::unassign(l),
            Press::Cancel => w::cancel(l),
            Press::SignIn => w::sign_in(l),
            Press::ConnectGmail => w::connect_gmail_again(l),
            Press::OpenGmail => w::open_gmail(l),
            Press::Checked => w::checked(l),
            Press::ConnectAccount => w::connect_account(l),
            Press::WhatCounts => w::what_counts(l),
            Press::CheckAgain => w::check_again(l),
            Press::TryAgain => w::try_again(l),
        }
    }
}

fn quiet(text: Sentence) -> Line {
    Line {
        text,
        tone: Tone::Quiet,
    }
}

/// What gives the person the first useful thing to do, with all computers that wait for the same.
fn first_to_solve(waiting: &[Waiting]) -> (Option<WaitingFor>, Vec<&Computer>) {
    let kind = waiting.iter().map(|one| one.for_what).min();
    let all = waiting
        .iter()
        .filter(|one| Some(one.for_what) == kind)
        .map(|one| &one.computer)
        .collect();
    (kind, all)
}
