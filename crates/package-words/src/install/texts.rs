//! A page over the review: the program of an automation, or the files of an update.

use approval_words::outside;
use phone_install::{FileState, Prose, Text, TextContent, TextOf, TextPage, TextState};
use sentences::Filling;

use super::{Around, UsedBySays, review};
use crate::{
    Fact, Line, Sentence,
    names::{self, own, own_or},
    words::{catalog as c, install as w},
};

/// The words around a program or a comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextSays {
    /// What it is.
    pub title: Sentence,
    /// The exact name of the package.
    pub package: Line,
    /// That it's loading or didn't come.
    pub state: Option<Sentence>,
    /// How much of it is here.
    pub loaded: Option<Sentence>,
    /// The button for another try.
    pub try_again: Option<Sentence>,
    /// The language of a program.
    pub language: Option<Line>,
    /// That these aren't all files. It stands above them.
    pub cut: Option<Sentence>,
    /// The heading over the files.
    pub files_title: Option<Sentence>,
    /// Each file that would be another one.
    pub files: Vec<FileSays>,
    /// Who uses the package.
    pub used_by: Option<UsedBySays>,
}

/// One file that an update would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileSays {
    /// Its path.
    pub path: Line,
    /// What happens to it.
    pub mark: Sentence,
    /// Its size and checksum now.
    pub before: Option<Fact>,
    /// The same afterwards.
    pub after: Option<Fact>,
    /// The lines that are different, one for one.
    pub lines: Option<Prose>,
    /// That these lines aren't here.
    pub no_lines: Option<Sentence>,
}

/// The words for a program or a comparison. `text` is what has come for this page; without it the state says why.
pub fn text(page: &TextPage, text: Option<&Text>, around: &Around<'_>) -> TextSays {
    let l = around.app.language;
    let (package, is_source) = match &page.of {
        TextOf::Source { package } => (package, true),
        TextOf::Files { package } => (package, false),
    };
    let content = text
        .filter(|text| text.id == page.id && page.state == TextState::Ready)
        .map(|text| &text.content);
    let comparison = match content {
        Some(TextContent::Files(comparison)) => Some(comparison),
        _ => None,
    };
    let failed = page.state == TextState::Failed;
    TextSays {
        title: if is_source {
            w::pkg_source_title(l)
        } else {
            w::pkg_compare_title(l)
        },
        package: own_or(Some(package), || c::cat_a_package(l)),
        state: match (&page.state, is_source) {
            (TextState::Ready, _) => None,
            (TextState::Loading { .. }, true) => Some(w::pkg_loading_source(l)),
            (TextState::Loading { .. }, false) => Some(w::pkg_loading_compare(l)),
            (TextState::Failed, true) => Some(w::pkg_fail_source(l)),
            (TextState::Failed, false) => Some(w::pkg_fail_compare(l)),
        },
        loaded: match page.state {
            TextState::Loading { here, of } if of > 0 => {
                Some(w::pkg_loaded(l, Filling::size(here), Filling::size(of)))
            }
            _ => None,
        },
        try_again: failed.then(|| outside::try_again(l)),
        language: match content {
            Some(TextContent::Source { language, .. }) => own(language),
            _ => None,
        },
        cut: comparison
            .filter(|its| its.files_are_cut)
            .map(|_| w::pkg_compare_cut(l)),
        files_title: comparison
            .filter(|its| !its.files.is_empty())
            .map(|_| w::pkg_file_changes(l)),
        files: comparison
            .into_iter()
            .flat_map(|its| &its.files)
            .map(|file| {
                let side = |label, state: &Option<FileState>| {
                    let state = state.as_ref()?;
                    let size = names::alone(l, &Filling::size(state.bytes));
                    let lines = [Some(Line::Ours(size)), own(&state.digest)];
                    Some(Fact::new(label, lines.into_iter().flatten()))
                };
                FileSays {
                    path: own_or(Some(&file.path), || w::pkg_a_file(l)),
                    mark: review::changed(&file.change, l),
                    before: side(w::pkg_before(l), &file.before),
                    after: side(w::pkg_after(l), &file.after),
                    lines: file.lines.clone(),
                    no_lines: file.lines.is_none().then(|| w::pkg_no_diff_lines(l)),
                }
            })
            .collect(),
        used_by: comparison
            .and_then(|its| its.used_by.as_ref())
            .map(|its| review::used_by(Some(its), around)),
    }
}
