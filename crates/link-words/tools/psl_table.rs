// Generator of src/psl_table.rs from public_suffix_list.dat.
//
// The table holds every rule's body (the rule without a leading `*.` or `!`)
// once, sorted by bytes, plus one packed u32 per rule:
// bits 0..=5 body length (at most 63), bits 6..=7 kind (0 normal, 1 wildcard,
// 2 exception), bits 8..=31 byte offset of the body in the concatenated pool.

use std::fmt::Write as _;

const KIND_NORMAL: u32 = 0;
const KIND_WILDCARD: u32 = 1;
const KIND_EXCEPTION: u32 = 2;

fn push_escaped(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c if c.is_control() => {
                let _ = write!(out, "\\u{{{:x}}}", c as u32);
            }
            c => out.push(c),
        }
    }
}

/// Builds the Rust source of `src/psl_table.rs` from the text of Mozilla's
/// `public_suffix_list.dat`. Returns an error if a rule or the pool is too
/// large for the packed representation, or no version header is present.
pub fn generate(dat: &str) -> Result<String, String> {
    let version = dat
        .lines()
        .find_map(|line| line.trim().strip_prefix("// VERSION:"))
        .map(str::trim)
        .ok_or_else(|| "public_suffix_list.dat has no // VERSION: header".to_owned())?;
    if !dat.contains("https://mozilla.org/MPL/2.0/") {
        return Err("public_suffix_list.dat has no MPL 2.0 licence notice".to_owned());
    }

    let mut entries: Vec<(Vec<u8>, u32)> = Vec::new();
    for line in dat.lines() {
        let rule = line.trim();
        if rule.is_empty() || rule.starts_with("//") {
            continue;
        }
        let (kind, body) = if let Some(rest) = rule.strip_prefix("*.") {
            (KIND_WILDCARD, rest)
        } else if let Some(rest) = rule.strip_prefix('!') {
            (KIND_EXCEPTION, rest)
        } else {
            (KIND_NORMAL, rule)
        };
        if body.is_empty() {
            return Err(format!("empty rule body in {rule:?}"));
        }
        entries.push((body.as_bytes().to_vec(), kind));
    }
    entries.sort();
    entries.dedup();

    let mut pool = String::new();
    let mut packed: Vec<u32> = Vec::with_capacity(entries.len());
    for (body, kind) in &entries {
        if body.len() > 63 {
            return Err(format!("rule body of {} bytes exceeds 63", body.len()));
        }
        if pool.len() >= (1 << 24) {
            return Err("rule pool exceeds 16 MiB".to_owned());
        }
        let offset = (pool.len() as u32) << 8;
        packed.push(offset | (kind << 6) | (body.len() as u32));
        pool.push_str(std::str::from_utf8(body).map_err(|e| e.to_string())?);
    }

    let mut chunks: Vec<&str> = Vec::new();
    let mut chunk_start = 0;
    for (at, _) in pool.char_indices() {
        if at - chunk_start >= 88 {
            if let Some(part) = pool.get(chunk_start..at) {
                chunks.push(part);
            }
            chunk_start = at;
        }
    }
    if let Some(part) = pool.get(chunk_start..)
        && !part.is_empty()
    {
        chunks.push(part);
    }

    let mut max_matched_labels = 1usize;
    for (body, kind) in &entries {
        let labels = body.iter().filter(|&&b| b == b'.').count() + 1;
        let matched = if *kind == KIND_WILDCARD {
            labels + 1
        } else {
            labels
        };
        max_matched_labels = max_matched_labels.max(matched);
    }
    let exceptions: Vec<(String, String)> = entries
        .iter()
        .filter(|(_, kind)| *kind == KIND_EXCEPTION)
        .map(|(body, _)| {
            let text = String::from_utf8_lossy(body).into_owned();
            let tail = text.split_once('.').map_or("", |(_, t)| t).to_owned();
            (text, tail)
        })
        .collect();

    let mut out = String::with_capacity(pool.len() + packed.len() * 8 + 1200);
    out.push_str(
        "// Generated from ../public_suffix_list.dat by tools/psl_table.rs. Do not edit by hand.\n\
         // Regenerate with: cargo run -p link-words --example make_table\n\
         // Source list licence: Mozilla Public License, version 2.0 (MPL 2.0),\n\
         // https://mozilla.org/MPL/2.0/.\n\
         // List version: ",
    );
    out.push_str(version);
    out.push_str("\n\n");

    out.push_str("pub(crate) const BLOB: &str = concat!(\n");
    for part in chunks {
        out.push_str("    \"");
        push_escaped(&mut out, part);
        out.push_str("\",\n");
    }
    out.push_str(");\n\n");

    out.push_str("pub(crate) static INDEX: &[u32] = &[\n");
    for chunk in packed.chunks(6) {
        out.push_str("    ");
        for value in chunk {
            let _ = write!(out, "0x{value:08x}, ");
        }
        out.push('\n');
    }
    out.push_str("];\n\n");

    let _ = writeln!(
        out,
        "pub(crate) const MAX_MATCHED_LABELS: usize = {max_matched_labels};\n"
    );
    out.push_str("pub(crate) static EXCEPTIONS: &[(&str, &str)] = &[\n");
    for (full, tail) in &exceptions {
        let _ = writeln!(out, "    (\"{full}\", \"{tail}\"),");
    }
    out.push_str("];\n");
    Ok(out)
}
