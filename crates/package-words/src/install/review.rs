//! What a computer has found out about the packages of an installation, an update or an approval.

use approval_words::outside;
use phone_install::{
    Changed, Changelog, Choices, Content, Flow, From, Mark, Need, Package, PackageKind, Page,
    Plugin, PluginAction, PluginRow, Prose, Review, Risk, ScopeRow, Section, Service, SignIn,
    Status, Tools, UsedBy, What, Wrong,
};
use sentences::{Filling, Of};

use super::{Around, at_most, not_checked, package_version};
use crate::{
    By, Fact, Language, Line, Sentence,
    names::{self, own, own_or},
    words::{catalog as c, install as w},
};

/// How many packages that couldn't be checked are named, before the rest is only counted.
const MOST_NOT_CHECKED: usize = 5;

/// The author's words in one line, for a place between quotation marks.
pub(super) fn plain(prose: &Prose) -> String {
    let lines = prose.paragraphs.iter().map(|paragraph| {
        let parts = paragraph.parts.iter().map(|part| part.text());
        parts.collect::<String>()
    });
    let lines: Vec<String> = lines.filter(|line| !line.trim().is_empty()).collect();
    lines.join(" ")
}

fn prose(prose: &Prose) -> Option<Line> {
    (!plain(prose).is_empty()).then(|| Line::Prose(prose.clone()))
}

/// Everything that a computer has found out, and what the publishers say. It changes only with the review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewSays {
    /// The names of the two tabs: what is new or what matters most, and everything.
    pub tabs: [Sentence; 2],
    /// What the publisher says about the package that was tapped.
    pub summary: Option<Line>,
    /// Who has asked for it, and what an installation doesn't do.
    pub notes: Vec<Sentence>,
    /// The packages that couldn't be checked.
    pub not_checked: Option<NotCheckedSays>,
    /// What is wrong with the review itself, each once.
    pub flaws: Vec<Sentence>,
    /// That something comes from outside, and which packages. It stands above everything that can be allowed.
    pub outside: Option<OutsideSays>,
    /// That none of it can do more than before. **It's only there when a computer has compared every part of the update.**
    pub no_more_access: Option<Sentence>,
    /// Every package, in the order of the computer.
    pub packages: Vec<PackageSays>,
    /// What parts of CortexKit say about several packages at once.
    pub sections: Vec<SectionSays>,
    /// The sign-ins that the packages need.
    pub sign_ins: Option<SignInsSays>,
    /// The lists to choose from. What is chosen is on the page.
    pub choices: Vec<ChoicesSays>,
    /// In place of the publishers' notes, for an update without any.
    pub no_notes: Option<Sentence>,
    /// Who uses the packages of an update.
    pub used_by: Option<UsedBySays>,
}

/// Packages that couldn't be checked, so that nobody can say yes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotCheckedSays {
    /// The heading.
    pub title: Sentence,
    /// Why, for the first few, and then how many more there are.
    pub lines: Vec<Sentence>,
}

/// Packages that CortexKit hasn't published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutsideSays {
    /// The warning.
    pub words: Sentence,
    /// Their exact names.
    pub packages: Vec<Line>,
}

/// One package of a review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageSays {
    /// The title of an automation, or the exact name.
    pub title: Line,
    /// The exact name. It's how the other parts of the review name it.
    pub name: Line,
    /// Its kind.
    pub kind: Sentence,
    /// Who has published it.
    pub by: By,
    /// Its version, and for an update the one that is there now, too.
    pub version: Sentence,
    /// What would happen to it.
    pub status: Sentence,
    /// That somebody has to approve it on this computer.
    pub approval: Option<Sentence>,
    /// The packages that bring it along.
    pub parents: Vec<Sentence>,
    /// What its publisher says about it.
    pub summary: Option<Line>,
    /// The skills that it has within it.
    pub skills: Option<Fact>,
    /// The checksum of a skill from GitHub.
    pub checksum: Option<Fact>,
    /// What an automation may do.
    pub flow: Option<FlowSays>,
    /// What a plugin reaches and asks for.
    pub plugin: Option<PluginSays>,
    /// The publisher's own notes. **They stand below everything that the computer has checked.**
    pub notes: Option<NotesSays>,
    /// The row that leads to the comparison of its files, and why it doesn't.
    pub compare: Option<(Sentence, Option<Sentence>)>,
}

/// What a publisher says is new.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotesSays {
    /// The heading.
    pub title: Sentence,
    /// Who has written them. **It always stands beside the heading,** because no computer has checked what they say.
    pub by: Sentence,
    /// Each version with its points.
    pub versions: Vec<(Line, Vec<Prose>)>,
    /// That there can be versions of which they say nothing.
    pub missing: Option<Sentence>,
}

/// What an automation may do. No row is left out, also not one that the update changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowSays {
    /// What it's for.
    pub purpose: Option<Line>,
    /// What the person has to know first.
    pub warnings: Vec<Line>,
    /// What it can read. "Nothing" if that's all.
    pub can_read: Fact,
    /// What it can change.
    pub can_change: Fact,
    /// More that it may do, with the computer's own headings: whom it notifies, what it may spend.
    pub more: Vec<(Line, Line)>,
    /// What an update would change.
    pub changes: Vec<ChangeSays>,
    /// That nobody could compare what it may do, or that its saved data is erased.
    pub access: Vec<Sentence>,
    /// The author's account of what is new.
    pub news: Option<Fact>,
    /// The row that leads to the author's longer account, which is also the title of that page.
    pub details: Sentence,
    /// When it runs, and the author's account of what it does.
    pub account: Vec<Fact>,
    /// The row that leads to its program.
    pub source: Sentence,
}

/// One thing that an update would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeSays {
    /// What it is.
    pub title: Line,
    /// Its exact name, if the title is only the publisher's word for it.
    pub name: Option<Line>,
    /// What happens to it.
    pub mark: Sentence,
    /// How it is now.
    pub before: Option<Fact>,
    /// How it would be.
    pub after: Option<Fact>,
    /// What else is different and can't be seen from the two sides.
    pub also: Vec<Sentence>,
}

/// What a plugin reaches and asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginSays {
    /// What the person has to know first.
    pub warnings: Vec<Line>,
    /// The service that it connects.
    pub service: Option<ServiceSays>,
    /// That it connects none.
    pub no_service: Option<Sentence>,
    /// The sign-ins that it needs.
    pub sign_ins: Option<Fact>,
    /// What it asks for at the person's account. Installing doesn't give it.
    pub scopes: Option<ScopesSays>,
    /// The heading over the changes, and each of them.
    pub changes: Option<(Sentence, Vec<ChangeSays>)>,
    /// Whether the Fonsos that can use it now still can after an update.
    pub keeps_access: Option<Sentence>,
}

/// A service that a plugin connects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceSays {
    /// The heading.
    pub title: Sentence,
    /// Its name.
    pub name: Line,
    /// Its exact address.
    pub address: Fact,
    /// How many actions read and how many change something, if that was reviewed.
    pub tools: Vec<Fact>,
    /// Where the actions come from, if nobody has counted them.
    pub tools_note: Option<Sentence>,
}

/// What a plugin asks for at the person's account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopesSays {
    /// The heading.
    pub title: Sentence,
    /// Each permission.
    pub rows: Vec<ScopeSays>,
    /// What installing or updating does with them, and what it doesn't. **Always show it with the rows.**
    pub note: Sentence,
}

/// One permission that a plugin asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeSays {
    /// What it means.
    pub title: Line,
    /// The service's own word for it. Two can have the same title, so it always stands there.
    pub scope: Line,
    /// What an update does to it.
    pub mark: Option<Sentence>,
}

/// What one part of CortexKit says about its packages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionSays {
    /// The heading.
    pub title: Line,
    /// The packages that it's about.
    pub packages: Vec<Sentence>,
    /// What it says.
    pub text: Prose,
}

/// The sign-ins that packages need.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignInsSays {
    /// The heading.
    pub title: Sentence,
    /// Each sign-in, with the packages that need it.
    pub rows: Vec<(Line, Vec<Sentence>)>,
    /// That a missing one doesn't stop the installation.
    pub note: Sentence,
}

/// One list to choose from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoicesSays {
    /// The key of the list, for the taps.
    pub key: String,
    /// The heading.
    pub title: Line,
    /// The packages for which the one answer counts, if there are several.
    pub packages: Vec<Sentence>,
    /// A quiet line below the heading.
    pub note: Option<Line>,
    /// The things to choose from.
    pub options: Vec<OptionSays>,
    /// How many have to be chosen.
    pub limit: Sentence,
}

/// One thing to choose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionSays {
    /// Its id, for the taps.
    pub id: String,
    /// What it's called.
    pub title: Line,
    /// Its id, to show beside the title where another option has the same one.
    pub mark: Option<Line>,
}

/// Who uses the packages of an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsedBySays {
    /// The heading. It has a number only when all are named.
    pub title: Sentence,
    /// Each Fonso once, by its id and its name.
    pub fonsos: Vec<(String, Line)>,
    /// The button behind the first names of a long list.
    pub show_all: Sentence,
    /// That there's none, that more aren't named, or that the computer doesn't say it.
    pub note: Option<Sentence>,
}

/// Everything about the review on a page. `None` while there's none.
pub fn review(page: &Page, around: &Around<'_>) -> Option<ReviewSays> {
    let l = around.app.language;
    let review = page.review.as_deref()?;
    let is_update = matches!(page.asked.what, What::Update { .. });
    let outsiders = review.packages.iter().filter(|package| {
        // What only leaves needs no warning, and neither does what somebody has approved here before.
        let comes = match package.status {
            Status::Removed => false,
            Status::Present => package.needs_approval_here,
            Status::Added | Status::Updated { .. } | Status::Other(_) => true,
        };
        comes && !is_certified(&package.from)
    });
    let outsiders: Vec<Line> = outsiders.filter_map(|package| own(&package.name)).collect();
    Some(ReviewSays {
        tabs: [
            if is_update {
                w::pkg_changes(l)
            } else {
                w::pkg_overview(l)
            },
            w::pkg_details(l),
        ],
        summary: prose(&review.subject.summary),
        notes: notes(page, review, around),
        not_checked: (!review.not_checked.is_empty()).then(|| {
            let lines = review.not_checked.iter().take(MOST_NOT_CHECKED);
            let more = review.not_checked.len().saturating_sub(MOST_NOT_CHECKED);
            NotCheckedSays {
                title: w::pkg_incomplete_title(l),
                lines: lines
                    .map(|one| not_checked(one, &page.computer, around))
                    .chain((more > 0).then(|| w::pkg_and_more(l, more as u64)))
                    .collect(),
            }
        }),
        flaws: flaws(review, l),
        outside: (!outsiders.is_empty()).then(|| OutsideSays {
            words: w::pkg_outside_publisher(l, outsiders.len() as u64),
            packages: outsiders,
        }),
        no_more_access: (review.update.as_ref())
            .filter(|update| update.adds_no_access)
            .map(|_| w::pkg_access_no_more(l)),
        packages: (review.packages.iter())
            .map(|package| package_says(package, review, around))
            .collect(),
        sections: (review.sections.iter())
            .filter_map(|section| section_says(section, l))
            .collect(),
        sign_ins: (!review.sign_ins.is_empty()).then(|| SignInsSays {
            title: w::pkg_connect_heading(l),
            rows: (review.sign_ins.iter())
                .map(|one| sign_in(one, review, l))
                .collect(),
            note: w::pkg_approve_before_all(l),
        }),
        choices: review.choices.iter().map(|one| choices(one, l)).collect(),
        no_notes: (is_update && review.packages.iter().all(|one| one.changelog.is_none())).then(
            || {
                let mut files = review.update.iter().flat_map(|update| &update.files);
                if files.any(|files| files.can_be_compared) {
                    w::pkg_no_notes_compare(l)
                } else {
                    w::pkg_no_notes(l)
                }
            },
        ),
        used_by: (review.update.as_ref()).map(|update| used_by(update.used_by.as_ref(), around)),
    })
}

fn is_certified(from: &From) -> bool {
    matches!(
        from,
        From::Publisher {
            is_certified: true,
            ..
        }
    )
}

fn notes(page: &Page, review: &Review, around: &Around<'_>) -> Vec<Sentence> {
    let l = around.app.language;
    let mut notes = Vec::new();
    if let Some(proposal) = &review.proposal {
        if let Some(id) = &proposal.asked_by {
            let name = (around.app.fonso)(id);
            let name = name.and_then(|name| Filling::name(&name, Of::Fonso, Some(id)));
            notes.push(name.map_or_else(
                || w::pkg_requested_by_unknown(l),
                |name| w::pkg_requested_by(l, name),
            ));
        }
        notes.push(w::pkg_part_of_request(l));
    }
    if matches!(page.asked.what, What::Add) && page.asked.kind == PackageKind::Persona {
        notes.push(w::pkg_persona_note(l));
    }
    notes
}

fn flaws(review: &Review, lang: Language) -> Vec<Sentence> {
    let mut lines = Vec::new();
    for flaw in &review.flaws {
        let words = match flaw.wrong {
            Wrong::NotKnown { .. } => w::pkg_wrong_newer(lang),
            Wrong::NotReadable => w::pkg_wrong_unreadable(lang),
            Wrong::Contradicts => w::pkg_wrong_contradicts(lang),
            Wrong::Hidden => w::pkg_wrong_hidden(lang),
        };
        if !lines.contains(&words) {
            lines.push(words);
        }
    }
    lines
}

fn package_says(package: &Package, review: &Review, around: &Around<'_>) -> PackageSays {
    let l = around.app.language;
    let version = names::version(&package.version);
    let flow = review.flows().find(|flow| flow.package == package.name);
    let plugin = (review.plugins()).find(|plugin| plugin.package == package.name);
    let files = review.update.iter().flat_map(|update| &update.files);
    let files = files
        .into_iter()
        .find(|files| files.package == package.name);
    let skills: Vec<Line> = package.skills.iter().filter_map(|name| own(name)).collect();
    let name = || own_or(Some(&package.name), || c::cat_a_package(l));
    PackageSays {
        title: (flow.and_then(|flow| prose(&flow.title))).unwrap_or_else(name),
        name: name(),
        kind: kind(&package.kind, l),
        by: by(&package.from, l),
        version: match &package.status {
            Status::Updated { from } => w::pkg_version_change(l, version, names::version(from)),
            _ => c::cat_version_label(l, version),
        },
        status: match package.status {
            Status::Added => w::pkg_status_will_install(l),
            Status::Present => w::pkg_status_there(l),
            Status::Updated { .. } => w::pkg_status_will_update(l),
            Status::Removed => w::pkg_status_will_go(l),
            Status::Other(_) => c::cat_state_unknown(l),
        },
        approval: package
            .needs_approval_here
            .then(|| c::cat_state_needs_approval(l)),
        parents: (package.parents.iter())
            .map(|parent| w::pkg_parent(l, names::exact(l, parent)))
            .collect(),
        summary: prose(&package.summary),
        skills: (!skills.is_empty()).then(|| Fact::new(w::pkg_aspect_skills(l), skills)),
        checksum: match &package.from {
            From::GitHub { content } => {
                own(content).map(|digest| Fact::new(w::pkg_checksum(l), [digest]))
            }
            From::Publisher { .. } => None,
        },
        flow: flow.map(|flow| flow_says(flow, l)),
        plugin: plugin.map(|plugin| plugin_says(plugin, l)),
        notes: package.changelog.as_ref().map(|its| news(its, package, l)),
        compare: files.map(|files| {
            let cannot = !files.can_be_compared;
            (
                w::pkg_compare_title(l),
                cannot.then(|| w::pkg_cant_compare(l, around.app.device.into())),
            )
        }),
    }
}

fn kind(kind: &PackageKind, lang: Language) -> Sentence {
    match kind {
        PackageKind::Plugin => c::cat_kind_plugin(lang),
        PackageKind::Skill => c::cat_kind_skill(lang),
        PackageKind::Flow => c::cat_kind_flow(lang),
        PackageKind::Persona => c::cat_kind_persona(lang),
        PackageKind::MemoryPack => c::cat_kind_memory_pack(lang),
        PackageKind::Ability => c::cat_kind_ability(lang),
        PackageKind::Other(_) => c::cat_kind_package(lang),
    }
}

/// Only the certificate makes something CortexKit's, and never the name.
fn by(from: &From, lang: Language) -> By {
    match from {
        From::Publisher {
            is_certified: true, ..
        } => names::cortexkit(lang),
        From::Publisher { scope, .. } => By {
            name: own_or(Some(scope), || names::alone(lang, &names::version(""))),
            certified: None,
        },
        From::GitHub { .. } => By {
            name: Line::Own("GitHub".to_owned()),
            certified: None,
        },
    }
}

fn news(changelog: &Changelog, package: &Package, lang: Language) -> NotesSays {
    let author = match &package.from {
        From::Publisher {
            is_certified: true, ..
        } => Some(names::exact(lang, "CortexKit")),
        From::Publisher { scope, .. } => Some(names::exact(lang, scope)),
        // The package lies on GitHub, but GitHub hasn't written its notes, and the review doesn't say who has.
        From::GitHub { .. } => None,
    };
    NotesSays {
        // Those of a package that isn't there yet are only about the version that would come.
        title: match package.status {
            Status::Updated { .. } => w::pkg_whats_new(lang),
            _ => w::pkg_new_in(lang, names::version(&package.version)),
        },
        by: author.map_or_else(
            || w::pkg_written_by_publisher(lang),
            |author| w::pkg_written_by(lang, author),
        ),
        versions: (changelog.entries.iter())
            .map(|entry| {
                let version = names::alone(lang, &names::version(&entry.version));
                (Line::Ours(version), entry.changes.clone())
            })
            .collect(),
        missing: changelog
            .earlier_are_missing
            .then(|| w::pkg_earlier_missing(lang)),
    }
}

// ---- Automations ----

fn flow_says(flow: &Flow, lang: Language) -> FlowSays {
    let rows = |label, rows: &[String]| {
        let rows: Vec<Line> = rows.iter().filter_map(|row| own(row)).collect();
        let nothing = rows
            .is_empty()
            .then(|| Line::Ours(w::pkg_nothing_value(lang)));
        Fact::new(label, rows.into_iter().chain(nothing))
    };
    let account = |label, text: &Prose| prose(text).map(|text| Fact::new(label, [text]));
    let update = flow.update.as_ref();
    FlowSays {
        purpose: prose(&flow.purpose),
        warnings: flow.warnings.iter().filter_map(prose).collect(),
        can_read: rows(w::pkg_can_read(lang), &flow.can_read),
        can_change: rows(w::pkg_can_change(lang), &flow.can_change),
        more: (flow.more.iter())
            .filter_map(|(name, value)| {
                let blank = || names::alone(lang, &names::version(""));
                let both = (own(name), own(value));
                (both != (None, None)).then(|| {
                    (
                        both.0.unwrap_or_else(|| Line::Ours(blank())),
                        both.1.unwrap_or_else(|| Line::Ours(blank())),
                    )
                })
            })
            .collect(),
        changes: (update.into_iter())
            .flat_map(|update| &update.rows)
            .map(|row| {
                let side = |label, text: &Option<String>| {
                    let value = own_or(text.as_deref(), || w::pkg_nothing_value(lang));
                    Some(Fact::new(label, [value]))
                };
                ChangeSays {
                    title: own_or(Some(&row.label), || w::pkg_change_other(lang)),
                    name: None,
                    mark: changed(&row.change, lang),
                    before: side(w::pkg_before(lang), &row.before),
                    after: side(w::pkg_after(lang), &row.after),
                    also: Vec::new(),
                }
            })
            .collect(),
        // New rights have a box to tick, see `PageSays::access`. That there are none says nothing about the other parts of the update, so it
        // stands only in `ReviewSays::no_more_access`.
        access: update.map_or_else(Vec::new, |update| match &update.access {
            None => vec![w::pkg_access_unchecked(lang)],
            Some(access) if access.erases_values => vec![w::pkg_access_erases(lang)],
            Some(_) => Vec::new(),
        }),
        news: update.and_then(|update| account(w::pkg_changes(lang), update.changes.as_ref()?)),
        details: w::pkg_details(lang),
        account: [
            account(w::pkg_runs(lang), &flow.runs),
            account(w::pkg_explanation(lang), &flow.explanation),
        ]
        .into_iter()
        .flatten()
        .collect(),
        source: w::pkg_source_title(lang),
    }
}

pub(super) fn changed(change: &Changed, lang: Language) -> Sentence {
    match change {
        Changed::Added => w::pkg_change_added(lang),
        Changed::Removed => w::pkg_change_removed(lang),
        Changed::Changed => w::pkg_change_changed(lang),
        Changed::Other(_) => w::pkg_change_other(lang),
    }
}

// ---- Plugins ----

fn plugin_says(plugin: &Plugin, lang: Language) -> PluginSays {
    let service = plugin.service.as_ref();
    let update = plugin.update.as_ref();
    let service_name = service.map(|its| &*its.name);
    let needs = plugin.needs.iter().map(|its| need(its, service_name, lang));
    let changes = update.map(|update| {
        let rows = update
            .rows
            .iter()
            .map(|row| plugin_change(row, plugin, lang));
        rows.collect::<Vec<_>>()
    });
    PluginSays {
        warnings: plugin.warnings.iter().filter_map(prose).collect(),
        service: service.map(|its| service_says(its, lang)),
        no_service: service.is_none().then(|| w::pkg_no_connection(lang)),
        sign_ins: (!plugin.needs.is_empty())
            .then(|| Fact::new(w::pkg_signin_label(lang), needs.collect::<Vec<_>>())),
        scopes: (!plugin.scopes.is_empty()).then(|| ScopesSays {
            title: if update.is_some() {
                w::pkg_scopes_changed(lang)
            } else {
                w::pkg_scopes_asked(lang)
            },
            rows: plugin.scopes.iter().map(|row| scope(row, lang)).collect(),
            note: scopes_note(plugin, lang),
        }),
        changes: changes.filter(|rows| !rows.is_empty()).map(|rows| {
            let rows_of = update.into_iter().flat_map(|update| &update.rows);
            let only_actions =
                (rows_of.into_iter()).all(|row| matches!(row, PluginRow::Action { .. }));
            // An address or a sign-in isn't an action.
            let title = if only_actions {
                w::pkg_actions_changed(lang)
            } else {
                w::pkg_changes(lang)
            };
            (title, rows)
        }),
        keeps_access: update.map(|update| {
            if update.keeps_access {
                w::pkg_keeps_access(lang)
            } else if service.is_none() {
                w::pkg_loses_plugin(lang)
            } else {
                w::pkg_needs_permission_again(lang)
            }
        }),
    }
}

fn service_says(service: &Service, lang: Language) -> ServiceSays {
    let count = |label, count| {
        let count = names::alone(lang, &Filling::count(count));
        Fact::new(label, [Line::Ours(count)])
    };
    let (tools, tools_note) = match &service.tools {
        Tools::Reviewed { reads, writes } => (
            vec![
                count(w::pkg_reads_fact(lang), *reads),
                count(w::pkg_writes_fact(lang), *writes),
            ],
            None,
        ),
        Tools::FromTheServer => (Vec::new(), Some(w::pkg_tools_from_server(lang))),
        Tools::Other(_) => (Vec::new(), Some(w::pkg_tools_other(lang))),
    };
    ServiceSays {
        title: w::pkg_service_label(lang),
        name: own_or(Some(&service.name), || w::pkg_service_label(lang)),
        address: address(&service.address, lang),
        tools,
        tools_note,
    }
}

fn address(text: &str, lang: Language) -> Fact {
    Fact::new(w::pkg_url_label(lang), own(text))
}

/// With whom one signs in. The exact address says more than any name.
fn need(need: &Need, service: Option<&str>, lang: Language) -> Line {
    if let Some(address) = need.address.as_deref().and_then(own) {
        return address;
    }
    match &*need.provider {
        "google-workspace" => return Line::Own("Google Workspace".to_owned()),
        "slack" => return Line::Own("Slack".to_owned()),
        _ => {}
    }
    // A plugin's own sign-in is usually called like its service, in small letters. Any other one keeps its id, because the service's name would
    // be a guess.
    let letters = |name: &str| {
        let letters = name.chars().filter(|sign| sign.is_alphanumeric());
        letters.collect::<String>().to_lowercase()
    };
    let service = service.filter(|name| letters(name) == need.provider);
    own_or(service.or(Some(&need.provider)), || {
        w::pkg_signin_fallback(lang)
    })
}

fn scope(row: &ScopeRow, lang: Language) -> ScopeSays {
    let code = || own_or(Some(&row.scope.scope), || w::pkg_a_permission(lang));
    ScopeSays {
        title: (row.scope.label.as_deref())
            .and_then(own)
            .unwrap_or_else(code),
        scope: code(),
        mark: row.mark.as_ref().map(|mark| match mark {
            Mark::New => w::pkg_mark_new(lang),
            Mark::Removed => w::pkg_mark_removed(lang),
            Mark::Kept => w::pkg_mark_kept(lang),
        }),
    }
}

/// What happens to the permissions at the person's account. A package never gives or takes any of them.
fn scopes_note(plugin: &Plugin, lang: Language) -> Sentence {
    let Some(update) = &plugin.update else {
        return w::pkg_scopes_note(lang);
    };
    let before = update.rows.iter().find_map(|row| match row {
        PluginRow::SignIn { before, .. } => before.as_ref(),
        _ => None,
    });
    // Only these two are named for sure. Another provider's id isn't what the person calls their account.
    let account = plugin.needs.first().or(before).and_then(|its| {
        let name = match &*its.provider {
            "google-workspace" => "Google",
            "slack" => "Slack",
            _ => return None,
        };
        Filling::name(name, Of::Other, None)
    });
    if plugin.service.is_none() {
        return w::pkg_connection_goes(lang, account);
    }
    let count = |mark: &Mark| {
        let marks = plugin.scopes.iter().filter_map(|row| row.mark.as_ref());
        marks.filter(|its| *its == mark).count() as u64
    };
    match (count(&Mark::New), count(&Mark::Removed)) {
        (0, 0) => w::pkg_scopes_same(lang),
        (new, 0) => w::pkg_scopes_new(lang, new),
        (0, _) => w::pkg_scopes_fewer(lang, account),
        _ => w::pkg_scopes_untouched(lang, account),
    }
}

fn plugin_change(row: &PluginRow, plugin: &Plugin, lang: Language) -> ChangeSays {
    let before =
        |lines: Vec<Line>| (!lines.is_empty()).then(|| Fact::new(w::pkg_before(lang), lines));
    let after =
        |lines: Vec<Line>| (!lines.is_empty()).then(|| Fact::new(w::pkg_after(lang), lines));
    let place = |service: &Service| {
        let lines = [own(&service.name), own(&service.address)];
        lines.into_iter().flatten().collect::<Vec<_>>()
    };
    let change = |title, mark, now, then| ChangeSays {
        title,
        name: None,
        mark,
        before: before(now),
        after: after(then),
        also: Vec::new(),
    };
    let changed_mark = || changed(&Changed::Changed, lang);
    match row {
        PluginRow::ServiceAdded(service) => change(
            Line::Ours(w::pkg_service_label(lang)),
            changed(&Changed::Added, lang),
            Vec::new(),
            place(service),
        ),
        PluginRow::ServiceRemoved(service) => change(
            Line::Ours(w::pkg_connection_removed_title(lang)),
            changed(&Changed::Removed, lang),
            place(service),
            Vec::new(),
        ),
        PluginRow::Address {
            before: now,
            after: then,
        } => change(
            Line::Ours(w::pkg_url_label(lang)),
            changed_mark(),
            own(now).into_iter().collect(),
            own(then).into_iter().collect(),
        ),
        PluginRow::Tools {
            before: now,
            after: then,
        } => {
            let from = |word: &str| {
                vec![Line::Ours(match word {
                    "from_server" => w::pkg_tools_from_server(lang),
                    "reviewed" => w::pkg_tools_reviewed_label(lang),
                    _ => w::pkg_tools_other(lang),
                })]
            };
            let title = Line::Ours(w::pkg_tools_label(lang));
            change(title, changed_mark(), from(now), from(then))
        }
        PluginRow::SignIn {
            before: now,
            after: then,
        } => {
            let service = plugin.service.as_ref().map(|its| &*its.name);
            let title = Line::Ours(w::pkg_signin_label(lang));
            let side = |its: &Option<Need>| {
                let line = its.as_ref().map(|its| need(its, service, lang));
                line.into_iter().collect::<Vec<_>>()
            };
            match (now, then) {
                // The same place, so only the way of signing in is another one.
                (Some(one), Some(other)) if one == other => {
                    let mark = w::pkg_signin_method_changed(lang);
                    change(title, mark, side(now), Vec::new())
                }
                (None, _) => change(
                    title,
                    changed(&Changed::Added, lang),
                    Vec::new(),
                    side(then),
                ),
                (_, None) => change(
                    title,
                    changed(&Changed::Removed, lang),
                    side(now),
                    Vec::new(),
                ),
                _ => change(title, changed_mark(), side(now), side(then)),
            }
        }
        PluginRow::Action {
            name,
            change: what,
            before: now,
            after: then,
            also,
        } => {
            let titles = [then, now].map(|side| side.as_ref()?.title.as_deref().and_then(own));
            let title = titles.into_iter().flatten().next();
            let lines = |side: &Option<PluginAction>| {
                let lines = side.iter().flat_map(|its| action(its, lang));
                lines.map(Line::Ours).collect::<Vec<_>>()
            };
            // The title can be another one, too. Then each side has its own.
            let renamed = matches!((now, then), (Some(now), Some(then)) if now.title != then.title);
            let titled = |side: &Option<PluginAction>| {
                let its = side.as_ref().filter(|_| renamed);
                let its = its.and_then(|its| own(its.title.as_deref().unwrap_or(name)));
                its.into_iter().chain(lines(side)).collect::<Vec<_>>()
            };
            ChangeSays {
                name: title.is_some().then(|| own(name)).flatten(),
                title: title
                    .or_else(|| own(name))
                    .unwrap_or_else(|| Line::Ours(w::pkg_action_unnamed(lang))),
                mark: changed(what, lang),
                before: before(titled(now)),
                after: after(titled(then)),
                also: also_changed(also, lang),
            }
        }
    }
}

/// What an action does and what holds for it, each limit on its own.
fn action(action: &PluginAction, lang: Language) -> Vec<Sentence> {
    let risk = match action.risk {
        Risk::Read => w::pkg_risk_read(lang),
        Risk::Write => w::pkg_risk_write(lang),
        Risk::Destructive => w::pkg_risk_destructive(lang),
        Risk::Other(_) => w::pkg_risk_other(lang),
    };
    let asks = if action.sends_email {
        // A rule for senders and recipients holds in its place, and has its own line below.
        None
    } else if action.asks_first {
        Some(w::pkg_asks_first(lang))
    } else {
        Some(w::pkg_asks_not(lang))
    };
    let is_blocked = action.is_unavailable || action.returns_credentials;
    let blocked = is_blocked.then(|| w::pkg_blocked(lang));
    let first = names::beside(lang, [Some(risk), asks, blocked].into_iter().flatten());
    let more = [
        targets(&action.targets, lang),
        action.sends_email.then(|| w::pkg_sends_email(lang)),
        action
            .is_unavailable
            .then(|| w::pkg_action_unavailable(lang)),
        action
            .returns_credentials
            .then(|| w::pkg_returns_keys(lang)),
        action
            .has_limited_inputs
            .then(|| w::pkg_limited_inputs(lang)),
    ];
    first
        .into_iter()
        .chain(more.into_iter().flatten())
        .collect()
}

fn targets(targets: &[String], lang: Language) -> Option<Sentence> {
    let mut kinds: Vec<Filling> = Vec::new();
    for target in targets {
        let words = Filling::words(match &**target {
            "email" => w::pkg_target_email(lang),
            "web.host" => w::pkg_target_web(lang),
            _ => w::pkg_target_other(lang),
        });
        if !kinds.contains(&words) {
            kinds.push(words);
        }
    }
    let count = kinds.len() as u64;
    // Each is a word of its own beside a label, so they stand between commas.
    let row = kinds
        .into_iter()
        .reduce(|left, right| Filling::words(c::comma(lang, left, right)))?;
    Some(w::pkg_targets(lang, count, row))
}

fn also_changed(also: &[String], lang: Language) -> Vec<Sentence> {
    let mut lines = Vec::new();
    for word in also {
        let words = match &**word {
            "inputs" => w::pkg_also_inputs(lang),
            "destinations" => w::pkg_also_destinations(lang),
            "wording" => w::pkg_also_wording(lang),
            "preview" => w::pkg_also_preview(lang),
            "risk_source" => w::pkg_also_risk_source(lang),
            _ => w::pkg_also_other(lang),
        };
        if !lines.contains(&words) {
            lines.push(words);
        }
    }
    lines
}

// ---- Below the packages ----

fn section_says(section: &Section, lang: Language) -> Option<SectionSays> {
    // Automations and plugins stand with their packages.
    let Content::Text { text, packages } = &section.content else {
        return None;
    };
    Some(SectionSays {
        title: own_or(Some(&section.label), || w::pkg_details(lang)),
        packages: (packages.iter())
            .map(|(name, version)| package_version(name, version, lang))
            .collect(),
        text: text.clone(),
    })
}

fn sign_in(sign_in: &SignIn, review: &Review, lang: Language) -> (Line, Vec<Sentence>) {
    // The provider is only an id, and the plugin that needs it knows what the service is called.
    let plugin = (review.plugins()).find(|plugin| plugin.needs.contains(&sign_in.need));
    let service = plugin.and_then(|plugin| Some(&*plugin.service.as_ref()?.name));
    let packages =
        (sign_in.needed_by.iter()).map(|its| package_version(&its.package, &its.version, lang));
    (need(&sign_in.need, service, lang), packages.collect())
}

fn choices(list: &Choices, lang: Language) -> ChoicesSays {
    ChoicesSays {
        key: list.key.clone(),
        title: own_or(Some(&list.label), || w::pkg_choices_heading(lang)),
        packages: (list.packages.iter())
            .filter(|_| list.packages.len() > 1)
            .map(|(name, version)| package_version(name, version, lang))
            .collect(),
        note: list.note.as_ref().and_then(prose),
        options: (list.options.iter())
            .map(|option| OptionSays {
                id: option.id.clone(),
                title: own_or(Some(&option.label), || w::pkg_choice_unnamed(lang)),
                mark: option.needs_its_id.then(|| own(&option.id)).flatten(),
            })
            .collect(),
        limit: outside::choose(
            lang,
            list.least,
            at_most(list, list.most),
            list.options.len() as u64,
        ),
    }
}

/// The word at the end of a row that names one use: what becomes of it when the package goes, from the `detach` of
/// [`User`](phone_install::User). An app draws such rows only for the uses that differ from most.
pub fn way_of_use(detach: &str, language: Language) -> Sentence {
    match detach {
        "auto" => w::pkg_detach_auto(language),
        _ => w::pkg_detach_other(language),
    }
}

pub(super) fn used_by(used_by: Option<&UsedBy>, around: &Around<'_>) -> UsedBySays {
    let l = around.app.language;
    let mut fonsos: Vec<(String, Line)> = Vec::new();
    for user in used_by.into_iter().flat_map(|its| &its.users) {
        // One Fonso can use several of the packages, and stands here once.
        if !fonsos.iter().any(|(id, _)| *id == user.fonso) {
            let name = (around.app.fonso)(&user.fonso);
            let name = own_or(name.as_deref(), || c::cat_a_fonso(l));
            fonsos.push((user.fonso.clone(), name));
        }
    }
    let count = fonsos.len() as u64;
    let is_cut = used_by.is_some_and(|its| its.is_cut);
    let missing = used_by.map_or(0, |its| its.total.saturating_sub(its.users.len() as u64));
    UsedBySays {
        title: if count == 0 || is_cut {
            w::pkg_used_by(l)
        } else {
            w::pkg_used_by_fonsos(l, count)
        },
        note: if used_by.is_none() {
            Some(w::pkg_usage_not_reported(l))
        } else if missing > 0 {
            Some(w::pkg_uses_unlisted(l, missing))
        } else {
            (count == 0 && !is_cut).then(|| w::pkg_used_by_nobody(l))
        },
        show_all: c::cat_show_all(l, count),
        fonsos,
    }
}
