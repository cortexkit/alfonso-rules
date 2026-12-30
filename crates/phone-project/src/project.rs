//! The object that holds everything: what was read of the project, and the one change that can be under way.

use std::sync::Arc;

use serde::Serialize;

use crate::{
    answers::{
        Chosen, DefaultSaid, Installed, KnownKind, Listed, Preview, Receipt, read_installed,
        read_kind, read_kinds, read_listed, read_pack, read_preview, read_receipt,
    },
    held::{Held, Trouble},
    json::Unexpected,
    limits,
    rows::{
        Ending, Meaning, Member, Origin, Outside, PackId, Question, QuestionId, Refusal, Step,
        Subject, Wish,
    },
};

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// Which change an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// A question for the computer. Each has to come back in [`Project::heard`], once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// For [`Project::heard`].
    pub id: AskId,
    /// The operation of the service `entorhinal`.
    pub operation: &'static str,
    /// The parameters, as JSON.
    pub params: String,
}

/// A change to be made, once. Each has to come back in [`Project::ended`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// For [`Project::ended`].
    pub id: CallId,
    /// What to change.
    pub change: Change,
}

/// A change of the project. Whoever sends it gives it a `request_key`, which is on the storage before the first byte leaves.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Change {
    /// `project.set_domain` with this kind, or with a null.
    Kind(Option<Arc<str>>),
    /// `project.set_pack` with this name and this version.
    Pack(PackId),
    /// `project.clear_pack`.
    DefaultPack,
}

/// How a reading has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it with this code.
    Refused(&'a str),
    /// There was no answer.
    NoAnswer,
}

/// How a change has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it with this code.
    Refused(&'a str),
    /// Surely nothing has reached the computer.
    NotSent,
    /// Nobody knows whether it was made.
    NotKnown,
}

/// What has to be done after something has happened.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[must_use = "the computer has to be asked, and a yes has to go out"]
pub struct Todo {
    /// What to ask the computer, all at once.
    pub asks: Vec<Ask>,
    /// The change that the person has said yes to. **It goes at once and a single time, or not at all:** it's compared with
    /// the project of this moment.
    pub call: Option<Call>,
    /// Why an answer couldn't be read, for the record. It quotes nothing.
    pub unexpected: Option<Unexpected>,
}

/// Which of the operations for a change this computer has for this phone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    /// `project.set_domain`.
    pub set_kind: bool,
    /// `project.pack_change_preview`.
    pub preview: bool,
    /// `project.set_pack`.
    pub set_pack: bool,
    /// `project.clear_pack`.
    pub clear_pack: bool,
}

impl Offers {
    /// `has` says whether an operation is in the computer's list.
    pub fn of(has: impl Fn(&str) -> bool) -> Self {
        Self {
            set_kind: has("project.set_domain"),
            preview: has(PREVIEW),
            set_pack: has("project.set_pack"),
            clear_pack: has("project.clear_pack"),
        }
    }

    /// Whether this can be done there. A kind can also be changed without a preview, and then nobody knows what it means.
    fn allow(self, wish: &Wish) -> bool {
        match wish {
            Wish::Kind(_) => self.set_kind,
            Wish::Pack(_) => self.preview && self.set_pack,
            Wish::DefaultPack => self.preview && self.clear_pack,
        }
    }

    pub(crate) fn allow_nothing(self) -> bool {
        !self.set_kind && !(self.preview && (self.set_pack || self.clear_pack))
    }
}

const PREVIEW: &str = "project.pack_change_preview";

/// What a reading is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum About {
    Listed,
    Kind,
    Pack,
    /// What the default is, while the project follows it.
    Default,
    Kinds,
    Installed,
    /// What the change means that the person has just chosen.
    Preview,
}

/// What a change is compared with: the kind and the chosen pack, as the person saw them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Base {
    pub kind: Option<Arc<str>>,
    pub pack: Option<PackId>,
}

/// A question with what it was asked about.
#[derive(Clone, Debug)]
struct Asked {
    question: Question,
    wish: Wish,
    base: Base,
}

#[derive(Debug)]
enum Doing {
    Checking {
        ask: AskId,
        subject: Subject,
        wish: Wish,
        base: Base,
    },
    Ask(Asked),
    CantCheck(Subject),
    NoReplacement,
    /// The yes is there, and the project is read once more. Only what was asked for after the yes counts.
    Comparing {
        asked: Asked,
        after: u64,
    },
    Sending {
        asked: Asked,
        call: CallId,
    },
    NotKnown {
        asked: Asked,
        call: CallId,
        /// Only what was asked for after the end counts.
        after: u64,
    },
    Ended(Subject, Ending),
}

/// What the last change from this page has replaced.
#[derive(Debug)]
struct Former {
    was: Wish,
    /// What the change has made. When the project isn't like this any more, somebody else has changed it, and going back would
    /// undo that.
    made: Wish,
}

/// The page of one project on one computer, from its opening to its closing.
///
/// The same project on another computer is another page, because each computer has its own folders and packages. See the
/// [crate](crate) for how it's used.
#[derive(Debug)]
pub struct Project {
    id: Arc<str>,
    pub(crate) computer: Arc<str>,
    pub(crate) members: Option<Result<Arc<[Member]>, ()>>,
    pub(crate) offers: Option<Offers>,
    pub(crate) listed: Held<Listed>,
    pub(crate) kind: Held<Option<Arc<str>>>,
    pub(crate) pack: Held<Option<Chosen>>,
    pub(crate) default: Held<DefaultSaid>,
    pub(crate) kinds: Held<Vec<KnownKind>>,
    pub(crate) installed: Held<Installed>,
    /// The readings under way.
    open: Vec<(AskId, About)>,
    /// The last number that was given to a reading, a call, a question or an end.
    number: u64,
    doing: Option<Doing>,
    former: Option<Former>,
}

#[derive(Serialize)]
struct Params<'a> {
    project_id: &'a str,
    /// The inner `None` asks about no kind. Without the member the computer takes the kind that the project has.
    #[serde(skip_serializing_if = "Option::is_none")]
    domain: Option<Option<&'a str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<&'a str>,
}

impl Project {
    /// A page that has just been opened. `computer` is what the person calls it.
    pub fn new(id: impl Into<Arc<str>>, computer: impl Into<Arc<str>>) -> Self {
        Self {
            id: id.into(),
            computer: computer.into(),
            members: None,
            offers: None,
            listed: Held::default(),
            kind: Held::default(),
            pack: Held::default(),
            default: Held::default(),
            kinds: Held::default(),
            installed: Held::default(),
            open: Vec::new(),
            number: 0,
            doing: None,
            former: None,
        }
    }

    /// The person calls the computer something else now.
    pub fn set_computer(&mut self, name: impl Into<Arc<str>>) {
        self.computer = name.into();
    }

    /// Who works in the project on this computer, in any order. `None` if that can't be read.
    pub fn set_members(&mut self, members: Option<Vec<Member>>) {
        self.members = Some(members.ok_or(()).map(|mut members| {
            // The order within the two groups is the caller's.
            members.sort_by_key(|member| !member.leads);
            members.into()
        }));
    }

    /// Which operations the computer has for this phone. To be called again whenever its list changes: it can grant more later.
    pub fn set_offers(&mut self, offers: Offers) {
        self.offers = Some(offers);
        let is_over = match &self.doing {
            Some(Doing::Checking { wish, .. } | Doing::Ask(Asked { wish, .. })) => {
                !offers.allow(wish)
            }
            _ => false,
        };
        if is_over {
            self.doing = None;
        }
    }

    /// Reads the whole page. It's to be called when the page opens, when the app comes to the front with it, when the computer has
    /// a new session, and every now and then while it's shown.
    pub fn read(&mut self) -> Todo {
        let mut todo = Todo::default();
        self.read_all(&mut todo);
        todo
    }

    fn read_all(&mut self, todo: &mut Todo) {
        self.ask(About::Listed, "enumerate", "{}".into(), todo);
        self.ask(About::Kinds, "project.kinds", "{}".into(), todo);
        self.ask(About::Installed, "catalog.installed", "{}".into(), todo);
        self.read_project(todo);
    }

    /// Reads what a change can change.
    fn read_project(&mut self, todo: &mut Todo) {
        let params = self.params(None, None);
        self.ask(About::Kind, "project.get_domain", params.clone(), todo);
        self.ask(About::Pack, "project.get_pack", params, todo);
    }

    /// What the default is can only be asked with the preview of a change back to it, which changes nothing.
    fn read_default(&mut self, todo: &mut Todo) {
        let follows = self.pack.sure().is_some_and(Option::is_none);
        if follows && self.offers.is_none_or(|offers| offers.preview) {
            let params = self.params(None, None);
            self.ask(About::Default, PREVIEW, params, todo);
        }
    }

    fn params(&self, domain: Option<Option<&str>>, pack: Option<&PackId>) -> String {
        let params = Params {
            project_id: &self.id,
            domain,
            name: pack.map(|pack| &*pack.name),
            version: pack.map(|pack| &*pack.version),
        };
        serde_json::to_string(&params).expect("texts can always be written")
    }

    fn ask(
        &mut self,
        about: About,
        operation: &'static str,
        params: String,
        todo: &mut Todo,
    ) -> AskId {
        let id = AskId(self.next_number());
        self.open.push((id, about));
        todo.asks.push(Ask {
            id,
            operation,
            params,
        });
        id
    }

    fn next_number(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    /// How a reading has ended. A computer without a session is waited for like for every tap, and then its reading ends with
    /// [`Came::NoAnswer`].
    pub fn heard(&mut self, id: AskId, came: Came<'_>) -> Todo {
        let mut todo = Todo::default();
        let Some(at) = self.open.iter().position(|(open, _)| *open == id) else {
            return todo;
        };
        let (_, about) = self.open.remove(at);
        let number = id.0;
        let project = &*self.id;
        let strange = &mut todo.unexpected;
        match about {
            About::Listed => {
                let came = read(came, strange, |body| read_listed(body, project));
                let came = came.and_then(|listed| listed.ok_or(Trouble::Gone));
                self.listed.take(number, came);
            }
            About::Kinds => {
                self.kinds.take(number, read(came, strange, read_kinds));
            }
            About::Installed => {
                self.installed
                    .take(number, read(came, strange, read_installed));
            }
            About::Default => {
                let came = read(came, strange, |body| read_preview(body, project));
                // An answer about a chosen pack is about another moment. The next reading of the pack asks anew.
                let came = came.and_then(|preview| match preview.current {
                    None => Ok(preview.default),
                    Some(_) => Err(Trouble::CantRead),
                });
                self.default.take(number, came);
            }
            About::Kind => {
                let came = read(came, strange, |body| read_kind(body, project));
                if self.kind.take(number, came) {
                    // Each kind has a default of its own.
                    self.default.clear();
                    self.default.forget_what_is_under_way(self.number);
                    self.read_default(&mut todo);
                }
                self.project_was_read(&mut todo);
            }
            About::Pack => {
                let is_newest = number > self.pack.heard;
                let came = read(came, strange, |body| read_pack(body, project));
                if self.pack.take(number, came) {
                    self.default.clear();
                    self.default.forget_what_is_under_way(self.number);
                }
                if is_newest {
                    self.read_default(&mut todo);
                }
                self.project_was_read(&mut todo);
            }
            About::Preview => self.preview_came(id, came, &mut todo),
        }
        todo
    }

    /// How the project stands, if both parts are known for sure.
    pub(crate) fn base(&self) -> Option<Base> {
        Some(Base {
            kind: self.kind.sure()?.clone(),
            pack: self.pack.sure()?.as_ref().map(|chosen| chosen.id.clone()),
        })
    }

    pub(crate) fn is_gone(&self) -> bool {
        let all = [self.listed.trouble, self.kind.trouble, self.pack.trouble];
        all.contains(&Some(Trouble::Gone))
    }

    /// Whether the computer has said that the project isn't like this any more. A reading that has brought nothing says nothing.
    fn is_another(&self, base: &Base) -> bool {
        let kind = self.kind.sure().is_some_and(|kind| *kind != base.kind);
        let pack = self.pack.sure();
        kind || pack.is_some_and(|pack| pack.as_ref().map(|its| &its.id) != base.pack.as_ref())
    }

    /// Whether this is so by now. `None` if nobody knows. A pack is chosen by its name, and the computer updates it by itself.
    fn is_so(&self, wish: &Wish) -> Option<bool> {
        Some(match wish {
            Wish::Kind(kind) => self.kind.sure()? == kind,
            Wish::Pack(pack) => {
                (self.pack.sure()?.as_ref()).is_some_and(|its| its.id.name == pack.name)
            }
            Wish::DefaultPack => self.pack.sure()?.is_none(),
        })
    }

    /// The kind or the pack was read, and it's looked at what that means for the change that is under way.
    fn project_was_read(&mut self, todo: &mut Todo) {
        let is_undone =
            (self.former.as_ref()).is_some_and(|former| self.is_so(&former.made) == Some(false));
        if is_undone {
            self.former = None;
        }
        self.doing = match self.doing.take() {
            Some(
                Doing::Checking { subject, base, .. }
                | Doing::Ask(Asked {
                    question: Question { subject, .. },
                    base,
                    ..
                }),
            ) if self.is_gone() || self.is_another(&base) => Some(self.has_changed(subject)),
            Some(Doing::Comparing { asked, after }) => Some(self.compare(asked, after, todo)),
            Some(Doing::NotKnown { asked, call, after }) => Some(self.judge(asked, call, after)),
            other => other,
        };
    }

    fn has_changed(&self, subject: Subject) -> Doing {
        let ending = if self.is_gone() {
            refused("project_unknown")
        } else {
            Ending::Changed
        };
        Doing::Ended(subject, ending)
    }

    /// The change goes out only if the project is as it was on the screen.
    fn compare(&mut self, asked: Asked, after: u64, todo: &mut Todo) -> Doing {
        if self.is_gone() || self.is_another(&asked.base) {
            return self.has_changed(asked.question.subject);
        }
        if self.kind.heard <= after || self.pack.heard <= after {
            return Doing::Comparing { asked, after };
        }
        if self.base().is_none() {
            return Doing::Ended(asked.question.subject, Ending::NotSent);
        }
        let call = CallId(self.next_number());
        let change = match &asked.wish {
            Wish::Kind(kind) => Change::Kind(kind.clone()),
            Wish::Pack(pack) => Change::Pack(pack.clone()),
            Wish::DefaultPack => Change::DefaultPack,
        };
        todo.call = Some(Call { id: call, change });
        Doing::Sending { asked, call }
    }

    /// Nobody has heard how the change has ended, so the project itself has to say it.
    fn judge(&mut self, asked: Asked, call: CallId, after: u64) -> Doing {
        let heard = match &asked.wish {
            Wish::Kind(_) => self.kind.heard,
            Wish::Pack(_) | Wish::DefaultPack => self.pack.heard,
        };
        let was = before(&asked);
        if heard > after {
            if self.is_so(&asked.wish) == Some(true) {
                self.former = Some(Former {
                    was,
                    made: asked.wish,
                });
                return Doing::Ended(asked.question.subject, Ending::Saved);
            }
            if self.is_so(&was) == Some(false) {
                return Doing::Ended(asked.question.subject, Ending::Changed);
            }
        }
        // As before isn't "not saved": the computer may still be asking who is there.
        Doing::NotKnown { asked, call, after }
    }

    /// The person has chosen something from [`Page::kinds`](crate::Page::kinds) or [`Page::packs`](crate::Page::packs), or wants
    /// to go [back](crate::Page::back). It takes the place of what was chosen before. Nothing happens for something that isn't
    /// offered, that is so already, or while a change is on its way.
    pub fn choose(&mut self, wish: &Wish) -> Todo {
        let mut todo = Todo::default();
        let offered = self.offered(wish).filter(|_| !self.is_busy());
        let (Some(subject), Some(base)) = (offered, self.base()) else {
            return todo;
        };
        let has_preview = self.offers.is_some_and(|offers| offers.preview);
        let params = match wish {
            Wish::Kind(_) if self.pack.sure().is_some_and(Option::is_some) => {
                let meaning = self.keeps_its_pack();
                self.asks(subject, wish.clone(), base, meaning);
                return todo;
            }
            Wish::Kind(_) if !has_preview => {
                self.asks(subject, wish.clone(), base, Meaning::NotKnown);
                return todo;
            }
            Wish::Kind(kind) => self.params(Some(kind.as_deref()), None),
            Wish::Pack(pack) => self.params(None, Some(pack)),
            Wish::DefaultPack => self.params(None, None),
        };
        let ask = self.ask(About::Preview, PREVIEW, params, &mut todo);
        self.doing = Some(Doing::Checking {
            ask,
            subject,
            wish: wish.clone(),
            base,
        });
        todo
    }

    /// The person has said yes, and the end isn't there yet.
    pub(crate) fn is_busy(&self) -> bool {
        matches!(
            self.doing,
            Some(Doing::Comparing { .. } | Doing::Sending { .. })
        )
    }

    fn asks(&mut self, subject: Subject, wish: Wish, base: Base, meaning: Meaning) {
        let question = Question {
            id: QuestionId(self.next_number()),
            subject,
            meaning,
        };
        self.doing = Some(Doing::Ask(Asked {
            question,
            wish,
            base,
        }));
    }

    fn preview_came(&mut self, id: AskId, came: Came<'_>, todo: &mut Todo) {
        // An answer to an earlier choice says nothing about this one.
        let is_it = |doing: &mut Doing| matches!(doing, Doing::Checking { ask, .. } if *ask == id);
        let Some(Doing::Checking {
            subject,
            wish,
            base,
            ..
        }) = self.doing.take_if(is_it)
        else {
            return;
        };
        let preview = match came {
            Came::Answer(body) => match read_preview(body, &self.id) {
                Ok(preview) => preview,
                Err(unexpected) => {
                    todo.unexpected = Some(unexpected);
                    self.doing = Some(Doing::CantCheck(subject));
                    return;
                }
            },
            Came::Refused(code @ ("project_unknown" | "pin_conflict")) => {
                self.doing = Some(Doing::Ended(subject, ending(code)));
                return self.read_all(todo);
            }
            // The kind can be changed all the same, and the person reads that nobody knows what it means. A pack can't: there the
            // answer also says whether it's still the same one.
            Came::Refused(_) | Came::NoAnswer if matches!(wish, Wish::Kind(_)) => {
                return self.asks(subject, wish, base, Meaning::NotKnown);
            }
            Came::Refused(_) | Came::NoAnswer => {
                self.doing = Some(Doing::CantCheck(subject));
                return;
            }
        };
        if preview.current != base.pack {
            self.doing = Some(Doing::Ended(subject, Ending::Changed));
            return self.read_all(todo);
        }
        let asked_about = match &wish {
            Wish::Pack(pack) => Some(pack),
            Wish::Kind(_) | Wish::DefaultPack => None,
        };
        if preview.target.as_ref() != asked_about {
            todo.unexpected = Some(Unexpected::new("`target_pack` is another pack"));
            self.doing = Some(Doing::CantCheck(subject));
            return;
        }
        match self.meaning(&wish, &preview) {
            Some(meaning) => self.asks(subject, wish, base, meaning),
            None => self.doing = Some(Doing::NoReplacement),
        }
    }

    /// `None` if a project would lose its pack and nobody can say which one takes over.
    fn meaning(&self, wish: &Wish, preview: &Preview) -> Option<Meaning> {
        let outside = match preview.outside {
            Some(0) => Outside::None,
            Some(count) => Outside::Memories(count),
            None => Outside::CantRead,
        };
        let uses = |pack: &PackId, from| Meaning::Uses {
            pack: self.shown(pack),
            from,
            outside,
        };
        Some(match (wish, &preview.default, preview.outside) {
            (Wish::Pack(pack), ..) => uses(pack, Origin::Chosen),
            // What a computer says about a default counts only together with the number: without it, it hasn't looked.
            (Wish::Kind(_), DefaultSaid::Pack(pack, from), Some(_)) => uses(pack, *from),
            (Wish::Kind(_), DefaultSaid::Nothing, Some(memories)) => {
                Meaning::StopsSaving { memories }
            }
            (Wish::Kind(_), ..) => Meaning::NotKnown,
            (Wish::DefaultPack, DefaultSaid::Pack(pack, from), _) => uses(pack, *from),
            (Wish::DefaultPack, ..) => return None,
        })
    }

    /// The person has said yes to this question. The project is read once more, and the change goes out in the [`Todo`] of the
    /// answer that shows it as it was on the screen. Nothing happens if the question isn't the one that is asked any more.
    pub fn confirm(&mut self, question: QuestionId) -> Todo {
        let mut todo = Todo::default();
        let is_it =
            |doing: &mut Doing| matches!(doing, Doing::Ask(asked) if asked.question.id == question);
        if let Some(Doing::Ask(asked)) = self.doing.take_if(is_it) {
            let after = self.number;
            self.read_project(&mut todo);
            self.doing = Some(Doing::Comparing { asked, after });
        }
        todo
    }

    /// The person doesn't want to change it, or has read how it has ended. A change that is on its way, or of which nobody knows
    /// the end, goes on: the screen may close its sheet, and the page still has the [`Step`](crate::Step).
    pub fn dismiss(&mut self) {
        let goes_on = matches!(
            self.doing,
            Some(Doing::Comparing { .. } | Doing::Sending { .. } | Doing::NotKnown { .. })
        );
        if !goes_on {
            self.doing = None;
        }
    }

    /// The person wants to know what has become of a change without an answer. It's never sent again: the project is read, and
    /// says it by itself.
    pub fn check_status(&mut self) -> Todo {
        let mut todo = Todo::default();
        if matches!(self.doing, Some(Doing::NotKnown { .. })) {
            self.read_project(&mut todo);
        }
        todo
    }

    /// How a change has ended. After [`End::NotKnown`] it may come once more, when somebody has found out.
    pub fn ended(&mut self, id: CallId, end: End<'_>) -> Todo {
        let mut todo = Todo::default();
        let is_it = |doing: &mut Doing| match doing {
            Doing::Sending { call, .. } | Doing::NotKnown { call, .. } => *call == id,
            _ => false,
        };
        let Some(Doing::Sending { asked, call } | Doing::NotKnown { asked, call, .. }) =
            self.doing.take_if(is_it)
        else {
            return todo;
        };
        // What was asked for before may still show the project without the change.
        let after = self.next_number();
        self.kind.forget_what_is_under_way(after);
        self.pack.forget_what_is_under_way(after);
        let subject = asked.question.subject.clone();
        self.doing = Some(match end {
            End::NotSent => Doing::Ended(subject, Ending::NotSent),
            End::Refused(code) => Doing::Ended(subject, ending(code)),
            End::NotKnown => Doing::NotKnown { asked, call, after },
            End::Answer(body) => match read_receipt(body, &self.id, &asked.wish) {
                Ok((receipt, has_changed)) => {
                    self.is_saved(asked, receipt, has_changed);
                    Doing::Ended(subject, Ending::Saved)
                }
                Err(unexpected) => {
                    todo.unexpected = Some(unexpected);
                    Doing::NotKnown { asked, call, after }
                }
            },
        });
        // Another version of the pack, or a project that is gone, changes the lists, too.
        match self.doing {
            Some(Doing::Ended(_, Ending::Changed | Ending::Refused { .. })) => {
                self.read_all(&mut todo);
            }
            _ => self.read_project(&mut todo),
        }
        todo
    }

    /// The answer says how the project stands now, so the page has it before the next reading.
    fn is_saved(&mut self, asked: Asked, receipt: Receipt, has_changed: bool) {
        let after = self.next_number();
        match receipt {
            Receipt::Kind(kind) => self.kind.take(after, Ok(kind)),
            Receipt::Pack(pack) => self.pack.take(after, Ok(pack)),
        };
        self.default.clear();
        self.default.forget_what_is_under_way(after);
        if has_changed {
            self.former = Some(Former {
                was: before(&asked),
                made: asked.wish,
            });
        }
    }

    /// The change that is under way, for the screen.
    pub(crate) fn step(&self) -> Option<Step> {
        Some(match self.doing.as_ref()? {
            Doing::Checking { subject, .. } => Step::Checking(subject.clone()),
            Doing::Ask(asked) => Step::Ask(asked.question.clone()),
            Doing::CantCheck(subject) => Step::CantCheck(subject.clone()),
            Doing::NoReplacement => Step::NoReplacement,
            Doing::Comparing { asked, .. } | Doing::Sending { asked, .. } => {
                Step::Sending(asked.question.clone())
            }
            Doing::NotKnown { asked, after, .. } => {
                let about = match asked.wish {
                    Wish::Kind(_) => About::Kind,
                    Wish::Pack(_) | Wish::DefaultPack => About::Pack,
                };
                Step::NotKnown {
                    question: asked.question.clone(),
                    is_looking: (self.open.iter())
                        .any(|(ask, its)| *its == about && ask.0 > *after),
                }
            }
            Doing::Ended(subject, ending) => Step::Ended {
                subject: subject.clone(),
                ending: ending.clone(),
            },
        })
    }

    /// What the last change has replaced, while nothing else is on its way.
    pub(crate) fn former(&self) -> Option<&Wish> {
        let is_busy = matches!(
            self.doing,
            Some(Doing::Comparing { .. } | Doing::Sending { .. } | Doing::NotKnown { .. })
        );
        (self.former.as_ref())
            .filter(|_| !is_busy)
            .map(|former| &former.was)
    }
}

/// What would bring the project back to how it was before this change.
fn before(asked: &Asked) -> Wish {
    match (&asked.wish, &asked.base.pack) {
        (Wish::Kind(_), _) => Wish::Kind(asked.base.kind.clone()),
        (Wish::Pack(_) | Wish::DefaultPack, Some(pack)) => Wish::Pack(pack.clone()),
        (Wish::Pack(_) | Wish::DefaultPack, None) => Wish::DefaultPack,
    }
}

fn read<T>(
    came: Came<'_>,
    strange: &mut Option<Unexpected>,
    read: impl FnOnce(&[u8]) -> Result<T, Unexpected>,
) -> Result<T, Trouble> {
    match came {
        Came::Answer(body) => read(body).map_err(|unexpected| {
            *strange = Some(unexpected);
            Trouble::CantRead
        }),
        Came::Refused("project_unknown") => Err(Trouble::Gone),
        Came::Refused(_) | Came::NoAnswer => Err(Trouble::CantRead),
    }
}

/// What the code of a refusal means. For each of them the computer has changed nothing.
fn ending(code: &str) -> Ending {
    match code {
        // The computer says the same when nobody has answered in time.
        "operator_declined" => Ending::Declined,
        // The project isn't any more as it was when the request came, or the pack has another version.
        "operator_approval_stale" | "pin_conflict" => Ending::Changed,
        code => refused(code),
    }
}

fn refused(code: &str) -> Ending {
    let why = match code {
        "project_unknown" => Refusal::ProjectGone,
        "package_not_installed" => Refusal::NotInstalled,
        "version_tombstoned" | "version_revoked" => Refusal::VersionBlocked,
        "not_project_pack" => Refusal::NotForProjects,
        "key_unknown" => Refusal::PublisherNotTrusted,
        "operator_presence_unavailable" => Refusal::CantVerify,
        "operator_confirmation_busy" => Refusal::VerifyingAnother,
        "caller_forbidden" | "write_not_permitted" => Refusal::NotAllowed,
        _ => Refusal::Other,
    };
    let is_code = (1..=limits::CODE).contains(&code.len())
        && (code.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    Ending::Refused {
        why,
        code: is_code.then(|| code.into()),
    }
}
