//! Lists of automations by chance, the same ones in every run.

use automations_page::*;

use crate::zones::{DAY, HOUR};

/// A simple generator of numbers. The same seed gives the same ones.
pub struct Chance(u64);

impl Chance {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 33) as usize % end
    }

    pub fn one_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn of<T: Clone>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())].clone()
    }

    pub fn shuffle<T>(&mut self, all: &mut [T]) {
        for end in (1..all.len()).rev() {
            all.swap(end, self.below(end + 1));
        }
    }
}

/// Names, each with how it's compared.
pub const NAMES: [(&str, &str); 12] = [
    ("", ""),
    ("   ", ""),
    ("Mail", "mail"),
    ("mail", "mail"),
    ("Zoë’s plants", "zoe's plants"),
    ("İpek", "ipek"),
    ("Işık", "isik"),
    ("Web server", "web server"),
    ("Straße", "strasse"),
    ("🚀", "🚀"),
    ("服务器检查", "服务器检查"),
    ("Backup", "backup"),
];

pub fn compared(name: &str) -> &'static str {
    let found = NAMES.iter().find(|(written, _)| *written == name);
    found.unwrap().1
}

/// Around now, and so far away that no calendar has it.
fn time(chance: &mut Chance, now: i64) -> i64 {
    match chance.below(12) {
        0 => i64::MIN,
        1 => i64::MAX,
        2 => now,
        3 => now - chance.below(400) as i64 * DAY,
        4 => now + chance.below(900) as i64 * DAY,
        _ => now + (chance.below(97) as i64 - 24) * HOUR,
    }
}

fn automation(chance: &mut Chance, key: usize, now: i64) -> Automation {
    let need = |chance: &mut Chance| chance.of(&Need::ALL);
    let stands = match chance.below(12) {
        0 | 1 => Stands::Paused,
        2 | 3 => Stands::Off(need(chance)),
        4 => Stands::Unknown,
        _ => Stands::On,
    };
    let kind = (!chance.one_in(5)).then(|| Kind {
        id: chance
            .of(&[
                "remind-at",
                "watch",
                "watch",
                "cortexkit--notes",
                "",
                "alone",
            ])
            .into(),
        title: (!chance.one_in(4)).then(|| chance.of(&["Reminders", "Mail", "Watch", " "]).into()),
        line: chance
            .one_in(2)
            .then(|| chance.of(&["Checks it", "Looks at it"]).into()),
    });
    let is_reminder = kind.as_ref().is_some_and(|kind| &*kind.id == "remind-at");
    Automation {
        kind,
        line: chance
            .one_in(2)
            .then(|| chance.of(&["Every day", "Every hour", ""]).into()),
        purpose: chance.one_in(2).then(|| {
            chance
                .of(&["Checks the mail.", "Brings the news.", ""])
                .into()
        }),
        reaches_everyone: chance.one_in(8),
        fonso: (!chance.one_in(6)).then(|| Fonso {
            id: chance.of(&["maple", "cedar"]).into(),
            name: chance.one_in(2).then(|| "Maple".into()),
            workspace: chance
                .one_in(2)
                .then(|| chance.of(&["home", "work"]).into()),
        }),
        values: (0..chance.below(3))
            .map(|_| chance.of(&["https://example.com", "Zoë"]).into())
            .collect(),
        needs: chance.one_in(3).then(|| need(chance)),
        held_by_review: chance.one_in(8),
        last_run: chance.one_in(2).then(|| LastRun {
            at: time(chance, now),
            failed: chance.one_in(4),
        }),
        next_run_at: (is_reminder || chance.one_in(2)).then(|| time(chance, now)),
        runs_once: is_reminder && !chance.one_in(60) || chance.one_in(4),
        ..Automation::new(
            format!("key {key}"),
            chance.of(&NAMES).0,
            chance.of(&["studio", "Attic", "attic", ""]),
            stands,
        )
    }
}

pub fn automations(chance: &mut Chance, now: i64) -> Vec<Automation> {
    let most = chance.of(&[0, 3, 12, 40, 150]);
    let count = chance.below(most + 1);
    (0..count).map(|key| automation(chance, key, now)).collect()
}

/// A filter, mostly none.
pub fn asked(chance: &mut Chance) -> Asked {
    let ids = |chance: &mut Chance, ids: [&str; 2]| match chance.below(6) {
        0 => vec![chance.of(&ids).into()],
        1 => ids.map(Into::into).to_vec(),
        _ => Vec::new(),
    };
    Asked {
        fonsos: ids(chance, ["maple", "cedar"]),
        workspaces: ids(chance, ["home", "work"]),
        ..Asked::default()
    }
}
