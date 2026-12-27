//! Two [`Screens`] that are told the same: the one that is tested, and one that
//! goes over the whole list in every pass. After every pass they draw the same.
//! So whatever is played in these tests also holds that what a pass leaves out
//! for a word changes nothing.

use super::*;
use crate::list::making::tests::parts;

pub(super) struct Both {
    one: Screens,
    /// None where only the cost of a pass matters.
    whole: Option<Screens>,
    /// How many passes there were after which both were compared.
    pub compared: usize,
}

impl std::ops::Deref for Both {
    type Target = Screens;

    fn deref(&self) -> &Screens {
        &self.one
    }
}

/// How far a screen's part had come, with what isn't the same number in both.
type Mark = Option<(u64, u64)>;

impl Both {
    pub fn new() -> Self {
        let mut whole = Screens::new();
        whole.always_whole = true;
        Self {
            one: Screens::new(),
            whole: Some(whole),
            compared: 0,
        }
    }

    pub fn is_alone(&mut self) {
        self.whole = None;
    }

    pub fn goes_the_whole_way(&mut self) {
        self.one.always_whole = true;
    }

    fn each(&mut self) -> impl Iterator<Item = &mut Screens> {
        [&mut self.one].into_iter().chain(&mut self.whole)
    }

    pub fn shows(&mut self, screen: Screen, draws: Draws) {
        self.each().for_each(|one| one.shows(screen, draws.clone()));
    }

    pub fn sees(&mut self, screen: Screen, sees: &Sees) {
        self.each().for_each(|one| one.sees(screen, sees));
    }

    pub fn leaves(&mut self, screen: Screen) {
        self.each().for_each(|one| one.leaves(screen));
    }

    pub fn answered(&mut self, steps: &[Step], at: i64) {
        self.each().for_each(|one| one.answered(steps, at));
    }

    pub fn heard(&mut self, of: &Reading, news: &Heard) {
        self.each().for_each(|one| one.heard(of, news));
    }

    pub fn forget_unseen(&mut self, now: Instant) -> Vec<Reading> {
        let gone = self.one.forget_unseen(now);
        if let Some(whole) = &mut self.whole {
            assert_eq!(gone, whole.forget_unseen(now), "the chats that went");
        }
        gone
    }

    pub fn pass<'a>(
        &mut self,
        chats: &Chats,
        beside: impl Fn(&Reading) -> Option<&'a dyn Beside>,
        now: Instant,
    ) -> Passed {
        let marks = |screens: &Screens| -> Vec<(Screen, Mark)> {
            let all = screens.screens.keys();
            let mark = |screen| Some((screens.of(screen)?.id, screens.of(screen)?.number()));
            all.map(|screen| (*screen, mark(*screen))).collect()
        };
        let before = marks(&self.one);
        let passed = self.one.pass(chats, &beside, now);
        let Some(whole) = &mut self.whole else {
            return passed;
        };
        let whole_before = marks(whole);
        assert_eq!(passed, whole.pass(chats, &beside, now), "what it came to");
        for ((screen, before), (_, whole_before)) in before.into_iter().zip(whole_before) {
            let ways = [(&self.one, before), (&*whole, whole_before)];
            let [one, other] = ways.map(|(screens, before)| {
                let drawn = screens.of(screen)?;
                Some((drawn, before))
            });
            assert_eq!(one.is_some(), other.is_some(), "{screen:?} draws");
            let (Some((one, before)), Some((other, whole_before))) = (one, other) else {
                continue;
            };
            assert_eq!(self.one.draws(screen), whole.draws(screen));
            is_same(one, other);
            // The changes are numbered over all chats, so the numbers themselves
            // differ. What each says doesn't.
            let since = |drawn: &Drawn, before: Mark| {
                let number = before.filter(|(id, _)| *id == drawn.id).map(|at| at.1);
                let (touched, all) = drawn.since(number.unwrap_or_default());
                let has_changed = number != Some(drawn.number());
                (has_changed, all, touched.says())
            };
            assert_eq!(
                since(one, before),
                since(other, whole_before),
                "{screen:?} changed"
            );
        }
        let chats = |screens: &Screens| -> BTreeMap<Reading, String> {
            let chats = screens.chats.iter();
            chats
                .map(|(key, chat)| (key.clone(), format!("{:?}", chat.now)))
                .collect()
        };
        assert_eq!(chats(&self.one), chats(whole), "how the chats stand");
        self.compared += 1;
        passed
    }
}

#[track_caller]
fn is_same(one: &Drawn, other: &Drawn) {
    let (shown, whole) = (one.shown(), other.shown());
    same("parts", &parts(shown.making()), &parts(whole.making()));
    assert_eq!(shown.front(), whole.front());
    assert_eq!(shown.is_writing(), whole.is_writing());
    let ends = |shown: &crate::list::shown::Shown| (shown.above(), shown.below());
    assert_eq!(ends(shown), ends(whole));
    assert_eq!((one.works(), one.due), (other.works(), other.due));
    assert_eq!(
        one.last.len(),
        other.last.len(),
        "the changes that are kept"
    );
}
