//! A pretend computer with workspaces, projects and Fonsos. It answers the three operations as the service does.

use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};

use project_move::{ASSIGN, PLACES, PREVIEW};
use serde_json::{Value, json};

pub const PROJECT: &str = "pj-harbour";
pub const HOME: &str = "wk-home";
pub const GARDEN: &str = "wk-garden";
pub const ORCHARD: &str = "wk-orchard";

#[derive(Clone, Debug)]
pub struct Fonso {
    pub name: String,
    pub project: String,
    /// The name of the one it reports to. `None` is the person.
    pub reports_to: Option<String>,
}

/// What the person does with “Verify it's you”.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Person {
    Agrees,
    Declines,
    /// The check can't be shown.
    CantBeAsked,
}

#[derive(Clone, Debug)]
pub struct Computer {
    /// Id and name.
    pub workspaces: Vec<(String, String)>,
    /// Id, name and the id of the workspace.
    pub projects: Vec<(String, String, Option<String>)>,
    pub fonsos: Vec<Fonso>,
    pub generation: u64,
    /// The common record of the person's computers can't be written. It's the code with which a change is refused.
    pub hub: Option<&'static str>,
    /// The code with which every change is refused.
    pub refuses: Option<(&'static str, Option<&'static str>)>,
    /// A change after the question and before the writing.
    pub changes_while_asking: Option<Change>,
    pub person: Person,
    /// Each question with its key and its code.
    pub questions: Vec<(String, String)>,
    /// Each move that was written, with its key and where it went.
    pub moves: Vec<(String, String)>,
    /// How often a known key was answered as the first time.
    pub repeated: u32,
    kept: HashMap<String, (Value, Value)>,
    /// What each digest has stood for.
    pub previews: HashMap<String, Value>,
}

/// What somebody does on another device.
#[derive(Clone, Debug)]
pub enum Change {
    Moves(Option<&'static str>),
    TakesName(&'static str, &'static str),
    FreesName(&'static str),
    Links(&'static str, Option<&'static str>),
    Renames(&'static str),
    Removes,
}

fn no(code: &str, message: Option<&str>, detail: Value) -> Value {
    json!({"code": code, "message": message, "detail": detail})
}

impl Computer {
    /// Harbour walk is in Home with Juniper and Wren. Juniper reports to Cedar, who stays there.
    pub fn new() -> Self {
        let space = |id: &str, name: &str| (id.to_owned(), name.to_owned());
        let project = |id: &str, name: &str, place: &str| {
            (id.to_owned(), name.to_owned(), Some(place.to_owned()))
        };
        let fonso = |name: &str, project: &str, reports_to: Option<&str>| Fonso {
            name: name.to_owned(),
            project: project.to_owned(),
            reports_to: reports_to.map(str::to_owned),
        };
        Self {
            workspaces: vec![
                space(GARDEN, "Garden"),
                space(HOME, "Home"),
                space(ORCHARD, "Orchard"),
            ],
            projects: vec![
                project(PROJECT, "Harbour walk", HOME),
                project("pj-bakery", "Bakery", HOME),
                project("pj-letters", "Letters", HOME),
                project("pj-beds", "Beds", GARDEN),
                project("pj-pears", "Pears", ORCHARD),
                project("pj-plums", "Plums", ORCHARD),
            ],
            fonsos: vec![
                fonso("Juniper", PROJECT, Some("Cedar")),
                fonso("Wren", PROJECT, None),
                fonso("Cedar", "pj-bakery", None),
                fonso("Sorrel", "pj-beds", None),
            ],
            generation: 7,
            hub: None,
            refuses: None,
            changes_while_asking: None,
            person: Person::Agrees,
            questions: Vec::new(),
            moves: Vec::new(),
            repeated: 0,
            kept: HashMap::new(),
            previews: HashMap::new(),
        }
    }

    pub fn place(&self) -> Option<Option<&str>> {
        let ours = self.projects.iter().find(|one| one.0 == PROJECT)?;
        Some(ours.2.as_deref())
    }

    /// Takes the project out of every workspace, for the beginning of a story.
    pub fn without_workspace(mut self) -> Self {
        self.somebody(&Change::Moves(None));
        self
    }

    pub fn somebody(&mut self, change: &Change) {
        self.generation += 1;
        match change {
            Change::Moves(to) => {
                if let Some(ours) = self.projects.iter_mut().find(|one| one.0 == PROJECT) {
                    ours.2 = to.map(str::to_owned);
                }
            }
            Change::TakesName(name, project) => self.fonsos.push(Fonso {
                name: (*name).to_owned(),
                project: (*project).to_owned(),
                reports_to: None,
            }),
            Change::FreesName(project) => self.fonsos.retain(|one| one.project != *project),
            Change::Links(fonso, to) => {
                for one in self.fonsos.iter_mut().filter(|one| one.name == *fonso) {
                    one.reports_to = to.map(str::to_owned);
                }
            }
            Change::Renames(name) => {
                if let Some(ours) = self.projects.iter_mut().find(|one| one.0 == PROJECT) {
                    ours.1 = (*name).to_owned();
                }
            }
            Change::Removes => self.projects.retain(|one| one.0 != PROJECT),
        }
    }

    fn workspace_of(&self, project: &str) -> Option<&str> {
        let project = self.projects.iter().find(|one| one.0 == project)?;
        project.2.as_deref()
    }

    fn workspace(&self, id: &str) -> Option<Value> {
        let (id, name) = self.workspaces.iter().find(|one| one.0 == id)?;
        Some(json!({"id": id, "name": name}))
    }

    pub fn places(&self) -> Value {
        let projects = self.projects.iter().map(|(id, name, workspace)| {
            let mut row = json!({"projectId": id, "name": name, "roots": [], "implicit": false});
            if let Some(workspace) = workspace {
                row["workspaceId"] = json!(workspace);
            }
            row
        });
        let workspaces = (self.workspaces.iter())
            .map(|(id, name)| json!({"workspaceId": id, "name": name, "root": null}));
        json!({"result": {
            "generation": self.generation,
            "incarnation": "0123456789abcdef",
            "projects": projects.collect::<Vec<_>>(),
            "workspaces": workspaces.collect::<Vec<_>>(),
        }})
    }

    pub fn preview(&mut self, project: &str, workspace: &str) -> Value {
        let ours = self.projects.iter().find(|one| one.0 == project);
        let (Some((_, name, _)), Some(to)) = (ours, self.workspace(workspace)) else {
            return no("not_found", Some(project), Value::Null);
        };
        let moving: Vec<&Fonso> = (self.fonsos.iter())
            .filter(|one| one.project == project)
            .collect();
        let crossing = moving.iter().filter_map(|one| {
            let supervisor = one.reports_to.as_ref()?;
            let supervisor = self.fonsos.iter().find(|other| other.name == *supervisor)?;
            let place = self.workspace_of(&supervisor.project);
            (supervisor.project != project && place != Some(workspace)).then(|| {
                let mut link = json!({"fonso": one.name, "supervisor": supervisor.name});
                if let Some(place) = place.and_then(|place| self.workspace(place)) {
                    link["workspace"] = place["name"].clone();
                }
                link
            })
        });
        let crossing: Vec<Value> = crossing.collect();
        let from = self.workspace_of(project);
        let taken = moving.iter().filter_map(|one| {
            let holder = self.fonsos.iter().find(|other| {
                other.name == one.name
                    && other.project != project
                    && self.workspace_of(&other.project) == Some(workspace)
            })?;
            let holder = self.projects.iter().find(|one| one.0 == holder.project)?;
            Some(
                json!({"module": "entorhinal", "code": "name_taken_in_workspace", "group": "settings",
                "values": {"name": one.name, "workspace": to["name"], "project": holder.1}}),
            )
        });
        let taken: Vec<Value> = taken.filter(|_| from != Some(workspace)).collect();
        let mut preview = json!({
            "project": {"id": project, "name": name},
            "to": to,
            "fonsos": moving.iter().take(20)
                .map(|one| json!({"id": format!("agent_{}", one.name.to_lowercase()), "name": one.name}))
                .collect::<Vec<_>>(),
            "fonsos_total": moving.len(),
            "crossing_links": crossing.iter().take(20).collect::<Vec<_>>(),
            "crossing_links_total": crossing.len(),
            "blocked_by": taken,
        });
        if let Some(from) = from.and_then(|from| self.workspace(from)) {
            preview["from"] = from;
        }
        let mut digest = DefaultHasher::new();
        preview.to_string().hash(&mut digest);
        let digest = format!("{:016x}", digest.finish());
        preview["plan_digest"] = json!(digest);
        self.previews.insert(digest, preview.clone());
        json!({"result": preview})
    }

    /// Before and after the question: whether the move is still the one that was looked at.
    fn is_as_seen(&mut self, params: &Value) -> bool {
        let (project, workspace) = (&params["projectId"], &params["workspaceId"]);
        let now = self.preview(project.as_str().unwrap(), workspace.as_str().unwrap());
        now["result"]["plan_digest"] == params["planDigest"]
    }

    pub fn assign(&mut self, params: &Value) -> Value {
        let key = params["requestKey"].as_str().unwrap().to_owned();
        assert_eq!(params["crossingLinks"], "end");
        assert!(params["planDigest"].is_string());
        if let Some((same, reply)) = self.kept.get(&key) {
            assert_eq!(same, params, "the same key with something else in it");
            self.repeated += 1;
            return reply.clone();
        }
        if let Some((code, message)) = self.refuses {
            return no(code, message, Value::Null);
        }
        if self.place().is_none() {
            return no("not_found", Some(PROJECT), Value::Null);
        }
        let stale = || {
            no(
                "operator_approval_stale",
                Some("the project changed"),
                Value::Null,
            )
        };
        if !self.is_as_seen(params) {
            return stale();
        }
        if let Some(code) = self.hub {
            return no(code, Some("not now"), Value::Null);
        }
        let digest = params["planDigest"].as_str().unwrap();
        let ends_links = self.previews[digest]["crossing_links_total"] != 0;
        let question = if ends_links {
            "ask_move_project_and_end_links"
        } else {
            "ask_move_project_to_workspace"
        };
        self.questions.push((key.clone(), question.to_owned()));
        match self.person {
            Person::Agrees => {}
            Person::Declines => {
                return no("operator_declined", Some("You declined."), Value::Null);
            }
            Person::CantBeAsked => {
                let says = Some("Verifying it's you didn't complete.");
                return no("operator_presence_unavailable", says, Value::Null);
            }
        }
        if let Some(change) = self.changes_while_asking.take() {
            self.somebody(&change);
        }
        if !self.is_as_seen(params) {
            return stale();
        }
        let to = params["workspaceId"].as_str().unwrap();
        let blocked = self.previews[params["planDigest"].as_str().unwrap()]["blocked_by"].clone();
        if blocked != json!([]) {
            let says = Some("a name is claimed in the workspace");
            return no("name_conflict", says, json!({"causes": blocked}));
        }
        self.generation += 1;
        let others: Vec<String> = (self.fonsos.iter())
            .filter(|one| one.project != PROJECT)
            .filter(|one| self.workspace_of(&one.project) != Some(to))
            .map(|one| one.name.clone())
            .collect();
        for one in self.fonsos.iter_mut().filter(|one| one.project == PROJECT) {
            one.reports_to.take_if(|to| others.contains(to));
        }
        let ours = self.projects.iter_mut().find(|one| one.0 == PROJECT);
        ours.unwrap().2 = Some(to.to_owned());
        self.moves.push((key.clone(), to.to_owned()));
        let reply = json!({"result": {"generation": self.generation, "noop": false,
            "projectId": PROJECT, "workspaceId": to}});
        self.kept.insert(key, (params.clone(), reply.clone()));
        reply
    }

    pub fn answers(&mut self, operation: &str, params: &Value) -> Value {
        match operation {
            PLACES => self.places(),
            PREVIEW => self.preview(
                params["project_id"].as_str().unwrap(),
                params["workspace_id"].as_str().unwrap(),
            ),
            ASSIGN => self.assign(params),
            _ => panic!("{operation} isn't there"),
        }
    }
}
