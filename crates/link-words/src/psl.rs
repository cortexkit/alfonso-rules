//! Registrable domains and known site endings from Mozilla's Public Suffix
//! List, held as a compact sorted table rather than compiled into thousands
//! of functions, which adds hundreds of kilobytes to a phone app.

include!("psl_table.rs");

const KIND_NORMAL_BIT: u8 = 1;
const KIND_WILDCARD_BIT: u8 = 2;

/// The body bytes of one packed index entry.
fn body_of(entry: u32) -> &'static [u8] {
    let len = (entry & 0x3f) as usize;
    let offset = (entry >> 8) as usize;
    BLOB.as_bytes()
        .get(offset..offset.saturating_add(len))
        .unwrap_or(&[])
}

fn kind_of(entry: u32) -> u32 {
    (entry >> 6) & 0x3
}

/// Bit mask of rule kinds (`1` normal, `2` wildcard `*.`, `4` exception `!`)
/// whose body is exactly `body`.
fn rule_kinds(body: &[u8]) -> u8 {
    let Ok(found) = INDEX.binary_search_by(|entry| body_of(*entry).cmp(body)) else {
        return 0;
    };
    let mut first = found;
    while first > 0 {
        match INDEX.get(first - 1) {
            Some(&entry) if body_of(entry) == body => first -= 1,
            _ => break,
        }
    }
    let mut mask = 0;
    let mut at = first;
    while let Some(&entry) = INDEX.get(at) {
        if body_of(entry) != body {
            break;
        }
        match kind_of(entry) {
            0 => mask |= KIND_NORMAL_BIT,
            1 => mask |= KIND_WILDCARD_BIT,
            _ => {}
        }
        at += 1;
    }
    mask
}

fn ends_on_label(name: &[u8], tail: &[u8]) -> bool {
    if name.len() == tail.len() {
        return name == tail;
    }
    if name.len() < tail.len().saturating_add(1) || !name.ends_with(tail) {
        return false;
    }
    name.get(name.len() - tail.len() - 1) == Some(&b'.')
}

/// The prevailing public suffix of `name` (already lower case, without a
/// trailing dot): its byte length in `name`, and whether an explicit rule of
/// the list matched (`false` means only the implicit `*` rule matched).
fn suffix_info(name: &[u8]) -> (usize, bool) {
    // Only a handful of rules are exceptions: check them once per name rather
    // than on every label of a long name.
    for (full, tail) in EXCEPTIONS {
        if ends_on_label(name, full.as_bytes()) {
            // An exception rule leaves out its leftmost label.
            return (tail.len(), true);
        }
    }

    // No normal or wildcard rule spans more than MAX_MATCHED_LABELS labels, so
    // only the last so many labels can begin a matching rule's suffix. Binary
    // search compares at most 63 bytes a step, so a long label costs no more
    // than a short one.
    let mut labels: [&[u8]; MAX_MATCHED_LABELS] = [&[]; MAX_MATCHED_LABELS];
    let mut count = 0;
    for label in name.rsplit(|&b| b == b'.').take(MAX_MATCHED_LABELS) {
        if let Some(slot) = labels.get_mut(count) {
            *slot = label;
            count += 1;
        }
    }
    let mut lengths = [0usize; MAX_MATCHED_LABELS];
    let mut acc = 0;
    for (i, label) in labels.iter().take(count).enumerate() {
        acc += label.len() + usize::from(i > 0);
        if let Some(slot) = lengths.get_mut(i) {
            *slot = acc;
        }
    }
    // Longest suffix first: the first rule found is the prevailing one.
    for i in (0..count).rev() {
        let suf_len = lengths.get(i).copied().unwrap_or(0);
        let Some(suffix) = name.get(name.len().saturating_sub(suf_len)..) else {
            continue;
        };
        if rule_kinds(suffix) & KIND_NORMAL_BIT != 0 {
            return (suf_len, true);
        }
        let after_first_dot = suffix
            .iter()
            .position(|&b| b == b'.')
            .and_then(|dot| suffix.get(dot + 1..));
        if let Some(rest) = after_first_dot
            && rule_kinds(rest) & KIND_WILDCARD_BIT != 0
        {
            return (suf_len, true);
        }
    }
    // The implicit `*` rule: the last label alone, not a known ending.
    let last_label_len = name
        .iter()
        .rposition(|&b| b == b'.')
        .map_or(name.len(), |dot| name.len() - dot - 1);
    (last_label_len, false)
}

fn domain_str(name: &str) -> Option<&str> {
    let bytes = name.as_bytes();
    let (suffix_len, _) = suffix_info(bytes);
    if suffix_len == 0 || name.len() < suffix_len.saturating_add(2) {
        return None;
    }
    let offset = name.len() - (1 + suffix_len);
    let subdomain = name.get(..offset)?;
    let root_label = subdomain.rsplit('.').next()?;
    let registrable_len = root_label.len() + 1 + suffix_len;
    let start = name.len().checked_sub(registrable_len)?;
    std::str::from_utf8(bytes.get(start..)?).ok()
}

/// The registrable domain `name` belongs to, by the Public Suffix List:
/// `example.com` for `api.example.com`. None for a name that is itself
/// a public suffix (`co.uk`, `github.io`).
pub(crate) fn registrable(name: &str) -> Option<String> {
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    domain_str(&name).map(str::to_owned)
}

/// Whether `name` ends as a site's can: with an ending of the Public Suffix
/// List, not one that only looks like it (`order.amount`).
pub(crate) fn known_name(name: &str) -> bool {
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    let (len, known) = suffix_info(name.as_bytes());
    len > 0 && known
}

#[cfg(test)]
mod tests;
