pkg_a_file = A file

pkg_a_permission = A permission

pkg_access_erases = This automation will erase its saved data the first time it runs after the update.

# About the whole update. It stands there only if every part of it was compared.
pkg_access_no_more = No additional access.

# Nobody knows whether there’s more access. Never let it sound as if there was none.
pkg_access_unchecked = We couldn’t check what access changes in this version.

pkg_action_unavailable = Not available in this version.

pkg_action_unnamed = An action

pkg_actions_changed = Changes to plugin actions

pkg_after = After

pkg_also_destinations = The fields used to identify destinations changed.

pkg_also_inputs = Input requirements changed.

pkg_also_other = Other details changed.

pkg_also_preview = Approval preview changed.

pkg_also_risk_source = The source of the risk rating changed.

pkg_also_wording = Approval wording changed.

pkg_and_more = and { NUMBER($count) } more

pkg_approve_before_all = You can approve before connecting. Each one starts working once it’s connected.

pkg_asks_first = Asks first

pkg_asks_not = Does not ask first

# The button above only names the first check.
pkg_asks_once_more = { $computer ->
    [unnamed] The computer then asks once more, because not all of this comes from CortexKit.
   *[other] { $computer } then asks once more, because not all of this comes from CortexKit.
}

pkg_aspect_access = Access

pkg_aspect_checks = Checks

pkg_aspect_files = Files

pkg_aspect_package = Package

pkg_aspect_publisher = Publisher

pkg_aspect_signins = Sign-ins

pkg_aspect_skills = Included skills

pkg_aspect_version = Version

pkg_aspect_warnings = Warnings

pkg_aspect_words = Title and summary

pkg_before = Before

pkg_blocked = Blocked

pkg_can_change = Can change

pkg_can_read = Can read

pkg_cancel = Cancel

pkg_cant_compare = These versions can’t be compared line by line on { WORDS($device, -this-device) }.

pkg_change_added = Added

pkg_change_changed = Changed

pkg_change_other = Other change

pkg_change_removed = Removed

pkg_changes = Changes

pkg_check_again = Check again

pkg_check_status = Check status

pkg_checking_status = Checking status…

pkg_checksum = Checksum

pkg_choice_unnamed = A choice

pkg_choices_heading = Choices

pkg_close = Close

pkg_compare_cut = Comparison incomplete. File changes are partial.

pkg_compare_title = Compare files

pkg_connect_heading = Connect what it needs

pkg_connection_goes = { $service ->
    [missing] This version removes the connection. Your sign-in and its permissions stay in place.
   *[other] This version removes the connection. Your { $service } sign-in and its permissions stay in place.
}

pkg_connection_removed_title = Removed connection

pkg_details = Details

pkg_done_approval = The approval was saved.

pkg_earlier_missing = Earlier changes may be missing.

pkg_end_not_known = It isn’t known when this review runs out.

pkg_explanation = Explanation

pkg_fail_compare = Couldn’t compare these versions.

pkg_fail_source = Couldn’t load this version’s source code.

pkg_failure_no_answer = { $computer ->
    [unnamed] Couldn’t check on the computer.
   *[other] Couldn’t check on { $computer }.
}

pkg_failure_old = { $computer ->
    [unnamed] The computer sent an older review. Check again.
   *[other] { $computer } sent an older review. Check again.
}

pkg_file_changes = File changes

pkg_file_mismatch = This file doesn’t match the review. Check the packages again.

pkg_flow_allow_first = Allow the new access above first.

pkg_flow_allow_more = Allow more access for “{ $flow }”

pkg_flow_can_more = “{ $flow }” can do more after this update

pkg_flow_erases = This update deletes what the automation has saved. Approve it in Alfonso on a computer.

pkg_flow_not_compared = { $computer ->
    [unnamed] The computer couldn’t compare what this update may do. Approve it in Alfonso on a computer.
   *[other] { $computer } couldn’t compare what this update may do. Approve it in Alfonso on a computer.
}

pkg_for_proposal = This review belongs to a proposal.

pkg_grows_change_data = Can now change data with { $operation }

pkg_grows_claims = Requests a claim for { $kind } for { $fonso }. Agent Coordination does not act on this claim.

pkg_grows_claims_audience = Requests a claim for { $kind } for the Fonsos in its audience. Agent Coordination does not act on this claim.

pkg_grows_claims_self = Requests a claim for { $kind } for the Fonso running this automation. Agent Coordination does not act on this claim.

pkg_grows_event = Can start when { $source } reports an event.

pkg_grows_folder = Can access an additional folder: { $folder }

pkg_grows_folder_wider = Has more access to this folder: { $folder }

pkg_grows_folder_write = Can now write to this folder: { $folder }

pkg_grows_mentions = Can mention additional Fonsos in { $room }.

# The rights in this list are read one by one before a yes. No two of them may sound the same in any language.
pkg_grows_operation = Can use a new operation: { $operation }

pkg_grows_private_provider = Can send private content to another model provider: { $provider }

pkg_grows_site = Can contact another site: { $site }

pkg_grows_site_method = Can now use { $method } on { $site }

pkg_grows_spend_with = Can spend money on model calls with { $operation }

pkg_grows_use_on_behalf = Can use { $operation } on behalf of another Fonso.

pkg_incomplete_title = Some packages couldn’t be checked.

pkg_keeps_access = Fonsos who can use this plugin now will still be able to use it after the update.

pkg_limited_inputs = The plugin sets or limits some inputs.

pkg_line_no_answer = { $computer ->
    [unnamed] The computer didn’t answer.
   *[other] { $computer } didn’t answer.
}

pkg_loaded = { $here } of { $total }

pkg_loading_compare = Comparing files…

pkg_loading_source = Loading source code…

pkg_loses_plugin = Fonsos lose access to this service through the plugin.

pkg_mark_kept = Kept

pkg_mark_new = New

pkg_mark_removed = Removed

pkg_more_aud_agent = Can reach a different Fonso.

pkg_more_aud_global = Can reach Fonsos across all workspaces.

pkg_more_aud_ws = Can reach Fonsos in a new workspace.

pkg_more_break = Can wake { $fonso } during its quiet hours.

pkg_more_break_audience = Can wake the Fonsos in its audience during their quiet hours.

pkg_more_break_self = Can wake the Fonso running this automation during its quiet hours.

pkg_more_cap_removed = A model spending limit was removed.

pkg_more_cap_run = Can spend more on model calls per run.

pkg_more_cap_usd = Can spend more on model calls.

pkg_more_cap_window = Can spend the allowed amount again sooner.

pkg_more_digest_piggy = Can include a summary with another message without waking the Fonso.

pkg_more_digest_silent = Can store a summary silently.

pkg_more_digest_wake = Can wake a Fonso to deliver a summary.

pkg_more_facts = Can read facts about Fonsos.

pkg_more_facts_target = Can read facts about { $fonso }.

pkg_more_facts_target_audience = Can read facts about the Fonsos in its audience.

pkg_more_facts_target_self = Can read facts about the Fonso running this automation.

pkg_more_facts_text = Can read the private text of facts.

pkg_more_max_targets = Can now act on up to { NUMBER($count) } Fonsos per run.

pkg_more_notice_louder = Can mark notices as needing attention.

pkg_more_notice_sink = Can send notices to the owner.

pkg_more_secret_added = Can use an additional key.

pkg_more_secret_changed = Can use a key for more types of requests.

pkg_more_sink_digest = Can send summaries to an additional recipient.

pkg_more_sink_room = Can post in an additional room.

pkg_more_sink_wait = Can end waits on a board.

pkg_more_spend_money = Can spend money on model calls.

pkg_more_target_board = Can act on additional boards.

pkg_more_target_board_read = Can read additional boards.

pkg_more_target_status = Can check the status of additional Fonsos.

pkg_more_template_body = The automation template changed.

pkg_more_template_params = The template settings changed.

pkg_needs_newer_app = Update Alfonso on { WORDS($device, -this-device) } to see this review.

pkg_needs_permission_again = Fonsos will need permission to use this plugin again after the update.

pkg_never_arrived = { $computer ->
    [unnamed] The computer has no record of this request. Check again before you install it.
   *[other] { $computer } has no record of this request. Check again before you install it.
}

pkg_new_in = New in { $version }

pkg_no_computer = { WORDS($device, -this-device-first) } doesn’t know which computer this is about, so it can’t install here.

pkg_no_connection = Adds no service connection.

pkg_no_diff_lines = The changed lines aren’t shown here. Compare them on a computer.

pkg_no_notes = No release notes are available.

pkg_no_notes_compare = No release notes are available. See Details to compare files.

pkg_no_yes_hidden = This review has characters that nobody can see. They’re marked.

pkg_no_yes_incomplete = { $count ->
    [one] { $computer ->
        [unnamed] The computer couldn’t check everything: { NUMBER($count) } package is missing.
       *[other] { $computer } couldn’t check everything: { NUMBER($count) } package is missing.
    }
   *[other] { $computer ->
        [unnamed] The computer couldn’t check everything: { NUMBER($count) } packages are missing.
       *[other] { $computer } couldn’t check everything: { NUMBER($count) } packages are missing.
    }
}

pkg_no_yes_not_clear = Parts of this review don’t fit together, so it can’t be approved here. Check again.

pkg_no_yes_update_app = This review has something that this version of Alfonso can’t show. Update Alfonso, then check again.

# This sheet has no action to decline.
pkg_not_accepted = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } isn’t set up to approve on the computer yet.
   *[other] { WORDS($device, -this-device-first) } isn’t set up to approve on { $computer } yet.
}

pkg_not_sent_over = Not sent: the review was over. Nothing has been installed.

pkg_not_sent_stored = Not sent: { WORDS($device, -this-device) } couldn’t write it down first. Nothing has been installed.

pkg_not_sent_way = { $computer ->
    [unnamed] Not sent: the computer wasn’t there. Nothing has been installed.
   *[other] Not sent: { $computer } wasn’t there. Nothing has been installed.
}

# Only after an answer that rules it out.
pkg_nothing_installed = Nothing has been installed.

pkg_nothing_value = Nothing

pkg_only_on = { $computer ->
    [unnamed] Only on the computer
   *[other] Only on { $computer }
}

pkg_outside_publisher = { $count ->
    [one] This package is from an outside publisher.
   *[other] These packages are from outside publishers.
}

pkg_overview = Overview

pkg_package_of = { $package } { $version }

pkg_package_version = { $package } · { $version }

pkg_parent = Parent: { $parent }

pkg_part_of_request = This is part of a request

pkg_permissions_changed = The permissions have changed in the meantime. Nothing has been installed.

pkg_permissions_count = { $count ->
    [one] { NUMBER($count) } permission
   *[other] { NUMBER($count) } permissions
}

pkg_permissions_size = They take { $size }

pkg_permissions_too_many = { NUMBER($count) } permissions, and one yes signs at most { NUMBER($most) }.

pkg_persona_note = Installs on your computers. Hire a Fonso separately.

pkg_pick_at_least_in = Choose at least { NUMBER($count) } in “{ $heading }”

pkg_pick_between_in = Choose { NUMBER($low) } to { NUMBER($high) } in “{ $heading }”

pkg_pick_exactly_in = Choose { NUMBER($count) } in “{ $heading }”

pkg_pick_none_in = Choose none in “{ $heading }”

pkg_pick_one_or_two_in = Choose 1 or 2 in “{ $heading }”

pkg_pick_up_to_in = Choose up to { NUMBER($count) } in “{ $heading }”

pkg_reads_fact = Reads

pkg_refusal_applying = Another request for this review is still under way.

pkg_refusal_changed = The review changed. Check the packages again.

pkg_refusal_held = Another installed package needs this one at its version. Change that other package on the computer first.

pkg_refusal_key = This request was sent before. Check again to go on.

pkg_refusal_mod_broken = { $service } answered something that can’t be used.

pkg_refusal_mod_broken_unknown = A service answered something that can’t be used.

pkg_refusal_mod_refused = { $service } didn’t accept the packages.

pkg_refusal_mod_refused_unknown = A service didn’t accept the packages.

pkg_refusal_mod_silent = { $service } didn’t answer while checking this package.

pkg_refusal_mod_silent_unknown = A service didn’t answer while checking this package.

pkg_refusal_nobody = The computer can’t check that it’s you right now.

pkg_refusal_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } isn’t allowed to do this on the computer.
   *[other] { WORDS($device, -this-device-first) } isn’t allowed to do this on { $computer }.
}

pkg_refusal_not_needed = { $computer ->
    [unnamed] This version no longer needs approval on the computer.
   *[other] This version no longer needs approval on { $computer }.
}

pkg_refusal_not_there = The computer no longer has this review. Check again.

pkg_refusal_over = The review expired. Check the packages again.

pkg_refusal_permissions = The permissions behind the ticks have changed meanwhile.

pkg_refusal_too_large = This review is too large. Choose fewer packages.

pkg_refusal_wrong_choice = What was chosen isn’t one that the computer offers. Check the choices.

pkg_refused_request = This request was refused.

# It may be installed or not. Nobody knows yet.
pkg_reply_missing = We haven’t heard back yet. Check the status before trying again.

pkg_requested_by = Requested by { $fonso }

pkg_requested_by_unknown = Requested by a Fonso

pkg_returns_keys = Blocked because it can return credentials.

pkg_review_mismatch = The review doesn’t match the selected package versions.

pkg_review_replaced = The review changed. Check the new list before deciding again.

pkg_review_unreadable = Couldn’t check. The computer returned review information this app can’t use.

pkg_risk_destructive = Destructive

pkg_risk_other = Risk not known

pkg_risk_read = Read

pkg_risk_write = Change

pkg_runs = Runs

pkg_saved_no_hire = No Fonso has been hired.

# The version is chosen. Whether it’s already there, each computer says in a line of its own, so don’t say “installed”.
pkg_saved_version = Version { $version } is selected for your computers.

pkg_saving_approval = Saving the approval…

pkg_saving_selection = Saving the selection…

pkg_scopes_asked = Requested sign-in access

pkg_scopes_changed = Changes to sign-in access

pkg_scopes_fewer = { $service ->
    [missing] The plugin requests less access. This update doesn’t revoke permissions in your account.
   *[other] The plugin requests less access. This update doesn’t revoke permissions in your { $service } account.
}

# $count: the permissions that are new.
pkg_scopes_new = { $count ->
    [one] Updating the plugin doesn’t grant it the new permission.
   *[other] Updating the plugin doesn’t grant it the new permissions.
}

# The permissions are at the person’s account with the service. Only signing in there gives them.
pkg_scopes_note = These are the permissions the plugin requests. Installing it doesn’t grant them.

pkg_scopes_same = The plugin requests the same permissions as before.

pkg_scopes_untouched = { $service ->
    [missing] This update doesn’t grant or revoke permissions in your account.
   *[other] This update doesn’t grant or revoke permissions in your { $service } account.
}

pkg_sends_email = Sends email. Requires Send once or a matching email rule.

pkg_service_label = Service connection

pkg_signin_fallback = A sign-in

pkg_signin_label = Sign-in

pkg_signin_method_changed = Sign-in method changed.

pkg_source_title = Source code

pkg_state_checking = Checking this package and what it needs…

pkg_status_there = Already installed

pkg_status_will_go = Will remove

pkg_status_will_install = Will install

pkg_status_will_update = Will update

pkg_target_email = Email address

pkg_target_other = Other target

pkg_target_web = Website

pkg_targets = { $count ->
    [one] Target: { $targets }
   *[other] Targets: { $targets }
}

pkg_ticks_too_large = The permissions take more room than there is. Use fewer ticks.

pkg_title_approval = Review approval

pkg_title_install = Review installation

pkg_title_update = Review update

pkg_tools_from_server = The server supplies the tool list.

pkg_tools_label = Tools

pkg_tools_other = It isn’t known where its tools come from.

pkg_tools_reviewed_label = Reviewed

pkg_unchecked = { $package } couldn’t be checked.

pkg_unchecked_dependency = { $package } wasn’t checked because a package it needs couldn’t be.

pkg_unchecked_no_answer = { $service } didn’t answer about { $package }. Review again in a moment.

pkg_unchecked_no_role = { $computer ->
    [unnamed] No service on the computer provides what { $package } needs.
   *[other] No service on { $computer } provides what { $package } needs.
}

pkg_unchecked_no_service = { $computer ->
    [unnamed] No service on the computer can run { $package }.
   *[other] No service on { $computer } can run { $package }.
}

pkg_unchecked_off = { $computer ->
    [unnamed] { $service } is turned off on the computer, so { $package } couldn’t be checked.
   *[other] { $service } is turned off on { $computer }, so { $package } couldn’t be checked.
}

pkg_unchecked_on = { $computer ->
    [unnamed] { $package } couldn’t be checked on the computer.
   *[other] { $package } couldn’t be checked on { $computer }.
}

pkg_unchecked_too_old = { $computer ->
    [unnamed] { $service } on the computer is too old to check { $package }. Update { $service }, then review again.
   *[other] { $service } on { $computer } is too old to check { $package }. Update { $service }, then review again.
}

pkg_url_label = URL

pkg_usage_not_reported = Usage not reported.

pkg_used_by = Used by

pkg_used_by_fonsos = { $count ->
    [one] Used by { NUMBER($count) } Fonso
   *[other] Used by { NUMBER($count) } Fonsos
}

pkg_used_by_nobody = No Fonsos

# At the end of a Fonso’s row in an update: what becomes of this Fonso’s use when the package goes. Automatic: it ends by itself.
pkg_detach_auto = Automatic

# The same place, for a way that this version doesn’t know.
pkg_detach_other = Other

pkg_uses_unlisted = { $count ->
    [one] { NUMBER($count) } more use isn’t listed.
   *[other] { NUMBER($count) } more uses aren’t listed.
}

pkg_verify_incomplete = Verifying it’s you didn’t complete.

pkg_version_change = Version { $before } → { $after }

pkg_what_changed = What changed

pkg_whats_new = What’s new

pkg_writes_fact = Writes

# Stands beside the notes about a new version. No computer has checked what they say.
pkg_written_by = Written by { $publisher }

# The same where nobody has said who the publisher is.
pkg_written_by_publisher = Written by its publisher

pkg_wrong_contradicts = Two parts of the review say different things.

pkg_wrong_hidden = Something here holds characters that nobody can see.

pkg_wrong_newer = Something here is newer than this version of Alfonso.

pkg_wrong_unreadable = Part of the review can’t be read.

pkg_yes_approve = { $check_by ->
    [icon] { $computer ->
        [unnamed] Approve for the computer
       *[other] Approve for { $computer }
    }
    [then_verify] { $computer ->
        [unnamed] Approve for the computer, then verify it’s you
       *[other] Approve for { $computer }, then verify it’s you
    }
   *[other] { $computer ->
        [unnamed] Approve for the computer with { WORDS($check_by, -check-method) }
       *[other] Approve for { $computer } with { WORDS($check_by, -check-method) }
    }
}

pkg_yes_install = { $check_by ->
    [icon] Install
    [then_verify] Install, then verify it’s you
   *[other] Install with { WORDS($check_by, -check-method) }
}

pkg_yes_update = { $check_by ->
    [icon] Update
    [then_verify] Update, then verify it’s you
   *[other] Update with { WORDS($check_by, -check-method) }
}

pkg_you_can_close = You can close this now.
