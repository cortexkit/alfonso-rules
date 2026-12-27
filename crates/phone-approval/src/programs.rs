//! "Always allow these programs for this project": the yes to a command that also covers later runs.
//!
//! It allows more than the command on the card, so the page shows each path whole and offers this yes only when every one of them
//! can be seen for what it is and leads to one place. "Run once" doesn't depend on any of it.

use std::collections::BTreeSet;

use crate::hidden::is_faithful;
use crate::page::CardText;
use crate::raw::Object;

/// The id of this yes on the card.
pub(crate) const ALWAYS: &str = "always_programs";

/// The programs of a command that can be allowed for good, as the page shows them.
///
/// It's there while this yes is offered, when it isn't because of a path, and on a card that was answered with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Programs {
    /// "Project": the folder that it counts for.
    pub project: CardText,
    /// The project path, with lookalikes marked for display only.
    pub marked_project: crate::Paragraph,
    /// "Programs": each path whole.
    pub programs: Vec<CardText>,
    /// The same program paths, with lookalikes marked for display only.
    pub marked_programs: Vec<crate::Paragraph>,
    /// "Also in this project's other worktrees", with each folder. `None` if the card has none, and then there's no box.
    pub worktrees: Option<Worktrees>,
    /// What there is to say about them.
    pub are: ProgramsAre,
}

/// The project's other folders, and the box above them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worktrees {
    /// Each path whole.
    pub folders: Vec<CardText>,
    /// The same folders, with lookalikes marked for display only.
    pub marked_folders: Vec<crate::Paragraph>,
    /// The box is ticked. On a settled card: it was, when somebody gave the yes.
    pub is_ticked: bool,
}

/// How it stands with the programs on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramsAre {
    /// They can be allowed. Below the option, always and in the color of a warning: "The Fonso can make these programs run any
    /// code, through their options or the project's build files, with your full access."
    Offered,
    /// "These programs or folders have characters the device can't show, so they can't be allowed from here."
    NotVisible,
    /// "These programs or folders aren't written as plain paths, so they can't be allowed from here."
    NotPlain,
    /// The card was answered with this yes.
    Allowed,
}

/// What the card says about them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Always {
    project: String,
    programs: Vec<String>,
    pub worktrees: Option<Vec<String>>,
}

impl Always {
    /// `None` if anything in it can't be read. A `null` isn't an absent list of worktrees.
    pub fn read(always: &mut Object<'_>) -> Option<Self> {
        let read = Self {
            project: always.need("project_root")?,
            programs: always.need("programs")?,
            worktrees: always.take("worktrees"),
        };
        (!always.is_broken()).then_some(read)
    }

    fn paths(&self) -> impl Iterator<Item = &String> {
        let worktrees = self.worktrees.iter().flatten();
        [&self.project]
            .into_iter()
            .chain(&self.programs)
            .chain(worktrees)
    }

    /// Why this yes can't be offered. `None` if it can.
    pub fn why_not(&self) -> Option<ProgramsAre> {
        if self.paths().any(|path| !is_faithful(path, false)) {
            return Some(ProgramsAre::NotVisible);
        }
        let is_once = |paths: &[String]| {
            let all: BTreeSet<&String> = paths.iter().collect();
            !paths.is_empty() && all.len() == paths.len()
        };
        let worktrees = self.worktrees.as_deref();
        let is_plain = is_once(&self.programs)
            && worktrees.is_none_or(|folders| is_once(folders) && !folders.contains(&self.project))
            && self.paths().all(|path| is_plain_path(path));
        (!is_plain).then_some(ProgramsAre::NotPlain)
    }

    pub fn shown(&self, are: ProgramsAre, is_ticked: bool) -> Programs {
        let texts = |all: &[String]| all.iter().cloned().map(CardText::as_written).collect();
        let marked = |all: &[String]| {
            all.iter()
                .map(|text| crate::lookalikes::marked(text, false))
                .collect()
        };
        Programs {
            project: CardText::as_written(self.project.clone()),
            marked_project: crate::lookalikes::marked(&self.project, false),
            programs: texts(&self.programs),
            marked_programs: marked(&self.programs),
            worktrees: self.worktrees.as_deref().map(|folders| Worktrees {
                folders: texts(folders),
                marked_folders: marked(folders),
                is_ticked,
            }),
            are,
        }
    }
}

impl Programs {
    pub(crate) fn has_lookalikes(&self) -> bool {
        std::iter::once(&self.marked_project)
            .chain(&self.marked_programs)
            .chain(
                self.worktrees
                    .iter()
                    .flat_map(|worktrees| &worktrees.marked_folders),
            )
            .any(crate::lookalikes::has_marks)
    }
}

/// Whether a path is whole and leads to one place, as macOS and Linux write it or as Windows does. Those of Windows are the ones
/// that Approvals itself takes: `C:\…` with a capital letter, or a folder of a share, `\\server\share\…`.
fn is_plain_path(path: &str) -> bool {
    if let Some(rest) = path.strip_prefix('/') {
        return are_parts(rest.split('/'));
    }
    let has_other_signs = |rest: &str| rest.contains(['/', ':', '*', '?', '"', '<', '>', '|']);
    if let Some(share) = path.strip_prefix(r"\\") {
        // `\\.\` and `\\?\` name devices, and the parts below refuse them.
        return !has_other_signs(share)
            && share.split('\\').count() >= 2
            && are_parts(share.split('\\'));
    }
    let mut signs = path.chars();
    let is_drive = signs.next().is_some_and(|drive| drive.is_ascii_uppercase())
        && signs.next() == Some(':')
        && signs.next() == Some('\\');
    let rest = signs.as_str();
    is_drive && !has_other_signs(rest) && are_parts(rest.split('\\'))
}

fn are_parts<'a>(mut parts: impl Iterator<Item = &'a str>) -> bool {
    parts.all(|part| !matches!(part, "" | "." | ".."))
}

#[cfg(test)]
mod tests {
    use super::is_plain_path;

    #[test]
    fn plain_paths_of_every_system() {
        for path in [
            "/usr/bin/make",
            "/a",
            "/Users/zoë/My notes/..a",
            r"C:\Program Files\Git\usr\bin\make.exe",
            r"\\server\share\garden",
            r"\\server\share",
        ] {
            assert!(is_plain_path(path), "{path}");
        }
        for path in [
            "",
            "/",
            "a/b",
            "//a",
            "/a/",
            "/a//b",
            "/a/./b",
            "/a/../b",
            "/..",
            r"C:",
            r"C:\",
            r"c:\a",
            r"C:a",
            r"C:/a",
            r"C:\a\",
            r"C:\a\\b",
            r"C:\a\.\b",
            r"C:\a\..\b",
            r"C:\a:b",
            r"\\server",
            r"\\server\",
            r"\\.\PhysicalDrive0",
            r"\\?\C:\a",
            r"\a",
            "~/a",
        ] {
            assert!(!is_plain_path(path), "{path}");
        }
    }
}
