### Words for the approval page.
### Keep the difference between asking, checking, sending and a settled answer. A yes does not mean that the action ran.

# Button to say no when this is not a settings change with a specific keep-or-undo action.
act_decline = Decline

# Settled heading when the requester took the card back because someone signed in at the service and it now has the access it needed.
approval_access_added = Access added

# Settled headings when there is no usable choice label: who answered is shown only when known.
# A yes is permission, not evidence that the requested work ran.
approval_allowed = Allowed

# Settled heading when a label is known but the app cannot say who answered.
# $choice: quoted label of the answer chosen, e.g. “Allow once”; may be a no.
approval_already = Already answered: “{ $choice }”

# Detail below a settled answer that created lasting permissions. Those permissions can still be revoked.
approval_always_allowed = Always allowed

# Secondary scope label when the request applies to every computer but came from one.
# $home: computer that asked, e.g. studio, or unnamed; not the approval device.
approval_asked_on = { $home ->
    [unnamed] Asked on the computer
   *[other] Asked on { $home }
}

# Below the unreachable heading, before the card has opened. This is automatic on reconnection, not approval.
# $home: computer that holds the request, e.g. studio, or unnamed.
approval_away = { $home ->
    [unnamed] This approval opens as soon as the computer answers again.
   *[other] This approval opens as soon as { $home } answers again.
}

# Settled heading when a Fonso answered. $choice: quoted answer label, e.g. “Decline”; not necessarily yes.
approval_by_fonso = A Fonso answered: “{ $choice }”

# Hint when answering before an early cutoff lets the requester proceed now. It does not show when the approval expires.
# $until: countdown to that cutoff, e.g. 20 seconds.
approval_continue = Answer within { COUNTDOWN($until) } to continue now

# Settled heading after a no with no label or known answerer.
approval_declined = Declined

# Status when this device cannot read or answer the request and a different device is needed.
# The request is not declined merely because it cannot be answered here.
approval_elsewhere = Answer this on another device.

# Expiry area for an open card with a deadline the app does not know.
# $device: device showing the card, e.g. iPhone; do not imply it is open indefinitely.
approval_end_unknown = It’s still open. { WORDS($device, -this-device-first) } doesn’t know until when.

# Scope label for permission on every computer. A separate line can name the computer that asked.
approval_everywhere = On every computer

# Status heading when the app can no longer accept an answer because time ran out.
approval_expired = Expired

# Settled heading when the recorded outcome is expiry without an answer, not a decline.
approval_expired_unanswered = Expired without an answer

# Expiry label on an open approval. $until: time left to answer, e.g. 30 seconds; not how long a grant lasts.
approval_expires_in = Expires in { COUNTDOWN($until) }

# Attribution under a Fonso, worker or quick session, distinct from who requested the action.
# $part: the part of CortexKit that filed the card, e.g. Browser and Computer Use.
approval_filed_by = From { $part }

# Settled heading specifically for a Fonso’s yes. “It” is the request, not the action it would permit.
approval_fonso_allowed = A Fonso allowed it

# Status when this request is for a Fonso to answer, not the person looking at the card.
approval_fonso_decides = A Fonso decides this one. There’s nothing for you to do.

# Settled heading specifically for a Fonso’s no. “It” is the approval request.
approval_fonso_declined = A Fonso declined it

# Heading when an openable copy of the approval cannot be found; reason follows separately.
approval_gone = This approval isn’t available

# Below the unavailable heading when the request is no longer on the computer.
# $home: computer that held the approval, e.g. studio, or unnamed. The reason is not known.
approval_gone_from = { $home ->
    [unnamed] The computer no longer has it. It may have been answered, withdrawn or expired.
   *[other] { $home } no longer has it. It may have been answered, withdrawn or expired.
}

# Status for an information-only card. It may have instructions, but no approval to answer here.
approval_informs = Nothing to answer here. The details below say what to do.

# Requester heading in the list when there is no useful name or identity for who asked.
approval_needed = Approval needed

# Reason beside a decline-only request of a kind the app does not support. A no is still possible.
approval_not_built = This version of Alfonso can’t allow this kind of request. You can still decline it.

# Final status when the app cannot establish whether the request was allowed, not an instruction to resend.
# $home: computer to look on for the result, e.g. studio, or unnamed.
approval_not_known = { $home ->
    [unnamed] It isn’t known whether this was allowed. Look on the computer.
   *[other] It isn’t known whether this was allowed. Look on { $home }.
}

# Scope label when permission applies on one computer. $home: that computer, e.g. studio, or unnamed.
approval_on = { $home ->
    [unnamed] On the computer
   *[other] On { $home }
}

# Headline of a request that no device can allow, e.g. because it contradicts itself. The reason stands above the button that declines it.
approval_only_no = This request can only be declined.

# Button on a replaced card that opens the replacement, not a button that answers it.
approval_open_newer = Open the newer one

# Button in the vault status when the person can check the permission separately. Opens the Permissions view.
approval_open_permissions = Open Permissions

# Status before the approval card has loaded. No choice has been made.
approval_opening = Opening approval

# Settled heading for an answer made on another device. $choice: quoted label, e.g. “Allow once”.
approval_other_device = Answered on another device: “{ $choice }”

# Settled heading for another device’s yes, when the chosen label cannot be shown.
approval_other_device_allowed = Allowed on another device

# Same settled heading for another device’s no, when the chosen label cannot be shown.
approval_other_device_declined = Declined on another device

# Settled heading when the person pressed Stop for the Fonso (or other AI program) that had asked, before they answered. "This" is what the card asked about: it won’t happen.
approval_person_stopped = You stopped this

# Settled heading for a matching signed recovery approval. It does not say that the key arrived.
approval_recorded = Approval recorded

# Detail on the settled card when a newer request replaces it. Answer the newer card, not this one.
approval_replaced = This request was replaced by a newer one

# Status after the person answers but before the computer confirms it. Not yet allowed or declined.
approval_sending = Sending your answer…

# Heading above the instructions to sign in on the computer, not on the device reading the card.
# $home: computer where the sign-in button is, e.g. studio, or unnamed.
approval_sign_in_on = { $home ->
    [unnamed] Sign in on the computer
   *[other] Sign in on { $home }
}

# Label for what the card specifies happens if nobody answers.
# $choice: quoted app or card answer label, e.g. “Decline”. It is not a choice the person made.
approval_silence = If you don’t answer: “{ $choice }”

# Heading before evidence from a trial of an automation or action. Not a guarantee about the real run.
approval_trial = What a trial has shown

# Settled heading when an answer was recorded but this version cannot name that choice. Do not infer yes or no.
approval_unclear = Already answered: a choice this app cannot name

# Status when the app is checking whether an answer got through. Does not say it failed or succeeded.
approval_unsure = Checking your answer…

# Status while the system is asking the person to confirm their identity, before sending the answer.
approval_verifying = Waiting for you to verify it’s you…

# Settled heading when the request was taken back before the person answered. Not their decline.
approval_withdrawn = Withdrawn before you answered

# Extra caption below the requester: $text is the worker’s own task title, e.g. “Sort my photos”.
# Not a verified name or the actual permission being requested.
approval_worker_title = The worker’s task: “{ $text }”

# Settled heading for a yes on this device when the answer label is omitted. “It” is the request.
approval_you_allowed = You allowed it

# Settled heading for a choice on this device. $choice: quoted answer label, e.g. “Allow once”.
approval_you_chose = You chose: “{ $choice }”

# Settled heading for a no on this device when the answer label is omitted. “It” is the request.
approval_you_declined = You declined it

# Heading when the card cannot open because the computer is unreachable.
# $home: computer that should supply it, e.g. studio, or unnamed; not necessarily switched off.
cant_reach = { $home ->
    [unnamed] Can’t reach the computer
   *[other] Can’t reach { $home }
}

# Heading before the capabilities of an automation or the thing being approved, not a list of actions already run.
capabilities_title = What it can do

# Short line in the system’s identity check for an ordinary approval; confirming is required before sending.
# $who: requester label such as “One of Juniper’s workers”; $choice: quoted answer label, e.g. “Allow once”.
# $place: a scope label, e.g. “on studio” or “on every computer”, not the place where the dialog is drawn.
check_line = { $who } · “{ $choice }” · { $place }

# Same short check line, with no known requester. $choice: “Allow once”; $place: “on studio” or “on every computer”.
check_line_nobody = “{ $choice }” · { $place }

# Value in the system check lines, e.g. “Juniper · Once · on studio” or “Allow once · on studio”.
# $home: computer where the answer counts, e.g. studio, or unnamed. Supply the preposition here.
check_on = { $home ->
    [unnamed] on the computer
   *[other] on { $home }
}

# Short stand-alone title in the system’s identity window when there is no more specific question.
check_title = Verify it’s you

# Label for an answer that gives lasting permission until taken back, not a one-off approval.
choice_always = Always allow

# Left part of an answer label followed by a middle dot and its duration, e.g. “Allow · For a day”.
# Do not imply this is permanent or that the allowance has already been given.
choice_for_now = Allow

# Note beside an answer that would make future comparable everyday permissions require only a tap.
# “From then on” means after this answer takes effect, not a bypass for riskier requests.
choice_then_a_tap = From then on a tap is enough for everyday permissions like this one.

# Reason beside a disabled answer whose signed details this app version cannot interpret. Only that choice is described.
choice_unreadable = This version of Alfonso can’t read this choice.

# Line below an automation’s list of differences. $version: reference version, e.g. 2.1.0; only unlisted details are unchanged.
comparison_rest = Everything else is the same as { $version }.

# Same line if the version is not a plain identifier. $version: quoted supplied label, e.g. “2.1 (beta)”.
comparison_rest_quoted = Everything else is the same as “{ $version }”.

# Heading above the changes compared with a reference version of the automation.
comparison_title = What changed

# Heading above the text document the person must read before allowing the request.
details = Details

# Heading right below the question of a card, above a list of files, folders or a command that the card doesn’t mention anywhere, although an answer counts for them. It’s true for a yes and a no.
request_also_covers = This request also covers

# The same when the card has mentioned one of them, only too briefly: “config.toml” for /home/ada/app/config.toml. So it’s nothing further.
request_covers = This request covers

# Badges beside compared settings or automation rows: a new, changed or removed entry, not proof it is in effect.
# This badge is for an entry absent from the earlier version.
entry_added = Added

# Badge for an entry present in both versions whose value differs.
entry_changed = Changed

# Badge for an entry present only in the earlier version.
entry_removed = Removed

# Note on the command card when the command is to run in the background. “It” is the command. A no doesn’t start it.
escape_keeps_running = If allowed, it keeps running in the background.

# Warning above underlined, confusable characters in a command or other request text. Do not call them definitely deceptive.
# This form is used when the only supported run button is Run once.
escape_lookalikes = Underlined characters can look like other characters. Check them before you tap Run once.

# Mention both buttons when the card also offers a lasting exception.
escape_lookalikes_always = Underlined characters can look like other characters. Check them before you tap Run once or Always let.

# Only the warning about the characters, when the app cannot point to a Run once button.
escape_lookalikes_only = Underlined characters can look like other characters.

# Question on the command approval and in the list. “One command” is the requested run, not the scope of every available answer.
escape_title = Run one command outside the sandbox?

# Below the command approval question. The command would have the person’s full access, not sandbox protection.
escape_warning = Runs outside the sandbox, with full access to your logins and files.

# Note by an empty text box while the card is open, after the app cleared previously entered text. It was not sent by clearing it.
field_cleared = What you typed was cleared from this screen, so type it again.

# Privacy note by the text box. “It” is the typed text; only the named requester on the named computer can open it.
# $device: device where it is sealed, e.g. iPhone; $home: destination computer, e.g. studio, or unnamed.
# $requester: name of the program allowed to read it, e.g. Backup Helper.
field_sealed = { $home ->
    [unnamed] Sealed on { WORDS($device, -this-device) }. Only { $requester } on the computer can open it.
   *[other] Sealed on { WORDS($device, -this-device) }. Only { $requester } on { $home } can open it.
}

# Same privacy note when only the destination computer is named. $device: e.g. iPhone; $home: studio or unnamed.
field_sealed_nobody = { $home ->
    [unnamed] Sealed on { WORDS($device, -this-device) }. Only the computer can open it.
   *[other] Sealed on { WORDS($device, -this-device) }. Only { $home } can open it.
}

# Note by the text box when the entered text exceeds this card’s limit. It does not imply the text was sent.
field_too_long = Too long for this request.

# Hint by a disabled approval button until the person enters the requested text.
field_type_first = Type it first.

# Placeholder inside the box for the text the requester needs.
field_type_here = Type it here

# Heading above the permissions a yes would give: selected items on a card or access requested by an installed automation.
install_you_allow = What you allow

# After an attempted answer, the request has changed and needs to be reviewed again. Do not imply the old approval still applies.
line_changed = The request changed. Review it again.

# Status after a card update dropped one selected choice. $choice: quoted removed item label, e.g. “Inbox”.
# Other ticks are retained; they have not been approved by this update.
line_choice_gone = This request changed while you were choosing. “{ $choice }” is gone; your other choices are kept.

# Same status for multiple removals. $choices: an already joined list, e.g. “Inbox”, “Work” and 3 more; do not add quote marks.
line_choices_gone = This request changed while you were choosing. { $choices } are gone; your other choices are kept.

# Same status when no removed choice label can be shown. $count: how many were removed, e.g. 2.
line_choices_gone_unnamed = { $count ->
    [one] This request changed while you were choosing. One of your choices is gone; the others are kept.
   *[other] This request changed while you were choosing. { $count } of your choices are gone; the others are kept.
}

# Status after a yes that could not be applied because the current card requires an identity check. Nothing was approved.
line_confirmation_now_needed = Nothing was approved. This request now needs you to verify it’s you.

# After a failed identity check when this device’s approval key is unusable. $device: e.g. Android phone or iPhone.
# Only Android is known to have removed the key; do not say an iPhone deleted it.
line_key_gone = { $device ->
    [android_phone] Android has deleted this phone’s approval key, for example because the screen lock was changed. Set up approvals again.
   *[other] { WORDS($device, -this-device-first) } can’t use its approval key any more. Set up approvals again.
}

# Status after the system could not verify the person. $device: device showing the card, e.g. iPhone. A retry is possible.
line_no_check = { WORDS($device, -this-device-first) } couldn’t verify it’s you. Try again.

# Check failed because no face or fingerprint is enrolled; the basic screen lock is insufficient.
# $device: e.g. Android phone; the settings and kind of lock also depend on that device.
line_no_finger = { WORDS($device, -this-device-first) } needs a fingerprint or your face to verify it’s you; { WORDS($device, -screen-lock) } alone isn’t enough. Add one in { WORDS($device, -device-settings) }.

# Check failed because the device has no base lock configured, not merely a missing biometric.
# $device: e.g. iPhone with a passcode or Android phone with a screen lock.
line_no_screen_lock = { WORDS($device, -this-device-first) } doesn’t have { WORDS($device, -screen-lock) }, so it can’t verify it’s you. Set one up in { WORDS($device, -device-settings) }.

# Check requires a face or fingerprint but this device cannot sense either. $device: e.g. Android phone.
# Direct the person to another device; setting a lock here is not a fix.
line_no_sensor = { WORDS($device, -this-device-first) } can’t verify it’s you. It needs a fingerprint or your face for that and has no sensor for either. Approve on another device.

# The same below the end of a delete, such as of the history of a computer. Nothing is approved there.
line_no_sensor_delete = { WORDS($device, -this-device-first) } can’t verify it’s you. It needs a fingerprint or your face for that and has no sensor for either. To delete, use another device.

# Status when the answer attempt did not finish in time, but the request remains open for retry. Not a decline.
line_not_answered = The request wasn’t answered. Try again.

# After tapping an answer that the current card version does not offer. “This choice” is that answer button.
line_not_offered = This choice is no longer offered. Open the card again.

# Failed answer status: the app knows it sent nothing. $home: unreachable computer, e.g. studio, or unnamed.
# Different from the status where delivery is uncertain and a grant may already exist.
line_not_sent = { $home ->
    [unnamed] Nothing was sent. The computer couldn’t be reached.
   *[other] Nothing was sent. { $home } couldn’t be reached.
}

# After a yes interrupted before identity verification completed. Explicitly say that it approved nothing.
line_nothing_approved = Nothing was approved. Verifying it’s you didn’t complete.

# This device is not accepted for answering approvals on the other computer.
# $device: approval device, e.g. iPhone; $home: computer holding the request, e.g. studio, or unnamed.
line_phone_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } can’t answer approvals on the computer.
   *[other] { WORDS($device, -this-device-first) } can’t answer approvals on { $home }.
}

# A different version took over while the card was open. Review the current request before answering.
line_replaced = This request changed while you had it open. Please look again.

# Status after sending a choice that no longer matches the offered choices. Review and choose again, rather than automatically retrying.
line_wrong_choices = This choice couldn’t be sent. Check the card and choose again.

# Yes button on a spending card. Approves this one request, not an allowance for future requests.
media_allow_once = Approve once

# No button on that spending card. The app does not grant the one-off exception.
media_deny = Decline

# Shows exactly one already prepared value with no added text. $text: e.g. a name such as studio, a time, or $0.04.
name_alone = { $text }

# Temporary reason beside a disabled yes while the app checks the request with its computer.
# $home: checking computer, e.g. studio, or unnamed. Do not promise that checking will enable yes.
no_not_read_yet = { $home ->
    [unnamed] Checking the request on the computer…
   *[other] Checking the request on { $home }…
}

# Reason a yes is unavailable on this device because the other computer’s CortexKit is too old.
# $home: computer that must be updated, e.g. studio, or unnamed. Updating this app is not the instruction.
no_too_old = { $home ->
    [unnamed] Update CortexKit on the computer to approve this here.
   *[other] Update CortexKit on { $home } to approve this here.
}

# Hint or button text after the first tap of a two-tap yes. The next tap confirms the choice; nothing has been allowed by the first.
offer_armed = Tap again to allow

# Same hint when the armed choice gives access much broader than this request needs.
offer_armed_danger = Tap again to allow this much broader access

# Second-tap hint for a non-allowing choice. Do not use words that sound like approving.
offer_armed_decline = Tap again to choose this

# Hint by a yes that first requires the system to verify the person. Not confirmation that a grant exists.
offer_checks = Verify it’s you to approve

# Heading over choices that would allow much more than the card asks for.
offer_danger = Danger zone

# Under the danger heading. “These” are the broader answer choices in this section, not the programs being requested.
offer_danger_explained = These allow much more than this request asks for.

# Decline-only explanation for a command when the computer cannot verify that this is the official Alfonso app.
# $device: e.g. Android phone. Say that yes is blocked, not that the app was found to be fake.
only_app_not_proven = { WORDS($device, -this-device-first) } can’t prove that it runs the official Alfonso app, so it can’t approve running this command. You can still decline.

# Decline-only explanation when characters in the request cannot be shown safely by the app.
# $device: approval device, e.g. iPhone. Do not imply it can be approved unseen.
only_hidden = This request has characters { WORDS($device, -this-device) } can’t show, so it can’t be allowed from here. You can still decline it.

# Decline-only explanation when this version cannot take the text input needed to answer yes.
only_input = Something has to be typed in for this, and this version of Alfonso can’t do that yet. You can still decline it.

# Decline-only explanation when the app cannot identify the computer an approval is about.
# $device: approval device, e.g. iPhone; not the unnamed computer.
only_no_computer = { WORDS($device, -this-device-first) } doesn’t know which computer this is about, so it can’t be allowed from here. You can still decline it.

# Status when an unreadable request cannot be answered at all here, not even with a no.
only_unanswerable = This version of Alfonso can’t read this request, so it can’t be answered here.

# Decline-only explanation when the app cannot interpret the request or one of its choices.
# $asker: Fonso, worker, named program, quick session or nobody known; $fonso: Juniper or unnamed.
# $program: requesting program, e.g. Backup Helper. With nobody known, don’t invent a requester.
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

# Below a recorded yes when the Fonso’s chat ended before the approved action ran. “It” is that action.
outcome_chat_ended = Approved, but it didn’t run: the Fonso’s chat ended first.

# Short outcome below an approval that the computer reports as done, not just allowed.
outcome_done = Done

# After a recorded yes when this app version cannot interpret the outcome. An update lets it read the result, not rerun the action.
outcome_newer = Approved. Update the app to see what happened next.

# After a recorded yes when the action did not run and there is no more specific explanation.
outcome_not_done = Approved, but it didn’t run.

# After a recorded yes when the computer could not record the permission. The requested action did not run.
outcome_not_recorded = Approved, but it didn’t run: the computer couldn’t record the permission.

# After a recorded yes when the approved action was refused at run time, so it did not run.
outcome_refused = Approved, but it didn’t run: it was refused when it was about to run.

# After a yes on a settings approval. The computer must check the approval before changing settings; don't say they changed.
outcome_settings_allowed = The computer checks the approval before it changes anything.

# After a recorded yes when the target of the action is no longer there. The action did not run.
outcome_target_gone = Approved, but it didn’t run: what it was for is no longer there.

# After a recorded yes when the actual result is unknown. Don't call it success or failure.
outcome_unknown = Approved; the result is unknown

# Outcome when an existing recipient has been granted vault access. “It” is the recipient (a plugin or CortexKit part).
# The recipient can now use that access; not that it already used it.
outcome_vault_access_allowed = It can use this access now.

# Outcome when a new plugin is granted its initial access. It can sign in; this does not say it has signed in.
outcome_vault_access_new_plugin = The plugin can sign in now.

# After a yes when the result depends on the Fonso acting on it. “It” means the permission granted for this request.
outcome_waiting = Waiting for the Fonso to act on it.

# Middle-dot join for two finished values, not for fragments that need to agree with one another.
# $first and $second: e.g. “Cost: $0.04” and “on studio”; also used to join labels and duration in checks.
parts = { $first } · { $second }

# Instructions above a group of ticks: how many items the person may or must select, not how many are already chosen.
# $minimum: lower bound, e.g. 2. This form has no restrictive upper bound beyond all listed choices.
pick_at_least = Choose at least { $minimum }

# $minimum and $maximum: inclusive lower and upper bounds, e.g. 2 and 5.
pick_between = Choose { $minimum } to { $maximum }

# $count: exact number of ticks needed, e.g. 3.
pick_exactly = Choose { $count }

# Hint on a section that depends on a selection in another section. $section: quoted name of that section, e.g. “Accounts”.
pick_first_in = Choose in “{ $section }” first.

# The same hint for a type of item that every language has a word for. $what: which one, and whether one or at least one of it is needed.
pick_first_known = { $what ->
    [one_mailbox] Choose one mailbox first.
    [some_mailboxes] Choose at least one mailbox first.
    [one_calendar] Choose one calendar first.
   *[some_calendars] Choose at least one calendar first.
}

# Same hint for any other type of item. $noun: card’s singular item label, in English, e.g. folder.
pick_first_one = Choose one { $noun } first.

# Use when one or more of that item type are required first. $noun: e.g. folder.
pick_first_some = Choose at least one { $noun } first.

# Row saying some items are not listed individually. $count: number omitted, e.g. 3.
# Those extra items are included only when allowing the entire group, not when ticking listed items.
pick_more = { $count } more, only if you allow all of it.

# Same for a mail account. $count: number of unlisted mailboxes, e.g. 3; only whole-account access covers them.
pick_more_mailboxes = { $count ->
    [one] 1 more mailbox, only with the whole account.
   *[other] { $count } more mailboxes, only with the whole account.
}

# Row explaining that restricting a group also excludes future additions.
# $thing: the whole group that could have new items, e.g. a folder called Work.
pick_no_new = What’s new in { $thing } no longer comes along.

# Same for future mailboxes. $account: mail account label, e.g. Work; not a mailbox name.
pick_no_new_mailboxes = New mailboxes in { $account } no longer come along.

# Also exclude existing mailboxes omitted from the list. $account: e.g. Work; $count: number unlisted, e.g. 3.
pick_no_new_mailboxes_nor_more = { $count ->
    [one] New mailboxes in { $account } no longer come along, and neither does the one that isn’t listed.
   *[other] New mailboxes in { $account } no longer come along, and neither do the { $count } that aren’t listed.
}

# Same for other groups. $thing: the whole group, e.g. Work; $count: existing unlisted items also excluded, e.g. 3.
pick_no_new_nor_more = { $count ->
    [one] What’s new in { $thing } no longer comes along, and neither does the one that isn’t listed.
   *[other] What’s new in { $thing } no longer comes along, and neither do the { $count } that aren’t listed.
}

# Tick instructions when this group does not permit any selections.
pick_none = Choose none

# Tick instructions for the special range allowing either one item or two.
pick_one_or_two = Choose 1 or 2

# Hint beside a suggested item that is excluded unless explicitly ticked. “It” is that individual item.
pick_stays_out = Stays out unless you tick it

# Limit note when the number selected reaches the maximum. $maximum: how many may be ticked individually, e.g. 5.
pick_too_many = At most { $maximum } can be ticked one by one.

# Tick instructions when zero items are allowed. $maximum: largest number that may be ticked, e.g. 5.
pick_up_to = Choose up to { $maximum }

# Short question in the system check for a lasting exception for the listed programs in one project. Not Run once.
programs_ask = Always let these programs run outside the sandbox in this project?

# Same question when the exception also reaches the project’s other working copies.
programs_ask_worktrees = Always let these programs run outside the sandbox in this project and its other worktrees?

# Heading over what a lasting exception for commands would allow, not a statement that it has been granted.
programs_from_now_on = From now on

# Reason these program or folder paths cannot be allowed here: the app cannot show their characters.
# $device: device showing the card, e.g. iPhone. Do not suggest approving the paths unseen.
programs_hidden = These programs or folders have characters { WORDS($device, -this-device) } can’t show, so they can’t be allowed from here.

# Reason a lasting exception is not offered here: the programs or folders are not plain paths the app can verify.
programs_not_plain = These programs or folders aren’t written as plain paths, so they can’t be allowed from here.

# Label beside the list of programs and folders that the lasting exception would cover.
programs_programs = Programs

# Label beside a project name. Used for the command exception’s scope and for the project on a spending card.
programs_project = Project

# Warning under the programs covered by a lasting exception. The Fonso could run arbitrary code with the person’s full access.
# “Their options” are the listed programs’ command options; build files are from the project.
programs_warning = The Fonso can make these programs run any code, through their options or the project’s build files, with your full access.

# Scope note when the lasting exception also covers the other working copies of this same project.
programs_worktrees = Also in this project’s other worktrees

# Caption below a quick-session requester. $project: quoted project label from the card, e.g. “Orchard”.
quick_project = In the project “{ $project }”

# Already quoted display value used before a middle dot beside the provider of a model.
# $text: supplied model label that isn’t a plain identifier, e.g. “Video Model (beta)”.
quoted = “{ $text }”

# Button when sending the same answer again is offered. Do not imply a new approval or that the earlier send failed.
send_answer_again = Send the answer again

# Status heading when a settings request times out with no answer. It does not say the changes were applied.
settings_expired = This request ended without an answer

# No-side button on a settings card when it means leaving the previously approved settings in place.
# “Ones” are the approved settings, not the proposed replacements.
settings_keep = Keep the approved ones

# No-side button on a settings card whose computer doesn't say what declining does to the file. It has to be true both when the
# computer puts the old settings back and when nothing was written yet, so it promises neither.
settings_leave = Don’t use the new settings

# Below the expired settings heading when proposed changes remain pending and a new request will come for them.
# Do not say the changes were applied or reverted in the meantime.
settings_still_wait = The changes still wait, and a new request comes for them.

# No-side button when declining asks the computer to restore approved settings.
# $count: number of changes, e.g. 2. The button requests undo; it does not report completion.
settings_undo = { $count ->
    [one] Undo the change
   *[other] Undo the changes
}

# Below the sign-in heading if the card says the button is available in Alfonso on the other computer, not on this device.
sign_in_button_there = This card has the button there, in Alfonso.

# Label above source code. $programming_language: the app’s known name for the language, e.g. TypeScript.
source_in = Source ({ $programming_language })

# Status when the text required for this approval changed since it was read. Have the person read the current text before allowing.
text_changed = The text has changed. Read it again.

# Status inside the required reading area after it failed to open. “The text” is the document, not a typed answer.
text_not_opened = Couldn’t open the text.

# Status inside the required reading area while its document is loading.
text_opening = Opening…

# Hint in the reading area and by the disabled yes. Scroll to the end of the required text before approval is possible.
text_scroll = Scroll down to allow

# Heading above text visible only in this app. $label: a complete app label such as “Details”, joined with a middle dot.
text_shown_here = { $label } · Shown only here

# Status for the permissions behind the selected items when the app cannot read what allowing them would give. Ask for a retry.
ticks_not_read = Couldn’t read what this allows. Try again.

# Status while the app is loading what the selected ticks would allow. It is not yet a grant.
ticks_reading = Reading what this allows…

# Hint by a yes that requires scrolling to the end of the permissions first. “What you allow” is their scope, not the card’s typed input.
ticks_to_the_end = Scroll to the end to see what you allow.

# Button to retry the step that led to the current failure or interruption. The surrounding status says which step.
try_again = Try again

# Status after the answer is being sent to the vault for checking. $home: computer that hosts it, e.g. studio, or unnamed.
# Not confirmation that the vault has granted access.
vault_asking = { $home ->
    [unnamed] Asking the vault on the computer…
   *[other] Asking the vault on { $home }…
}

# Line below the vault-contact status when it is safe to close the page while processing continues, not proof of success.
vault_can_close = You can close this page.

# Status when the vault may have recorded the grant but the app cannot confirm it. “It” is the requested permission.
# The person is asked again only if the permission is still needed. Permissions is the view where grants can be checked.
vault_maybe = This may already be allowed. If it’s still needed, you’re asked again. See Permissions.

# Status when the vault granted permission but delivery to the requester was not confirmed. “This” is the requested permission.
# $asker: Fonso, worker, named program, quick session or unknown; $fonso: Juniper or unnamed; $program: Backup Helper.
# When nobody is known, the English uses a generic Fonso instead of making up a name.
vault_not_heard = { $asker ->
    [worker] { $fonso ->
        [unnamed] This is allowed, but one of a Fonso’s workers may not know it yet. See Permissions.
       *[other] This is allowed, but one of { $fonso }’s workers may not know it yet. See Permissions.
    }
   *[other] { $fonso ->
        [unnamed] This is allowed, but a Fonso may not know it yet. See Permissions.
       *[other] This is allowed, but { $fonso } may not know it yet. See Permissions.
    }
    [program] This is allowed, but { $program } may not know it yet. See Permissions.
    [quick] This is allowed, but a quick session may not know it yet. See Permissions.
    [nobody] This is allowed, but the Fonso may not know it yet. See Permissions.
}

# Status while notifying the requester of a grant. $asker, $fonso and $program are as in the grant-not-delivered line above.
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

# Line below the checking status before resending the identical answer to the vault.
# $home: vault computer, e.g. studio, or unnamed. The vault may have allowed it already; retry counts only once.
vault_unsure = { $home ->
    [unnamed] The computer may have allowed it already. The same answer is sent again, and it counts only once.
   *[other] { $home } may have allowed it already. The same answer is sent again, and it counts only once.
}

# Requester heading on an approval and in the list. $asker: Fonso, worker, program, quick session or nobody known.
# $fonso: Juniper or unnamed; $program: Backup Helper. With nobody known, put the request first, not an invented name.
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

# Heading above the explanation supplied by the requester, not the app’s explanation.
# $fonso: the Fonso who supplied the words, e.g. Juniper, or unnamed.
why_in_words = { $fonso ->
    [unnamed] Why, in the Fonso’s words
   *[other] Why, in { $fonso }’s words
}

# Value at the start of the system check’s middle-dot line, before the quoted choice and scope. Keep it short.
# $asker: Fonso, worker, quick session or named program; $fonso: Juniper or unnamed; $program: Backup Helper.
# When nobody is known, the check uses a separate line without the requester.
check_requester = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers
       *[other] One of { $fonso }’s workers
    }
   *[other] { $fonso ->
        [unnamed] A Fonso
       *[other] { $fonso }
    }
    [program] { $program }
    [quick] Quick session
}
