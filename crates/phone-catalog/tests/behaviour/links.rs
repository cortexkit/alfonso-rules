//! A link from the website, and the package that it names.

use phone_catalog::{Named, linked};

use crate::support::*;

const NAME: &str = "@example/flow-board";

#[test]
fn a_link_is_read_exactly_or_not_at_all() {
    for name in [
        "@cortexkit/plugin-notion",
        "@a/b",
        "@1-a/2-b-3",
        &long(39, 64),
    ] {
        let address = format!("https://cortexkit.io/catalog/{name}");
        assert_eq!(linked(&address).as_deref(), Some(name));
    }
    for name in [
        "",
        "@",
        "@a",
        "@a/",
        "@/b",
        "a/b",
        "@a/b/",
        "@a/b/c",
        "@a/b?x=1",
        "@a/b#x",
        "@a/b@1.0.0",
        "@A/b",
        "@a/B",
        "@a/b_c",
        "@a/b.c",
        "@a/..",
        "@a/-b",
        "@a/b-",
        "@a/b--c",
        "%40a/b",
        "@a%2Fb",
        "@a/b ",
        " @a/b",
        "@a/\u{fc}",
        "@a/b\n",
        "/@a/b",
        "@a//b",
        "../@a/b",
        "@a/b/install",
        &long(40, 1),
        &long(1, 65),
    ] {
        let address = format!("https://cortexkit.io/catalog/{name}");
        assert_eq!(linked(&address), None, "{address}");
    }
    for address in [
        "",
        "@a/b",
        "http://cortexkit.io/catalog/@a/b",
        "https://catalog.cortexkit.io/@a/b",
        "https://cortexkit.io/@a/b",
        "https://cortexkit.io.example/catalog/@a/b",
        "https://x@cortexkit.io/catalog/@a/b",
        "https://cortexkit.io:443/catalog/@a/b",
        "https://cortexkit.io/catalog/x/../@a/b",
        "HTTPS://cortexkit.io/catalog/@a/b",
        "alfonso://catalog/@a/b",
        " https://cortexkit.io/catalog/@a/b",
    ] {
        assert_eq!(linked(address), None, "{address}");
    }
}

fn long(scope: usize, name: usize) -> String {
    format!("@{}/{}", "a".repeat(scope), "b".repeat(name))
}

fn named(phone: &Phone) -> Named {
    phone.catalog.named(NAME)
}

#[test]
fn a_package_is_found_by_its_name_as_soon_as_its_page_has_come() {
    let mut phone = Phone::open(0);
    assert_eq!(named(&phone), Named::Reading);
    phone.page(&[listing("@example/other")], Some("1"));
    assert_eq!(named(&phone), Named::Reading, "there are more pages");
    phone.page(&[listing(NAME)], Some("2"));
    let Named::Here(found) = named(&phone) else {
        panic!("it has come")
    };
    assert_eq!(&*found.name, NAME);
    assert!(phone.catalog.package(&found).is_some());
}

/// Nobody is told that a package doesn't exist while a part of the catalog hasn't been seen.
#[test]
fn only_a_whole_new_list_says_that_it_is_missing() {
    let other = [listing("@example/other")];
    let mut phone = Phone::open(0);
    phone.lists(&other);
    assert_eq!(named(&phone), Named::Missing);
    // A part of a name isn't a name, and neither is a title.
    for name in ["@example/othe", "@example/other ", "other", ""] {
        assert_eq!(phone.catalog.named(name), Named::Missing);
    }

    // The list from before doesn't have it, and the new one is on its way.
    phone.event(Event::Closes);
    phone.wait(2 * MINUTE);
    phone.event(Event::Opens);
    assert_eq!(named(&phone), Named::Reading);
    phone.fetched(Fetched::NoAnswer);
    assert_eq!(named(&phone), Named::NotKnown);
    phone.event(Event::TryAgain);
    assert_eq!(named(&phone), Named::Reading);
    phone.lists(&[listing(NAME)]);
    assert!(matches!(named(&phone), Named::Here(_)));

    // One of its rows can't be read, and that one could be it.
    let mut phone = Phone::open(0);
    phone.lists(&[listing("@example/other"), json!({"name": 1})]);
    assert_eq!(named(&phone), Named::NotKnown);

    // It broke off after the first page.
    let mut phone = Phone::open(0);
    phone.page(&other, Some("1"));
    phone.fetched(Fetched::NoAnswer);
    assert_eq!(named(&phone), Named::NotKnown);
}

/// What is known from before is shown at once. Its page says itself what isn't certain.
#[test]
fn a_package_of_the_list_from_before_is_there_at_once() {
    let mut phone = Phone::read(&[listing(NAME)], &[]);
    phone.event(Event::Closes);
    phone.wait(2 * MINUTE);
    phone.event(Event::Opens);
    assert!(matches!(named(&phone), Named::Here(_)));
    phone.lists(&[listing("@example/other")]);
    assert_eq!(named(&phone), Named::Missing);
}
