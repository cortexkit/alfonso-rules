//! From a message as it's written to the steps that the table has, with everything that a list of values allows.

use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast::{
    Expression, InlineExpression, Message, Pattern, PatternElement, Variant, VariantKey,
};
use sentences::{Kind, Language, Of, Plural, Wanted, layout};

use crate::{Phrase, Problem, choices::Choices, files::File, marks, terms::Terms};

/// A message, checked.
#[derive(Default)]
pub(crate) struct Compiled {
    pub(crate) says: Vec<Node>,
    pub(crate) short: Option<Vec<Node>>,
    pub(crate) help: Option<Vec<Node>>,
    /// Only a text for a window of the system has it.
    pub(crate) alone: Option<Vec<Node>>,
    /// Only the name of something, such as a setting, has it. A translation without it is still whole.
    pub(crate) description: Option<Vec<Node>>,
    /// Only English has it, because a command is the same in every language.
    pub(crate) command: Option<String>,
    /// The address of a web page, which only English has, too.
    pub(crate) link: Option<String>,
    /// Which values it uses, each with the place where it's first written.
    pub(crate) uses: BTreeMap<usize, &'static str>,
}

/// A step of a pattern.
pub(crate) enum Node {
    Words(String),
    /// A value, and the form of a time.
    Value(usize, u32),
    Choices(usize, Vec<String>),
    Choose(usize, Vec<(Branch, Vec<Node>)>),
}

/// When a branch is taken.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Branch {
    Exact(u32),
    Plural(&'static str),
    Word(String),
    Missing,
    Unnamed,
    Here,
    Other,
}

impl Compiled {
    pub(crate) fn words(words: String) -> Self {
        Self {
            says: vec![Node::Words(words)],
            ..Self::default()
        }
    }

    pub(crate) fn has_all_parts_of(&self, english: &Self) -> bool {
        !self.says.is_empty()
            && self.short.is_some() == english.short.is_some()
            && self.help.is_some() == english.help.is_some()
            && self.alone.is_some() == english.alone.is_some()
    }
}

pub(crate) fn compile(
    file: &File,
    message: &Message<&'static str>,
    values: &[Wanted<String>],
    terms: &Terms,
    problems: &mut Vec<Problem>,
    phrase: Option<&Phrase>,
    choices: Option<&Choices>,
) -> Compiled {
    let mut writer = Writer {
        file,
        values,
        terms,
        problems,
        uses: BTreeMap::new(),
        phrase: phrase.is_some(),
        choices,
    };
    let mut compiled = Compiled::default();
    match &message.value {
        Some(value) => compiled.says = writer.pattern(value, message.id.name, &States::new(), 0),
        None => writer.report(
            message.id.name,
            "there is no sentence, only what belongs to one",
        ),
    }
    let mut seen = BTreeSet::new();
    for attribute in &message.attributes {
        let name = attribute.id.name;
        if phrase.is_some() && matches!(name, "help" | "command" | "link") {
            writer.report(name, format!("a phrase has no `.{name}`"));
            continue;
        }
        if name == "alone" && !phrase.is_some_and(Phrase::is_system_reason) {
            writer.report(
                name,
                "only a phrase with `as: \"system_reason\"` has `.alone`",
            );
            continue;
        }
        if !seen.insert(name) {
            writer.report(name, format!("`.{name}` is there twice"));
            continue;
        }
        if name == "command" {
            compiled.command = writer.command(&attribute.value, name);
            continue;
        }
        if name == "link" {
            compiled.link = writer.link(&attribute.value, name);
            continue;
        }
        let nodes = writer.pattern(&attribute.value, name, &States::new(), 0);
        match name {
            "short" => compiled.short = Some(nodes),
            "help" => compiled.help = Some(nodes),
            "alone" => compiled.alone = Some(nodes),
            "description" => compiled.description = Some(nodes),
            _ => writer.report(
                name,
                format!(
                    "a sentence has `.short`, `.help`, `.command` and `.link`, and no `.{name}`"
                ),
            ),
        }
    }
    if compiled.command.is_some() && compiled.help.is_none() {
        writer.report(
            message.id.name,
            "a command needs a `.help` that says what it does",
        );
    }
    if compiled.link.is_some() && compiled.help.is_none() {
        writer.report(
            message.id.name,
            "a link needs a `.help` that says what the page is good for",
        );
    }
    compiled.uses = writer.uses;
    compiled
}

/// What the branches around a place say about the values.
type States = BTreeMap<usize, State>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// It's there, and has something to show.
    Shown,
    /// It isn't there, or has no name to show.
    Hidden,
    /// The word of a choice says that it's there. A phrase that comes without it all the same isn't said at all.
    Named,
}

struct Writer<'a> {
    file: &'a File,
    values: &'a [Wanted<String>],
    terms: &'a Terms,
    problems: &'a mut Vec<Problem>,
    uses: BTreeMap<usize, &'static str>,
    phrase: bool,
    choices: Option<&'a Choices>,
}

impl Writer<'_> {
    fn report(&mut self, at: &str, says: impl Into<String>) {
        self.problems.push(Problem {
            at: self.file.place(at),
            says: says.into(),
        });
    }

    /// A command is copied as it stands here, so it has only characters that a terminal takes as they are.
    fn command(&mut self, pattern: &Pattern<&'static str>, at: &'static str) -> Option<String> {
        let is_command = |text: &str| text.bytes().all(|byte| matches!(byte, b' '..=b'~'));
        self.only_in_english(
            pattern,
            at,
            is_command,
            "a command is the same in every language, so it stands only in en.ftl",
            "a command is one line without values, in the plain characters of a terminal",
        )
    }

    /// An app opens the page as it's written here, so nothing in the address may look like something else.
    fn link(&mut self, pattern: &Pattern<&'static str>, at: &'static str) -> Option<String> {
        self.only_in_english(
            pattern,
            at,
            is_link,
            "a link is the same in every language, so it stands only in en.ftl",
            "a link is a whole address without values, in plain characters, such as `https://cortexkit.io/support`",
        )
    }

    /// Something that isn't translated and has no values.
    fn only_in_english(
        &mut self,
        pattern: &Pattern<&'static str>,
        at: &'static str,
        is_right: impl Fn(&str) -> bool,
        in_a_translation: &str,
        otherwise: &str,
    ) -> Option<String> {
        if self.file.language != Language::English {
            self.report(at, in_a_translation);
            return None;
        }
        match pattern.elements.as_slice() {
            [PatternElement::TextElement { value }] if is_right(value) => Some((*value).to_owned()),
            _ => {
                self.report(at, otherwise);
                None
            }
        }
    }

    /// `at` is where the pattern belongs, for a message about something that has no place of its own.
    fn pattern(
        &mut self,
        pattern: &Pattern<&'static str>,
        at: &'static str,
        states: &States,
        depth: usize,
    ) -> Vec<Node> {
        if depth > layout::DEEPEST {
            self.report(at, "too many choices inside of one another");
            return Vec::new();
        }
        let mut nodes: Vec<Node> = Vec::new();
        let mut line = at;
        for element in &pattern.elements {
            let node = match element {
                PatternElement::TextElement { value } => {
                    line = value;
                    Some(Node::Words((*value).to_owned()))
                }
                PatternElement::Placeable { expression } => match expression {
                    Expression::Inline(expression) => self.inline(expression, line, states),
                    Expression::Select { selector, variants } => {
                        self.select(selector, variants, line, states, depth)
                    }
                },
            };
            match (node, nodes.last_mut()) {
                (Some(Node::Words(words)), Some(Node::Words(before))) => before.push_str(&words),
                (Some(node), _) => nodes.push(node),
                // Something was wrong here and is reported. The marks and spaces around it are looked at as if it were there.
                (None, _) => nodes.push(Node::Choose(0, Vec::new())),
            }
        }
        for says in marks::check(self.file.language, &nodes, self.values) {
            self.report(line, says);
        }
        nodes
    }

    fn inline(
        &mut self,
        expression: &InlineExpression<&'static str>,
        line: &'static str,
        states: &States,
    ) -> Option<Node> {
        match expression {
            InlineExpression::TermReference {
                id,
                attribute: None,
                arguments,
            } => {
                let named = match arguments {
                    Some(arguments) if !arguments.positional.is_empty() => {
                        self.report(
                            id.name,
                            "a form of a term is written as `case: \"genitive\"`",
                        );
                        return None;
                    }
                    Some(arguments) => arguments.named.as_slice(),
                    None => &[],
                };
                match self.terms.text(self.file.language, id.name, named) {
                    Ok(words) => Some(Node::Words(words)),
                    Err(says) => {
                        self.report(id.name, says);
                        None
                    }
                }
            }
            InlineExpression::VariableReference { .. }
            | InlineExpression::FunctionReference { .. } => {
                if let InlineExpression::FunctionReference { id, arguments } = expression
                    && id.name == "WORDS"
                {
                    let (
                        [
                            InlineExpression::VariableReference { id: value },
                            InlineExpression::TermReference {
                                id: term,
                                attribute: None,
                                arguments: None,
                            },
                        ],
                        [],
                    ) = (arguments.positional.as_slice(), arguments.named.as_slice())
                    else {
                        self.report(id.name, "`WORDS` takes a set and a term, as in `WORDS($permissions, -permission)`");
                        return None;
                    };
                    let (which, name, _) = self.value(
                        &InlineExpression::VariableReference { id: value.clone() },
                        line,
                    )?;
                    let wanted = self.values.get(which)?;
                    let (options, is_one_word) = match &wanted.kind {
                        Kind::Choices(options) => (options, false),
                        Kind::Choice(options) if self.shared(name) => (options, true),
                        _ => {
                            self.report(name, format!("`WORDS` needs a set of words or a shared choice, and `${name}` isn’t one"));
                            return None;
                        }
                    };
                    if states.get(&which) == Some(&State::Hidden)
                        || wanted.is_optional && !states.contains_key(&which)
                    {
                        self.report(
                            name,
                            format!("`${name}` may only be shown where it is present"),
                        );
                        return None;
                    }
                    return match self.terms.words(self.file.language, term.name, options) {
                        Ok(texts) if is_one_word => Some(Node::Choose(
                            which,
                            options
                                .iter()
                                .cloned()
                                .zip(texts)
                                .map(|(word, text)| (Branch::Word(word), vec![Node::Words(text)]))
                                .collect(),
                        )),
                        Ok(options) => Some(Node::Choices(which, options)),
                        Err(says) => {
                            self.report(term.name, says);
                            None
                        }
                    };
                }
                let (which, name, form) = self.value(expression, line)?;
                match (self.values.get(which)?, states.get(&which)) {
                    (_, Some(State::Hidden)) => {
                        self.report(name, format!("in this branch there is no `${name}`"));
                    }
                    (value, None) if value.is_optional => self.report(
                        name,
                        format!("`${name}` can be missing, so it stands only in a choice with `[missing]`"),
                    ),
                    (value, None) if value.kind == Kind::Place => self.report(
                        name,
                        format!("`${name}` can be this computer, so it stands only in a choice with `[here]`"),
                    ),
                    (value, _) if matches!(value.kind, Kind::Choice(_)) => self.report(
                        name,
                        format!("`${name}` is a word for programs: a sentence chooses by it and doesn’t show it"),
                    ),
                    (value, _) if matches!(value.kind, Kind::Choices(_)) => self.report(
                        name, format!("`${name}` is a set of words; show it with `WORDS` and a term"),
                    ),
                    _ => {}
                }
                Some(Node::Value(which, form))
            }
            InlineExpression::MessageReference { id, .. } => {
                self.report(
                    id.name,
                    format!(
                        "`{}` is another sentence, and a sentence isn’t put together from others",
                        id.name
                    ),
                );
                None
            }
            _ => {
                self.report(
                    line,
                    "between `{` and `}` stands a value, a term or a choice, and nothing else",
                );
                None
            }
        }
    }

    /// A value, by itself or in one of the functions: its number, its name, and the form of a time.
    fn value(
        &mut self,
        expression: &InlineExpression<&'static str>,
        line: &'static str,
    ) -> Option<(usize, &'static str, u32)> {
        let (name, function) = match expression {
            InlineExpression::VariableReference { id } => (id.name, None),
            InlineExpression::FunctionReference { id, arguments } => {
                match (arguments.positional.as_slice(), arguments.named.as_slice()) {
                    ([InlineExpression::VariableReference { id: value }], []) => {
                        (value.name, Some(id.name))
                    }
                    _ => {
                        self.report(
                            id.name,
                            format!("`{}` takes one value and nothing else", id.name),
                        );
                        return None;
                    }
                }
            }
            _ => {
                self.report(line, "a choice is made by a value, such as `{ $count -> …`");
                return None;
            }
        };
        let Some(which) = self.values.iter().position(|value| value.name == name) else {
            self.report(name, format!("there is no value `${name}`"));
            return None;
        };
        self.uses.entry(which).or_insert(name);
        let kind = self.values.get(which).map(|value| &value.kind);
        let form = match (function, kind) {
            (None, Some(Kind::Countdown)) => {
                self.report(
                    name,
                    format!("`${name}` is a countdown; write `COUNTDOWN(${name})`"),
                );
                return None;
            }
            (None, _) | (Some("NUMBER"), Some(Kind::Count)) => 0,
            (Some("DAY"), Some(Kind::Time)) => 1,
            (Some("LEFT"), Some(Kind::Time)) => 2,
            (Some("COUNTDOWN"), Some(Kind::Countdown)) => 3,
            (Some(function @ ("NUMBER" | "DAY" | "LEFT" | "COUNTDOWN")), _) => {
                let wanted = match function {
                    "NUMBER" => "a number",
                    "COUNTDOWN" => "a countdown",
                    _ => "a time",
                };
                self.report(
                    name,
                    format!("`{function}` needs {wanted}, and `${name}` isn’t one"),
                );
                0
            }
            (Some(function), _) => {
                self.report(
                    function,
                    format!("there is no function `{function}`, only `NUMBER`, `DAY`, `LEFT` and `COUNTDOWN`"),
                );
                0
            }
        };
        Some((which, name, form))
    }

    fn select(
        &mut self,
        selector: &InlineExpression<&'static str>,
        variants: &[Variant<&'static str>],
        line: &'static str,
        states: &States,
        depth: usize,
    ) -> Option<Node> {
        let (which, name, form) = self.value(selector, line)?;
        if form == 3 {
            self.report(
                name,
                "a sentence shows a countdown, it doesn’t choose by it",
            );
            return None;
        }
        let value = self.values.get(which)?.clone();
        let closed_choice = match &value.kind {
            Kind::Choice(options) if self.phrase => Some(options),
            Kind::Choice(options)
                if self.shared(name)
                    && !variants.iter().any(|variant| {
                        matches!(variant.key, VariantKey::Identifier { name: "other" })
                            && variant.default
                    }) =>
            {
                Some(options)
            }
            _ => None,
        };
        let can_be_missing =
            value.is_optional && matches!(states.get(&which), None | Some(State::Named));
        let mut branches: Vec<(Branch, Vec<Node>)> = Vec::new();
        for variant in variants {
            let (VariantKey::Identifier { name: key } | VariantKey::NumberLiteral { value: key }) =
                variant.key;
            let branch = match self.branch(&value, can_be_missing, &variant.key) {
                Ok(branch) => branch,
                Err(says) => {
                    self.report(key, says);
                    continue;
                }
            };
            if closed_choice.is_some() {
                if variant.default && !matches!(branch, Branch::Word(_)) {
                    self.report(
                        key,
                        if self.phrase {
                            "a phrase ends a choice with `*` on one of its listed words"
                        } else {
                            "put `*` on a word of the choice or `*[other]`"
                        },
                    );
                }
            } else if variant.default != (branch == Branch::Other) {
                self.report(
                    key,
                    "a choice ends with `*[other]`, for everything that no other branch took",
                );
            }
            if branches.iter().any(|(before, _)| *before == branch) {
                self.report(key, format!("`[{key}]` is there twice"));
            }
            let mut states = states.clone();
            let is_hidden = matches!(branch, Branch::Missing | Branch::Here);
            states.insert(
                which,
                if is_hidden {
                    State::Hidden
                } else {
                    State::Shown
                },
            );
            // "[address] … { $address }": a list has a word and a value of one name when the value is there with this word.
            if self.phrase
                && let Branch::Word(word) = &branch
                && let Some(named) =
                    (self.values.iter()).position(|value| value.is_optional && value.name == *word)
            {
                states.entry(named).or_insert(State::Named);
            }
            let nodes = self.pattern(&variant.value, key, &states, depth + 1);
            branches.push((branch, nodes));
        }
        if let Some(options) = closed_choice {
            for option in options {
                if !branches
                    .iter()
                    .any(|(branch, _)| matches!(branch, Branch::Word(word) if word == option))
                {
                    let option = key_of(option);
                    self.report(
                        name,
                        if self.phrase { format!("the phrase’s choice `${name}` needs a form for `[{option}]`") } else { format!("the shared choice `${name}` needs a form for `[{option}]` or `*[other]`") },
                    );
                }
            }
        }
        if can_be_missing
            && !branches
                .iter()
                .any(|(branch, _)| *branch == Branch::Missing)
        {
            self.report(
                name,
                format!("`${name}` can be missing, so this choice needs `[missing]`"),
            );
        }
        let is_place = value.kind == Kind::Place;
        if is_place && !branches.iter().any(|(branch, _)| *branch == Branch::Here) {
            self.report(
                name,
                format!("this choice needs `[here]`, for when `${name}` is this computer"),
            );
        }
        // "Update it on a computer" can be any computer, and in most languages these words don't even fit where a name stands: German
        // says "auf studio" and "auf einem Computer". So a sentence says it in its own way.
        if (is_place || value.kind == Kind::Thing(Of::Computer))
            && !branches
                .iter()
                .any(|(branch, _)| *branch == Branch::Unnamed)
        {
            self.report(
                name,
                format!(
                    "this choice needs `[unnamed]`, for when `${name}` is a computer without a name"
                ),
            );
        }
        // An exact number wins over a plural word, and `other` comes last.
        branches.sort_by(|(one, _), (two, _)| one.cmp(two));
        Some(Node::Choose(which, branches))
    }

    fn shared(&self, name: &str) -> bool {
        self.choices
            .is_some_and(|choices| choices.contains_key(name))
    }

    fn branch(
        &self,
        value: &Wanted<String>,
        can_be_missing: bool,
        key: &VariantKey<&'static str>,
    ) -> Result<Branch, String> {
        let name = match *key {
            VariantKey::NumberLiteral { value: number } => {
                return match (&value.kind, number.parse()) {
                    (Kind::Count | Kind::Names | Kind::Choices(_), Ok(number)) => {
                        Ok(Branch::Exact(number))
                    }
                    (Kind::Count | Kind::Names | Kind::Choices(_), Err(_)) => Err(format!(
                        "`[{number}]` isn’t a whole number below 4294967296"
                    )),
                    _ => Err(format!("`${}` isn’t a number", value.name)),
                };
            }
            VariantKey::Identifier { name } => name,
        };
        let can_be_unnamed = match &value.kind {
            Kind::Thing(of) => of.can_be_unnamed(),
            Kind::Any | Kind::Place => true,
            _ => false,
        };
        match (name, &value.kind) {
            // Before `missing` and `other`, because a list may have these words for something else.
            (name, Kind::Choice(options))
                if (self.phrase || name != "other")
                    && options.iter().any(|one| one == name || key_of(one) == name) =>
            {
                // A word that is spelled like the key itself comes first. Then the other one has no form, and the build says so.
                let word = (options.iter().find(|one| *one == name))
                    .or_else(|| options.iter().find(|one| key_of(one) == name));
                Ok(Branch::Word(word.map_or(name, String::as_str).to_owned()))
            }
            ("other", Kind::Choice(_)) if self.phrase => {
                Err(format!("`${}` has no word `other`", value.name))
            }
            ("other", _) => Ok(Branch::Other),
            ("missing", _) if can_be_missing => Ok(Branch::Missing),
            ("missing", _) => Err(format!("`${}` is always there", value.name)),
            ("here", Kind::Place) => Ok(Branch::Here),
            ("unnamed", _) if can_be_unnamed => Ok(Branch::Unnamed),
            (_, Kind::Count | Kind::Names | Kind::Choices(_)) => {
                let own = self.file.language.plurals();
                let own: Vec<&str> = own.iter().map(|plural: &Plural| plural.word()).collect();
                match own.iter().find(|word| **word == name) {
                    Some(word) => Ok(Branch::Plural(word)),
                    None => Err(format!(
                        "`{name}` isn’t a plural word of this language; it has {}",
                        own.join(", ")
                    )),
                }
            }
            (_, Kind::Choice(options)) => Err(format!(
                "`${}` has no word `{name}`; it has {}",
                value.name,
                (options.iter().map(|one| key_of(one)).collect::<Vec<_>>()).join(", ")
            )),
            _ => Err(format!("`${}` has no `[{name}]`", value.name)),
        }
    }
}

/// How the form for a word of a list is called in a file of sentences. A service can send `events.edit`, but Fluent allows no dot in the name
/// of a form, so the file writes `[events_edit]`.
fn key_of(option: &str) -> String {
    option.replace('.', "_")
}

/// Whether it's an address with `https://`, a site and perhaps a page. In front of the site or right behind it nothing else can stand,
/// because `https://nvidia.com@example.com` leads to example.com.
fn is_link(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("https://") else {
        return false;
    };
    let (site, page) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let is_label = |label: &str| {
        !label.is_empty()
            && label
                .bytes()
                .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
    };
    site.contains('.')
        && site.split('.').all(is_label)
        && page.bytes().all(|byte| byte.is_ascii_graphic())
}
