//! What is drawn.

use sentences::Sentence;

use crate::{
    Move, SheetId,
    read::{Named, Places, Preview},
    state::{Front, Stands, Way, can_read_again},
    words,
};

/// Everything that is drawn for the workspace of a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// In the page itself. It always stands there.
    pub row: Row,
    /// Over the page, in place of everything else.
    pub list: Option<List>,
    /// Over the page. Never together with the list.
    pub sheet: Option<Sheet>,
    /// The code of the question in “Verify it's you” for which a press waits now, one of [`QUESTIONS`](crate::QUESTIONS). A question of
    /// [`SERVICE`](crate::SERVICE) with this code belongs to that press, so the app can begin its check at once. Every other question is
    /// shown as usual. It's there as long as the press may be waiting, also when its sheet was closed.
    pub waits_for: Option<&'static str>,
}

/// The row with the workspace on the project's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What the row is about.
    pub title: Sentence,
    /// The name of the workspace, or that there's none. `None` while nobody knows.
    pub name: Option<Sentence>,
    /// On the button that leads to [`Move::changes`]. Without it there's no button.
    pub change: Option<Sentence>,
    /// A press is out, or the list is read to see what became of it.
    pub is_working: bool,
}

/// All workspaces of the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    /// Above it.
    pub title: Sentence,
    /// Small, below the title: the computer, and what is chosen here.
    pub says: Sentence,
    /// The workspaces by name.
    pub rows: Vec<Space>,
}

/// A workspace in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Space {
    /// Its id, for [`Move::chooses`].
    pub id: String,
    /// Its name.
    pub name: Sentence,
    /// Small, below the name.
    pub detail: Sentence,
    /// The project is there now. A tap on it does nothing.
    pub is_here: bool,
    /// It was tapped, and the computer is working out what the move would do.
    pub is_working: bool,
}

/// A sheet over the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// Goes with every press on [`Sheet::main`]. Take the one that stood there when the finger came down.
    pub number: SheetId,
    /// The question.
    pub title: Sentence,
    /// Above the sentences: why the sheet stands there once more.
    pub note: Option<Sentence>,
    /// What the move does, why it can't be done, or what became of it. Each is a paragraph.
    pub says: Vec<Sentence>,
    /// [`says`](Self::says) is what the move does, and neither why it can't be done nor what became of it. An app sets such sentences apart,
    /// because the person decides by them.
    pub says_what: bool,
    /// The button for which [`Move::presses`] is called.
    pub main: Option<Button>,
    /// On the button for which [`Move::closes`] is called. It can always be pressed.
    pub close: Sentence,
    /// Something is on its way, and its end changes this sheet.
    pub is_working: bool,
    /// The code of the question in “Verify it's you” that a press on this sheet leads to, or has led to.
    pub question: Option<&'static str>,
}

/// A button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// What stands on it.
    pub says: Sentence,
    /// It has the sign of the check: the computer may ask the person to verify that it's them.
    pub asks_check: bool,
    /// `false` while the press is on its way. The button stays where it is, so that nothing jumps.
    pub can_press: bool,
}

/// The codes of the questions that a move can lead to.
pub(crate) mod question {
    /// No Fonso of the project reports to one outside of it.
    pub(crate) const MOVE: &str = "ask_move_project_to_workspace";
    /// The move also ends who somebody reports to.
    pub(crate) const MOVE_AND_END_LINKS: &str = "ask_move_project_and_end_links";

    pub(crate) fn of(preview: &super::Preview) -> &'static str {
        if preview.links_total > 0 {
            MOVE_AND_END_LINKS
        } else {
            MOVE
        }
    }
}

impl Move {
    /// What stands there now. Draw it anew after every call that changes something.
    #[must_use]
    pub fn view(&self) -> View {
        let press = self.press.as_ref();
        let is_waiting = press.is_some_and(|press| press.way != Way::Unknown);
        View {
            row: self.row(is_waiting),
            list: self.list(),
            sheet: self.sheet(),
            waits_for: press
                .filter(|_| is_waiting)
                .map(|press| question::of(&press.preview)),
        }
    }

    fn row(&self, is_working: bool) -> Row {
        let l = self.language;
        let name = match (self.place(), &self.places) {
            (Some(None), _) => Some(words::no_workspace(l)),
            (Some(Some(id)), Some(places)) => {
                let space = places.workspaces.iter().find(|one| one.id == id);
                space.map(|space| words::space(l, space))
            }
            _ => None,
        };
        Row {
            title: words::workspace(l),
            name,
            change: self.can_change().then(|| words::change(l)),
            is_working,
        }
    }

    fn list(&self) -> Option<List> {
        let (Front::List { asked }, Some(places)) = (&self.front, &self.places) else {
            return None;
        };
        let l = self.language;
        let ours = (places.projects.iter()).find(|one| one.named.id == self.project.id);
        let place = self.place().flatten();
        let mut spaces: Vec<&Named> = places.workspaces.iter().collect();
        spaces.sort_by_cached_key(|space| order(space));
        // As they are drawn: two without a name that can be seen look the same, too.
        let names: Vec<Sentence> = spaces.iter().map(|space| words::space(l, space)).collect();
        let titles: Vec<String> = names.iter().map(sentences::text).collect();
        let rows = spaces.into_iter().zip(names).zip(&titles);
        let rows = rows.map(|((space, name), title)| {
            let has_twin = titles.iter().filter(|other| *other == title).count() > 1;
            Space {
                id: space.id.clone(),
                name,
                detail: words::projects(l, &projects_in(places, &space.id), has_twin),
                is_here: place == Some(space.id.as_str()),
                is_working: asked.as_ref().is_some_and(|(_, to)| to.id == space.id),
            }
        });
        let project = ours.map_or(&self.project, |ours| &ours.named);
        Some(List {
            title: words::workspace(l),
            says: words::choose(l, &self.computer, project),
            rows: rows.collect(),
        })
    }

    fn sheet(&self) -> Option<Sheet> {
        let Front::Sheet(sheet) = &self.front else {
            return None;
        };
        let l = self.language;
        let listed = (self.places.iter().flat_map(|places| &places.projects))
            .find(|one| one.named.id == self.project.id)
            .map_or(&self.project, |one| &one.named);
        let shown = match &sheet.stands {
            Stands::Looks { shown, .. } => shown.as_deref(),
            Stands::Asks(preview) => Some(&**preview),
            Stands::Pressed => self.press.as_ref().map(|press| &*press.preview),
            _ => None,
        };
        let way = match sheet.stands {
            Stands::Pressed => Some(self.press.as_ref()?.way),
            _ => None,
        };
        let move_now = |can_press| Button {
            says: words::move_now(l),
            asks_check: true,
            can_press,
        };
        let again = |asks_check, can_press: bool| {
            can_press.then(|| Button {
                says: words::try_again(l),
                asks_check,
                can_press: true,
            })
        };
        let what = || shown.map_or_else(Vec::new, |preview| words::what(l, preview));
        let (says, main) = match (&sheet.stands, way) {
            (_, Some(Way::Unknown)) => {
                // The computer may not know this press, and then it asks the person.
                (
                    vec![words::not_known(l)],
                    again(true, self.can_send_again()),
                )
            }
            (Stands::Looks { .. }, _) => (what(), shown.map(|_| move_now(false))),
            (Stands::Asks(_), _) => (what(), Some(move_now(true))),
            (Stands::Pressed, _) => (what(), Some(move_now(false))),
            (Stands::Blocked(blockers), _) => (words::blocked(l, &self.computer, blockers), None),
            (Stands::Unread, _) => (vec![words::unread(l)], again(false, self.can_move())),
            (Stands::Stopped(why), _) => (
                words::stopped(l, &self.computer, why),
                again(false, can_read_again(&sheet.stands) && self.can_move()),
            ),
        };
        let says_what = shown.is_some() && way != Some(Way::Unknown);
        let is_question = matches!(sheet.stands, Stands::Asks(_) | Stands::Looks { .. });
        Some(Sheet {
            number: SheetId(self.sheets),
            title: words::title(l, shown.map_or(listed, |one| &one.project), &sheet.to),
            note: sheet.has_changed.then(|| words::changed(l)),
            says,
            says_what,
            main,
            // “Cancel” promises that nothing changes, and that's only true before the press.
            close: if is_question {
                words::cancel(l)
            } else {
                words::close(l)
            },
            is_working: matches!(sheet.stands, Stands::Looks { .. })
                || way.is_some_and(|way| way != Way::Unknown),
            question: shown.map(question::of),
        })
    }
}

/// The projects of one workspace, by name.
fn projects_in<'a>(places: &'a Places, space: &str) -> Vec<&'a Named> {
    let mut all: Vec<&Named> = (places.projects.iter())
        .filter(|one| one.workspace.as_deref() == Some(space))
        .map(|one| &one.named)
        .collect();
    all.sort_by_cached_key(|one| order(one));
    all
}

/// By name without capitals. Names that are equal so far have a fixed order, too, so that no row moves between two readings.
fn order(one: &Named) -> (String, String, String) {
    (one.name.to_lowercase(), one.name.clone(), one.id.clone())
}
