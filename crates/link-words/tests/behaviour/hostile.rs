use std::hint::black_box;
use std::time::{Duration, Instant};

use link_words::misled;

const MEGABYTE: usize = 1 << 20;

fn repeated_to_megabyte(unit: &str) -> String {
    let count = MEGABYTE / unit.len() + 2;
    let mut s = unit.repeat(count);
    let mut end = MEGABYTE;
    while !s.is_char_boundary(end) {
        end += 1;
    }
    s.truncate(end);
    s
}

#[test]
fn a_megabyte_of_hostile_words_never_panics() {
    let cases: Vec<(&str, String, String, bool)> = vec![
        (
            "many matching https URLs",
            repeated_to_megabyte("https://github.com/login "),
            "https://github.com/".to_owned(),
            false,
        ),
        (
            "many mismatching https URLs",
            repeated_to_megabyte("https://github.com/login "),
            "https://evil.example/".to_owned(),
            true,
        ),
        (
            "many userinfo and port URLs",
            repeated_to_megabyte("https://user:pass@github.com:8443/a?b=c#d "),
            "https://github.com/".to_owned(),
            false,
        ),
        (
            "many name@host tokens",
            repeated_to_megabyte("user@github.com "),
            "https://github.com/".to_owned(),
            false,
        ),
        (
            "alternating labels with no known suffix",
            repeated_to_megabyte("a."),
            "https://evil.example/".to_owned(),
            false,
        ),
        (
            "many-label https host",
            format!("https://{}.github.com/", "a.".repeat(MEGABYTE / 2 - 10)),
            format!("https://{}.github.com/", "a.".repeat(MEGABYTE / 2 - 10)),
            false,
        ),
        (
            "bidi-turned many URLs",
            format!(
                "\u{202e}{}",
                "https://github.com/ ".repeat(MEGABYTE / "https://github.com/ ".len() + 10)
            ),
            "https://github.com/".to_owned(),
            false,
        ),
        (
            "one giant path word",
            format!("https://github.com/{}", "a".repeat(MEGABYTE)),
            "https://github.com/".to_owned(),
            false,
        ),
        (
            "one giant bare label",
            "a".repeat(MEGABYTE),
            "https://evil.example/".to_owned(),
            false,
        ),
        (
            "backslashes",
            "\\".repeat(MEGABYTE),
            "https://evil.example/".to_owned(),
            false,
        ),
        (
            "at signs",
            "@".repeat(MEGABYTE),
            "https://evil.example/".to_owned(),
            false,
        ),
        (
            "colons",
            ":".repeat(MEGABYTE),
            "https://evil.example/".to_owned(),
            false,
        ),
        (
            "punctuation and controls",
            repeated_to_megabyte("\0\u{202e}\u{200b}@:/?.[]%zz\u{7f}"),
            "https://evil.example/".to_owned(),
            false,
        ),
    ];

    for (label, words, address, expected) in cases {
        assert!(words.len() >= MEGABYTE);
        let found = misled(black_box(&words), black_box(&address));
        assert_eq!(found.is_some(), expected, "{label} -> {address}");
    }

    // A megabyte-long address is also read linearly and shown with controls escaped.
    let long_address = format!("https://evil.example/{}", "a".repeat(MEGABYTE));
    let found = misled("github.com", &long_address).unwrap();
    assert_eq!(found.address.len(), long_address.len());
}

#[test]
fn doubling_megabyte_scale_words_costs_linear_time() {
    let units = [
        "https://user:pass@github.com:8443/a?b=c#d ",
        "a.",
        "https://github.com/login ",
    ];
    let slack = if cfg!(debug_assertions) {
        Duration::from_millis(150)
    } else {
        Duration::from_millis(30)
    };

    for unit in units {
        let small = repeated_to_megabyte(unit);
        let small = &small[..MEGABYTE / 4];
        let large = repeated_to_megabyte(unit);
        let large = &large[..MEGABYTE];

        // Best of three runs keeps scheduling hiccups out of the ratio.
        let mut t_small = Duration::MAX;
        let mut t_large = Duration::MAX;
        for _ in 0..3 {
            let t0 = Instant::now();
            black_box(misled(black_box(small), "https://github.com/"));
            t_small = t_small.min(t0.elapsed());
        }
        for _ in 0..3 {
            let t0 = Instant::now();
            black_box(misled(black_box(large), "https://github.com/"));
            t_large = t_large.min(t0.elapsed());
        }
        // Four times the input costs about four times the work (never 16x).
        assert!(
            t_large <= t_small * 6 + slack,
            "unit {unit:?}: 256 KiB took {t_small:?}, 1 MiB took {t_large:?}"
        );
    }
}

fn is_written_out_cleanly(s: &str) -> bool {
    !s.chars().any(|c| {
        c.is_control()
            || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    })
}

#[test]
fn hostile_fragments_never_panic_and_shown_fields_carry_no_controls() {
    let fragments = [
        "github.com",
        "https://",
        "http://",
        "evil.example",
        "co.uk",
        "github.io",
        "a.github.io",
        "\u{202e}",
        "\u{202d}",
        "\u{202a}",
        "\u{2067}",
        "\u{2069}",
        "\u{200b}",
        "\u{ad}",
        "\u{0}",
        "\n",
        "\r",
        "\t",
        "\\",
        "\\\\",
        "/",
        "//",
        "@",
        ":",
        "%",
        "%2e",
        "%00",
        "xn--",
        "xn--80a",
        "[",
        "]",
        "[::1]",
        ".",
        "..",
        "www.",
        "zip",
        "md",
        ".md",
        "order.amount",
        "?",
        "#",
        "'",
        "\"",
        "`",
        "(",
        ")",
        "食狮",
        "\u{430}",
        "\u{43e}",
        "а",
        "«",
        "»",
        "→",
        " ",
        "  ",
    ];
    let mut state: u64 = 0xdead_beef_cafe_1234;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for round in 0..20_000 {
        let n = (next() % 24) as usize;
        let mut words = String::new();
        for _ in 0..n {
            words.push_str(fragments[(next() as usize) % fragments.len()]);
        }
        let address = match round % 5 {
            0 => format!("https://{words}"),
            1 => format!("https://evil.example/{words}"),
            2 => "https://github.com/".to_owned(),
            3 => "mailto:zoe@example.com".to_owned(),
            _ => format!("https://\u{430}.example.com/{words}"),
        };
        if let Some(found) = misled(&words, &address) {
            assert!(is_written_out_cleanly(&found.says), "says: {found:?}");
            assert!(is_written_out_cleanly(&found.leads), "leads: {found:?}");
            assert!(is_written_out_cleanly(&found.address), "address: {found:?}");
        }
    }
}
