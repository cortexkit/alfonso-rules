//! What a saved token is called in the vault.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::Service;

const LONGEST: usize = 64;

/// A label for a token that is about to be saved: the Fonso's name in small plain letters, or the service's if the name has none of these.
///
/// `taken` are the labels that the vault has for this provider. One that's taken gets a number: `clio`, `clio-2`. It's made once. Afterwards only
/// the id counts, so a Fonso can get another name without any harm.
///
/// ```
/// use bot_links::{Service, label};
///
/// assert_eq!(label(Service::Telegram, "Clio", &[]), "clio");
/// assert_eq!(label(Service::Telegram, "Clio", &["clio"]), "clio-2");
/// assert_eq!(label(Service::Telegram, "小明", &[]), "telegram-1");
/// ```
#[must_use]
pub fn label(service: Service, name: &str, taken: &[&str]) -> String {
    let plain = plain(name);
    let (base, first) = if plain.is_empty() {
        (service.id(), 1)
    } else {
        (plain.as_str(), 0)
    };
    let with = |number: u64| {
        let end = match number {
            0 => String::new(),
            number => format!("-{number}"),
        };
        // Everything in it is ASCII, so each byte is a character.
        let room = LONGEST.saturating_sub(end.len());
        format!("{}{end}", base.get(..room).unwrap_or(base))
    };
    let is_free = |label: &String| !taken.iter().any(|one| one.eq_ignore_ascii_case(label));
    // The second one is number 2, whether the first one has a number or not.
    let mut numbers = std::iter::once(first).chain(2..);
    numbers
        .find_map(|number| Some(with(number)).filter(is_free))
        .unwrap_or_default()
}

fn plain(name: &str) -> String {
    let mut out = String::new();
    for ch in name.nfkd().flat_map(char::to_lowercase) {
        let plain = match ch {
            'a'..='z' | '0'..='9' => ch,
            'ı' => 'i',
            'ß' => 's',
            'ø' => 'o',
            'ł' => 'l',
            'đ' => 'd',
            '.' | '_' => ch,
            _ if is_combining_mark(ch) => continue,
            _ if out.is_empty() || out.ends_with('-') => continue,
            _ => '-',
        };
        out.push(plain);
    }
    let out = out.trim_matches(['-', '.', '_']);
    if out.bytes().any(|byte| byte.is_ascii_alphanumeric()) {
        out.to_owned()
    } else {
        String::new()
    }
}
