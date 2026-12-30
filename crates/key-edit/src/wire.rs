//! The app supplies the sealed material; the request and its associated data agree on everything else.

use serde_json::{Value, json};

use crate::{
    IdInput, Material,
    row::{Row, Website},
};

pub(crate) fn scope_request(id: &str, name: &str, row: &Row, websites: &[Website]) -> Value {
    let mut body = replaces(row);
    body["edit_id"] = json!(id);
    body["name"] = json!(name);
    body["scope"] = scope(websites);
    body
}

pub(crate) fn deposit(
    id: &str,
    member: &str,
    name: &str,
    row: &Row,
) -> (Value, Value, Vec<u8>, Material) {
    let mut sites: Vec<_> = row.basis.websites.iter().collect();
    sites.sort_unstable_by(|a, b| match (a, b) {
        (Website::Api(a), Website::Api(b)) => (&a.host, &a.path, a.port.unwrap_or(443)).cmp(&(
            &b.host,
            &b.path,
            b.port.unwrap_or(443),
        )),
        (Website::Login(a), Website::Login(b)) => a.cmp(b),
        _ => std::cmp::Ordering::Equal,
    });
    let mut fields = scope_of(&sites);
    let (kind, material) = if let Some(location) = &row.location {
        fields["location"] = json!(location);
        ("agent_api_key", Material::ApiKeyTrimAscii)
    } else {
        (
            "site_login",
            Material::Login {
                username: "",
                codes_address: "",
            },
        )
    };
    fields["deposit_id"] = json!(id);
    fields["member_id"] = json!(member);
    fields["name"] = json!(name);
    fields["kind"] = json!(kind);

    let mut aad = Vec::new();
    let mut push = |field: &str| {
        aad.extend_from_slice(&(field.len() as u64).to_le_bytes());
        aad.extend_from_slice(field.as_bytes());
    };
    push("claustrum/secret-deposit-replace/v1");
    let extended = fields.get("rules").is_some() || fields.get("origins").is_some();
    push(if extended {
        "ck-secret-deposit-aad/v2"
    } else {
        "ck-secret-deposit-aad/v1"
    });
    for field in [id, member, name, kind] {
        push(field);
    }
    if extended {
        push(&sites.len().to_string());
    }
    for site in sites {
        match site {
            Website::Api(rule) => {
                push(&rule.host);
                push(&rule.path);
                if let Some(port) = rule.port {
                    push(&port.to_string());
                }
            }
            Website::Login(origin) => push(origin),
        }
    }
    if let Some(location) = &row.location {
        push(location);
    }
    push(&row.basis.incarnation);
    push(&row.basis.revision.to_string());
    let items = row.items.as_deref().unwrap_or_default();
    push(&items.len().to_string());
    for item in items {
        push(&item.item_id);
        push(&item.version.to_string());
    }
    (fields, replaces(row), aad, material)
}

fn replaces(row: &Row) -> Value {
    let mut object = json!({"incarnation": row.basis.incarnation, "revision": row.basis.revision});
    if let Some(items) = &row.items {
        object["items"] = json!(items);
    }
    object
}

fn scope(websites: &[Website]) -> Value {
    scope_of(&websites.iter().collect::<Vec<_>>())
}

fn scope_of(websites: &[&Website]) -> Value {
    match websites {
        [Website::Api(rule)] if rule.port.is_none() && !rule.host.starts_with("*.") => {
            rule_fields(rule)
        }
        [Website::Login(origin)] => json!({"origin": origin}),
        [Website::Login(_), ..] => json!({"origins": websites.iter().filter_map(|site| match site {
            Website::Login(origin) => Some(origin), _ => None,
        }).collect::<Vec<_>>()}),
        _ => json!({"rules": websites.iter().filter_map(|site| match site {
            Website::Api(rule) => Some(rule_fields(rule)), _ => None,
        }).collect::<Vec<_>>()}),
    }
}

fn rule_fields(rule: &crate::address::Rule) -> Value {
    let mut fields = json!({"host": rule.host});
    if !rule.path.is_empty() {
        fields["path_prefix"] = json!(rule.path);
    }
    if let Some(port) = rule.port {
        fields["port"] = json!(port);
    }
    fields
}

// Monotonic within the page even if the app repeats entropy or the clock goes backward.
pub(crate) fn id(input: IdInput, previous: Option<u128>) -> Option<(u128, String)> {
    if input.unix_ms >= 1 << 48 {
        return None;
    }
    let mut bytes = [0; 16];
    bytes[..6].copy_from_slice(&input.unix_ms.to_be_bytes()[2..]);
    bytes[6..].copy_from_slice(&input.random);
    let mut n = u128::from_be_bytes(bytes);
    if let Some(previous) = previous
        && n <= previous
    {
        n = previous.checked_add(1)?;
    }
    let alphabet = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let text = (0..26)
        .rev()
        .map(|i| char::from(alphabet[((n >> (i * 5)) & 31) as usize]))
        .collect();
    Some((n, text))
}
