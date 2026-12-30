//! Read only the fields of the list that this page understands.

use serde_json::Value;

use crate::{Coverage, Kept, Kind, address::Rule};

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Website {
    Api(Rule),
    Login(String),
}

impl Website {
    pub(crate) fn shown(&self) -> String {
        match self {
            Self::Api(rule) => format!("{}{}", rule.address(), rule.path),
            Self::Login(origin) => origin.strip_prefix("https://").unwrap_or(origin).into(),
        }
    }

    pub(crate) fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Login(left), Self::Login(right)) => origin_key(left) == origin_key(right),
            _ => self == other,
        }
    }
}

fn origin_key(origin: &str) -> &str {
    origin.strip_suffix(":443").unwrap_or(origin)
}

pub(crate) fn same_websites(left: &[Website], right: &[Website]) -> bool {
    left.len() == right.len() && left.iter().all(|l| right.iter().any(|r| l.same(r)))
}

pub(crate) fn max_websites(kind: Kind) -> usize {
    match kind {
        Kind::ApiKey => 8,
        Kind::Login => 4,
    }
}

#[derive(Clone)]
pub(crate) struct Basis {
    pub incarnation: String,
    pub revision: u64,
    pub websites: Vec<Website>,
}

impl Basis {
    pub fn differs(&self, other: &Self) -> bool {
        self.incarnation != other.incarnation
            || self.revision != other.revision
            || !same_websites(&self.websites, &other.websites)
    }
}

pub(crate) struct Row {
    pub basis: Basis,
    pub kind: Kind,
    pub location: Option<String>,
    pub items: Option<Vec<Item>>,
    pub local: bool,
    pub awaits: Option<Option<String>>,
    pub behind: Vec<Option<String>>,
    pub conflict: bool,
    pub kept: Kept,
    pub coverage: Vec<Coverage>,
}

impl Row {
    pub fn read(raw: &Value, name: &str) -> Option<Self> {
        if raw["name"].as_str()? != name {
            return None;
        }
        let kind = match raw["kind"].as_str()? {
            "agent_api_key" => Kind::ApiKey,
            "site_login" => Kind::Login,
            _ => return None,
        };
        let basis = Basis {
            incarnation: hex_id(&raw["incarnation"])?.into(),
            revision: positive(&raw["revision"])?,
            websites: websites(raw, kind)?,
        };
        if basis.websites.is_empty() || basis.websites.len() > max_websites(kind) {
            return None;
        }
        if basis
            .websites
            .iter()
            .enumerate()
            .any(|(i, site)| basis.websites[..i].iter().any(|before| before.same(site)))
        {
            return None;
        }
        let location = match kind {
            Kind::ApiKey => Some(text(&raw["location"])?.into()),
            Kind::Login => None,
        };
        let items = match raw.get("sync") {
            Some(sync) => Some(reviewed(&sync["items"])?),
            None => None,
        };
        let kept = &raw["edit_keeps"];
        Some(Self {
            basis,
            kind,
            location,
            items,
            local: raw["this_computer_only"].as_bool() == Some(true),
            awaits: raw.get("awaits").map(computer_name),
            behind: raw["behind"]
                .as_array()
                .into_iter()
                .flatten()
                .map(computer_name)
                .collect(),
            conflict: raw
                .get("sync_conflict")
                .is_some_and(|conflict| !conflict.is_null()),
            kept: Kept {
                permissions: kept["permissions"].as_u64().unwrap_or_default(),
                automations: kept["automations"].as_u64().unwrap_or_default(),
                at_least: kept["at_least"].as_bool() == Some(true),
            },
            coverage: ["grants", "flow_grants", "fleet_grants"]
                .into_iter()
                .flat_map(|list| raw[list].as_array().into_iter().flatten())
                .filter_map(|grant| covered(grant, kind))
                .collect(),
        })
    }
}

fn websites(raw: &Value, kind: Kind) -> Option<Vec<Website>> {
    match kind {
        Kind::ApiKey => match raw.get("rules") {
            Some(rules) => rules.as_array()?.iter().map(read_rule).collect(),
            None => Some(vec![read_rule(raw)?]),
        },
        Kind::Login => match raw.get("origins") {
            Some(origins) => origins.as_array()?.iter().map(read_origin).collect(),
            None => Some(vec![read_origin(&raw["origin"])?]),
        },
    }
}

fn read_rule(raw: &Value) -> Option<Website> {
    let path = match raw.get("path_prefix") {
        None | Some(Value::Null) => "",
        Some(path) => path.as_str()?,
    };
    let port = match raw.get("port") {
        None => None,
        Some(port) => Some(u16::try_from(positive(port)?).ok()?).filter(|port| *port != 443),
    };
    // A saved rule can predate today's address checks. Do not validate it as a new rule.
    Some(Website::Api(Rule {
        host: text(&raw["host"])?.into(),
        path: path.into(),
        port,
    }))
}

fn read_origin(raw: &Value) -> Option<Website> {
    let origin = text(raw)?;
    origin
        .strip_prefix("https://")
        .filter(|host| !host.is_empty())?;
    Some(Website::Login(origin.into()))
}

fn covered(grant: &Value, kind: Kind) -> Option<Coverage> {
    let covers = grant.get("covers")?;
    let addresses: Vec<_> = match kind {
        Kind::ApiKey => covers["rules"]
            .as_array()?
            .iter()
            .map(read_rule)
            .collect::<Option<_>>()?,
        Kind::Login => covers["origins"]
            .as_array()?
            .iter()
            .map(read_origin)
            .collect::<Option<_>>()?,
    };
    if addresses.is_empty() && covers.get("unconfirmed").is_some() {
        return None;
    }
    Some(Coverage {
        permission: text(&grant["grant_id"])?.into(),
        websites: addresses.iter().map(Website::shown).collect(),
    })
}

#[derive(Clone, PartialEq, Eq, serde::Serialize)]
pub(crate) struct Item {
    pub item_id: String,
    pub version: u64,
}

fn reviewed(raw: &Value) -> Option<Vec<Item>> {
    let raw = raw.as_array()?;
    if raw.is_empty() || raw.len() > 256 {
        return None;
    }
    let mut items: Vec<_> = raw
        .iter()
        .map(|one| {
            Some(Item {
                item_id: hex_id(&one["item_id"])?.into(),
                version: positive(&one["version"])?,
            })
        })
        .collect::<Option<_>>()?;
    items.sort_unstable_by(|a, b| a.item_id.cmp(&b.item_id));
    if items
        .windows(2)
        .any(|pair| pair[0].item_id == pair[1].item_id)
    {
        return None;
    }
    Some(items)
}

pub(crate) fn hex_id(raw: &Value) -> Option<&str> {
    raw.as_str().filter(|s| is_hex_id(s))
}

pub(crate) fn is_hex_id(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(crate) fn positive(raw: &Value) -> Option<u64> {
    raw.as_u64().filter(|n| *n > 0)
}

pub(crate) fn computer_name(raw: &Value) -> Option<String> {
    text(&raw["name"]).map(str::to_owned)
}

fn text(raw: &Value) -> Option<&str> {
    raw.as_str().filter(|s| !s.trim().is_empty())
}
