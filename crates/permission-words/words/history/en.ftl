history_a_permission = A permission

history_a_request = A request

history_alfonso_on = Alfonso on { $computer }

history_all_fonsos = All Fonsos

history_allowed = Allowed

history_allowed_again = Allowed again

history_and_others = { $count ->
    [one] { $name } and { NUMBER($count) } other
   *[other] { $name } and { NUMBER($count) } others
}

history_answer = Answer

history_answer_unknown = It isn’t known what was answered

history_answered_by = Answered by

history_asked_on = { $name } asked, on { $computer }

history_by = by { $fonso }

history_by_unknown = it isn’t known by whom

history_by_unknown_first = It isn’t known

history_checking = { $computer }’s reply was lost. Checking whether the history was deleted…

history_day = { DAY($time) }

history_delete_ask = Delete the history on { $computer }?

history_delete_backups = Backups keep these entries until newer backups replace them. One line stays in the list: that you deleted it, when, and on which device.

history_delete_on = Delete history on { $computer }…

history_delete_permissions = Your permissions stay as they are.

history_delete_reason = Delete the history of your answers on { $computer }

history_delete_what = Deletes the list of your answers that { $computer } keeps.

history_delete_yes = { $check_by ->
    [icon] Delete
    [then_verify] Delete, then verify it’s you
   *[other] Delete with { WORDS($check_by, -check-method) }
}

history_deleted = Deleted

history_deleting = Deleting the history on { $computer }…

history_device_unknown = a device this app doesn’t know

history_device_unknown_first = A device this app doesn’t know

history_done = The history on { $computer } was deleted.

history_everybody = Everybody

history_for = For { $fonsos }

# Below the heading of a permission that the person ended themselves. $name is the Fonso that had it. Nobody asked, so never say so.
history_for_on = For { $name }, on { $computer }

# The same for a permission that a worker of $fonso had.
history_for_worker_on = For one of { $fonso }’s workers, on { $computer }

history_from = From

history_incomplete = This version of Alfonso can’t show all of this.

history_its_answer = { $fonso }’s answer

history_missing_before = Its answers from before { $date } are missing here.

history_needs_update = { $computer } needs an update to keep a history.

# The delete is only sent after the check, so nothing was deleted. Below it stands why the check can’t be done.
history_no_check = { WORDS($device, -this-device-first) } can’t check that it’s you right now. Nothing was deleted.

history_nobody = It isn’t known who asked

history_none = Nothing here with this filter.

history_not_allowed = Not allowed

# The reply is missing. Do not say whether anything was deleted.
history_not_known = It isn’t known whether { $computer } has deleted it. Check when it’s back.

history_not_reached = Not deleted. Couldn’t reach { $computer }.

history_not_read = { $computer }’s history couldn’t be read just now.

history_not_shown = { $computer }’s answers can’t be shown right now.

history_not_verified = The history on { $computer } wasn’t deleted. Verifying it’s you didn’t complete.

history_not_whole = The list isn’t complete.

history_nothing = Nothing here yet. When you answer a request, it appears here.

history_older = Reading older answers…

history_on_the_page = On the Permissions page

history_page = Answered request

history_permissions = { $fonso }’s permissions

# The part of CortexKit that asked by itself, on a line of its own.
history_part = { $module ->
    [prefrontal] { -agent-coordination }
    [broca] { -model-runner }
    [thalamus] { -third-party-harnesses }
    [insula] { -usage-limits }
    [claustrum] { -credential-vault }
    [callosum] { -connected-devices }
    [entorhinal] { -fonsos-and-projects }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [occipital] { -chat-views }
    [colliculus] { -voice-and-media }
    [engram] { -backup-and-restore }
    [motor] { -remote-builds }
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[other] { -cortexkit }
}

history_pull = Pull down to try again.

history_reading = Reading history…

history_refused = { $computer } refused, so the history there wasn’t deleted.

history_removed = Removed

history_revoked = Revoked

history_shortened = Shortened when it was saved.

history_show_all = Show all

history_still_reading = Still reading { $computer }’s answers…

history_still_there = The history on { $computer } is still there.

history_this_device = { WORDS($device, -this-device) }

history_this_device_first = { WORDS($device, -this-device-first) }

history_time = { $time }

history_title = History

history_unpaired = a device that’s no longer paired

history_unpaired_alfonso_on = Alfonso on { $computer }, no longer paired

history_unpaired_first = A device that’s no longer paired

history_unpaired_named = { $device_name }, no longer paired

history_unreadable = { $count ->
    [one] { NUMBER($count) } answer on { $computer } can’t be shown by this version.
   *[other] { NUMBER($count) } answers on { $computer } can’t be shown by this version.
}

history_verified = Confirmed

history_verify = Verify it’s you

history_was_deleted = History deleted

history_when = When

# Who asked, on a line of its own.
history_worker = { $fonso ->
    [unnamed] Worker of an unknown Fonso
   *[other] { $fonso }’s worker
}

history_worker_asked_on = One of { $fonso }’s workers asked, on { $computer }

history_you = You

history_your_answer = Your answer

history_your_fonsos = Your Fonsos
