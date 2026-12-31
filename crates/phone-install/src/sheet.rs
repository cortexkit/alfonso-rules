//! The open sheet: what it shows, and whether there's a yes.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_approval::phone_signed::{Clock, MAX_THINGS};

use crate::choices::{ChoiceKind, Chosen};
use crate::differences;
use crate::events::{Action, Age, Asked, Millis, TextId, What};
use crate::flow::Source;
use crate::limits::{LONGEST_REVIEW, NEW};
use crate::page::{
    AccessBox, Changes, ChoicesVersion, Choosing, End, Failure, FlowUpdateWhy, Line, NoYes,
    Permissions, TextOf, TextPage, TextState, Version,
};
use crate::reading::Wrong;
use crate::request::Containers;
use crate::review::{Change, From, Package, PackageKind, Review, Status};
use crate::ticks::{Ceremony, Selections, Signs, TheirClock, Ticks, TicksFace};
use crate::turn::Turn;

/// One visit of the person, from the tap that opens the sheet to its end.
#[derive(Debug)]
pub(crate) struct Sheet {
    /// Every question of this visit carries this number. An answer to a question of another one never gets here.
    pub visit: u64,
    pub asked: Asked,
    pub stage: Stage,
    /// The review that is on the page.
    pub held: Option<Held>,
    /// The last one that was on the page before, for what is different.
    pub before: Option<Arc<Review>>,
    /// The number of the last review that the computer has made for this visit. The next one takes its place there.
    pub last_id: Option<String>,
    /// The numbers of the reviews that can't be trusted or are over.
    pub gone: BTreeSet<String>,
    pub text: Option<OpenText>,
    pub line: Option<Line>,
    pub version: Version,
    pub choices: ChoicesVersion,
    /// Since when this version of the page is there.
    pub since: Millis,
    /// What could be read and tapped on the last page that went out.
    pub face: Option<Face>,
    /// The same for what the ticks allow, and since when it's there. A yes that signs has to wait for it. The rest of the page hasn't,
    /// or a person who ticks one Fonso after another would lose every second tap.
    pub ticks: Option<TicksFace>,
    pub ticks_since: Option<Millis>,
    pub ceremony: Option<Ceremony>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// A question for a review is out.
    Checking,
    Reviewing,
    /// Android asks who the person is. [`Sheet::ceremony`] is there exactly in this stage.
    Signing,
    Failed(Failure),
    /// The page shows the request of this name.
    Request(String),
}

/// A review on the page.
#[derive(Debug)]
pub(crate) struct Held {
    pub review: Arc<Review>,
    pub changed: Option<Changes>,
    pub chosen: Chosen,
    /// The ticks are only for this copy of the review, not for the request it may send.
    pub access: Vec<AccessBox>,
    blocked_flow: Option<(String, FlowUpdateWhy)>,
    pub end: End,
    /// From this moment on there's no yes, whatever any clock says.
    pub last: Millis,
    pub is_over: bool,
    /// The request that a yes sends once more.
    pub again: Option<String>,
    /// What the ticks allow for good.
    pub ticks: Ticks,
    pub clock: TheirClock,
    /// A comparison has shown a path with a character that nobody can see.
    pub hides_a_path: bool,
}

/// A page of its own over the review.
#[derive(Debug)]
pub(crate) struct OpenText {
    pub id: TextId,
    pub of: TextOf,
    pub state: TextState,
    /// What is here of a program.
    pub bytes: Vec<u8>,
}

/// What can be read and tapped on a page, without what the person does on it by themselves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Face {
    stage: Stage,
    review: Option<(String, String)>,
    no_yes: Option<NoYes>,
}

impl Held {
    /// A review that has just come.
    pub fn new(review: Review, age: Age, again: Option<String>, turn: &Turn) -> Self {
        let now = turn.now;
        let asked = age.asked.min(now.steady);
        let last = now.steady.saturating_add(LONGEST_REVIEW);
        // What the computer's clock said when the review was asked for.
        let theirs = (now.real)
            .saturating_sub(now.steady.saturating_sub(asked))
            .saturating_add(age.clock_ahead.unwrap_or(0));
        let left = review
            .expires_at_ms
            .map_or(0, |end| end.saturating_sub(theirs));
        let end = asked.saturating_add(left);
        // It has only just come. If it seems to be over already, or to last longer than any review does, a clock is wrong.
        let end = match end > now.steady && end <= last {
            true => End::At { at: end },
            false => End::NotKnown,
        };
        let (access, blocked_flow) = flow_update(&review);
        Self {
            chosen: Chosen::at_first(&review.choices),
            access,
            blocked_flow,
            review: Arc::new(review),
            changed: None,
            last: match end {
                End::At { at: end } => end,
                End::NotKnown => last,
            },
            end,
            is_over: false,
            again,
            ticks: Ticks::default(),
            clock: TheirClock {
                ahead: theirs.saturating_sub(asked),
                by: match age.clock_ahead {
                    Some(_) => Clock::Computer,
                    None => Clock::Phone,
                },
            },
            hides_a_path: false,
        }
    }

    /// The program of a package's flow.
    pub fn source(&self, package: &str) -> Option<&Source> {
        let mut flows = self.review.flows();
        flows
            .find(|flow| flow.package == package)
            .map(|flow| &flow.source)
    }

    pub fn can_compare(&self, package: &str) -> bool {
        let mut files = self.review.update.iter().flat_map(|update| &update.files);
        files.any(|files| files.package == package && files.can_be_compared)
    }

    pub fn choosing(&self) -> Vec<Choosing> {
        (self.review.choices.iter())
            .map(|list| {
                let chosen = self.chosen.of(list);
                let promise = self.review.promises.get(&list.key);
                let is_only_here = |id: &&String| {
                    list.kind == ChoiceKind::Fonsos
                        && !promise.is_some_and(|its| its.options().any(|its| its == *id))
                };
                Choosing {
                    list: list.key.clone(),
                    only_here: chosen.iter().filter(is_only_here).cloned().collect(),
                    chosen,
                }
            })
            .collect()
    }

    /// Why nobody can say yes, without what the person has to choose. What nobody can change stands first.
    fn no_yes_at_all(&self, asked: &Asked, computer: &str) -> Option<NoYes> {
        let review = &self.review;
        let count =
            |is: fn(&Wrong) -> bool| review.flaws.iter().filter(|flaw| is(&flaw.wrong)).count();
        let not_known = count(|wrong| matches!(wrong, Wrong::NotKnown { .. }));
        let not_clear = count(|wrong| matches!(wrong, Wrong::NotReadable | Wrong::Contradicts));
        let hidden = count(|wrong| *wrong == Wrong::Hidden) + usize::from(self.hides_a_path);
        if phone_approval::hidden::is_blank(computer) {
            Some(NoYes::NoComputerName)
        } else if !is_what_was_asked(review, asked) {
            Some(NoYes::NotWhatWasAsked)
        } else if review.proposal.is_some() {
            Some(NoYes::ForAProposal)
        } else if not_known > 0 {
            Some(NoYes::UpdateTheApp { places: not_known })
        } else if not_clear > 0 {
            Some(NoYes::NotClear { places: not_clear })
        } else if hidden > 0 {
            Some(NoYes::Hidden { places: hidden })
        } else if !review.is_complete {
            let packages = review.not_checked.len();
            Some(NoYes::Incomplete { packages })
        } else if let Some((package, why)) = &self.blocked_flow {
            Some(NoYes::FlowUpdate {
                package: package.clone(),
                why: *why,
            })
        } else if self.is_over {
            Some(NoYes::Expired)
        } else {
            None
        }
    }

    /// `signed` are the signatures of the request that a yes sends once more, if it does. `room` is what the others have left for new ones.
    pub fn no_yes(
        &self,
        asked: &Asked,
        computer: &str,
        signs: Option<&Signs>,
        signed: Option<&Containers>,
        room: usize,
    ) -> Option<NoYes> {
        let of_the_review = self
            .no_yes_at_all(asked, computer)
            .or_else(|| {
                self.access
                    .iter()
                    .any(|access| !access.ticked)
                    .then_some(NoYes::AllowMoreAccess)
            })
            .or_else(|| {
                let (list, chosen) = self.chosen.missing(&self.review.choices)?;
                Some(NoYes::Choose {
                    list: list.key.clone(),
                    least: list.least,
                    most: list.most,
                    chosen,
                })
            });
        of_the_review.or_else(|| self.ticks.no_yes(signs, signed, room))
    }

    /// The ticks for which the computer has to be asked. It takes them only as it takes those of a yes, so not while too few or too many
    /// are chosen, and there's no use in asking when nobody can say yes anyway.
    pub fn ticks_to_ask_for(&self, asked: &Asked, computer: &str) -> Option<Selections> {
        let review = &self.review;
        let can = self.permissions(0).is_some_and(|its| its.ticked > 0)
            && self.no_yes_at_all(asked, computer).is_none()
            && self.chosen.missing(&review.choices).is_none();
        can.then(|| self.chosen.selections(&review.choices))
    }

    /// To how many permissions the ticks lead, and how much there can be.
    pub fn permissions(&self, room: usize) -> Option<Permissions> {
        let review = &self.review;
        let counts = review.promises.iter().map(|(key, promise)| {
            let mut lists = review.choices.iter();
            let list = lists.find(|list| list.key == *key);
            list.map_or(0, |list| promise.permissions(&self.chosen.of(list)))
        });
        (!review.promises.is_empty()).then(|| Permissions {
            ticked: counts.sum(),
            most: MAX_THINGS,
            size: self.ticks.size(),
            room,
        })
    }

    /// Whether the person will be asked who they are by this phone and by the computer. The computer asks for everything that isn't
    /// CortexKit's own.
    pub fn asks_twice(&self) -> bool {
        let is_foreign = |package: &Package| {
            !matches!(
                package.from,
                From::Publisher {
                    is_certified: true,
                    ..
                }
            )
        };
        self.again.is_none() && self.ticks.sign() && self.review.packages.iter().any(is_foreign)
    }

    /// From this moment on there's no yes with these ticks.
    pub fn last_for_a_yes(&self) -> Millis {
        self.ticks
            .last()
            .map_or(self.last, |last| last.min(self.last))
    }
}

/// Whether a skill from GitHub is the very one that was offered. A commit can be named by anybody, its content only by its digest.
fn has_content(review: &Review, asked: &Asked) -> bool {
    let its = review.package(&asked.name).map(|package| &package.from);
    match its {
        Some(From::GitHub { content }) => asked.content.as_ref() == Some(content),
        _ => asked.content.is_none(),
    }
}

/// Whether the review is about exactly what was tapped.
fn is_what_was_asked(review: &Review, asked: &Asked) -> bool {
    let subject = &review.subject;
    let fits = match (&review.change, &asked.what) {
        (Change::Add { name, version }, What::Add) => {
            *name == asked.name && version.as_ref() == Some(&asked.version)
        }
        (
            Change::Update {
                name,
                version,
                content,
            },
            What::Update { from },
        ) => {
            let its = review.package(name).map(|package| &package.status);
            *name == asked.name
                && *version == asked.version
                && *content == asked.content
                && has_content(review, asked)
                && (from.as_ref()).is_none_or(
                    |from| matches!(its, Some(Status::Updated { from: theirs }) if theirs == from),
                )
        }
        (Change::ApproveHere { name, version }, What::ApproveHere) => {
            *name == asked.name && *version == asked.version
        }
        _ => false,
    };
    fits && subject.name == asked.name
        && subject.version == asked.version
        && subject.kind == asked.kind
}

/// What can be allowed with a tick, and the first update that must be approved on a computer instead.
fn flow_update(review: &Review) -> (Vec<AccessBox>, Option<(String, FlowUpdateWhy)>) {
    let updated = review.packages.iter().filter(|package| {
        package.kind == PackageKind::Flow && matches!(package.status, Status::Updated { .. })
    });
    let mut updated = updated.peekable();
    if updated.peek().is_none() {
        return (Vec::new(), None);
    }
    let flows: BTreeMap<_, _> = review
        .flows()
        .map(|flow| (flow.package.as_str(), flow))
        .collect();
    let mut boxes = Vec::new();
    let mut blocked = None;
    for package in updated {
        let comparison = flows
            .get(package.name.as_str())
            .and_then(|flow| Some((&flow.title, flow.update.as_ref()?.access.as_ref()?)));
        let why = match comparison {
            None => FlowUpdateWhy::NotCompared,
            Some((_, access)) if access.erases_values => FlowUpdateWhy::ErasesValues,
            Some((title, access)) => {
                if !access.more.is_empty() {
                    boxes.push(AccessBox {
                        package: package.name.clone(),
                        title: title.clone(),
                        more: access.more.clone(),
                        ticked: false,
                    });
                }
                continue;
            }
        };
        blocked.get_or_insert_with(|| (package.name.clone(), why));
    }
    (boxes, blocked)
}

impl Sheet {
    pub fn new(asked: Asked, turn: &mut Turn) -> Self {
        Self {
            visit: turn.number(),
            asked,
            stage: Stage::Checking,
            held: None,
            before: None,
            last_id: None,
            gone: BTreeSet::new(),
            text: None,
            line: None,
            version: Version::default(),
            choices: ChoicesVersion(turn.number()),
            since: turn.now.steady,
            face: None,
            ticks: None,
            ticks_since: None,
            ceremony: None,
        }
    }

    /// Puts a review on the page. Whatever was chosen or tapped on another one is gone.
    pub fn shows(&mut self, mut held: Held, turn: &mut Turn) {
        if let Some(before) = &self.before {
            let packages = differences::between(before, &held.review);
            held.changed = (!packages.is_empty()).then(|| Changes {
                before: before.clone(),
                packages,
            });
        }
        self.last_id = Some(held.review.id.clone());
        (self.ticks, self.ticks_since) = (None, None);
        self.before = Some(held.review.clone());
        self.held = Some(held);
        self.text = None;
        self.choices = ChoicesVersion(turn.number());
        self.stage = Stage::Reviewing;
    }

    /// Takes the review from the page.
    pub fn lets_go(&mut self) {
        if let Some(held) = self.held.take() {
            self.gone.insert(held.review.id.clone());
        }
        self.text = None;
    }

    pub fn fails(&mut self, failure: Failure) {
        self.lets_go();
        self.stage = Stage::Failed(failure);
    }

    /// Android's prompt has to go, if there is one.
    pub fn ends_the_ceremony(&mut self, turn: &mut Turn) {
        if let Some(ceremony) = self.ceremony.take() {
            turn.act(Action::EndSign(ceremony.id));
        }
    }

    /// The moment from which this version of the page was there long enough to be read.
    pub fn ready_at(&self) -> Millis {
        self.since.saturating_add(NEW)
    }

    /// The moment from which a yes counts: what it signs was there long enough, too.
    pub fn yes_ready_at(&self) -> Millis {
        let ticks = self.ticks_since.map(|at| at.saturating_add(NEW));
        ticks.map_or(self.ready_at(), |at| at.max(self.ready_at()))
    }

    /// Whether it was.
    pub fn was_seen(&self, version: Version, turn: &Turn) -> bool {
        version == self.version && turn.now.steady >= self.ready_at()
    }

    /// Looks whether the review has run out.
    pub fn is_due(&mut self, turn: &mut Turn) {
        if let Some(held) = &mut self.held
            && !held.is_over
            && matches!(self.stage, Stage::Reviewing | Stage::Signing)
        {
            held.is_over = turn.has_come(held.last);
            held.ticks.are_over(turn);
        }
    }

    /// Gives the page a new version if something else can be read or tapped on it than before.
    pub fn finish(
        &mut self,
        computer: &str,
        signs: Option<&Signs>,
        signed: Option<&Containers>,
        room: usize,
        turn: &mut Turn,
    ) {
        let ticks = self.held.as_ref().and_then(|held| {
            let no_yes = held.no_yes(&self.asked, computer, signs, signed, room);
            held.ticks.face(no_yes)
        });
        if self.ticks != ticks {
            self.ticks = ticks;
            self.ticks_since = Some(turn.now.steady);
            self.choices = ChoicesVersion(turn.number());
        }
        let held = self.held.as_ref();
        let face = Face {
            stage: self.stage.clone(),
            review: held.map(|held| (held.review.id.clone(), held.review.digest.clone())),
            no_yes: held.and_then(|held| held.no_yes_at_all(&self.asked, computer)),
        };
        if self.face.as_ref() != Some(&face) {
            self.face = Some(face);
            self.version = Version(turn.number());
            self.since = turn.now.steady;
        }
    }

    pub fn text_page(&self) -> Option<TextPage> {
        self.text.as_ref().map(|text| TextPage {
            id: text.id,
            of: text.of.clone(),
            state: text.state,
        })
    }
}
