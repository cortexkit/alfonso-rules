### Words for the approval page.
### Keep the difference between asking, checking, sending and a settled answer. A yes does not mean that the action ran.

# Act decline — in beside an answer button.
act_decline = Decline

# Approval access added — in the settled answer.
approval_access_added = Access added

# Approval allowed — in the settled answer.
approval_allowed = Allowed

# Approval already — in the settled answer.
# $choice: Allow once.
approval_already = Already answered: “{ $choice }”

# Approval always allowed — in the details of a settled approval.
approval_always_allowed = Always allowed

# Approval asked on — in the approval page.
# $home: studio or an unnamed computer.
approval_asked_on = { $home ->
    [unnamed] Asked on the computer
   *[other] Asked on { $home }
}

# Approval away — in the request status.
# $home: studio or an unnamed computer.
approval_away = { $home ->
    [unnamed] This approval opens as soon as the computer answers again.
   *[other] This approval opens as soon as { $home } answers again.
}

# Approval by fonso — in the settled answer.
# $choice: Allow once.
approval_by_fonso = A Fonso answered: “{ $choice }”

# Approval continue — in an approval page.
# $until: a deadline on the app’s own clock.
approval_continue = Answer within { COUNTDOWN($until) } to continue now

# Approval declined — in the settled answer.
approval_declined = Declined

# Approval elsewhere — in the note below the question when a yes is not offered.
approval_elsewhere = Answer this on another device.

# Approval end unknown — in the time left to answer.
# $device: the phone, tablet or computer showing the page.
approval_end_unknown = It’s still open. { WORDS($device, -this-device-first) } doesn’t know until when.

# Approval everywhere — in the approval page.
approval_everywhere = On every computer

# Approval expired — in the request status.
approval_expired = Expired

# Approval expired unanswered — in the settled answer.
approval_expired_unanswered = Expired without an answer

# Approval expires in — in the time left to answer.
# $until: a deadline on the app’s own clock.
approval_expires_in = Expires in { COUNTDOWN($until) }

# Approval filed by — in the top of the approval page.
# $part: Backup Helper, the program that filed the request.
approval_filed_by = From { $part }

# Approval fonso allowed — in the settled answer.
approval_fonso_allowed = A Fonso allowed it

# Approval fonso decides — in the request status.
approval_fonso_decides = A Fonso decides this one. There’s nothing for you to do.

# Approval fonso declined — in the settled answer.
approval_fonso_declined = A Fonso declined it

# Approval gone — in the request status.
approval_gone = This approval isn’t available

# Approval gone from — in the request status.
# $home: studio or an unnamed computer.
approval_gone_from = { $home ->
    [unnamed] The computer no longer has it. It may have been answered, withdrawn or expired.
   *[other] { $home } no longer has it. It may have been answered, withdrawn or expired.
}

# Approval informs — in the request status.
approval_informs = Nothing to answer here. The details below say what to do.

# Approval needed — in the approval page.
approval_needed = Approval needed

# Approval not built — in the note below the question when a yes is not offered.
approval_not_built = This version of Alfonso can’t allow this kind of request. You can still decline it.

# Approval not known — in the request status.
# $home: studio or an unnamed computer.
approval_not_known = { $home ->
    [unnamed] It isn’t known whether this was allowed. Look on the computer.
   *[other] It isn’t known whether this was allowed. Look on { $home }.
}

# Approval on — in the approval page.
# $home: studio or an unnamed computer.
approval_on = { $home ->
    [unnamed] On the computer
   *[other] On { $home }
}

# Approval open newer — in the details of a settled approval.
approval_open_newer = Open the newer one

# Approval open permissions — in an approval page.
approval_open_permissions = Open Permissions

# Approval opening — in the request status.
approval_opening = Opening approval

# Approval other device — in the settled answer.
# $choice: Allow once.
approval_other_device = Answered on another device: “{ $choice }”

# Approval other device allowed — in the settled answer.
approval_other_device_allowed = Allowed on another device

# Approval other device declined — in the settled answer.
approval_other_device_declined = Declined on another device

# Approval replaced — in the details of a settled approval.
approval_replaced = This request was replaced by a newer one

# Approval sending — in the request status.
approval_sending = Sending your answer…

# Approval sign in on — in the request details.
# $home: studio or an unnamed computer.
approval_sign_in_on = { $home ->
    [unnamed] Sign in on the computer
   *[other] Sign in on { $home }
}

# Approval silence — in an approval page.
# $choice: Allow once.
approval_silence = If you don’t answer: “{ $choice }”

# Approval trial — in the request details.
approval_trial = What a trial has shown

# Approval unclear — in the settled answer.
approval_unclear = Already answered: a choice this app cannot name

# Approval unsure — in the status while the vault processes an answer.
approval_unsure = Checking your answer…

# Approval verifying — in the request status.
approval_verifying = Waiting for you to verify it’s you…

# Approval withdrawn — in the settled answer.
approval_withdrawn = Withdrawn before you answered

# Approval worker title — in the top of the approval page.
# $text: Tidy up.
approval_worker_title = A worker asked: ‹{ $text }›.

# Approval you allowed — in the settled answer.
approval_you_allowed = You allowed it

# Approval you chose — in the settled answer.
# $choice: Allow once.
approval_you_chose = You chose: “{ $choice }”

# Approval you declined — in the settled answer.
approval_you_declined = You declined it

# Cant reach — in the request status.
# $home: studio or an unnamed computer.
cant_reach = { $home ->
    [unnamed] Can’t reach the computer
   *[other] Can’t reach { $home }
}

# Capabilities title — in the request details.
capabilities_title = What it can do

# Check line — in the system prompt that checks the person.
# $choice: Allow once; $place: a complete label, such as “on studio”; $who: Juniper.
check_line = { $who } · “{ $choice }” · { $place }

# Check line nobody — in the system prompt that checks the person.
# $choice: Allow once; $place: a complete label, such as “on studio”.
check_line_nobody = “{ $choice }” · { $place }

# Check on — in the system prompt that checks the person.
# $home: studio or an unnamed computer.
check_on = { $home ->
    [unnamed] on the computer
   *[other] on { $home }
}

# Check title — in the system prompt that checks the person.
check_title = Verify it’s you

# Choice always — in beside an answer button.
choice_always = Always allow

# Choice for now — in beside an answer button.
choice_for_now = Allow

# Choice then a tap — in beside an answer button.
choice_then_a_tap = From then on a tap is enough for everyday permissions like this one.

# Choice unreadable — in beside an answer button.
choice_unreadable = This version of Alfonso can’t read this choice.

# Comparison rest — in the list of differences from an earlier version.
# $version: 2.1.0.
comparison_rest = Everything else is the same as { $version }.

# Below the list of differences. $version is the supplied version, quoted because it isn't plain, such as “2.1 (beta)”.
# Only what isn't in the list is unchanged.
comparison_rest_quoted = Everything else is the same as “{ $version }”.

# Comparison title — in the list of differences from an earlier version.
comparison_title = What changed

# Details — in the text that must be read before answering yes.
details = Details

# Entry added — in the list of differences from an earlier version.
entry_added = Added

# Entry changed — in the list of differences from an earlier version.
entry_changed = Changed

# Entry removed — in the list of differences from an earlier version.
entry_removed = Removed

# Escape keeps running — in the request details.
escape_keeps_running = Keeps running after you answer.

# Escape lookalikes — in the approval page.
escape_lookalikes = Underlined characters can look like other characters. Check them before you tap Run once.

# Escape lookalikes always — in the approval page.
escape_lookalikes_always = Underlined characters can look like other characters. Check them before you tap Run once or Always allow.

# Escape lookalikes only — in the approval page.
escape_lookalikes_only = Underlined characters can look like other characters.

# Escape title — in the question above the answer buttons.
escape_title = Run one command outside the sandbox?

# Escape warning — in the question above the answer buttons.
escape_warning = Runs outside the sandbox, with full access to your logins and files.

# Field cleared — in beside the text entry box.
field_cleared = What you typed was cleared from this screen, so type it again.

# Field sealed — in beside the text entry box.
# $device: the phone, tablet or computer showing the page; $home: studio or an unnamed computer; $requester: Backup Helper, the program that would read the entry.
field_sealed = { $home ->
    [unnamed] Sealed on { WORDS($device, -this-device) }. Only { $requester } on the computer can open it.
   *[other] Sealed on { WORDS($device, -this-device) }. Only { $requester } on { $home } can open it.
}

# Field sealed nobody — in beside the text entry box.
# $device: the phone, tablet or computer showing the page; $home: studio or an unnamed computer.
field_sealed_nobody = { $home ->
    [unnamed] Sealed on { WORDS($device, -this-device) }. Only the computer can open it.
   *[other] Sealed on { WORDS($device, -this-device) }. Only { $home } can open it.
}

# Field too long — in beside the text entry box.
field_too_long = Too long for this request.

# Field type first — in the approval page.
field_type_first = Type it first.

# Field type here — in beside the text entry box.
field_type_here = Type it here

# Install you allow — in the permission behind the choices selected.
install_you_allow = What you allow

# Line changed — in the status line below the heading.
line_changed = The request changed. Review it again.

# Line choice gone — in the status after the request changed during selection.
# $choice: Allow once.
line_choice_gone = This request changed while you were choosing. “{ $choice }” is gone; your other choices are kept.

# Line choices gone — in the status after the request changed during selection.
# $choices: “Inbox” and “Work”, quoted by the app.
line_choices_gone = This request changed while you were choosing. { $choices } are gone; your other choices are kept.

# Line choices gone unnamed — in the status after the request changed during selection.
# $count: 3.
line_choices_gone_unnamed = { $count ->
    [one] This request changed while you were choosing. One of your choices is gone; the others are kept.
   *[other] This request changed while you were choosing. { $count } of your choices are gone; the others are kept.
}

# Line confirmation now needed — in the status line below the heading.
line_confirmation_now_needed = Nothing was approved. This request now needs your confirmation.

# Line key gone — in the status line below the heading.
# $device: the phone, tablet or computer showing the page.
line_key_gone = { $device ->
    [android_phone] Android has deleted this phone’s approval key, for example because the screen lock was changed. Set up approvals again.
   *[other] { WORDS($device, -this-device-first) } can’t use its approval key any more. Set up approvals again.
}

# Line no check — in the status line below the heading.
# $device: the phone, tablet or computer showing the page.
line_no_check = { WORDS($device, -this-device-first) } couldn’t verify it’s you. Try again.

# Line no finger — in the status line below the heading.
# $device: the phone, tablet or computer showing the page.
line_no_finger = { WORDS($device, -this-device-first) } needs a fingerprint or your face to verify it’s you; { WORDS($device, -screen-lock) } alone isn’t enough. Add one in { WORDS($device, -device-settings) }.

# Line no screen lock — in the status line below the heading.
# $device: the phone, tablet or computer showing the page.
line_no_screen_lock = { WORDS($device, -this-device-first) } doesn’t have { WORDS($device, -screen-lock) }, so it can’t verify it’s you. Set one up in { WORDS($device, -device-settings) }.

# Line no sensor — in the status line below the heading.
# $device: the phone, tablet or computer showing the page.
line_no_sensor = { WORDS($device, -this-device-first) } can’t verify it’s you. It needs a fingerprint or your face for that and has no sensor for either. Approve on another device.

# Line not answered — in the status line below the heading.
line_not_answered = The request wasn’t answered. Try again.

# Line not offered — in the status line below the heading.
line_not_offered = This choice is no longer offered. Open the card again.

# Line not sent — in the status line below the heading.
# $home: studio or an unnamed computer.
line_not_sent = { $home ->
    [unnamed] Nothing was sent. The computer couldn’t be reached.
   *[other] Nothing was sent. { $home } couldn’t be reached.
}

# Line nothing approved — in the status line below the heading.
line_nothing_approved = Nothing was approved. Verifying it’s you didn’t complete.

# Line phone not accepted — in the status line below the heading.
# $device: the phone, tablet or computer showing the page; $home: studio or an unnamed computer.
line_phone_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } can’t answer approvals on the computer.
   *[other] { WORDS($device, -this-device-first) } can’t answer approvals on { $home }.
}

# Line replaced — in the status line below the heading.
line_replaced = This request changed while you had it open. Please look again.

# Line wrong choices — in the status line below the heading.
line_wrong_choices = This choice couldn’t be sent. Check the card and choose again.

# Media allow once — in beside an answer button.
media_allow_once = Approve once

# Media deny — in beside an answer button.
media_deny = Decline

# Name alone — in the system prompt that checks the person.
# $text: Tidy up.
name_alone = { $text }

# No not read yet — in beside an answer button.
# $home: studio or an unnamed computer.
no_not_read_yet = { $home ->
    [unnamed] Checking the request on the computer…
   *[other] Checking the request on { $home }…
}

# No too old — in beside an answer button.
# $home: studio or an unnamed computer.
no_too_old = { $home ->
    [unnamed] Update CortexKit on the computer to approve this here.
   *[other] Update CortexKit on { $home } to approve this here.
}

# Offer armed — in beside an answer button.
offer_armed = Tap again to allow

# Offer armed danger — in beside an answer button.
offer_armed_danger = Tap again to allow this much broader access

# Offer armed decline — in beside an answer button.
offer_armed_decline = Tap again to choose this

# Offer checks — in beside an answer button.
offer_checks = Verify it’s you to approve

# Offer danger — in an approval page.
offer_danger = Danger zone

# Offer danger explained — in an approval page.
offer_danger_explained = These allow much more than this request asks for.

# Only app not proven — in the note below the question when a yes is not offered.
# $device: the phone, tablet or computer showing the page.
only_app_not_proven = { WORDS($device, -this-device-first) } can’t prove that it runs the official Alfonso app, so it can’t approve running this command. You can still decline.

# Only hidden — in the note below the question when a yes is not offered.
# $device: the phone, tablet or computer showing the page.
only_hidden = This request has characters { WORDS($device, -this-device) } can’t show, so it can’t be allowed from here. You can still decline it.

# Only input — in the note below the question when a yes is not offered.
only_input = Something has to be typed in for this, and this version of Alfonso can’t do that yet. You can still decline it.

# Only no computer — in the note below the question when a yes is not offered.
# $device: the phone, tablet or computer showing the page.
only_no_computer = { WORDS($device, -this-device-first) } doesn’t know which computer this is about, so it can’t be allowed from here. You can still decline it.

# Only unanswerable — in the note below the question when a yes is not offered.
only_unanswerable = This version of Alfonso can’t read this request, so it can’t be answered here.

# Line explaining a vault answer or why approval isn’t offered. Keep uncertainty; don’t say more was allowed than the line says.
# $asker identifies the requester; $fonso can be Juniper or unnamed; $program can be Backup Helper.
only_unreadable = { $asker ->
    [worker] { $fonso ->
        [unnamed] This version of Alfonso can’t read what one of a Fonso’s workers asks for, so it can’t be allowed here. You can still decline it.
       *[other] This version of Alfonso can’t read what one of { $fonso }’s workers asks for, so it can’t be allowed here. You can still decline it.
    }
   *[other] { $fonso ->
        [unnamed] This version of Alfonso can’t read what a Fonso asks for, so it can’t be allowed here. You can still decline it.
       *[other] This version of Alfonso can’t read what { $fonso } asks for, so it can’t be allowed here. You can still decline it.
    }
    [program] This version of Alfonso can’t read what { $program } asks for, so it can’t be allowed here. You can still decline it.
    [quick] This version of Alfonso can’t read what a quick session asks for, so it can’t be allowed here. You can still decline it.
    [nobody] This version of Alfonso can’t read this request, so it can’t be allowed here. You can still decline it.
}

# Outcome chat ended — in the line saying what happened after an answer.
outcome_chat_ended = Approved, but it didn’t run: the Fonso’s chat ended first.

# Outcome done — in the line saying what happened after an answer.
outcome_done = Done

# Outcome newer — in the line saying what happened after an answer.
outcome_newer = Approved. Update the app to see what happened next.

# Outcome not done — in the line saying what happened after an answer.
outcome_not_done = Approved, but it didn’t run.

# Outcome not recorded — in the line saying what happened after an answer.
outcome_not_recorded = Approved, but it didn’t run: the computer couldn’t record the permission.

# Outcome refused — in the line saying what happened after an answer.
outcome_refused = Approved, but it didn’t run: it was refused when it was about to run.

# Outcome settings allowed — in the line saying what happened after an answer.
outcome_settings_allowed = The computer checks the approval before it changes anything.

# Outcome target gone — in the line saying what happened after an answer.
outcome_target_gone = Approved, but it didn’t run: what it was for is no longer there.

# Outcome unknown — in the line saying what happened after an answer.
outcome_unknown = Approved; the result is unknown

# Outcome vault access allowed — in the line saying what happened after an answer.
outcome_vault_access_allowed = It can use this access now.

# Outcome vault access new plugin — in the line saying what happened after an answer.
outcome_vault_access_new_plugin = The plugin can sign in now.

# Outcome waiting — in the line saying what happened after an answer.
outcome_waiting = Waiting for the Fonso to act on it.

# Parts — in the system prompt that checks the person.
# $first: the first label; $second: the second label.
parts = { $first } · { $second }

# Pick at least — in the number needed in a group of choices.
# $minimum: a value supplied by the request, such as “work”.
pick_at_least = Choose at least { $minimum }

# Pick between — in the number needed in a group of choices.
# $maximum: a value supplied by the request, such as “work”; $minimum: a value supplied by the request, such as “work”.
pick_between = Choose { $minimum } to { $maximum }

# Pick exactly — in the number needed in a group of choices.
# $count: 3.
pick_exactly = Choose { $count }

# Pick first in — in the instructions above a group of choices.
# $section: Mailboxes, the card’s label for the group.
pick_first_in = Choose in “{ $section }” first.

# Pick first one — in the instructions above a group of choices.
# $noun: mailbox, the card’s word for one item.
pick_first_one = Choose one { $noun } first.

# Pick first some — in the instructions above a group of choices.
# $noun: mailbox, the card’s word for one item.
pick_first_some = Choose at least one { $noun } first.

# Pick more — in the note beside a choice.
# $count: 3.
pick_more = { $count } more, only with all of it.

# Pick more mailboxes — in the note beside a choice.
# $count: 3.
pick_more_mailboxes = { $count ->
    [one] 1 more mailbox, only with the whole account.
   *[other] { $count } more mailboxes, only with the whole account.
}

# Pick no new — in the note beside a choice.
# $thing: the selected item.
pick_no_new = What’s new in { $thing } no longer comes along.

# Pick no new mailboxes — in the note beside a choice.
# $account: Work, the account name.
pick_no_new_mailboxes = New mailboxes in { $account } no longer come along.

# Pick no new mailboxes nor more — in the note beside a choice.
# $account: Work, the account name; $count: 3.
pick_no_new_mailboxes_nor_more = { $count ->
    [one] New mailboxes in { $account } no longer come along, and neither does the one that isn’t listed.
   *[other] New mailboxes in { $account } no longer come along, and neither do the { $count } that aren’t listed.
}

# Pick no new nor more — in the note beside a choice.
# $count: 3; $thing: the selected item.
pick_no_new_nor_more = { $count ->
    [one] What’s new in { $thing } no longer comes along, and neither does the one that isn’t listed.
   *[other] What’s new in { $thing } no longer comes along, and neither do the { $count } that aren’t listed.
}

# Pick none — in the number needed in a group of choices.
pick_none = Choose none

# Pick one or two — in the number needed in a group of choices.
pick_one_or_two = Choose 1 or 2

# Pick stays out — in the note beside a choice.
pick_stays_out = Stays out unless you tick it

# Pick too many — in the instructions above a group of choices.
# $maximum: a value supplied by the request, such as “work”.
pick_too_many = At most { $maximum } can be ticked one by one.

# Pick up to — in the number needed in a group of choices.
# $maximum: a value supplied by the request, such as “work”.
pick_up_to = Choose up to { $maximum }

# Programs ask — in the system prompt that checks the person.
programs_ask = Always allow these programs for this project?

# Programs ask worktrees — in the system prompt that checks the person.
programs_ask_worktrees = Always allow these programs for this project and its other worktrees?

# Programs from now on — in the list of programs or folders in the request.
programs_from_now_on = From now on

# Programs hidden — in the list of programs or folders in the request.
# $device: the phone, tablet or computer showing the page.
programs_hidden = These programs or folders have characters { WORDS($device, -this-device) } can’t show, so they can’t be allowed from here.

# Programs not plain — in the list of programs or folders in the request.
programs_not_plain = These programs or folders aren’t written as plain paths, so they can’t be allowed from here.

# Programs programs — in the list of programs or folders in the request.
programs_programs = Programs

# Programs project — in the list of programs or folders in the request.
programs_project = Project

# Programs warning — in the list of programs or folders in the request.
programs_warning = The Fonso can make these programs run any code, through their options or the project’s build files, with your full access.

# Programs worktrees — in the list of programs or folders in the request.
programs_worktrees = Also in this project’s other worktrees

# Quick project — in the top of the approval page.
# $project: Orchard, the supplied project name.
quick_project = In the project “{ $project }”

# Quoted — in the status after the request changed during selection.
# $text: Tidy up.
quoted = “{ $text }”

# Request calls itself — in the top of the approval page.
# $name: studio.
request_calls_itself = The request calls itself “{ $name }”.

# Send answer again — in an approval page.
send_answer_again = Send the answer again

# Settings expired — in the request status.
settings_expired = This request ended without an answer

# Settings keep — in beside an answer button.
settings_keep = Keep the approved ones

# Settings still wait — in the request status.
settings_still_wait = The changes still wait, and a new request comes for them.

# Settings undo — in beside an answer button.
# $count: 3.
settings_undo = { $count ->
    [one] Undo the change
   *[other] Undo the changes
}

# Sign in button there — in the request details.
sign_in_button_there = This card has the button there, in Alfonso.

# Source in — in the source label in the settings changes.
# $programming_language: TypeScript, the known programming language.
source_in = Source ({ $programming_language })

# Text changed — in the status line below the heading.
text_changed = The text has changed. Read it again.

# Text not opened — in the text that must be read before answering yes.
text_not_opened = Couldn’t open the text.

# Text opening — in the text that must be read before answering yes.
text_opening = Opening…

# Text scroll — in the text that must be read before answering yes.
text_scroll = Scroll down to allow

# Text shown here — in the text that must be read before answering yes.
# $label: Allow once, the card’s button label.
text_shown_here = { $label } · Shown only here

# Ticks not read — in the permission behind the choices selected.
ticks_not_read = Couldn’t read what this allows. Try again.

# Ticks reading — in the permission behind the choices selected.
ticks_reading = Reading what this allows…

# Ticks to the end — in the approval page.
ticks_to_the_end = Scroll to the end to see what you allow.

# Try again — in an approval page.
try_again = Try again

# Vault asking — in the status while the vault processes an answer.
# $home: studio or an unnamed computer.
vault_asking = { $home ->
    [unnamed] Asking the vault on the computer…
   *[other] Asking the vault on { $home }…
}

# Vault can close — in the status while the vault processes an answer.
vault_can_close = You can close this page.

# Line explaining a vault answer or why approval isn’t offered. Keep uncertainty; don’t say more was allowed than the line says.
# $asker identifies the requester; $fonso can be Juniper or unnamed; $program can be Backup Helper.
vault_maybe = { $asker ->
    [worker] { $fonso ->
        [unnamed] This may already be allowed. If one of a Fonso’s workers still needs it, it asks again. See Permissions.
       *[other] This may already be allowed. If one of { $fonso }’s workers still needs it, it asks again. See Permissions.
    }
   *[other] { $fonso ->
        [unnamed] This may already be allowed. If a Fonso still needs it, it asks again. See Permissions.
       *[other] This may already be allowed. If { $fonso } still needs it, it asks again. See Permissions.
    }
    [program] This may already be allowed. If { $program } still needs it, it asks again. See Permissions.
    [quick] This may already be allowed. If a quick session still needs it, it asks again. See Permissions.
    [nobody] This may already be allowed. If the Fonso still needs it, it asks again. See Permissions.
}

# Line explaining a vault answer or why approval isn’t offered. Keep uncertainty; don’t say more was allowed than the line says.
# $asker identifies the requester; $fonso can be Juniper or unnamed; $program can be Backup Helper.
vault_not_heard = { $asker ->
    [worker] { $fonso ->
        [unnamed] This is allowed, but one of a Fonso’s workers hasn’t been told. See Permissions.
       *[other] This is allowed, but one of { $fonso }’s workers hasn’t been told. See Permissions.
    }
   *[other] { $fonso ->
        [unnamed] This is allowed, but a Fonso hasn’t been told. See Permissions.
       *[other] This is allowed, but { $fonso } hasn’t been told. See Permissions.
    }
    [program] This is allowed, but { $program } hasn’t been told. See Permissions.
    [quick] This is allowed, but a quick session hasn’t been told. See Permissions.
    [nobody] This is allowed, but the Fonso hasn’t been told. See Permissions.
}

# Line explaining a vault answer or why approval isn’t offered. Keep uncertainty; don’t say more was allowed than the line says.
# $asker identifies the requester; $fonso can be Juniper or unnamed; $program can be Backup Helper.
vault_telling = { $asker ->
    [worker] { $fonso ->
        [unnamed] Telling one of a Fonso’s workers…
       *[other] Telling one of { $fonso }’s workers…
    }
   *[other] { $fonso ->
        [unnamed] Telling a Fonso…
       *[other] Telling { $fonso }…
    }
    [program] Telling { $program }…
    [quick] Telling a quick session…
    [nobody] Telling the Fonso…
}

# Vault unsure — in the status while the vault processes an answer.
# $home: studio or an unnamed computer.
vault_unsure = { $home ->
    [unnamed] The computer may have allowed it already. The same answer is sent again, and it counts only once.
   *[other] { $home } may have allowed it already. The same answer is sent again, and it counts only once.
}

# Page title or requester label above a row in the approval list. Does not say that the request has been allowed.
# $asker identifies who asks, $fonso can be Juniper or unnamed, and $program can be Backup Helper.
who_asks = { $asker ->
    [worker] { $fonso ->
        [unnamed] A worker asks
       *[other] One of { $fonso }’s workers asks
    }
   *[other] { $fonso ->
        [unnamed] A Fonso asks
       *[other] { $fonso } asks
    }
    [program] { $program } asks
    [quick] A quick session asks
    [nobody] Approval needed
}

# Why in words — in the request details.
# $fonso: Juniper, or unnamed.
why_in_words = { $fonso ->
    [unnamed] Why, in the Fonso’s words
   *[other] Why, in { $fonso }’s words
}

# The requester in a system check, before the choice and the computer.
# $asker identifies who asks, $fonso can be Juniper, and $program can be Backup Helper.
check_requester = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers
       *[other] One of { $fonso }’s workers
    }
   *[other] { $fonso ->
        [unnamed] a Fonso
       *[other] { $fonso }
    }
    [program] { $program }
    [quick] Quick session
}
