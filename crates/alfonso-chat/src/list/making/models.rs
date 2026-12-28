//! Model dividers in one gap-free stretch of the list. Only visible reply
//! blocks go in the index, including those whose model is unknown.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Excluded, Unbounded};
use std::sync::Arc;

use chat_words::{Filling, Of, list, text};

use super::super::thing::{Outside, Reply, line};
use super::asked::{About, Asked, Noting, Question};
use super::{Seen, Spot};
use crate::Language;
use crate::model_names::made_of_id;
use crate::rows::items::{Item, LineTone};

#[derive(Default)]
pub(super) struct Index {
    replies: BTreeMap<Spot, Reply>,
    asked: Asked,
    questions: BTreeMap<Spot, Vec<Question>>,
}

impl Index {
    /// Only this block and the reply block directly after it have a different
    /// comparison to make. On a text-only edit neither comparison changes.
    pub fn set(&mut self, spot: &Spot, reply: Option<&Reply>, stale: &mut BTreeSet<Spot>) {
        if let Some(reply) = reply {
            self.replies.insert(spot.clone(), reply.clone());
        } else {
            self.replies.remove(spot);
        }
        stale.insert(spot.clone());
        let next = self.replies.range((Excluded(spot), Unbounded)).next();
        stale.extend(next.map(|(spot, _)| spot.clone()));
    }

    pub fn heard(&mut self, outside: &dyn Outside, ids: &[&str]) -> BTreeSet<Spot> {
        self.asked.heard(About::Model, ids, outside)
    }

    pub fn ask_again(&mut self, outside: &dyn Outside) -> BTreeSet<Spot> {
        self.asked.again(&[About::Model], outside)
    }

    pub fn line_at(
        &mut self,
        spot: &Spot,
        seen: Seen,
        stale: &mut BTreeSet<Spot>,
    ) -> Option<Arc<Item>> {
        if let Some(questions) = self.questions.remove(spot) {
            self.asked.forget(spot, &questions);
        }
        let reply = self.replies.get(spot)?;
        let (_, before) = self.replies.range(..spot).next_back()?;
        if reply.step == before.step {
            return None;
        }
        let (from, to) = (before.model.as_deref()?, reply.model.as_deref()?);
        if from == to {
            return None;
        }

        // Keep both lookups even when the displayed names are equal. A new
        // catalog answer can bring back the divider as well as remove it.
        let noting = Noting {
            outside: seen.outside,
            asked: RefCell::default(),
        };
        let name = |id| {
            noting
                .model(id)
                .and_then(|held| Filling::name(&held.name, Of::Model, None))
                .or_else(|| Filling::name(&made_of_id(id), Of::Model, None))
        };
        let (from, to) = (name(from), name(to));
        let questions = self.asked.note(spot, noting.asked.into_inner(), stale);
        self.questions.insert(spot.clone(), questions);
        let (from, to) = (from?, to?);
        (from != to).then(|| divider(&reply.step, to, seen.setting.language))
    }
}

fn divider(step: &str, model: Filling, language: Language) -> Arc<Item> {
    Arc::new(Item::Line(line(
        format!("model-change:{step}"),
        LineTone::Model,
        text(&list::model_changed(language, model)),
    )))
}
