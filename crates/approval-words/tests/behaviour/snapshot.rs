use std::{borrow::Cow, fmt::Write as _};

use approval_words::{
    CardSays, CardWording, ComparisonWords, DestinationWords, Heading, MediaWords, SettingValue,
    Shown, SignedWords,
};
use phone_approval::{At, CardText, Change, Comparison, Fact, Mark, Page, Silence};
use phone_signed::{Destination, Facts, Permission, Wants};
use sentences::{Language, Sentence};

use super::{no_naked_quotes, text};

pub(super) fn write(source: &Page, shown: &Shown) -> String {
    write_in(source, shown, None)
}

pub(super) fn write_in(source: &Page, shown: &Shown, language: Option<Language>) -> String {
    let mut out = View(String::new(), shown.card.as_ref(), language);
    out.say("Who", &shown.head.title);
    out.maybe("Work", &shown.head.work);
    out.say("Place", &shown.head.place);
    out.maybe("Asked on", &shown.head.asked_on);
    out.maybe("Filed by", &shown.head.filed_by);
    out.heading("State", &shown.state);
    out.maybe("News", &shown.line);
    if let Some(settled) = &shown.settled {
        out.maybe("Ended", &settled.at);
        out.maybe("Lasting", &settled.always_allowed);
        if let phone_approval::State::Settled(state) = &source.state {
            for permission in &state.lasting {
                out.raw("Permission", &permission.text);
                for omitted in &permission.leaves_out {
                    out.raw("Left out", omitted);
                }
            }
        }
        out.maybe("Replacement", &settled.replaced);
        out.maybe("Open replacement", &settled.open_newer);
    }
    out.heading("Question", &shown.question);
    if let Some(media) = &shown.media {
        out.media(media);
    }
    if let Some(what) = &source.what {
        if shown.question.is_none() {
            if let Some(title) = &what.title {
                out.own("Card title", title);
            }
            if let Some(prompt) = &what.prompt {
                out.own("Card question", prompt);
            }
        }
        out.maybe("Over what isn’t named", &shown.left_out.heading);
        if let Some(command) = &shown.left_out.command {
            out.raw("Unnamed command", command);
        }
        for path in &shown.left_out.paths {
            out.raw("Unnamed path", path);
        }
        if let Some(pattern) = &shown.left_out.pattern {
            out.raw("Unnamed pattern", pattern);
        }
        for line in &shown.spends_for {
            out.say("For whom", &line.title);
        }
        if let Some(target) = &what.target {
            out.own("Target", &target.label);
        }
        if let Some(command) = &what.command {
            out.raw("Command", &command.text.text);
            out.raw("Folder", &command.folder.text);
            out.raw("Shell", &command.shell.text);
            out.maybe("Lookalikes", &shown.lookalikes);
            if let Some(note) = &command.note {
                out.own("Service's note", note);
            }
            out.maybe("Continues", &shown.details.keeps_running);
            if !command.reason.text.is_empty() {
                out.maybe("Whose reason", &shown.details.in_their_words);
                out.raw("Reason", &command.reason.text);
            }
        }
        for warning in &what.warnings {
            out.own("Oddity", warning);
        }
        out.compared(&shown.details.comparison, what.comparison.as_ref());
        out.capabilities(&shown.details.capabilities, &what.capabilities);
        for fact in &what.facts {
            out.pair(&fact.label, &fact.value);
        }
        if let Some(note) = &what.note {
            out.maybe("Whose note", &shown.details.in_their_words);
            out.raw("Note", &note.text);
        }
        for item in [&what.explanation, &what.changes, &what.preview]
            .into_iter()
            .flatten()
        {
            out.pair(&item.label, &item.text);
        }
        out.code_and_trial(
            &shown.details.source,
            what.source.as_ref(),
            &shown.details.trial,
            what.dry_run.as_ref(),
        );
        out.heading("Sign in", &shown.details.sign_in);
        if let (Some(words), Some(field)) = (&shown.field, &what.field) {
            out.own("Field", &field.label);
            out.say("In the field", &words.hint);
            out.say("Sealed", &words.sealed);
            out.maybe("Field note", &words.note);
        }
    }
    out.maybe("End", &shown.end);
    out.maybe("Continue", &shown.continue_until);
    out.maybe("Without an answer", &shown.silence);
    if let Silence::Words(custom) = &source.silence {
        out.own("Card without an answer", custom);
    }
    for (spec, wording) in source.sections.iter().zip(&shown.sections) {
        out.own("Section", &spec.section.label);
        out.say("Limit", &wording.limit);
        for ((item, row), words) in (spec.section.options.iter())
            .zip(&spec.rows)
            .zip(&wording.rows)
        {
            let mark = match (item.within.is_some(), row.mark) {
                (false, Mark::Off) => "[ ]",
                (false, Mark::Partly) => "[-]",
                (false, Mark::On | Mark::Through) => "[x]",
                (true, Mark::Off | Mark::Partly) => "    [ ]",
                (true, Mark::On) => "    [x]",
                (true, Mark::Through) => "    (x)",
            };
            out.own(mark, &item.title);
            if let Some(detail) = &item.detail {
                out.own("Its second line", detail);
            }
            out.maybe("Below it", &words.stays_out);
            out.maybe("Below it", &words.more);
            out.maybe("Below it", &words.no_longer_follows);
        }
        out.maybe("Missing", &wording.missing);
        out.maybe("Full", &wording.full);
    }
    if let Some(shown) = &shown.ticks {
        out.maybe("Ticks", &shown.title);
        out.maybe("Ticks", &shown.reason);
        if let Some(phone_approval::TicksAllow::These(permissions)) = &source.ticks_allow {
            for (record, words) in permissions.iter().zip(&shown.permissions) {
                for line in &record.lines {
                    out.raw("Permission", &line.text);
                    for omitted in &line.leaves_out {
                        out.raw("Left out", omitted);
                    }
                }
                out.maybe("Where", &words.computers);
                out.maybe("Replaces", &words.replaces);
            }
        }
    }
    if let Some(read) = &shown.to_read {
        out.say("Read first", &read.label);
        out.maybe("Reading", &read.status);
        for note in &read.notes {
            out.say("About the text", note);
        }
    }
    if let (Some(programs), Some(data)) = (&shown.programs, &source.programs) {
        out.say("Programs section", &programs.title);
        out.raw(&text(&programs.project), &data.project.text);
        for one in &data.programs {
            out.raw(&text(&programs.programs), &one.text);
        }
        if let Some(trees) = &data.worktrees {
            out.maybe("Worktrees", &programs.worktrees);
            for folder in &trees.folders {
                out.raw(if trees.is_ticked { "[x]" } else { "[ ]" }, &folder.text);
            }
        }
        out.maybe("Warning", &programs.note);
    }
    out.heading("Danger", &shown.danger);
    let mut group = shown.folder_choice.as_ref();
    for (option, wording) in source.options.iter().zip(&shown.options) {
        if wording.in_folder_choice {
            if let Some(group) = group.take() {
                out.folders(group);
            }
            if shown
                .folder_choice
                .as_ref()
                .is_some_and(|group| group.option == option.id)
            {
                out.maybe("Hint", &wording.hint);
            }
            continue;
        }
        if let Some(title) = &wording.title {
            out.say("Option", title);
        } else {
            out.own("Option", &option.label);
        }
        if let Some(detail) = &option.detail {
            out.own("Detail", detail);
        }
        if let Some(permission) = &wording.permission {
            if let Some(record) = option
                .signs
                .as_ref()
                .and_then(|signs| signs.choice.as_ref())
            {
                for line in &record.lines {
                    out.raw("Permission", &line.text);
                    for omitted in &line.leaves_out {
                        out.raw("Left out", omitted);
                    }
                }
            }
            out.maybe("Replaces", &permission.replaces);
            out.maybe("Where", &permission.computers);
        }
        out.maybe("Hint", &wording.hint);
        out.maybe("Unavailable", &wording.pale);
        out.maybe("Later", &wording.then_a_tap);
        out.maybe("Waits", &wording.waits);
    }
    if let Some(group) = group {
        out.folders(group);
    }
    out.maybe("Only decline", &shown.only_decline);
    if let Some(signed) = &shown.signed {
        out.signed(signed, source.signed.as_ref().unwrap());
    }
    if let Some(key) = &shown.key_note {
        out.head("About this device", &key.note);
        out.maybe("Computer's page", &key.open_computer);
    }
    out.maybe("Try again", &shown.try_again);
    out.maybe("Send again", &shown.send_again);
    out.maybe("Permissions", &shown.open_permissions);
    out.0
}

struct View<'a>(String, Option<&'a CardSays>, Option<Language>);

pub(super) fn card_text<'a>(card: Option<&CardSays>, source: &'a CardText) -> Cow<'a, str> {
    if let At::Card(path) = &source.at
        && let Some(CardWording::Ours(paragraphs)) = card.and_then(|card| card.get(path))
    {
        return Cow::Owned(
            paragraphs
                .iter()
                .map(|one| one.lines.iter().map(text).collect::<Vec<_>>().join("\n"))
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
    }
    Cow::Borrowed(&source.text)
}

impl View<'_> {
    fn folders(&mut self, group: &approval_words::FolderWords) {
        self.say("Folder choice", &group.title);
        for part in &group.parts {
            let role = if part.is_chosen {
                "Chosen folder"
            } else if part.option.is_some() {
                "Offered folder"
            } else {
                "Path part"
            };
            self.raw(role, &format!("{} ({})", part.name, part.folder));
        }
        self.say("What it covers", &group.covers);
        self.say("Option", &group.button);
    }

    fn own(&mut self, field: &str, value: &CardText) {
        self.raw(field, &card_text(self.1, value));
    }

    fn pair(&mut self, field: &CardText, value: &CardText) {
        self.own(&card_text(self.1, field), value);
    }

    fn raw(&mut self, field: &str, value: &str) {
        write!(self.0, "{field}:").unwrap();
        if !value.is_empty() {
            self.0.push(' ');
        }
        let body = value.trim_end_matches('\n');
        for (index, line) in body.split('\n').enumerate() {
            if index != 0 {
                self.0.push('\n');
            }
            let visible = line.trim_end_matches([' ', '\t', '\r']);
            self.0.push_str(visible);
            // Show trailing whitespace in card data without making it invisible in the snapshot diff.
            self.0
                .extend(line[visible.len()..].chars().map(|ch| match ch {
                    ' ' => '␣',
                    '\t' => '⇥',
                    '\r' => '␍',
                    other => other,
                }));
        }
        self.0.extend(value[body.len()..].chars().map(|_| '⏎'));
        self.0.push('\n');
    }

    fn say(&mut self, field: &str, sentence: &Sentence) {
        if let Some(language) = self.2 {
            assert_eq!(sentence.language, language, "{field}: {}", text(sentence));
        }
        no_naked_quotes(sentence);
        let said = text(sentence);
        assert!(
            !said.trim().is_empty(),
            "empty sentence {field}: {:?}",
            sentence.pieces
        );
        self.raw(field, &said);
    }

    fn maybe(&mut self, field: &str, sentence: &Option<Sentence>) {
        if let Some(sentence) = sentence {
            self.say(field, sentence);
        }
    }

    fn heading(&mut self, field: &str, heading: &Option<Heading>) {
        if let Some(heading) = heading {
            self.head(field, heading);
        }
    }

    fn head(&mut self, field: &str, heading: &Heading) {
        self.say(field, &heading.title);
        self.maybe("Explanation", &heading.line);
        self.maybe("Spoken", &heading.spoken);
        assert!(
            heading
                .spoken
                .as_ref()
                .is_none_or(|spoken| spoken != &heading.title)
        );
    }

    fn destination(&mut self, destination: &DestinationWords, input: &Destination) {
        self.say("Destination", &destination.title);
        match input {
            Destination::Key { rules, .. } => {
                for rule in rules {
                    self.raw("Address", &rule.text);
                }
            }
            Destination::Login { origins } => {
                for origin in origins {
                    self.raw("Address", origin);
                }
            }
            Destination::Sudo { users, .. } => {
                for user in users {
                    self.raw("Account", user);
                }
            }
        }
        self.maybe("Key placement", &destination.key_place);
    }

    fn value(&mut self, field: &str, value: &SettingValue) {
        match value {
            SettingValue::App(sentence) => self.say(field, sentence),
            SettingValue::Own(own) => self.raw(field, own),
        }
    }

    fn signed(&mut self, signed: &SignedWords, source: &phone_approval::Signed) {
        self.head("Signed question", &signed.question);
        if let Some(transfer) = &signed.transfer {
            self.say("Transfer", &transfer.title);
            for row in &transfer.rows {
                self.head("Transfer detail", row);
            }
        }
        self.maybe("Asker", &signed.asker_note);
        let facts = source.facts.as_deref();
        if let Some(Facts::SecretUse(data)) = facts {
            assert_eq!(signed.requests.len(), data.requests.len());
            for (index, (request, data)) in signed.requests.iter().zip(&data.requests).enumerate() {
                self.maybe("Unreadable", &request.unreadable);
                self.maybe("Switch", &request.switch);
                if let Some(switch) = source.things.get(index).filter(|one| one.id.is_some()) {
                    self.raw("Selected", if switch.is_on { "[x]" } else { "[ ]" });
                }
                if let Some(data) = &data.says {
                    match &data.wants {
                        Wants::Secret { name, goes_to, .. } => {
                            self.raw("Saved item", name);
                            self.destination(request.destination.as_ref().unwrap(), goes_to);
                        }
                        Wants::Program {
                            name,
                            path,
                            file,
                            argument_lines,
                            folder,
                            purpose,
                            expects,
                            ..
                        } => {
                            self.raw("Saved item", name);
                            self.raw("Program", path);
                            if let Some(file) = file {
                                self.raw("File", file);
                            }
                            for line in argument_lines {
                                self.raw("Argument", line);
                            }
                            self.raw("Folder", folder);
                            self.maybe("Undo", &request.undoable);
                            if let Some(why) = &request.why {
                                self.raw(&text(why), purpose);
                            }
                            if let Some(heading) = &request.expects {
                                self.raw(&text(heading), expects);
                            }
                        }
                        Wants::Sudo {
                            name,
                            command,
                            folder,
                            purpose,
                            expects,
                            ..
                        } => {
                            self.raw("Saved item", name);
                            self.raw("Command", command);
                            self.raw("Folder", folder);
                            self.maybe("Undo", &request.undoable);
                            if let Some(why) = &request.why {
                                self.raw(&text(why), purpose);
                            }
                            if let Some(heading) = &request.expects {
                                self.raw(&text(heading), expects);
                            }
                        }
                        Wants::Ssh {
                            user,
                            host,
                            port,
                            command,
                            folder,
                            fingerprint,
                            ..
                        } => {
                            self.raw("SSH", &format!("{user}@{host}:{port}"));
                            self.raw("Command", command);
                            self.raw("Folder", folder);
                            self.raw("Key fingerprint", fingerprint);
                        }
                    }
                }
                self.maybe("Signs in", &request.signs_in);
                self.maybe("Asked from", &request.asked_from);
            }
        }
        let permissions: Vec<&Permission> = match facts {
            Some(Facts::Permission(one)) => vec![one],
            Some(Facts::Permissions(many)) => many.iter().collect(),
            Some(Facts::Install(install)) => install
                .permissions
                .iter()
                .map(|one| &one.permission)
                .collect(),
            Some(
                Facts::SecretUse(_)
                | Facts::Settings(_)
                | Facts::VaultAccess(_)
                | Facts::RecoveryTransfer(_),
            )
            | None => Vec::new(),
        };
        assert_eq!(signed.permissions.len(), permissions.len());
        for (permission, input) in signed.permissions.iter().zip(permissions) {
            self.permission(permission, input);
        }
        if let Some(settings) = &signed.settings {
            self.settings(settings, &source.changes);
        }
        if let (Some(install), Some(Facts::Install(data))) = (&signed.install, facts) {
            self.say("Runs on", &install.runs_on);
            self.say("Version", &install.version);
            self.maybe("Allows", &install.allows);
            assert_eq!(install.requests.len(), data.requests.len());
            for (request, input) in install.requests.iter().zip(&data.requests) {
                self.say("Subject", &request.subject);
                self.destination(&request.destination, &input.goes_to);
                self.maybe("Methods", &request.methods);
                self.say("Lasts", &request.lasts);
            }
            self.maybe("Unsigned claims", &install.says_itself);
            if let Some(claims) = &source.says_itself {
                if let Some(title) = &claims.title {
                    self.raw("Title", &title.text);
                }
                for body in [&claims.explanation, &claims.changes, &claims.preview]
                    .into_iter()
                    .flatten()
                {
                    self.raw(&body.label.text, &body.text.text);
                }
                for warning in &claims.warnings {
                    self.raw("Oddity", &warning.text);
                }
                self.compared(&install.comparison, claims.comparison.as_ref());
                self.capabilities(&install.capabilities, &claims.capabilities);
                for fact in &claims.facts {
                    self.raw(&fact.label.text, &fact.value.text);
                }
                self.code_and_trial(
                    &install.source,
                    claims.source.as_ref(),
                    &install.trial,
                    claims.dry_run.as_ref(),
                );
            }
        }
        if let Some(vault) = &signed.vault {
            for grant in &vault.grants {
                self.say("Vault grant", grant);
            }
            self.maybe("Asked name", &vault.asked_name);
            self.say("Lasts", &vault.lasts);
        }
        self.maybe("Lengths", &signed.lengths_title);
        for length in &signed.lengths {
            self.maybe("Length", length);
        }
        self.maybe("Reach", &signed.reach);
        for who in &signed.covers {
            self.say("Covers", who);
        }
        self.heading("Lasting warning", &signed.lasts_long);
        self.maybe("Yes", &signed.yes);
        for no_yes in &signed.no_yes {
            self.say("No yes", no_yes);
        }
        self.maybe("Open settings", &signed.open_settings);
    }

    fn permission(&mut self, permission: &approval_words::SignedPermission, input: &Permission) {
        assert_eq!(permission.rows.len(), input.rows.len());
        for (row, input) in permission.rows.iter().zip(&input.rows) {
            self.say("Holder", &row.holder);
            self.say("Subject", &row.subject);
            self.maybe("Unnamed", &row.unnamed);
            let subject = &input.subject.name;
            if let Some(name) = &subject.name {
                self.raw("Name", name);
            }
            if subject.needs_id
                || subject.name.is_none()
                || input.subject.kind == phone_signed::SubjectKind::Package
            {
                self.raw("Exact subject", &subject.id);
            }
            if let (Some(resource), Some(input)) = (&row.resource, &input.resource) {
                self.raw(&text(resource), &input.label);
                if input.label != input.key {
                    self.raw("Exact resource", &input.key);
                }
            }
            assert_eq!(row.effects.len(), input.abilities.len());
            assert_eq!(row.abilities.len(), input.abilities.len());
            for ((effect, said), ability) in
                (row.effects.iter().zip(&row.abilities)).zip(&input.abilities)
            {
                // Without words the page shows the name that is signed, in English.
                match said {
                    Some(said) => self.say(&text(effect), said),
                    None => self.raw(&text(effect), &ability.label),
                }
            }
            self.maybe("Methods", &row.methods);
            if let (Some(destination), Some(input)) = (&row.destination, &input.subject.destination)
            {
                self.destination(destination, input);
            }
            self.maybe("Signs in", &row.signs_in);
        }
        self.maybe("Computers", &permission.computers);
        self.maybe("Lasts", &permission.lasts);
        self.maybe("Replaces", &permission.replaces);
    }

    fn media(&mut self, media: &MediaWords) {
        self.say("Kind", &media.kind);
        for one in [
            Some(&media.model),
            Some(&media.cost),
            media.project.as_ref(),
        ]
        .into_iter()
        .flatten()
        .chain([&media.asked_by])
        {
            no_naked_quotes(&one.label);
            self.say(&text(&one.label), &one.value);
        }
        self.maybe("Crossed", &media.crossed_title);
        for row in &media.crossed {
            self.say("Row", &row.title);
            self.say("Amounts", &row.amounts);
        }
        self.maybe("Above the buttons", &media.may_cost_more);
        self.maybe("Below the buttons", &media.only_this_one);
    }

    fn compared(&mut self, words: &Option<ComparisonWords>, source: Option<&Comparison>) {
        let (Some(words), Some(source)) = (words, source) else {
            assert!(words.is_none() && source.is_none());
            return;
        };
        self.say("Comparison", &words.title);
        if let Some(note) = &source.note {
            self.own("Author's note", note);
        }
        assert_eq!(words.rows.len(), source.rows.len());
        for (row, said) in source.rows.iter().zip(&words.rows) {
            self.own("Difference", &row.label);
            self.maybe("Change", said);
            let texts: Vec<_> = match &row.change {
                Change::Changed { before, after } => before.iter().chain([after]).collect(),
                Change::Added(one) | Change::Removed(one) => vec![one],
                Change::Other(texts) => texts.iter().collect(),
            };
            for one in texts {
                self.own("Text", one);
            }
        }
        self.say("Rest", &words.rest);
    }

    fn capabilities(&mut self, title: &Option<Sentence>, facts: &[Fact]) {
        assert_eq!(title.is_some(), !facts.is_empty());
        self.maybe("Capabilities", title);
        for fact in facts {
            self.pair(&fact.label, &fact.value);
        }
    }

    fn code_and_trial(
        &mut self,
        code_label: &Option<Sentence>,
        code: Option<&phone_approval::Source>,
        trial_label: &Option<Sentence>,
        trial: Option<&phone_approval::DryRun>,
    ) {
        if let (Some(label), Some(code)) = (code_label, code) {
            self.raw(&text(label), &code.text.text);
        }
        if let (Some(label), Some(trial)) = (trial_label, trial) {
            self.own(&text(label), &trial.summary);
            for effect in &trial.would {
                self.own("Would", effect);
            }
            for problem in &trial.problems {
                self.own("Problem", problem);
            }
        }
    }

    fn settings(
        &mut self,
        settings: &approval_words::SettingsWords,
        rows: &[phone_approval::ChangeRow],
    ) {
        for (one, source) in settings.changes.iter().zip(rows) {
            self.maybe("Module", &one.module);
            if let Some(raw) = &source.words {
                let line = |parts: &[phone_approval::Part]| {
                    parts
                        .iter()
                        .map(phone_approval::Part::text)
                        .collect::<String>()
                };
                self.raw("Module", &line(&raw.module));
                for (label, own, raw) in [
                    ("Setting", &one.title, &raw.title),
                    ("From", &one.from, &raw.from),
                    ("To", &one.to, &raw.to),
                ] {
                    match own {
                        Some(own) => self.say(label, own),
                        None => self.raw(label, &line(raw)),
                    }
                }
            }
            if let Some((before, after)) = &one.values {
                self.value("Old exact", before);
                self.value("New exact", after);
            }
            if let Some((old, new)) = &one.sources {
                self.say("Old source", old);
                self.say("New source", new);
            }
            self.maybe("Applies", &one.applies);
            self.maybe("Warning", &one.loosens);
            if let Some(by) = &one.changed_by {
                for author in &by.authors {
                    self.say("Changed", &author.line);
                    self.maybe("Written", &author.wrote);
                }
                self.maybe("Others", &by.others);
            }
        }
        self.maybe("Details", &settings.exact);
        if let Some((title, level)) = &settings.safety {
            self.say("Safety", title);
            self.say("Level", level);
        }
        self.maybe("Replaces", &settings.replaces);
        for policy in &settings.policies {
            self.say("Policy", &policy.title);
            self.maybe("Note", &policy.note);
            for entry in &policy.entries {
                self.maybe("Entry", &entry.title);
                if let Some(before) = &entry.before {
                    self.value("Before", before);
                }
                if let Some(after) = &entry.after {
                    self.value("After", after);
                }
            }
            if let Some((old, new)) = &policy.programs {
                self.value("Old program", old);
                self.value("New program", new);
            }
        }
        self.maybe("Programs", &settings.programs_title);
        for one in &settings.starts {
            self.say("Module", &one.title);
            self.maybe("Start", &one.note);
            for (old, new) in &one.programs {
                for part in old {
                    self.value("Old program", part);
                }
                for part in new {
                    self.value("New program", part);
                }
            }
        }
        self.maybe("Files", &settings.files_title);
        for (file, scope) in &settings.files {
            self.say("File", file);
            self.say("Scope", scope);
        }
        self.maybe("Projects", &settings.projects_title);
        self.maybe("If not", &settings.no_note);
        self.maybe("Effects", &settings.effects_title);
        for effect in &settings.effects {
            self.say("Effect", effect);
        }
        for (title, effects) in &settings.modules {
            self.say("Module", title);
            for effect in effects {
                self.say("Effect", effect);
            }
        }
        for one in &settings.rollback {
            self.say("Rollback", &one.title);
            self.value("Approved then", &one.approved_then);
            self.value("On disk", &one.on_disk_now);
        }
        self.maybe("Not shown", &settings.not_shown);
    }
}
