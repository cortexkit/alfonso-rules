//! The words of the page in the six languages of the apps.
//!
//! Each function gives finished [`Sentence`]s, and the app draws their pieces.
//!
//! **The new computer's name is the word of whoever sits there.** It stands between quotation marks, in one line, with 64 characters at
//! most, and a sign that nobody can see stands there as its code, such as `\u202e`. It's never in the sentence about the networks.

use approval_words::CheckBy;
use chrono::{NaiveDate, TimeZone};
use sentences::{Filling, Language, Millis, Of, Sentence, outside_up_to};

use crate::{
    Button, Device, Failure, Field, Named, NotTaken, Page, Place, Press, Row, RowKey, Says, System,
    Text, TheirName, Title,
};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use generated::add as w;

/// More of a stranger's name isn't shown.
const LONGEST: usize = 64;

/// Now, and where the person is. They decide whether a moment is today. The time of day is a piece that the app writes, as the device is set.
#[derive(Debug)]
pub struct Clock<'a, Zone> {
    /// The moment on the clock that shows the time of day.
    pub now: Millis,
    /// The device's time zone.
    pub zone: &'a Zone,
}

/// The page in words, in the order in which it's drawn. See [`Page`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageWords {
    /// The title.
    pub title: Sentence,
    /// A sentence in bold, before the others.
    pub strong: Option<Sentence>,
    /// The paragraphs in the card.
    pub texts: Vec<Sentence>,
    /// The heading above the rows. The app draws it in capitals if its headings are.
    pub heading: Option<Sentence>,
    /// The rows, by [`Row::key`].
    pub rows: Vec<RowWords>,
    /// The paragraphs below the rows.
    pub below: Vec<Sentence>,
    /// The sentence right above the buttons.
    pub note: Option<Sentence>,
    /// The words of [`Page::main`].
    pub main: Option<Sentence>,
    /// The words of [`Page::second`].
    pub second: Option<Sentence>,
}

/// A row in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowWords {
    /// By what it's known again.
    pub key: RowKey,
    /// The name on the left.
    pub name: Sentence,
    /// What stands on the right.
    pub says: Option<Sentence>,
}

/// The whole page.
pub fn page<Zone: TimeZone>(language: Language, page: &Page, clock: &Clock<'_, Zone>) -> PageWords {
    let say = Say {
        l: language,
        device: page.device.into(),
        secured: match page.system {
            System::Apple => generated::Secured::Passcode,
            System::Android => generated::Secured::ScreenLock,
            System::Computer => generated::Secured::Password,
        },
        check: page.check,
        connects: matches!(page.title, Title::Connect | Title::Connecting),
        name: page.name.as_ref(),
        clock,
    };
    PageWords {
        title: say.title(page.title),
        strong: page.strong.as_ref().map(|text| say.text(text)),
        texts: page
            .texts
            .iter()
            .map(|text| match (text, page.field) {
                (Text::Failed(Failure::CodeOver), Some(Field::Digits)) => w::code_over_typed(say.l),
                (Text::Failed(Failure::CodeOver), Some(Field::Scanner)) => {
                    w::code_over_scanned(say.l)
                }
                _ => say.text(text),
            })
            .collect(),
        heading: (!page.rows.is_empty()).then(|| w::heading(language)),
        rows: page.rows.iter().map(|row| say.row(row)).collect(),
        below: page.below.iter().map(|text| say.text(text)).collect(),
        note: page.note.as_ref().map(|text| say.text(text)),
        main: page.main.as_ref().map(|button| say.button(button)),
        second: page.second.as_ref().map(|button| say.button(button)),
    }
}

/// The page from which a person gets to this one, for an account that can add a computer with one code. It says how a computer shows its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Before {
    /// The sentences.
    pub text: Sentence,
    /// The two names in it that stand on the other computer's screen, for an app that draws them in bold.
    pub names: [Sentence; 2],
    /// The button that opens this page.
    pub button: Sentence,
}

/// See [`Before`].
pub fn before(language: Language) -> Before {
    Before {
        text: w::before_text(language),
        names: [w::before_computers(language), w::before_add_phone(language)],
        button: w::before_button(language),
    }
}

/// Below the new computer in the list of the person's computers, until somebody has pressed “Continue” on it.
pub fn press_continue_there(language: Language) -> Sentence {
    w::press_there(language)
}

/// The notice on the person's other devices, as the system shows it. The card inside of the app is [`Added`](crate::Added).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// The title.
    pub title: Sentence,
    /// What was added, and where somebody said yes.
    pub text: Sentence,
    /// From when it works with the others, for a computer from another network that isn't let in yet.
    pub later: Option<Sentence>,
    /// The button. It leads to the page of the crate `remove-computer`, or takes the approval back while that's possible.
    pub remove: Sentence,
}

/// The notice about a new computer. `name` is what it calls itself, `by` the name of the device that approved it, and `works_at` the moment
/// from which it works with the others, if that isn't over yet.
pub fn notice(
    language: Language,
    name: &TheirName,
    by: Option<&TheirName>,
    works_at: Option<Millis>,
) -> Notice {
    let new = stranger(language, name);
    Notice {
        title: w::notice_title(language),
        text: in_account(language, new, by),
        later: works_at.map(|at| w::works_from_only(language, Filling::clock(at))),
        remove: w::notice_remove(language),
    }
}

fn in_account(language: Language, new: Filling, by: Option<&TheirName>) -> Sentence {
    match by.and_then(|by| Filling::name(by.as_str(), Of::Other, None)) {
        Some(by) => w::notice_text(language, by, new),
        None => w::notice_text_only(language, new),
    }
}

/// The new computer's name for a place between quotation marks.
fn stranger(language: Language, name: &TheirName) -> Filling {
    let shown = phone_approval::unseen::line(name.as_str());
    outside_up_to(&shown, LONGEST)
        .and_then(|shown| Filling::quote(language, &shown, None))
        .unwrap_or_else(unnamed)
}

fn unnamed() -> Filling {
    Filling::unnamed("?", "?")
}

/// A computer's name as the app has it.
fn known(named: &Named) -> Filling {
    let name = named.name.as_str();
    match &named.mark {
        Some(mark) => Filling::name_with_mark(name, mark, Of::Computer, None),
        None => Filling::name(name, Of::Computer, None),
    }
    .or_else(|| {
        let mark = named.mark.as_deref()?;
        Filling::name(mark, Of::Address, None)
    })
    .unwrap_or_else(unnamed)
}

fn day<Zone: TimeZone>(at: Millis, zone: &Zone) -> Option<NaiveDate> {
    let at = zone.timestamp_millis_opt(at).earliest()?;
    Some(at.naive_local().date())
}

impl From<Device> for generated::Device {
    fn from(device: Device) -> Self {
        match device {
            Device::Phone => Self::Phone,
            Device::Tablet => Self::Tablet,
            Device::Computer => Self::Computer,
        }
    }
}

fn check(by: CheckBy) -> generated::CheckBy {
    use generated::CheckBy as Word;
    match by {
        CheckBy::Icon => Word::Icon,
        CheckBy::Fingerprint => Word::Fingerprint,
        CheckBy::Face => Word::Face,
        CheckBy::ScreenLock => Word::ScreenLock,
        CheckBy::FaceId => Word::FaceId,
        CheckBy::TouchId => Word::TouchId,
        CheckBy::WindowsHello => Word::WindowsHello,
        CheckBy::Password => Word::Password,
        CheckBy::ThenVerify => Word::ThenVerify,
    }
}

struct Say<'a, Zone> {
    l: Language,
    device: generated::Device,
    secured: generated::Secured,
    check: CheckBy,
    /// The new computer is in the account already.
    connects: bool,
    name: Option<&'a TheirName>,
    clock: &'a Clock<'a, Zone>,
}

impl<Zone: TimeZone> Say<'_, Zone> {
    fn name(&self) -> Filling {
        self.name
            .map_or_else(unnamed, |name| stranger(self.l, name))
    }

    fn title(&self, title: Title) -> Sentence {
        let l = self.l;
        match title {
            Title::AddAComputer => w::title_start(l),
            Title::Add => w::title_add(l, self.name()),
            Title::Connect => w::title_connect(l, self.name()),
            Title::Adding => w::title_adding(l, self.name()),
            Title::Connecting => w::title_connecting(l, self.name()),
            Title::Added => w::title_added(l, self.name()),
            Title::CanConnect => w::title_can_connect(l, self.name()),
            Title::Removing => w::title_removing(l, self.name()),
            Title::Removed => w::title_removed(l, self.name()),
            Title::Remove => w::title_remove(l, self.name()),
            Title::WasAdded => w::notice_title(l),
        }
    }

    fn text(&self, text: &Text) -> Sentence {
        let (l, device) = (self.l, self.device);
        match text {
            Text::PointCamera => w::point_camera(l),
            Text::CameraForbidden => w::camera_forbidden(l),
            Text::TypeDigits => w::type_digits(l),
            Text::Looking => w::looking(l),
            Text::SameNetwork => w::same_network(l, device),
            Text::OtherNetwork => w::other_network(l, device),
            Text::SeenAt(place) => self.seen(place),
            Text::OnlyYourself => self.seen(&Place::default()),
            Text::Gives => w::gives(l, device),
            Text::LaterOnes => w::later_ones(l),
            Text::First => w::first(l, device),
            Text::FirstLater { can_remove: true } => w::first_later(l, device),
            Text::FirstLater { can_remove: false } => w::first_later_only(l, device),
            Text::OnlyThisDevice => w::only_this(l, device),
            Text::OnlyThisDeviceLater { can_remove: true } => w::only_this_later(l, device),
            Text::OnlyThisDeviceLater { can_remove: false } => w::only_this_later_only(l, device),
            Text::NotConnectedWith(others) => match others.as_slice() {
                [one] => w::not_connected_with(l, known(one)),
                several => {
                    let names = several.iter().map(known).collect();
                    let names = Filling::named_list(l, names, 0).unwrap_or_else(unnamed);
                    w::not_connected_with_several(l, names)
                }
            },
            Text::NotTaken(who, why) => {
                let (who, name) = (known(who), self.name());
                match why {
                    NotTaken::RemovedThere => w::not_taken_removed(l, who, name),
                    NotTaken::PairedAlready => w::not_taken_paired(l, who, name),
                    NotTaken::TooLate => w::not_taken_late(l, who, name),
                    NotTaken::Other => w::not_taken(l, who, name),
                }
            }
            Text::SameName => w::same_name(l),
            Text::Replaces(old) => w::replaces(
                l,
                Filling::name(old.as_str(), Of::Computer, None).unwrap_or_else(unnamed),
            ),
            Text::LetInLater { can_remove: true } => w::let_in_later(l),
            Text::LetInLater { can_remove: false } => w::let_in_later_only(l),
            Text::AlmostDone => w::almost_done(l, device),
            Text::PressContinue => w::press_continue(l, self.name()),
            Text::PressContinueOnly => w::press_continue_only(l, self.name()),
            Text::WorksFrom {
                at,
                can_remove,
                others,
            } => {
                let time = Filling::clock(*at);
                match (others, can_remove) {
                    (true, true) => w::works_from(l, time),
                    (true, false) => w::works_from_only(l, time),
                    (false, true) => w::this_works_from(l, device, time),
                    (false, false) => w::this_works_from_only(l, device, time),
                }
            }
            Text::InAccount(by) => in_account(l, self.name(), by.as_ref()),
            Text::NothingHappened => w::nothing_happened(l),
            Text::NotAdded => w::not_added(l, self.name()),
            Text::NotRemovedYet => w::not_removed_yet(l, device),
            Text::MaybeRemoved => w::maybe_removed(l),
            Text::Failed(why) => self.failed(*why),
            Text::UseNewCode => w::use_new_code(l),
            Text::TryAgain(at) => self.try_again(*at),
            Text::OrSameNetwork => w::or_same_network(l),
        }
    }

    fn seen(&self, place: &Place) -> Sentence {
        let l = self.l;
        let name = |part: &Option<TheirName>| {
            part.as_ref()
                .and_then(|part| Filling::name(part.as_str(), Of::Other, None))
        };
        let near = |place| {
            if self.connects {
                w::connect_seen_near(l, place)
            } else {
                w::seen_near(l, place)
            }
        };
        match (name(&place.city), name(&place.country)) {
            (Some(city), Some(country)) => near(Filling::words(w::place(l, city, country))),
            (Some(city), None) => near(city),
            (None, Some(country)) if self.connects => w::connect_seen_in(l, country),
            (None, Some(country)) => w::seen_in(l, country),
            (None, None) if self.connects => w::connect_only_yourself(l),
            (None, None) => w::only_yourself(l),
        }
    }

    fn try_again(&self, at: Option<Millis>) -> Sentence {
        let l = self.l;
        let zone = self.clock.zone;
        let Some((at, today, then)) = at.and_then(|at| {
            let today = day(self.clock.now, zone)?;
            Some((at, today, day(at, zone)?))
        }) else {
            return w::try_later(l);
        };
        if then == today {
            w::try_at(l, Filling::clock(at))
        } else if today.succ_opt() == Some(then) {
            w::try_tomorrow(l, Filling::clock(at))
        } else {
            w::try_later(l)
        }
    }

    fn failed(&self, why: Failure) -> Sentence {
        let (l, device) = (self.l, self.device);
        match why {
            Failure::NoMatch => w::no_match(l),
            Failure::CodeOver => w::code_over(l),
            Failure::NoCode => w::no_code(l),
            Failure::OtherUse => w::other_use(l),
            Failure::ThisComputer => w::this_computer(l),
            Failure::NoAnswer => w::no_answer(l),
            Failure::TooManyWrong => w::too_many_wrong(l),
            Failure::TooOften => w::too_often(l),
            Failure::UpdateHere => w::update_here(l, device),
            Failure::UpdateThere => w::update_there(l),
            Failure::Full => w::full(l),
            Failure::Elsewhere if self.name.is_none() => w::elsewhere_unnamed(l),
            Failure::Elsewhere => w::elsewhere(l, self.name()),
            Failure::Here if self.name.is_none() => w::in_account_unnamed(l),
            Failure::Here => w::in_account(l, self.name()),
            Failure::KeyRetired if self.name.is_none() => w::key_retired_unnamed(l),
            Failure::KeyRetired => w::key_retired(l, self.name()),
            Failure::Deleting => w::deleting(l),
            Failure::ThreeFar => w::three_far(l),
            Failure::SignedOut => w::signed_out(l),
            Failure::NoKey => w::no_key(l, device),
            Failure::SwitchedOff => w::switched_off(l),
            Failure::Busy => w::busy(l),
            Failure::NotReached => w::not_reached(l, device),
            Failure::Refused => w::refused(l),
            Failure::AccountNotAccepted => w::account_not_accepted(l, self.name()),
            Failure::Storage => w::storage(l, self.name()),
            Failure::NotStoredHere => w::not_stored_here(l, device),
            Failure::NoScreenLock => w::no_screen_lock(l, device, self.secured),
            Failure::TooLong => w::too_long(l),
            Failure::NotConfirmed => w::not_confirmed(l, self.name()),
            Failure::NotConfirmedConnect => w::not_confirmed_connect(l, self.name()),
            Failure::AddedUnknown => w::added_unknown(l, self.name()),
            Failure::ConnectedUnknown => w::connected_unknown(l, self.name()),
            Failure::RemovedUnknown => w::removed_unknown(l, self.name()),
            Failure::NotListed => w::not_listed(l, self.name()),
            Failure::SignInFirst => w::sign_in_first(l),
            Failure::NotNow => w::not_now(l),
            Failure::Joined => w::joined(l, self.name()),
        }
    }

    fn row(&self, row: &Row) -> RowWords {
        let l = self.l;
        RowWords {
            key: row.key.clone(),
            name: match &row.named {
                Some(named) => Sentence {
                    language: l,
                    pieces: known(named).pieces().to_vec(),
                },
                None => w::this_device(l, self.device),
            },
            says: row.says.map(|says| match says {
                Says::OnNow => w::on_now(l),
                Says::WhenOnAgain => w::when_on_again(l),
                Says::Connected => w::connected(l),
                Says::ConnectsWhenOn => w::connects_when_on(l),
                Says::LetsInAt(at) => w::lets_in_at(l, Filling::clock(at)),
                Says::AsksThere => w::asks_there(l),
                Says::NotTaken => w::didnt_take(l),
                Says::NeedsUpdate => w::needs_update(l),
            }),
        }
    }

    fn button(&self, button: &Button) -> Sentence {
        let l = self.l;
        match button.press {
            Press::TypeInstead => w::button_type_instead(l),
            Press::TypeCode => w::button_type(l),
            Press::OpenSettings => w::button_settings(l),
            Press::Continue => w::button_continue(l),
            Press::Cancel => w::button_cancel(l),
            Press::Add => w::button_add(l, check(self.check)),
            Press::Connect => w::button_connect(l, check(self.check)),
            Press::AddAnyway => w::button_add_anyway(l),
            Press::ConnectAnyway => w::button_connect_anyway(l),
            Press::PressAgainToAdd => w::button_add_again(l, check(self.check)),
            Press::PressAgainToConnect => w::button_connect_again(l, check(self.check)),
            Press::DontAdd => w::button_dont_add(l),
            Press::NotNow => w::button_not_now(l),
            Press::Close => w::button_close(l),
            Press::Done => w::button_done(l),
            Press::Remove => w::button_remove(l),
            Press::Open => w::button_open(l, self.name()),
            Press::ScanAgain => w::button_scan_again(l),
            Press::TypeAgain => w::button_type_again(l),
            Press::OpenComputers => w::button_computers(l),
            Press::SignIn => w::button_sign_in(l),
            Press::NotMe => w::notice_remove(l),
        }
    }
}
