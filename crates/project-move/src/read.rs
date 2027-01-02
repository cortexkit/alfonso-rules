//! Reading what the computer says. An answer is taken whole or not at all, because a person decides by it. Members that this crate doesn't
//! know are ignored: a newer computer may send more.

use cause_words::{Cause, Causes, Started};
use serde_json::{Value, json, value::RawValue};
use service_answers::answer::{Fields, plain};

use crate::Came;

/// The answer to a preview or a move, in bytes. A whole preview with twenty long names has a few thousand.
const ANSWER: usize = 256 * 1024;
/// The list of all projects, in bytes.
const PLACES: usize = 8 * 1024 * 1024;
/// The workspaces or the projects in that list.
const ROWS: usize = 20_000;
/// The Fonsos, and the links, in a preview. The computer sends no more and says with a total how many there are.
const LISTED: usize = 20;
/// The reasons in a preview.
const BLOCKERS: usize = 10;
/// An id, or the digest of a preview, in bytes. They are compared and sent back, so a longer one is refused and never cut.
const ID: usize = 1_024;

/// Something with an id and the name that a person gave it. The name can be empty or have nothing in it that can be seen.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Named {
    pub(crate) id: String,
    pub(crate) name: String,
}

/// What came back for a request.
pub(crate) enum Heard<T> {
    Answer(T),
    Refused(Refusal),
    /// It certainly never left this device.
    NotSent,
    /// Nothing came, or nothing that can be read. The request can have been carried out all the same.
    Nothing,
}

/// A no of the computer.
pub(crate) struct Refusal {
    pub(crate) code: String,
    /// The computer's own sentence.
    pub(crate) message: Option<String>,
    pub(crate) causes: Vec<Cause>,
    /// A cause says that the work had begun, or that the computer itself doesn't know.
    pub(crate) may_have_begun: bool,
}

/// A Fonso of the project that reports to one outside of it.
pub(crate) struct Link {
    pub(crate) fonso: String,
    pub(crate) supervisor: String,
    /// The name of the supervisor's workspace.
    pub(crate) workspace: Option<String>,
}

/// One reason why the project can't be moved.
pub(crate) struct Blocker {
    /// `None` if nobody can read which one it is. It's in the way all the same.
    pub(crate) cause: Option<Cause>,
    /// What the computer says about it itself, for a cause that this app doesn't know yet.
    pub(crate) message: Option<String>,
}

/// What a move would do, as the computer has worked it out.
pub(crate) struct Preview {
    pub(crate) project: Named,
    pub(crate) from: Option<Named>,
    pub(crate) to: Named,
    pub(crate) fonsos: Vec<Named>,
    pub(crate) fonsos_total: u64,
    pub(crate) links: Vec<Link>,
    pub(crate) links_total: u64,
    pub(crate) blockers: Vec<Blocker>,
    /// Stands for all of the above. The computer moves nothing if it has another one by then.
    pub(crate) digest: String,
}

/// What the computer says after it has moved a project.
pub(crate) struct Assigned {
    pub(crate) project: String,
    pub(crate) workspace: String,
    pub(crate) generation: Option<u64>,
}

/// A project in the list.
pub(crate) struct Project {
    pub(crate) named: Named,
    pub(crate) workspace: Option<String>,
}

/// The list of all projects and workspaces.
pub(crate) struct Places {
    /// Which count `generation` belongs to. It's another one after the service was set up anew.
    pub(crate) incarnation: Option<String>,
    /// Grows with every change, so it says which of two lists is the newer one.
    pub(crate) generation: Option<u64>,
    pub(crate) workspaces: Vec<Named>,
    pub(crate) projects: Vec<Project>,
    /// Every row could be read, and the rows fit together.
    pub(crate) is_whole: bool,
}

pub(crate) fn preview(came: Came<'_>) -> Heard<Preview> {
    heard(came, |fields| {
        let list = |name, most| list(fields, name).filter(|list| list.len() <= most);
        let from = match member(fields, "from") {
            Member::Absent => None,
            member => Some(named(&object(member)?)?),
        };
        let blockers: Vec<Blocker> = list("blocked_by", BLOCKERS)?
            .into_iter()
            .map(blocker)
            .collect();
        let digest = id(fields, "plan_digest");
        // A digest is only needed to move the project, and the reasons are worth showing without one.
        let digest = match digest {
            None if blockers.is_empty() => return None,
            digest => digest.unwrap_or_default(),
        };
        let fonsos = list("fonsos", LISTED)?.into_iter().map(|raw| {
            let fonso = Fields::of(raw);
            raw.get().starts_with('{').then_some(())?;
            Some(Named {
                id: id(&fonso, "id").unwrap_or_default(),
                name: text(&fonso, "name")?,
            })
        });
        let fonsos: Vec<Named> = fonsos.collect::<Option<_>>()?;
        let links = list("crossing_links", LISTED)?.into_iter().map(|raw| {
            let link = Fields::of(raw);
            raw.get().starts_with('{').then_some(())?;
            Some(Link {
                fonso: text(&link, "fonso")?,
                supervisor: text(&link, "supervisor")?,
                workspace: Some(text(&link, "workspace")?).filter(|name| !name.is_empty()),
            })
        });
        let links: Vec<Link> = links.collect::<Option<_>>()?;
        Some(Preview {
            project: named(&object(member(fields, "project"))?)?,
            from,
            to: named(&object(member(fields, "to"))?)?,
            fonsos_total: total(fields, "fonsos_total", fonsos.len())?,
            fonsos,
            links_total: total(fields, "crossing_links_total", links.len())?,
            links,
            blockers,
            digest,
        })
    })
}

pub(crate) fn assigned(came: Came<'_>) -> Heard<Assigned> {
    heard(came, |fields| {
        Some(Assigned {
            project: id(fields, "projectId")?,
            workspace: id(fields, "workspaceId")?,
            generation: count(fields, "generation"),
        })
    })
}

/// The list, as far as it can be read. `None` if it isn't one at all.
pub(crate) fn places(came: Came<'_>) -> Option<Places> {
    let Came::Said(bytes) = came else {
        return None;
    };
    let fields = opened(bytes, PLACES).and_then(Result::ok)?;
    let rows = |name| list(&fields, name).filter(|rows: &Vec<_>| rows.len() <= ROWS);
    let (workspaces, projects) = (rows("workspaces")?, rows("projects")?);
    let mut is_whole = true;
    let mut read = Places {
        incarnation: id(&fields, "incarnation"),
        generation: count(&fields, "generation"),
        workspaces: Vec::new(),
        projects: Vec::new(),
        is_whole: false,
    };
    for raw in workspaces {
        let row = Fields::of(raw);
        match (id(&row, "workspaceId"), row.one("name").map(plain)) {
            (Some(id), Some(Ok(name))) => read.workspaces.push(Named { id, name }),
            _ => is_whole = false,
        }
    }
    for raw in projects {
        let row = Fields::of(raw);
        let workspace = match member(&row, "workspaceId") {
            Member::Absent => Some(None),
            _ => id(&row, "workspaceId").map(Some),
        };
        match (id(&row, "projectId"), workspace) {
            (Some(id), Some(workspace)) => {
                let name = text(&row, "name").unwrap_or_default();
                let named = Named { id, name };
                read.projects.push(Project { named, workspace });
            }
            _ => is_whole = false,
        }
    }
    let mut spaces: Vec<&str> = read.workspaces.iter().map(|one| one.id.as_str()).collect();
    spaces.sort_unstable();
    let mut ids: Vec<&str> = read
        .projects
        .iter()
        .map(|one| one.named.id.as_str())
        .collect();
    ids.sort_unstable();
    let has_twins = |sorted: &[&str]| sorted.windows(2).any(|pair| pair.first() == pair.last());
    let is_listed = |id: &String| spaces.binary_search(&id.as_str()).is_ok();
    // A project in a workspace that isn't listed says that a workspace is missing there.
    let fits = (read.projects.iter()).all(|one| one.workspace.as_ref().is_none_or(is_listed));
    // Without its number nobody can tell an old list from a new one.
    let has_number = read.incarnation.is_some() && read.generation.is_some();
    read.is_whole = is_whole && fits && has_number && !has_twins(&spaces) && !has_twins(&ids);
    Some(read)
}

fn heard<T>(came: Came<'_>, read: impl FnOnce(&Fields<'_>) -> Option<T>) -> Heard<T> {
    let bytes = match came {
        Came::Said(bytes) => bytes,
        Came::NotSent => return Heard::NotSent,
        Came::Nothing => return Heard::Nothing,
    };
    match opened(bytes, ANSWER) {
        Some(Ok(fields)) => read(&fields).map_or(Heard::Nothing, Heard::Answer),
        Some(Err(refusal)) => Heard::Refused(refusal),
        None => Heard::Nothing,
    }
}

/// The members of an answer, or the no in its place. Both can stand in a `result`, and a no also under `error` or as the whole body. `None`
/// if it's neither.
fn opened(bytes: &[u8], most: usize) -> Option<Result<Fields<'_>, Refusal>> {
    if bytes.len() > most {
        return None;
    }
    let mut fields: Fields<'_> = serde_json::from_slice(bytes).ok()?;
    if fields.has("result") {
        if fields.has("error") {
            return None;
        }
        fields = object(member(&fields, "result"))?;
    }
    if fields.has("error") {
        let raw = fields.one("error")?;
        return match plain::<String>(raw) {
            Ok(code) => refusal(code, None, None).map(Err),
            Err(_) => no(&object(Member::Value(raw))?).map(Err),
        };
    }
    if fields.has("code") && fields.has("message") {
        return no(&fields).map(Err);
    }
    Some(Ok(fields))
}

fn no(fields: &Fields<'_>) -> Option<Refusal> {
    refusal(
        fields.text("code")?,
        fields.text("message"),
        fields.one("detail").and_then(|raw| plain(raw).ok()),
    )
}

/// `None` for a no without a code: nobody knows what was refused.
fn refusal(code: String, message: Option<String>, detail: Option<Value>) -> Option<Refusal> {
    let causes = detail.as_ref().and_then(Causes::from_detail);
    let causes = causes.map(Causes::into_vec).unwrap_or_default();
    let began = causes.iter().filter_map(|cause| cause.started.as_ref());
    let may_have_begun = began.into_iter().any(|began| began.as_str() != Started::NO);
    (!code.trim().is_empty()).then_some(Refusal {
        code,
        message,
        causes,
        may_have_begun,
    })
}

fn blocker(raw: &RawValue) -> Blocker {
    // The reader of causes takes a list, and leaves out what it can't read.
    let cause = plain::<Value>(raw)
        .ok()
        .and_then(|cause| Causes::from_object(&json!({ "causes": [cause] })))
        .and_then(|causes| causes.into_vec().into_iter().next());
    Blocker {
        cause,
        message: Fields::of(raw).text("message"),
    }
}

enum Member<'a> {
    /// It isn't there, or it's null.
    Absent,
    /// It's there twice, and nobody can say which one counts.
    Unclear,
    Value(&'a RawValue),
}

fn member<'a>(fields: &Fields<'a>, name: &str) -> Member<'a> {
    let mut found = fields.all().filter(|(field, _)| *field == name);
    match (found.next(), found.next()) {
        (None, _) => Member::Absent,
        (Some(_), Some(_)) => Member::Unclear,
        (Some((_, raw)), None) if raw.get() == "null" => Member::Absent,
        (Some((_, raw)), None) => Member::Value(raw),
    }
}

fn object(member: Member<'_>) -> Option<Fields<'_>> {
    let Member::Value(raw) = member else {
        return None;
    };
    raw.get().starts_with('{').then(|| Fields::of(raw))
}

fn list<'a>(fields: &Fields<'a>, name: &str) -> Option<Vec<&'a RawValue>> {
    serde_json::from_str(fields.one(name)?.get()).ok()
}

fn named(fields: &Fields<'_>) -> Option<Named> {
    Some(Named {
        id: id(fields, "id")?,
        name: text(fields, "name")?,
    })
}

/// A text for the person: empty if it isn't there, and `None` if it can't be read.
fn text(fields: &Fields<'_>, name: &str) -> Option<String> {
    match member(fields, name) {
        Member::Absent => Some(String::new()),
        Member::Unclear => None,
        Member::Value(raw) => plain(raw).ok(),
    }
}

fn id(fields: &Fields<'_>, name: &str) -> Option<String> {
    fields.text(name).filter(|id| id.len() <= ID)
}

fn count(fields: &Fields<'_>, name: &str) -> Option<u64> {
    plain(fields.one(name)?).ok()
}

/// How many there are of a list that may be cut. It can't be fewer than were sent.
fn total(fields: &Fields<'_>, name: &str, sent: usize) -> Option<u64> {
    count(fields, name).filter(|total| *total >= sent as u64)
}
