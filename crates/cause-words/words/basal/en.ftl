agent_archived = The Fonso that owns this automation is archived.
    .help = Bring the Fonso back before changing its automations.
agent_moved = The Fonso has moved to another computer.
    .help = Manage this automation on that computer.
agent_moving = The Fonso is moving to another computer.
    .help = No new runs start during the move. Some automations may need approval afterwards.
# The Fonso that owns the automation does nothing on this computer until somebody lets it work there again. It has nothing to do with Sleep, which
# a person chooses for a Fonso. Say that it doesn't work there for now, and no word for sleeping or for switching off.
agent_rests = { $computer ->
        [here] This computer was removed from your account, so this Fonso rests here for now.
        [unnamed] That computer was removed from your account, so this Fonso rests there for now.
       *[other] { $computer } was removed from your account, so this Fonso rests there for now.
    }
    .help = Its automations go on by themselves once you let it work there again.
# The same for a reason that this version doesn't know.
agent_rests_other = { $computer ->
        [here] This Fonso rests on this computer for now.
        [unnamed] This Fonso rests on that computer for now.
       *[other] This Fonso rests on { $computer } for now.
    }
# “Retired” is what the button says that ends a Fonso for good.
agent_retired = This automation needs a Fonso that has been retired.
    .help = Ask a Fonso to set it up without the retired Fonso.
approval_declined = You declined the request to run this automation.
    .help = If you want it now, ask the Fonso to install a new version.
approval_expired = The approval request ended without an answer.
    .help = Ask the Fonso to install the automation again to get a new request.
# An event is something that an automation waits for.
bus_unreachable = { $duration ->
        [missing] { -automations } can’t receive events.
       *[other] { -automations } has been unable to receive events for { $duration }.
    }
    .help = It keeps trying. Some events may arrive late or be too old to use.
computer_replaced = This automation paused because this computer was replaced.
event_reader_retrying = { -automations } is trying to receive events again. Some automations may start late.
    .help = Some events may be too old to use when they arrive.
flow_change_unknown = { -automations } couldn’t confirm whether the change took effect.
    .help = Check the automation before you try again.
# Nobody knows whether the step was done. There may be a request that asks the person how to go on, but not always.
flow_needs_reconcile = { -automations } can’t tell whether a step of this automation finished.
    .help = Check what the step did before you repeat it.
flow_not_found = { -automations } couldn’t find this automation.
    .help = Refresh the list.
flow_read_failed = { -automations } couldn’t read the requested information.
    .help = Try again in a moment.
flow_removed = This automation has been removed.
key_not_granted = This automation didn’t get permission to use a key it needs.
    .help = Add the key and ask the Fonso to install a new version of the automation.
managed_copy = You can’t remove this automation from the list of automations.
    .help = Change it where it was set up.
module_not_running = { $computer ->
        [here] { $module } isn’t running on this computer.
        [unnamed] { $module } isn’t running on that computer.
       *[other] { $module } isn’t running on { $computer }.
    }
    .help = { $computer ->
        [here] Check that it’s installed here.
        [unnamed] Check that it’s installed there.
       *[other] Check that it’s installed on { $computer }.
    }
# A Fonso has moved to another computer, and its automations move along.
move_check_pending = { -automations } couldn’t finish checking this automation on the new computer.
    .help = It will try again.
move_install_failed = This automation couldn’t be installed on the new computer.
    .help = { -automations } will try again within an hour.
move_not_checked = { -automations } hasn’t checked this automation on the new computer yet.
move_package_missing = { $computer ->
        [here] This computer has no approved version of the package this automation needs.
        [unnamed] That computer has no approved version of the package this automation needs.
       *[other] { $computer } has no approved version of the package this automation needs.
    }
    .help = { $computer ->
        [here] Install the package on this computer.
        [unnamed] Install the package on that computer.
       *[other] Install the package on { $computer }.
    }
move_reason_unknown = { -automations } couldn’t tell why this automation is still waiting after the move.
    .help = Try again in a moment.
move_settings_invalid = The settings of this automation don’t work on the new computer.
    .help = Ask the Fonso to start it with different settings.
move_version_mismatch = { $computer ->
        [here] The same package version contains different instructions on this computer.
        [unnamed] The same package version contains different instructions on that computer.
       *[other] The same package version contains different instructions on { $computer }.
    }
    .help = Update the package.
permission_lost = This automation lost a permission it needs.
    .help = Check its permissions. If it stays paused after you restore them, choose Resume.
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] This computer refused a request for automation permissions.
            [one] This computer refused one request for automation permissions.
           *[other] This computer refused { $count } requests for automation permissions.
        }
        [unnamed] { $count ->
            [missing] A computer refused a request for automation permissions.
            [one] A computer refused one request for automation permissions.
           *[other] A computer refused { $count } requests for automation permissions.
        }
       *[other] { $count ->
            [missing] { $computer } refused a request for automation permissions.
            [one] { $computer } refused one request for automation permissions.
           *[other] { $computer } refused { $count } requests for automation permissions.
        }
    }
    .help = Automations that need those permissions may not run.
persona_off = The persona that provides this automation is off.
    .help = Turn the persona back on.
persona_unknown = This package has no automation for that persona.
    .help = Refresh the list.
rate_paused = { -automations } paused this automation because it repeatedly reached its limit.
    .help = It stays paused until you turn it back on.
restarting_after_error = { -automations } stopped after an error and needs to restart.
    .help = CortexKit will try to start it again. If it keeps failing, let CortexKit check itself.
    .command = ck doctor
# After this restore or an earlier one. Automations that the person had paused before aren't counted.
restore_automations_paused = { $count ->
        [one] After a restore, one automation is paused, so that you can look at it first.
       *[other] After a restore, { $count } automations are paused, so that you can look at them first.
    }
    .help = { $count ->
        [one] It stays paused until you turn it back on.
       *[other] They stay paused until you turn them back on.
    }
# Nobody knows whether they came: the backup has no start for them, but the old computer may have sent them later.
restore_reminders_due = { $count ->
        [one] One reminder was due before the restore, and it may never have come.
       *[other] { $count } reminders were due before the restore, and they may never have come.
    }
    .help = { $count ->
        [one] Check whether you got it before you ask for it again.
       *[other] Check which of them you got before you ask for one again.
    }
restore_reminders_unfinished = { $count ->
        [one] The backup shows that one reminder was started, but not whether it was finished. It may never have come.
       *[other] The backup shows that { $count } reminders were started, but not whether they were finished. They may never have come.
    }
    .help = { $count ->
        [one] Check whether you got it before you ask for it again.
       *[other] Check which of them you got before you ask for one again.
    }
restore_changed = This has changed since you looked. Check it again.
restore_folder_needed = Choose the project folder again on the restored computer.
restore_not_verified = The restored computer couldn’t verify this automation.
restore_package_unconfirmed = The restored computer couldn’t confirm that it has the same package.
restore_permission_needed = This automation needs permission on the restored computer.
restore_reminder_missed = This reminder is on the list to check. It won’t run again.
restore_time_ended = The end date of this automation has passed.
restore_undo_pending = Undo isn’t finished.
    .help = Undo the same restore again.
# Automations waits for the word that this Fonso’s home is this computer. “Lives” means that its data and its chats are kept here. Resume isn’t offered.
restore_home_unconfirmed = { -automations } can’t confirm that this Fonso lives on this computer, so this automation stays off.
# The person can turn it on: “Resume” stands beside this sentence.
restore_kind_stays_off = Automations of this kind stay off after a restore onto another computer.
    .help = Resume it if it should run here.
# A repeating automation came back from a backup, and the times at which it runs are damaged in it. It can’t be resumed.
restore_schedule_unreadable = This automation’s saved schedule can’t be read, so it stays off.
    .help = Remove it and set it up again.
# After a restore, somebody chose "Switch back on" for a ready-made automation whose package isn’t there yet. Nothing has to be resumed by hand.
restore_waits_for_package = { $computer ->
        [here] This automation goes on by itself once its package is installed and approved on this computer.
        [unnamed] This automation goes on by itself once its package is installed and approved on that computer.
       *[other] This automation goes on by itself once its package is installed and approved on { $computer }.
    }
# The approval that the other computer had doesn’t count here. A new one is asked on this computer.
restore_package_approval_required = This version of the package needs a new approval on this computer before you can resume the automation.
# The list of restored automations is still being made. It’s ready within a minute.
restore_review_not_ready = The review isn’t ready yet.
    .help = Try again in a moment.
# The Fonso went to another computer, ran there, and that computer is gone. “Resume” stands beside this sentence.
returned_without_data = This Fonso was on another computer and came back without the newer data. This automation may already have run there.
    .help = Resume it if it should run here.
restore_stage_failed = The copy from the backup couldn’t be prepared. Nothing that was there before has changed.
    .help = Check that the disk works and has free space, then try again.
restore_swap_failed = { -automations } couldn’t finish moving the restored data.
    .help = Undo the restore. You can repeat the undo if necessary.
# A run is one time that the automation does its work.
run_cancelled = The run was cancelled. Some steps may have finished.
run_engine_mismatch = This run can’t continue because the program that runs it has changed.
run_failed = The run failed. Some steps may have finished.
run_log_damaged = { -automations } can’t start because its record of unfinished runs is damaged.
    .help = Let CortexKit check itself. It tells you what you can do to recover.
    .command = ck doctor
start_failed = { -automations } couldn’t start.
    .help = CortexKit will try to start it again. If it keeps failing, let CortexKit check itself.
    .command = ck doctor
starting = { -automations } is starting.
stopping = { -automations } is stopping.
# The next nine stand on the page on which somebody decides whether an automation’s update may do more. A template is a pattern of an automation:
# Fonsos start copies of it by themselves. “It” is the automation with this template. Each sentence protects the person, so it mustn’t sound like less.
template_copies_allowed = Fonsos can now start copies of it themselves.
# $after: how many copies of all Fonsos together, from now on. $before: how many until now.
template_copies_in_all = { $after ->
        [one] Up to { $after } copy can run in all. The previous limit was { $before }.
       *[other] Up to { $after } copies can run in all. The previous limit was { $before }.
    }
# $before: how many copies of all Fonsos together until now. A limit for each single Fonso can still be there, so don’t say that nothing is limited.
template_copies_no_total_limit = There is no longer a total limit on copies. Before, up to { $before } could run in all.
# $after: how many copies one Fonso can have from now on. $before: how many until now.
template_copies_per_fonso = { $after ->
        [one] A Fonso can have up to { $after } copy. The previous limit was { $before }.
       *[other] A Fonso can have up to { $after } copies. The previous limit was { $before }.
    }
# A Fonso’s board lists what it works on. An item there can wait for an automation that comes at a certain time.
template_due_date_not_shown = Board items that wait for it no longer show its time as their due date.
# The same the other way round.
template_due_date_shown = Board items that wait for it now show its time as their due date.
# It may still run in another way.
template_no_longer_copied = It no longer runs as copies that Fonsos start themselves.
# Which rule it was isn’t known here.
template_rule_changed = A template rule changed and may allow more than before.
# $setting: the title of the setting as the author wrote it, for example “Count”.
template_setting_wider = The setting “{ $setting }” allows more than before.
waiting_for_card = This automation needs your approval.
    .help = Review the approval request.
waiting_for_key = A key this automation needs hasn’t been confirmed yet.
    .help = Check whether you need to add the key.
# A program of its own, beside { -automations }.
worker_missing = The program that runs your automations is missing.
    .help = Install it again.
    .command = ck setup basal
# Windows only, on a computer with an Arm processor.
worker_needs_native_program = { -automations } can’t run, because the x64 version of CortexKit is installed on a computer with an Arm processor.
    .help = Install the Arm64 version of CortexKit there.
worker_start_failed = { -automations } couldn’t start the program that runs your automations.
    .help = CortexKit will try to start it again. If it keeps failing, let CortexKit check itself.
    .command = ck doctor
# In the history of automations, below one that is over. The person had brought back data from a backup and then undone that. The time of this one
# came in between. Nobody knows whether it ran then, so don't say that it did, or that it didn't.
automation_skipped_by_undo = This automation came due while the restored data was in use. It may already have run, so it wasn’t run again.
# The same for a reminder.
reminder_skipped_by_undo = This reminder came due while the restored data was in use. It may already have been sent, so it wasn’t sent again.
# Nobody knows whether the other computer sent it before it was replaced. A reminder that comes twice is worse than one that is on the list.
reminder_missed_by_restore = This reminder came due before the restored automations could start. It may already have been sent, so it wasn’t sent again.
