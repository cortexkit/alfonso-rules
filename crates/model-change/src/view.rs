//! Costs stay beside the decisions they describe. An unavailable model is explained in the list even without an Apply now button.

use cause_words::{Asked, Cause, Reader, tell};
use sentences::{Filling, Of};

use crate::choosing::Stage;
use crate::{
    About, Around, Button, ButtonId, Choosing, Cost, Facts, Language, Line, LineKind, Model,
    ModelChange, ModelFrom, Pays, Row, Sheet, Shown, Turn,
};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}
use generated::model_change as w;

impl Choosing {
    /// The sheet to draw, or `None` when it is hidden or the choice has ended.
    pub fn sheet(&self, around: &Around<'_>) -> Option<Sheet> {
        if !self.open {
            return None;
        }
        let facts = &self.facts;
        let lang = language(facts.language);
        let failed = self
            .waiting
            .as_ref()
            .and_then(|change| change.failed.as_ref());
        let title = match &self.waiting {
            Some(change) if failed.is_none() => waiting_title(change, lang, picked_label(facts)),
            Some(_) => w::failed_title(lang, picked_label(facts)),
            None => match &facts.about {
                About::Fonso(name) => {
                    w::pick_fonso(lang, named(name, Of::Fonso), picked_label(facts))
                }
                About::ThisChat => w::pick_chat(lang, picked_label(facts)),
            },
        };
        let ids = self.buttons();
        let filled = if self.waiting.is_some() {
            None
        } else if ids.contains(&ButtonId::Change) {
            Some(ButtonId::Change)
        } else if ids.contains(&ButtonId::Now)
            && (held(&facts.turn) || !ids.contains(&ButtonId::AfterTurn))
        {
            Some(ButtonId::Now)
        } else if ids.contains(&ButtonId::AfterTurn) {
            Some(ButtonId::AfterTurn)
        } else {
            None
        };
        let mut lines = Vec::new();
        if let Some(failed) = failed {
            lines.push(Line {
                says: reason(&failed.causes, lang, true, around)
                    .unwrap_or_else(|| w::failed_unknown(lang)),
                kind: LineKind::Problem,
            });
        }
        if !matches!(self.stage, Stage::Ended(_))
            && let Turn::WaitingForLimit { resets_at_ms, .. } = facts.turn
        {
            lines.push(Line {
                says: match resets_at_ms {
                    Some(at) => {
                        w::limit_at(lang, model_name(&facts.current, false), Filling::time(at))
                    }
                    None => w::limit_unknown(lang, model_name(&facts.current, false)),
                },
                kind: LineKind::Holds,
            });
        }

        let mut moments = Moments::default();
        match &self.stage {
            Stage::Reading { new_turn, .. } => lines.push(Line {
                says: if *new_turn {
                    w::checking_new_turn(lang)
                } else {
                    w::checking(lang)
                },
                kind: LineKind::Reading,
            }),
            Stage::Lost => lines.push(unknown(lang)),
            Stage::Ready(costs) => {
                if costs.ask {
                    moments = Moments::of(&costs.next_step, &costs.next_run, &ids);
                }
                moments.unavailable =
                    unavailable(&costs.next_step).or_else(|| unavailable(&costs.next_run));
                if let Some(causes) = moments.unavailable {
                    lines.push(unavailable_line(causes, facts, lang, around));
                }
                lines.extend(
                    moments
                        .shared
                        .iter()
                        .filter_map(|cost| sheet_cost(cost, facts, lang)),
                );
                if costs.ask && moments.unavailable.is_none() && !moments.has_line(facts, lang) {
                    lines.push(unknown(lang));
                }
            }
            Stage::Ended(costs) => {
                let before = lines.len();
                if let Some(causes) = unavailable(costs) {
                    lines.push(unavailable_line(causes, facts, lang, around));
                }
                lines.extend(
                    costs
                        .iter()
                        .filter(|cost| !matches!(cost, Cost::TurnReasoningLost))
                        .filter_map(|cost| sheet_cost(cost, facts, lang)),
                );
                if !costs.is_empty() && lines.len() == before {
                    lines.push(unknown(lang));
                }
            }
            _ => (),
        }
        let buttons = ids
            .into_iter()
            .map(|id| Button {
                id,
                title: button_title(id, facts, lang, failed.is_some()),
                below: below(id, &moments, facts, lang, failed.is_some()),
                filled: filled == Some(id),
            })
            .collect();
        Some(Sheet {
            title,
            lines,
            buttons,
        })
    }
}

fn unknown(lang: Language) -> Line {
    Line {
        says: w::unknown(lang),
        kind: LineKind::Problem,
    }
}

fn sheet_cost(cost: &Cost, facts: &Facts, lang: Language) -> Option<Line> {
    Some(Line {
        says: cost_line(cost, facts, lang)?,
        kind: LineKind::Cost,
    })
}

/// The row of an accepted change, while the app still has that change.
/// A tap opens [`Choosing::waiting`]; keeping the running selection is its only direct action.
pub fn row(change: Option<&ModelChange>, facts: &Facts, around: &Around<'_>) -> Option<Row> {
    let change = change?;
    let lang = language(facts.language);
    let text = if let Some(failed) = &change.failed {
        let why =
            reason(&failed.causes, lang, true, around).unwrap_or_else(|| w::failed_unknown(lang));
        w::failed_row(
            why.language,
            model_name(&facts.picked, true),
            Filling::words(why),
        )
    } else {
        waiting_title(change, lang, model_name(&facts.picked, true))
    };
    Some(Row {
        text,
        problem: change.failed.is_some(),
        keep: w::keep(lang, current_label(facts)),
    })
}

fn waiting_title(change: &ModelChange, lang: Language, label: Filling) -> Shown {
    match change.from {
        ModelFrom::NextStep => w::wait_step(lang, label),
        ModelFrom::NextRun => w::wait_turn(lang, label),
    }
}

fn button_title(id: ButtonId, facts: &Facts, lang: Language, failed: bool) -> Shown {
    match id {
        ButtonId::Now if failed => w::try_again_now(lang),
        ButtonId::Now => w::now(lang),
        ButtonId::AfterTurn => w::after_turn(lang),
        ButtonId::Change => w::change(lang, picked_label(facts)),
        ButtonId::Keep => w::keep(lang, current_label(facts)),
        ButtonId::TryAgain => w::try_again(lang),
        ButtonId::Cancel => w::cancel(lang),
        ButtonId::Close => w::close(lang),
    }
}

#[derive(Default)]
struct Moments<'a> {
    shared: Vec<&'a Cost>,
    now: Vec<&'a Cost>,
    later: Vec<&'a Cost>,
    unavailable: Option<&'a [Cause]>,
}

impl<'a> Moments<'a> {
    fn of(now: &'a [Cost], later: &'a [Cost], ids: &[ButtonId]) -> Self {
        let mut out = Self::default();
        for cost in now {
            if matches!(cost, Cost::Unavailable(_)) {
                continue;
            }
            if later.contains(cost) && !matches!(cost, Cost::TurnReasoningLost) {
                out.shared.push(cost);
            } else if ids.contains(&ButtonId::Now) {
                out.now.push(cost);
            }
        }
        if ids.contains(&ButtonId::AfterTurn) {
            out.later.extend(later.iter().filter(|cost| {
                !now.contains(cost)
                    && !matches!(cost, Cost::TurnReasoningLost | Cost::Unavailable(_))
            }));
        }
        out
    }

    fn has_line(&self, facts: &Facts, lang: Language) -> bool {
        self.shared
            .iter()
            .chain(&self.now)
            .chain(&self.later)
            .any(|cost| cost_line(cost, facts, lang).is_some())
    }
}

fn below(
    id: ButtonId,
    moments: &Moments<'_>,
    facts: &Facts,
    lang: Language,
    failed: bool,
) -> Vec<Shown> {
    let mut lines = Vec::new();
    match id {
        ButtonId::Now => {
            if held(&facts.turn) {
                lines.push(w::now_tries(lang, picked(facts)));
            } else {
                lines.push(w::now_step(lang));
            }
            lines.extend(
                moments
                    .now
                    .iter()
                    .filter_map(|cost| cost_line(cost, facts, lang)),
            );
        }
        ButtonId::AfterTurn => {
            lines.push(if moments.unavailable.is_some() {
                w::after_tries(lang, picked(facts))
            } else if let Turn::WaitingForLimit { resets_at_ms, .. } = facts.turn {
                match resets_at_ms {
                    Some(at) => w::after_waits_at(lang, Filling::time(at)),
                    None => w::after_waits(lang),
                }
            } else {
                w::after_finishes(lang, current_label(facts))
            });
            lines.extend(
                moments
                    .later
                    .iter()
                    .filter_map(|cost| cost_line(cost, facts, lang)),
            );
        }
        ButtonId::Close if failed => lines.push(w::tries_again(lang)),
        _ => (),
    }
    lines
}

fn cost_line(cost: &Cost, facts: &Facts, lang: Language) -> Option<Shown> {
    Some(match cost {
        Cost::ReasoningLost => match &facts.about {
            About::Fonso(name) => w::reasoning_fonso(lang, named(name, Of::Fonso), picked(facts)),
            About::ThisChat => w::reasoning_chat(lang, picked(facts)),
        },
        Cost::TurnReasoningLost => w::turn_reasoning(lang),
        Cost::CacheLost { tokens_at_most } => cache(*tokens_at_most, facts, lang)?,
        Cost::TooLong { .. } => w::too_long(lang, picked(facts)),
        Cost::AttachmentsUnreadable {
            pictures,
            documents: 0,
        } => w::pictures(lang, picked(facts), *pictures),
        Cost::AttachmentsUnreadable {
            pictures: 0,
            documents,
        } => w::files(lang, *documents, picked(facts)),
        Cost::AttachmentsUnreadable {
            pictures,
            documents,
        } => w::pictures_and_files(lang, *documents, picked(facts), *pictures),
        Cost::EffortReplaced { from, to } => w::effort(
            lang,
            Filling::quote(lang, from, None)?,
            picked(facts),
            Filling::quote(lang, to, None)?,
        ),
        Cost::Unavailable(_) | Cost::Unknown => return None,
    })
}

fn cache(tokens: Option<u64>, facts: &Facts, lang: Language) -> Option<Shown> {
    let Some(tokens) = tokens else {
        return Some(match &facts.pays {
            Pays::Unknown => w::cache_no_size(lang),
            Pays::Plan(Some(name)) if !name.trim().is_empty() => {
                w::cache_no_size_named_plan(lang, named(name, Of::Other))
            }
            Pays::Plan(_) => w::cache_no_size_plan(lang),
            Pays::ByUse(_) => w::cache_no_size_paid(lang),
        });
    };
    let rounded = u128::from(tokens).div_ceil(1000) * 1000;
    let shown = Filling::grouped(&rounded.to_string(), lang)?;
    Some(match &facts.pays {
        Pays::Unknown => w::cache(lang, shown),
        Pays::Plan(Some(name)) if !name.trim().is_empty() => {
            w::cache_named_plan(lang, named(name, Of::Other), shown)
        }
        Pays::Plan(_) => w::cache_plan(lang, shown),
        Pays::ByUse(price) => {
            // Calculate against the displayed upper bound, rounding up to a whole cent.
            let amount = price.as_ref().and_then(|price| {
                let cents = rounded
                    .checked_mul(u128::from(price.nanos_per_million))?
                    .div_ceil(10_000_000_000_000);
                let nanos = u64::try_from(cents * 10_000_000).ok()?;
                Filling::money(nanos, &price.currency)
            });
            match amount {
                Some(amount) => w::cache_price(lang, amount, shown),
                None => w::cache_paid(lang, shown),
            }
        }
    })
}

fn unavailable(costs: &[Cost]) -> Option<&[Cause]> {
    costs.iter().find_map(|cost| match cost {
        Cost::Unavailable(causes) => Some(causes.as_slice()),
        _ => None,
    })
}

fn unavailable_line(causes: &[Cause], facts: &Facts, lang: Language, around: &Around<'_>) -> Line {
    let says = match reason(causes, lang, false, around) {
        Some(why) => w::unavailable(why.language, picked(facts), Filling::words(why)),
        None => w::unavailable_unknown(lang, picked(facts)),
    };
    Line {
        says,
        kind: LineKind::Problem,
    }
}

fn reason(causes: &[Cause], lang: Language, changes: bool, around: &Around<'_>) -> Option<Shown> {
    let first = causes.first()?;
    let asked = Asked {
        module: "broca",
        changes,
        same_again: false,
        on: around.on.clone(),
    };
    let reader = Reader {
        language: lang,
        names: around.names,
    };
    tell(std::slice::from_ref(first), &asked, &reader)
        .into_iter()
        .next()
        .map(|told| told.says)
}

fn language(lang: Language) -> Language {
    if generated::TABLE
        .entry(0)
        .is_some_and(|entry| entry.has(lang))
    {
        lang
    } else {
        Language::English
    }
}

fn held(turn: &Turn) -> bool {
    matches!(turn, Turn::WaitingForLimit { .. })
}

fn picked(facts: &Facts) -> Filling {
    model_name(&facts.picked, false)
}

fn picked_label(facts: &Facts) -> Filling {
    model_name(&facts.picked, same_model(facts))
}

fn current_label(facts: &Facts) -> Filling {
    model_name(&facts.current, same_model(facts))
}

fn same_model(facts: &Facts) -> bool {
    let one = &facts.picked.selection;
    let other = &facts.current.selection;
    one.provider == other.provider && one.model == other.model
}

fn model_name(model: &Model, full: bool) -> Filling {
    if full {
        Filling::words(model.full.clone())
    } else {
        Filling::name(&model.name, Of::Model, Some(&model.selection.model))
            .unwrap_or_else(|| Filling::unnamed("", ""))
    }
}

fn named(name: &str, of: Of) -> Filling {
    Filling::name(name, of, None).unwrap_or_else(|| Filling::unnamed("", ""))
}
