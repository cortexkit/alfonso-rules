use serde_json::Value;

use crate::{Action, Loss, State};

#[derive(Debug)]
pub(crate) struct Reading {
    pub state: State,
    pub actions: Vec<Action>,
    pub loss: Option<Loss>,
    pub refusal: Option<Refusal>,
}

impl Reading {
    pub fn read(answer: &[u8], worker: &str) -> Option<Self> {
        let body: Value = serde_json::from_slice(answer).ok()?;
        let body = body.get("result").unwrap_or(&body);
        if body.get("worker")?.as_str()? != worker {
            return None;
        }
        let state = match body.get("state")?.as_str()? {
            "running" => State::Running,
            "paused" => match body.get("paused_by").and_then(Value::as_str) {
                Some("person") => State::PausedByYou,
                Some("fonso") => State::PausedByFonso,
                Some("account") => State::WaitsForAccount,
                _ => State::Paused,
            },
            "resuming" => State::Resuming,
            "finished" | "cancelled" => State::Ended,
            _ => State::Unknown,
        };
        let mut actions = Vec::new();
        if let Some(sent) = body.get("actions").and_then(Value::as_array) {
            for action in sent.iter().filter_map(|word| Action::read(word.as_str()?)) {
                if !actions.contains(&action) {
                    actions.push(action);
                }
            }
        }
        let loss = body.get("cancel_loses").and_then(|loss| {
            Some(Loss {
                commits: u32::try_from(loss.get("commits")?.as_u64()?).ok()?,
                uncommitted: loss.get("uncommitted")?.as_bool()?,
            })
        });
        let refusal = body.get("refusal").and_then(|no| {
            Some(Refusal::read(
                no.get("code")?.as_str()?,
                no.get("detail").and_then(delay),
            ))
        });
        Some(Self {
            state,
            actions,
            loss,
            refusal,
        })
    }
}

pub(crate) fn delay(detail: &Value) -> Option<i64> {
    detail
        .get("retry_after_ms")?
        .as_i64()
        .filter(|delay| *delay >= 0)
}

#[derive(Debug)]
pub(crate) enum Refusal {
    Busy(Option<i64>),
    Campaign,
    PauseUnsupported,
    Finished,
    NotFound,
    OnlyLooks,
    Other(String),
}

impl Refusal {
    pub fn read(code: &str, retry_after: Option<i64>) -> Self {
        match code {
            "worker_busy" => Self::Busy(retry_after),
            "campaign_worker" => Self::Campaign,
            "pause_unsupported" => Self::PauseUnsupported,
            "worker_finished" => Self::Finished,
            "worker_not_found" => Self::NotFound,
            code if crate::read_only_code(code) => Self::OnlyLooks,
            _ => Self::Other(code.to_owned()),
        }
    }
}
