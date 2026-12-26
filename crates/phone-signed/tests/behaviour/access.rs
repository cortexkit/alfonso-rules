//! A program that wants into the vault: what it would get, and the vault's own calls and signatures.

use phone_signed::{
    Facts, Lasts, OnlyNo, Reach, SignedCard, VaultAccess, VaultCall, VaultChange, VaultEntries,
    VaultGrant, VaultRight, Who,
};
use serde_json::{Value, json};

use crate::{
    recorded::small,
    support::{
        Phone, access_card, at, by, decode, parts, sample, signed, statement, without_features,
    },
};

/// When the vault recorded its samples.
const RECORDED: i64 = 4_000_000_000_000;

fn served(name: &str) -> SignedCard {
    signed(
        &sample(&format!(
            "vault-access-cards-served-v1/{name}-get-reply.json"
        ))["result"],
    )
}

fn access(card: &SignedCard) -> &VaultAccess {
    match card.facts() {
        Some(Facts::VaultAccess(access)) => access,
        other => panic!("not access to the vault: {other:?}"),
    }
}

/// The vault has recorded what a phone sent it, and the signature of a phone's key over it.
#[test]
fn the_calls_are_those_that_the_vault_has_granted() {
    let calls = sample("vault-access-approval-vectors-v1/cases.json");
    let phone = Phone::new(7);
    for (name, call) in [
        ("grant-with-computer", "approve_phone_allow"),
        ("enroll-zero-grants", "approve_enroll_zero_grants"),
        ("enroll-four-grants", "approve_enroll_four_grants"),
    ] {
        let card = served(name);
        assert_eq!(card.only_no(), [], "{name}");
        let recorded = (calls["cases"].as_array().unwrap().iter())
            .find(|case| case["name"] == call)
            .unwrap();
        assert_eq!(recorded["body"]["result"]["state"], "approved");
        let made = card
            .prepare("allow", by(&phone.key()), at(RECORDED))
            .unwrap();
        let mut expected = recorded["params"].clone();
        let signature = decode(&expected["signature_b64url"]);
        let both = made
            .for_the_vault(&signature, &phone.public(), &["vault-access-approval"])
            .unwrap();
        expected["signature_b64url"] = small(&expected["signature_b64url"]);
        assert_eq!(
            serde_json::from_str::<Value>(&both.params).unwrap(),
            expected
        );
        assert_eq!(both.call, VaultCall::AccessApprove);
        assert_eq!(both.requests, [access(&card).request_id.clone()]);
        assert_eq!(both.vault, access(&card).vault);
        // The card's own yes has nothing of it.
        let answer: Value = serde_json::from_str(&both.answer).unwrap();
        let mut recorded =
            sample("vault-access-cards-served-v1/answer-phone-allow-request.json")["params"]
                .clone();
        recorded["elicitationId"] = card.id().into();
        assert_eq!(answer, recorded, "{name}");
    }
    let no = &sample("vault-access-cards-served-v1/answer-desktop-decline-request.json")["params"];
    let mut no = without_features(no);
    let card = served("enroll-zero-grants");
    no.insert("elicitationId".to_owned(), card.id().into());
    assert_eq!(card.decline().unwrap(), no);
}

#[test]
fn a_card_says_who_gets_what() {
    let one = |id: &str, right| VaultGrant {
        entries: VaultEntries::One(id.to_owned()),
        right,
    };
    let category = |name: &str, right| VaultGrant {
        entries: VaultEntries::Category(name.to_owned()),
        right,
    };
    let card = served("enroll-four-grants");
    let facts = access(&card);
    assert_eq!(facts.who, Who::Plugin("sample-four-grants".to_owned()));
    let expected = VaultChange::TakesIn {
        asked_name: "sample-four".to_owned(),
        label: Some("Four Grants Plugin".to_owned()),
        gets: vec![
            one("apikey:openai", VaultRight::Read),
            one("apikey:anthropic", VaultRight::List),
            category("llm-provider", VaultRight::Read),
            category("web-search", VaultRight::List),
        ],
    };
    assert_eq!(facts.change, expected);
    assert_eq!(
        (facts.made_at_ms, facts.ends_at_ms),
        (RECORDED, RECORDED + 3_600_000)
    );
    let card = served("enroll-zero-grants");
    let VaultChange::TakesIn { gets, .. } = &access(&card).change else {
        panic!("it wants to be taken in")
    };
    assert_eq!(gets, &[]);

    let card = served("grant-unusual-strings");
    assert_eq!(card.only_no(), []);
    assert_eq!(
        access(&card).who,
        Who::Module("módulo.ñ/β:1 (test)".to_owned())
    );
    assert_eq!(
        access(&card).change,
        VaultChange::Gives(one("apikey:café-☕/über.prod", VaultRight::List))
    );
}

/// The statement names no length, so none is shown. It lasts until somebody revokes it, and so the page asks twice.
#[test]
fn a_yes_reaches_far_and_signs_no_length() {
    let vault = format!("fed-computer:{}", "5a".repeat(16));
    for (name, reach) in [
        ("grant-with-computer", Reach::OnlyVault { vault }),
        // The vault doesn't know its own id. It's the one of the card's computer.
        ("grant-without-computer", Reach::ThisComputer),
    ] {
        let card = served(name);
        let choices: Vec<_> = card.choices().collect();
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].lasts, None::<Lasts>);
        assert!(choices[0].reaches_far);
        assert_eq!(choices[0].reach, reach);
        assert!(card.vault_first().is_some(), "{name}");
    }
}

#[test]
fn what_cannot_be_drawn_leaves_only_the_no() {
    // The vault's own example of a card that no app may draw.
    let strange = sample("vault-access-approval-vectors-v1/decoder-only.json");
    let encoded = &strange["statement_b64url"];
    let reason = |card: &Value| {
        let card = signed(card);
        assert!(card.decline().is_some() && card.choices().next().is_none());
        assert_eq!(card.vault_first(), None);
        card.only_no().to_vec()
    };
    assert_eq!(
        reason(&access_card(encoded)),
        [OnlyNo::Unreadable("statement_b64url")]
    );
    let good =
        sample("vault-access-cards-served-v1/grant-with-computer-get-reply.json")["result"].clone();
    let says = parts(&good["vaultAccess"]["statement_b64url"]);
    let mut hidden = says.clone();
    hidden["grants"][0]["selector"] = "apikey:open\u{200b}ai".into();
    let card = access_card(&statement(&hidden));
    assert_eq!(reason(&card), [OnlyNo::HiddenCharacters]);
    let shown = VaultEntries::One("apikey:open⟨U+200B⟩ai".to_owned());
    let card = signed(&card);
    let VaultChange::Gives(gives) = &access(&card).change else {
        panic!("one more thing")
    };
    assert_eq!(gives.entries, shown);

    let mut newer = says.clone();
    newer["v"] = "ck-vault-access-statement/v2".into();
    assert_eq!(
        reason(&access_card(&statement(&newer))),
        [OnlyNo::NewerVersion]
    );
    let mut card = good.clone();
    card["vaultAccess"] = json!({});
    assert_eq!(reason(&card), [OnlyNo::Unreadable("vaultAccess")]);
    let mut card = good.clone();
    card["options"][0]["effect"] = "choose".into();
    assert_eq!(reason(&card), [OnlyNo::Choices]);
    // A Fonso's request, on the wrong sort of card.
    let other = sample("secret-use-approval-v1/single-phone-get.json");
    let other = &other["result"]["secretUse"]["items"][0]["statement_b64url"];
    assert_eq!(
        reason(&access_card(other)),
        [OnlyNo::Contradiction("statement_b64url")]
    );
}
