//! Approval words shared with pages outside the approval cards.

use phone_approval::{NoCheck, NotHere};
use phone_signed::{Computer, TimeState};
use sentences::{Filling, Language, Millis, Of, Sentence};

use crate::{Device, signed, w};

/// Why the system could not verify the person.
pub fn no_check(lang: Language, why: NoCheck, device: Device) -> Sentence {
    match why {
        NoCheck::NoScreenLock => w::approval::line_no_screen_lock(lang, device.into()),
        NoCheck::NoFinger => w::approval::line_no_finger(lang, device.into()),
        NoCheck::NoSensor => w::approval::line_no_sensor(lang, device.into()),
        NoCheck::KeyGone => w::approval::line_key_gone(lang, device.into()),
        NoCheck::Other => w::approval::line_no_check(lang, device.into()),
    }
}

/// Why a device can't sign an approval. Some reasons refer to the vault or to a different device.
pub fn cannot_sign(
    lang: Language,
    why: &NotHere,
    computer: Option<&str>,
    vault: Option<&str>,
    device: Device,
) -> Sentence {
    signed::not_here(lang, why, computer, (vault, None), device)
}

/// What the timing of a signed approval allows the app to say.
pub fn time(lang: Language, state: TimeState, device: Device) -> Sentence {
    match state {
        TimeState::CheckClock => w::signed::signed_check_clock(lang, device.into()),
        TimeState::PermissionOver => w::signed::signed_permission_over(lang),
        TimeState::DeliveryOver => w::signed::signed_delivery_over(lang),
        TimeState::Open => w::approval::line_not_answered(lang),
        TimeState::RequestOver => w::signed::code_expired(lang),
    }
}

/// The request methods to which a permission is limited.
pub fn methods<'a>(lang: Language, methods: impl IntoIterator<Item = &'a str>) -> Option<Sentence> {
    Filling::names(lang, methods, Of::Other).map(|methods| w::signed::only_methods(lang, methods))
}

/// The computers covered by a signed part, retaining the marks required to tell them apart.
pub fn computers(lang: Language, computers: &[Computer], show_all: bool) -> Option<Sentence> {
    signed::on(lang, computers, show_all)
}

/// The end of an approval or a permission, as an absolute moment for the app to display.
pub fn until(lang: Language, time: Millis) -> Sentence {
    w::signed::lasts_until(lang, Filling::time(time))
}

/// A permission that lasts while this version of an automation is installed.
pub fn while_installed(lang: Language) -> Sentence {
    w::signed::lasts_installed(lang)
}

/// The system is still checking the person. No answer has been sent.
pub fn verifying(lang: Language) -> Sentence {
    w::approval::approval_verifying(lang)
}

/// An answer is on its way but has not been confirmed by the computer.
pub fn sending(lang: Language) -> Sentence {
    w::approval::approval_sending(lang)
}

/// The app can't contact the named computer.
pub fn cannot_reach(lang: Language, computer: Filling) -> Sentence {
    w::approval::cant_reach(lang, computer)
}

/// Where a permission applies. Use a named or unnamed computer filling.
pub fn on(lang: Language, computer: Filling) -> Sentence {
    w::approval::approval_on(lang, computer)
}

/// The button offered with a retryable problem.
pub fn try_again(lang: Language) -> Sentence {
    w::approval::try_again(lang)
}
