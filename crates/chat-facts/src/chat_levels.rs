//! A chat's settings as data: the kinds of thing a chat holds, the four
//! levels that are named sets of values for them, and what each is called.
//!
//! A level says how much of the Fonso's work the chat shows, from its
//! messages alone to everything. A person's changes apply to every chat at
//! that level, without changing which level the pane has picked.
//!
//! The table of the four levels (`fixtures/rune-chat/README.md` shows
//! every form).

use serde::{Deserialize, Serialize};

/// A kind of thing in a chat that the settings can show, group or shorten.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Thinking,
    Commentary,
    Shell,
    Edits,
    Reads,
    Workers,
    /// Messages to other Fonsos.
    Sent,
    /// What arrives from others.
    Arrivals,
    /// What comes with a call's result.
    Rides,
    Housekeeping,
    Other,
}

impl Kind {
    pub const ALL: [Kind; 11] = [
        Kind::Thinking,
        Kind::Commentary,
        Kind::Shell,
        Kind::Edits,
        Kind::Reads,
        Kind::Workers,
        Kind::Sent,
        Kind::Arrivals,
        Kind::Rides,
        Kind::Housekeeping,
        Kind::Other,
    ];

    pub fn label(self, language: chat_words::Language) -> String {
        use chat_words::{ChatKind as Word, facts, text};
        let kind = match self {
            Self::Thinking => Word::Thinking,
            Self::Commentary => Word::Commentary,
            Self::Shell => Word::Shell,
            Self::Edits => Word::Edits,
            Self::Reads => Word::Reads,
            Self::Workers => Word::Workers,
            Self::Sent => Word::Sent,
            Self::Arrivals => Word::Arrivals,
            Self::Rides => Word::Rides,
            Self::Housekeeping => Word::Housekeeping,
            Self::Other => Word::OtherTools,
        };
        text(&facts::chat_kind(language, kind))
    }

    /// Whether the kind can stand outside the stretch of work it happened
    /// in. What comes with a call's result can't: it goes where its call
    /// goes.
    pub fn can_stand_apart(self) -> bool {
        self != Kind::Rides
    }

    /// What the kind's short form is, for the kinds that have one.
    pub fn short_form(self, language: chat_words::Language) -> Option<String> {
        use chat_words::{facts, text};
        let sentence = match self {
            Self::Thinking => facts::chat_short_thinking(language),
            Self::Commentary => facts::chat_short_commentary(language),
            Self::Shell => facts::chat_short_shell(language),
            Self::Sent | Self::Arrivals => facts::chat_short_messages(language),
            Self::Rides => facts::chat_short_rides(language),
            Self::Edits | Self::Reads | Self::Workers | Self::Housekeeping | Self::Other => {
                return None;
            }
        };
        Some(text(&sentence))
    }

    /// The kinds that are the work itself, which the Activity level counts
    /// in a stretch's line.
    fn is_work(self) -> bool {
        matches!(
            self,
            Kind::Shell | Kind::Edits | Kind::Reads | Kind::Workers | Kind::Other
        )
    }
}

/// What the settings do with one kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindView {
    /// Whether it shows at all. A hidden kind doesn't end a stretch, so
    /// the work on either side of it stays in the same stretch.
    pub show: bool,
    /// Whether it belongs to the stretch of work it happened in, or stands
    /// in the chat by itself.
    pub group: bool,
    /// Whether it is kept to its short form.
    pub collapse: bool,
}

// Name each kind on disk: an older build must reject a file with kinds it
// does not understand, not silently apply the values to different kinds.
macro_rules! kinds {
    ($($field:ident: $variant:ident),+ $(,)?) => {
        #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Kinds { $($field: KindView),+ }

        impl Kinds {
            fn new(make: impl Fn(Kind) -> KindView) -> Self {
                Self { $($field: make(Kind::$variant)),+ }
            }

            fn get(&self, kind: Kind) -> KindView {
                match kind { $(Kind::$variant => self.$field),+ }
            }

            fn get_mut(&mut self, kind: Kind) -> &mut KindView {
                match kind { $(Kind::$variant => &mut self.$field),+ }
            }
        }
    };
}

kinds! {
    thinking: Thinking,
    commentary: Commentary,
    shell: Shell,
    edits: Edits,
    reads: Reads,
    workers: Workers,
    sent: Sent,
    arrivals: Arrivals,
    rides: Rides,
    housekeeping: Housekeeping,
    other: Other,
}

/// How the stretches of work stand in the chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stretches {
    Hidden,
    /// One line each.
    Collapsed,
    /// The newest open, older ones one line.
    Older,
    /// All open.
    Open,
}

impl Stretches {
    pub const ALL: [Self; 4] = [Self::Hidden, Self::Collapsed, Self::Older, Self::Open];

    pub fn label(self, language: chat_words::Language) -> String {
        use chat_words::{Stretches as Word, facts, text};
        let kind = match self {
            Self::Hidden => Word::Hidden,
            Self::Collapsed => Word::Collapsed,
            Self::Older => Word::Older,
            Self::Open => Word::Open,
        };
        text(&facts::chat_stretches(language, kind))
    }
}

/// A chat's settings, whole. An override must name every value: missing
/// members are not a partial set of edits to the current default table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// Whether the Fonso's messages are in bubbles, as in a messaging app.
    pub bubbles: bool,
    pub stretches: Stretches,
    /// How long each call took.
    pub time: bool,
    /// What each result costs, in tokens.
    pub tokens: bool,
    /// The mark on a call's result that Magic Context will drop from the
    /// model's context.
    pub seal: bool,
    /// Lines between calls.
    pub lines: bool,
    kinds: Kinds,
}

impl View {
    pub fn kind(&self, kind: Kind) -> KindView {
        self.kinds.get(kind)
    }

    pub fn kind_mut(&mut self, kind: Kind) -> &mut KindView {
        self.kinds.get_mut(kind)
    }

    /// There is nowhere to group a row when stretches are hidden. Keep the
    /// saved choice so it takes effect again when the person shows them.
    pub fn grouping_available(&self) -> bool {
        self.stretches != Stretches::Hidden
    }

    pub fn displayed_kind(&self, kind: Kind) -> KindView {
        let mut value = self.kind(kind);
        value.group &= self.grouping_available();
        value
    }

    /// Whether Occipital's Simple view, which includes messages and asks
    /// but not the Fonso's work, has everything this pane needs to show.
    pub fn shows_no_work(&self) -> bool {
        self.stretches == Stretches::Hidden && Kind::ALL.iter().all(|&kind| !self.kind(kind).show)
    }
}

/// The levels, least to most.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Conversation,
    /// What a following chat shows when the technical level is unknown.
    #[default]
    Activity,
    Work,
    Everything,
}

impl Level {
    pub const ALL: [Level; 4] = [
        Level::Conversation,
        Level::Activity,
        Level::Work,
        Level::Everything,
    ];

    pub fn name(self, language: chat_words::Language) -> String {
        use chat_words::{Level as Word, facts, text};
        let kind = match self {
            Self::Conversation => Word::Conversation,
            Self::Activity => Word::Activity,
            Self::Work => Word::Work,
            Self::Everything => Word::Everything,
        };
        text(&facts::chat_level(language, kind))
    }

    /// What the level shows, in a sentence that names the chat's Fonso.
    pub fn says(self, agent: &str, language: chat_words::Language) -> String {
        use chat_words::{Of, facts, name, text};
        text(&match self {
            Self::Conversation => facts::chat_level_conversation(language, name(agent, Of::Fonso)),
            Self::Activity => facts::chat_level_activity(language),
            Self::Work => facts::chat_level_work(language),
            Self::Everything => facts::chat_level_everything(language),
        })
    }

    /// [`Self::says`] for a chat that never marks what is to be dropped from
    /// its context, as a quick session's never does.
    pub fn says_without_drops(self, agent: &str, language: chat_words::Language) -> String {
        match self {
            Self::Work => chat_words::text(&chat_words::facts::chat_level_work_no_drops(language)),
            _ => self.says(agent, language),
        }
    }

    /// The level's default values, before the person's changes.
    pub fn view(self) -> View {
        let each = |show: fn(Kind) -> bool, group: fn(Kind) -> bool, collapse: bool| {
            Kinds::new(|kind| KindView {
                show: show(kind),
                group: kind != Kind::Commentary && group(kind),
                collapse,
            })
        };
        match self {
            Level::Conversation => View {
                bubbles: true,
                stretches: Stretches::Hidden,
                time: false,
                tokens: false,
                seal: false,
                lines: false,
                kinds: each(|_| false, |_| true, true),
            },
            Level::Activity => View {
                bubbles: true,
                stretches: Stretches::Collapsed,
                time: false,
                tokens: false,
                seal: false,
                lines: false,
                kinds: each(
                    |kind| kind.is_work() || matches!(kind, Kind::Sent | Kind::Arrivals),
                    |_| true,
                    true,
                ),
            },
            Level::Work => View {
                bubbles: false,
                stretches: Stretches::Older,
                time: false,
                tokens: false,
                seal: true,
                lines: false,
                kinds: each(|kind| kind != Kind::Housekeeping, |_| true, true),
            },
            Level::Everything => View {
                bubbles: false,
                stretches: Stretches::Open,
                time: true,
                tokens: true,
                seal: true,
                lines: false,
                // Messages to and from others stand by themselves here.
                kinds: each(
                    |_| true,
                    |kind| !matches!(kind, Kind::Sent | Kind::Arrivals),
                    false,
                ),
            },
        }
    }
}

/// The chat column's widths, in points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Width {
    Focused,
    #[default]
    Comfortable,
    Wide,
}

impl Width {
    pub const ALL: [Self; 3] = [Self::Focused, Self::Comfortable, Self::Wide];

    pub fn label(self, language: chat_words::Language) -> String {
        use chat_words::{Width as Word, facts, text};
        let kind = match self {
            Self::Focused => Word::Focused,
            Self::Comfortable => Word::Comfortable,
            Self::Wide => Word::Wide,
        };
        text(&facts::chat_width(language, kind))
    }

    pub fn points(self) -> f32 {
        match self {
            Width::Focused => 560.,
            Width::Comfortable => 720.,
            Width::Wide => 960.,
        }
    }
}

/// The choices saved with a Chat pane, independent of the Fonso it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Detail {
    /// No pick means the pane follows the person's technical level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<Level>,
    /// Panes written without a width keep the original width.
    #[serde(default)]
    pub width: Width,
}

impl Detail {
    pub fn resolve(self, technical_level: Level) -> ResolvedDetail {
        ResolvedDetail {
            level: self.level.unwrap_or(technical_level),
            width: self.width,
        }
    }
}

/// A chat reader's level and width after applying the person's technical level.
#[derive(Clone, Copy, Debug, Default)]
pub struct ResolvedDetail {
    pub level: Level,
    pub width: Width,
}

/// The whole sets the person has changed, as kept in `chat-levels.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Levels {
    /// No entry keeps the default Conversation values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    conversation: Option<View>,
    /// No entry keeps the default Activity values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    activity: Option<View>,
    /// No entry keeps the default Work values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    work: Option<View>,
    /// No entry keeps the default Everything values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    everything: Option<View>,
}

impl Levels {
    /// Apply the new default to whole levels saved before work notes stood alone.
    /// The caller records this once outside the settings file so an older reader
    /// can still open it and a later choice to group notes survives a restart.
    pub fn notes_stay_in_place(&mut self) -> bool {
        let mut changed = false;
        for level in Level::ALL {
            if let Some(mut view) = self.saved(level).clone() {
                view.kind_mut(Kind::Commentary).group = false;
                changed |= self.set(level, view);
            }
        }
        changed
    }

    /// A damaged file or one from a build with unknown settings has no
    /// effect. Keep the file intact and log why it could not be used.
    pub fn from_text(text: &str) -> Self {
        match serde_json::from_str::<Self>(text) {
            Ok(mut levels) => {
                for level in Level::ALL {
                    if !levels.changed(level) {
                        levels.reset(level);
                    }
                }
                levels
            }
            Err(error) => {
                log_line!("chat-levels.json could not be read: {error}");
                Self::default()
            }
        }
    }

    pub fn to_text(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }

    fn saved(&self, level: Level) -> &Option<View> {
        match level {
            Level::Conversation => &self.conversation,
            Level::Activity => &self.activity,
            Level::Work => &self.work,
            Level::Everything => &self.everything,
        }
    }

    fn saved_mut(&mut self, level: Level) -> &mut Option<View> {
        match level {
            Level::Conversation => &mut self.conversation,
            Level::Activity => &mut self.activity,
            Level::Work => &mut self.work,
            Level::Everything => &mut self.everything,
        }
    }

    pub fn view(&self, level: Level) -> View {
        self.saved(level).clone().unwrap_or_else(|| level.view())
    }

    pub fn changed(&self, level: Level) -> bool {
        self.saved(level)
            .as_ref()
            .is_some_and(|view| *view != level.view())
    }

    /// Saves a whole set only while it differs from the default, and
    /// reports whether readers of the level have anything new to show.
    pub fn set(&mut self, level: Level, view: View) -> bool {
        let new = (view != level.view()).then_some(view);
        let saved = self.saved_mut(level);
        if *saved == new {
            return false;
        }
        *saved = new;
        true
    }

    pub fn reset(&mut self, level: Level) -> bool {
        self.saved_mut(level).take().is_some()
    }
}

#[cfg(test)]
#[path = "../tests/unit/chat_levels/tests.rs"]
mod tests;
