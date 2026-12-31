# These words stand in a sentence for a name that nobody knows. In most languages a word like this changes with its place, so a sentence in which it
# would be wrong has a form of its own, `[unnamed]`. `the_computer` and each `_first` are the same at the beginning of a sentence.
a_computer = a computer

# Two computers without a name have a mark that tells them apart. It stands where a name stands in every sentence, so it has to fit there as a
# name does and can’t have an article.
a_computer_marked = a computer · { $mark }

a_fonso = a Fonso

a_fonso_first = A Fonso

a_service = Unnamed service

a_service_first = Unnamed service

# A name or a list of names on a line of its own.
alone = { $name }

# The beginning of a line about a computer that this device isn’t paired with, and that has no name.
another_computer = Another computer

another_computer_inside = another computer

# The same computer in a list of names, inside of any sentence. As with `a_computer_marked`, it has to fit there as a name does.
another_computer_marked = Another computer · { $mark }

beside = { $left } · { $right }

comma = { $left }, { $right }

# The computer on a line of its own.
computer_unnamed = Unnamed computer

holder_project = Everyone in “{ $project }”

# The title of a row and of a page. Inside a sentence such a Fonso is “a Fonso”.
holder_unknown = Unknown Fonso

holder_with_workers = { $name } and its workers

holder_with_workers_unknown = Unknown Fonso and its workers

one_worker = One of { $fonso }’s workers

perm_a_project = Everyone in a project

perm_again = Allow again…

perm_again_not = Couldn’t allow this again. It’s still not allowed.

perm_again_not_known = It isn’t known whether this is allowed again. It may be allowed already. The list will show it.

perm_again_not_reached = { $computer } couldn’t be reached. It’s still not allowed there. Try again when it’s back.

perm_again_pending = { $computer } hasn’t removed this yet. Until then it’s still not allowed.

perm_all_computers = On all computers

perm_also_allowed = Also allowed, as far as the other computers know

perm_also_denied = Also not allowed, as far as the other computers know

perm_also_ends = This also ends:

perm_linked = These permissions end with the one above.

perm_linked_bot = These end with the bot’s access to the repository.

perm_any_fonso = Any Fonso

perm_ask_again = Allow this again?

perm_ask_cant_sign = This version of Alfonso can’t confirm this. Do it on a computer.

perm_ask_changed = This rule has changed in the meantime.

perm_ask_counts_again = What you allowed before counts again, unless another “Don’t allow” covers it.

perm_ask_for = For: { $holder }

perm_ask_gone = This rule is gone already.

perm_ask_module_away = { $service } isn’t answering on { $computer }. Try again in a moment.

perm_ask_must_ask = { $fonso } will have to ask again.

perm_ask_must_ask_something = Something on the computer will have to ask again.

perm_ask_must_ask_unknown = A Fonso will have to ask again.

perm_ask_must_ask_with_workers = { $fonso } and its workers will have to ask again.

perm_ask_must_ask_with_workers_unknown = A Fonso and its workers will have to ask again.

perm_ask_no_answer = { $computer } couldn’t be reached. Nothing was changed.

perm_ask_not_before = This can be lifted from { $time }. The device that didn’t allow it has a wrong clock.

perm_ask_not_ready = This can be lifted in a moment. Try again.

perm_ask_not_yet = This can’t be lifted yet. The device that didn’t allow it has a wrong clock.

perm_ask_over = This is over already.

perm_ask_revoke = Revoke this permission?

perm_ask_will_ask = { $fonso } will ask you the next time.

perm_ask_will_ask_unknown = Whoever it’s for will ask you the next time.

perm_broad = Broad access

perm_by_itself = Ends by itself

perm_changed = This changed meanwhile, so nothing was done. Look at it again.

perm_checked_days = { $count ->
    [1] Checked 1 day ago
   *[other] Checked { NUMBER($count) } days ago
}

perm_checked_hours = Checked { NUMBER($count) } hr ago

perm_checked_minutes = Checked { NUMBER($count) } min ago

perm_checked_now = Checked just now

perm_confirm = Confirm…

perm_confirm_all = Confirm all…

perm_count = { $count ->
    [one] { NUMBER($count) } permission
   *[other] { NUMBER($count) } permissions
}

perm_doesnt_count = Doesn’t count at the moment

# The effect is unknown. This is not a refusal.
perm_effect_unknown = This app can’t tell what this allows

perm_elsewhere_not_known = { WORDS($device, -this-device-first) } doesn’t know whether it’s one of the computers shown here.

perm_elsewhere_not_paired = That computer isn’t paired with { WORDS($device, -this-device) }.

# The permission is still allowed on a computer that this device can’t reach, so the person has to go there.
perm_elsewhere_not_paired_allowed = That computer isn’t paired with { WORDS($device, -this-device) }. Revoke it there.

# The same for a “no” that’s known to count on that computer.
perm_elsewhere_not_paired_refused = That computer isn’t paired with { WORDS($device, -this-device) }. Change it there.

perm_elsewhere_not_read = { WORDS($device, -this-device-first) } can’t check that computer right now.

perm_flows = Automations

perm_heading_fonsos = Fonsos

perm_heading_other = Other

# This sheet has no action to decline. The device is not accepted to sign on the named computer.
perm_here_not_accepted = { WORDS($device, -this-device-first) } isn’t set up to approve permissions on { $computer } yet.

perm_installed = Installed plugin

perm_intro = What your Fonsos may do without asking you.

perm_keeps = This permission stays on { $computers }.

perm_latest = { $time } at the latest

perm_left = Left on { $computer }. { $fonso } now runs on { $other_computer }.

perm_mail_account = Account: { $address }

perm_mail_anyone = Anyone

perm_mail_anyone_at = Anyone at { $site }

perm_mail_from = From: { $address }

perm_mail_replies = Only replies to mail sent to { $address }

perm_mail_rule_id = Rule ID: { $id }

perm_mail_same = Another rule reads the same, but it uses another sign-in to Google.

perm_mail_sent_from = Sent from { $computer }

perm_mail_sent_from_unknown = Sent from another computer

perm_mail_sent_from_unknown_with_id = Sent from another computer · { $id }

perm_mail_to = To: { $recipient }

perm_mail_unreadable = Sender and recipients unavailable.

perm_needs_confirm = Needs your confirmation for { $computer }

perm_no_match = No permissions match “{ $query }”

perm_no_matches = No matching permissions

perm_none = No permissions.

perm_none_here = No permissions are listed here.

perm_not_checked = Not checked yet

perm_not_counting_yet = Doesn’t count on { $computer } yet

# Nobody knows whether the revoke has arrived, and nothing else surely stops the permission.
perm_not_known = It isn’t known whether this was revoked. It may still be allowed.

# The same when it surely allows nothing now: something else stops it, or its time is over.
perm_not_known_only = It isn’t known whether this was revoked.

# Surely nothing was sent, and nothing is on its way. The button to revoke it stands beside this if it can be tried from here.
perm_not_reached = { $computer } couldn’t be reached, so nothing was revoked there.

# The computer said no, and its newest list still has the permission.
perm_not_revoked = Couldn’t revoke this. It’s still allowed.

# The same when it isn’t certain that it allows something now: something else stops it, its time is over, or the list is old.
perm_not_revoked_only = Couldn’t revoke this.

perm_not_since = Not checked since { $time }

perm_not_verified = Nothing was changed. Verifying it’s you didn’t complete.

perm_note_from = Its permissions are from { $time }.

perm_note_incomplete = Some permissions of { $service } on { $computer } couldn’t be read. They don’t apply until they can be.

perm_note_not_allowed = { WORDS($device, -this-device-first) } isn’t allowed to view permissions on { $computer }.

perm_note_not_kept = { $count ->
    [one] { NUMBER($count) } rule about mail is missing here until { $computer } answers.
   *[other] { NUMBER($count) } rules about mail are missing here until { $computer } answers.
}

perm_note_not_yet = { $computer } hasn’t answered yet

perm_note_off = { $service } is off on { $computer }

perm_note_off_from = These are from { $time }.

perm_note_quiet = { $computer } isn’t answering

perm_note_rows = { $count ->
    [one] { NUMBER($count) } permission can’t be shown. See it on { $computer }.
   *[other] { NUMBER($count) } permissions can’t be shown. See them on { $computer }.
}

perm_note_silent = { $computer } isn’t answering, so its permissions aren’t listed here.

perm_note_silent_many = These computers aren’t answering, so their permissions aren’t listed here: { $computers }.

# It has just been switched on, and not all parts of CortexKit run there yet. It stands on an empty page in place of “No permissions”, too.
perm_note_starting = { $computer } is still starting, so some of its permissions may be missing here.

# The same after five minutes. Maybe one part never starts, so don’t say that the computer is starting.
perm_note_starting_long = { $computer } hasn’t started everything yet, so some of its permissions may be missing here.

# Nothing of this service stands on the page.
perm_note_unread = Couldn’t read what { $service } allows on { $computer }, so it may be missing here.

# The same while the page still shows what was read earlier. That can be gone by now, and something new can be missing.
perm_note_unread_older = Couldn’t read what { $service } allows on { $computer }, so what’s shown of it here may be out of date.

perm_nothing = Nothing is allowed without asking.

perm_on_computer = Change this on a computer.

perm_only_on = Only on { $computer }

perm_others = Others

perm_pending = Revoke pending. Access may still be allowed.

perm_programs = Programs

perm_reading = Reading permissions…

# A refusal, not an unknown answer or a missing permission list.
perm_refused = Not allowed

perm_removal_unreadable = How far the removal is can’t be read.

perm_removed_failed = Removed on { $computer }. It couldn’t be confirmed elsewhere. Remove it on any computer below where it’s still active.

# Every computer that is known to have had it has said that it’s gone.
perm_removed_everywhere = Removed on all computers.

perm_removed_here = Removed on { $computer }.

# In place of perm_removed_failed when it’s over on each of the computers below, so there’s nothing left to do.
perm_removed_not_confirmed = Removed on { $computer }. It couldn’t be confirmed elsewhere.

# It was removed on this one computer, and others still have it as far as anybody knows.
perm_removed_only_here = Removed on { $computer } only.

perm_removing = Removed on { $computer }. Removing on other computers…

perm_revoke = Revoke

perm_revoke_unreadable = How far the revocation is can’t be read.

# Only one computer is known to have had this permission, and it has said that it’s gone.
perm_revoked = Revoked

# Every computer that is known to have had it has said that it’s gone.
perm_revoked_everywhere = Revoked on all computers.

perm_revoked_everywhere_stopping = Revoked on all computers. Stopping work that was using it.

perm_revoked_failed = Revoked on { $computer }. It couldn’t be confirmed elsewhere. Revoke it on any computer below where it’s still active.

perm_revoked_here = Revoked on { $computer }.

# In place of perm_revoked_failed when it’s over on each of the computers below, so there’s nothing left to do.
perm_revoked_not_confirmed = Revoked on { $computer }. It couldn’t be confirmed elsewhere.

# It was revoked on this one computer, and others still have it as far as anybody knows.
perm_revoked_only_here = Revoked on { $computer } only.

perm_revoked_stopping = Revoked. Stopping work that was using it.

perm_revoked_stopping_on = Revoked on { $computer }. Stopping work that was using it.

perm_revoked_stopping_only_on = Revoked on { $computer } only. Stopping work that was using it.

perm_revoking = Revoking…

perm_revoking_elsewhere = Revoked on { $computer }. Revoking on other computers…

perm_says = { $computer }:

perm_search = Search permissions

perm_services = Services of CortexKit

perm_sheet_again = Let { $fonso } ask again?

perm_sheet_again_unknown = Let a Fonso ask again?

# On the sheet that lifts a “Don’t allow”, below a warning such as “studio isn’t answering”, and above the button. “It” is that computer. The phone
# can't see what is allowed there, and the person can go on all the same. So they have to know what can follow. Don't soften it.
perm_sheet_older = If it has an older permission for this, { $fonso } can use it there without asking.

# The same when the phone doesn’t know who the permission is for.
perm_sheet_older_unknown = If it has an older permission for this, that permission counts there again without a question.

perm_sheet_again_yes = { $check_by ->
    [icon] Allow again
    [then_verify] Allow again, then verify it’s you
   *[other] Allow again with { WORDS($check_by, -check-method) }
}

perm_sheet_confirm_title = { $count ->
    [1] Confirm this permission?
   *[other] Confirm these { NUMBER($count) } permissions?
}

perm_sheet_confirm_yes = { $check_by ->
    [icon] Confirm
    [then_verify] Confirm, then verify it’s you
   *[other] Confirm with { WORDS($check_by, -check-method) }
}

perm_sheet_goes_away_all = This “no” goes away on all your computers.

perm_sheet_goes_away_on = This “no” goes away on { $computers }.

perm_sheet_not_signed = { WORDS($device, -this-device-first) } couldn’t sign, so nothing was changed. Try again.

perm_sheet_scroll = Scroll down to confirm

perm_sheet_scroll_again = Scroll down to allow again

perm_sheet_some = { NUMBER($count) } of { NUMBER($total) }

perm_sheet_whole_again = This belongs together and can only be allowed again as a whole.

perm_sheet_whole_confirm = This belongs together and can only be confirmed as a whole.

perm_signed_again = Sent. Waiting for the computers to apply it.

perm_signed_confirmed = Confirmed. Waiting for { $computer } to apply it.

perm_signed_not_confirmed = Couldn’t confirm this. It still doesn’t count on { $computer }.

# The app has given up sending it, and it may have arrived before that. The person can still do it once more with the button.
perm_signed_not_known = It isn’t known whether this has arrived. Alfonso won’t send it again by itself.

perm_signed_unsure = It isn’t known yet whether this has arrived. Alfonso keeps trying.

perm_state_active = Active

perm_state_changing = Being changed

perm_state_expired = Expired

perm_state_not_confirmed = Not confirmed

perm_state_not_there_yet = Not there yet

perm_state_on = { $computer }: { $state }

perm_state_other = Status unavailable

perm_state_pending = Being removed

# Stands after the name of the computer that it waits for, as in “loft: Waits for the computer”.
perm_state_queued = Waits for the computer

perm_state_refused = Refused

perm_state_removed = Removed

perm_state_replaced = Replaced

perm_state_revoking = Being revoked

perm_still_allowed = Still allowed on { $computers }, which can’t be reached.

# “It” can be a refusal as well as a permission. Neither has been removed on the named computers.
perm_still_counts = It still counts on { $computers } until the change is confirmed there.

perm_still_counts_and_another = It still counts on { $computers } and another computer until the change is confirmed there.

perm_still_counts_another = It still counts on another computer until the change is confirmed there.

perm_still_not = Still not allowed on { $computers }.

perm_still_refused = Still not allowed on { $computers }, which can’t be reached.

perm_stopped_by = Stopped by “{ $rule }”

perm_stopped_by_other = Stopped by another rule

perm_these_computers = On these computers

perm_time_over = Its time is over

perm_title = Permissions

perm_unavailable = { $computer } can’t do that right now, so nothing was changed. Try again later.

perm_until_worker = Until this worker ends

# In place of a question, and on the sheet that lifts a “Don’t allow”. No list stands there, so nothing can be missing in it.
perm_unread = Couldn’t read what { $service } allows on { $computer }.

perm_went_back = The permissions on { $computer } were restored from { DAY($date) }. Some that you revoked since then may be back.

perm_went_back_dismiss = Dismiss

perm_yes_again_all = Allow again on all computers

perm_yes_again_on = Allow again on { $computer }

perm_yes_again_these = Allow again on these computers

perm_yes_all = Revoke on all computers

perm_yes_on = Revoke on { $computer }

perm_yes_these = Revoke on these computers

perm_yours = Yours

state_with_reason = { $state } · { $reason }

the_computer = The computer
