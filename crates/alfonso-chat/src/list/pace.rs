//! The pace at which a chat that is being written appears, so that a reply reads
//! as it is written and not in jumps of a paragraph.
//!
//! Chat Views tells of new words several times a second, a batch at a time.
//! [`Pace`] says up to where a screen shows the list: that place is the front.
//!
//! # The front
//!
//! 1. **Everything before the front is shown whole, and nothing behind it at
//!    all.** So rows in front of the reader only join at the end, and no text
//!    grows above something that is shown.
//! 2. **The person's own messages never wait.** They are shown behind the front,
//!    too.
//! 3. **In a text the front goes on word by word.** It stays in a text that is
//!    being written, also when all of it is shown, because more will come. It
//!    passes at once over everything that has no words to pace.
//! 4. **The front never goes back.** An entry that comes in before it is shown
//!    whole. If the entry it stands in is withdrawn, it stands at the end of the
//!    one before. If that entry's new text doesn't begin with what is shown, the
//!    new text shows whole.
//! 5. **What nobody saw arrive is before the front at once:** everything the list
//!    holds when a screen begins to show the chat's end, and everything that
//!    waits when more than [`AWAY`] went by between two steps. So opening a chat,
//!    coming back to it and paging never play words.
//!
//! # How fast it goes
//!
//! - **Whole words.** The last word of a text that is being written waits for the
//!   space after it. A run without a space, such as a long path, shows anyway
//!   once [`UNBROKEN`] characters of it wait. A Markdown link shows whole.
//! - **Speed:** what waits, spread over the time the next batch is expected
//!   after, which follows the times seen between batches. Never slower than
//!   [`MIN_RATE`]. If more than [`BACKLOG`] characters wait, or something behind
//!   the front does, it is at least the speed that shows them all in
//!   [`BACKLOG_SPAN`].
//! - **Limits:** a finished text shows whole within [`DRAIN`] once the front is in
//!   it, and in any case [`BACKLOG_SPAN`] after it arrived and the texts before
//!   it were finished. Finished thinking shows at once when text stands
//!   below it.
//! - Nothing here depends on how long a chat or a text is, only on what of it
//!   waits.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// The time expected between batches before one was seen, in seconds.
const FIRST_GAP: f64 = 0.3;
/// The bounds a time seen between batches counts within, in seconds.
const GAP_MIN: f64 = 0.08;
const GAP_MAX: f64 = 1.0;
/// The shortest time that waiting words are spread over, in seconds.
const SPAN_FLOOR: f64 = 0.12;
/// The slowest speed, in characters a second.
const MIN_RATE: f64 = 30.0;
/// More waiting characters than this show within [`BACKLOG_SPAN`].
const BACKLOG: usize = 400;
const BACKLOG_SPAN: Duration = Duration::from_millis(500);
/// How long a finished text takes to show the rest.
const DRAIN: Duration = Duration::from_millis(150);
/// A run without a space shows once this many of its characters wait.
const UNBROKEN: usize = 24;
/// Two steps farther apart than this mean that nobody was looking.
const AWAY: Duration = Duration::from_millis(500);
/// The longest wait until the next step, in seconds. It is well below
/// [`AWAY`], so that a slow word isn't taken for an absence.
const STEP_MAX: f64 = 0.2;
/// The most characters a link's label and its address have. Without a bound, a
/// bracket that is no link would hold back everything after it.
const LABEL_MAX: usize = 200;
const ADDRESS_MAX: usize = 2000;
/// Part of a character by which the time a word takes may be off after it was
/// rounded.
const ROUNDING: f64 = 0.01;

/// An entry of a screen's list, as far as the pace needs to know it.
#[derive(Clone, Copy, Debug)]
pub struct Listed<'a> {
    /// The entry's name, which it keeps for as long as it exists.
    pub id: &'a str,
    /// All there is of the text that appears at the pace, also while there is
    /// none yet. `None` for what appears as a whole: a call, a card, what the
    /// Fonso says through `say`, a message of the person's, a thought that the
    /// screen hides or keeps to one line.
    pub words: Option<&'a str>,
    pub thinking: bool,
    /// More words are expected.
    pub writing: bool,
    /// The person's own message.
    pub person: bool,
}

/// Up to where a screen shows its list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Front<'a> {
    /// The last entry that is shown, but for the person's messages behind it.
    pub id: &'a str,
    /// How many bytes of its words are shown. It can be none, and it can be all
    /// of them when more are expected.
    pub shown: usize,
}

impl<'a> Front<'a> {
    /// What to draw of the entry's `words`. Bold, code and the like that are
    /// still open at the front are closed, so that they are drawn as what they
    /// become and not as their signs.
    pub fn draw(&self, words: &str) -> String {
        let shown = words.get(..boundary(words, self.shown));
        closed(shown.unwrap_or_default())
    }
}

/// `prefix` with bold, italic, strikethrough and inline code left open at its
/// end closed, so a half-revealed span renders as styled text rather than as
/// its markers. Inside an open code fence nothing is closed: a fence renders
/// as code however it ends.
fn closed(prefix: &str) -> String {
    let fences = prefix
        .lines()
        .filter(|line| line.trim_start().starts_with("```"))
        .count();
    if fences % 2 == 1 {
        return prefix.to_string();
    }
    let mut open: Vec<&'static str> = Vec::new();
    let mut in_code = false;
    let mut in_fence = false;
    let mut line_start = true;
    let chars: Vec<char> = prefix.chars().collect();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if line_start
            && chars
                .get(i..)
                .is_some_and(|tail| tail.starts_with(&['`'; 3]))
        {
            in_fence = !in_fence;
        }
        if c == '\n' {
            line_start = true;
            i += 1;
            continue;
        }
        if in_fence {
            line_start = false;
            i += 1;
            continue;
        }
        let next = chars.get(i + 1).copied();
        let prev = i.checked_sub(1).and_then(|p| chars.get(p)).copied();
        if c == '`' {
            in_code = !in_code;
        } else if !in_code {
            let mut toggle = |marker: &'static str| match open.iter().rposition(|m| *m == marker) {
                Some(p) => {
                    open.remove(p);
                }
                None => open.push(marker),
            };
            if c == '*' && next == Some('*') {
                toggle("**");
                i += 1;
            } else if c == '~' && next == Some('~') {
                toggle("~~");
                i += 1;
            } else if c == '*' {
                // A list bullet, or a star with space on both sides, is
                // not italic.
                let bullet = line_start && next.is_some_and(char::is_whitespace);
                let spaced =
                    prev.is_none_or(char::is_whitespace) && next.is_none_or(char::is_whitespace);
                if !bullet && !spaced {
                    toggle("*");
                }
            }
        }
        if !c.is_whitespace() {
            line_start = false;
        }
        i += 1;
    }
    // The reveal stops just after a word separator. Markdown cannot close
    // emphasis against whitespace, so leave that separator outside the
    // temporary marks. Inside a code span it belongs to the code instead.
    let words = if in_code || open.is_empty() {
        prefix
    } else {
        prefix.trim_end()
    };
    let mut shown = words.to_string();
    if in_code {
        shown.push('`');
    }
    for marker in open.iter().rev() {
        shown.push_str(marker);
    }
    shown.push_str(&prefix[words.len()..]);
    shown
}

/// What a step changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// Nothing.
    No,
    /// More words show of the entry the front stands in. Only its row changed.
    Within,
    /// The front left the entry it stood in. More of the list is shown.
    On,
}

/// Up to where one screen shows the end of its chat.
///
/// A screen makes a new one whenever it begins to show a chat, also one it
/// showed before, and when it changes what it shows of the chat's entries.
#[derive(Clone, Debug)]
pub struct Pace {
    /// The names of the whole list at the last observation, in its order.
    list: Vec<String>,
    /// How many of `list` there are up to the last one that isn't the person's.
    /// Behind it nothing waits.
    end: usize,
    /// The texts from the front on. The front stands in the first of them, or at
    /// `end` when there is none.
    texts: VecDeque<Text>,
    /// The list reached the chat's end at the last observation.
    at_end: bool,
    /// The time expected between two batches, in seconds.
    gap: f64,
    /// Characters whose time has come and that aren't shown yet, because the
    /// word they belong to isn't due as a whole.
    earned: f64,
    /// When the last step was, or when words began to wait after a rest.
    stepped: Option<Instant>,
}

#[derive(Clone, Debug)]
struct Text {
    id: String,
    /// Where it stands in [`Pace::list`].
    at: usize,
    words: String,
    /// How many bytes of `words` are shown. Always on a character boundary, and
    /// none for a text behind the front.
    shown: usize,
    thinking: bool,
    writing: bool,
    /// When the front has to be past it, or in it if it is being written. `None`
    /// where the front can't get past without more words.
    until: Option<Instant>,
    /// When it last got words.
    grew: Option<Instant>,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            list: Vec::new(),
            end: 0,
            texts: VecDeque::new(),
            at_end: false,
            gap: FIRST_GAP,
            earned: 0.,
            stepped: None,
        }
    }
}

impl Pace {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes in the screen's list after something in it changed, before it is
    /// drawn. The front can move by it.
    ///
    /// `entries` are all entries of the stretch the screen shows, in their
    /// order, with those scrolled out of sight. `at_end` says that the stretch
    /// reaches the chat's end, so that whatever is written next begins in front
    /// of the reader. An empty chat reaches its end; one of which nothing was
    /// read yet doesn't.
    pub fn observe<'a>(
        &mut self,
        entries: impl IntoIterator<Item = Listed<'a>>,
        at_end: bool,
        now: Instant,
    ) {
        let entries: Vec<Listed<'a>> = entries.into_iter().collect();
        let was_at_end = std::mem::replace(&mut self.at_end, at_end);
        let was_waiting = self.next().is_some();
        let from = (was_at_end && at_end).then(|| self.place_in(&entries));
        self.end = entries
            .iter()
            .rposition(|entry| !entry.person)
            .map_or(0, |last| last + 1);
        let mut before = std::mem::take(&mut self.texts);
        let from = from.flatten();
        // What nobody saw arrive is passed. The front can still stand in the
        // last text, for the words that come next.
        let first = from.unwrap_or(self.end.saturating_sub(1));
        for (at, entry) in entries.iter().enumerate().skip(first) {
            let Some(words) = entry.words.filter(|_| !entry.person) else {
                continue;
            };
            let held = before.iter().position(|text| text.id == entry.id);
            let mut text = match held.and_then(|held| before.swap_remove_back(held)) {
                Some(mut text) => {
                    text.take(entry, words, now, &mut self.gap);
                    text
                }
                None => Text::new(entry, words, now),
            };
            text.at = at;
            if from.is_none() {
                text.shown = text.words.len();
            }
            if !text.is_done() {
                // The front can't leave a text that is being written, so the
                // time of what is behind that one begins when it is finished.
                text.until = match self.texts.iter().any(|above| above.writing) {
                    true => None,
                    false => text.until.or(Some(now + BACKLOG_SPAN)),
                };
                self.texts.push_back(text);
            }
        }
        self.remember(&entries);
        self.has_more(was_waiting, now);
    }

    /// Takes in that one text of the list got more words while nothing else
    /// changed in it: the same as [`Self::observe`] would do then, without the
    /// list. Of several texts, the upper one comes first. [`Self::step`] has to
    /// come after each observation, as it does for a screen.
    ///
    /// The text is still being written, and it isn't one whose watch tells of
    /// nothing any more. A text that the pace doesn't hold is passed or isn't
    /// drawn word by word, and changes nothing here.
    pub fn grew(&mut self, entry: Listed<'_>, now: Instant) {
        let was_waiting = self.next().is_some();
        let mut texts = self.texts.iter_mut();
        let (Some(words), Some(text)) = (entry.words, texts.find(|text| text.id == entry.id))
        else {
            return;
        };
        text.take(&entry, words, now, &mut self.gap);
        self.has_more(was_waiting, now);
    }

    /// The texts have other words now, or are others.
    fn has_more(&mut self, was_waiting: bool, now: Instant) {
        let said = |text: &Text| !text.thinking && !text.words.is_empty();
        let said = self.texts.iter().rposition(said).unwrap_or(0);
        for text in self.texts.iter_mut().take(said) {
            if text.thinking && text.until.is_some() {
                text.until = Some(now);
            }
        }
        self.enter(now);
        if !was_waiting && self.next().is_some() {
            // The time in which nothing waited earns nothing.
            self.stepped = Some(now);
            self.earned = 0.;
        }
    }

    /// The last entry to show and how much of its words. `None` when every entry
    /// is shown whole and no more words are expected in the last one. Of the
    /// entries behind it, only the person's own messages are shown.
    pub fn front(&self) -> Option<Front<'_>> {
        self.texts.front().map(|text| Front {
            id: &text.id,
            shown: text.shown,
        })
    }

    /// How long after `now` to call [`Self::step`]. `None` when nothing can
    /// show before something more arrives. Ask again after each observation and
    /// each step.
    pub fn due_in(&self, now: Instant) -> Option<Duration> {
        let (text, to) = self.next()?;
        let from = self.stepped.unwrap_or(now);
        let missing = (text.characters(to) - self.earned).max(0.);
        let wait = (missing / self.rate(from)).min(STEP_MAX);
        let ends = self.texts.iter().filter_map(|text| text.until);
        let at = ends.fold(from + Duration::from_secs_f64(wait), Instant::min);
        Some(at.saturating_duration_since(now))
    }

    /// Shows what is due at `now`.
    pub fn step(&mut self, now: Instant) -> Moved {
        if self.next().is_none() {
            return Moved::No;
        }
        let stood = self.texts.front().map(|text| (text.at, text.shown));
        let from = self.stepped.replace(now).unwrap_or(now);
        let since = now.saturating_duration_since(from);
        if since > AWAY {
            let end = self.end;
            self.texts.retain(|text| text.writing && text.at + 1 == end);
            if let Some(text) = self.texts.front_mut() {
                text.shown = text.words.len();
            }
        }
        let due = |text: &Text| text.until.is_some_and(|until| until <= now);
        if let Some(last) = self.texts.iter().rposition(due) {
            self.texts.drain(..last);
            if self.texts.front().is_some_and(|text| !text.writing) {
                self.texts.pop_front();
            }
            self.enter(now);
        }
        let earned = self.earned + self.rate(from) * since.as_secs_f64();
        self.earned = earned.min(self.waiting());
        while let Some((text, to)) = self.next() {
            let word = text.characters(to);
            if word > self.earned + ROUNDING {
                break;
            }
            self.earned = (self.earned - word).max(0.);
            if let Some(text) = self.texts.front_mut() {
                text.shown = to;
                if text.is_done() {
                    self.texts.pop_front();
                    self.enter(now);
                }
            }
        }
        let stands = self.texts.front().map(|text| (text.at, text.shown));
        match (stood, stands) {
            (stood, stands) if stood == stands => Moved::No,
            (Some((stood, _)), Some((stands, _))) if stood == stands => Moved::Within,
            _ => Moved::On,
        }
    }

    /// Where the front stands in a new list. `None` when that list has nothing
    /// in common with what was shown before.
    fn place_in(&self, entries: &[Listed<'_>]) -> Option<usize> {
        let find = |id: &str| entries.iter().rposition(|entry| entry.id == id);
        let front = self.texts.front();
        if let Some(at) = front.and_then(|text| find(&text.id)) {
            return Some(at);
        }
        let shown = self.list.get(..front.map_or(self.end, |text| text.at))?;
        let Some(last) = shown.last() else {
            // Behind the front stand at most messages of the person's. What
            // comes in above them is an older page, and nothing to play.
            return match self.list.is_empty() {
                true => Some(0),
                false => self.list.iter().find_map(|id| find(id)),
            };
        };
        if let Some(at) = find(last) {
            return Some(at + 1);
        }
        let places: HashMap<&str, usize> = entries
            .iter()
            .enumerate()
            .map(|(at, entry)| (entry.id, at))
            .collect();
        let mut above = shown.iter().rev();
        above.find_map(|id| places.get(id.as_str()).map(|at| at + 1))
    }

    /// Keeps the names of the list. A long list hardly changes between two
    /// observations, so only names that differ are written.
    fn remember(&mut self, entries: &[Listed<'_>]) {
        self.list.truncate(entries.len());
        for (held, entry) in self.list.iter_mut().zip(entries) {
            if held != entry.id {
                entry.id.clone_into(held);
            }
        }
        let more = entries.iter().skip(self.list.len());
        self.list.extend(more.map(|entry| entry.id.to_owned()));
    }

    /// The front stands in the first text from `now` on.
    fn enter(&mut self, now: Instant) {
        if let Some(text) = self.texts.front_mut() {
            let drained = now + DRAIN;
            text.until = match text.writing {
                true => None,
                false => Some(text.until.map_or(drained, |until| until.min(drained))),
            };
        }
    }

    /// The text the front stands in, and up to where it shows next. `None` when
    /// it has to get more words first.
    fn next(&self) -> Option<(&Text, usize)> {
        let text = self.texts.front()?;
        Some((text, next_stop(&text.words, text.shown, !text.writing)?))
    }

    /// How many characters aren't shown yet.
    fn waiting(&self) -> f64 {
        let texts = self.texts.iter();
        texts.map(|text| text.characters(text.words.len())).sum()
    }

    /// The speed after `from`, in characters a second.
    fn rate(&self, from: Instant) -> f64 {
        let waiting = self.waiting();
        let mut rate = (waiting / self.gap.max(SPAN_FLOOR)).max(MIN_RATE);
        if waiting > BACKLOG as f64 || self.texts.len() > 1 {
            rate = rate.max(waiting / BACKLOG_SPAN.as_secs_f64());
        }
        let mut before = 0.;
        for text in &self.texts {
            let through = before + text.characters(text.words.len());
            if let Some(until) = text.until {
                let left = until.saturating_duration_since(from).as_secs_f64();
                let due = if text.writing { before } else { through };
                rate = rate.max(due / left.max(0.001));
            }
            before = through;
        }
        rate
    }
}

impl Text {
    /// A text with nothing shown yet.
    fn new(entry: &Listed<'_>, words: &str, now: Instant) -> Self {
        Self {
            id: entry.id.to_owned(),
            at: 0,
            words: words.to_owned(),
            shown: 0,
            thinking: entry.thinking,
            writing: entry.writing,
            until: None,
            grew: (!words.is_empty()).then_some(now),
        }
    }

    fn take(&mut self, entry: &Listed<'_>, words: &str, now: Instant, gap: &mut f64) {
        if words.len() > self.words.len()
            && let Some(before) = self.grew.replace(now)
        {
            let seen = now.saturating_duration_since(before).as_secs_f64();
            *gap = 0.7 * *gap + 0.3 * seen.clamp(GAP_MIN, GAP_MAX);
        }
        match words.strip_prefix(self.words.as_str()) {
            Some(more) => self.words.push_str(more),
            None => {
                let shown = self.words.get(..self.shown).unwrap_or_default();
                if !words.starts_with(shown) {
                    self.shown = words.len();
                }
                self.words = words.to_owned();
            }
        }
        self.thinking = entry.thinking;
        self.writing = entry.writing;
    }

    /// All of it is shown and no more is expected.
    fn is_done(&self) -> bool {
        !self.writing && self.shown == self.words.len()
    }

    /// How many characters stand between what is shown and `to`.
    fn characters(&self, to: usize) -> f64 {
        let words = self.words.get(self.shown..to).unwrap_or_default();
        words.chars().count() as f64
    }
}

/// `at`, or the character boundary of `text` below it.
fn boundary(text: &str, at: usize) -> usize {
    text.floor_char_boundary(at)
}

/// The next place after `at` where the shown part of `text` may end: behind the
/// next word with its space, or behind a whole link. `None` when more words have
/// to arrive first. In a text that has `ended` the last word is whole, and a
/// bracket that is still open is no link.
fn next_stop(text: &str, at: usize, ended: bool) -> Option<usize> {
    let rest = text.get(at..)?;
    let first = rest.chars().next()?;
    let mut word = None;
    for (n, (i, c)) in rest.char_indices().take(UNBROKEN).enumerate() {
        if c.is_whitespace() {
            word = Some(at + i + c.len_utf8());
            break;
        }
        if n + 1 == UNBROKEN {
            word = Some(at + first.len_utf8());
        }
    }
    let to = word.or(ended.then_some(text.len()))?;
    // A text that was shown whole when it was first seen can end inside a link.
    let near = boundary(text, at.saturating_sub(LABEL_MAX + ADDRESS_MAX));
    let before = text.get(near..at)?.rfind('[').map(|i| near + i);
    let within = text.get(at..to)?.match_indices('[').map(|(i, _)| at + i);
    for open in before.into_iter().chain(within) {
        match link(text, open) {
            Link::Until(end) if end > at && end >= to => return Some(end),
            Link::Open if !ended => return (open > at).then_some(open),
            _ => {}
        }
    }
    Some(to)
}

/// What a `[` in a text begins.
enum Link {
    /// A link that ends before this byte.
    Until(usize),
    /// Perhaps a link; the text ends before it is clear.
    Open,
    No,
}

fn link(text: &str, open: usize) -> Link {
    let label = open + 1;
    let address = match closing(text, label, ']', LABEL_MAX) {
        Link::Until(end) => end,
        other => return other,
    };
    match text.get(address..).and_then(|rest| rest.chars().next()) {
        None => Link::Open,
        Some('(') => closing(text, address, ')', ADDRESS_MAX),
        Some(_) => Link::No,
    }
}

/// Looks for `close` from `from` on, in the same line and within `most`
/// characters.
fn closing(text: &str, from: usize, close: char, most: usize) -> Link {
    let rest = text.get(from..).unwrap_or_default();
    for (n, (i, c)) in rest.char_indices().enumerate() {
        if c == close {
            return Link::Until(from + i + c.len_utf8());
        }
        if c == '\n' || n == most {
            return Link::No;
        }
    }
    Link::Open
}

#[cfg(test)]
#[path = "../../tests/unit/list/pace/tests.rs"]
mod tests;
