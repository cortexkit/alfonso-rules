//! A runner's short retry wait, measured from when the app received it.

use super::{Awaits, Ending, LastRun, Tone};

impl LastRun {
    /// Only ongoing runs waiting on a transient provider failure count down.
    pub fn retry_wait(&self) -> Option<&Awaits> {
        self.awaits.as_ref().filter(|wait| {
            matches!(self.state.as_str(), "active" | "paused")
                && wait.party == "runner"
                && matches!(
                    wait.reason.as_deref(),
                    Some("rate_limited" | "server_busy" | "provider_retry")
                )
        })
    }

    /// The retry line and the app-clock millisecond when its words change.
    pub fn retry_at(&self, received: i64, now: i64) -> Option<(Ending, Option<i64>)> {
        let wait = self.retry_wait()?;
        let (words, next) = words(wait, received, now)?;
        Some((
            Ending {
                words,
                tone: Tone::Waiting,
                said: wait.message.clone(),
            },
            next,
        ))
    }
}

/// When the app first received the retry wait of `run`, which arrives now, at
/// `received`, in place of `held`. The wait of `held` came at `held_at`, and the
/// same wait told again doesn't start its countdown anew.
pub fn received_at(
    held: Option<&LastRun>,
    held_at: Option<i64>,
    run: Option<&LastRun>,
    received: Option<i64>,
) -> Option<i64> {
    let key = run.and_then(retry_key)?;
    match held.and_then(retry_key) == Some(key) {
        true => held_at.or(received),
        false => received,
    }
}

fn retry_key(run: &LastRun) -> Option<(&str, i64, Option<u32>)> {
    let wait = run.retry_wait()?;
    Some((&run.run_id, wait.since_ms, wait.attempt))
}

fn words(wait: &Awaits, received: i64, now: i64) -> Option<(String, Option<i64>)> {
    let retrying = || Some(("Retrying now…".into(), None));
    let Some(next) = wait.next_ms else {
        return retrying();
    };
    // The server timestamps only give the length. Their epoch need not agree
    // with the app clock used to measure elapsed time and schedule the line.
    let length = next.saturating_sub(wait.since_ms);
    if length < 2_000 {
        return None;
    }
    let elapsed = now.saturating_sub(received).max(0);
    let left = length.saturating_sub(elapsed);
    if left <= 0 {
        return retrying();
    }
    let remaining = (left - 1) / 1_000 + 1;
    let minutes = remaining / 60;
    let seconds = remaining % 60;
    let mut words = match (minutes, seconds) {
        (0, _) => format!("Retrying in {seconds} s."),
        (_, 0) => format!("Retrying in {minutes} min."),
        _ => format!("Retrying in {minutes} min {seconds} s."),
    };
    if let Some(attempt) = wait.attempt.filter(|&n| n >= 2) {
        words.push_str(&format!(" Attempt {attempt}."));
    }
    let next_change = now.max(received).saturating_add((left - 1) % 1_000 + 1);
    Some((words, Some(next_change)))
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/countdown/tests.rs"]
mod tests;
