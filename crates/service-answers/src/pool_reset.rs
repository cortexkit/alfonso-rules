use serde_json::Value;

/// Reads a published account reset as epoch milliseconds and whether the
/// snapshot covers multiple accounts. Pass an explicit JSON null as `Some`:
/// only a missing snapshot or an untimed single-account snapshot can fall
/// back to the failed account's own reset. Pass no fallback to require a
/// timed snapshot. This does not validate the date for a display time zone.
pub fn proved_reset(pool: Option<&Value>, failed_at: Option<i64>) -> Option<(i64, bool)> {
    let Some(pool) = pool else {
        return Some((failed_at?, false));
    };
    let accounts = pool.get("accounts")?.as_u64().filter(|n| *n > 0)?;
    match (pool.get("resetsAtMs"), pool.get("limitWindow")) {
        (Some(at), Some(window)) if !window.as_str()?.trim().is_empty() => {
            Some((at.as_i64()?, accounts > 1))
        }
        (None, None) if accounts == 1 => Some((failed_at?, false)),
        _ => None,
    }
}
