//! The list of packages, the switch for automatic updates, and the page of one package.

use approval_words::outside;
use phone_catalog::{
    Blocker, Button, CheckTrouble, Chosen, ComputerName, Filter, GitHub, Kind, List, Named, Newer,
    NoButton, Note, OnComputer, OneVersion, Package, Platform, Public, Published, Publisher,
    Reason, Row, Seen, State, Switch, SwitchStatus, Title, Trouble, UpdateHow, Used, Users, View,
    WhichComputer, WhichPackage,
};
use sentences::{Filling, Of};

use crate::{
    App, By, Fact, Language, Line, Sentence,
    names::{self, FillSentence, own},
    words::{catalog as w, install},
};

/// What a plugin is for, as the registry sorts it. **It only helps to find a plugin:** no signature covers the word, and it says nothing
/// about what the plugin may do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Category {
    AiModels,
    Browser,
    Calendar,
    Code,
    Communication,
    Data,
    Design,
    Documents,
    Finance,
    Infrastructure,
    Lifestyle,
    Media,
    Meetings,
    Observability,
    Sales,
    Search,
    Tasks,
    /// Also every plugin without a category, or with one that this version doesn't know. It belongs at the end of the list.
    Other,
}

impl Category {
    /// All of them, `Other` last. An app sorts the others by their labels, in the person's language.
    pub const ALL: [Self; 18] = [
        Self::AiModels,
        Self::Browser,
        Self::Calendar,
        Self::Code,
        Self::Communication,
        Self::Data,
        Self::Design,
        Self::Documents,
        Self::Finance,
        Self::Infrastructure,
        Self::Lifestyle,
        Self::Media,
        Self::Meetings,
        Self::Observability,
        Self::Sales,
        Self::Search,
        Self::Tasks,
        Self::Other,
    ];

    /// The registry's word for it.
    pub const fn code(self) -> &'static str {
        match self {
            Self::AiModels => "ai_models",
            Self::Browser => "browser_and_desktop",
            Self::Calendar => "calendar",
            Self::Code => "code",
            Self::Communication => "communication",
            Self::Data => "data",
            Self::Design => "design",
            Self::Documents => "documents",
            Self::Finance => "finance",
            Self::Infrastructure => "infrastructure",
            Self::Lifestyle => "lifestyle",
            Self::Media => "media",
            Self::Meetings => "meetings",
            Self::Observability => "observability",
            Self::Sales => "sales_and_marketing",
            Self::Search => "search",
            Self::Tasks => "tasks",
            Self::Other => "other",
        }
    }

    fn known(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.code() == code)
    }

    /// The category of a row.
    pub fn of(row: &Row) -> Self {
        let word = row.category.as_deref();
        word.and_then(Self::known).unwrap_or(Self::Other)
    }

    /// What it's called.
    pub fn label(self, lang: Language) -> Sentence {
        match self {
            Self::AiModels => w::cat_topic_ai_models(lang),
            Self::Browser => w::cat_topic_browser(lang),
            Self::Calendar => w::cat_topic_calendar(lang),
            Self::Code => w::cat_topic_code(lang),
            Self::Communication => w::cat_topic_communication(lang),
            Self::Data => w::cat_topic_data(lang),
            Self::Design => w::cat_topic_design(lang),
            Self::Documents => w::cat_topic_documents(lang),
            Self::Finance => w::cat_topic_finance(lang),
            Self::Infrastructure => w::cat_topic_infrastructure(lang),
            Self::Lifestyle => w::cat_topic_lifestyle(lang),
            Self::Media => w::cat_topic_media(lang),
            Self::Meetings => w::cat_topic_meetings(lang),
            Self::Observability => w::cat_topic_observability(lang),
            Self::Sales => w::cat_topic_sales(lang),
            Self::Search => w::cat_topic_search(lang),
            Self::Tasks => w::cat_topic_tasks(lang),
            Self::Other => w::cat_topic_other(lang),
        }
    }
}

/// Two plugins that show what is in a category, below its name. Give all of its rows in the order in which they're drawn: those with a
/// picture come first, because more people know them.
pub fn examples<'a>(
    rows: impl IntoIterator<Item = &'a Row> + Clone,
    lang: Language,
) -> Option<Line> {
    let with_a_picture = rows.clone().into_iter().filter(|row| row.picture.is_some());
    let mut titles: Vec<&str> = Vec::new();
    for row in with_a_picture.chain(rows) {
        let title = &*row.title.text;
        if !titles.contains(&title) && own(title).is_some() {
            titles.push(title);
        }
        if titles.len() == 2 {
            break;
        }
    }
    let name = |text: &str| Filling::name(text, Of::Plugin, None);
    match titles.as_slice() {
        [one] => own(one),
        [first, second] => Some(Line::Ours(w::comma(lang, name(first)?, name(second)?))),
        _ => None,
    }
}

/// What a filter above the list is called.
pub fn filter(filter: Filter, lang: Language) -> Sentence {
    match filter {
        Filter::All => w::cat_filter_all(lang),
        Filter::Plugins => w::cat_filter_plugins(lang),
        Filter::Skills => w::cat_filter_skills(lang),
        Filter::Flows => w::cat_filter_flows(lang),
        Filter::Personas => w::cat_filter_personas(lang),
        Filter::MemoryPacks => w::cat_filter_memory_packs(lang),
        Filter::Abilities => w::cat_filter_abilities(lang),
    }
}

/// The kind of a package. One that this version doesn't know is a package.
pub fn kind(kind: Kind, lang: Language) -> Sentence {
    match kind {
        Kind::Plugin => w::cat_kind_plugin(lang),
        Kind::Skill => w::cat_kind_skill(lang),
        Kind::Flow => w::cat_kind_flow(lang),
        Kind::Persona => w::cat_kind_persona(lang),
        Kind::MemoryPack => w::cat_kind_memory_pack(lang),
        Kind::Ability => w::cat_kind_ability(lang),
        Kind::Other => w::cat_kind_package(lang),
    }
}

// ---- The list ----

/// The words around the rows of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageSays {
    /// The page title.
    pub title: Sentence,
    /// Placeholder for the search field.
    pub search: Sentence,
    /// Heading over the plugins that are in use, on the page that shows only plugins.
    pub in_use: Sentence,
    /// Heading over the categories on that page.
    pub find: Sentence,
    /// The switch for automatic updates, if there is one.
    pub switch: Option<SwitchSays>,
    /// What stands in place of the rows when there's surely nothing. Otherwise, the notes say why there's none.
    pub empty: Option<Sentence>,
    /// How the public list stands.
    pub public: Vec<Sentence>,
    /// How the computers stand.
    pub notes: Vec<NoteSays>,
    /// The button for another try, when one can help.
    pub try_again: Option<Sentence>,
}

/// What isn't known of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteSays {
    /// The words.
    pub words: Sentence,
    /// The computer is only being asked. It usually answers at once, so show this only after a few seconds.
    pub is_checking: bool,
}

/// The words around the list, for what the person looks for.
pub fn page(list: &List, view: &View, app: &App<'_>) -> PageSays {
    let l = app.language;
    let mut notes: Vec<NoteSays> = Vec::new();
    for one in &list.notes {
        let says = NoteSays {
            words: note(one, app),
            is_checking: matches!(one, Note::Checking { .. }),
        };
        // Two computers can have the same thing said about them.
        if !notes.contains(&says) {
            notes.push(says);
        }
    }
    let can_help = list.public.trouble.is_some()
        || list.public.is_partial
        || (list.notes.iter())
            .any(|note| matches!(note, Note::Silent { .. } | Note::Unreadable { .. }));
    PageSays {
        title: w::cat_title(l),
        search: w::cat_search(l),
        in_use: w::cat_section_in_use(l),
        find: w::cat_section_find(l),
        switch: list.switch.as_ref().map(|one| switch(one, l)),
        empty: list.is_surely_empty.then(|| {
            Filling::quote(l, &view.search, None)
                .map_or_else(|| w::cat_no_packages(l), |query| w::cat_no_match(l, query))
        }),
        public: public(&list.public, l),
        notes,
        try_again: (can_help && !list.public.is_reading).then(|| outside::try_again(l)),
    }
}

/// What stands in the place of a package's page while somebody has come by a link and the package isn't found yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedSays {
    /// The name, as the link has it.
    pub name: String,
    /// What is so.
    pub line: Sentence,
    /// The button that reads the catalog once more, if that can help.
    pub try_again: Option<Sentence>,
}

/// The same for [`Named`]. `None` if the package is there, and with it its page.
pub fn named(name: &str, named: &Named, lang: Language) -> Option<NamedSays> {
    let (line, can_help) = match named {
        Named::Here(_) => return None,
        Named::Reading => (w::cat_public_reading(lang), false),
        // The name comes from a link that anybody can have made.
        Named::Missing => match Filling::quote(lang, name, None) {
            Some(name) => (w::cat_not_found(lang, name), false),
            None => (w::cat_no_button_not_listed(lang), false),
        },
        Named::NotKnown => (w::cat_public_unreachable(lang), true),
    };
    Some(NamedSays {
        name: name.to_owned(),
        line,
        try_again: can_help.then(|| outside::try_again(lang)),
    })
}

/// How the public list stands, beside its rows and on the page of a package.
pub fn public(public: &Public, lang: Language) -> Vec<Sentence> {
    let mut lines = Vec::new();
    match (public.trouble, public.read_at) {
        (Some(_), Some(at)) => lines.extend([
            w::cat_public_stale(lang),
            w::cat_there_at(lang, Filling::time(at)),
        ]),
        (Some(_), None) => lines.push(w::cat_public_unreachable(lang)),
        (None, _) if public.is_reading => lines.push(w::cat_public_reading(lang)),
        (None, _) => {}
    }
    if public.is_partial {
        lines.push(w::cat_public_partial(lang));
    }
    lines
}

fn note(note: &Note, app: &App<'_>) -> Sentence {
    let l = app.language;
    match note {
        Note::Checking { since: Some(_), .. } => w::cat_computer_stale(l),
        // Nothing earlier stands there, so nothing can be said about it.
        Note::Checking { computer, .. } => w::cat_computer_not_yet(l, called(computer)),
        Note::Silent {
            computer,
            since: Some(at),
        } => w::cat_computer_silent_at(l, called(computer), Filling::time(*at)),
        Note::Silent { computer, .. } => w::cat_computer_silent(l, called(computer)),
        Note::Refused { computer, .. } => {
            w::cat_computer_refused(l, called(computer), app.device.into())
        }
        Note::Unreadable { .. } => w::cat_computer_partial(l),
    }
}

pub(crate) fn called(computer: &ComputerName) -> Filling {
    names::computer(
        &computer.name,
        computer.mark.as_deref(),
        Some(computer.key.as_str()),
    )
}

/// A computer as a heading or a row. One without a name still has to be told from the others.
pub(crate) fn computer_name(computer: &ComputerName, lang: Language) -> Sentence {
    if sentences::outside(&computer.name).is_some() {
        return names::alone(lang, &called(computer));
    }
    let key: String = computer.key.as_str().chars().take(8).collect();
    w::cat_computer_by_key(lang, names::version(&key))
}

/// The switch for automatic updates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchSays {
    /// Its name.
    pub title: Sentence,
    /// What has to be said about the last change, or why nobody knows how it stands. Without a word of a computer show no switch at all: one
    /// that looks off would say something.
    pub status: Option<Sentence>,
    /// For what it counts.
    pub scope: Sentence,
    /// What an update may bring along.
    pub access: Sentence,
}

/// The words around the switch.
pub fn switch(switch: &Switch, lang: Language) -> SwitchSays {
    let status = switch.status.map(|status| match status {
        SwitchStatus::Unavailable => w::cat_switch_unavailable(lang),
        SwitchStatus::Checking => w::cat_switch_checking(lang),
        SwitchStatus::ChangedElsewhere => w::cat_switch_elsewhere(lang),
        SwitchStatus::NotConfirmed => w::cat_switch_unconfirmed(lang),
        SwitchStatus::NotChanged => w::cat_switch_not_changed(lang),
        SwitchStatus::NotReady => w::cat_switch_not_ready(lang),
        SwitchStatus::NotVerified => w::cat_switch_not_verified(lang),
    });
    SwitchSays {
        title: w::cat_switch_title(lang),
        status: status.or_else(|| switch.on.is_none().then(|| w::cat_switch_unavailable(lang))),
        scope: w::cat_switch_scope(lang),
        access: w::cat_switch_access(lang),
    }
}

/// Where a row stands. What the heading above it says already isn't said again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// In a list of any packages.
    List,
    /// Under "In use".
    InUse,
    /// On the page of a category.
    Category,
}

/// One package in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowSays {
    /// Its publisher's title for it. It's only a label: another package can have the same one.
    pub title: Line,
    /// Who has published it. It stands beside every title.
    pub by: Option<By>,
    /// What its publisher says about it.
    pub summary: Option<Line>,
    /// Its kind and where it's used.
    pub detail: Sentence,
    /// That there's a newer version.
    pub update: Option<Sentence>,
}

/// The words of one row.
pub fn row(row: &Row, place: Place, lang: Language) -> RowSays {
    let is_used = |used: &Used| match used {
        Used::By {
            fonsos,
            projects,
            computers,
            ..
        } => *fonsos > 0 || *projects > 0 || !computers.is_empty(),
        Used::NotInstalled | Used::ByNobody | Used::NotKnown => false,
    };
    let use_ = used(&row.used, row.sole_fonso_name.as_deref(), lang);
    let detail = if place != Place::List && is_used(&row.used) {
        use_
    } else {
        let category = row.category.as_deref().and_then(Category::known);
        let count = |count: Option<i64>| count.and_then(|count| u64::try_from(count).ok());
        let parts = [
            Some(kind(row.kind, lang)),
            category
                .filter(|_| place == Place::List && row.kind == Kind::Plugin)
                .map(|one| one.label(lang)),
            known_role(row.role.as_deref(), lang),
            Some(use_),
            count(row.reads).map(|count| w::cat_row_reads(lang, count)),
            count(row.changes).map(|count| w::cat_row_changes(lang, count)),
            (row.tools_from_server && place == Place::Category)
                .then(|| w::cat_tools_from_server(lang)),
        ];
        names::beside(lang, parts.into_iter().flatten()).unwrap_or_else(|| kind(row.kind, lang))
    };
    RowSays {
        title: title(&row.title, lang),
        by: (row.publisher.as_ref())
            .and_then(|one| by(one, lang))
            .or_else(|| scope(&row.title)),
        summary: row.summary.as_deref().and_then(own),
        detail,
        update: row.update.then(|| w::cat_update_available(lang)),
    }
}

fn title(title: &Title, lang: Language) -> Line {
    names::own_or(Some(&title.text), || w::cat_a_package(lang))
}

fn scope(title: &Title) -> Option<By> {
    Some(By {
        name: own(title.scope.as_deref()?)?,
        certified: None,
    })
}

fn by(publisher: &Publisher, lang: Language) -> Option<By> {
    if publisher.is_certified {
        return Some(names::cortexkit(lang));
    }
    Some(By {
        name: own(&publisher.name)?,
        certified: None,
    })
}

/// Where a package is used, on all computers together. `sole` is the name of the only Fonso, if it's known.
fn used(used: &Used, sole: Option<&str>, lang: Language) -> Sentence {
    match used {
        Used::NotInstalled => w::cat_not_installed(lang),
        Used::ByNobody => w::cat_not_in_use(lang),
        Used::NotKnown => w::cat_use_unknown(lang),
        Used::By {
            fonsos,
            projects,
            computers,
            is_all,
        } => {
            let count = |count: u32| u64::from(count);
            used_by(
                (count(*fonsos), count(*projects)),
                computers,
                *is_all,
                sole,
                lang,
            )
        }
    }
}

fn used_by(
    (fonsos, projects): (u64, u64),
    computers: &[WhichComputer],
    is_all: bool,
    sole: Option<&str>,
    lang: Language,
) -> Sentence {
    let sole = sole.and_then(|name| Filling::name(name, Of::Fonso, None));
    // While a computer hasn't said who uses it, there can be more: "at least".
    match (fonsos, projects, sole) {
        (0, 0, _) => names::beside(lang, computers.iter().map(|one| personal(one, lang)))
            .unwrap_or_else(|| {
                if is_all {
                    w::cat_not_in_use(lang)
                } else {
                    w::cat_use_unknown(lang)
                }
            }),
        (0, projects, _) if is_all => w::cat_used_by_projects(lang, projects),
        (0, projects, _) => w::cat_used_at_least_projects(lang, projects),
        (_, 0, Some(name)) if is_all => w::cat_used_by(lang, name),
        (_, 0, Some(name)) => w::cat_used_at_least(lang, name),
        (fonsos, 0, None) if is_all => w::cat_used_by_fonsos(lang, fonsos),
        (fonsos, 0, None) => w::cat_used_at_least_fonsos(lang, fonsos),
        (_, projects, Some(name)) if is_all => {
            w::cat_used_by_name_and_projects(lang, projects, name)
        }
        (_, projects, Some(name)) => w::cat_used_at_least_name_and_projects(lang, projects, name),
        (1, projects, None) if is_all => w::cat_used_by_one_fonso_and_projects(lang, projects),
        (1, projects, None) => w::cat_used_at_least_one_fonso_and_projects(lang, projects),
        (fonsos, projects, None) if is_all => {
            w::cat_used_by_fonsos_and_projects(lang, fonsos, projects)
        }
        (fonsos, projects, None) => {
            w::cat_used_at_least_fonsos_and_projects(lang, fonsos, projects)
        }
    }
}

fn personal(computer: &WhichComputer, lang: Language) -> Sentence {
    match &computer.paired {
        Some(paired) => w::cat_personal_on(lang, called(paired)),
        None => w::cat_personal_unknown(lang),
    }
}

// ---- One package ----

/// The page of one package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageSays {
    /// Its publisher's title for it.
    pub title: Line,
    /// Its exact name, by which it's known.
    pub name: Line,
    /// Its kind.
    pub kind: Sentence,
    /// Who has published it.
    pub by: Option<By>,
    /// The version that is there now, or the one that would come.
    pub version: Option<Sentence>,
    /// What its publisher says about it.
    pub summary: Option<Line>,
    /// That CortexKit has neither published nor reviewed it.
    pub outside: Option<Sentence>,
    /// How the public list stands, if something about it has to be said.
    pub public: Vec<Sentence>,
    /// What the registry says about the latest version, and where the package is used.
    pub facts: Vec<Fact>,
    /// What it can do.
    pub tools: Option<ToolsSays>,
    /// The one button of the page, or why there's none.
    pub button: ButtonSays,
    /// Heading over the computers.
    pub on_computers: Sentence,
    /// How it stands on each computer, in the order of the rules.
    pub computers: Vec<ComputerSays>,
    /// Who uses it.
    pub users: Option<UsersSays>,
    /// The button that leads to the Fonsos for which it can be turned on, and the title of that page. Offer it only if there are Fonsos.
    pub turn_on: Option<(Sentence, Sentence)>,
    /// Where it can be removed. The phone can't do it.
    pub remove: Option<Sentence>,
}

/// What a package can do, by the registry's count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolsSays {
    /// The heading.
    pub title: Sentence,
    /// How many actions read, and how many change something.
    pub facts: Vec<Fact>,
    /// That they are known only later.
    pub note: Option<Sentence>,
}

/// The one button of a package's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ButtonSays {
    /// It opens the review. Nothing is installed by a tap.
    Review(Sentence),
    /// It isn't known yet whether there's one.
    Checking(Sentence),
    /// There's none, and why.
    Not(Sentence),
    /// There's none, and nothing has to be said.
    Nothing,
}

/// Who uses a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsersSays {
    /// How many, as a heading.
    pub title: Sentence,
    /// The Fonsos by name, in the order of the rules.
    pub fonsos: Vec<Line>,
    /// The projects by name, in the order of the rules.
    pub projects: Vec<Line>,
    /// Where the person uses it themselves.
    pub computers: Vec<Sentence>,
    /// The button behind the first names of a long list.
    pub show_all: Sentence,
}

/// What stands in place of a package that neither the public list nor a computer has.
pub fn missing(of: &Public, lang: Language) -> Vec<Sentence> {
    let lines = public(of, lang);
    // While the list is read, or when it can't be, nobody knows whether it has the package.
    if of.is_reading || of.trouble.is_some() {
        lines
    } else {
        std::iter::once(w::cat_package_unavailable(lang))
            .chain(lines)
            .collect()
    }
}

/// The page of a package.
pub fn package(package: &Package, app: &App<'_>) -> PackageSays {
    let l = app.language;
    let row = &package.row;
    let is_installed = row.used != Used::NotInstalled;
    let version = match &package.button {
        Button::Update { from, .. } => Some(from),
        Button::Install { version, .. } => Some(version),
        Button::None(_) => package.published.as_ref().map(|its| &its.version),
    };
    let users = users(&package.users, l);
    PackageSays {
        title: title(&row.title, l),
        name: names::own_or(Some(&row.id.name), || w::cat_a_package(l)),
        kind: kind(row.kind, l),
        by: (row.publisher.as_ref()).and_then(|one| by(one, l)),
        version: version.map(|version| w::cat_version_label(l, names::version(version))),
        summary: row.summary.as_deref().and_then(own),
        outside: (package.outside.as_deref())
            .map(|scope| w::cat_publisher_warning(l, names::exact(l, scope))),
        public: public(&package.public, l),
        facts: facts(package, l),
        tools: (package.published.as_ref()).and_then(|its| tools(its, row.kind, l)),
        button: button(&package.button, app),
        on_computers: w::cat_on_computers(l),
        computers: (package.computers.iter())
            .map(|one| computer(one, l))
            .collect(),
        users,
        turn_on: (is_installed
            && matches!(
                row.kind,
                Kind::Plugin | Kind::Skill | Kind::Flow | Kind::Ability
            ))
        .then(|| (w::cat_turn_on_for(l), w::cat_turn_on_title(l))),
        remove: is_installed.then(|| remove(package, l)),
    }
}

fn facts(package: &Package, lang: Language) -> Vec<Fact> {
    let row = &package.row;
    let published = package.published.as_ref();
    let ours = |sentence| [Line::Ours(sentence)];
    let mut facts = Vec::new();
    if let Some(by) = row.publisher.as_ref().and_then(|one| by(one, lang)) {
        facts.push(Fact::new(w::cat_label_publisher(lang), [by.name]));
    }
    if let Some(its) = published {
        let version = names::version(&its.version);
        let words = match its.at {
            Some(at) => w::cat_version_published(lang, at, version),
            None => names::alone(lang, &version),
        };
        facts.push(Fact::new(w::cat_latest_version(lang), ours(words)));
    }
    let memory = published.and_then(|its| its.memory.as_ref()?.role.as_deref());
    if let Some(word) = row.role.as_deref().or(memory) {
        facts.push(Fact::new(w::cat_role(lang), ours(role(word, lang))));
    }
    if let Some(systems) = published.and_then(|its| platforms(&its.platforms, lang)) {
        facts.push(Fact::new(w::cat_works_on(lang), ours(systems)));
    }
    let used = used(&row.used, row.sole_fonso_name.as_deref(), lang);
    facts.push(Fact::new(w::cat_here_label(lang), ours(used)));
    facts
}

/// Whose memory a memory pack is for.
fn role(word: &str, lang: Language) -> Sentence {
    known_role(Some(word), lang).unwrap_or_else(|| w::cat_role_other(lang))
}

/// The same for a row of the list, which has no room to explain that a role is unknown.
fn known_role(word: Option<&str>, lang: Language) -> Option<Sentence> {
    Some(match word? {
        "project" => w::cat_role_project(lang),
        "agent" => w::cat_role_fonsos(lang),
        "base" => w::cat_role_base(lang),
        _ => return None,
    })
}

fn platforms(platforms: &[Platform], lang: Language) -> Option<Sentence> {
    let mut names: Vec<Filling> = Vec::new();
    for platform in platforms {
        let name = match platform {
            Platform::MacOs => Filling::name("macOS", Of::Other, None)?,
            Platform::Windows => Filling::name("Windows", Of::Other, None)?,
            Platform::Linux => Filling::name("Linux", Of::Other, None)?,
            Platform::Other => w::cat_platform_other(lang).fill(),
        };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    // Each is a word of its own beside a label, and so is "Other".
    let names = names.into_iter();
    let row = names.reduce(|left, right| w::comma(lang, left, right).fill())?;
    Some(names::alone(lang, &row))
}

fn tools(its: &Published, kind: Kind, lang: Language) -> Option<ToolsSays> {
    let is_ability = kind == Kind::Ability;
    let fact = |label, count: Option<i64>| {
        let count = u64::try_from(count?).ok()?;
        let value = names::alone(lang, &Filling::count(count));
        Some(Fact::new(label, [Line::Ours(value)]))
    };
    let labels = if is_ability {
        (w::cat_read_tools(lang), w::cat_action_tools(lang))
    } else {
        (w::cat_reads_label(lang), w::cat_changes_label(lang))
    };
    let facts: Vec<Fact> = if its.actions_come_later {
        Vec::new()
    } else {
        [fact(labels.0, its.reads), fact(labels.1, its.changes)]
            .into_iter()
            .flatten()
            .collect()
    };
    let note = its.actions_come_later.then(|| w::cat_tools_later(lang));
    (note.is_some() || !facts.is_empty()).then(|| ToolsSays {
        title: w::cat_can_label(lang),
        facts,
        note,
    })
}

fn button(button: &Button, app: &App<'_>) -> ButtonSays {
    let l = app.language;
    match button {
        Button::Install { .. } => ButtonSays::Review(w::cat_review_install(l)),
        Button::Update { .. } => ButtonSays::Review(w::cat_review_update(l)),
        Button::None(why) => match why {
            NoButton::Installed => ButtonSays::Nothing,
            NoButton::Checking => ButtonSays::Checking(w::cat_checking(l)),
            NoButton::NotInTheCatalog => ButtonSays::Not(w::cat_no_button_not_listed(l)),
            NoButton::ListingIsOld => ButtonSays::Not(w::cat_no_button_old(l)),
            NoButton::NoComputerAnswers => ButtonSays::Not(w::cat_no_button_no_answer(l)),
            NoButton::NoComputer => ButtonSays::Not(w::cat_no_button_no_computer(l)),
            NoButton::NotFromThePhone => {
                ButtonSays::Not(w::cat_no_button_not_phone(l, app.device.into()))
            }
            NoButton::Unclear => ButtonSays::Not(w::cat_no_button_unclear(l)),
            NoButton::NotUnderstood => ButtonSays::Not(w::cat_no_button_not_understood(l)),
        },
    }
}

fn users(users: &Users, lang: Language) -> Option<UsersSays> {
    if users.fonsos.is_empty() && users.projects.is_empty() && users.computers.is_empty() {
        return None;
    }
    let (fonsos, projects) = (users.fonsos.len() as u64, users.projects.len() as u64);
    Some(UsersSays {
        title: used_by(
            (fonsos, projects),
            &users.computers,
            users.is_all,
            None,
            lang,
        ),
        fonsos: (users.fonsos.iter())
            .map(|one| names::own_or(one.name.as_deref(), || w::cat_a_fonso(lang)))
            .collect(),
        projects: (users.projects.iter())
            .map(|one| names::own_or(one.name.as_deref(), || w::cat_a_project(lang)))
            .collect(),
        computers: (users.computers.iter())
            .map(|one| personal(one, lang))
            .collect(),
        show_all: w::cat_show_all(lang, fonsos + projects + users.computers.len() as u64),
    })
}

fn remove(package: &Package, lang: Language) -> Sentence {
    let fonsos = &package.users.fonsos;
    match package.row.kind {
        Kind::Ability => w::cat_remove_ability(lang),
        Kind::Persona if !fonsos.is_empty() => {
            let names = fonsos.iter().map(|one| {
                (one.name.as_deref())
                    .and_then(|name| Filling::name(name, Of::Fonso, Some(one.id.as_str())))
                    .unwrap_or_else(|| w::cat_a_fonso_inside(lang).fill())
            });
            Filling::named_list(lang, names.collect(), 0).map_or_else(
                || w::cat_remove_on_computer(lang),
                |names| w::cat_remove_persona(lang, names),
            )
        }
        _ => w::cat_remove_on_computer(lang),
    }
}

// ---- A package on one computer ----

/// How a package stands on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerSays {
    /// The computer.
    pub name: Sentence,
    /// How the package stands there.
    pub state: Sentence,
    /// That this is from an earlier time.
    pub seen: Option<Sentence>,
    /// What is in the way.
    pub trouble: Option<Sentence>,
    /// The way to the review of a version that needs approval there.
    pub review: Option<Sentence>,
    /// Which version is chosen, when there's none to show.
    pub chosen: Option<Sentence>,
    /// Each version that is there.
    pub versions: Vec<VersionSays>,
    /// What the last look for updates didn't see. Each can name a registry or a publisher.
    pub check: Vec<(Sentence, Option<Line>)>,
}

/// One version on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionSays {
    /// Its number, or the commit of a skill from GitHub.
    pub version: Line,
    /// What this version is called, where that's something else than on the top of the page.
    pub title: Option<Line>,
    /// Who has published it.
    pub by: Option<By>,
    /// Whether it's the chosen one.
    pub selection: Sentence,
    /// How it stands.
    pub state: Sentence,
    /// The newer version, how it can come, and that it needs approval.
    pub update: Vec<Sentence>,
    /// That it has come by itself.
    pub came_by_itself: Option<Sentence>,
    /// That only other packages need it, and which.
    pub needed: Option<(Sentence, Vec<Line>)>,
    /// What this version of a memory pack is for, and what it says about itself.
    pub memory: Vec<Line>,
    /// Where a skill from GitHub comes from, and the checksum of what is there.
    pub github: Vec<Fact>,
    /// Who uses it.
    pub users: Option<UsersSays>,
}

/// How a package stands on one computer.
pub fn computer(one: &OnComputer, lang: Language) -> ComputerSays {
    let check = one.check.as_ref();
    let incomplete = check.filter(|check| !check.complete);
    let failed = check.into_iter().flat_map(|check| check.failed.iter());
    ComputerSays {
        name: computer_name(&one.computer, lang),
        state: state(&one.state, lang),
        seen: match one.seen {
            Seen::Earlier { .. } => Some(w::cat_earlier_results(lang)),
            Seen::Now | Seen::Never => None,
        },
        trouble: one.trouble.as_ref().map(|its| trouble(its, lang)),
        review: (one.approve.as_ref()).map(|_| w::cat_review_on(lang, called(&one.computer))),
        chosen: one.versions.is_empty().then(|| match &one.chosen {
            Chosen::Version { version } => w::cat_version_label(lang, names::version(version)),
            Chosen::Nothing => w::cat_not_selected(lang),
            Chosen::Unknown => w::cat_chosen_unknown(lang),
        }),
        versions: (one.versions.iter())
            .map(|version| version_says(version, &one.chosen, lang))
            .collect(),
        check: (incomplete.map(|_| (w::cat_check_incomplete(lang), None)))
            .into_iter()
            .chain(failed.map(|one| {
                let words = match one.why {
                    CheckTrouble::Unreachable => w::cat_check_unreachable(lang),
                    CheckTrouble::Invalid => w::cat_check_invalid(lang),
                    CheckTrouble::TooMany => w::cat_check_toomany(lang),
                    CheckTrouble::NoRegistry => w::cat_check_no_registry(lang),
                    CheckTrouble::Other => w::cat_check_other(lang),
                };
                (words, one.whom.as_deref().and_then(own))
            }))
            .collect(),
    }
}

/// How a package stands on a computer, in a few words.
pub fn state(state: &State, lang: Language) -> Sentence {
    match state {
        State::Ready { is_going: false } => w::cat_state_ready(lang),
        State::Ready { is_going: true } => w::beside(
            lang,
            w::cat_state_ready(lang).fill(),
            w::cat_removal_pending(lang).fill(),
        ),
        State::NeedsApproval => w::cat_state_needs_approval(lang),
        State::NotReady { waits_for } => {
            let modules = waits_for.iter().map(|its| (&*its.id, its.name.as_deref()));
            not_ready(names::services(lang, modules), lang)
        }
        State::NotAvailable => w::cat_state_not_available(lang),
        State::NotInstalled => w::cat_not_installed(lang),
        State::Unknown => w::cat_state_unknown(lang),
        State::Offline => w::cat_state_offline(lang),
    }
}

pub(crate) fn not_ready(waits_for: Option<Filling>, lang: Language) -> Sentence {
    let words = w::cat_state_not_ready(lang);
    match waits_for {
        Some(names) => {
            let waits = w::cat_waiting_for_services(lang, names);
            w::beside(lang, words.fill(), waits.fill())
        }
        None => words,
    }
}

fn trouble(blocker: &Blocker, lang: Language) -> Sentence {
    let module = blocker.module.as_ref();
    let service = module.and_then(|its| names::service(lang, &its.id, its.name.as_deref()));
    let package = (blocker.package.as_ref()).map(|its| which_package(its, lang));
    match (&blocker.what, service, package) {
        (Trouble::ServiceSilent, Some(name), None) => w::cat_trouble_silent(lang, name),
        (Trouble::ServiceSilent, Some(name), Some(package)) => {
            w::cat_trouble_silent_package(lang, package, name)
        }
        (Trouble::ServiceSilent, None, None) => w::cat_trouble_silent_unknown(lang),
        (Trouble::ServiceSilent, None, Some(package)) => {
            w::cat_trouble_silent_unknown_package(lang, package)
        }
        (Trouble::ServiceRefused, Some(name), None) => w::cat_trouble_refused(lang, name),
        (Trouble::ServiceRefused, Some(name), Some(package)) => {
            w::cat_trouble_refused_package(lang, package, name)
        }
        (Trouble::ServiceRefused, None, None) => w::cat_trouble_refused_unknown(lang),
        (Trouble::ServiceRefused, None, Some(package)) => {
            w::cat_trouble_refused_unknown_package(lang, package)
        }
        (Trouble::ServiceUnclear, Some(name), None) => w::cat_trouble_unclear(lang, name),
        (Trouble::ServiceUnclear, Some(name), Some(package)) => {
            w::cat_trouble_unclear_package(lang, package, name)
        }
        (Trouble::ServiceUnclear, None, None) => w::cat_trouble_unclear_unknown(lang),
        (Trouble::ServiceUnclear, None, Some(package)) => {
            w::cat_trouble_unclear_unknown_package(lang, package)
        }
        // These three are about the source, the publisher and the next try. With a package in them they would blame it.
        (Trouble::RegistrySilent, ..) => w::cat_trouble_registry(lang),
        (Trouble::PublisherNotApproved, ..) => w::cat_trouble_publisher(lang),
        (Trouble::ChosenAnew, ..) => w::cat_trouble_chosen(lang),
        (Trouble::Other(_), _, None) => w::cat_trouble_other(lang),
        (Trouble::Other(_), _, Some(package)) => w::cat_trouble_other_package(lang, package),
    }
}

/// A package inside of a sentence. Its publisher has written the title, so it stands between quotation marks and can't read as a
/// part of the sentence, and the scope stands beside it as in the rows. The exact name has its scope already.
fn which_package(one: &WhichPackage, lang: Language) -> Filling {
    let title = (one.title.text != one.name && own(&one.title.text).is_some())
        .then(|| w::quoted(lang, names::marked(lang, &one.title.text)).fill());
    let scope = (one.title.scope.as_deref()).filter(|_| title.is_some());
    let mut words = title.unwrap_or_else(|| names::exact(lang, &one.name));
    if let Some(version) = &one.version {
        words = install::pkg_package_of(lang, words, names::version(version)).fill();
    }
    match scope {
        Some(scope) => w::beside(lang, words, names::exact(lang, scope)).fill(),
        None => words,
    }
}

fn version_says(version: &OneVersion, chosen: &Chosen, lang: Language) -> VersionSays {
    let memory = version.memory.as_ref();
    let memory_role = memory.and_then(|its| its.role.as_deref());
    let memory_summary = memory.and_then(|its| its.summary.as_deref());
    VersionSays {
        version: names::own_or(Some(&version.version), || {
            w::cat_version_label(lang, names::version(""))
        }),
        title: version.title.as_ref().map(|its| title(its, lang)),
        by: (version.publisher.as_ref()).and_then(|one| by(one, lang)),
        selection: match (version.is_chosen, chosen) {
            (Some(true), _) => w::cat_selected(lang),
            (Some(false), Chosen::Version { version }) => {
                w::cat_selected_versions(lang, names::version(version))
            }
            (Some(false), _) => w::cat_not_selected(lang),
            (None, _) => w::cat_selection_unknown(lang),
        },
        state: state(&version.state, lang),
        update: update(&version.update, lang),
        came_by_itself: (version.came_by_itself.as_ref())
            .map(|its| w::cat_came_by_itself(lang, its.at)),
        needed: (version.is_wanted_itself == Some(false)).then(|| {
            let packages = version.needed_by.iter().flat_map(|its| its.iter());
            (
                w::cat_only_dependency(lang),
                packages.filter_map(|name| own(name)).collect(),
            )
        }),
        memory: (memory_role.map(|word| Line::Ours(role(word, lang))))
            .into_iter()
            .chain(memory_summary.and_then(own))
            .collect(),
        github: version
            .github
            .iter()
            .flat_map(|its| github(its, lang))
            .collect(),
        users: users(&version.users, lang),
    }
}

fn github(its: &GitHub, lang: Language) -> Vec<Fact> {
    let place = [Some(&its.repository), its.skill.as_ref()];
    let place = place.into_iter().flatten().filter_map(|text| own(text));
    let mut facts = vec![Fact::new(w::cat_repository(lang), place)];
    if let Some(digest) = its.digest.as_deref().and_then(own) {
        facts.push(Fact::new(w::cat_checksum(lang), [digest]));
    }
    facts
}

fn update(newer: &Newer, lang: Language) -> Vec<Sentence> {
    match newer {
        Newer::None => Vec::new(),
        Newer::Unknown => vec![w::cat_update_unknown(lang)],
        Newer::Available {
            version,
            how,
            needs_approval,
        } => {
            let how = match how {
                UpdateHow::ByItself => Some(w::cat_how_by_itself(lang)),
                UpdateHow::ByHand(why) => Some(reason(*why, lang)),
                UpdateHow::NotSaid => None,
            };
            std::iter::once(w::cat_update_version(lang, names::version(version)))
                .chain(how)
                .chain(needs_approval.then(|| w::cat_state_needs_approval(lang)))
                .collect()
        }
    }
}

/// Why an update doesn't come by itself.
fn reason(reason: Reason, lang: Language) -> Sentence {
    match reason {
        Reason::Major => w::cat_reason_major(lang),
        Reason::TooNew { at: Some(at) } => w::cat_reason_too_new(lang, Filling::time(at)),
        Reason::TooNew { at: None } | Reason::Other => w::cat_reason_person(lang),
        Reason::Publisher => w::cat_reason_publisher(lang),
        Reason::Access => w::cat_reason_access(lang),
        Reason::Choices => w::cat_reason_choices(lang),
        Reason::Connection => w::cat_reason_connection(lang),
        Reason::Removes => w::cat_reason_removes(lang),
        Reason::Tried => w::cat_reason_tried(lang),
        Reason::ReviewIncomplete => w::cat_reason_incomplete(lang),
    }
}
