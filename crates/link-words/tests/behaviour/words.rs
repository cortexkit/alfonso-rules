use link_words::{Misled, misled};

fn question(m: &Misled) -> String {
    format!("This link says {}, but it leads to {}.", m.says, m.leads)
}

#[test]
fn a_link_that_names_another_site_asks_with_both_names() {
    let found = misled("github.com/login", "https://evil.example/login?next=%2F").unwrap();
    assert_eq!(found.says, "github.com");
    assert_eq!(found.leads, "evil.example");
    assert_eq!(found.address, "https://evil.example/login?next=%2F");
    assert_eq!(
        question(&found),
        "This link says github.com, but it leads to evil.example."
    );
}

#[test]
fn words_that_name_another_place_are_told_from_words_that_do_not() {
    for (words, address) in [
        ("github.com", "https://github.com.evil.example/"),
        ("https://github.com/login", "https://evil.example/"),
        ("HTTPS://GitHub.com", "https://evil.example/"),
        ("www.github.com", "https://evil.example/"),
        ("docs.example.org", "https://example.org/"),
        ("co.uk", "https://example.co.uk/"),
        ("\u{201c}github.com\u{201d}", "https://evil.example/"),
        (
            "Sign in at https://github.com/login",
            "https://evil.example/",
        ),
        // Letters that aren't drawn, and letters drawn the other way round.
        ("git\u{200b}hub.com", "https://evil.example/"),
        ("\u{202e}moc.buhtig\u{202c}", "https://evil.example/"),
        // What stands before the "@" is no host.
        ("github.com", "https://github.com@evil.example/"),
        (
            "https://github.com@evil.example/",
            "https://github.com@evil.example/",
        ),
        ("https://192.0.2.1", "https://192.0.2.2/"),
        // Named after a site in the path only.
        ("github.com", "https://evil.example/github.com"),
    ] {
        assert!(misled(words, address).is_some(), "{words:?} -> {address}");
    }
    for (words, address) in [
        ("github.com", "https://github.com/login"),
        ("GitHub.com", "https://www.github.com/"),
        ("www.github.com", "https://github.com/"),
        ("example.org", "https://docs.example.org/en"),
        ("https://docs.example.org/en", "https://docs.example.org/en"),
        ("the docs", "https://evil.example/"),
        ("GitHub", "https://evil.example/"),
        ("README.md", "https://github.com/a/b/blob/main/README.md"),
        ("README.md", "https://github.com/a/b"),
        ("main.rs", "https://github.com/a/b/blob/main/main.rs#L4"),
        ("order.amount", "https://github.com/a/b"),
        ("v1.2.3", "https://github.com/a/b/releases"),
        ("192.0.2.1", "https://192.0.2.2/"),
        ("zoe@example.com", "https://github.com/zoe"),
        ("github.com", "/fixture/notes.md"),
        ("github.com", "art_1234567890abcdef"),
    ] {
        assert_eq!(misled(words, address), None, "{words:?} -> {address}");
    }
}

#[test]
fn a_name_in_other_letters_shows_its_ascii_form_beside_it() {
    // The first letter is a Cyrillic one.
    assert_eq!(
        misled("\u{430}.example.com", "https://a.example.com/").map(|m| question(&m)),
        Some(
            "This link says \u{430}.example.com (xn--80a.example.com), but it leads to a.example.com."
                .into()
        )
    );
    assert_eq!(
        misled("a.example.com", "https://\u{430}.example.com/").map(|m| question(&m)),
        Some(
            "This link says a.example.com, but it leads to \u{430}.example.com (xn--80a.example.com)."
                .into()
        )
    );
}

#[test]
fn public_suffixes_from_the_list_speak_only_for_their_own_domains() {
    for (words, address) in [
        // github.io is a private suffix: it speaks for nobody else's site.
        ("github.io", "https://somebody.github.io/"),
        ("somebody.github.io", "https://other.github.io/"),
        ("blog.somebody.github.io", "https://somebody.github.io/"),
        // foo.ck matches the wildcard rule *.ck, so foo.ck itself is a suffix.
        ("foo.ck", "https://bar.foo.ck/"),
        // www.ck is an exception (!www.ck): because the words strip www. to
        // bare ck (itself not a public suffix), words naming shop.www.ck ask.
        ("www.ck", "https://shop.www.ck/"),
    ] {
        assert!(misled(words, address).is_some(), "{words:?} -> {address}");
    }
    for (words, address) in [
        ("somebody.github.io", "https://somebody.github.io/page"),
        ("somebody.github.io", "https://blog.somebody.github.io/"),
        ("foo.ck", "https://foo.ck/"),
        ("www.ck", "https://www.ck/"),
        ("www.ck", "https://ck/"),
        // Bare ck alone is no site name: ck appears in the list only as *.ck
        // and !www.ck, not as a rule of its own.
        ("ck", "https://www.ck/"),
        ("order.amount", "https://github.com/a/b"),
        ("www.order.amount", "https://www.order.amount/"),
    ] {
        assert_eq!(misled(words, address), None, "{words:?} -> {address}");
    }
}

#[test]
fn nested_wildcard_suffixes_do_not_speak_for_their_children() {
    // public_suffix_list.dat lists both `*.run.app` and `*.mtls.run.app`, and
    // both `*.replit.dev` and `*.teams.replit.dev`: the child is a public
    // suffix of its own, so the parent name must not speak for it. The `psl`
    // crate (2.1.284) miscompiles nested wildcards of this shape and reports
    // `app` or `dev` as the suffix, which made a misled check built on `psl`
    // return None here; this crate follows public_suffix_list.dat instead.
    for (words, address, leads) in [
        ("run.app", "https://mtls.run.app/", "mtls.run.app"),
        (
            "replit.dev",
            "https://teams.replit.dev/",
            "teams.replit.dev",
        ),
    ] {
        assert_eq!(
            misled(words, address),
            Some(Misled {
                says: words.to_owned(),
                leads: leads.to_owned(),
                address: address.to_owned(),
            })
        );
    }
}

#[test]
fn control_characters_in_the_address_are_written_out() {
    let found = misled("github.com", "https://evil.example/a\nb\u{202e}c").unwrap();
    assert_eq!(found.address, r"https://evil.example/a\u{000A}b\u{202E}c");
    for ch in found
        .says
        .chars()
        .chain(found.leads.chars())
        .chain(found.address.chars())
    {
        assert!(
            !ch.is_control() && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'),
            "unexpected control character {ch:?} in shown fields: {found:?}"
        );
    }
}

#[test]
fn non_web_addresses_never_ask() {
    for address in [
        "mailto:zoe@example.com",
        "javascript:alert(1)",
        "file:///etc/hosts",
        "ftp://evil.example/",
        "/fixture/notes.md",
        "art_1234567890abcdef",
        "",
        "https://",
    ] {
        assert_eq!(misled("github.com", address), None, "{address}");
    }
}

/// A person reads the site that stands after the name of a user, too.
#[test]
fn a_user_name_does_not_hide_the_site_after_it() {
    for words in ["https://user@github.com/", "https://user:pw@github.com/"] {
        let found = misled(words, "https://evil.example/").expect(words);
        assert_eq!(found.says, "github.com");
        assert_eq!(misled(words, "https://github.com/a"), None);
    }
}

/// A browser takes a backslash for a slash.
#[test]
fn a_backslash_ends_the_site() {
    let words = "https://github.com\\evil.example";
    let found = misled(words, "https://evil.example/").expect("another site");
    assert_eq!(found.says, "github.com");
    assert_eq!(misled(words, "https://github.com/evil.example"), None);
}

#[test]
fn only_a_projects_own_texts_are_files_wherever_they_lead() {
    for words in ["README.md", "changelog.md", "License.md"] {
        assert_eq!(misled(words, "https://github.com/a/b"), None, "{words}");
    }
    for words in ["LICENSE.zip", "CHANGELOG.so"] {
        assert!(misled(words, "https://evil.example/").is_some(), "{words}");
        let to_the_file = format!("https://github.com/a/{words}");
        assert_eq!(misled(words, &to_the_file), None, "{words}");
    }
}

#[test]
fn a_dot_at_the_end_is_not_part_of_the_name() {
    let found = misled("github.com", "https://evil.example./").unwrap();
    assert_eq!(
        (&*found.says, &*found.leads),
        ("github.com", "evil.example")
    );
    assert_eq!(misled("github.com", "https://github.com./"), None);
}

#[test]
fn an_ipv6_address_is_a_site_when_it_has_a_scheme() {
    let found = misled("https://[2001:db8::1]:8443/", "https://[2001:db8::2]/").unwrap();
    assert_eq!(found.says, "[2001:db8::1]");
    assert_eq!(found.leads, "[2001:db8::2]");
    assert_eq!(
        misled("https://[2001:db8::1]/", "https://[2001:DB8::1]:9/x"),
        None
    );
}
