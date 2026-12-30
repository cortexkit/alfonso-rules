//! Approval words shared with pages outside the approval cards.

use phone_approval::{NoCheck, NotHere, Pale, SignedLine, TicksAllow};
use phone_signed::{Computer, TimeState};
use sentences::{Filling, Language, Millis, Of, Sentence};

use crate::{Device, TicksWords, approval, signed, w};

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

/// The same below the end of a delete. Nothing is approved there, so it doesn't send the person to another device to approve something.
pub fn no_check_for_delete(lang: Language, why: NoCheck, device: Device) -> Sentence {
    match why {
        NoCheck::NoSensor => w::approval::line_no_sensor_delete(lang, device.into()),
        NoCheck::NoScreenLock | NoCheck::NoFinger | NoCheck::KeyGone | NoCheck::Other => {
            no_check(lang, why, device)
        }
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

/// The same computers, all of them, as a list to fill into another sentence.
pub fn listed_computers(lang: Language, computers: &[Computer]) -> Option<Filling> {
    signed::listed(lang, computers, true)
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

/// What the ticks in a list allow for good, or why nobody can say it. The lines of each permission stay in the [`TicksAllow`].
pub fn ticks(lang: Language, ticks: &TicksAllow, device: Device) -> TicksWords {
    approval::ticks(lang, ticks, device)
}

/// Why nobody can say yes here to something that needs a signature. `computer` is the one that the signature is for, and the vault in
/// these sentences is that computer’s, too.
pub fn pale(lang: Language, pale: &Pale, computer: Option<&str>, device: Device) -> Sentence {
    approval::pale(lang, pale, computer, (computer, None), device)
}

/// What just became of a signature. `computer` as in [`pale`].
pub fn signed_line(
    lang: Language,
    line: &SignedLine,
    computer: Option<&str>,
    device: Device,
) -> Sentence {
    signed::line(lang, line, computer, (computer, None), device)
}

/// The person didn't finish verifying that it's them, so nothing was approved.
pub fn nothing_approved(lang: Language) -> Sentence {
    w::approval::line_nothing_approved(lang)
}

/// How long something can still be answered. `until` is on the app's steady clock, which goes on evenly and isn't the time of day.
pub fn expires_in(lang: Language, until: Millis) -> Sentence {
    w::approval::approval_expires_in(lang, until)
}

/// A yes has to wait until all that it allows was on the screen.
pub fn scroll_to_the_end(lang: Language) -> Sentence {
    w::approval::ticks_to_the_end(lang)
}

/// How many of so many options have to be chosen.
pub fn choose(lang: Language, least: u64, most: u64, options: u64) -> Sentence {
    approval::choose(lang, least, most, options)
}
