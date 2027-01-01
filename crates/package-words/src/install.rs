//! The sheet of an installation, an update or an approval: the review, the yes, and what became of it.
//!
//! [`page`] has everything that changes while the person looks at it, and [`review`] what a computer has found out. [`text`] is for a
//! program or a comparison that lies over them.

mod review;
mod rights;
mod texts;

use std::sync::Arc;

use approval_words::outside;
use phone_catalog::ComputerName;
use phone_install::{
    AccessBox, Asked, Aspect, Computer, End, Failure, FlowUpdateWhy, Here, Line as Happened, NoYes,
    NotChecked, NotHere, NotSent, Page, Pale, Refusal, State, UnderWay, What,
};
use sentences::{Filling, Of};

use crate::{
    App, CheckBy, Language, Line, Sentence, TicksWords, catalog,
    names::{self, own, own_or},
    words::{catalog as c, install as w},
};

pub use review::{
    ChangeSays, ChoicesSays, FlowSays, NotCheckedSays, NotesSays, OptionSays, OutsideSays,
    PackageSays, PluginSays, ReviewSays, ScopeSays, ScopesSays, SectionSays, ServiceSays,
    SignInsSays, UsedBySays, review, way_of_use,
};
pub use rights::{RightSays, rights};
pub use texts::{FileSays, TextSays, text};

/// What the app knows besides the page.
pub struct Around<'a> {
    /// The language, the device, the identity check, and the app's names. Only the names of Fonsos are used here.
    pub app: &'a App<'a>,
    /// A paired computer by its id, with the mark that tells it from another one of the same name. The Catalog's page has them. Without it
    /// the page's own name is used, with the first characters of the id where two share it.
    pub computer: &'a dyn Fn(&str) -> Option<Arc<ComputerName>>,
}

impl Around<'_> {
    fn language(&self) -> Language {
        self.app.language
    }

    pub(super) fn called(&self, computer: &Computer) -> Filling {
        let known = (self.computer)(&computer.id);
        let name = known.as_ref().map_or(&*computer.name, |known| &*known.name);
        let start: String = computer.id.chars().take(4).collect();
        let mark = (known.as_ref())
            .and_then(|known| known.mark.as_deref())
            .or_else(|| computer.shares_its_name.then_some(&*start));
        names::computer(name, mark, Some(&computer.id))
    }

    /// For the sentences of `approval-words`, which take a name as text.
    fn called_text(&self, computer: &Computer) -> Option<String> {
        let words = names::alone(self.language(), &self.called(computer));
        Some(sentences::text(&words)).filter(|name| !name.is_empty())
    }
}

/// Everything on the sheet that changes while the person looks at it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageSays {
    /// What the sheet is for.
    pub title: Sentence,
    /// The title of the package that was tapped. It's there before the review.
    pub package: Line,
    /// Its exact name.
    pub name: Line,
    /// How it stands, from top to bottom. Empty while the person decides.
    pub state: Vec<Sentence>,
    /// Something is under way, so a sign of that belongs beside the first line.
    pub is_busy: bool,
    /// The packages that a refusal is about, each on a line of its own.
    pub about: Vec<Line>,
    /// How the package stands on each computer after a yes, by the computer's own word. **Nothing else says that something is there.**
    pub computers: Vec<(Sentence, Sentence)>,
    /// What has just happened.
    pub news: Option<Sentence>,
    /// What is different from the review that was on the page before.
    pub changed: Option<ChangedSays>,
    /// What automations could do after the update that they can't now. Each needs a tick of its own.
    pub access: Vec<AccessSays>,
    /// The choices that count on this computer alone, by the key of their list and their id.
    pub only_here: Vec<(String, String, Sentence)>,
    /// What the ticks allow for good.
    pub ticks: Option<TicksSays>,
    /// The yes. It stands there for every review.
    pub yes: Option<YesSays>,
    /// When the review runs out.
    pub end: Option<Sentence>,
    /// The button that asks once more. It never installs anything.
    pub check_again: Option<Sentence>,
    /// The button that closes the sheet. A request that is under way goes on.
    pub close: Sentence,
}

/// What is different in a review that has taken the place of another one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedSays {
    /// That the review has changed.
    pub words: Sentence,
    /// The heading over the packages.
    pub title: Sentence,
    /// Each package by its exact name, and what about it is different.
    pub packages: Vec<(Line, Vec<Sentence>)>,
}

/// The box that allows an automation what is new in an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessSays {
    /// The automation's package, for the tap.
    pub package: String,
    /// That it can do more.
    pub title: Sentence,
    /// Every new right, none joined with another one.
    pub rights: Vec<RightSays>,
    /// The words beside the tick.
    pub allow: Sentence,
}

/// The permissions behind the ticks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TicksSays {
    /// The heading, or why they aren't there, and where each one counts. The lines of each permission stay on the page.
    pub words: TicksWords,
    /// How many there are.
    pub count: Option<Sentence>,
    /// That there are too many of them, or that they need too much room.
    pub too_many: Vec<Sentence>,
}

/// The yes, and what belongs to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YesSays {
    /// The words on the button.
    pub button: Sentence,
    /// The system is asking who is there.
    pub is_verifying: bool,
    /// Why there's no yes. If it speaks of a command, the app shows it below, with the fingerprint from
    /// [`NotHere::VaultWantsAWord`].
    pub why_not: Option<Sentence>,
    /// That everything has to be read first, above the button.
    pub scroll: Option<Sentence>,
    /// That the computer asks once more afterwards. **Always show it with the button.**
    pub asks_once_more: Option<Sentence>,
}

/// The words of a sheet.
pub fn page(page: &Page, around: &Around<'_>) -> PageSays {
    let l = around.language();
    let decides = matches!(page.state, State::Reviewing | State::Signing);
    let subject = page.review.as_ref().map(|review| &review.subject);
    let its_title = subject.and_then(|subject| subject.title.as_deref());
    PageSays {
        title: title(&page.asked, l),
        package: own_or(
            its_title
                .or(page.asked.title.as_deref())
                .or(Some(&page.asked.name)),
            || c::cat_a_package(l),
        ),
        name: own_or(Some(&page.asked.name), || c::cat_a_package(l)),
        state: state(&page.state, &page.asked, &page.computer, around),
        is_busy: matches!(
            page.state,
            State::Checking | State::Saving | State::NoReply { is_asking: true }
        ),
        about: match &page.state {
            State::Refused(why) | State::Failed(Failure::Refused(why)) => {
                about(why, &page.computer, around)
            }
            State::Failed(Failure::FileMismatch { package }) => own(package).into_iter().collect(),
            _ => Vec::new(),
        },
        computers: match &page.state {
            State::Saved(saved) => (saved.computers.iter())
                .map(|(computer, how)| (computer_name(computer, around), here(how, l)))
                .collect(),
            _ => Vec::new(),
        },
        // The words over the differences say it already.
        news: (page.line.as_ref())
            .filter(|line| !matches!(line, Happened::ReviewChanged) || page.changed.is_none())
            .map(|line| news(line, &page.computer, around)),
        changed: page.changed.as_ref().map(|changes| ChangedSays {
            words: w::pkg_review_replaced(l),
            title: w::pkg_what_changed(l),
            packages: (changes.packages.iter())
                .map(|one| {
                    let aspects = one.aspects.iter().map(|its| aspect(*its, l));
                    (
                        own_or(Some(&one.package), || c::cat_a_package(l)),
                        aspects.collect(),
                    )
                })
                .collect(),
        }),
        access: page.access.iter().map(|one| access(one, around)).collect(),
        only_here: (page.choosing.iter())
            .flat_map(|list| list.only_here.iter().map(|id| (&list.list, id)))
            .map(|(list, id)| {
                let words = w::pkg_only_on(l, around.called(&page.computer));
                (list.clone(), id.clone(), words)
            })
            .collect(),
        ticks: ticks(page, around),
        yes: (decides && page.review.is_some()).then(|| yes(page, around)),
        end: page.end.as_ref().map(|end| match end {
            End::At { at } => outside::expires_in(l, *at),
            End::NotKnown => w::pkg_end_not_known(l),
        }),
        check_again: page.can_check_again.then(|| match page.state {
            State::NoReply { .. } => w::pkg_check_status(l),
            _ => w::pkg_check_again(l),
        }),
        close: if decides || matches!(page.state, State::Checking | State::Failed(_)) {
            w::pkg_cancel(l)
        } else {
            w::pkg_close(l)
        },
    }
}

/// The title of the sheet, and of the row that leads back to it.
fn title(asked: &Asked, lang: Language) -> Sentence {
    match asked.what {
        What::Add => w::pkg_title_install(lang),
        What::Update { .. } => w::pkg_title_update(lang),
        What::ApproveHere => w::pkg_title_approval(lang),
    }
}

/// A request that was given and that nobody has seen the end of, on the page of its package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnderWaySays {
    /// What was asked for.
    pub title: Sentence,
    /// How it stands.
    pub state: Sentence,
}

/// The words for a request that is under way. `computer` is the one that it went to.
pub fn under_way(run: &UnderWay, computer: &Computer, around: &Around<'_>) -> UnderWaySays {
    let l = around.language();
    UnderWaySays {
        title: title(&run.asked, l),
        state: state(&run.state, &run.asked, computer, around)
            .into_iter()
            .next()
            .unwrap_or_else(|| w::pkg_checking_status(l)),
    }
}

fn computer_name(computer: &Computer, around: &Around<'_>) -> Sentence {
    let l = around.language();
    if around.called_text(computer).is_some() {
        return names::alone(l, &around.called(computer));
    }
    let start: String = computer.id.chars().take(8).collect();
    c::cat_computer_by_key(l, names::version(&start))
}

/// How a package stands on one computer after a yes.
pub fn here(here: &Here, lang: Language) -> Sentence {
    match here {
        Here::Ready => c::cat_state_ready(lang),
        Here::Waiting { modules } => {
            let modules = modules.iter().map(|id| (&**id, None));
            catalog::not_ready(names::services(lang, modules), lang)
        }
        Here::NeedsApproval => c::cat_state_needs_approval(lang),
        Here::NotAvailable => c::cat_state_not_available(lang),
        Here::NotKnown => c::cat_state_unknown(lang),
        Here::Offline => c::cat_state_offline(lang),
    }
}

fn state(state: &State, asked: &Asked, computer: &Computer, around: &Around<'_>) -> Vec<Sentence> {
    let l = around.language();
    let is_approval = matches!(asked.what, What::ApproveHere);
    match state {
        State::Checking => vec![w::pkg_state_checking(l)],
        State::Reviewing => Vec::new(),
        State::Signing => vec![outside::verifying(l)],
        State::Failed(failure) => vec![failed(failure, computer, around)],
        State::Saving => vec![
            if is_approval {
                w::pkg_saving_approval(l)
            } else {
                w::pkg_saving_selection(l)
            },
            w::pkg_you_can_close(l),
        ],
        State::NoReply { is_asking: true } => vec![w::pkg_checking_status(l)],
        State::NoReply { is_asking: false } => vec![w::pkg_reply_missing(l)],
        State::NeverArrived => vec![w::pkg_never_arrived(l, around.called(computer))],
        // Only one computer has the approval, while a version is selected for all of them.
        State::Saved(_) if is_approval => vec![w::pkg_done_approval(l)],
        State::Saved(saved) => {
            // Installing a persona is what somebody can take for hiring. Updating one isn't.
            let hires_nobody = matches!(asked.kind, phone_install::PackageKind::Persona)
                && matches!(asked.what, What::Add);
            std::iter::once(w::pkg_saved_version(l, names::version(&saved.version)))
                .chain(hires_nobody.then(|| w::pkg_saved_no_hire(l)))
                .collect()
        }
        State::Refused(why) => {
            // With these, the package can be there already or come by another request, so only the refusal itself is known. An approval
            // doesn't install anything in the first place.
            let may_be_there = matches!(
                why,
                Refusal::Applying | Refusal::KeyWasUsed | Refusal::NotNeeded | Refusal::Other(_)
            );
            let says_nothing = is_approval || may_be_there;
            std::iter::once(refusal(why, computer, around))
                .chain((!says_nothing).then(|| w::pkg_nothing_installed(l)))
                .collect()
        }
        State::NotSent(why) => vec![not_sent(*why, computer, around)],
    }
}

fn failed(failure: &Failure, computer: &Computer, around: &Around<'_>) -> Sentence {
    let l = around.language();
    match failure {
        Failure::NoAnswer => w::pkg_failure_no_answer(l, around.called(computer)),
        Failure::NotReadable => w::pkg_review_unreadable(l),
        Failure::OldReview => w::pkg_failure_old(l, around.called(computer)),
        Failure::FileMismatch { .. } => w::pkg_file_mismatch(l),
        Failure::Refused(why) => refusal(why, computer, around),
    }
}

fn not_sent(why: NotSent, computer: &Computer, around: &Around<'_>) -> Sentence {
    let l = around.language();
    match why {
        NotSent::NotStored => w::pkg_not_sent_stored(l, around.app.device.into()),
        NotSent::NoWay => w::pkg_not_sent_way(l, around.called(computer)),
        NotSent::Expired => w::pkg_not_sent_over(l),
    }
}

fn news(line: &Happened, computer: &Computer, around: &Around<'_>) -> Sentence {
    let l = around.language();
    let device = around.app.device;
    match line {
        Happened::ReviewChanged => w::pkg_review_replaced(l),
        Happened::NotSent(why) => not_sent(*why, computer, around),
        Happened::NoAnswer => w::pkg_line_no_answer(l, around.called(computer)),
        Happened::PermissionsChanged => w::pkg_permissions_changed(l),
        Happened::NothingApproved => outside::nothing_approved(l),
        Happened::NoCheck(why) => outside::no_check(l, *why, device),
        Happened::Signed(line) => {
            outside::signed_line(l, line, around.called_text(computer).as_deref(), device)
        }
    }
}

/// Why a computer has refused something.
fn refusal(why: &Refusal, computer: &Computer, around: &Around<'_>) -> Sentence {
    let l = around.language();
    let service = |id: &Option<String>| names::service(l, id.as_deref()?, None);
    match why {
        Refusal::Changed | Refusal::Replaced => w::pkg_refusal_changed(l),
        Refusal::Expired => w::pkg_refusal_over(l),
        Refusal::NotThere => w::pkg_refusal_not_there(l),
        Refusal::Incomplete { .. } => w::pkg_incomplete_title(l),
        Refusal::ForAProposal => w::pkg_for_proposal(l),
        Refusal::Declined => w::pkg_verify_incomplete(l),
        Refusal::NobodyToAsk { .. } => w::pkg_refusal_nobody(l),
        Refusal::NotNeeded => w::pkg_refusal_not_needed(l, around.called(computer)),
        Refusal::WrongChoice { .. } => w::pkg_refusal_wrong_choice(l),
        Refusal::OtherPermissions => w::pkg_refusal_permissions(l),
        Refusal::Applying => w::pkg_refusal_applying(l),
        Refusal::KeyWasUsed => w::pkg_refusal_key(l),
        Refusal::TooLarge { .. } => w::pkg_refusal_too_large(l),
        Refusal::ModuleSilent { module } => service(module).map_or_else(
            || w::pkg_refusal_mod_silent_unknown(l),
            |name| w::pkg_refusal_mod_silent(l, name),
        ),
        Refusal::ModuleRefused { module, .. } => service(module).map_or_else(
            || w::pkg_refusal_mod_refused_unknown(l),
            |name| w::pkg_refusal_mod_refused(l, name),
        ),
        Refusal::ModuleBroken { module, .. } => service(module).map_or_else(
            || w::pkg_refusal_mod_broken_unknown(l),
            |name| w::pkg_refusal_mod_broken(l, name),
        ),
        Refusal::HeldByAnother { .. } => w::pkg_refusal_held(l),
        Refusal::NeedsNewerApp { .. } => w::pkg_needs_newer_app(l, around.app.device.into()),
        Refusal::NotAllowed => {
            w::pkg_refusal_not_allowed(l, around.called(computer), around.app.device.into())
        }
        Refusal::Other(_) => w::pkg_refused_request(l),
    }
}

/// The packages that a refusal names.
fn about(why: &Refusal, computer: &Computer, around: &Around<'_>) -> Vec<Line> {
    let l = around.language();
    match why {
        Refusal::Incomplete { packages } => (packages.iter())
            .map(|one| Line::Ours(not_checked(one, computer, around)))
            .collect(),
        Refusal::TooLarge { packages } => (packages.iter())
            .map(|(name, version)| Line::Ours(package_version(name, version, l)))
            .collect(),
        Refusal::ModuleRefused { packages, .. } => {
            packages.iter().filter_map(|name| own(name)).collect()
        }
        Refusal::ModuleBroken { package, .. } => {
            package.as_deref().and_then(own).into_iter().collect()
        }
        Refusal::HeldByAnother { by, .. } => by.iter().filter_map(|name| own(name)).collect(),
        _ => Vec::new(),
    }
}

pub(super) fn package_version(name: &str, version: &str, lang: Language) -> Sentence {
    w::pkg_package_version(lang, names::exact(lang, name), names::version(version))
}

/// Why one package couldn't be checked.
pub(super) fn not_checked(one: &NotChecked, computer: &Computer, around: &Around<'_>) -> Sentence {
    let l = around.language();
    let on = || around.called(computer);
    let name = names::exact(l, &one.package);
    let package = Filling::words(w::pkg_package_of(l, name, names::version(&one.version)));
    let service = (one.module.as_deref()).and_then(|id| names::service(l, id, None));
    match (&*one.code, service) {
        ("capability_missing", Some(name)) => w::pkg_unchecked_too_old(l, on(), package, name),
        ("consumer_unavailable", Some(name)) => w::pkg_unchecked_no_answer(l, package, name),
        ("module_off", Some(name)) => w::pkg_unchecked_off(l, on(), package, name),
        ("capability_missing" | "consumer_unavailable" | "module_off", None) => {
            w::pkg_unchecked_on(l, on(), package)
        }
        ("no_consumer", _) => w::pkg_unchecked_no_service(l, on(), package),
        ("dependent_skipped", _) => w::pkg_unchecked_dependency(l, package),
        ("role_not_provided", _) => w::pkg_unchecked_no_role(l, on(), package),
        _ => w::pkg_unchecked(l, package),
    }
}

fn aspect(aspect: Aspect, lang: Language) -> Sentence {
    match aspect {
        Aspect::Package => w::pkg_aspect_package(lang),
        Aspect::Version => w::pkg_aspect_version(lang),
        Aspect::Publisher => w::pkg_aspect_publisher(lang),
        Aspect::Access => w::pkg_aspect_access(lang),
        Aspect::Warnings => w::pkg_aspect_warnings(lang),
        Aspect::Files => w::pkg_aspect_files(lang),
        Aspect::Skills => w::pkg_aspect_skills(lang),
        Aspect::SignIns => w::pkg_aspect_signins(lang),
        Aspect::Choices => w::pkg_choices_heading(lang),
        Aspect::UsedBy => w::pkg_used_by(lang),
        Aspect::Checks => w::pkg_aspect_checks(lang),
        Aspect::Words => w::pkg_aspect_words(lang),
    }
}

fn access(one: &AccessBox, around: &Around<'_>) -> AccessSays {
    let l = around.language();
    let title = || {
        let title = review::plain(&one.title);
        // Without a title, the exact name of the package says which one it is.
        names::marked(
            l,
            Some(&*title)
                .filter(|title| !title.is_empty())
                .unwrap_or(&one.package),
        )
    };
    AccessSays {
        package: one.package.clone(),
        title: w::pkg_flow_can_more(l, title()),
        rights: (one.more.iter())
            .flat_map(|more| rights(more, around))
            .collect(),
        allow: w::pkg_flow_allow_more(l, title()),
    }
}

fn ticks(page: &Page, around: &Around<'_>) -> Option<TicksSays> {
    let l = around.language();
    let allow = page.ticks_allow.as_ref()?;
    let permissions = page.permissions.as_ref();
    let number = |count: usize| count as u64;
    Some(TicksSays {
        words: outside::ticks(l, allow, around.app.device),
        count: permissions.map(|its| w::pkg_permissions_count(l, number(its.ticked))),
        too_many: permissions
            .into_iter()
            .flat_map(|its| {
                let many = (its.ticked > its.most)
                    .then(|| w::pkg_permissions_too_many(l, number(its.ticked), number(its.most)));
                let size = (its.size)
                    .filter(|_| matches!(page.no_yes, Some(NoYes::TooLarge)))
                    .map(|size| w::pkg_permissions_size(l, Filling::size(number(size))));
                many.into_iter().chain(size)
            })
            .collect(),
    })
}

fn yes(page: &Page, around: &Around<'_>) -> YesSays {
    let l = around.language();
    // Only what the ticks allow is signed here, and then the system asks at once. Otherwise the computer decides whether and how it asks,
    // so the button can't name a check. With `Icon` its words name none anyway.
    let signs = page.permissions.as_ref().is_some_and(|its| its.ticked > 0);
    let check = if signs || around.app.check == CheckBy::Icon {
        around.app.check
    } else {
        CheckBy::ThenVerify
    };
    let computer = || around.called(&page.computer);
    YesSays {
        button: match page.asked.what {
            _ if page.state == State::Signing => outside::verifying(l),
            What::Add => w::pkg_yes_install(l, check.into()),
            What::Update { .. } => w::pkg_yes_update(l, check.into()),
            What::ApproveHere => w::pkg_yes_approve(l, check.into(), computer()),
        },
        is_verifying: page.state == State::Signing,
        why_not: (page.no_yes.as_ref()).and_then(|why| no_yes(why, page, around)),
        scroll: page
            .waits_for_the_end
            .then(|| outside::scroll_to_the_end(l)),
        asks_once_more: page
            .asks_twice
            .then(|| w::pkg_asks_once_more(l, computer())),
    }
}

/// Why nobody can say yes. `None` while it's only being read: the place of the ticks says that.
fn no_yes(why: &NoYes, page: &Page, around: &Around<'_>) -> Option<Sentence> {
    let l = around.language();
    let computer = || around.called(&page.computer);
    Some(match why {
        NoYes::ReadingTicks => return None,
        NoYes::NoComputerName => w::pkg_no_computer(l, around.app.device.into()),
        NoYes::NotWhatWasAsked => w::pkg_review_mismatch(l),
        NoYes::ForAProposal => w::pkg_for_proposal(l),
        NoYes::UpdateTheApp { .. } => w::pkg_no_yes_update_app(l),
        NoYes::NotClear { .. } => w::pkg_no_yes_not_clear(l),
        NoYes::Hidden { .. } => w::pkg_no_yes_hidden(l),
        NoYes::Incomplete { packages } => w::pkg_no_yes_incomplete(l, computer(), *packages as u64),
        NoYes::FlowUpdate { why, .. } => match why {
            FlowUpdateWhy::ErasesValues => w::pkg_flow_erases(l),
            FlowUpdateWhy::NotCompared => w::pkg_flow_not_compared(l, computer()),
        },
        NoYes::AllowMoreAccess => w::pkg_flow_allow_first(l),
        NoYes::Expired => w::pkg_refusal_over(l),
        NoYes::TicksNotRead => {
            let words = outside::ticks(l, &phone_install::TicksAllow::NotRead, around.app.device);
            return words.reason;
        }
        // The sentence of the approval pages speaks of declining, and there's no such button here.
        NoYes::CannotSign(Pale::NotHere(NotHere::NotAccepted)) => {
            w::pkg_not_accepted(l, computer(), around.app.device.into())
        }
        NoYes::CannotSign(pale) => {
            let computer = around.called_text(&page.computer);
            outside::pale(l, pale, computer.as_deref(), around.app.device)
        }
        NoYes::TooLarge => w::pkg_ticks_too_large(l),
        NoYes::Choose {
            list, least, most, ..
        } => choose(page, list, (*least, *most), l),
    })
}

/// How many have to be chosen, with the heading of the list, because the button stands away from it.
fn choose(page: &Page, key: &str, limits: (u64, u64), lang: Language) -> Sentence {
    let lists = page.review.iter().flat_map(|review| &review.choices);
    let Some(list) = lists.into_iter().find(|list| list.key == key) else {
        return outside::choose(lang, limits.0, limits.1, 0);
    };
    let heading = names::marked(lang, &list.label);
    let limits = (limits.0, at_most(list, limits.1));
    match limits {
        (0, 0) => w::pkg_pick_none_in(lang, heading),
        (0, most) => w::pkg_pick_up_to_in(lang, most, heading),
        (least, most) if least == most => w::pkg_pick_exactly_in(lang, least, heading),
        (1, 2) => w::pkg_pick_one_or_two_in(lang, heading),
        (least, most) if most == list.options.len() as u64 => {
            w::pkg_pick_at_least_in(lang, least, heading)
        }
        (least, most) => w::pkg_pick_between_in(lang, heading, most, least),
    }
}

/// Nobody can choose more than there is, whatever the computer allows.
fn at_most(list: &phone_install::Choices, most: u64) -> u64 {
    most.min((list.options.len() as u64).max(list.least))
}

/// The name of a Fonso by its id. An app that doesn't know it shows the id as somebody else's word, because a right that names one can't be
/// allowed without knowing whom it's about.
pub(super) fn fonso(id: &str, around: &Around<'_>) -> Filling {
    (around.app.fonso)(id)
        .and_then(|name| Filling::name(&name, Of::Fonso, Some(id)))
        .unwrap_or_else(|| names::exact(around.language(), id))
}
