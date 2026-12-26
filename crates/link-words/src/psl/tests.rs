use std::collections::{BTreeMap, BTreeSet};

use super::{BLOB, EXCEPTIONS, INDEX, MAX_MATCHED_LABELS, known_name, registrable};

mod table_gen {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/psl_table.rs"));
}

const DAT: &str = include_str!("../../public_suffix_list.dat");

/// The 25 domain names on which `psl` 2.1.284 disagrees with the rules of
/// `public_suffix_list.dat` (version `2026-12-23_14-22-00_UTC`). Each of them
/// has both `*.<base>` and `*.<label>.<base>` in the list, so `<label>.<base>`
/// is a public suffix of its own, but `psl`'s generated lookup drops the outer
/// wildcard and falls back to a higher rule.
const PSL_NESTED_WILDCARD_BUGS: [&str; 25] = [
    "ap-north-1.r.cloud.int.apple",
    "ap-south-1.r.cloud.int.apple",
    "ap-south-2.r.cloud.int.apple",
    "eu-central-1.r.cloud.int.apple",
    "eu-north-1.r.cloud.int.apple",
    "ex.futurecms.at",
    "in.futurecms.at",
    "mtls.run.app",
    "oci.customer-oci.com",
    "ocp.customer-oci.com",
    "ocs.customer-oci.com",
    "privatelink.snowflake.app",
    "r.cloud.int.apple",
    "shared.atlassian-3p-us-gov-mod.com",
    "shared.atlassian-3p.com",
    "shared.atlassian-isolated-3p.com",
    "svc.firenet.ch",
    "teams.replit.dev",
    "us-central-1.r.cloud.int.apple",
    "us-central-2.r.cloud.int.apple",
    "us-east-1.r.cloud.int.apple",
    "us-east-2.r.cloud.int.apple",
    "us-west-1.r.cloud.int.apple",
    "us-west-2.r.cloud.int.apple",
    "us-west-3.r.cloud.int.apple",
];

#[derive(Default)]
struct ListRules {
    /// Maps each rule body (without `*.` or `!`) to its kind numbers:
    /// 0 normal, 1 wildcard, 2 exception.
    kinds: BTreeMap<Vec<u8>, BTreeSet<u32>>,
}

fn parse_list(dat: &str) -> ListRules {
    let mut rules = ListRules::default();
    for line in dat.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        let (kind, body) = if let Some(rest) = line.strip_prefix("*.") {
            (1, rest)
        } else if let Some(rest) = line.strip_prefix('!') {
            (2, rest)
        } else {
            (0, line)
        };
        rules
            .kinds
            .entry(body.as_bytes().to_vec())
            .or_default()
            .insert(kind);
    }
    rules
}

/// Straightforward reading of the Public Suffix List rules on `.dat` labels,
/// independent of the packed table and its lookup.
fn spec_suffix(rules: &ListRules, normalized: &str) -> Option<(String, bool)> {
    if normalized.is_empty() {
        return None;
    }
    let labels: Vec<&str> = normalized.split('.').collect();
    let n = labels.len();
    let has = |kind: u32, s: &str| {
        rules
            .kinds
            .get(s.as_bytes())
            .is_some_and(|kinds| kinds.contains(&kind))
    };
    for i in 0..n {
        let s = labels[i..].join(".");
        if has(2, &s) {
            let suffix = if i + 1 < n {
                labels[i + 1..].join(".")
            } else {
                String::new()
            };
            return Some((suffix, true));
        }
    }
    for i in 0..n {
        let s = labels[i..].join(".");
        if has(0, &s) || (i + 1 < n && has(1, &labels[i + 1..].join("."))) {
            return Some((s, true));
        }
    }
    Some((labels[n - 1].to_owned(), false))
}

fn spec_oracle(rules: &ListRules, name: &str) -> (bool, Option<String>) {
    let normalized = name.trim_end_matches('.').to_ascii_lowercase();
    let Some((suffix, known)) = spec_suffix(rules, &normalized) else {
        return (false, None);
    };
    let suffix_len = suffix.len();
    let known_name = suffix_len > 0 && known;
    if suffix_len == 0 || normalized.len() < suffix_len + 2 {
        return (known_name, None);
    }
    let offset = normalized.len() - (1 + suffix_len);
    let Some(subdomain) = normalized.get(..offset) else {
        return (known_name, None);
    };
    let root = subdomain.rsplit('.').next().unwrap_or("");
    let domain = format!("{root}.{suffix}");
    (known_name, Some(domain))
}

#[test]
fn list_file_keeps_its_version_and_mpl_licence_and_table_is_current() {
    assert!(DAT.contains("// VERSION: "));
    assert!(DAT.contains("Mozilla Public"));
    assert!(DAT.contains("License, v. 2.0"));
    assert!(DAT.contains("https://mozilla.org/MPL/2.0/"));

    let generated = table_gen::generate(DAT).expect("committed list generates");
    assert_eq!(
        generated,
        include_str!("../psl_table.rs"),
        "src/psl_table.rs is stale: run cargo run -p link-words --example make_table"
    );
}

#[test]
fn packed_entries_decode_to_exactly_the_rules_in_the_list_file() {
    let expected = parse_list(DAT);
    let mut actual: BTreeMap<Vec<u8>, BTreeSet<u32>> = BTreeMap::new();
    let bytes = BLOB.as_bytes();

    let mut previous: Option<&[u8]> = None;
    for &entry in INDEX {
        let len = (entry & 0x3f) as usize;
        let offset = (entry >> 8) as usize;
        let kind = (entry >> 6) & 0x3;
        assert!(kind <= 2, "unknown kind {kind}");
        let body = bytes
            .get(offset..offset + len)
            .expect("entry lies inside pool");
        assert!(!body.is_empty());
        if let Some(prev) = previous {
            assert!(prev <= body, "index is sorted by body bytes");
        }
        previous = Some(body);
        actual.entry(body.to_vec()).or_default().insert(kind);
    }
    assert_eq!(actual, expected.kinds);

    // The constants that bound lookup agree with an independent count.
    let mut max_labels = 1;
    let mut exceptions = Vec::new();
    for (body, kinds) in &expected.kinds {
        let text = String::from_utf8(body.clone()).unwrap();
        let labels = body.iter().filter(|&&b| b == b'.').count() + 1;
        if kinds.contains(&0) || kinds.contains(&2) {
            max_labels = max_labels.max(labels);
        }
        if kinds.contains(&1) {
            max_labels = max_labels.max(labels + 1);
        }
        if kinds.contains(&2) {
            let tail = text
                .split_once('.')
                .map(|(_, t)| t)
                .unwrap_or("")
                .to_owned();
            exceptions.push((text, tail));
        }
    }
    exceptions.sort();
    assert_eq!(MAX_MATCHED_LABELS, max_labels);
    let mut table_exceptions: Vec<(String, String)> = EXCEPTIONS
        .iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect();
    table_exceptions.sort();
    assert_eq!(table_exceptions, exceptions);
}

#[test]
fn table_agrees_with_list_rules_and_psl_everywhere_but_its_25_wildcard_bugs() {
    let rules = parse_list(DAT);
    let mut checked = 0;
    let mut bug_names_seen = BTreeSet::new();
    let mut labels_pool: BTreeSet<String> = BTreeSet::new();

    let mut check = |name: &str| {
        let (want_known, want_domain) = spec_oracle(&rules, name);
        assert_eq!(
            known_name(name),
            want_known,
            "known_name differs from list file rules for {name:?}"
        );
        assert_eq!(
            registrable(name),
            want_domain,
            "registrable differs from list file rules for {name:?}"
        );

        let normalized = name.trim_end_matches('.').to_ascii_lowercase();
        if PSL_NESTED_WILDCARD_BUGS.contains(&normalized.as_str()) {
            bug_names_seen.insert(normalized.clone());
            // Pin the psl 2.1.284 bug: this suffix is in the list as a public
            // suffix itself (registrable domain None), while psl 2.1.284
            // returns Some(domain). When psl fixes its code generator, this
            // assertion fails and PSL_NESTED_WILDCARD_BUGS can be removed.
            assert!(
                psl::domain_str(&normalized).is_some(),
                "psl now agrees with the list on {normalized:?}; remove it from PSL_NESTED_WILDCARD_BUGS"
            );
        } else {
            let psl_known = psl::suffix(normalized.as_bytes()).is_some_and(|s| s.is_known());
            let psl_domain = psl::domain_str(&normalized).map(str::to_owned);
            assert_eq!(known_name(name), psl_known, "psl known_name for {name:?}");
            assert_eq!(
                registrable(name),
                psl_domain,
                "psl registrable for {name:?}"
            );
        }
        checked += 1;
    };

    for line in DAT.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        let body = line
            .strip_prefix("*.")
            .or_else(|| line.strip_prefix('!'))
            .unwrap_or(line);
        for label in body.split('.') {
            labels_pool.insert(label.to_owned());
        }
        for candidate in [
            body.to_owned(),
            line.to_owned(),
            format!("a.{body}"),
            format!("www.{body}"),
            format!("a.b.{body}"),
            format!("{body}."),
            format!("{body}.com"),
            body.to_ascii_uppercase(),
            format!("{}.", body.to_ascii_uppercase()),
        ] {
            check(&candidate);
        }
    }
    for bug in PSL_NESTED_WILDCARD_BUGS {
        check(bug);
        check(&bug.to_ascii_uppercase());
        check(&format!("{bug}."));
        check(&format!("https.{bug}"));
    }

    for tricky in [
        "",
        ".",
        "..",
        "...",
        ".ck",
        ".com",
        "..ck",
        "a..ck",
        "a..com",
        "a...ck",
        "ck",
        "www.ck",
        "a.www.ck",
        "a.b.www.ck",
        "notwww.ck",
        "foo.www.ck.",
        "city.kawasaki.jp",
        "www.city.kawasaki.jp",
        "kawasaki.jp",
        "co.uk",
        ".co.uk",
        "github.io",
        "order.amount",
        "localhost",
        "192.0.2.1",
        "a.192.0.2.1",
        "[::1]",
        "xn--80a.example.com",
        "食狮.公司.cn",
        "aéroport.ci",
        "é.ck",
        "公司.cn",
        "a\u{0}.com",
        "a b.com",
        "github.com%2eevil.com",
        "EXAMPLE.COM.",
    ] {
        check(tricky);
    }

    // Deterministic pseudo-random combinations of real and made-up labels.
    let labels: Vec<&str> = labels_pool
        .iter()
        .map(String::as_str)
        .chain([
            "", "a", "www", "ck", "jp", "co", "uk", "com", "github", "io", "xn--80a", "公司", "-",
            "a_b",
        ])
        .collect();
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..30_000 {
        let count = (next() % 6) + 1;
        let mut parts = Vec::new();
        for _ in 0..count {
            parts.push(labels[(next() as usize) % labels.len()]);
        }
        let mut name = parts.join(".");
        if next() % 4 == 0 {
            name.push('.');
        }
        check(&name);
    }
    assert_eq!(bug_names_seen.len(), PSL_NESTED_WILDCARD_BUGS.len());
    assert!(checked > 120_000, "checked {checked} names");
}
