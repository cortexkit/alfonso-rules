//! What the pages say, in the six languages of the apps.
//!
//! Each function turns one of the values of this crate into finished [`Sentence`]s with the same parts, and the app draws their pieces. Names are
//! pieces of their own, so that nobody can choose a name that reads as a part of a sentence.

use chrono::{NaiveDate, TimeZone};
use sentences::{Filling, Language, Millis, Of, Sentence, Where};

use crate::{
    After, BotPage, Button, Code, Computer, Device, Fonso, GitHubPage, Offer, Page, PersonRow,
    Place, Private, Question, Row, SavedToken, Service, Setup, Standing, StayBehind, Step,
    behind::GitHubNote,
    button::{About, Label, Who},
    change::Told,
    chats::{Role, State},
    github::{Login, WhyNot},
    page::{Attention, Note, Says, Silent, Writers},
    private::Name,
    setup::{Trouble, What},
};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use generated::links as w;

/// Now, and where the person is. They decide whether somebody has written today.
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
}

/// A Fonso inside a sentence. Without a name it's called “Fonso”, which fits wherever a name does.
fn fonso_in(id: &str, name: &Private) -> Filling {
    Filling::name(name, Of::Fonso, Some(id)).unwrap_or_else(|| Filling::unnamed("Fonso", "Fonso"))
}

fn named(fonso: &Fonso) -> Filling {
    fonso_in(&fonso.id, &fonso.name)
}

/// A computer inside a sentence. For one without a name each sentence has a form of its own, and the empty words never stand anywhere.
fn computer_in(computer: &Computer) -> Filling {
    Filling::name(&computer.name, Of::Computer, Some(&computer.id))
        .unwrap_or_else(|| Filling::unnamed("", ""))
}

/// The computer on which the Fonso lives, for a sentence that says “this computer” there. On every other device that would be another one.
fn its_computer(fonso: &Fonso) -> Where {
    match fonso.device {
        Device::ItsComputer => Where::Here,
        Device::OtherComputer | Device::Phone => Where::On(computer_in(&fonso.computer)),
    }
}

/// Something that is called the same in every language.
fn plain(text: &str, of: Of) -> Filling {
    Filling::name(text, of, None).unwrap_or_else(|| Filling::unnamed("…", "…"))
}

fn service_in(service: Service) -> Filling {
    plain(service.name(), Of::Other)
}

const fn place_name(place: Place) -> &'static str {
    match place {
        Place::GitHub => "GitHub",
        Place::Chat(service) => service.name(),
    }
}

fn login_in(login: &Login) -> Filling {
    plain(login.as_str(), Of::Address)
}

/// Words that are already finished, as a sentence.
fn alone(l: Language, value: &Filling) -> Sentence {
    Sentence {
        language: l,
        pieces: value.pieces().to_vec(),
    }
}

/// Where a bot can be, as it's called on its row.
#[must_use]
pub fn place(language: Language, place: Place) -> Sentence {
    alone(language, &plain(place_name(place), Of::Other))
}

/// The page in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageWords {
    /// The title, and the name of the page where a Fonso's pages are listed.
    pub title: Sentence,
    /// The words of [`Page::rows`].
    pub rows: Vec<RowWords>,
    /// The heading above [`Page::not_linked`]. `None` if nothing stands below it.
    pub not_linked: Option<Sentence>,
    /// The words of [`Page::not_linked`].
    pub offers: Vec<OfferWords>,
    /// What can't be read, each on a line of its own.
    pub trouble: Vec<Sentence>,
    /// The last line.
    pub below: Sentence,
    /// What needs the person, in the color of a warning. Not on this page, but at the end of the row that leads to it, beside or in place of
    /// [`Page::count`]. Only one thing stands there: that bots are switched off since a restore, otherwise how many people wait for a yes. `None` if
    /// it's neither. What else a bot needs stands only on its own row, and a bot on GitHub that the person has switched off needs nothing.
    pub needs_you: Option<Sentence>,
}

/// A bot of the Fonso, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowWords {
    /// Where it is.
    pub name: Sentence,
    /// How it is.
    pub says: Sentence,
    /// At the end of the row, in the color of a warning.
    pub attention: Option<Sentence>,
}

/// A place without a bot, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferWords {
    /// Where.
    pub name: Sentence,
    /// What a bot does there.
    pub says: Sentence,
    /// Below that.
    pub note: Option<Sentence>,
    /// The words of [`Offer::connect`].
    pub connect: Option<Sentence>,
}

/// The page “Bot links”.
#[must_use]
pub fn page(language: Language, page: &Page) -> PageWords {
    let l = language;
    let silent = page.silent.iter().map(|silent| match silent {
        Silent::AllChats => w::silent_chats(l),
        Silent::One(place) => w::silent_one(l, plain(place_name(*place), Of::Other)),
    });
    let newer = page.needs_newer.then(|| w::newer(l));
    PageWords {
        title: w::title(l),
        rows: page
            .rows
            .iter()
            .map(|one| row(l, one, &page.fonso))
            .collect(),
        not_linked: (!page.not_linked.is_empty()).then(|| w::not_linked(l)),
        offers: page
            .not_linked
            .iter()
            .map(|one| offer(l, one, &page.fonso))
            .collect(),
        trouble: silent.chain(newer).collect(),
        below: w::below(l, named(&page.fonso)),
        needs_you: needs_you(l, page),
    }
}

fn needs_you(l: Language, page: &Page) -> Option<Sentence> {
    let mut off = page.rows.iter().filter_map(|row| match row.says {
        Says::OffSinceRestore(service) => Some(service),
        _ => None,
    });
    if let Some(first) = off.next() {
        let count = 1 + off.count() as u64;
        return Some(w::bots_off(l, count, service_in(first)));
    }
    (page.waiting > 0).then(|| w::people_wait(l, page.waiting))
}

fn row(l: Language, row: &Row, fonso: &Fonso) -> RowWords {
    RowWords {
        name: place(l, row.place),
        says: says(l, &row.says, fonso),
        attention: row.attention.map(|attention| match attention {
            Attention::ShowItsYou => w::show_its_you(l),
            Attention::PeopleWait(count) => w::people_wait(l, count),
            Attention::AnswerWaits => w::answer_waits(l),
        }),
    }
}

fn offer(l: Language, offer: &Offer, fonso: &Fonso) -> OfferWords {
    OfferWords {
        name: place(l, offer.place),
        says: says(l, &offer.says, fonso),
        note: offer.note.map(|note| match note {
            Note::SetUpThere => w::set_up_there(l, computer_in(&fonso.computer)),
            Note::VaultSilent => w::vault_silent(l),
        }),
        connect: offer.connect.as_ref().map(|one| button(l, one)),
    }
}

fn says(l: Language, says: &Says, fonso: &Fonso) -> Sentence {
    match says {
        Says::WritesAs(login, count) => w::writes_as(l, *count, login_in(login)),
        Says::WritesUnheard(login) => w::writes_unheard(l, login_in(login)),
        Says::WaitsForAnswer => w::waits_for_answer(l),
        Says::BeingSetUp => w::being_set_up(l),
        Says::Unfinished => w::unfinished(l),
        Says::NowhereToWrite(login) => w::nowhere_to_write(l, login_in(login)),
        Says::SwitchedOff => w::switched_off(l),
        Says::Moves => w::moves(l, named(fonso)),
        Says::CanHaveOne(place) => match place {
            Place::GitHub => w::offer_github(l, named(fonso)),
            Place::Chat(Service::Slack) => w::offer_slack(l, named(fonso)),
            Place::Chat(Service::Discord) => w::offer_discord(l, named(fonso)),
            Place::Chat(Service::Telegram) => w::offer_telegram(l, named(fonso)),
        },
        Says::WritesAsYou => w::offer_github_as_you(l),
        Says::InWorkspace(name) => match workspace_in(name.as_ref()) {
            Some(workspace) => w::in_workspace(l, named(fonso), workspace),
            None => w::in_your_workspace(l, named(fonso)),
        },
        Says::WhoCanWrite(handle, writers) => match handle.handle() {
            Some(bot) => who_can_write(l, bot, *writers),
            None => w::connected(l),
        },
        Says::OnServers(count) => w::on_servers(l, *count),
        Says::State(service, state) => in_state(l, *service, *state),
        Says::OffSinceRestore(_) => w::off_since_restore(l),
        Says::NeedsNewer => w::needs_newer(l),
    }
}

fn workspace_in(name: Option<&Name>) -> Option<Filling> {
    Filling::name(name?.shown()?, Of::Other, None)
}

fn who_can_write(l: Language, bot: Filling, writers: Writers) -> Sentence {
    match writers {
        Writers::NotKnown => alone(l, &bot),
        Writers::Nobody => w::nobody(l, bot),
        Writers::OnlyYou => w::only_you(l, bot),
        Writers::YouAnd(count) => w::you_and(l, bot, count),
        Writers::Others(count) => w::others(l, bot, count),
    }
}

fn in_state(l: Language, service: Service, state: State) -> Sentence {
    match state {
        State::Connected => w::connected(l),
        State::Starting => w::starting(l),
        State::Reconnecting => w::reconnecting(l, service_in(service)),
        State::ServiceUnreachable => w::service_unreachable(l, service_in(service)),
        State::VaultUnavailable => w::bot_vault_silent(l),
        State::ConnectedElsewhere => w::connected_elsewhere(l),
        State::NotInAServer => w::not_in_a_server(l),
        State::ApprovalInSlack => w::approval_in_slack(l),
        State::MessageContentOff => w::message_content_off(l),
        State::CreateUnknown => w::create_unknown(l),
        State::TokenRefused => w::token_refused(l, service_in(service)),
        State::TokenMissing => w::token_missing(l),
        State::FonsoGone => w::fonso_gone(l),
        State::AppDeleted => w::app_deleted(l),
        State::Stopped => w::bot_stopped(l),
        State::SwitchedOff => w::came_back(l),
        State::Unknown => w::needs_newer(l),
    }
}

/// The text of a button.
#[must_use]
pub fn button(language: Language, button: &Button) -> Sentence {
    let l = language;
    match &button.label {
        Label::Connect => w::connect_open(l),
        Label::ConnectNow => w::connect(l),
        Label::OpenGitHub => w::open_github(l),
        Label::OpenService(service) => w::open_service(l, service_in(*service)),
        Label::OpenBotFather => w::open_botfather(l),
        Label::ChooseServer => w::choose_server(l),
        Label::GoOnInSlack => w::go_on_in_slack(l),
        Label::ShowRequest => w::show_request(l),
        Label::Continue => w::go_on(l),
        Label::ChooseRepositories => w::choose_repositories(l),
        Label::SwitchOn => w::switch_on(l),
        Label::ThisIsMe => w::this_is_me(l),
        Label::AskNotMe => w::not_me_open(l),
        Label::NotMe => w::not_me(l),
        Label::AllowFor(name) => w::allow_for(l, fonso_in("", name)),
        Label::AllowForAll(service) => w::allow_for_all(l, service_in(*service)),
        Label::Ignore => w::ignore(l),
        Label::Remove => w::remove(l),
        Label::AskRemovePerson => w::remove_open(l),
        Label::AskRemoveBot => w::remove_bot_open(l),
        Label::AskStopSetup => w::stop_open(l),
        Label::StopSetup => w::stop(l),
        Label::GiveTo(name) => w::give_to(l, fonso_in("", name)),
    }
}

/// “Verify it's you”, for the app's sign on a button with [`Button::asks_check`].
#[must_use]
pub fn verify(language: Language) -> Sentence {
    w::verify(language)
}

/// The button that closes a question or the page that connects a bot.
#[must_use]
pub fn cancel(language: Language) -> Sentence {
    w::cancel(language)
}

/// The button that opens the list of the other Fonsos, for [`BotPage::give_to`].
#[must_use]
pub fn give_away(language: Language) -> Sentence {
    w::give_open(language)
}

/// The page behind a bot, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BotWords {
    /// What the bot is or what it needs, on top.
    pub says: Sentence,
    /// Below that: “Connected”. `None` if [`BotWords::says`] says how it stands.
    pub state: Option<Sentence>,
    /// The heading above the people. `None` if none of them stand there.
    pub heading: Option<Sentence>,
    /// Below the heading and above the people.
    pub above: Vec<Sentence>,
    /// The words of [`BotPage::people`].
    pub people: Vec<PersonWords>,
    /// Opens [`BotPage::ignored`]. `None` if nobody is ignored.
    pub ignored: Option<Sentence>,
    /// The words of [`BotPage::ignored`].
    pub ignored_people: Vec<PersonWords>,
    /// Below the people: what happens with everybody else.
    pub below: Option<Sentence>,
}

/// Somebody, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonWords {
    /// Who it is. Somebody who waits has the handle in front.
    pub name: Sentence,
    /// The handle, where it isn't in [`PersonWords::name`]. Quiet, beside or below the name.
    pub handle: Option<Sentence>,
    /// Below the name.
    pub says: Sentence,
    /// Below that, in the color of a warning.
    pub warnings: Vec<Sentence>,
}

/// The page behind a bot on Slack, Discord or Telegram.
#[must_use]
pub fn bot<Zone: TimeZone>(
    language: Language,
    page: &BotPage,
    clock: &Clock<'_, Zone>,
) -> BotWords {
    let l = language;
    let is_connected = page.state == State::Connected;
    let has_people = !page.people.is_empty() || !page.ignored.is_empty();
    let rows = |rows: &[PersonRow]| -> Vec<PersonWords> {
        let all = rows.iter();
        all.map(|row| person(l, row, &page.fonso, page.service, clock))
            .collect()
    };
    let above = [
        page.nobody_yet
            .then(|| w::nobody_yet(l, named(&page.fonso))),
        page.only_owner_asks
            .then(|| w::only_you_ask(l, named(&page.fonso))),
        page.hides_people.then(|| w::newer(l)),
    ];
    let says = says(l, &page.says, &page.fonso);
    BotWords {
        state: Some(w::connected(l)).filter(|state| is_connected && *state != says),
        says,
        heading: (is_connected || has_people)
            .then(|| w::who_can_write(l, named(&page.fonso), service_in(page.service))),
        above: above.into_iter().flatten().collect(),
        people: rows(&page.people),
        ignored: (!page.ignored.is_empty())
            .then(|| w::ignored_people(l, page.ignored.len() as u64)),
        ignored_people: rows(&page.ignored),
        below: is_connected
            .then(|| w::everybody_else(l, named(&page.fonso), service_in(page.service))),
    }
}

/// Somebody inside a sentence: the handle first for a stranger, otherwise the name.
fn who_in(l: Language, who: &Who) -> Filling {
    let name = who.name.as_ref().map(|name| Name::new(name));
    let name = name.and_then(|name| name.filling());
    let handle = who.handle.as_ref().map(|handle| Name::new(handle));
    let handle = handle.and_then(|handle| handle.handle());
    match (handle, name) {
        (Some(handle), Some(name)) if who.is_stranger => {
            Filling::words(w::handle_and_name(l, handle, name))
        }
        (_, Some(name)) => name,
        (Some(handle), None) => handle,
        (None, None) => Filling::unnamed(
            &sentences::text(&w::unnamed_person_within(l)),
            &sentences::text(&w::unnamed_person(l)),
        ),
    }
}

fn handle_of(l: Language, who: &Who) -> Option<Sentence> {
    let handle = Name::new(who.handle.as_ref()?).handle()?;
    Some(alone(l, &handle))
}

fn person<Zone: TimeZone>(
    l: Language,
    row: &PersonRow,
    fonso: &Fonso,
    service: Service,
    clock: &Clock<'_, Zone>,
) -> PersonWords {
    let is_owner = row.role == Role::Owner;
    let nameless = row.who.name.is_none() && row.who.handle.is_none();
    let name = match who_in(l, &row.who) {
        _ if row.who.is_stranger && row.who.name.is_none() => somebody_on(l, &row.who, service),
        _ if nameless && is_owner => w::unnamed_you(l),
        _ if nameless => w::unnamed_person(l),
        who if is_owner => w::name_you(l, who),
        who => alone(l, &who),
    };
    let says = match row.role {
        Role::Owner if row.owner_requests => w::counts_as_yours(l, named(fonso)),
        Role::Owner => w::sees_its_you(l, named(fonso)),
        Role::Allowed => match (row.is_for_all, row.since) {
            (true, Some(at)) => w::allowed_all_since(l, at),
            (true, None) => w::allowed_all(l),
            (false, Some(at)) => w::allowed_since(l, at),
            (false, None) => w::allowed(l),
        },
        Role::Waiting => wrote(l, fonso, row.since, clock),
        Role::Ignored => w::ignored(l),
    };
    let is_waiting = row.role == Role::Waiting;
    let warnings = [
        (row.other_workspace && service == Service::Slack).then(|| w::other_workspace(l)),
        (is_waiting && row.who.handle.is_none() && row.who.name.is_some())
            .then(|| w::name_is_free(l)),
    ];
    PersonWords {
        name,
        // Without a name the handle stands in its place already.
        handle: handle_of(l, &row.who).filter(|_| !row.who.is_stranger && row.who.name.is_some()),
        says,
        warnings: warnings.into_iter().flatten().collect(),
    }
}

/// Somebody who isn't allowed and has no name that can be seen, perhaps because Slack hasn't sent it yet.
fn somebody_on(l: Language, who: &Who, service: Service) -> Sentence {
    let somebody = w::somebody_on(l, service_in(service));
    let handle = who.handle.as_ref().map(|handle| Name::new(handle));
    match handle.and_then(|handle| handle.handle()) {
        Some(handle) => w::handle_and_name(l, handle, Filling::words(somebody)),
        None => somebody,
    }
}

fn wrote<Zone: TimeZone>(
    l: Language,
    fonso: &Fonso,
    since: Option<Millis>,
    clock: &Clock<'_, Zone>,
) -> Sentence {
    let days = since.and_then(|at| Some((clock.day(at)?, clock.day(clock.now)?)));
    match (days, since) {
        (Some((then, now)), _) if then == now => w::wrote_today(l, named(fonso)),
        (Some((then, now)), _) if then.succ_opt() == Some(now) => {
            w::wrote_yesterday(l, named(fonso))
        }
        // A day that is still to come is a clock that's wrong, so none stands there.
        (Some((then, now)), Some(at)) if then < now => w::wrote_on(l, at, named(fonso)),
        _ => w::wrote(l, named(fonso)),
    }
}

/// The page behind the bot on GitHub, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitHubWords {
    /// How the bot is.
    pub says: Sentence,
    /// Below that: where it goes on, or what comes in a moment.
    pub note: Option<Sentence>,
    /// A line for each repository that the bot can't have, with the reason.
    pub refused: Vec<Sentence>,
}

/// The page behind the bot on GitHub.
#[must_use]
pub fn github(language: Language, page: &GitHubPage) -> GitHubWords {
    let l = language;
    let computer = || computer_in(&page.fonso.computer);
    let refused = page.refused.iter().map(|one| {
        let repository = plain(&one.repository, Of::Address);
        match one.why {
            WhyNot::Declined => w::refused_declined(l, repository),
            WhyNot::OtherFonso => w::refused_other_fonso(l, repository),
            WhyNot::Expired => w::refused_expired(l, repository),
            WhyNot::Terminal => w::refused_for_good(l, repository),
            WhyNot::Other => w::refused_now(l, repository),
        }
    });
    GitHubWords {
        says: says(l, &page.says, &page.fonso),
        note: page.note.map(|note| match note {
            GitHubNote::GoOnThere => w::go_on_there(l, computer()),
            GitHubNote::ChooseThere => w::choose_there(l, computer()),
            GitHubNote::RequestComes => w::request_comes(l),
        }),
        refused: refused.collect(),
    }
}

/// The page that connects a bot, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupWords {
    /// The title.
    pub title: Sentence,
    /// Above the steps: why it can't go on by itself.
    pub trouble: Option<Sentence>,
    /// The words of [`Setup::steps`].
    pub steps: Vec<StepWords>,
    /// Who the service thinks the person is, beside the button in [`Setup::you`].
    pub you: Option<Sentence>,
}

/// A step, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepWords {
    /// What is done.
    pub title: Sentence,
    /// How.
    pub how: Option<Sentence>,
    /// Quiet, below that.
    pub hint: Option<Sentence>,
    /// The fields of the vault's form, in the order of [`Form::fields`](crate::Form::fields). Empty if there's only one, which the title names, and if
    /// nothing can be pasted now.
    pub fields: Vec<FieldWords>,
}

/// A field for a token, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldWords {
    /// What goes in.
    pub name: Sentence,
    /// Where the person finds it.
    pub place: Sentence,
}

/// The page that connects a bot.
#[must_use]
pub fn setup(language: Language, setup: &Setup) -> SetupWords {
    let l = language;
    SetupWords {
        title: w::connect_title(l, service_in(setup.service)),
        trouble: setup.trouble.map(|trouble| match trouble {
            Trouble::Bot(state) => in_state(l, setup.service, state),
            Trouble::WorkspaceRefused => w::workspace_refused(l),
            Trouble::VaultSilent => w::vault_silent(l),
        }),
        steps: setup.steps.iter().map(|one| step(l, one, setup)).collect(),
        you: setup.you.as_ref().map(|row| {
            // The handle belongs to one account, and a name can be anybody's.
            let handle = row.who.handle.as_ref();
            let handle = handle.and_then(|handle| Name::new(handle).handle());
            w::now_you(l, handle.unwrap_or_else(|| who_in(l, &row.who)))
        }),
    }
}

fn step(l: Language, step: &Step, setup: &Setup) -> StepWords {
    let service = setup.service;
    let fonso = || named(&setup.fonso);
    let mut hint = None;
    let mut fields = Vec::new();
    let (title, how) = match (&step.what, service) {
        (What::Make, Service::Telegram) => (w::make_telegram(l), Some(w::make_telegram_how(l))),
        (What::Make, Service::Discord) => (w::make_discord(l), Some(w::make_discord_how(l))),
        (What::Make, Service::Slack) => {
            let is_open = step.standing == Standing::Now;
            hint = (is_open && setup.fonso.device == Device::Phone)
                .then(|| w::easier_on_a_computer(l));
            (w::make_slack(l), Some(w::make_slack_how(l)))
        }
        (What::Paste, Service::Slack) => {
            if step.standing == Standing::Now {
                fields = three_fields(l);
            }
            (w::paste_tokens(l), Some(w::paste_tokens_how(l)))
        }
        (What::Paste, _) => (w::paste_token(l), Some(w::paste_token_how(l))),
        (What::OwnBot(workspace), _) => (own_bot(l, fonso(), workspace.as_ref()), None),
        (What::Approval(workspace), _) => (
            own_bot(l, fonso(), workspace.as_ref()),
            Some(w::approval_in_slack(l)),
        ),
        (What::Server, _) => (w::choose_server(l), Some(w::choose_server_how(l, fonso()))),
        (What::ShowMe, Service::Telegram) => (w::show_me(l), Some(w::show_me_telegram(l, fonso()))),
        (What::ShowMe, _) => (
            w::show_me(l),
            Some(w::show_me_code(l, fonso(), service_in(service))),
        ),
    };
    StepWords {
        title,
        how,
        hint,
        fields,
    }
}

fn own_bot(l: Language, fonso: Filling, workspace: Option<&Name>) -> Sentence {
    match workspace_in(workspace) {
        Some(workspace) => w::own_bot(l, fonso, workspace),
        None => w::own_bot_unnamed(l, fonso),
    }
}

fn three_fields(l: Language) -> Vec<FieldWords> {
    let all = [
        (w::user_token(l), w::user_token_where(l)),
        (w::bot_token(l), w::bot_token_where(l)),
        (w::app_token(l), w::app_token_where(l)),
    ];
    all.into_iter()
        .map(|(name, place)| FieldWords { name, place })
        .collect()
}

/// What stands beside the code of “This is me”.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeWords {
    /// What to do with it. Also on Telegram if the chat couldn't be opened.
    pub how: Sentence,
    /// How long it's still good. The time counts down on the app's steady clock.
    pub until: Sentence,
}

/// Beside the code of “This is me”, as long as [`Code::is_good`].
#[must_use]
pub fn code(language: Language, code: &Code, fonso: &Fonso, service: Service) -> CodeWords {
    CodeWords {
        how: w::show_me_code(language, named(fonso), service_in(service)),
        until: w::code_until(language, code.until),
    }
}

/// A question, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionWords {
    /// What is asked.
    pub title: Sentence,
    /// What happens then, and what doesn't.
    pub text: Sentence,
    /// The words of [`Question::yes`].
    pub yes: Sentence,
    /// The other button.
    pub no: Sentence,
}

/// A question before something goes.
#[must_use]
pub fn question(language: Language, question: &Question) -> QuestionWords {
    let l = language;
    let on = || service_in(question.service);
    let fonso = || named(&question.fonso);
    let is_slack = question.service == Service::Slack;
    let (title, text) = match &question.about {
        About::RemoveBot => (
            w::remove_bot_title(l, fonso(), on()),
            if is_slack {
                w::remove_from_slack(l, fonso())
            } else {
                w::remove_from_other(l, fonso(), on())
            },
        ),
        About::RemoveUnclearBot => (
            w::remove_bot_title(l, fonso(), on()),
            w::remove_unclear(l, fonso()),
        ),
        About::RemoveRestoredBot => (
            w::remove_bot_title(l, fonso(), on()),
            if is_slack {
                w::remove_restored_slack(l, its_computer(&question.fonso))
            } else {
                w::remove_restored_other(l, its_computer(&question.fonso))
            },
        ),
        About::StopSetup => (
            w::stop_title(l, fonso(), on()),
            if is_slack {
                w::stop_in_slack(l)
            } else {
                w::stop_in_other(l, on())
            },
        ),
        About::NotMe => (w::not_me_title(l, on()), w::not_me_text(l, on())),
        About::AllowAll(who) => (
            w::allow_all_title(l, on()),
            w::allow_all_text(l, on(), who_in(l, who)),
        ),
        About::RemoveOfAll(who) => (
            w::remove_of_all_title(l, fonso(), who_in(l, who)),
            w::remove_of_all_text(l, on(), who_in(l, who)),
        ),
        About::GiveTo(other) => (
            w::give_title(l, fonso(), fonso_in("", other), on()),
            w::give_text(l, fonso(), fonso_in("", other)),
        ),
    };
    QuestionWords {
        title,
        text,
        yes: button(l, &question.yes),
        no: w::cancel(l),
    }
}

/// What to say after a press. Empty if the page says it all by itself. Each sentence can stand on a line of its own.
#[must_use]
pub fn after(language: Language, after: &After) -> Vec<Sentence> {
    let told = after.says.iter();
    told.map(|told| tell(language, *told, after)).collect()
}

fn tell(l: Language, told: Told, after: &After) -> Sentence {
    let change = &after.change;
    let on = || service_in(change.service());
    let fonso = || named(change.fonso());
    let computer = || computer_in(&change.fonso().computer);
    match told {
        Told::NotSent => w::not_sent(l),
        Told::NoAnswer => w::no_answer(l),
        Told::StartedGoesOn => w::started_goes_on(l),
        Told::ErasePending => match change.taken_away() {
            Some((who, true)) => w::erase_pending(l, fonso(), who_in(l, who)),
            Some((who, false)) => w::erase_pending_all(l, on(), who_in(l, who)),
            None => w::started_goes_on(l),
        },
        Told::TokenStays => w::token_stays(l),
        Told::TokenMayStay => w::token_may_stay(l),
        Told::OnlyPaired => w::only_paired(l, computer()),
        Told::NotVerified => w::not_verified(l),
        Told::BadRequest => w::bad_request(l),
        Told::Gone => w::gone(l),
        Told::FonsoUnknown => w::fonso_unknown(l, computer()),
        Told::ConnectedAlready => w::connected_already(l),
        Told::TokenRefused if change.has_three_tokens() => w::new_tokens_refused(l, on()),
        Told::TokenRefused if change.pastes() => w::new_token_refused(l, on()),
        Told::TokenRefused => w::token_refused(l, on()),
        Told::WorkspaceRefused => w::workspace_refused(l),
        Told::TokenMissing if change.has_three_tokens() => w::new_tokens_missing(l),
        Told::TokenMissing if change.pastes() => w::new_token_missing(l),
        Told::TokenMissing => w::token_missing(l),
        Told::VaultSilent => w::press_vault_silent(l),
        Told::ServiceUnreachable => w::press_unreachable(l, on()),
        Told::OneFonsoPerApp => w::one_fonso_per_app(l),
        Told::NoWorkspace => w::no_workspace(l),
        Told::PersonChanged => w::person_changed(l),
        Told::BotIsOff => w::bot_is_off(l),
        Told::OwnerIsForAll => w::owner_is_for_all(l, on()),
        Told::StoreDamaged => w::store_damaged(l, computer()),
        Told::Unknown => w::did_not_work(l),
    }
}

/// After a bot was removed, when its entry in the vault couldn't be deleted.
#[must_use]
pub fn token_left(language: Language) -> Sentence {
    w::bot_gone_token_left(language)
}

/// What stands above the button that deletes a bot's token from the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeletingToken {
    /// What goes with it, or what uses it. In bold.
    pub goes: Sentence,
    /// What that means, and how a bot comes back. `None` if there's nothing more to say.
    pub then: Option<Sentence>,
}

/// Before a bot's token is deleted from the vault under “Sign-ins & keys”.
#[must_use]
pub fn deleting_token(language: Language, token: &SavedToken) -> DeletingToken {
    let l = language;
    let service = || service_in(token.service);
    let Some(bot) = &token.bot else {
        let goes = match token.service {
            Service::Slack => w::no_new_bots(l),
            _ => w::bot_may_stop(l, service()),
        };
        return DeletingToken { goes, then: None };
    };
    let fonso = || (!bot.fonso.name.trim().is_empty()).then(|| named(&bot.fonso));
    if token.remove().is_none() {
        let goes = match (bot.handle.as_ref().and_then(Name::handle), fonso()) {
            (Some(bot), _) => w::this_bot_uses(l, bot, service()),
            (None, Some(fonso)) => w::bot_of_uses(l, fonso, service()),
            (None, None) => w::a_bot_uses(l, service()),
        };
        return DeletingToken {
            goes,
            then: Some(w::off_bot_then(l)),
        };
    }
    let goes = match (bot.handle.as_ref().and_then(Name::handle), fonso()) {
        (Some(bot), _) => w::this_bot_goes(l, bot, service()),
        (None, Some(fonso)) => w::bot_of_goes(l, fonso, service()),
        (None, None) => w::a_bot_goes(l, service()),
    };
    DeletingToken {
        goes,
        then: fonso().map(|fonso| w::bot_then(l, fonso)),
    }
}

/// In the window in which a Fonso is moved. `to` is the computer that it goes to.
#[must_use]
pub fn stay_behind(
    language: Language,
    fonso: &Fonso,
    bots: &StayBehind,
    to: &Computer,
) -> Sentence {
    let names = bots.services.iter().map(|service| service.name());
    let services =
        Filling::names(language, names, Of::Other).unwrap_or_else(|| service_in(Service::Slack));
    w::stay_behind(language, computer_in(to), bots.bots, named(fonso), services)
}
