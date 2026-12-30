//! Why older messages can't be read, and the words for it in every language.

use serde_json::json;

use super::super::{computer_where, computer_within};
use super::*;

/// What stands in the chat's entry, with the member as it is given.
fn of_chat(member: Value) -> Option<OlderUnavailable> {
    let content = json!({"harness": "opencode2", "olderUnavailable": member});
    OlderUnavailable::of_chat(content.as_object().unwrap())
}

#[test]
fn only_one_cause_calls_for_an_update_and_no_form_of_the_member_is_passed_over() {
    let known = json!({"cause": "sealed_history_not_requested", "sealedThrough": 20});
    assert_eq!(of_chat(known), Some(OlderUnavailable::NeedsUpdate));
    for other in [
        json!({"cause": "unknown", "sealedThrough": 20}),
        json!({"cause": "Sealed_history_not_requested"}),
        json!({"cause": ["sealed_history_not_requested"]}),
        json!({"sealedThrough": 20}),
        json!({}),
        json!(20),
        json!("sealed_history_not_requested"),
    ] {
        assert_eq!(
            of_chat(other.clone()),
            Some(OlderUnavailable::Other),
            "{other}"
        );
    }
    assert_eq!(of_chat(Value::Null), None);
    assert_eq!(OlderUnavailable::of_chat(&Map::new()), None);
}

/// What a computer is called comes back as the form a sentence has for it.
#[test]
fn a_computer_is_this_one_or_a_named_one_or_one_without_a_name() {
    let line = |name: Option<&str>, paired, language| {
        let within = computer_within(name, paired, language);
        OlderUnavailable::NeedsUpdate.words(computer_where(Some(&within), language), language)
    };
    for (language, here, unnamed, named) in [
        (
            Language::English,
            "Older messages need a newer version of CortexKit. Update it on this computer to read them.",
            "Older messages need a newer version of CortexKit. Update it on that computer to read them.",
            "Older messages need a newer version of CortexKit. Update it on studio to read them.",
        ),
        (
            Language::Turkish,
            "Eski mesajları okumak için CortexKit yazılımının daha yeni bir sürümü gerekiyor. Yazılımı bu bilgisayarda güncelleyin.",
            "Eski mesajları okumak için CortexKit yazılımının daha yeni bir sürümü gerekiyor. Yazılımı o bilgisayarda güncelleyin.",
            "Eski mesajları okumak için CortexKit yazılımının daha yeni bir sürümü gerekiyor. Yazılımı studio üzerinde güncelleyin.",
        ),
        (
            Language::German,
            "Für ältere Nachrichten ist eine neuere Version von CortexKit nötig. Aktualisiere CortexKit auf diesem Computer, um sie zu lesen.",
            "Für ältere Nachrichten ist eine neuere Version von CortexKit nötig. Aktualisiere CortexKit auf dem Computer, um sie zu lesen.",
            "Für ältere Nachrichten ist eine neuere Version von CortexKit nötig. Aktualisiere CortexKit auf studio, um sie zu lesen.",
        ),
        (
            Language::Spanish,
            "Los mensajes anteriores necesitan una versión más reciente de CortexKit. Para leerlos, actualiza CortexKit en este equipo.",
            "Los mensajes anteriores necesitan una versión más reciente de CortexKit. Para leerlos, actualiza CortexKit en ese equipo.",
            "Los mensajes anteriores necesitan una versión más reciente de CortexKit. Para leerlos, actualiza CortexKit en studio.",
        ),
        (
            Language::French,
            "Les messages plus anciens nécessitent une version plus récente de CortexKit. Mettez CortexKit à jour sur cet ordinateur pour les lire.",
            "Les messages plus anciens nécessitent une version plus récente de CortexKit. Mettez CortexKit à jour sur l’autre ordinateur pour les lire.",
            "Les messages plus anciens nécessitent une version plus récente de CortexKit. Mettez CortexKit à jour sur studio pour les lire.",
        ),
        (
            Language::SimplifiedChinese,
            "要读取较早的消息，需要较新版本的 CortexKit。请更新这台电脑上的 CortexKit。",
            "要读取较早的消息，需要较新版本的 CortexKit。请更新那台电脑上的 CortexKit。",
            "要读取较早的消息，需要较新版本的 CortexKit。请更新 studio 上的 CortexKit。",
        ),
    ] {
        // The person sits at this one, so its name says nothing more.
        assert_eq!(line(Some("studio"), false, language), here);
        assert_eq!(line(None, true, language), unnamed);
        assert_eq!(line(Some(" studio "), true, language), named);
        let nobody_says = computer_where(None, language);
        assert_eq!(
            OlderUnavailable::NeedsUpdate.words(nobody_says, language),
            unnamed
        );
    }
}

#[test]
fn a_refusal_is_told_apart_by_its_code_and_its_cause() {
    let refusal = |code: &str, detail: Option<Value>| ErrorBody {
        code: code.into(),
        message: "sealed history through message 30 can't be read".into(),
        detail,
    };
    let known = json!({"cause": "sealed_history_not_requested", "sealedThrough": 30});
    assert!(chat_needs_update(&refusal(
        "provider_unavailable",
        Some(known.clone())
    )));
    assert!(!chat_needs_update(&refusal("busy", Some(known))));
    let other = json!({"cause": "unknown", "sealedThrough": 30});
    assert!(!chat_needs_update(&refusal(
        "provider_unavailable",
        Some(other)
    )));
    assert!(!chat_needs_update(&refusal("provider_unavailable", None)));
}
