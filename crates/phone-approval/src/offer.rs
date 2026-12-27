//! Which answers are offered, and what each of them needs.
//!
//! This is the only place that decides whether a yes can be tapped at all.

use crate::card::{Card, Choice, Effect, Group};
use crate::page::{CardText, Kind, Offer, OnlyDecline};
use crate::picks::Chosen;
use crate::programs::ALWAYS;

/// The yes to a command outside the sandbox. Beside it there can be the one for its programs. A third one isn't offered: what it
/// allows wouldn't be on the page.
const RUN_ONCE: &str = "run_once";

/// The answers that can be given to this card, in its order. `only_decline` is there when none of them
/// may be a yes, and `armed` is the option whose first tap was made.
pub(crate) fn offers(
    card: &Card,
    only_decline: Option<OnlyDecline>,
    chosen: &Chosen,
    armed: Option<&str>,
) -> Vec<Offer> {
    if let Some(signed) = &card.signed {
        // Its yes is a button of its own, because it has things to choose and takes signatures.
        return signed.no.iter().map(|no| no_of_signed(no)).collect();
    }
    let is_complete = (card.terms.sections.iter()).all(|section| chosen.fits(section));
    let is_media = card.terms.what.media.is_some();
    let mut options: Vec<&Choice> = (card.terms.options.iter())
        .filter(|option| is_offered(card, only_decline, option))
        .collect();
    if card.terms.what.kind == Kind::SandboxEscape {
        // The narrower yes first, and the wider one right behind it, wherever the card has them.
        options.sort_by_key(|option| match option.id.as_str() {
            RUN_ONCE => 0,
            ALWAYS => 1,
            _ => 2,
        });
    }
    (options.into_iter())
        .map(|option| {
            let allows = matches!(option.effect, Effect::Grant | Effect::Choose);
            let is_dangerous =
                allows && (option.group == Group::Danger || is_for_programs(card, option));
            let has_read_all = (card.terms.to_read.as_ref()).is_some_and(|text| text.is_complete);
            Offer {
                id: option.id.clone(),
                label: if is_media {
                    CardText::as_written(String::new())
                } else {
                    option.shown_label()
                },
                detail: option
                    .detail
                    .clone()
                    .map(|text| option.text("detail", text)),
                allows,
                is_dangerous,
                takes_two_taps: is_dangerous && !(option.once && has_read_all),
                is_armed: armed == Some(option.id.as_str()),
                needs_check: allows && needs_check(card, option),
                then_a_tap_is_enough: false,
                // What a yes signs is added where the ticks and the key are known.
                signs: None,
                pale: None,
                is_ready: !allows || is_complete,
                waits_for_the_end: false,
            }
        })
        .collect()
}

fn no_of_signed(id: &str) -> Offer {
    Offer {
        id: id.to_owned(),
        // The card's own word for it isn't signed.
        label: CardText::as_written(String::new()),
        detail: None,
        allows: false,
        is_dangerous: false,
        takes_two_taps: false,
        is_armed: false,
        needs_check: false,
        then_a_tap_is_enough: false,
        signs: None,
        pale: None,
        is_ready: true,
        waits_for_the_end: false,
    }
}

fn is_offered(card: &Card, only_decline: Option<OnlyDecline>, option: &Choice) -> bool {
    let terms = &card.terms;
    // An answer names only the id. So it has to mean this one option.
    if terms.option(&option.id).is_none() || option.group == Group::Unreadable {
        return false;
    }
    if terms.media_marked && terms.what.media.is_none() {
        return is_safe_media_decline(card, option);
    }
    match option.effect {
        Effect::Grant => {
            only_decline.is_none()
                && match terms.what.kind {
                    Kind::SandboxEscape if option.id == ALWAYS => {
                        let always = terms.always.as_ref();
                        always.is_some_and(|always| always.why_not().is_none())
                    }
                    Kind::SandboxEscape => option.id == RUN_ONCE,
                    _ => true,
                }
        }
        Effect::Choose => only_decline.is_none(),
        // A no carries no signature, and it's always possible.
        Effect::Decline => true,
        Effect::Unknown => false,
    }
}

/// The one decline a marked media card that can't be read may still offer: `deny`, an ordinary decline with no permission
/// behind it, the only ordinary decline on the card and the only option with that id. Nothing else on it can be sent.
fn is_safe_media_decline(card: &Card, option: &Choice) -> bool {
    option.effect == Effect::Decline
        && option.id == crate::media::DECLINE_ID
        && option.group == Group::None
        && option.grant.is_none()
        // A choice whose label couldn't be read has an empty label here: some served option didn't decode whole.
        && !card.terms.options.iter().any(|other| other.label.is_empty())
        && card.terms.option(&option.id).is_some()
        && card
            .terms
            .options
            .iter()
            .filter(|other| other.effect == Effect::Decline && other.group == Group::None)
            .count()
            == 1
}

/// Whether this is the yes that allows the programs of a command for good.
pub(crate) fn is_for_programs(card: &Card, option: &Choice) -> bool {
    card.terms.what.kind == Kind::SandboxEscape && option.id == ALWAYS
}

/// Whether the device checks the person before this yes goes out. The card says it, and nothing here asks for more, not even for a
/// command: the person has a setting of their own for that on the computer, and it counts on all their devices.
///
/// Only an older computer says nothing about it on a command outside the sandbox. It would take a tap, but the person may have chosen the
/// check. So the device asks, and the answer doesn't say so, because that computer hasn't asked for it. **This is a phone's rule.** The app
/// on the computer itself reads such a card as one that needs no check.
fn needs_check(card: &Card, option: &Choice) -> bool {
    card.asks_for_presence(option) || card.says_nothing_of_a_check
}
