agent_archived = The Fonso that owns this automation is archived.
    .help = Bring the Fonso back before changing its automations.
agent_moved = The Fonso has moved to another computer.
    .help = Manage this automation on that computer.
agent_moving = The Fonso is moving to another computer.
    .help = Try again when the move is complete.
# “Retired” is what the button says that ends a Fonso for good.
agent_retired = This automation needs a Fonso that has been retired.
approval_declined = You declined the request to run this automation.
    .help = If you want it now, ask the Fonso to install a new version.
approval_expired = The approval request ended without an answer.
    .help = Ask the Fonso to install the automation again to get a new request.
# An event is something that an automation waits for.
bus_unreachable = { $duration ->
        [missing] { -automations } can’t receive events.
       *[other] { -automations } has been unable to receive events for { $duration }.
    }
event_reader_retrying = { -automations } is trying to receive events again. Some automations may start late.
flow_change_unknown = { -automations } couldn’t confirm whether the change took effect.
    .help = Check the automation before you try again.
# Nobody knows whether the step was done. The request asks the person how the automation goes on.
flow_needs_reconcile = { -automations } can’t tell whether a step of this automation finished.
    .help = Review the request before repeating the step.
flow_not_found = { -automations } couldn’t find this automation.
flow_read_failed = { -automations } couldn’t read the requested information.
flow_removed = This automation has been removed.
key_not_granted = This automation didn’t get permission to use a key it needs.
    .help = Add the key and ask the Fonso to install a new version of the automation.
managed_copy = You can’t remove this automation from the list of automations.
module_not_running = { $computer ->
        [here] { $module } isn’t running on this computer.
       *[other] { $module } isn’t running on { $computer }.
    }
    .help = { $computer ->
        [here] Check that it’s installed here.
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
       *[other] { $computer } has no approved version of the package this automation needs.
    }
    .help = { $computer ->
        [here] Install the package on this computer.
       *[other] Install the package on { $computer }.
    }
move_reason_unknown = { -automations } couldn’t tell why this automation is still waiting after the move.
move_settings_invalid = The settings of this automation don’t work on the new computer.
    .help = Ask the Fonso to start it with different settings.
move_version_mismatch = { $computer ->
        [here] The same package version contains different instructions on this computer.
       *[other] The same package version contains different instructions on { $computer }.
    }
    .help = Update the package.
permission_lost = This automation lost a permission it needs.
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] This computer refused a request for automation permissions.
            [one] This computer refused one request for automation permissions.
           *[other] This computer refused { $count } requests for automation permissions.
        }
       *[other] { $count ->
            [missing] { $computer } refused a request for automation permissions.
            [one] { $computer } refused one request for automation permissions.
           *[other] { $computer } refused { $count } requests for automation permissions.
        }
    }
persona_off = The persona that provides this automation is off.
persona_unknown = This package has no automation for that persona.
rate_paused = { -automations } paused this automation because it repeatedly reached its limit.
restarting_after_error = { -automations } stopped after an error and needs to restart.
# A run is one time that the automation does its work.
run_cancelled = The run was cancelled. Some steps may have finished.
run_engine_mismatch = This run can’t continue because the program that runs it has changed.
run_failed = The run failed. Some steps may have finished.
run_log_damaged = { -automations } can’t start because its record of unfinished runs is damaged.
start_failed = { -automations } couldn’t start.
starting = { -automations } is starting.
stopping = { -automations } is stopping.
waiting_for_card = This automation needs your approval.
    .help = Review the approval request.
waiting_for_key = A key this automation needs hasn’t been confirmed yet.
# A program of its own, beside { -automations }.
worker_missing = The program that runs your automations is missing.
    .help = Install it again.
    .command = ck setup basal
worker_start_failed = { -automations } couldn’t start the program that runs your automations.
