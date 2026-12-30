//! Evidence shared by the chat's button and the outbox's dispatch check.

/// Whether a listed refusal can be submitted to the computer for a guarded retry.
/// This is not proof of non-delivery. Only the original runner can supply that proof.
pub fn allows_listed_retry(
    reason: Option<&str>,
    runner: Option<&str>,
    cause: Option<&str>,
) -> bool {
    let codes = [reason, runner];
    codes != [None, None]
        && cause != Some("session_not_backed_up")
        && codes.into_iter().flatten().all(|code| {
            !code.is_empty()
                && code == code.trim()
                && !matches!(
                    code,
                    "unknown"
                        | "outcome_unknown"
                        | "replaced_send_unproven"
                        | "send_id_reuse"
                        | "host_refused"
                        | "pre_user_unavailable"
                        | "session_not_backed_up"
                )
        })
        && reason != Some("account_selection_refused")
        && (runner != Some("account_selection_refused") || reason == Some("routing_refused"))
}
