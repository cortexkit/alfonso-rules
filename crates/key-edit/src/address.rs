//! Where a secret may go: from what somebody has pasted to what the vault takes.
//!
//! Nobody types an address. They copy it somewhere, with `https://` in front and a `/` at the end, and it means the same
//! without. So it's cleaned, and the field shows the result. Only what really can't be used is said to be wrong.
//!
//! The vault's rules decide which cleaned addresses can be used. The field only interprets pasted text and explains a refusal.

use std::{fmt, net::IpAddr};

use secret_rules::scope::{DEFAULT_PORT, ScopeRefusal, SecretScope};
use serde_json::json;

/// What is wrong with an address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressTrouble {
    /// There's a space or a line break inside.
    Space,
    /// It begins with `http://`. A secret is never sent without encryption.
    NotSecure,
    /// It begins with another scheme.
    OtherScheme,
    /// It has a user name in it.
    UserName,
    /// It has a question mark in it.
    Question,
    /// It has a `#` in it.
    Fragment,
    /// It isn't the name of a computer in the internet.
    NotAName,
    /// It's too long.
    TooLong,
    /// A `*` stands only in front, for one name: `*.example.com`. A login has none at all.
    Star,
    /// Everybody can have an address below this one, for example `*.github.io`.
    PublicDomain,
    /// There's no such port.
    Port,
    /// A login counts only for the usual port.
    NoPortHere,
    /// This vault can't keep a key for a port yet.
    NoPortsYet,
    /// Here only a name can be used, not a number.
    UseTheName,
    /// It's a number, and not written in the one way that means the same to every program.
    NumberForm,
    /// It's the number of the computer itself, or of nobody in particular.
    NumberRefused,
    /// It's there twice.
    Twice,
}

/// What is wrong with a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathTrouble {
    /// There's a space or a line break inside.
    Space,
    /// It has a question mark or a `#` in it.
    Question,
    /// It holds something that no path has, or `.` and `..`.
    Form,
    /// It's too long.
    TooLong,
}

/// One place that a key may be sent to.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rule {
    /// As the vault writes it: an IPv6 address without brackets.
    pub host: String,
    /// Empty for every path.
    pub path: String,
    /// The usual one, if there's none.
    pub port: Option<u16>,
}

impl fmt::Debug for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Rule(..)")
    }
}

impl Rule {
    /// Whether this rule names an IP address rather than a DNS name.
    pub fn is_number(&self) -> bool {
        self.host.parse::<IpAddr>().is_ok()
    }

    /// What a person reads. An IPv6 address stands in brackets, because it has colons of its own.
    pub fn address(&self) -> String {
        let host = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        match self.port {
            Some(port) => format!("{host}:{port}"),
            None => host,
        }
    }
}

/// An address, cleaned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cleaned {
    /// The rule in the form the vault takes.
    pub rule: Rule,
    /// There was a path in it, or at least a `/`.
    pub has_path: bool,
}

/// Cleans the address for a key. `None` if there's nothing in the field. `is_new` says that the vault takes ports and numbers.
pub fn clean(text: &str, is_new: bool) -> Option<Result<Cleaned, AddressTrouble>> {
    let parts = Parts::of(text)?;
    Some(parts.and_then(|parts| {
        if parts.rest.contains('#') {
            return Err(AddressTrouble::Fragment);
        }
        let (host, port) = host_and_port(parts.authority)?;
        let path = clean_path(parts.rest).unwrap_or(Ok(String::new()));
        let path = path.map_err(|why| match why {
            PathTrouble::TooLong => AddressTrouble::TooLong,
            _ => AddressTrouble::NotAName,
        })?;
        let rule = Rule { host, path, port };
        entry(&rule, is_new)?;
        Ok(Cleaned {
            rule,
            has_path: !parts.rest.is_empty(),
        })
    }))
}

/// Cleans the address of a website with a login. It counts for the whole site, so a path that came along is left out.
pub fn clean_site(text: &str) -> Option<Result<String, AddressTrouble>> {
    let parts = Parts::of(text)?;
    Some(parts.and_then(|parts| {
        let (host, port) = host_and_port(parts.authority)?;
        if host.contains('*') {
            return Err(AddressTrouble::Star);
        }
        if is_a_number(&host) {
            return Err(AddressTrouble::UseTheName);
        }
        if port.is_some() {
            return Err(AddressTrouble::NoPortHere);
        }
        name(&host, None)?;
        Ok(format!("https://{host}"))
    }))
}

/// Cleans a path. `None` if it means every path.
pub fn clean_path(text: &str) -> Option<Result<String, PathTrouble>> {
    let text = text.trim();
    let path = text.trim_end_matches('/');
    if path.is_empty() {
        return None;
    }
    if path.contains(|one: char| one.is_whitespace() || one.is_control()) {
        return Some(Err(PathTrouble::Space));
    }
    if path.contains(['?', '#']) {
        return Some(Err(PathTrouble::Question));
    }
    let path = match path.starts_with('/') {
        true => path.to_owned(),
        false => format!("/{path}"),
    };
    let checked = parse(json!({"host": "a.test", "path_prefix": path}));
    Some(match checked {
        Ok(()) => Ok(path),
        Err(ScopeRefusal::LimitExceeded) => Err(PathTrouble::TooLong),
        Err(ScopeRefusal::InvalidParams) => Err(PathTrouble::Form),
    })
}

struct Parts<'a> {
    authority: &'a str,
    /// From the first `/` or `#` on.
    rest: &'a str,
}

impl<'a> Parts<'a> {
    fn of(text: &'a str) -> Option<Result<Self, AddressTrouble>> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        Some(Self::split(text))
    }

    fn split(text: &'a str) -> Result<Self, AddressTrouble> {
        if text.contains(|one: char| one.is_whitespace() || one.is_control()) {
            return Err(AddressTrouble::Space);
        }
        let text = match text.split_once("://") {
            Some((scheme, rest)) if scheme.eq_ignore_ascii_case("https") => rest,
            Some((scheme, _)) if scheme.eq_ignore_ascii_case("http") => {
                return Err(AddressTrouble::NotSecure);
            }
            Some(_) => return Err(AddressTrouble::OtherScheme),
            None => text,
        };
        if text.contains('?') {
            return Err(AddressTrouble::Question);
        }
        let end = text.find(['/', '#']).unwrap_or(text.len());
        let (authority, rest) = text.split_at(end);
        if authority.contains('@') {
            return Err(AddressTrouble::UserName);
        }
        Ok(Self { authority, rest })
    }
}

/// The host in small letters and without brackets, and the port if it isn't the usual one.
fn host_and_port(authority: &str) -> Result<(String, Option<u16>), AddressTrouble> {
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        let (host, after) = rest.split_once(']').ok_or(AddressTrouble::NumberForm)?;
        // Only an IPv6 address stands in brackets.
        if !host.contains(':') {
            return Err(AddressTrouble::NumberForm);
        }
        let port = match after {
            "" => None,
            after => Some(after.strip_prefix(':').ok_or(AddressTrouble::Port)?),
        };
        (host, port)
    } else if authority.matches(':').count() > 1 {
        (authority, None)
    } else {
        match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        }
    };
    let port = match port {
        None => None,
        Some(digits) => {
            let is_digits =
                (1..=5).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit());
            let port = (digits.parse::<u16>().ok()).filter(|port| is_digits && *port != 0);
            Some(port.ok_or(AddressTrouble::Port)?).filter(|port| *port != DEFAULT_PORT)
        }
    };
    let host = host.to_lowercase();
    let host = match host.strip_suffix('.') {
        // The dot at the end of a name says nothing. A number has none.
        Some(name) if !is_a_number(name) => name.to_owned(),
        _ => host,
    };
    Ok((in_ascii(&host)?, port))
}

/// Writes `bücher.example` as the internet does: `xn--bcher-kva.example`. The field shows it that way, so that a letter from
/// another alphabet that only looks like an "a" is seen.
fn in_ascii(host: &str) -> Result<String, AddressTrouble> {
    if host.is_ascii() {
        return Ok(host.to_owned());
    }
    let (star, name) = match host.strip_prefix("*.") {
        Some(name) => ("*.", name),
        None => ("", host),
    };
    let name = idna::domain_to_ascii(name).map_err(|_| AddressTrouble::NotAName)?;
    if is_a_number(&name) {
        // Digits of another alphabet.
        return Err(AddressTrouble::NumberForm);
    }
    Ok(format!("{star}{name}"))
}

/// Checks one place as the vault would.
pub fn entry(rule: &Rule, is_new: bool) -> Result<(), AddressTrouble> {
    let base = rule.host.strip_prefix("*.");
    if let Some(base) = base
        && is_a_number(base)
    {
        return Err(AddressTrouble::Star);
    }
    if is_a_number(&rule.host) {
        if !is_new {
            return Err(AddressTrouble::UseTheName);
        }
        number(&rule.host, rule.port)?;
    } else if rule.port.is_some() && !is_new {
        name(base.unwrap_or(&rule.host), None)?;
        return Err(AddressTrouble::NoPortsYet);
    } else if let Some(base) = base {
        name(base, None)?;
        let fields = host_fields(&rule.host, rule.port);
        parse(json!({"rules": [fields]})).map_err(|why| match why {
            ScopeRefusal::LimitExceeded => AddressTrouble::TooLong,
            // The name below the star is a good one. So this is all that is left.
            ScopeRefusal::InvalidParams => AddressTrouble::PublicDomain,
        })?;
    } else {
        name(&rule.host, rule.port)?;
    }
    if !rule.path.is_empty() {
        parse(json!({"host": "a.test", "path_prefix": rule.path}))
            .map_err(|_| AddressTrouble::NotAName)?;
    }
    Ok(())
}

fn name(host: &str, port: Option<u16>) -> Result<(), AddressTrouble> {
    if host.contains('*') {
        return Err(AddressTrouble::Star);
    }
    parse(host_fields(host, port)).map_err(|why| match why {
        ScopeRefusal::LimitExceeded => AddressTrouble::TooLong,
        ScopeRefusal::InvalidParams => AddressTrouble::NotAName,
    })
}

fn host_fields(host: &str, port: Option<u16>) -> serde_json::Value {
    let mut fields = json!({"host": host});
    if let Some(port) = port {
        fields["port"] = json!(port);
    }
    fields
}

fn parse(fields: serde_json::Value) -> Result<(), ScopeRefusal> {
    SecretScope::parse_input("agent_api_key", &fields).map(|_| ())
}

/// Whether somebody could read it as a number, in any spelling: `127.1` and `0x7f.1` lead to the computer itself.
fn is_a_number(host: &str) -> bool {
    host.contains(':')
        || !host.is_empty()
            && host.split('.').all(|part| match part.strip_prefix("0x") {
                Some(digits) => digits.bytes().all(|b| b.is_ascii_hexdigit()),
                None => part.bytes().all(|b| b.is_ascii_digit()),
            })
}

/// A malformed number gets a different hint from a number the vault won't take.
fn number(host: &str, port: Option<u16>) -> Result<(), AddressTrouble> {
    let number: IpAddr = host.parse().map_err(|_| AddressTrouble::NumberForm)?;
    if number.to_string() != host {
        return Err(AddressTrouble::NumberForm);
    }
    parse(host_fields(host, port)).map_err(|_| AddressTrouble::NumberRefused)
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, Ipv6Addr};

    use super::*;

    #[test]
    fn the_form_and_the_vault_agree_on_random_numbered_addresses() {
        let mut seed = 0xfe13_a9d7_4ec1_b805_u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut differences = Vec::new();
        let mut compared = 0;
        let mut compare = |host: String, port: u64| {
            let shown = if host.contains(':') {
                format!("[{host}]:{port}")
            } else {
                format!("{host}:{port}")
            };
            let phone = clean(&shown, true).expect("nonempty");
            let vault =
                SecretScope::parse_input("agent_api_key", &json!({"host": host, "port": port}));
            if phone.is_ok() != vault.is_ok() {
                differences.push(format!("{shown}: phone={phone:?}, vault={vault:?}"));
            }
            compared += 1;
        };
        for _ in 0..2_000 {
            let random = next().to_be_bytes();
            let port = u64::from(u16::from_be_bytes([random[6], random[7]]));
            compare(
                Ipv4Addr::new(random[0], random[1], random[2], random[3]).to_string(),
                port,
            );
            for first in [0, 127, 224, 240, 255] {
                compare(
                    Ipv4Addr::new(first, random[1], random[2], random[3]).to_string(),
                    port,
                );
            }
            let (a, b) = (
                u16::from_be_bytes([random[0], random[1]]),
                u16::from_be_bytes([random[2], random[3]]),
            );
            for (head, second) in [
                (0, 0),
                (0x64, 0xff9b),
                (0x2001, 0),
                (0x2002, a),
                (0x2001, 0xdb8),
                (0xfe80, a),
                (0xff00, a),
                (a, b),
            ] {
                compare(
                    Ipv6Addr::new(head, second, 0, 0, 0, 0, a, b).to_string(),
                    port,
                );
            }
        }
        for port in [0, 1, 443, 65_535, 65_536] {
            compare("192.0.2.1".to_owned(), port);
            compare("2001:db8::1".to_owned(), port);
        }
        println!(
            "Compared {compared} addresses; {} differences",
            differences.len()
        );
        assert!(differences.is_empty(), "{}", differences.join("\n"));
    }
}
