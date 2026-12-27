//! English patterns. Each named place gets a part or the already-laid-out parts of another sentence.

use crate::{Device, Part, Sentence, parts::Filling};

struct Pattern {
    one: &'static str,
    other: Option<&'static str>,
    places: &'static [&'static str],
}

macro_rules! table {
    ($($key:ident ($resource:literal) $one:literal $(, $other:literal)? [$($place:ident),*];)*) => {
        /// Identifies the outer sentence, never its position on the page.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Key {
            $(#[doc = $resource] $key,)*
        }

        impl Key {
            /// Every key in the table, in table order.
            pub const ALL: &'static [Self] = &[$(Self::$key),*];

            fn pattern(self) -> Pattern {
                match self {
                    $(Self::$key => Pattern {
                        one: $one,
                        other: table!(@other $($other)?),
                        places: &[$(stringify!($place)),*],
                    },)*
                }
            }
        }
    };
    (@other $other:literal) => { Some($other) };
    (@other) => { None };
}

pub(crate) fn words(key: Key) -> Sentence {
    say(key, [])
}

/// Lay out a pattern's single form. A place with no filling is left empty and a filling no place
/// names is dropped: neither `say` nor `count` may panic and end the app.
pub(crate) fn say<const N: usize>(key: Key, fill: [Filling; N]) -> Sentence {
    let pattern = key.pattern();
    lay_out(key, pattern.one, pattern.places, &fill)
}

/// Lay out the form for one thing when `count` is 1, and the other form for every other count. The sentence only shows the number if
/// it's among the fillings, too.
pub(crate) fn say_many<const N: usize>(key: Key, count: u64, fill: [Filling; N]) -> Sentence {
    let pattern = key.pattern();
    let form = (pattern.other)
        .filter(|_| count != 1)
        .unwrap_or(pattern.one);
    lay_out(key, form, pattern.places, &fill)
}

pub(crate) fn count(key: Key, count: usize) -> Sentence {
    let pattern = key.pattern();
    let branch = match (count, pattern.other) {
        (1, _) | (_, None) => pattern.one,
        (_, Some(other)) => other,
    };
    // Fill by place name rather than position: a non-plural key passed to `count` may have
    // other places, which nobody fills here, or no `{count}` in its pattern, which drops it.
    let fill: Vec<Filling> = pattern
        .places
        .iter()
        .map(|place| {
            if *place == "count" {
                crate::parts::number(count)
            } else {
                Vec::new()
            }
        })
        .collect();
    lay_out(key, branch, pattern.places, &fill)
}

pub(crate) fn line_key_gone_key(device: Device) -> Key {
    match device {
        Device::AndroidPhone => Key::LineKeyGone,
        Device::IPhone | Device::IPad | Device::Computer => Key::LineKeyGoneElsewhere,
    }
}

fn lay_out(key: Key, mut pattern: &str, places: &[&str], fill: &[Filling]) -> Sentence {
    let mut parts = Vec::new();
    while let Some((before, argument)) = pattern.split_once('{') {
        let Some((place, after)) = argument.split_once('}') else {
            // Malformed patterns never come from the checked table, but must not loop or panic.
            parts.push(Part::Words(before.to_owned()));
            return Sentence { key, parts };
        };
        if !before.is_empty() {
            parts.push(Part::Words(before.to_owned()));
        }
        if let Some(at) = places.iter().position(|name| *name == place)
            && let Some(filling) = fill.get(at)
        {
            parts.extend(filling.iter().cloned());
        }
        pattern = after;
    }
    if !pattern.is_empty() {
        parts.push(Part::Words(pattern.to_owned()));
    }
    Sentence { key, parts }
}

table! {
    AFonso ("a_fonso") "a Fonso" [];
    AFonsoFirst ("a_fonso_first") "A Fonso" [];
    AccessAdd ("access_add") "Add the plugin “{name}”?" [name];
    AccessAskedName ("access_asked_name") "It asked for the name “{name}”." [name];
    AccessCan ("access_can") "It will be able to:" [];
    AccessGive ("access_give") "Give the plugin “{name}” more access?" [name];
    AccessGivePart ("access_give_part") "Give {module} more access?" [module];
    AccessGiveUnknown ("access_give_unknown") "Give “{name}” more access?" [name];
    AccessListAll ("access_list_all") "See the secrets in “{name}”, without reading them" [name];
    AccessListOne ("access_list_one") "See that “{name}” exists, without reading it" [name];
    AccessNothing ("access_nothing") "It asks for no access. You can give it access later." [];
    AccessReadAll ("access_read_all") "Read every secret in “{name}”" [name];
    AccessReadOne ("access_read_one") "Read “{name}”" [name];
    ActAllow ("act_allow") "Allow" [];
    ActAllowAll ("act_allow_all") "Allow all {count}" [count];
    ActAllowBoth ("act_allow_both") "Allow both" [];
    ActAllowOnce ("act_allow_once") "Allow once" [];
    ActAllowRevoked ("act_allow_revoked") "Allow until revoked" [];
    ActAllowSome ("act_allow_some") "Allow {count} of {total}" [count, total];
    ActApprove ("act_approve") "Approve" [];
    ActDecline ("act_decline") "Decline" [];
    AnotherComputer ("another_computer") "another computer" [];
    AppliesCore ("applies_core") "Applies when CortexKit restarts on {computer}" [computer];
    AppliesNewChats ("applies_new_chats") "Applies to new chats" [];
    AppliesNext ("applies_next") "Applies the next time {module} starts" [module];
    AppliesNow ("applies_now") "Applies right away" [];
    AppliesReconnect ("applies_reconnect") "Applies when {module} reconnects" [module];
    AppliesRestart ("applies_restart") "Applies when {module} restarts" [module];
    AppliesUnknown ("applies_unknown") "It isn’t known when this applies" [];
    ApprovalAccessAdded ("approval_access_added") "Access added" [];
    ApprovalAllowed ("approval_allowed") "Allowed" [];
    ApprovalAlready ("approval_already") "Already answered: “{choice}”" [choice];
    ApprovalAlwaysAllowed ("approval_always_allowed") "Always allowed" [];
    ApprovalAskedOn ("approval_asked_on") "Asked on {computer}" [computer];
    ApprovalAway ("approval_away") "This approval opens as soon as {computer} answers again." [computer];
    ApprovalByFonso ("approval_by_fonso") "A Fonso answered: “{choice}”" [choice];
    ApprovalContinue ("approval_continue") "Answer within {time} to continue now" [time];
    ApprovalDeclined ("approval_declined") "Declined" [];
    ApprovalElsewhere ("approval_elsewhere") "Answer this on another device." [];
    ApprovalEndUnknown ("approval_end_unknown") "It’s still open. {device} doesn’t know until when." [device];
    ApprovalEverywhere ("approval_everywhere") "On every computer" [];
    ApprovalExpired ("approval_expired") "Expired" [];
    ApprovalExpiredUnanswered ("approval_expired_unanswered") "Expired without an answer" [];
    ApprovalExpiresIn ("approval_expires_in") "Expires in {time}" [time];
    ApprovalFiledBy ("approval_filed_by") "From {part}" [part];
    ApprovalFonsoAllowed ("approval_fonso_allowed") "A Fonso allowed it" [];
    ApprovalFonsoDecides ("approval_fonso_decides") "A Fonso decides this one. There’s nothing for you to do." [];
    ApprovalFonsoDeclined ("approval_fonso_declined") "A Fonso declined it" [];
    ApprovalGone ("approval_gone") "This approval isn’t available" [];
    ApprovalGoneFrom ("approval_gone_from") "{computer} no longer has it. It may have been answered, withdrawn or expired." [computer];
    ApprovalInforms ("approval_informs") "Nothing to answer here. The details below say what to do." [];
    ApprovalNeeded ("approval_needed") "Approval needed" [];
    ApprovalNotBuilt ("approval_not_built") "This version of Alfonso can’t allow this kind of request. You can still decline it." [];
    ApprovalNotKnown ("approval_not_known") "It isn’t known whether this was allowed. Look on {computer}." [computer];
    ApprovalOn ("approval_on") "On {computer}" [computer];
    ApprovalOpenNewer ("approval_open_newer") "Open the newer one" [];
    ApprovalOpenPermissions ("approval_open_permissions") "Open Permissions" [];
    ApprovalOpening ("approval_opening") "Opening approval" [];
    ApprovalOtherDevice ("approval_other_device") "Answered on another device: “{choice}”" [choice];
    ApprovalOtherDeviceAllowed ("approval_other_device_allowed") "Allowed on another device" [];
    ApprovalOtherDeviceDeclined ("approval_other_device_declined") "Declined on another device" [];
    ApprovalReplaced ("approval_replaced") "This request was replaced by a newer one" [];
    ApprovalSending ("approval_sending") "Sending your answer…" [];
    ApprovalSignInOn ("approval_sign_in_on") "Sign in on {computer}" [computer];
    ApprovalSilence ("approval_silence") "If you don’t answer: “{choice}”" [choice];
    ApprovalTrial ("approval_trial") "What a trial has shown" [];
    ApprovalUnclear ("approval_unclear") "Already answered: a choice this app cannot name" [];
    ApprovalUnsure ("approval_unsure") "Checking your answer…" [];
    ApprovalVerifying ("approval_verifying") "Waiting for you to verify it’s you…" [];
    ApprovalWithdrawn ("approval_withdrawn") "Withdrawn before you answered" [];
    ApprovalWorkerTitle ("approval_worker_title") "A worker asked: ‹{text}›." [text];
    ApprovalYouAllowed ("approval_you_allowed") "You allowed it" [];
    ApprovalYouChose ("approval_you_chose") "You chose: “{choice}”" [choice];
    ApprovalYouDeclined ("approval_you_declined") "You declined it" [];
    AskedFrom ("asked_from") "Asked from {computer}" [computer];
    AskerNotYours ("asker_not_yours") "Not one of your Fonsos." [];
    AskerOther ("asker_other") "A program on {computer}" [computer];
    AskerUnknown ("asker_unknown") "A Fonso {device} doesn’t know" [device];
    AskerWorker ("asker_worker") "A worker" [];
    BellWorker ("bell_worker") "One of {who}’s workers" [who];
    CantReach ("cant_reach") "Can’t reach {computer}" [computer];
    CapabilitiesTitle ("capabilities_title") "What it can do" [];
    ChangedBy ("changed_by") "Changed by {who}" [who];
    ChangedByWorker ("changed_by_worker") "Changed by one of {who}’s workers" [who];
    ChangedOthers ("changed_others") "A person or another program changed it, too." [];
    ChangedQuick ("changed_quick") "Changed in a quick session" [];
    ChangedUnknown ("changed_unknown") "It isn’t known who changed it." [];
    ChangedWhile ("changed_while") "Changed while a command of {who} ran." [who];
    ChangedWhileQuick ("changed_while_quick") "Changed while a command of a quick session ran." [];
    ChangedWhileWorker ("changed_while_worker") "Changed while a command of one of {who}’s workers ran." [who];
    ChangedWrote ("changed_wrote") "{who} wrote: “{text}”" [who, text];
    ChangedWroteQuick ("changed_wrote_quick") "The quick session wrote: “{text}”" [text];
    ChangedWroteWorker ("changed_wrote_worker") "The worker wrote: “{text}”" [text];
    CheckEverywhere ("check_everywhere") "on every computer" [];
    CheckLine ("check_line") "{who} · “{choice}” · {place}" [who, choice, place];
    CheckLineNobody ("check_line_nobody") "“{choice}” · {place}" [choice, place];
    CheckOn ("check_on") "on {computer}" [computer];
    CheckTitle ("check_title") "Verify it’s you" [];
    ChoiceAlways ("choice_always") "Always allow" [];
    ChoiceForNow ("choice_for_now") "Allow" [];
    ChoiceThenATap ("choice_then_a_tap") "From then on a tap is enough for everyday permissions like this one." [];
    ChoiceUnreadable ("choice_unreadable") "This version of Alfonso can’t read this choice." [];
    CodeChanged ("code_changed") "Something changed on the computer since this card was made. Start it again where you began it." [];
    CodeDecided ("code_decided") "This request was already answered." [];
    CodeExpired ("code_expired") "This request has expired. The Fonso has to ask again." [];
    CodeGrantConflict ("code_grant_conflict") "Another permission is in the way of this one. Look under Permissions." [];
    CodeHomeElsewhere ("code_home_elsewhere") "The secrets are kept on another computer." [];
    CodeInvalid ("code_invalid") "The computer didn’t accept the approval. It may have expired or been answered already." [];
    CodeKeyUnproven ("code_key_unproven") "The computer hasn’t confirmed {device}’s key for approvals yet. Try again in a moment." [device];
    CodeNameUsed ("code_name_used") "Another plugin already has this name. Start it again with another name." [];
    CodeNoKeys ("code_no_keys") "The computer doesn’t have {device}’s keys yet. Try again." [device];
    CodeNoPairing ("code_no_pairing") "The computer couldn’t check {device}’s pairing just now. Try again." [device];
    CodeNoPrograms ("code_no_programs") "{computer} doesn’t accept sudo passwords yet." [computer];
    CodeNotFound ("code_not_found") "The computer has no such secret, or doesn’t let {device} use secrets." [device];
    CodeNotGenuine ("code_not_genuine") "Only a release build of Alfonso can approve this." [];
    CodeNotUnderstood ("code_not_understood") "The computer didn’t accept the request. This version of Alfonso may not match the computer’s." [];
    CodeOther ("code_other") "The computer refused the request." [];
    CodeOtherKeys ("code_other_keys") "The computer holds other keys for {device}. {device_first} can’t store or approve secrets until it’s paired again." [device, device_first];
    CodeRemoteSetup ("code_remote_setup") "The computer can’t tell which computer keeps the secrets." [];
    CodeReplaced ("code_replaced") "The saved key changed or was removed." [];
    CodeRevoking ("code_revoking") "The computer is still taking other permissions back. Try again in a moment." [];
    CodeSetup ("code_setup") "The computer isn’t set up to store secrets yet." [];
    CodeStore ("code_store") "The computer couldn’t save that. Nothing changed. Try again." [];
    CodeSyncNotReady ("code_sync_not_ready") "{computer} isn’t sharing keys with your other computers yet." [computer];
    CodeTooLarge ("code_too_large") "This is larger than the computer accepts." [];
    ComparisonRest ("comparison_rest") "Everything else is the same as {version}." [version];
    ComparisonTitle ("comparison_title") "What changed" [];
    ComputerMarked ("computer_marked") "{name} · {id}" [name, id];
    CoversFonso ("covers_fonso") "Covers only this Fonso, not its workers." [];
    CoversWhatAsked ("covers_what_asked") "Covers only what asked." [];
    CoversWorker ("covers_worker") "Covers only this worker." [];
    CoversWorkers ("covers_workers") "Covers the Fonso and all its workers." [];
    Details ("details") "Details" [];
    EffectChange ("effect_change") "Change" [];
    EffectCore ("effect_core") "Restarts CortexKit on {computer}" [computer];
    EffectGoesBack ("effect_goes_back") "The settings go back to an earlier version." [];
    EffectMatches ("effect_matches") "Afterwards, the computer applies the new settings. Parts of CortexKit may start, stop or restart to match them." [];
    EffectRead ("effect_read") "Read" [];
    EffectReconnect ("effect_reconnect") "The open connections of {module} close and open again." [module];
    EffectRestart ("effect_restart") "Restarts {module}" [module];
    EffectSend ("effect_send") "Send" [];
    EffectTogether ("effect_together") "All new settings of {module} take effect together." [module];
    EffectWaitsCore ("effect_waits_core") "Waits until CortexKit restarts on {computer}." [computer];
    EffectWaitsStart ("effect_waits_start") "{module} isn’t running, so this waits until it starts." [module];
    EntryAdded ("entry_added") "Added" [];
    EntryChanged ("entry_changed") "Changed" [];
    EntryRemoved ("entry_removed") "Removed" [];
    EscapeKeepsRunning ("escape_keeps_running") "Keeps running after you answer." [];
    EscapeLookalikes ("escape_lookalikes") "Underlined characters can look like other characters. Check them before you tap Run once." [];
    EscapeLookalikesAlways ("escape_lookalikes_always") "Underlined characters can look like other characters. Check them before you tap Run once or Always allow." [];
    EscapeLookalikesOnly ("escape_lookalikes_only") "Underlined characters can look like other characters." [];
    EscapeTitle ("escape_title") "Run one command outside the sandbox?" [];
    EscapeWarning ("escape_warning") "Runs outside the sandbox, with full access to your logins and files." [];
    ExpectsInWords ("expects_in_words") "What {who} expects" [who];
    FarText ("far_text") "{who} can use “{secret}” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions." [who, secret];
    FarTextMany ("far_text_many") "{who} can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions." [who];
    FarTitle ("far_title") "Lasts until you revoke it" [];
    FieldCleared ("field_cleared") "What you typed was cleared from this screen, so type it again." [];
    FieldSealed ("field_sealed") "Sealed on {device}. Only {requester} on {computer} can open it." [device, requester, computer];
    FieldSealedNobody ("field_sealed_nobody") "Sealed on {device}. Only {computer} can open it." [device, computer];
    FieldTooLong ("field_too_long") "Too long for this request." [];
    FieldTypeFirst ("field_type_first") "Type it first." [];
    FieldTypeHere ("field_type_here") "Type it here" [];
    FileAdopts ("file_adopts") "Accepts this file as it was changed by hand" [];
    FileGone ("file_gone") "Accepts that this file is gone" [];
    FileWrites ("file_writes") "Changes this file" [];
    FoldersProjects ("folders_projects") "Projects" [];
    GlanceFrom ("glance_from") "From {computer}" [computer];
    GlanceMedia ("glance_media") "{cost} · {who}: “{output}”" [cost, who, output];
    GlanceRecoveryFile ("glance_recovery_file") "Make a recovery passkey file" [];
    GlanceSpending ("glance_spending") "Spending limit reached." [];
    GlanceUnreadable ("glance_unreadable") "This version of Alfonso can’t read this request." [];
    HereAway ("here_away") "{computer} can’t be reached." [computer];
    HereConfirm ("here_confirm") "Confirm {device} on {computer} first. Until then, its secrets can’t be used from {device}. On {computer}, open Computers and allow vault use for {device}, or run the command below." [device, computer];
    HereElsewhere ("here_elsewhere") "This is on a computer that {device} isn’t paired with. Answer on a computer." [device];
    HereNoFinger ("here_no_finger") "To approve this, add a fingerprint or your face in {settings}. On {device}, {lock} alone isn’t enough." [settings, device, lock];
    HereNoLock ("here_no_lock") "To approve this, set up {lock} on {device}." [device, lock];
    HereNoPhones ("here_no_phones") "Phone access is off for the vault on {computer}." [computer];
    HereNoSensor ("here_no_sensor") "{device} can’t approve this. It needs a fingerprint or your face to verify it’s you, and it has no sensor for either. Approve on another device." [device];
    HereNotAccepted ("here_not_accepted") "{device} isn’t set up to approve on {computer} yet. You can still decline." [device, computer];
    HerePreparing ("here_preparing") "Setting {device} up to approve on {computer}…" [device, computer];
    HereRefused ("here_refused") "{device} can’t approve for this vault. Use a computer." [device];
    HolderAutomation ("holder_automation") "The flow “{flow}”, version {version}" [flow, version];
    HolderComputer ("holder_computer") "Each computer" [];
    HolderOnly ("holder_only") "{who} only" [who];
    HolderPackage ("holder_package") "The package “{package}”" [package];
    HolderProject ("holder_project") "Everyone in “{project}”" [project];
    HolderWithWorkers ("holder_with_workers") "{who} and its workers" [who];
    HowLong ("how_long") "How long" [];
    InstallRunsElsewhere ("install_runs_elsewhere") "Runs on another computer" [];
    InstallRunsOn ("install_runs_on") "Runs on {computer}" [computer];
    InstallSaysItself ("install_says_itself") "What it says about itself" [];
    InstallText ("install_text") "Allowing installs this version of the flow and lets it use everything listed, until it’s uninstalled or its version changes." [];
    InstallTitle ("install_title") "Install the flow “{flow}”?" [flow];
    InstallVersion ("install_version") "Version {version}" [version];
    InstallYouAllow ("install_you_allow") "What you allow" [];
    KeyBasic ("key_basic") "Sign in as {name} with this token" [name];
    KeyBearer ("key_bearer") "Key goes in the Authorization header, as a bearer token" [];
    KeyHeader ("key_header") "Key goes in the {name} header" [name];
    KeyJson ("key_json") "Key goes in the JSON body at {name}" [name];
    KeyPlaceUnknown ("key_place_unknown") "Key goes in a place this app doesn’t know." [];
    KeyQuery ("key_query") "Key goes in the {name} query parameter" [name];
    LastsDay ("lasts_day") "For a day" [];
    LastsHour ("lasts_hour") "For an hour" [];
    LastsHourFromNow ("lasts_hour_from_now") "For an hour after you allow it" [];
    LastsInstalled ("lasts_installed") "As long as this version is installed" [];
    LastsOnce ("lasts_once") "Once" [];
    LastsRevoked ("lasts_revoked") "Until you revoke it" [];
    LastsUntil ("lasts_until") "Until {time}" [time];
    LineChanged ("line_changed") "The request changed. Review it again." [];
    LineChoiceGone ("line_choice_gone") "This request changed while you were choosing. “{choice}” is gone; your other choices are kept." [choice];
    LineChoicesGone ("line_choices_gone") "This request changed while you were choosing. {choices} are gone; your other choices are kept." [choices];
    LineChoicesGoneUnnamed ("line_choices_gone_unnamed") "This request changed while you were choosing. One of your choices is gone; the others are kept.", "This request changed while you were choosing. {count} of your choices are gone; the others are kept." [count];
    LineConfirmationNowNeeded ("line_confirmation_now_needed") "Nothing was approved. This request now needs your confirmation." [];
    LineKeyGone ("line_key_gone") "Android has deleted {device}’s approval key, for example because the screen lock was changed. Set up approvals again." [device];
    LineKeyGoneElsewhere ("line_key_gone_elsewhere") "{device} can’t use its approval key any more. Set up approvals again." [device];
    LineNoCheck ("line_no_check") "{device} couldn’t verify it’s you. Try again." [device];
    LineNoFinger ("line_no_finger") "{device} needs a fingerprint or your face to verify it’s you; {lock} alone isn’t enough. Add one in {settings}." [device, lock, settings];
    LineNoScreenLock ("line_no_screen_lock") "{device} doesn’t have {lock}, so it can’t verify it’s you. Set one up in {settings}." [device, lock, settings];
    LineNoSensor ("line_no_sensor") "{device} can’t verify it’s you. It needs a fingerprint or your face for that and has no sensor for either. Approve on another device." [device];
    LineNotAnswered ("line_not_answered") "The request wasn’t answered. Try again." [];
    LineNotOffered ("line_not_offered") "This choice is no longer offered. Open the card again." [];
    LineNotSent ("line_not_sent") "Nothing was sent. {computer} couldn’t be reached." [computer];
    LineNothingApproved ("line_nothing_approved") "Nothing was approved. Verifying it’s you didn’t complete." [];
    LinePhoneNotAccepted ("line_phone_not_accepted") "{device} can’t answer approvals on {computer}." [device, computer];
    LineReplaced ("line_replaced") "This request changed while you had it open. Please look again." [];
    LineWrongChoices ("line_wrong_choices") "This choice couldn’t be sent. Check the card and choose again." [];
    ListAndMore ("list_and_more") "{things} and {count} more" [things, count];
    ListComma ("list_comma") "{first}, {second}" [first, second];
    ListThree ("list_three") "{first}, {second} and {third}" [first, second, third];
    ListTwo ("list_two") "{first} and {second}" [first, second];
    LockPasscode ("lock_passcode") "a passcode" [];
    LockPassword ("lock_password") "a password" [];
    LockScreenLock ("lock_screen_lock") "a screen lock" [];
    LoginNeverSeen ("login_never_seen") "The Fonso never sees the password. The computer types it into the sign-in form." [];
    LoginPressed ("login_pressed") "The Fonso never sees the password. The computer types it into the sign-in form and presses the sign-in button." [];
    LoginPresses ("login_presses") "Also presses the sign-in button" [];
    MediaADay ("media_a_day") "{amount} a day" [amount];
    MediaALimit ("media_a_limit") "a spending limit" [];
    MediaAMonth ("media_a_month") "{amount} a month" [amount];
    MediaAProject ("media_a_project") "A project" [];
    MediaAProvider ("media_a_provider") "a provider {device} doesn’t know" [device];
    MediaASignIn ("media_a_sign_in") "A sign-in" [];
    MediaAWorkspace ("media_a_workspace") "A workspace" [];
    MediaAll ("media_all") "All generated media" [];
    MediaAllowOnce ("media_allow_once") "Approve once" [];
    MediaAllowances ("media_allowances") "{count} allowances" [count];
    MediaAnAllowance ("media_an_allowance") "an allowance" [];
    MediaAskEveryTime ("media_ask_every_time") "Ask every time" [];
    MediaAskedBy ("media_asked_by") "Why you’re asked" [];
    MediaCost ("media_cost") "Cost" [];
    MediaCostShort ("media_cost_short") "Cost: {amount}" [amount];
    MediaDefaultAsk ("media_default_ask") "No allowance set · Ask every time (default)" [];
    MediaDeny ("media_deny") "Decline" [];
    MediaEstimateShort ("media_estimate_short") "Estimate: {amount} · To reserve: {reserved}" [amount, reserved];
    MediaEstimatedCost ("media_estimated_cost") "Estimated cost" [];
    MediaEveryone ("media_everyone") "Everyone" [];
    MediaExceeds ("media_exceeds") "This request exceeds {what}." [what];
    MediaImages ("media_images") "Images" [];
    MediaLeft ("media_left") "{amount} left" [amount];
    MediaLimits ("media_limits") "{count} spending limits" [count];
    MediaMayCostMore ("media_may_cost_more") "The provider may charge more than the reserved amount." [];
    MediaModel ("media_model") "Model" [];
    MediaMusic ("media_music") "Music" [];
    MediaOneOff ("media_one_off") "One-off {amount}" [amount];
    MediaOnlyThisOne ("media_only_this_one") "Approve once covers this request only." [];
    MediaOther ("media_other") "Other media" [];
    MediaSpeech ("media_speech") "Speech" [];
    MediaSpendingLimit ("media_spending_limit") "Spending limit" [];
    MediaToReserve ("media_to_reserve") "{amount} · {reserved} to reserve" [amount, reserved];
    MediaTranscription ("media_transcription") "Transcription" [];
    MediaUnshown ("media_unshown") "Can’t be shown on {device}" [device];
    MediaVideo ("media_video") "Video" [];
    MediaWants ("media_wants") "{who} wants to make “{output}”" [who, output];
    MediaWantsUnnamed ("media_wants_unnamed") "{who} wants to make generated media" [who];
    NameAlone ("name_alone") "{text}" [text];
    NeitherNeverSeen ("neither_never_seen") "The Fonso never sees these secrets." [];
    NoContradicts ("no_contradicts") "This request contradicts itself, so it can’t be allowed. Decline it." [];
    NoFonso ("no_fonso") "This request doesn’t say which Fonso asks, so it can’t be allowed." [];
    NoHiddenValue ("no_hidden_value") "A value in this request is hidden, and {device} can’t tell whether it changes. So it can’t be allowed here." [device];
    NoMoreThanShown ("no_more_than_shown") "There’s more in this request than this version of Alfonso can show, so it can’t be allowed here." [];
    NoNeedsMore ("no_needs_more") "This request needs something besides your approval, and this version of Alfonso can’t ask for it." [];
    NoNewer ("no_newer") "This request needs a newer version of Alfonso. Update the app, or answer it on another device." [];
    NoNotReadYet ("no_not_read_yet") "Checking the request on {computer}…" [computer];
    NoOtherComputer ("no_other_computer") "This flow runs on another computer, so it can’t be allowed here." [];
    NoOtherVault ("no_other_vault") "This request names the vault of another computer, so you can only decline it." [];
    NoRequestOver ("no_request_over") "This request has expired. The Fonso has to ask again." [];
    NoTooMany ("no_too_many") "This needs {count} signatures. Answer it on a computer." [count];
    NoTooOld ("no_too_old") "Update CortexKit on {computer} to approve this here." [computer];
    NoUnreadable ("no_unreadable") "This request can’t be read here, so it can’t be allowed." [];
    NoWordsUnreadable ("no_words_unreadable") "What this flow says about itself can’t be read, so it can’t be allowed here." [];
    NothingAllowed ("nothing_allowed") "Nothing was allowed. {reason}" [reason];
    NumberEight ("number_eight") "eight" [];
    NumberFive ("number_five") "five" [];
    NumberFour ("number_four") "four" [];
    NumberNine ("number_nine") "nine" [];
    NumberSeven ("number_seven") "seven" [];
    NumberSix ("number_six") "six" [];
    NumberTen ("number_ten") "ten" [];
    NumberThree ("number_three") "three" [];
    NumberTwo ("number_two") "two" [];
    OfferArmed ("offer_armed") "Tap again to allow" [];
    OfferArmedDanger ("offer_armed_danger") "Tap again to allow this much broader access" [];
    OfferArmedDecline ("offer_armed_decline") "Tap again to choose this" [];
    OfferChecks ("offer_checks") "Verify it’s you to approve" [];
    OfferDanger ("offer_danger") "Danger zone" [];
    OfferDangerExplained ("offer_danger_explained") "These allow much more than this request asks for." [];
    OnNoLength ("on_no_length") "The requests switched on don’t share a duration. Switch one off to allow the rest." [];
    OnNone ("on_none") "Switch on at least one request to allow it." [];
    OnNotUsable ("on_not_usable") "This request has changed. Open it again." [];
    OnlyAppNotProven ("only_app_not_proven") "{device} can’t prove that it runs the official Alfonso app, so it can’t approve running this command. You can still decline." [device];
    OnlyHidden ("only_hidden") "This request has characters {device} can’t show, so it can’t be allowed from here. You can still decline it." [device];
    OnlyInput ("only_input") "Something has to be typed in for this, and this version of Alfonso can’t do that yet. You can still decline it." [];
    OnlyMethods ("only_methods") "Only {methods} requests" [methods];
    OnlyNoComputer ("only_no_computer") "{device} doesn’t know which computer this is about, so it can’t be allowed from here. You can still decline it." [device];
    OnlyUnanswerable ("only_unanswerable") "This version of Alfonso can’t read this request, so it can’t be answered here." [];
    OnlyUnreadable ("only_unreadable") "This version of Alfonso can’t read what {who} asks for, so it can’t be allowed here. You can still decline it." [who];
    OnlyUnreadableNobody ("only_unreadable_nobody") "This version of Alfonso can’t read this request, so it can’t be allowed here. You can still decline it." [];
    OpenSettings ("open_settings") "Open settings" [];
    OutcomeChatEnded ("outcome_chat_ended") "Approved, but it didn’t run: the Fonso’s chat ended first." [];
    OutcomeDone ("outcome_done") "Done" [];
    OutcomeNewer ("outcome_newer") "Approved. Update the app to see what happened next." [];
    OutcomeNotDone ("outcome_not_done") "Approved, but it didn’t run." [];
    OutcomeNotRecorded ("outcome_not_recorded") "Approved, but it didn’t run: the computer couldn’t record the permission." [];
    OutcomeRefused ("outcome_refused") "Approved, but it didn’t run: it was refused when it was about to run." [];
    OutcomeSettingsAllowed ("outcome_settings_allowed") "The computer checks the approval before it changes anything." [];
    OutcomeTargetGone ("outcome_target_gone") "Approved, but it didn’t run: what it was for is no longer there." [];
    OutcomeUnknown ("outcome_unknown") "Approved; the result is unknown" [];
    OutcomeVaultAccessAllowed ("outcome_vault_access_allowed") "It can use this access now." [];
    OutcomeVaultAccessNewPlugin ("outcome_vault_access_new_plugin") "The plugin can sign in now." [];
    OutcomeWaiting ("outcome_waiting") "Waiting for the Fonso to act on it." [];
    PartOfAft ("part_of_aft") "Agent Foundational Toolkit" [];
    PartOfAstrocyte ("part_of_astrocyte") "Spending Tracker" [];
    PartOfBasal ("part_of_basal") "Automations" [];
    PartOfBroca ("part_of_broca") "Model Runner" [];
    PartOfCallosum ("part_of_callosum") "Connected Devices" [];
    PartOfCerebellum ("part_of_cerebellum") "Browser and Computer Use" [];
    PartOfCingulate ("part_of_cingulate") "Approvals" [];
    PartOfCkbus ("part_of_ckbus") "Message Bus" [];
    PartOfClaustrum ("part_of_claustrum") "Credential Vault" [];
    PartOfColliculus ("part_of_colliculus") "Voice and Media" [];
    PartOfCore ("part_of_core") "CortexKit" [];
    PartOfEngram ("part_of_engram") "Backup and Restore" [];
    PartOfEntorhinal ("part_of_entorhinal") "Fonsos and Projects" [];
    PartOfFusiform ("part_of_fusiform") "Model Catalog" [];
    PartOfInspect ("part_of_inspect") "Process Inspector" [];
    PartOfInsula ("part_of_insula") "Usage Limits" [];
    PartOfMagicContext ("part_of_magic_context") "Context and Memory Manager" [];
    PartOfMcp ("part_of_mcp") "MCP Gateway" [];
    PartOfMotor ("part_of_motor") "Remote Builds" [];
    PartOfNatsHub ("part_of_nats_hub") "Message Bus Hub" [];
    PartOfNatsServer ("part_of_nats_server") "Message Bus Server" [];
    PartOfOccipital ("part_of_occipital") "Chat Views" [];
    PartOfOther ("part_of_other") "Unnamed service" [];
    PartOfPlexus ("part_of_plexus") "Service Connections" [];
    PartOfPrefrontal ("part_of_prefrontal") "Agent Coordination" [];
    PartOfStriatum ("part_of_striatum") "AI Model Routing" [];
    PartOfSynapse ("part_of_synapse") "Local AI Engine" [];
    PartOfThalamus ("part_of_thalamus") "Third-Party Harnesses" [];
    PartOfWernicke ("part_of_wernicke") "Chat Bots" [];
    Parts ("parts") "{first} · {second}" [first, second];
    PermSheetAndMore ("perm_sheet_and_more") "{computers} and {count} more" [computers, count];
    PermSheetOn ("perm_sheet_on") "On {computers}" [computers];
    PermissionInstall ("permission_install") "Install this?" [];
    PermissionInstallUse ("permission_install_use") "Install and allow this access?" [];
    PermissionKeep ("permission_keep") "Keep these permissions?" [];
    PermissionMany ("permission_many") "Allow these {count} permissions?" [count];
    PermissionManyInstall ("permission_many_install") "Install this and allow {count} permissions?" [count];
    PermissionManyKeep ("permission_many_keep") "Keep these {count} permissions?" [count];
    PermissionReplaces ("permission_replaces") "Replaces an earlier permission", "Replaces {count} earlier permissions" [count];
    PermissionUse ("permission_use") "Allow this access?" [];
    PickAtLeast ("pick_at_least") "Choose at least {minimum}" [minimum];
    PickBetween ("pick_between") "Choose {minimum} to {maximum}" [minimum, maximum];
    PickExactly ("pick_exactly") "Choose {count}" [count];
    PickFirstIn ("pick_first_in") "Choose in “{section}” first." [section];
    PickFirstOne ("pick_first_one") "Choose one {noun} first." [noun];
    PickFirstSome ("pick_first_some") "Choose at least one {noun} first." [noun];
    PickMore ("pick_more") "{count} more, only with all of it." [count];
    PickMoreMailboxes ("pick_more_mailboxes") "1 more mailbox, only with the whole account.", "{count} more mailboxes, only with the whole account." [count];
    PickNoNew ("pick_no_new") "What’s new in {thing} no longer comes along." [thing];
    PickNoNewMailboxes ("pick_no_new_mailboxes") "New mailboxes in {account} no longer come along." [account];
    PickNoNewMailboxesNorMore ("pick_no_new_mailboxes_nor_more") "New mailboxes in {account} no longer come along, and neither does the one that isn’t listed.", "New mailboxes in {account} no longer come along, and neither do the {count} that aren’t listed." [account, count];
    PickNoNewNorMore ("pick_no_new_nor_more") "What’s new in {thing} no longer comes along, and neither does the one that isn’t listed.", "What’s new in {thing} no longer comes along, and neither do the {count} that aren’t listed." [thing, count];
    PickNone ("pick_none") "Choose none" [];
    PickOneOrTwo ("pick_one_or_two") "Choose 1 or 2" [];
    PickStaysOut ("pick_stays_out") "Stays out unless you tick it" [];
    PickTooMany ("pick_too_many") "At most {maximum} can be ticked one by one." [maximum];
    PickUpTo ("pick_up_to") "Choose up to {maximum}" [maximum];
    PolicyFile ("policy_file") "The settings file of {module}" [module];
    PolicyHidden ("policy_hidden") "Changes. Its contents are hidden, so they can’t be shown here." [];
    PolicyOwn ("policy_own") "CortexKit’s own settings" [];
    PolicyPermissions ("policy_permissions") "What {module} says it needs" [module];
    PolicyProgram ("policy_program") "The approved program of {module}" [module];
    PolicySame ("policy_same") "No setting changes." [];
    ProgramNone ("program_none") "No program" [];
    ProgramUnreadable ("program_unreadable") "Something that this app can’t show" [];
    ProgramsAsk ("programs_ask") "Always allow these programs for this project?" [];
    ProgramsAskWorktrees ("programs_ask_worktrees") "Always allow these programs for this project and its other worktrees?" [];
    ProgramsFromNowOn ("programs_from_now_on") "From now on" [];
    ProgramsHidden ("programs_hidden") "These programs or folders have characters {device} can’t show, so they can’t be allowed from here." [device];
    ProgramsNotPlain ("programs_not_plain") "These programs or folders aren’t written as plain paths, so they can’t be allowed from here." [];
    ProgramsPrograms ("programs_programs") "Programs" [];
    ProgramsProject ("programs_project") "Project" [];
    ProgramsWarning ("programs_warning") "The Fonso can make these programs run any code, through their options or the project’s build files, with your full access." [];
    ProgramsWorktrees ("programs_worktrees") "Also in this project’s other worktrees" [];
    QuickProject ("quick_project") "In the project “{project}”" [project];
    Quoted ("quoted") "“{text}”" [text];
    ReachOnly ("reach_only") "Only on {computer}" [computer];
    ReplacesUnreadable ("replaces_unreadable") "The settings of {module} on {computer} can’t be read. Approving replaces them completely." [module, computer];
    RequestCallsItself ("request_calls_itself") "The request calls itself “{name}”." [name];
    ResourceAccount ("resource_account") "Account" [];
    ResourceEmail ("resource_email") "Email" [];
    ResourceFolder ("resource_folder") "Folder" [];
    ResourceHost ("resource_host") "Host" [];
    ResourceMailDomain ("resource_mail_domain") "Mail domain" [];
    ResourceRepository ("resource_repository") "Repository" [];
    ResourceTarget ("resource_target") "Target" [];
    ResourceWebsite ("resource_website") "Website" [];
    SafetyBalanced ("safety_balanced") "Balanced" [];
    SafetyCareful ("safety_careful") "Careful" [];
    SafetyCustom ("safety_custom") "Custom" [];
    SafetyFromTo ("safety_from_to") "{before} → {after}" [before, after];
    SafetyLocked ("safety_locked") "Locked" [];
    SafetyOpen ("safety_open") "Open" [];
    ScopeProject ("scope_project") "Project" [];
    ScopeWorkspace ("scope_workspace") "Workspace" [];
    SecretNeverSeen ("secret_never_seen") "The Fonso never sees the secret. The computer adds it to the Fonso’s requests." [];
    SecretSentOnly ("secret_sent_only") "Sent only to" [];
    SecretSignsIn ("secret_signs_in") "Signs in at" [];
    SecretSudoOn ("secret_sudo_on") "Used by sudo on {computer}" [computer];
    SecretsNeverSeen ("secrets_never_seen") "The Fonso never sees them. The computer adds them to the Fonso’s requests." [];
    SendAnswerAgain ("send_answer_again") "Send the answer again" [];
    SettingsAndroid ("settings_android") "Android’s settings" [];
    SettingsApp ("settings_app") "Settings" [];
    SettingsChangedInFiles ("settings_changed_in_files") "A setting was changed in CortexKit’s files", "{count} settings were changed in CortexKit’s files" [count];
    SettingsComputer ("settings_computer") "your computer’s settings" [];
    SettingsEmpty ("settings_empty") "empty" [];
    SettingsExact ("settings_exact") "Exact values" [];
    SettingsExpired ("settings_expired") "This request ended without an answer" [];
    SettingsFiles ("settings_files") "Settings files" [];
    SettingsHidden ("settings_hidden") "a hidden value" [];
    SettingsHiddenOther ("settings_hidden_other") "a different hidden value" [];
    SettingsHiddenSame ("settings_hidden_same") "the same hidden value" [];
    SettingsHiddenUnknown ("settings_hidden_unknown") "hidden, can’t tell" [];
    SettingsKeep ("settings_keep") "Keep the approved ones" [];
    SettingsKeepNote ("settings_keep_note") "If you keep the approved ones, the file stays as it is and its new values have no effect." [];
    SettingsLoosens ("settings_loosens") "Loosens a protection" [];
    SettingsNo ("settings_no") "off" [];
    SettingsNotSet ("settings_not_set") "not set" [];
    SettingsNotShown ("settings_not_shown") "Parts this app can’t show" [];
    SettingsNotYet ("settings_not_yet") "It doesn’t count until you approve it.", "They don’t count until you approve them." [];
    SettingsOn ("settings_on") "Settings on {computer}" [computer];
    SettingsPrograms ("settings_programs") "Programs that will run" [];
    SettingsSafety ("settings_safety") "Safety level" [];
    SettingsStillWait ("settings_still_wait") "The changes still wait, and a new request comes for them." [];
    SettingsUndo ("settings_undo") "Undo the change", "Undo the changes" [];
    SettingsUseNew ("settings_use_new") "Use the new settings" [];
    SettingsWhen ("settings_when") "When it takes effect" [];
    SettingsYes ("settings_yes") "on" [];
    SignInButtonThere ("sign_in_button_there") "This card has the button there, in Alfonso." [];
    SignSettingsTitle ("sign_settings_title") "Approve this settings change" [];
    SignedCannot ("signed_cannot") "This can’t be approved on {device}." [device];
    SignedChanged ("signed_changed") "The request changed. Nothing was sent." [];
    SignedCheckClock ("signed_check_clock") "Check the date and time on {device}." [device];
    SignedDeliveryOver ("signed_delivery_over") "The delivery deadline has passed." [];
    SignedNotVerified ("signed_not_verified") "The approval couldn’t be verified. Nothing was changed." [];
    SignedPermissionOver ("signed_permission_over") "This permission has expired." [];
    SignedTapNotSetUp ("signed_tap_not_set_up") "Couldn’t set this up on {computer}. Try again." [computer];
    SignedVaultAway ("signed_vault_away") "The vault couldn’t be reached in time. Nothing was allowed." [];
    SignedVaultNotAll ("signed_vault_not_all") "The vault didn’t allow everything that this flow needs, so it wasn’t installed." [];
    SignedVaultRefused ("signed_vault_refused") "The vault didn’t allow this. Nothing changed." [];
    SignedWrong ("signed_wrong") "The signature didn’t work. Nothing was sent." [];
    SomethingOn ("something_on") "Something on {computer}" [computer];
    Source ("source") "Source" [];
    SourceDefault ("source_default") "Default" [];
    SourceIn ("source_in") "Source ({language})" [language];
    SourceProject ("source_project") "Project setting" [];
    SourceUnknown ("source_unknown") "Set by something this app doesn’t know" [];
    SourceWorkspace ("source_workspace") "Workspace setting" [];
    SourceYours ("source_yours") "Your setting" [];
    SpendingFor ("spending_for") "For {fonso}" [fonso];
    StartsChangedActive ("starts_changed_active") "It is running an older program. It restarts on this plan’s program." [];
    StartsChangedTarget ("starts_changed_target") "Its program changed since that version. It restarts on the program now on disk." [];
    SubjectAbility ("subject_ability") "Ability" [];
    SubjectBot ("subject_bot") "Bot" [];
    SubjectConnection ("subject_connection") "Connection" [];
    SubjectCredential ("subject_credential") "Saved key" [];
    SubjectPackage ("subject_package") "Package" [];
    SubjectSecret ("subject_secret") "Secret" [];
    TextChanged ("text_changed") "The text has changed. Read it again." [];
    TextNotOpened ("text_not_opened") "Couldn’t open the text." [];
    TextOpening ("text_opening") "Opening…" [];
    TextScroll ("text_scroll") "Scroll down to allow" [];
    TextShownHere ("text_shown_here") "{label} · Shown only here" [label];
    TheComputer ("the_computer") "the computer" [];
    TheComputerFirst ("the_computer_first") "The computer" [];
    TheFonso ("the_fonso") "the Fonso" [];
    TheFonsoFirst ("the_fonso_first") "The Fonso" [];
    ThingLeftOut ("thing_left_out") "Left out. The computer won’t allow this one." [];
    ThingOver ("thing_over") "The time for this one is over." [];
    ThisComputer ("this_computer") "this computer" [];
    ThisComputerFirst ("this_computer_first") "This computer" [];
    ThisIPad ("this_ipad") "this iPad" [];
    ThisIPadFirst ("this_ipad_first") "This iPad" [];
    ThisIPhone ("this_iphone") "this iPhone" [];
    ThisIPhoneFirst ("this_iphone_first") "This iPhone" [];
    ThisPhone ("this_phone") "this phone" [];
    ThisPhoneFirst ("this_phone_first") "This phone" [];
    TicksNotRead ("ticks_not_read") "Couldn’t read what this allows. Try again." [];
    TicksReading ("ticks_reading") "Reading what this allows…" [];
    TicksToTheEnd ("ticks_to_the_end") "Scroll to the end to see what you allow." [];
    TryAgain ("try_again") "Try again" [];
    UndoNo ("undo_no") "{who} says it can’t be undone" [who];
    UndoUnknown ("undo_unknown") "{who} doesn’t know whether it can be undone" [who];
    UndoYes ("undo_yes") "{who} says it can be undone" [who];
    UnnamedThing ("unnamed_thing") "It has no name that {device} can check." [device];
    VaultAsking ("vault_asking") "Asking the vault on {computer}…" [computer];
    VaultCanClose ("vault_can_close") "You can close this page." [];
    VaultMaybe ("vault_maybe") "This may already be allowed. If {who} still needs it, it asks again. See Permissions." [who];
    VaultNotHeard ("vault_not_heard") "This is allowed, but {who} hasn’t been told. See Permissions." [who];
    VaultTelling ("vault_telling") "Telling {who}…" [who];
    VaultUnsure ("vault_unsure") "{computer} may have allowed it already. The same answer is sent again, and it counts only once." [computer];
    WantsLogin ("wants_login") "Sign in to {site} with the saved login “{login}”?" [site, login];
    WantsLoginSeveral ("wants_login_several") "Sign in with the saved login “{login}”?" [login];
    WantsSecret ("wants_secret") "{who} wants to use a secret" [who];
    WantsSecrets ("wants_secrets") "{who} wants to use {count} secrets" [who, count];
    WantsSsh ("wants_ssh") "{who} wants to log in to “{host}”" [who, host];
    WantsSudo ("wants_sudo") "{who} wants to run a command as the administrator" [who];
    WantsSudoAs ("wants_sudo_as") "{who} wants to run a command as “{user}”" [who, user];
    WhoAFonsoAsks ("who_a_fonso_asks") "A Fonso asks" [];
    WhoAWorkerAsks ("who_a_worker_asks") "A worker asks" [];
    WhoAsks ("who_asks") "{who} asks" [who];
    WhoQuick ("who_quick") "A quick session asks" [];
    WhoQuickInside ("who_quick_inside") "a quick session" [];
    WhoQuickName ("who_quick_name") "Quick session" [];
    WhoWorkerAsks ("who_worker_asks") "One of {who}’s workers asks" [who];
    WhyInWords ("why_in_words") "Why, in {who}’s words" [who];
    WithFace ("with_face") "{action} with your face" [action];
    WithFaceId ("with_face_id") "{action} with Face ID" [action];
    WithFingerprint ("with_fingerprint") "{action} with your fingerprint" [action];
    WithPassword ("with_password") "{action} with your password" [action];
    WithScreenLock ("with_screen_lock") "{action} with your screen lock" [action];
    WithThenVerify ("with_then_verify") "{action}, then verify it’s you" [action];
    WithTouchId ("with_touch_id") "{action} with Touch ID" [action];
    WithWindowsHello ("with_windows_hello") "{action} with Windows Hello" [action];
    WorkerInside ("worker_inside") "one of {who}’s workers" [who];
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        parts::{device_words, lock_words, number, settings_words},
        text,
    };

    fn filling_text(fill: Filling) -> String {
        text(&Sentence {
            key: Key::NameAlone,
            parts: fill,
        })
    }

    fn sample_fillings(places: &[&str], device: Device, first_device: bool) -> Vec<Filling> {
        places
            .iter()
            .map(|place| match *place {
                "device" => device_words(device, first_device),
                "device_first" => device_words(device, true),
                "lock" => lock_words(device),
                "settings" => settings_words(device),
                "count" => number(3),
                _ => vec![Part::Plain("sample".to_owned())],
            })
            .collect()
    }

    fn assert_no_placeholders(sentence: &Sentence) {
        let rendered = text(sentence);
        assert!(
            !rendered.contains('{') && !rendered.contains('}'),
            "unlaid place in {rendered:?}"
        );
    }

    #[test]
    fn say_and_count_never_fail_and_leave_missing_or_extra_fillings_cleanly() {
        for &key in Key::ALL {
            let pattern = key.pattern();
            assert_no_placeholders(&say(key, []));
            assert_no_placeholders(&say(key, [vec![Part::Plain("one".to_owned())]]));
            assert_no_placeholders(&say(
                key,
                [
                    vec![Part::Plain("one".to_owned())],
                    vec![Part::Plain("two".to_owned())],
                    vec![Part::Plain("three".to_owned())],
                    vec![Part::Plain("four".to_owned())],
                ],
            ));

            for n in [0, 1, 2, 5] {
                let counted = count(key, n);
                assert_no_placeholders(&counted);
                if pattern.other.is_none() && !pattern.one.contains("{count}") {
                    assert_eq!(counted, words(key), "count changed plain {key:?}");
                }
            }

            let full = sample_fillings(pattern.places, Device::AndroidPhone, false);
            let full_text = text(&lay_out(key, pattern.one, pattern.places, &full));
            assert_no_placeholders(&lay_out(key, pattern.one, pattern.places, &full));
            for given in 0..=full.len() {
                let mut rest_empty = full.clone();
                for slot in &mut rest_empty[given..] {
                    slot.clear();
                }
                assert_eq!(
                    text(&lay_out(key, pattern.one, pattern.places, &full[..given])),
                    text(&lay_out(key, pattern.one, pattern.places, &rest_empty)),
                    "missing fillings of {key:?} with {given} given"
                );
            }
            let mut extra = full.clone();
            extra.push(vec![Part::Plain("dropped".to_owned())]);
            extra.push(Vec::new());
            assert_eq!(
                text(&lay_out(key, pattern.one, pattern.places, &extra)),
                full_text,
                "extra fillings of {key:?} were not dropped"
            );

            if let Some(other) = pattern.other {
                assert_no_placeholders(&lay_out(key, other, pattern.places, &full));
                assert_no_placeholders(&lay_out(key, other, pattern.places, &[]));
            }
        }

        assert_eq!(
            text(&count(Key::PermissionReplaces, 1)),
            "Replaces an earlier permission"
        );
        assert_eq!(
            text(&count(Key::PermissionReplaces, 3)),
            "Replaces 3 earlier permissions"
        );
        assert_eq!(
            text(&count(Key::SettingsNotYet, 2)),
            "They don’t count until you approve them."
        );
        assert_eq!(text(&count(Key::PermissionUse, 7)), "Allow this access?");
        assert!(!text(&count(Key::CheckLine, 7)).contains('7'));
    }

    fn assert_whole_table_has_no_foreign_device_words(
        device: Device,
        expected_device: &str,
        expected_first: &str,
        expected_lock: &str,
        expected_settings: &str,
    ) {
        assert_eq!(filling_text(device_words(device, false)), expected_device);
        assert_eq!(filling_text(device_words(device, true)), expected_first);
        assert_eq!(filling_text(lock_words(device)), expected_lock);
        assert_eq!(filling_text(settings_words(device)), expected_settings);
        assert_eq!(line_key_gone_key(device), Key::LineKeyGoneElsewhere);

        // These four entries are Android's own vocabulary and Android's key-loss sentence; the
        // helpers checked above never select them for this device. Every other key in the table
        // is laid out below with this device's own device, lock and settings words.
        let android_only = [
            Key::ThisPhone,
            Key::ThisPhoneFirst,
            Key::SettingsAndroid,
            Key::LineKeyGone,
        ];
        for &key in Key::ALL {
            if android_only.contains(&key) {
                continue;
            }
            let pattern = key.pattern();
            for first in [false, true] {
                let fill = sample_fillings(pattern.places, device, first);
                let mut branches = vec![pattern.one];
                if let Some(other) = pattern.other {
                    branches.push(other);
                }
                for branch in branches {
                    let sentence = lay_out(key, branch, pattern.places, &fill);
                    assert_no_placeholders(&sentence);
                    let rendered = text(&sentence);
                    assert!(
                        !rendered.contains("Android"),
                        "{key:?} on {device:?} says Android: {rendered}"
                    );
                    assert!(
                        !rendered.to_lowercase().contains("this phone"),
                        "{key:?} on {device:?} says this phone: {rendered}"
                    );
                }
            }
        }
    }

    #[test]
    fn iphone_table_has_no_android_words_or_this_phone() {
        assert_whole_table_has_no_foreign_device_words(
            Device::IPhone,
            "this iPhone",
            "This iPhone",
            "a passcode",
            "Settings",
        );
    }

    #[test]
    fn ipad_table_has_no_android_words_or_this_phone() {
        assert_whole_table_has_no_foreign_device_words(
            Device::IPad,
            "this iPad",
            "This iPad",
            "a passcode",
            "Settings",
        );
    }

    #[test]
    fn computer_table_has_no_android_words_or_this_phone() {
        assert_whole_table_has_no_foreign_device_words(
            Device::Computer,
            "this computer",
            "This computer",
            "a password",
            "your computer’s settings",
        );
    }
}
