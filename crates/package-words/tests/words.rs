//! Read the same pages in every language, replay the recorded answers through the rules, and hold the words to what the rules know.

mod cases;
mod promises;
mod recordings;

use std::{fmt::Write as _, fs, path::Path, sync::Arc};

use package_words::{
    App, By, CheckBy, Device, Fact, Language, Line, Prose, Sentence, catalog, install, project,
};
use phone_catalog as c;
use sentences::text;

const NOW: i64 = 1_800_000_000_000;

/// Every value of an enum, checked twice: the compiler refuses a list of patterns that leaves one out, and each pattern has to have a value.
macro_rules! every {
    ($values:expr; $($pattern:pat),+ $(,)?) => {{
        let values = $values;
        for one in &values {
            match one { $($pattern => {})+ }
        }
        $(assert!(values.iter().any(|one| matches!(one, $pattern)), "no {}", stringify!($pattern));)+
        values
    }};
}
pub(crate) use every;

fn app(language: Language, device: Device, check: CheckBy) -> App<'static> {
    App {
        language,
        device,
        check,
        computer: &|_| None,
        fonso: &|id| match id {
            "cedar" => Some("Cedar".into()),
            "river" => Some("River".into()),
            _ => None,
        },
        project: &|_| None,
        workspace: &|_| None,
        provider: &|_| None,
        saved: &|_| None,
    }
}

const COMPUTERS: [(&str, &str, Option<&str>); 4] = [
    ("a12f0000000000000000", "studio", Some("a12f")),
    ("b34c0000000000000000", "studio", Some("b34c")),
    ("c56d0000000000000000", "loft", None),
    ("d78e0000000000000000", "", None),
];

fn computer(at: usize) -> Arc<c::ComputerName> {
    let (key, name, mark) = COMPUTERS[at];
    Arc::new(c::ComputerName {
        key: c::ComputerKey::from(key),
        name: name.into(),
        mark: mark.map(Into::into),
    })
}

fn by_id(id: &str) -> Option<Arc<c::ComputerName>> {
    let at = COMPUTERS.iter().position(|(key, ..)| *key == id)?;
    Some(computer(at))
}

/// What a person reads, line after line.
struct Page {
    language: Language,
    text: String,
}

impl Page {
    fn new(language: Language) -> Self {
        Self {
            language,
            text: String::new(),
        }
    }
    fn case(&mut self, heading: &str) {
        writeln!(self.text, "\n{heading}").unwrap();
    }
    fn put(&mut self, line: &str) {
        writeln!(self.text, "  {line}").unwrap();
    }
    /// The app's words, in the language of the page and never empty.
    fn plain(&self, words: &Sentence) -> String {
        assert_eq!(self.language, words.language);
        let line = text(words);
        assert!(!line.trim().is_empty(), "empty after {}", self.text);
        assert!(!line.contains("  ") && line.trim() == line, "{line:?}");
        line
    }
    fn words(&mut self, words: &Sentence) {
        let line = self.plain(words);
        self.put(&line);
    }
    fn maybe(&mut self, words: Option<&Sentence>) {
        if let Some(words) = words {
            self.words(words);
        }
    }
    fn button(&mut self, words: Option<&Sentence>) {
        if let Some(words) = words {
            let line = format!("[ {} ]", self.plain(words));
            self.put(&line);
        }
    }
    fn said(&self, line: &Line) -> String {
        match line {
            Line::Ours(words) => self.plain(words),
            Line::Own(text) => format!("‹{text}›"),
            Line::Prose(prose) => format!("‹{}›", prose_text(prose)),
        }
    }
    fn line(&mut self, line: &Line) {
        let line = self.said(line);
        self.put(&line);
    }
    fn fact(&mut self, fact: &Fact) {
        let values: Vec<String> = fact.values.iter().map(|value| self.said(value)).collect();
        let line = format!("{}: {}", self.plain(&fact.label), values.join(" | "));
        self.put(&line);
    }
    fn by(&mut self, by: Option<&By>) {
        if let Some(by) = by {
            let seal = by.certified.as_ref().map(|words| self.plain(words));
            let seal = seal.map_or_else(String::new, |words| format!(" ✓ {words}"));
            let line = format!("{}{seal}", self.said(&by.name));
            self.put(&line);
        }
    }

    // ---- The Catalog ----

    fn list(&mut self, says: &catalog::PageSays) {
        self.words(&says.title);
        self.words(&says.search);
        if let Some(switch) = &says.switch {
            self.switch(switch);
        }
        self.maybe(says.empty.as_ref());
        for one in &says.public {
            self.words(one);
        }
        for one in &says.notes {
            self.words(&one.words);
        }
        self.button(says.try_again.as_ref());
    }
    fn switch(&mut self, says: &catalog::SwitchSays) {
        self.words(&says.title);
        self.maybe(says.status.as_ref());
        self.words(&says.scope);
        self.words(&says.access);
    }
    fn row(&mut self, says: &catalog::RowSays) {
        self.line(&says.title);
        self.by(says.by.as_ref());
        if let Some(summary) = &says.summary {
            self.line(summary);
        }
        self.words(&says.detail);
        self.maybe(says.update.as_ref());
    }
    fn package(&mut self, says: &catalog::PackageSays) {
        self.line(&says.title);
        self.line(&says.name);
        self.words(&says.kind);
        self.by(says.by.as_ref());
        self.maybe(says.version.as_ref());
        if let Some(summary) = &says.summary {
            self.line(summary);
        }
        self.maybe(says.outside.as_ref());
        for one in &says.public {
            self.words(one);
        }
        for fact in &says.facts {
            self.fact(fact);
        }
        if let Some(tools) = &says.tools {
            self.words(&tools.title);
            for fact in &tools.facts {
                self.fact(fact);
            }
            self.maybe(tools.note.as_ref());
        }
        match &says.button {
            catalog::ButtonSays::Review(words) => self.button(Some(words)),
            catalog::ButtonSays::Checking(words) | catalog::ButtonSays::Not(words) => {
                self.words(words);
            }
            catalog::ButtonSays::Nothing => {}
        }
        if !says.computers.is_empty() {
            self.words(&says.on_computers);
        }
        for one in &says.computers {
            self.on_computer(one);
        }
        if let Some(users) = &says.users {
            self.users(users);
        }
        if let Some((button, title)) = &says.turn_on {
            self.button(Some(button));
            self.words(title);
        }
        self.maybe(says.remove.as_ref());
    }
    fn users(&mut self, says: &catalog::UsersSays) {
        self.words(&says.title);
        for one in says.fonsos.iter().chain(&says.projects) {
            self.line(one);
        }
        for one in &says.computers {
            self.words(one);
        }
        self.button(Some(&says.show_all));
    }
    fn on_computer(&mut self, says: &catalog::ComputerSays) {
        let line = format!("{}: {}", self.plain(&says.name), self.plain(&says.state));
        self.put(&line);
        self.maybe(says.seen.as_ref());
        self.maybe(says.trouble.as_ref());
        self.maybe(says.chosen.as_ref());
        self.button(says.review.as_ref());
        for one in &says.versions {
            self.line(&one.version);
            if let Some(title) = &one.title {
                self.line(title);
            }
            self.by(one.by.as_ref());
            self.words(&one.selection);
            self.words(&one.state);
            for words in &one.update {
                self.words(words);
            }
            self.maybe(one.came_by_itself.as_ref());
            if let Some((words, packages)) = &one.needed {
                self.words(words);
                for package in packages {
                    self.line(package);
                }
            }
            for line in &one.memory {
                self.line(line);
            }
            for fact in &one.github {
                self.fact(fact);
            }
            if let Some(users) = &one.users {
                self.users(users);
            }
        }
        for (words, whom) in &says.check {
            self.words(words);
            if let Some(whom) = whom {
                self.line(whom);
            }
        }
    }

    // ---- Installing ----

    fn sheet(&mut self, says: &install::PageSays) {
        self.words(&says.title);
        self.line(&says.package);
        self.line(&says.name);
        for one in &says.state {
            self.words(one);
        }
        for one in &says.about {
            self.line(one);
        }
        for (computer, here) in &says.computers {
            let line = format!("{}: {}", self.plain(computer), self.plain(here));
            self.put(&line);
        }
        self.maybe(says.news.as_ref());
        if let Some(changed) = &says.changed {
            self.words(&changed.words);
            self.words(&changed.title);
            for (package, aspects) in &changed.packages {
                self.line(package);
                for one in aspects {
                    self.words(one);
                }
            }
        }
        for one in &says.access {
            self.words(&one.title);
            for right in &one.rights {
                self.right(right);
            }
            let line = format!("☐ {}", self.plain(&one.allow));
            self.put(&line);
        }
        for (list, id, words) in &says.only_here {
            let line = format!("‹{list} {id}› {}", self.plain(words));
            self.put(&line);
        }
        if let Some(ticks) = &says.ticks {
            self.maybe(ticks.words.title.as_ref());
            self.maybe(ticks.words.reason.as_ref());
            for one in &ticks.words.permissions {
                self.maybe(one.computers.as_ref());
                self.maybe(one.replaces.as_ref());
            }
            self.maybe(ticks.count.as_ref());
            for one in &ticks.too_many {
                self.words(one);
            }
        }
        if let Some(yes) = &says.yes {
            self.maybe(yes.scroll.as_ref());
            self.button(Some(&yes.button));
            self.maybe(yes.asks_once_more.as_ref());
            self.maybe(yes.why_not.as_ref());
        }
        self.maybe(says.end.as_ref());
        self.button(says.check_again.as_ref());
        self.button(Some(&says.close));
    }
    fn right(&mut self, right: &install::RightSays) {
        self.words(&right.words);
        for exact in &right.exact {
            self.put(&format!("  ‹{exact}›"));
        }
    }
    fn review(&mut self, says: &install::ReviewSays) {
        let tabs = says.tabs.clone().map(|tab| self.plain(&tab));
        self.put(&tabs.join(" / "));
        if let Some(summary) = &says.summary {
            self.line(summary);
        }
        for one in &says.notes {
            self.words(one);
        }
        if let Some(outside) = &says.outside {
            self.words(&outside.words);
            for one in &outside.packages {
                self.line(one);
            }
        }
        if let Some(checked) = &says.not_checked {
            self.words(&checked.title);
            for one in &checked.lines {
                self.words(one);
            }
        }
        for one in &says.flaws {
            self.words(one);
        }
        self.maybe(says.no_more_access.as_ref());
        for one in &says.packages {
            self.reviewed(one);
        }
        for one in &says.sections {
            self.line(&one.title);
            for package in &one.packages {
                self.words(package);
            }
            self.line(&Line::Prose(one.text.clone()));
        }
        if let Some(needs) = &says.sign_ins {
            self.words(&needs.title);
            for (line, packages) in &needs.rows {
                self.line(line);
                for one in packages {
                    self.words(one);
                }
            }
            self.words(&needs.note);
        }
        for list in &says.choices {
            self.line(&list.title);
            for one in &list.packages {
                self.words(one);
            }
            if let Some(note) = &list.note {
                self.line(note);
            }
            for option in &list.options {
                let mark = option.mark.as_ref().map(|mark| self.said(mark));
                let line = format!(
                    "☐ {} {}",
                    self.said(&option.title),
                    mark.unwrap_or_default()
                );
                self.put(line.trim_end());
            }
            self.words(&list.limit);
        }
        self.maybe(says.no_notes.as_ref());
        if let Some(used) = &says.used_by {
            self.used_by(used);
        }
    }
    fn used_by(&mut self, says: &install::UsedBySays) {
        self.words(&says.title);
        for (_, name) in &says.fonsos {
            self.line(name);
        }
        self.maybe(says.note.as_ref());
    }
    fn reviewed(&mut self, says: &install::PackageSays) {
        self.put("·");
        self.line(&says.title);
        self.line(&says.name);
        self.words(&says.kind);
        self.by(Some(&says.by));
        self.words(&says.version);
        self.words(&says.status);
        self.maybe(says.approval.as_ref());
        for one in &says.parents {
            self.words(one);
        }
        if let Some(summary) = &says.summary {
            self.line(summary);
        }
        for fact in says.skills.iter().chain(&says.checksum) {
            self.fact(fact);
        }
        if let Some(flow) = &says.flow {
            self.flow(flow);
        }
        if let Some(plugin) = &says.plugin {
            self.plugin(plugin);
        }
        if let Some((compare, cannot)) = &says.compare {
            self.button(Some(compare));
            self.maybe(cannot.as_ref());
        }
        if let Some(notes) = &says.notes {
            let line = format!("{} — {}", self.plain(&notes.title), self.plain(&notes.by));
            self.put(&line);
            for (version, changes) in &notes.versions {
                self.line(version);
                for one in changes {
                    self.line(&Line::Prose(one.clone()));
                }
            }
            self.maybe(notes.missing.as_ref());
        }
    }
    fn flow(&mut self, flow: &install::FlowSays) {
        for one in flow.purpose.iter().chain(&flow.warnings) {
            self.line(one);
        }
        self.fact(&flow.can_read);
        self.fact(&flow.can_change);
        for (name, value) in &flow.more {
            let line = format!("{}: {}", self.said(name), self.said(value));
            self.put(&line);
        }
        for one in &flow.changes {
            self.change(one);
        }
        for one in &flow.access {
            self.words(one);
        }
        for fact in flow.news.iter().chain(&flow.account) {
            self.fact(fact);
        }
        self.button(Some(&flow.details));
        self.button(Some(&flow.source));
    }
    fn change(&mut self, change: &install::ChangeSays) {
        let line = format!(
            "{} — {}",
            self.said(&change.title),
            self.plain(&change.mark)
        );
        self.put(&line);
        if let Some(name) = &change.name {
            self.line(name);
        }
        for fact in change.before.iter().chain(&change.after) {
            self.fact(fact);
        }
        for one in &change.also {
            self.words(one);
        }
    }
    fn plugin(&mut self, plugin: &install::PluginSays) {
        for one in &plugin.warnings {
            self.line(one);
        }
        if let Some(service) = &plugin.service {
            self.words(&service.title);
            self.line(&service.name);
            self.fact(&service.address);
            for fact in &service.tools {
                self.fact(fact);
            }
            self.maybe(service.tools_note.as_ref());
        }
        self.maybe(plugin.no_service.as_ref());
        if let Some(fact) = &plugin.sign_ins {
            self.fact(fact);
        }
        if let Some(scopes) = &plugin.scopes {
            self.words(&scopes.title);
            for row in &scopes.rows {
                let mark = row.mark.as_ref().map(|mark| self.plain(mark));
                let mark = mark.map_or_else(String::new, |mark| format!(" — {mark}"));
                let line = format!("{} {}{mark}", self.said(&row.title), self.said(&row.scope));
                self.put(&line);
            }
            self.words(&scopes.note);
        }
        if let Some((title, rows)) = &plugin.changes {
            self.words(title);
            for one in rows {
                self.change(one);
            }
        }
        self.maybe(plugin.keeps_access.as_ref());
    }
    fn text_page(&mut self, says: &install::TextSays) {
        self.words(&says.title);
        self.line(&says.package);
        self.maybe(says.state.as_ref());
        self.maybe(says.loaded.as_ref());
        self.button(says.try_again.as_ref());
        if let Some(language) = &says.language {
            self.line(language);
        }
        self.maybe(says.cut.as_ref());
        self.maybe(says.files_title.as_ref());
        for file in &says.files {
            let line = format!("{} — {}", self.said(&file.path), self.plain(&file.mark));
            self.put(&line);
            for fact in file.before.iter().chain(&file.after) {
                self.fact(fact);
            }
            self.maybe(file.no_lines.as_ref());
        }
        if let Some(used) = &says.used_by {
            self.used_by(used);
        }
    }

    // ---- A project ----

    fn project(&mut self, says: &project::PageSays) {
        self.line(&says.title);
        self.maybe(says.gone.as_ref());
        if says.gone.is_some() {
            return;
        }
        if let Some((words, button)) = &says.status {
            self.words(words);
            self.button(Some(button));
        }
        let line = format!(
            "{}: {}",
            self.plain(&says.kind.label),
            self.said(&says.kind.value)
        );
        self.put(&line);
        self.maybe(says.kind.note.as_ref());
        self.pack(&says.pack);
        self.button(Some(&says.change));
        self.maybe(says.only_there.as_ref());
        self.button(says.back.as_ref());
        for (title, note) in [&says.folders, &says.fonsos] {
            self.words(title);
            self.maybe(note.as_ref());
        }
    }
    fn pack(&mut self, says: &project::PackSays) {
        let line = format!("{}: {}", self.plain(&says.label), self.said(&says.value));
        self.put(&line);
        self.by(says.by.as_ref());
        for one in &says.notes {
            self.words(one);
        }
    }
    fn choices(&mut self, says: &project::ListSays) {
        self.words(&says.title);
        self.words(&says.note);
        for one in &says.choices {
            self.line(&one.title);
            if let Some(name) = &one.name {
                self.line(name);
            }
            self.by(one.by.as_ref());
            if let Some(summary) = &one.summary {
                self.line(summary);
            }
            for note in &one.notes {
                self.words(note);
            }
        }
        self.button(Some(&says.cancel));
    }
    fn change_sheet(&mut self, says: &project::SheetSays) {
        self.words(&says.title);
        if let Some(pack) = &says.pack {
            self.pack(pack);
        }
        if let Some(name) = &says.name {
            self.line(name);
        }
        for one in &says.meaning {
            self.words(one);
        }
        self.maybe(says.state.as_ref());
        self.button(says.yes.as_ref());
        self.button(says.check.as_ref());
        self.button(Some(&says.close));
    }
}

fn prose_text(prose: &Prose) -> String {
    let lines = prose.paragraphs.iter().map(|paragraph| {
        let parts = paragraph.parts.iter().map(|part| part.text());
        parts.collect::<String>()
    });
    lines.collect::<Vec<_>>().join(" ¶ ")
}

#[test]
fn references() {
    let mut different = Vec::new();
    for language in Language::ALL {
        let mut page = Page::new(language);
        cases::catalog(&mut page);
        cases::install(&mut page);
        cases::project(&mut page);
        if matches!(language, Language::English | Language::Turkish) {
            recordings::show(&mut page);
        }
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/words");
        let file = dir.join(format!("{}.txt", language.tag()));
        if std::env::var_os("UPDATE").is_some() {
            fs::write(&file, &page.text).unwrap();
        }
        if fs::read_to_string(&file).ok().as_deref() != Some(&page.text) {
            different.push(file);
        }
    }
    assert!(
        different.is_empty(),
        "review the words and update: {different:?}"
    );
}
