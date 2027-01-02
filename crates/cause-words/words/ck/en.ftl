network_clock_wrong = { $at ->
        [missing] This computer’s clock may be wrong.
       *[other] This computer’s clock may be wrong. It says { $at }.
    }
    .help = Set the clock, then try again.

# The causes of the program `ck`: setup, updates, joining computers, the check of an installation, and what is seen while CortexKit checks
# itself. People read them in the computer app, on a phone about a computer somewhere else, and in a terminal.
# "Verify it's you" is the question that a computer asks before something important: fingerprint, face or password.
# The main computer is the one through which a person's computers exchange rooms, projects and Fonsos. "Joining" is putting a computer
# together with the others, so that they use the same one.
# The safety level is one of four (Open, Balanced, Careful, Locked) that a person chooses for all parts at once.
# With settings protection, a changed setting counts only after the person has approved it.
# The doctor is the check of an installation, and its assistant is an AI model that answers questions about what the check found.
# `ck setup` goes on where it stopped and leaves alone what is finished.

account_deletion_pending = { $at ->
        [missing] Your { -cortexkit } account is waiting to be deleted.
       *[other] Your { -cortexkit } account is waiting to be deleted. That happens on { DAY($at) } at the earliest.
    }
    .help = Cancel the deletion if you want to keep your account.
# The account here is the one with which the person signs in to the computer, not the CortexKit account.
account_has_no_password = { $computer ->
        [here] Your account on this computer has no password, so { -cortexkit } can’t check that it’s you.
        [unnamed] Your account on that computer has no password, so { -cortexkit } can’t check that it’s you.
       *[other] Your account on { $computer } has no password, so { -cortexkit } can’t check that it’s you.
    }
    .help = Give the account a password, then try again.
administrator_needed = { $computer ->
        [here] Your account on this computer isn’t allowed to make this change.
        [unnamed] Your account on that computer isn’t allowed to make this change.
       *[other] Your account on { $computer } isn’t allowed to make this change.
    }
    .help = Somebody with an administrator account on the computer can finish the setup.
agent_bad_command = The doctor’s assistant can’t do that right now.
agent_busy = The doctor’s assistant is still answering.
    .help = Wait for the answer, or stop it.
agent_failed = The doctor’s assistant couldn’t go on.
    .help = If you still need help, start a new conversation with it.
agent_provider_failed = The AI provider didn’t answer your question to the doctor’s assistant.
    .help = Try again later.
agent_setup_failed = The doctor’s assistant couldn’t be installed.
    .help = Check the internet connection, then try again.
agent_sign_in_failed = The doctor’s assistant couldn’t use the new sign-in.
    .help = Check that the account or the key is the right one, then try again.
# It has a sign-in of its own, so that it also works when nothing else does.
agent_sign_in_needed = The doctor’s assistant needs a sign-in of its own.
    .help = Sign in for it, or give it an API key.
# After an installation, setup opens the app once, and checks it before that.
already_opened = Setup has already opened the app once and can’t check it a second time.
    .help = Open the app yourself.
app_being_placed = The new version of the app is being installed right now.
app_changed = { $app ->
        [missing] An app was changed after it was installed.
       *[other] { $app } was changed after it was installed.
    }
    .help = Run the setup again. It puts the right app back.
    .command = ck setup
app_did_not_open = The app passed its check, but it didn’t open.
    .help = Try to open it once more.
app_files_differ = The app’s files aren’t the ones that were downloaded and checked, so the app wasn’t opened.
    .help = Run the setup again before you open the app. It puts the right one back.
    .command = ck setup
app_is_open = The app or a part of it is still running, so the new version isn’t installed yet.
    .help = Quit the app. Then the new version can be installed.
app_link_changed = { $app ->
        [missing] An app opens a different program now than the one that was installed.
       *[other] { $app } opens a different program now than the one that was installed.
    }
    .help = Run the setup again. It puts the right app back.
    .command = ck setup
app_missing = { $app ->
        [missing] An app that was installed is missing now.
       *[other] { $app } was installed, but it’s missing now.
    }
    .help = Run the setup again. It puts the right app back.
    .command = ck setup
app_not_placed = The new version of the app was downloaded, but it couldn’t be installed.
    .help = Start the update again.
app_only = The safety level doesn’t allow joining your computers in this way.
    .help = Do it in Alfonso.
app_state_unknown = It wasn’t clear whether the app was open, so the update left it as it is.
    .help = The new version of the app comes with the next update.
approval_timed_out = Nobody answered “Verify it’s you” in time.
    .help = Try again and answer the question.
approved_settings_unreadable = { -cortexkit } can’t read your approved settings.
    .help = Approve the settings again.
# After an answer with no, the next question has to wait. It must not read as a punishment.
asked_too_often = “Verify it’s you” was answered with no a moment ago, so the next question has to wait.
    .help = { $wait ->
        [missing] Try again in a moment.
       *[other] Try again in { $wait }.
    }
backup_not_possible = { -cortexkit } couldn’t make a backup before the update, so nothing was updated.
    .help = Check that the disk isn’t full before you decide to update without a backup.
bad_args = This version of { -cortexkit } doesn’t understand what was asked for, so it can’t join your computers.
    .help = Update { -cortexkit }.
bootstrap_release_mismatch = This setup program doesn’t fit the version of { -cortexkit } that it should install.
    .help = Download the newest setup program and start that one.
# The person has asked to cancel joining. The computer was its own main computer before, and it can’t become that again. Either other
# computers use it as their main computer now, or it still belongs together with others. Nobody has said which of the two it is, so the
# sentence doesn’t, either.
cancel_hub_has_other_members = { $computer ->
        [here] This computer can’t go back to being its own main computer.
        [unnamed] That computer can’t go back to being its own main computer.
       *[other] { $computer } can’t go back to being its own main computer.
    }
    .help = Check which computers use it as their main computer, and whether it’s still joined with other computers.
# The person has asked to cancel joining while the main computer is being changed. Nothing is wrong; it only has to end first.
cancel_hub_move_held = The change of the main computer isn’t finished yet.
    .help = Wait until it’s done, then try again.
cancel_hub_unavailable = Joining can’t be cancelled yet, because there’s no connection to your main computer.
    .help = Try again in a moment.
# The person has asked to cancel joining and was asked to confirm it. Meanwhile something changed, so the question no longer fitted. The
# command asks once more. It mustn’t sound as if the person had been too slow, or as if joining were cancelled now.
cancel_join_changed = While you were being asked, something about joining your computers changed.
    .help = Try again to cancel joining.
    .command = ck hub join --cancel
# Cancelling has begun and is still going on. The same command, given once more, shows how it ended. It mustn’t sound as if the first try had
# failed, and nobody has said yet that it will succeed.
cancel_pending = { $computer ->
        [here] This computer is going back to being its own main computer.
        [unnamed] That computer is going back to being its own main computer.
       *[other] { $computer } is going back to being its own main computer.
    }
    .help = To see the result, cancel joining once more.
    .command = ck hub join --cancel
# The person has asked to cancel joining, but this version is too old for that. A newer one can do it.
cancel_unavailable = { $computer ->
        [here] This version of { -cortexkit } can’t make this computer its own main computer again.
        [unnamed] This version of { -cortexkit } can’t make that computer its own main computer again.
       *[other] This version of { -cortexkit } can’t make { $computer } its own main computer again.
    }
    .help = Update { -cortexkit }.
cancel_unconfirmed = It isn’t clear whether joining was cancelled.
    .help = Check which main computer you’re using before you try again.
cancel_verify_declined = Joining wasn’t cancelled, because it wasn’t confirmed that it’s you.
    .help = If you want to cancel it, try again and answer the question.
cancel_verify_unavailable = { $computer ->
        [here] Joining wasn’t cancelled, because “Verify it’s you” couldn’t be shown on this computer.
        [unnamed] Joining wasn’t cancelled, because “Verify it’s you” couldn’t be shown on that computer.
       *[other] Joining wasn’t cancelled, because “Verify it’s you” couldn’t be shown on { $computer }.
    }
    .help = Try again when you’re at that computer.
cannot_verify = { $computer ->
        [here] “Verify it’s you” couldn’t be shown on this computer, so nothing was approved.
        [unnamed] “Verify it’s you” couldn’t be shown on that computer, so nothing was approved.
       *[other] “Verify it’s you” couldn’t be shown on { $computer }, so nothing was approved.
    }
    .help = Try again. If this continues, let { -cortexkit } check itself.
    .command = ck doctor
check_diagnostic = { $module ->
        [missing] The check has noted details that can help if you ask for support.
       *[other] The check has noted details about { $module } that can help if you ask for support.
    }
check_failed = { $module ->
        [missing] A part of the check couldn’t be finished.
       *[other] The check of { $module } couldn’t be finished.
    }
    .help = Let { -cortexkit } check itself again. If that doesn’t help, ask for help at cortexkit.io/support.
    .command = ck doctor
    .link = https://cortexkit.io/support
check_skipped = { $module ->
        [missing] A part of the check wasn’t done completely.
       *[other] The check of { $module } wasn’t done completely.
    }
check_timed_out = { $module ->
        [missing] A part of the check took too long.
       *[other] The check of { $module } took too long.
    }
    .help = Let { -cortexkit } check itself again in a moment.
    .command = ck doctor
# “ckni” is a program for scripts. It can't ask anybody anything.
ckni = Joining your computers needs answers from you, and this program can’t ask you.
    .help = Do it in Alfonso.
computer_not_supported = { -cortexkit } isn’t available for this kind of computer.
computer_unavailable = { $computer ->
        [missing] That computer can’t be reached. It may be off, asleep or offline.
        [unnamed] That computer can’t be reached. It may be off, asleep or offline.
       *[other] { $computer } can’t be reached. It may be off, asleep or offline.
    }
    .help = Check that it’s on and connected, then try again.
contents_unread = { $computer ->
        [here] { -cortexkit } couldn’t find out which Fonsos and projects are on this computer.
        [unnamed] { -cortexkit } couldn’t find out which Fonsos and projects are on that computer.
       *[other] { -cortexkit } couldn’t find out which Fonsos and projects are on { $computer }.
    }
    .help = Try again in a moment.
# The update ended in between: the service is new, the program “ck” is old. Starting the update again does help here, unlike in
# service_not_installed_by_setup. $updated and $not_updated are names of parts, one or several, so no form depends on how many there are.
core_update_incomplete = { $updated ->
        [missing] { $not_updated ->
                [missing] The { -cortexkit } service is updated, but the program “ck” still has its old version.
               *[other] The { -cortexkit } service is updated, but the program “ck” still has its old version. Not updated yet: { $not_updated }.
            }
       *[other] { $not_updated ->
                [missing] The { -cortexkit } service is updated, but the program “ck” still has its old version. Already updated: { $updated }.
               *[other] The { -cortexkit } service is updated, but the program “ck” still has its old version. Already updated: { $updated }. Not updated yet: { $not_updated }.
            }
    }
    .help = Start the update again to finish it.
daemon_busy = The { -cortexkit } service is running, but it didn’t answer in time.
    .help = Let { -cortexkit } check itself again in a moment.
    .command = ck doctor
daemon_connection_lost = The connection to the { -cortexkit } service was lost during the check.
    .help = Let { -cortexkit } check itself again.
    .command = ck doctor
daemon_cpu_high = The { -cortexkit } service is keeping the processor busier than usual. You don’t have to do anything.
daemon_not_answering = The { -cortexkit } service isn’t answering.
    .help = Start the service again. If this continues, ask for help at cortexkit.io/support.
    .command = ck stack start
    .link = https://cortexkit.io/support
# Somebody has told the check to use another service than the usual one.
daemon_override_not_answering = The { -cortexkit } service that was chosen for this check isn’t answering.
    .help = Check that the right one was chosen.
declined = Your computers weren’t joined, because it wasn’t confirmed that it’s you.
    .help = Try again and answer the question.
devices_unavailable = Your paired computers can’t be shown yet, because { -connected-devices } didn’t answer.
    .help = Try again in a moment.
disk_low_space = { $free ->
        [missing] The disk that { -cortexkit } uses is almost full.
       *[other] The disk that { -cortexkit } uses is almost full. Only { $free } are free.
    }
    .help = Free up some space.
disk_too_full = { $needed ->
        [missing] There isn’t enough free space on the disk.
       *[other] There isn’t enough free space on the disk. { $needed } are needed.
    }
    .help = Free up some space, then try again.
# Whoever starts the check can give it something along, such as the message that was refused.
doctor_context_refused = The check couldn’t use the extra details that it was given.
    .help = Let { -cortexkit } check itself without them.
    .command = ck doctor
doctor_nested_fix_refused = The doctor’s assistant can’t start this fix itself.
    .help = Let { -cortexkit } check itself again, and choose the fix there.
    .command = ck doctor
doctor_usage = The check was started with options that are missing or don’t go together.
    .help = Look at which options there are.
    .command = ck doctor --help
download_damaged = The downloaded file is damaged or isn’t the right one.
    .help = Download it again.
download_failed = The download didn’t finish.
    .help = Check the internet connection, then try again.
download_missing = Setup can’t check the app, because the downloaded file isn’t there any more.
    .help = Open the app yourself.
# The next eight belong together. Before a part of CortexKit restarts, it finishes what it’s doing, and there’s a limit to how long that may
# take. Meanwhile one line tells about it, in a terminal and in Alfonso, for example: “Agent Coordination finishes an answer before it
# restarts. The oldest answer has been running for 2 minutes. This can take up to 8 minutes more. Press R to restart it now.” Some are whole
# sentences. The others are pieces that fill a value of such a sentence: drain_work_count and drain_work_more fill $work, joined with commas,
# and drain_time fills $age, $left and $limit. A piece never changes its ending. So write the pieces in their basic form, as they stand in a
# list, and each sentence so that the basic form is right there, for example after a colon.
# This one stands behind the others in a terminal. The person doesn’t have to do anything. R is a key on the keyboard and stays R in every
# language.
drain_press_r = Press R to restart it now.
# The person has pressed R. The part didn’t wait for the step it was on. What a Fonso was writing just then is written again; every step that
# was finished stays. Nothing has to be asked again.
drain_restarting_now = { $module } is restarting now. Only what it’s writing at the moment is written again.
# A piece: a length of time in its basic form. It fills $age, $left and $limit below. $unit is a second or a minute, and [other] is the minute.
drain_time = { $unit ->
        [second] { $count ->
                [one] 1 second
               *[other] { $count } seconds
            }
       *[other] { $count ->
                [one] 1 minute
               *[other] { $count } minutes
            }
    }
# The part is still busy, and nobody knows with what. $left is a length of time from drain_time, such as “8 minutes”: that much is left at
# most. It can be over sooner.
drain_wait_general = { $module } finishes the work it’s doing before it restarts. This can take up to { $left } more.
# The same for an older version, which doesn’t say how much time is left. $limit is a length of time from drain_time: the whole of it, counted
# from the beginning, and not what is left. So this sentence must not say “more” or “left”.
drain_wait_legacy = { $module } finishes the work it’s doing before it restarts. This can take up to { $limit }.
# The part has said what is still running in it. It waits only until each of these has finished the step it’s on, not until they’re done. $work is one piece from drain_work_count or several, joined with commas: “2 answers, a summary, 3
# more”. They can be one or many, of any gender, so nothing in the sentence may depend on them. $age and $left are lengths of time from
# drain_time. $age is how long the oldest piece of work has been running. If a Fonso is writing in it at the moment, or using a tool, the
# sentence names that. Otherwise the work can be anything, and “this” has to fit one piece as well as several.
drain_wait_named = { $phase ->
        [answer] { $module } waits for the current step of { $work } before it restarts. The oldest answer has been running for { $age }. This can take up to { $left } more.
        [tool] { $module } waits for the current step of { $work } before it restarts. The oldest tool call has been running for { $age }. This can take up to { $left } more.
       *[other] { $module } waits for the current step of { $work } before it restarts. This has been running for { $age } and can take up to { $left } more.
    }
# A piece: one kind of work and how much of it there is, in its basic form. It fills $work in drain_wait_named, alone or in a list with
# commas. chat: what a Fonso is answering in a chat. worker: a task that an agent does for a Fonso. consultation: several models are asked for
# advice. side_question: a question that’s asked beside a chat, without interrupting it. automation: one that runs right now. summary: of the
# older part of a chat. other: some other work.
drain_work_count = { $kind ->
        [chat] { $count ->
                [one] an answer
               *[other] { $count } answers
            }
        [worker] { $count ->
                [one] a worker’s task
               *[other] { $count } workers’ tasks
            }
        [consultation] { $count ->
                [one] a consultation
               *[other] { $count } consultations
            }
        [side_question] { $count ->
                [one] a side question
               *[other] { $count } side questions
            }
        [automation] { $count ->
                [one] an automation
               *[other] { $count } automations
            }
        [summary] { $count ->
                [one] a summary
               *[other] { $count } summaries
            }
       *[other] { $count ->
                [one] another task
               *[other] { $count } other tasks
            }
    }
# A piece: the last one in $work of drain_wait_named, behind a comma. So much more work is there than the line names, of any kind.
drain_work_more = { $count } more
files_not_saved = Setup couldn’t save a file that it needs.
    .help = Check that the disk isn’t full and that your account is allowed to save files there. Then try again.
fix_applied = The part reports that the fix is done.
fix_failed = The part couldn’t carry out the fix.
    .help = Let { -cortexkit } check itself again.
    .command = ck doctor
fix_finding_gone = The problem that this fix was for isn’t there any more.
fix_no_result = It isn’t clear whether the fix worked, because the part didn’t report back.
    .help = Let { -cortexkit } check itself again before you try the fix once more.
    .command = ck doctor
fix_not_available = There’s no fix to choose for this problem.
    .help = Read what the check advises.
fix_not_safe_to_run = The fix wasn’t carried out, because that wouldn’t have been safe.
    .help = Let { -cortexkit } check itself again before you try the fix once more.
    .command = ck doctor
fix_not_verified = The part couldn’t be stopped for the fix, because it wasn’t confirmed that it’s you.
    .help = Try again and answer the question.
fix_plan_changed = The fix would do something else now than what you looked at.
    .help = Let { -cortexkit } check itself again, and look at the new fix.
    .command = ck doctor
fix_program_changed = The program of the part changed in the meantime, so the fix wasn’t started.
    .help = Let { -cortexkit } check itself again before you try the fix once more.
    .command = ck doctor
fix_refused = The part refused to carry out the fix.
    .help = Let { -cortexkit } check itself again before you try the fix once more.
    .command = ck doctor
# The part was stopped for the fix. Whether it was running before, and should be running again, couldn't be restored.
fix_restart_failed = After the fix, the part couldn’t be put back to how it was before: running or stopped.
    .help = Check whether it’s running, and start it if you need it.
fix_risky_not_allowed = This fix is risky, so it runs only if you allow it.
    .help = Read what it does before you allow it.
fix_stop_failed = The part couldn’t be stopped for the fix.
    .help = Let { -cortexkit } check itself again before you try the fix once more.
    .command = ck doctor
folder_has_unknown_files = { $folder ->
        [missing] The folder for { -cortexkit } isn’t empty, and setup doesn’t know what’s in it.
       *[other] The folder { $folder } for { -cortexkit } isn’t empty, and setup doesn’t know what’s in it.
    }
folder_permissions = { $computer ->
        [here] Other accounts on this computer may have access to files of { -cortexkit }.
        [unnamed] Other accounts on that computer may have access to files of { -cortexkit }.
       *[other] Other accounts on { $computer } may have access to files of { -cortexkit }.
    }
    .help = Make sure that only your own user account can open the files and folders of { -cortexkit }.
# When a computer is joined with others, its Fonsos come along. One that runs somewhere else doesn't.
fonso_stays_behind = { $fonso ->
        [missing] { $name ->
                [missing] A Fonso stays behind.
               *[other] { $name } stays behind.
            }
        [unnamed] A Fonso stays behind.
       *[other] { $fonso } stays behind.
    }
    .help = { $computer ->
        [missing] { $computer_name ->
                [missing] It runs on another computer.
               *[other] It runs on { $computer_name }.
            }
        [unnamed] It runs on another computer.
       *[other] It runs on { $computer }.
    }
hub_change_refused = { -connected-devices } refused to change to the other main computer.
    .help = Check for updates on all your computers, then try again.
hub_change_unconfirmed = It isn’t clear which main computer you’re using now.
    .help = Check that before you try again.
hub_changed = { $computer ->
        [missing] The other computer changed to another main computer while you were joining the two.
        [unnamed] The other computer changed to another main computer while you were joining the two.
       *[other] { $computer } changed to another main computer while you were joining the two.
    }
    .help = Try again, and look at what comes along once more.
hub_not_named = { $computer ->
        [missing] The other computer hasn’t said yet which main computer it uses.
        [unnamed] The other computer hasn’t said yet which main computer it uses.
       *[other] { $computer } hasn’t said yet which main computer it uses.
    }
    .help = Check that it’s on and connected, then try again.
# $computer is the computer that this is about, and $main_computer the one that keeps the shared things together. Both can have a name.
hub_peer_away = { $computer ->
        [here] { $main_computer ->
                [missing] This computer has no connection to your main computer. Until the connection is back, nothing changes in shared projects on this computer.
                [unnamed] This computer has no connection to your main computer. Until the connection is back, nothing changes in shared projects on this computer.
               *[other] This computer has no connection to { $main_computer }, your main computer. Until the connection is back, nothing changes in shared projects on this computer.
            }
        [unnamed] { $main_computer ->
                [missing] That computer has no connection to your main computer. Until the connection is back, nothing changes in shared projects on that computer.
                [unnamed] That computer has no connection to your main computer. Until the connection is back, nothing changes in shared projects on that computer.
               *[other] That computer has no connection to { $main_computer }, your main computer. Until the connection is back, nothing changes in shared projects on that computer.
            }
       *[other] { $main_computer ->
                [missing] { $computer } has no connection to your main computer. Until the connection is back, nothing changes in shared projects on { $computer }.
                [unnamed] { $computer } has no connection to your main computer. Until the connection is back, nothing changes in shared projects on { $computer }.
               *[other] { $computer } has no connection to { $main_computer }, your main computer. Until the connection is back, nothing changes in shared projects on { $computer }.
            }
    }
    .help = Check that your main computer is on and connected.
# A computer that is signed out reaches only computers on its own network.
hub_signed_out = { $computer ->
        [here] { $main_computer ->
                [missing] The sign-in of this computer to your { -cortexkit } account has ended, so it can’t reach your main computer.
                [unnamed] The sign-in of this computer to your { -cortexkit } account has ended, so it can’t reach your main computer.
               *[other] The sign-in of this computer to your { -cortexkit } account has ended, so it can’t reach { $main_computer }, your main computer.
            }
        [unnamed] { $main_computer ->
                [missing] The sign-in of that computer to your { -cortexkit } account has ended, so it can’t reach your main computer.
                [unnamed] The sign-in of that computer to your { -cortexkit } account has ended, so it can’t reach your main computer.
               *[other] The sign-in of that computer to your { -cortexkit } account has ended, so it can’t reach { $main_computer }, your main computer.
            }
       *[other] { $main_computer ->
                [missing] The sign-in of { $computer } to your { -cortexkit } account has ended, so it can’t reach your main computer.
                [unnamed] The sign-in of { $computer } to your { -cortexkit } account has ended, so it can’t reach your main computer.
               *[other] The sign-in of { $computer } to your { -cortexkit } account has ended, so it can’t reach { $main_computer }, your main computer.
            }
    }
    .help = { $computer ->
        [here] Sign in again on this computer.
        [unnamed] Sign in again on that computer.
       *[other] Sign in again on { $computer }.
    }
# Before the computers sync, each part that gives out permissions counting on all of them pauses these. An older version of such a part can’t do that.
# It’s always about the computer on which the person is.
guards_pending = Your computers can’t sync yet, because a part of { -cortexkit } on this computer hasn’t paused the permissions for all your computers.
    .help = Update { -cortexkit } on this computer, then try again.
hub_unavailable = { $computer ->
        [missing] Your main computer didn’t answer.
        [unnamed] Your main computer didn’t answer.
       *[other] { $computer }, your main computer, didn’t answer.
    }
    .help = Check that it’s on and connected, then try again.
hub_unknown = { $computer ->
        [missing] It isn’t clear which main computer the other computer uses.
        [unnamed] It isn’t clear which main computer the other computer uses.
       *[other] It isn’t clear which main computer { $computer } uses.
    }
    .help = Check for updates on all your computers, then try again.
hub_verify_busy = { -cortexkit } is still waiting for an earlier “Verify it’s you”.
    .help = Answer or close that question, then try again.
hub_verify_needs_password = { $computer ->
        [here] Your account on this computer has no password, so { -cortexkit } can’t check that it’s you.
        [unnamed] Your account on that computer has no password, so { -cortexkit } can’t check that it’s you.
       *[other] Your account on { $computer } has no password, so { -cortexkit } can’t check that it’s you.
    }
    .help = Give the account a password, then try again.
hub_verify_needs_service = { $computer ->
        [here] “Verify it’s you” doesn’t work on this computer, because the part of Linux that asks for passwords is missing.
        [unnamed] “Verify it’s you” doesn’t work on that computer, because the part of Linux that asks for passwords is missing.
       *[other] “Verify it’s you” doesn’t work on { $computer }, because the part of Linux that asks for passwords is missing.
    }
    .help = Somebody with an administrator account on the computer can install it. The package is called “polkitd” on Ubuntu and Debian, and “polkit” on Fedora and Red Hat. The desktop needs its own window for passwords, too, such as “polkit-kde-agent-1”. Then try again.
hub_verify_needs_setup = { $computer ->
        [here] This computer isn’t set up yet for “Verify it’s you”.
        [unnamed] That computer isn’t set up yet for “Verify it’s you”.
       *[other] { $computer } isn’t set up yet for “Verify it’s you”.
    }
    .help = Run the setup again. It does what’s missing.
    .command = ck setup
hub_verify_no_presence = { $computer ->
        [here] “Verify it’s you” couldn’t be shown on this computer.
        [unnamed] “Verify it’s you” couldn’t be shown on that computer.
       *[other] “Verify it’s you” couldn’t be shown on { $computer }.
    }
    .help = Unlock its screen, then try again there.
# “root” is the name of the administrator's account and stays as it is.
hub_verify_root_user = { $computer ->
        [here] { -cortexkit } runs with the account “root” on this computer, and “Verify it’s you” doesn’t work for that account.
        [unnamed] { -cortexkit } runs with the account “root” on that computer, and “Verify it’s you” doesn’t work for that account.
       *[other] { -cortexkit } runs with the account “root” on { $computer }, and “Verify it’s you” doesn’t work for that account.
    }
    .help = Install and use { -cortexkit } with your own account.
hub_verify_timed_out = Nobody answered “Verify it’s you” in time.
    .help = Try again and answer the question.
# “ck” is the name of the program that is used in a terminal.
install_layout_old = The program “ck” is still in its old place on the disk.
    .help = Run the setup again. It moves the program to its new place.
    .command = ck setup
install_records_unreadable = { -cortexkit } can’t update, because the record of what’s installed can’t be read.
    .help = Let { -cortexkit } check itself, then try again.
    .command = ck doctor
installation_needs_repair = { $computer ->
        [here] Something is wrong with { -cortexkit } on this computer, so setup can’t change it yet.
        [unnamed] Something is wrong with { -cortexkit } on that computer, so setup can’t change it yet.
       *[other] Something is wrong with { -cortexkit } on { $computer }, so setup can’t change it yet.
    }
    .help = Let { -cortexkit } check itself, and use the fixes that it offers. Then try again.
    .command = ck doctor
installer_too_new = The version that can be downloaded at the moment is too old for this setup program.
    .help = Try again later.
# Somebody sets up a Mac with a chip from Intel. This part is only made for Macs with a chip from Apple. Nothing is broken, and CortexKit
# works without it: search goes by the words themselves and not by meaning, and speech is handled by a provider on the internet. So don’t
# write “only” or “not available”.
intel_local_ai_unavailable = { $computer ->
        [here] { -local-ai-engine } needs a Mac with an Apple chip. On this computer, search finds the exact words, and speech goes to a provider.
        [unnamed] { -local-ai-engine } needs a Mac with an Apple chip. On that computer, search finds the exact words, and speech goes to a provider.
       *[other] { -local-ai-engine } needs a Mac with an Apple chip. On { $computer }, search finds the exact words, and speech goes to a provider.
    }
# Somebody wants to set up CortexKit on a Mac with a chip from Intel, but some parts aren’t published for it yet. Nothing is broken. Don’t
# promise when they come. $parts are names for people, one or several, so no form depends on how many there are.
intel_packages_pending = { -cortexkit } for Macs with an Intel chip is coming. Not ready to download yet: { $parts }.
# A report is sent as a public “issue” on GitHub.
issue_no_targets = There’s no report that can be published on GitHub.
issue_not_confirmed = It isn’t clear whether the report was published on GitHub.
    .help = Look on GitHub whether it’s there before you try again.
issue_preview_changed = The report has changed since the preview, or it would go somewhere else now.
    .help = Look at a new preview.
# “GitHub CLI” is the name of a program.
issue_sign_in_unavailable = The report couldn’t be published, because GitHub CLI isn’t signed in.
    .help = Sign in to GitHub CLI, then try again.
    .command = gh auth login
join_agent_archived_in_fleet = A Fonso that should come along is archived on another of your computers.
    .help = Bring it back from the archive there, then try again.
# Its role is what it's responsible for, and its relationships are which Fonso it reports to.
join_agent_conflict = A Fonso that should come along has another role on your other computers, or reports to another Fonso there.
    .help = Send a diagnostic report, so that the cause can be found.
join_agent_held_in_fleet = A Fonso that should come along already runs on another of your computers.
    .help = Send a diagnostic report, so that the cause can be found.
join_agent_name_unavailable = { $computer ->
        [here] No free name was found for one of the Fonsos on this computer.
        [unnamed] No free name was found for one of the Fonsos on that computer.
       *[other] No free name was found for one of the Fonsos on { $computer }.
    }
    .help = Give it another name, then try again.
join_agent_retired_in_fleet = { $computer ->
        [here] A Fonso that works on this computer is retired on your other computers.
        [unnamed] A Fonso that works on that computer is retired on your other computers.
       *[other] A Fonso that works on { $computer } is retired on your other computers.
    }
    .help = { $computer ->
        [here] Retire it on this computer, too, then try again.
        [unnamed] Retire it on that computer, too, then try again.
       *[other] Retire it on { $computer }, too, then try again.
    }
join_archived_agents_present = { $computer ->
        [here] A Fonso on this computer is archived, so it can’t come along.
        [unnamed] A Fonso on that computer is archived, so it can’t come along.
       *[other] A Fonso on { $computer } is archived, so it can’t come along.
    }
    .help = Bring it back from the archive first, then try again.
join_hub_replaced = You’re using another main computer now than when you started joining your computers.
    .help = Choose the earlier main computer again, then try once more.
join_member_removed = { $computer ->
        [here] This computer was removed from your other computers some time ago.
        [unnamed] That computer was removed from your other computers some time ago.
       *[other] { $computer } was removed from your other computers some time ago.
    }
    .help = Allow it again on one of them, then try again.
join_not_cancellable = Joining your computers has already begun and can’t be cancelled any more.
join_record_refused = Your other computers didn’t accept something that should come along.
    .help = Send a diagnostic report, so that the cause can be found.
join_residence_unknown = { $computer ->
        [here] { -cortexkit } doesn’t know yet for certain which Fonsos run on this computer.
        [unnamed] { -cortexkit } doesn’t know yet for certain which Fonsos run on that computer.
       *[other] { -cortexkit } doesn’t know yet for certain which Fonsos run on { $computer }.
    }
    .help = Try again in a moment.
join_unconfirmed = It isn’t clear whether joining your computers has begun.
    .help = Check which main computer you’re using before you try again.
list_not_usable = The list of new versions couldn’t be used.
    .help = Try again later.
lists_parted = { $computer ->
        [missing] Your computers are out of sync: each of them has changed your Fonsos and projects on its own. Nothing is lost.
        [unnamed] Your computers are out of sync: each of them has changed your Fonsos and projects on its own. Nothing is lost.
       *[other] { $computer } is out of sync with your other computers: each has changed your Fonsos and projects on its own. Nothing is lost.
    }
    .help = Update { -fonsos-and-projects }, then try again.
# While computers that are out of sync are synced again, some permissions have to be got back from the other computers. An older part can’t do that.
permission_recovery_unavailable = Getting the permissions back needs a newer version of { -connected-devices }.
    .help = Update { -connected-devices }, then try again.
# Syncing computers again that are out of sync didn’t happen. The service has several reasons for it and gives none here, so nothing is said about why, or about what
# was changed.
split_blocked = Your computers weren’t synced again.
    .help = Try again. If it still doesn’t work, send a diagnostic report.
# The differences between the computers were shown, and something changed there before the yes.
split_report_changed = Your Fonsos or projects changed again while you were looking at the differences.
    .help = Look at the new differences before you sync again.
message_hub_missing = Rooms, folders and memories can’t be shared yet, because none of your computers is the main computer.
    .help = Choose your main computer.
message_hub_not_chosen = None of your paired computers is the main computer yet.
    .help = Choose one of them.
module_admission_refused = { $module ->
        [missing] The { -cortexkit } service refused to start a part.
       *[other] The { -cortexkit } service refused to start { $module }.
    }
    .help = Check for updates. If that doesn’t help, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
module_checks_local_only = The parts of { -cortexkit } weren’t checked, because that works only on their own computer.
    .help = Let { -cortexkit } check itself there.
    .command = ck doctor
module_crash_loop = { $module ->
        [missing] A part of { -cortexkit } crashed at least three times in ten minutes.
       *[other] { $module } crashed at least three times in ten minutes.
    }
    .help = Check for updates. If that doesn’t help, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
module_degraded = { $module ->
        [missing] Not everything in a part of { -cortexkit } works at the moment.
       *[other] Not everything in { $module } works at the moment.
    }
    .help = If this continues, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
module_draining = { $module ->
        [missing] A part of { -cortexkit } is finishing its work before it stops.
       *[other] { $module } is finishing its work before it stops.
    }
module_failed = { $module ->
        [missing] A part of { -cortexkit } couldn’t start, or it stopped again.
       *[other] { $module } couldn’t start, or it stopped again.
    }
    .help = Start it again. If this continues, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
module_needs_approval = { $module ->
        [missing] A part of { -cortexkit } can’t start until a change to its settings or its program is approved.
       *[other] { $module } can’t start until a change to its settings or its program is approved.
    }
    .help = Look at the changes that wait for your approval.
module_needs_service_update = { $module } needs a newer version of the { -cortexkit } service.
    .help = Update { -cortexkit } first.
module_not_serving = { $module ->
        [missing] A part of { -cortexkit } isn’t ready for work.
       *[other] { $module } isn’t ready for work.
    }
    .help = Start it again. If this continues, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
module_observed_unhealthy = { $module ->
        [missing] The { -cortexkit } service has noticed that a part doesn’t do what it’s asked for.
       *[other] The { -cortexkit } service has noticed that { $module } doesn’t do what it’s asked for.
    }
    .help = Restart it. If this continues, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
module_refused = { $module ->
        [missing] A part of { -cortexkit } can’t start with its current settings or its current version.
       *[other] { $module } can’t start with its current settings or its current version.
    }
    .help = Check its settings, and whether there’s an update.
module_registration_unsupported = { $module ->
        [missing] This version of a part doesn’t support settings protection, so the part can’t start.
       *[other] This version of { $module } doesn’t support settings protection, so it can’t start.
    }
    .help = Update it.
module_release_list_missing = { $module ->
        [missing] The { -cortexkit } service can’t check a part, because the list of versions isn’t up to date.
       *[other] The { -cortexkit } service can’t check { $module }, because the list of versions isn’t up to date.
    }
    .help = Check for updates.
module_release_refused = { $module ->
        [missing] The { -cortexkit } service doesn’t start this version of a part, because it’s too old or was withdrawn.
       *[other] The { -cortexkit } service doesn’t start this version of { $module }, because it’s too old or was withdrawn.
    }
    .help = Install the updates.
module_release_withdrawn = The { -cortexkit } service doesn’t start the new version of { $module }, because that version was withdrawn.
    .help = Update it when there’s a newer one.
module_restarting = { $module ->
        [missing] A part of { -cortexkit } is restarting.
       *[other] { $module } is restarting.
    }
module_setting_invalid = { $setting ->
        [missing] { $module ->
                [missing] One of the saved settings has a value that this version doesn’t accept.
               *[other] One of the saved settings of { $module } has a value that this version doesn’t accept.
            }
       *[other] { $module ->
                [missing] The saved setting “{ $setting }” has a value that this version doesn’t accept.
               *[other] The saved setting “{ $setting }” of { $module } has a value that this version doesn’t accept.
            }
    }
    .help = Correct the value, or remove the setting.
module_setting_unknown = { $setting ->
        [missing] { $module ->
                [missing] This version doesn’t know one of the saved settings.
               *[other] This version of { $module } doesn’t know one of the saved settings.
            }
       *[other] { $module ->
                [missing] This version doesn’t know the saved setting “{ $setting }”.
               *[other] This version of { $module } doesn’t know the saved setting “{ $setting }”.
            }
    }
    .help = Correct its name, or remove the setting.
module_settings_problems_partial = There are more problems with settings than can be shown at once.
    .help = Correct the ones that are shown. Then let { -cortexkit } check itself again.
    .command = ck doctor
module_settings_refused = { $module ->
        [missing] The saved settings of a part don’t fit its version.
       *[other] The saved settings of { $module } don’t fit its version.
    }
    .help = Check the settings.
module_starting = { $module ->
        [missing] A part of { -cortexkit } is still starting.
       *[other] { $module } is still starting.
    }
module_stopped_by_operator = { $module ->
        [missing] A part of { -cortexkit } was stopped on purpose.
       *[other] { $module } was stopped on purpose.
    }
    .help = Start it again when you need it.
module_unhealthy = { $module ->
        [missing] A part of { -cortexkit } reports that it isn’t working.
       *[other] { $module } reports that it isn’t working.
    }
    .help = Restart it. If this continues, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
module_unknown_state = { $module ->
        [missing] The check couldn’t find out how a part of { -cortexkit } is doing.
       *[other] The check couldn’t find out how { $module } is doing.
    }
    .help = Check for updates.
module_unrecognized = { $module ->
        [missing] A part is installed that this { -cortexkit } doesn’t know.
       *[other] The installed { $module } isn’t one that { -cortexkit } knows.
    }
    .help = Run the setup again. It puts the right part back.
    .command = ck setup
module_unresponsive = { $module ->
        [missing] A part of { -cortexkit } isn’t answering.
       *[other] { $module } isn’t answering.
    }
    .help = If this continues, restart it.
module_waits_for_approval = The new version of { $module } can’t start until you approve it.
    .help = Look at the changes that wait for your approval.
modules_unavailable = The parts of { -cortexkit } couldn’t be checked, because its service isn’t answering.
    .help = Restart the service; your Fonsos pause for a minute meanwhile. Then let { -cortexkit } check itself again.
    .command = ck stack restart
move_wait_expired = Changing the main computer is taking longer than expected. It hasn’t stopped.
    .help = Look a little later which main computer you’re using.
move_waits_for_join = The change of the main computer can’t be finished, because the new one doesn’t know yet that your computers belong together.
    .help = { $computer ->
        [missing] You can make the earlier one your main computer again.
        [unnamed] You can make the earlier one your main computer again.
       *[other] You can make { $computer } your main computer again.
    }
needs_pairing_again = { $computer ->
        [missing] That computer was away from your account for a while, so it has to be paired again.
        [unnamed] That computer was away from your account for a while, so it has to be paired again.
       *[other] { $computer } was away from your account for a while, so it has to be paired again.
    }
    .help = Pair the two computers.
network_inspected = Something in your network looks into encrypted connections. { -cortexkit } can still connect.
network_inspection_blocks = { -cortexkit } can’t connect, because something in your network looks into encrypted connections, and its certificate isn’t trusted.
    .help = { $computer ->
        [here] This computer has to trust that certificate. Ask whoever runs your network.
        [unnamed] That computer has to trust that certificate. Ask whoever runs your network.
       *[other] { $computer } has to trust that certificate. Ask whoever runs your network.
    }
new_version_not_proved = It isn’t certain that the new version of { $module } works.
    .help = Start the update again. That checks it once more.
new_version_not_running = { $data_updated ->
        [yes] The new version of { $module } isn’t running yet, and the old one can’t read the updated data.
       *[other] The new version of { $module } is installed, but it doesn’t work properly yet.
    }
    .help = Let { -cortexkit } check itself to find out what’s wrong.
    .command = ck doctor
new_version_put_back = The new version of { $module } didn’t work, so the old version is back.
    .help = Update again when there’s a newer version.
no_join_pending = There’s no request to join computers any more that waits for your answer.
    .help = If you still want to join them, start from the beginning.
no_module_checks = { $module ->
        [missing] There are no checks for this part yet.
       *[other] There are no checks for { $module } yet.
    }
not_approved = This change isn’t approved yet.
    .help = Look at it, and approve it if you want it.
not_installed = { $computer ->
        [here] { -cortexkit } isn’t set up on this computer yet.
        [unnamed] { -cortexkit } isn’t set up on that computer yet.
       *[other] { -cortexkit } isn’t set up on { $computer } yet.
    }
    .help = Set it up, then try again.
    .command = ck setup
not_paired = { $computer ->
        [here] The computer that you chose isn’t paired with this computer.
        [unnamed] The computer that you chose isn’t paired with that computer.
       *[other] The computer that you chose isn’t paired with { $computer }.
    }
    .help = Pair the two first, then try again.
nothing_to_cancel = No computer is waiting to be joined, so there’s nothing to cancel.
old_hub_unknown = { -cortexkit } couldn’t find out which main computer you’re using now.
    .help = Try again in a moment.
old_version_kept = The update stopped, so this part still has its old version.
operator_install_timed_out = Installing a program that { -cortexkit } needs took too long, so setup stopped.
    .help = Wait a little, then run the setup again. It goes on where it stopped.
    .command = ck setup
operator_setup_left_for_later = You left the last step of the setup for later.
    .help = Run the setup again when you want to finish it. It goes on where it stopped.
    .command = ck setup
operator_setup_not_finished = The last step of the setup couldn’t be finished.
    .help = Run the setup again. It does what’s missing.
    .command = ck setup
other_app_in_the_way = There’s already an app in the place where setup wants to install this one.
    .help = Move the other app somewhere else, then try again.
# “ck” is the name of the program that is used in a terminal.
other_ck_in_the_way = There’s already a program “ck” that doesn’t come from setup.
    .help = Move it somewhere else, then try again.
other_copy_is_open = Another copy of the app is open, from a different folder.
    .help = Quit that copy, then try again.
other_installation = Setup has found another { -cortexkit } than the one it had just installed, so it didn’t open the app.
    .help = Open the app yourself.
other_installer_running = { $computer ->
        [here] Another setup is changing { -cortexkit } on this computer right now.
        [unnamed] Another setup is changing { -cortexkit } on that computer right now.
       *[other] Another setup is changing { -cortexkit } on { $computer } right now.
    }
    .help = Wait until it’s done, then try again.
pair_with_hub = { $computer ->
        [here] { $main_computer ->
                [missing] This computer isn’t paired with your main computer.
                [unnamed] This computer isn’t paired with your main computer.
               *[other] This computer isn’t paired with { $main_computer }, the main computer of your other computers.
            }
        [unnamed] { $main_computer ->
                [missing] That computer isn’t paired with your main computer.
                [unnamed] That computer isn’t paired with your main computer.
               *[other] That computer isn’t paired with { $main_computer }, the main computer of your other computers.
            }
       *[other] { $main_computer ->
                [missing] { $computer } isn’t paired with your main computer.
                [unnamed] { $computer } isn’t paired with your main computer.
               *[other] { $computer } isn’t paired with { $main_computer }, the main computer of your other computers.
            }
    }
    .help = Pair the two first, then try again.
part_cannot_be_used = An updated part can’t be used yet, because another part that it needs isn’t available.
    .help = Let { -cortexkit } check itself to find out which one.
    .command = ck doctor
part_not_running = { $module } still doesn’t work after the update.
    .help = Let { -cortexkit } check itself to find out what’s wrong.
    .command = ck doctor
# $parts are names for people, one or several. So no sentence with them has a form for one or for many.
parts_are_needed = { -cortexkit } also needs { $parts }.
    .help = Select what’s missing.
parts_cannot_be_chosen = This setup doesn’t offer { $parts }.
    .help = Leave that out.
pending_writes = { $count ->
        [missing] Some changes haven’t reached your earlier main computer yet.
        [one] One change hasn’t reached your earlier main computer yet.
       *[other] { $count } changes haven’t reached your earlier main computer yet.
    }
    .help = { $computer ->
        [missing] Choose the earlier main computer again and wait a moment. Then join your computers once more.
        [unnamed] Choose the earlier main computer again and wait a moment. Then join your computers once more.
       *[other] Choose { $computer } as your main computer again and wait a moment. Then join your computers once more.
    }
permissions_not_checked = On Windows, { -cortexkit } doesn’t check yet who has access to its folders.
permissions_went_back = The update brought back an earlier copy of your permissions. Some that you had revoked may count again.
    .help = Look through your permissions, and revoke the ones that you don’t want.
plan_changed = { $earlier_update ->
        [missing] The plan for the update has changed since you looked at it.
        [finished] The earlier update is finished now, so the plan has changed.
        [put_back] The part where the earlier update stopped has its old version again, so the plan has changed.
       *[other] The plan for the update has changed since you looked at it.
    }
    .help = Look at the new plan before you try again.
program_changed = { $program ->
        [missing] A program of { -cortexkit } was changed after it was installed.
       *[other] { $program } was changed after it was installed.
    }
    .help = Run the setup again. It puts the right program back.
    .command = ck setup
program_missing = { $program ->
        [missing] A program of { -cortexkit } was installed, but it’s missing now.
       *[other] { $program } was installed, but it’s missing now.
    }
    .help = Run the setup again. It puts the right program back.
    .command = ck setup
program_signature_invalid = { $program ->
        [missing] It couldn’t be confirmed that a program of { -cortexkit } comes from its publisher.
       *[other] It couldn’t be confirmed that { $program } comes from its publisher.
    }
    .help = Run the setup again. It puts the right program back.
    .command = ck setup
# Windows computers with an Arm processor on which the programs for x64 were installed.
programs_emulated = { $computer ->
        [here] { -cortexkit } on this computer was made for another kind of processor, so some parts don’t work.
        [unnamed] { -cortexkit } on that computer was made for another kind of processor, so some parts don’t work.
       *[other] { -cortexkit } on { $computer } was made for another kind of processor, so some parts don’t work.
    }
    .help = Remove { -cortexkit } from the computer, then install it again. Your settings and data stay.
programs_unprotected = { $computer ->
        [here] Other programs on this computer can look into running programs, so the vault doesn’t give out any saved keys.
        [unnamed] Other programs on that computer can look into running programs, so the vault doesn’t give out any saved keys.
       *[other] Other programs on { $computer } can look into running programs, so the vault doesn’t give out any saved keys.
    }
    .help = Run the setup again. It turns on the protection that’s missing for this.
    .command = ck setup
project_limit_unused = { $project ->
        [missing] { $computer ->
                [here] A limit from a project’s settings has no effect on this computer.
                [unnamed] A limit from a project’s settings has no effect on that computer.
               *[other] A limit from a project’s settings has no effect on { $computer }.
            }
        [unnamed] { $computer ->
                [here] A limit from a project’s settings has no effect on this computer.
                [unnamed] A limit from a project’s settings has no effect on that computer.
               *[other] A limit from a project’s settings has no effect on { $computer }.
            }
       *[other] { $computer ->
                [here] A limit from the settings of { $project } has no effect on this computer.
                [unnamed] A limit from the settings of { $project } has no effect on that computer.
               *[other] A limit from the settings of { $project } has no effect on { $computer }.
            }
    }
    .help = Don’t rely on this limit. Check the project’s settings.
project_setting_unused = { $project ->
        [missing] { $computer ->
                [here] Something in a project’s settings has no effect on this computer.
                [unnamed] Something in a project’s settings has no effect on that computer.
               *[other] Something in a project’s settings has no effect on { $computer }.
            }
        [unnamed] { $computer ->
                [here] Something in a project’s settings has no effect on this computer.
                [unnamed] Something in a project’s settings has no effect on that computer.
               *[other] Something in a project’s settings has no effect on { $computer }.
            }
       *[other] { $computer ->
                [here] Something in the settings of { $project } has no effect on this computer.
                [unnamed] Something in the settings of { $project } has no effect on that computer.
               *[other] Something in the settings of { $project } has no effect on { $computer }.
            }
    }
    .help = Check the project’s settings.
project_settings_scan_incomplete = The settings of some projects couldn’t be checked.
    .help = Let { -cortexkit } check itself again when the folders of the projects are available.
    .command = ck doctor
project_settings_unused_partial = { $count ->
        [missing] { $computer ->
                [here] Even more project settings have no effect on this computer than can be shown at once.
                [unnamed] Even more project settings have no effect on that computer than can be shown at once.
               *[other] Even more project settings have no effect on { $computer } than can be shown at once.
            }
        [one] { $computer ->
                [here] One more project setting has no effect on this computer.
                [unnamed] One more project setting has no effect on that computer.
               *[other] One more project setting has no effect on { $computer }.
            }
       *[other] { $computer ->
                [here] { $count } more project settings have no effect on this computer.
                [unnamed] { $count } more project settings have no effect on that computer.
               *[other] { $count } more project settings have no effect on { $computer }.
            }
    }
    .help = Check the settings of your projects.
protection_cannot_confirm = { $computer ->
        [here] Settings protection is off, because this computer isn’t set up yet for “Verify it’s you”.
        [unnamed] Settings protection is off, because that computer isn’t set up yet for “Verify it’s you”.
       *[other] Settings protection is off, because { $computer } isn’t set up yet for “Verify it’s you”.
    }
    .help = Run the setup again. It does what’s missing.
    .command = ck setup
protection_needs_review = { $computer ->
        [here] Settings protection is off, because { -cortexkit } on this computer has to be checked first.
        [unnamed] Settings protection is off, because { -cortexkit } on that computer has to be checked first.
       *[other] Settings protection is off, because { -cortexkit } on { $computer } has to be checked first.
    }
    .help = Let { -cortexkit } check itself.
    .command = ck doctor
protection_not_enabled = Settings protection couldn’t be turned on.
    .help = Try again. If this continues, let { -cortexkit } check itself.
    .command = ck doctor
protection_turned_off = { $computer ->
        [here] Settings protection was turned off on this computer.
        [unnamed] Settings protection was turned off on that computer.
       *[other] Settings protection was turned off on { $computer }.
    }
    .help = Turn it on if changes to the settings should wait for your approval.
# $setting is the name of the setting with the proxy, here and in each proxy_…: one of the system, such as HTTPS_PROXY, or one of { -cortexkit }.
proxy_failed = { -cortexkit } couldn’t connect through your network’s proxy.
    .help = { $setting ->
        [missing] Check the proxy settings, or ask whoever runs your network.
       *[other] Check the setting { $setting }, or ask whoever runs your network.
    }
proxy_not_answering = Your network’s proxy doesn’t answer, so there’s no connection.
    .help = { $setting ->
        [missing] Check its address in the proxy settings, or ask whoever runs your network.
       *[other] Check the proxy’s address in the setting { $setting }, or ask whoever runs your network.
    }
proxy_refused = Your network’s proxy doesn’t let this connection through.
    .help = { $setting ->
        [missing] Ask whoever runs your network to allow it.
       *[other] Ask whoever runs your network to allow it. The proxy comes from the setting { $setting }.
    }
proxy_script_unsupported = Your network uses a script to choose its proxy. { -cortexkit } can’t use that, and it couldn’t connect without a proxy.
    .help = Enter the address of the proxy yourself. Whoever runs your network knows it.
proxy_setting_invalid = { $setting ->
        [missing] { -cortexkit } can’t use the proxy setting that’s saved.
       *[other] { -cortexkit } can’t use the saved proxy setting “{ $setting }”.
    }
    .help = Correct the proxy setting.
proxy_sign_in = Your network’s proxy wants a sign-in, so there’s no connection.
    .help = { $setting ->
        [missing] Check the name and the password in the proxy settings.
       *[other] Check the name and the password in the setting { $setting }.
    }
proxy_sign_in_unsupported = Your network’s proxy wants a kind of sign-in that { -cortexkit } can’t do, so there’s no connection.
    .help = { $setting ->
        [missing] Ask whoever runs your network to let { -cortexkit } through without one.
       *[other] Ask whoever runs your network to let { -cortexkit } through without one. The proxy comes from the setting { $setting }.
    }
proxy_terminal_only = { $setting ->
        [missing] Only this terminal uses a proxy. The parts of { -cortexkit } connect without it.
       *[other] Only this terminal uses the proxy from the setting { $setting }. The parts of { -cortexkit } connect without it.
    }
    .help = Run the setup again if they should use it, too.
    .command = ck setup
release_list_too_old = The list of new versions is out of date, so nothing can be updated at the moment.
    .help = Try again later.
release_not_published = Not all of the update is available for this system yet.
    .help = Try again later.
release_withdrawn = The new version that was waiting isn’t offered any more.
    .help = The next update brings the newest version that’s offered.
# Below the name “{ -chat-bots }” in the list from which somebody picks what Setup installs.
chat_bots_detail = Lets your Fonsos answer in Slack, Discord and Telegram.
# Not a problem: it stands below the name of the part Remote Builds and says what that part does. So the first sentence begins with the verb.
# A build makes a finished program from its source.
remote_builds_detail = Runs builds and tests on { -cortexkit }’s build servers. Your account needs access to them.
report_changed = What comes along has changed in the meantime.
    .help = Try again, and look at the new list.
report_of_another_hub = This list of what comes along is for another main computer than the one that you’re using.
    .help = Check which main computer you’re using before you try again.
report_timeout = { $computer ->
        [here] { $main_computer ->
                [missing] This computer uses your new main computer now, but none of your other computers has let this computer in yet.
                [unnamed] This computer uses your new main computer now, but none of your other computers has let this computer in yet.
               *[other] This computer uses { $main_computer } as its main computer now, but none of your other computers has let this computer in yet.
            }
        [unnamed] { $main_computer ->
                [missing] That computer uses your new main computer now, but none of your other computers has let that computer in yet.
                [unnamed] That computer uses your new main computer now, but none of your other computers has let that computer in yet.
               *[other] That computer uses { $main_computer } as its main computer now, but none of your other computers has let that computer in yet.
            }
       *[other] { $main_computer ->
                [missing] { $computer } uses your new main computer now, but none of your other computers has let { $computer } in yet.
                [unnamed] { $computer } uses your new main computer now, but none of your other computers has let { $computer } in yet.
               *[other] { $computer } uses { $main_computer } as its main computer now, but none of your other computers has let { $computer } in yet.
            }
    }
    .help = Check that your main computer is on and connected, then try again.
report_unreadable = The list of what comes along couldn’t be read.
    .help = Try again in a moment.
safety_level_failed = The safety level that you chose couldn’t be saved.
    .help = Try again. If this continues, let { -cortexkit } check itself.
    .command = ck doctor
safety_level_not_set = { $computer ->
        [here] No safety level is chosen on this computer yet.
        [unnamed] No safety level is chosen on that computer yet.
       *[other] No safety level is chosen on { $computer } yet.
    }
    .help = Choose one.
safety_level_refused = { -cortexkit } can’t tell whether you’re allowed to change settings with your account, so no safety level can be set.
    .help = Ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
# Some other program has tried it, for example one in a terminal.
safety_level_unavailable = The safety level can’t be changed in this way, because you have to confirm it.
    .help = Change it in Alfonso.
# Somebody has put the CortexKit service there in another way. The update leaves it alone. Starting the update again doesn’t help here, unlike
# in core_update_incomplete, so the sentence has to say so. Don’t say that anything is broken.
service_not_installed_by_setup = The { -cortexkit } service wasn’t installed by the setup, so the program “ck” can’t update it. Starting the update again won’t help.
service_not_loaded = { $computer ->
        [here] The { -cortexkit } service isn’t set up properly on this computer, so it can’t start.
        [unnamed] The { -cortexkit } service isn’t set up properly on that computer, so it can’t start.
       *[other] The { -cortexkit } service isn’t set up properly on { $computer }, so it can’t start.
    }
    .help = Run the setup again. It puts that right.
    .command = ck setup
service_not_running = { $computer ->
        [here] The { -cortexkit } service isn’t running on this computer.
        [unnamed] The { -cortexkit } service isn’t running on that computer.
       *[other] The { -cortexkit } service isn’t running on { $computer }.
    }
    .help = Start it, then try again.
    .command = ck stack start
service_port_in_use = { $program ->
        [missing] Another program uses port { $port }, which the { -cortexkit } service needs.
       *[other] The program { $program } uses port { $port }, which the { -cortexkit } service needs.
    }
    .help = Free the port, or choose another one in the settings.
service_start_blocked = The { -cortexkit } service can’t start, because undoing an update isn’t finished.
    .help = Finish undoing the update first.
    .command = ck upgrade --undo
service_state_unknown = The check couldn’t find out whether the { -cortexkit } service is running.
service_stop_marker_stale = The { -cortexkit } service is running, although it’s still noted down as stopped. You don’t have to do anything.
service_stopped = The { -cortexkit } service was stopped on purpose.
    .help = Start it again when you need it.
    .command = ck stack start
settings_change_refused = { -cortexkit } doesn’t allow this account to change its settings.
    .help = Use the account with which { -cortexkit } runs.
settings_protection_off = Settings protection is off.
    .help = Turn it on if changes to the settings should wait for your approval.
settings_waiting = { $count ->
        [missing] Changes to the settings are waiting for your approval.
        [one] One change to the settings is waiting for your approval.
       *[other] { $count } changes to the settings are waiting for your approval.
    }
    .help = Look at what changes before you approve it.
setup_did_not_start = { $computer ->
        [here] Setup couldn’t start on this computer.
        [unnamed] Setup couldn’t start on that computer.
       *[other] Setup couldn’t start on { $computer }.
    }
    .help = Try again. If this continues, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
setup_part_failed = Setup couldn’t finish this part.
    .help = The log of the setup says what stopped it.
setup_part_limited = This part is set up, but not everything in it works yet.
setup_part_skipped = Setup left this part as it was.
    .help = Let { -cortexkit } check itself, then try again.
    .command = ck doctor
several_computers = Several of your paired computers have this name.
    .help = Give one of them another name, then try again.
signature_not_accepted = It couldn’t be confirmed that the app comes from { -cortexkit }, so it wasn’t opened.
    .help = Run the setup again before you open the app. It puts the right one back.
    .command = ck setup
stack_container_unproven = { $program ->
        [missing] A program wasn’t stopped, because it isn’t certain that it belongs to this installation.
       *[other] { $program } wasn’t stopped, because it isn’t certain that it belongs to this installation.
    }
stack_executable_changed = { $program ->
        [missing] A program wasn’t stopped, because it isn’t the one any more that { -cortexkit } started.
       *[other] { $program } wasn’t stopped, because it isn’t the one any more that { -cortexkit } started.
    }
stack_identity_unreadable = { $program ->
        [missing] A program wasn’t stopped, because { -cortexkit } couldn’t tell which one it is.
       *[other] { $program } wasn’t stopped, because { -cortexkit } couldn’t tell which program it is.
    }
stack_manager_error = It isn’t certain that the system did what { -cortexkit } asked it for.
    .help = Let { -cortexkit } check itself before you try again.
    .command = ck doctor
stack_presence_declined = { -cortexkit } wasn’t started or stopped, because it wasn’t confirmed that it’s you.
    .help = Try again and answer the question.
stack_presence_unavailable = { -cortexkit } wasn’t started or stopped, because “Verify it’s you” didn’t work.
    .help = Try again at the screen of the computer.
stack_roster_malformed = The record of the programs that { -cortexkit } has started is damaged.
    .help = Let { -cortexkit } check itself.
    .command = ck doctor
stack_roster_unknown_version = This version of { -cortexkit } can’t read the record of the programs that it has started.
    .help = Check for updates.
stack_roster_unreadable = The record of the programs that { -cortexkit } has started can’t be read.
    .help = Let { -cortexkit } check itself.
    .command = ck doctor
status_unread = { -cortexkit } couldn’t find out whether a computer is waiting to be joined.
    .help = Try again in a moment.
still_connecting = { $computer ->
        [here] { $main_computer ->
                [missing] The connection from this computer to your main computer isn’t ready yet.
                [unnamed] The connection from this computer to your main computer isn’t ready yet.
               *[other] The connection from this computer to { $main_computer }, your main computer, isn’t ready yet.
            }
        [unnamed] { $main_computer ->
                [missing] The connection from that computer to your main computer isn’t ready yet.
                [unnamed] The connection from that computer to your main computer isn’t ready yet.
               *[other] The connection from that computer to { $main_computer }, your main computer, isn’t ready yet.
            }
       *[other] { $main_computer ->
                [missing] The connection from { $computer } to your main computer isn’t ready yet.
                [unnamed] The connection from { $computer } to your main computer isn’t ready yet.
               *[other] The connection from { $computer } to { $main_computer }, your main computer, isn’t ready yet.
            }
    }
    .help = Check that your main computer is on and connected, then try again.
system_too_old = { $system ->
        [macos] { $needs ->
                [missing] The installed macOS is too old for { -cortexkit }.
               *[other] { $has ->
                        [missing] The installed macOS is too old. { -cortexkit } needs macOS { $needs }.
                       *[other] The installed macOS { $has } is too old. { -cortexkit } needs macOS { $needs }.
                    }
            }
       *[other] { $needs ->
                [missing] The installed Linux is too old for the app.
               *[other] { $has ->
                        [missing] The installed Linux is too old for the app. It needs { $needs }.
                       *[other] The installed Linux is too old for the app. It needs { $needs }, and the computer has { $has }.
                    }
            }
    }
    .help = Update the system, or use another computer.
took_too_long = Checking the app took too long, so it wasn’t opened.
    .help = Try again.
unfinished_app_protection = The app can’t connect, and your Fonsos’ commands can’t use saved keys.
    .help = Run the setup again. It turns on the protection that’s missing for this.
    .command = ck setup
unfinished_command_limits = Your Fonsos’ commands can use your SSH keys and change { -cortexkit }’s own files, even where they’re limited to certain things.
    .help = Run the setup again. It installs the protection that’s missing.
    .command = ck setup
# A computer that was added with a code stays unused until somebody presses the button “Continue” on it. This stands on that computer itself and, with its name, on another one.
unfinished_computer_added = { $computer ->
        [here] This computer is in your account now, but it isn’t used yet.
        [unnamed] That computer is in your account now, but it isn’t used yet.
       *[other] { $computer } is in your account now, but it isn’t used yet.
    }
    .help = Press “Continue” on the computer itself. Then it works together with your other computers.
unfinished_confirm_needs_password = { $computer ->
        [here] Your account on this computer has no password, so { -cortexkit } can’t check that it’s you.
        [unnamed] Your account on that computer has no password, so { -cortexkit } can’t check that it’s you.
       *[other] Your account on { $computer } has no password, so { -cortexkit } can’t check that it’s you.
    }
    .help = Give the account a password.
unfinished_confirm_needs_service = { $computer ->
        [here] “Verify it’s you” doesn’t work on this computer, because the part of Linux that asks for passwords is missing.
        [unnamed] “Verify it’s you” doesn’t work on that computer, because the part of Linux that asks for passwords is missing.
       *[other] “Verify it’s you” doesn’t work on { $computer }, because the part of Linux that asks for passwords is missing.
    }
    .help = Somebody with an administrator account on the computer can install it. The package is called “polkitd” on Ubuntu and Debian, and “polkit” on Fedora and Red Hat. The desktop needs its own window for passwords, too, such as “polkit-kde-agent-1”.
unfinished_confirm_not_set_up = { $computer ->
        [here] This computer isn’t set up yet for “Verify it’s you”.
        [unnamed] That computer isn’t set up yet for “Verify it’s you”.
       *[other] { $computer } isn’t set up yet for “Verify it’s you”.
    }
    .help = Run the setup again. It does what’s missing.
    .command = ck setup
unfinished_confirm_outdated = { $computer ->
        [here] “Verify it’s you” can be answered only at the screen of this computer, and not from anywhere else.
        [unnamed] “Verify it’s you” can be answered only at the screen of that computer, and not from anywhere else.
       *[other] “Verify it’s you” can be answered only at the screen of { $computer }, and not from anywhere else.
    }
    .help = Run the setup again if you want to answer it from another device, too.
    .command = ck setup
unfinished_powershell = { $computer ->
        [here] { -cortexkit } can’t keep your Fonsos’ commands within their limits on this computer.
        [unnamed] { -cortexkit } can’t keep your Fonsos’ commands within their limits on that computer.
       *[other] { -cortexkit } can’t keep your Fonsos’ commands within their limits on { $computer }.
    }
    .help = Run the setup again. It installs PowerShell 7, which is missing for this.
    .command = ck setup
unfinished_ranking_model = Searching by meaning works, but it can’t put the best results first yet.
    .help = Run the setup again. It downloads the model for this.
    .command = ck setup
unfinished_recovery_key_change = The change of your recovery key isn’t finished yet.
    .help = Check the recovery key before relying on it.
unfinished_recovery_key_conflict = Your computers have different recovery keys.
    .help = Check which recovery key each of them has.
unfinished_recovery_key_elsewhere = { $computer ->
        [here] This computer has no recovery key, but another of your computers has one.
        [unnamed] That computer has no recovery key, but another of your computers has one.
       *[other] { $computer } has no recovery key, but another of your computers has one.
    }
    .help = { $computer ->
        [here] Use the same recovery key on this computer, too.
        [unnamed] Use the same recovery key on that computer, too.
       *[other] Use the same recovery key on { $computer }, too.
    }
unfinished_recovery_key_missing = None of your computers has a recovery key. If the vault’s own key gets lost, nobody can open the vault.
    .help = Create a recovery key before you need it.
    .command = ck auth recovery-key create
unfinished_recovery_key_unheard = { $computer ->
        [here] This computer has no recovery key, and another of your computers hasn’t said yet whether it has one.
        [unnamed] That computer has no recovery key, and another of your computers hasn’t said yet whether it has one.
       *[other] { $computer } has no recovery key, and another of your computers hasn’t said yet whether it has one.
    }
    .help = Check your other computers before you create a new one.
unfinished_safety_level = No safety level is chosen yet, so only the settings of each part limit what your Fonsos can do.
    .help = Run the setup again to choose a safety level.
    .command = ck setup
unfinished_search_models = Search finds only the exact words, because the models for searching by meaning aren’t downloaded yet.
    .help = Run the setup again. It downloads the models.
    .command = ck setup
# The setup ended before this step. Settings protection makes changes to settings wait for the person’s approval.
unfinished_settings_protection = Settings protection isn’t on yet, so changes to the settings don’t wait for your approval.
    .help = Run the setup again. It turns this protection on.
    .command = ck setup
unfinished_setup_cut_off = The setup ended before it was finished, so parts of { -cortexkit } can be missing.
    .help = Run the setup again. It does what’s missing.
    .command = ck setup
unfinished_vault_closed = Your saved keys can’t be used, because the vault is closed. A missing password isn’t the reason.
    .help = { $computer ->
        [here] Check the vault’s status on this computer.
        [unnamed] Check the vault’s status on that computer.
       *[other] Check the vault’s status on { $computer }.
    }
    .command = ck auth status
unfinished_vault_locked = { $computer ->
        [here] Your saved keys can’t be used, because the vault has been locked since this computer started.
        [unnamed] Your saved keys can’t be used, because the vault has been locked since that computer started.
       *[other] Your saved keys can’t be used, because the vault has been locked since { $computer } started.
    }
    .help = Enter the password for the vault.
    .command = ck auth unlock
unfinished_vault_missing = Your Fonsos can’t sign in or use saved keys, because the vault isn’t set up yet.
    .help = Run the setup again. It sets up the vault.
    .command = ck setup
unfinished_vault_protection = Your Fonsos’ commands can’t use your saved keys.
    .help = Run the setup again. It turns on the protection that’s missing for this.
    .command = ck setup
# The app tried to check a part that is not installed on the computer it asked.
unknown_module = { $computer ->
        [here] { $module ->
                [missing] The app asked to check a part that isn’t on this computer.
               *[other] The app asked to check “{ $module }”, but it isn’t on this computer.
            }
        [unnamed] { $module ->
                [missing] The app asked to check a part that isn’t on that computer.
               *[other] The app asked to check “{ $module }”, but it isn’t on that computer.
            }
       *[other] { $module ->
                [missing] The app asked to check a part that isn’t on { $computer }.
               *[other] The app asked to check “{ $module }”, but it isn’t on { $computer }.
            }
    }
# The person wanted to stop an update, but it had just ended by itself. That’s nobody’s mistake. It may have worked or not, so don’t say that
# it was successful.
update_already_ended = This update has already ended.
    .help = Look at how it ended.
update_cleanup_blocked = { $parts ->
        [missing] The disk is almost full, but the saved data of an update can’t be deleted yet.
       *[other] The disk is almost full, but the saved data of an update can’t be deleted yet. Parts in the update: { $parts }.
    }
    .help = Free up some space elsewhere on the disk.
update_closed_low_space = { $parts ->
        [missing] { $at ->
                [missing] The disk was almost full, so the saved data of an update was deleted earlier than planned. That update can’t be undone any more.
               *[other] The disk was almost full, so the saved data of an update was deleted earlier than planned. That update can’t be undone any more. Update time: { $at }.
            }
       *[other] { $at ->
                [missing] The disk was almost full, so the saved data of an update was deleted earlier than planned. That update can’t be undone any more. Parts in the update: { $parts }.
               *[other] The disk was almost full, so the saved data of an update was deleted earlier than planned. That update can’t be undone any more. Parts in the update: { $parts }. Update time: { $at }.
            }
    }
update_did_not_start = It isn’t clear whether the update has started.
    .help = Look at the latest update before you try again.
update_failed = The update failed, and every part has its old version.
    .help = Try again later.
update_interrupted = { $parts ->
        [missing] { $step ->
                [missing] An update stopped before it was finished.
               *[other] { $total ->
                        [missing] An update stopped at step { $step }, before it was finished.
                       *[other] An update stopped at step { $step } of { $total }.
                    }
            }
       *[other] { $step ->
                [missing] An update stopped before it was finished. Parts in the update: { $parts }.
               *[other] { $total ->
                        [missing] An update stopped at step { $step }, before it was finished. Parts in the update: { $parts }.
                       *[other] An update stopped at step { $step } of { $total }. Parts in the update: { $parts }.
                    }
            }
    }
    .help = Start the update again to finish it.
    .command = ck upgrade
update_module_unhealthy = { $parts ->
        [missing] { $module ->
                [missing] A part of { -cortexkit } doesn’t work any more since an update.
               *[other] { $module } doesn’t work any more since an update.
            }
       *[other] { $module ->
                [missing] A part of { -cortexkit } doesn’t work any more since an update. Parts in the update: { $parts }.
               *[other] { $module } doesn’t work any more since an update. Parts in the update: { $parts }.
            }
    }
    .help = Restart it. If this continues, ask for help at cortexkit.io/support.
update_not_finished = { $updated ->
        [missing] { $not_updated ->
                [missing] The update didn’t finish.
               *[other] The update didn’t finish. Not updated yet: { $not_updated }.
            }
       *[other] { $not_updated ->
                [missing] The update didn’t finish. Already updated: { $updated }.
               *[other] The update didn’t finish. Already updated: { $updated }. Not updated yet: { $not_updated }.
            }
    }
    .help = Start the update again to finish it.
update_plan_not_possible = { -cortexkit } found no safe way to do this update.
    .help = Let { -cortexkit } check itself, then try again.
    .command = ck doctor
update_record_unreadable = The record of an update can’t be read.
    .help = Ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
update_recovered = The earlier update that had stopped is dealt with: it was finished or undone.
    .help = You can go on with the other updates.
update_recovery_failed = An earlier update stopped, and it could neither be finished nor undone.
    .help = Try again. If this continues, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
update_run_not_found = The details of this update aren’t there any more.
    .help = Look at the latest update instead.
update_running = { $parts ->
        [missing] An update is still running.
       *[other] An update is still running. Parts in the update: { $parts }.
    }
# The person wanted to stop an update. Up to some point that’s possible and leaves everything as it was, and the update is past that point. It
# goes on normally. Say it so that nobody thinks they were too slow, and nobody looks for another way to stop it.
update_stop_too_late = The update is so far along that it can’t be stopped any more.
    .help = Let it finish.
update_undo_interrupted = { $parts ->
        [missing] Undoing an update stopped before it was finished.
       *[other] Undoing an update stopped before it was finished. Parts in the update: { $parts }.
    }
    .help = Look at the update, or go on undoing it.
    .command = ck upgrade --undo
update_undo_running = { $parts ->
        [missing] An update is being undone right now.
       *[other] An update is being undone right now. Parts in the update: { $parts }.
    }
update_undo_unconfirmed = { $parts ->
        [missing] It isn’t clear whether an update is still being undone.
       *[other] It isn’t clear whether an update is still being undone. Parts in the update: { $parts }.
    }
    .help = Look at the update again before you start { -cortexkit }.
vault_did_not_restart = The { -credential-vault } was stopped and didn’t start again.
    .help = Start the { -cortexkit } service again. If that doesn’t help, let { -cortexkit } check itself.
    .command = ck stack start
vault_key_missing = { $computer ->
        [here] This computer can’t find a key that opens the vault.
        [unnamed] That computer can’t find a key that opens the vault.
       *[other] { $computer } can’t find a key that opens the vault.
    }
    .help = Check the password store of the computer, or open the vault on a device that has the key.
# Where the system itself keeps passwords, such as the keychain of macOS.
vault_key_store_unavailable = { $computer ->
        [here] The vault can’t get its key, because the password store of this computer is locked or isn’t responding.
        [unnamed] The vault can’t get its key, because the password store of that computer is locked or isn’t responding.
       *[other] The vault can’t get its key, because the password store of { $computer } is locked or isn’t responding.
    }
    .help = Unlock the password store so that the vault can read its key.
vault_locked = The vault can’t read your saved keys.
    .help = { $computer ->
        [here] Check the vault’s status on this computer.
        [unnamed] Check the vault’s status on that computer.
       *[other] Check the vault’s status on { $computer }.
    }
    .command = ck auth status
vault_password_needed = The vault can’t read your saved keys until it gets its password.
    .help = Enter the password for the vault.
    .command = ck auth unlock
vault_waits_for_password = The vault is waiting for its password.
    .help = Unlock the vault, then try again.
    .command = ck auth unlock
verify_cancelled = “Verify it’s you” was closed before an answer counted.
    .help = Try again if you still want to.
# No help on purpose: whoever answered knows what they did, and maybe it was somebody else at that computer.
verify_declined = “Verify it’s you” was answered with no.
verify_setup_needed = { $computer ->
        [here] This computer isn’t set up yet for “Verify it’s you”.
        [unnamed] That computer isn’t set up yet for “Verify it’s you”.
       *[other] { $computer } isn’t set up yet for “Verify it’s you”.
    }
    .help = Run the setup again. It does what’s missing.
    .command = ck setup
verify_unavailable = { $computer ->
        [here] “Verify it’s you” didn’t work on this computer.
        [unnamed] “Verify it’s you” didn’t work on that computer.
       *[other] “Verify it’s you” didn’t work on { $computer }.
    }
    .help = Try again, or do it on another paired device.

# The chosen computer no longer matches an entry in the account’s list of computers.
account_entry_changed = That computer could not be matched in your account.
    .help = Choose its account entry again.

# Reading the account’s list failed; this does not mean the list is empty.
account_list_unreadable = { -cortexkit } can’t read your account’s list of computers.
    .help = Try again.

# The selected backup is no longer available. This does not say why it became unavailable.
backup_changed = That backup is no longer available.
    .help = Choose a backup again.

# No backup was selected. Listing backups is a fixed command; choosing one needs its ID.
backup_needed = No backup was chosen.
    .help = List the backups, then choose one by its backup ID.
    .command = ck restore --list

# The chosen backup could not be made ready, or was not ready when the restore checked again.
backup_not_ready = This backup isn’t ready to restore.
    .help = Check your connection before continuing.

# The list or details couldn’t be read. The backup may still exist and be usable.
backup_unreadable = { -cortexkit } could not read the backup list or details.
    .help = Try again.

# This part keeps its data: it’s on a different disk and can’t be moved aside for undo.
data_on_other_disk = { $module } uses another disk. Its data stays as it is.

# A checklist title, not a warning: this is the lost computer’s last backup, not the new computer’s backup.
delete_last_backup = { $computer ->
        [unnamed] Delete the lost computer’s last backup when you no longer need it
       *[other] Delete the last backup of { $computer } when you no longer need it
    }

# The restore couldn’t check the destination folders, so it changed nothing.
destination_unreadable = { $computer ->
        [here] { -cortexkit } could not check this computer’s data folders. Nothing has changed.
        [unnamed] { -cortexkit } could not check that computer’s data folders. Nothing has changed.
       *[other] { -cortexkit } could not check the data folders on { $computer }. Nothing has changed.
    }
    .short = Data folders not checked. Nothing changed.

# Putting this restore away is blocked while it runs or while it still holds data that needs a decision.
dismiss_not_allowed = This restore can’t be put away now.

# A checklist title: an enabled search or speech feature is missing a local model.
download_models = Download the models for search and speech
    .help = The models are needed for the search or speech features you’ve turned on.

# The backup download made no progress for five minutes. Continuing needs the restore’s ID.
download_timed_out = The download didn’t go on for five minutes.
    .help = Check your connection, then continue the restore.

# Either the prepared backup data or its destination couldn’t be used. Don’t promise that nothing moved.
folder_unreadable = The data from the backup or the folder it should go into can’t be used.
    .short = Backup data or destination can’t be used

# The check of local data that would be deleted was incomplete. Nothing changed.
here_unreadable = { $computer ->
        [here] { -cortexkit } could not check what would be lost on this computer. Nothing has changed.
        [unnamed] { -cortexkit } could not check what would be lost on that computer. Nothing has changed.
       *[other] { -cortexkit } could not check what would be lost on { $computer }. Nothing has changed.
    }
    .short = Possible losses not checked. Nothing changed.

# Only one install, update, uninstall or restore can change the installation at a time.
installer_busy = An install, update, uninstall, or restore is already running.
    .help = Wait for it before continuing.

# The program stopped while putting one part’s data in place; how far it got isn’t known.
interrupted = The restore was interrupted while putting one part’s data in place.
    .short = Interrupted while putting data in place

# A checklist title: review the permissions on the computer that received the restored data.
look_at_permissions = { $computer ->
        [here] Look through the permissions on this computer
        [unnamed] Look through the permissions on that computer
       *[other] Look through the permissions on { $computer }
    }
    .help = Some of them have to be given again.

# The plan no longer matches what would be deleted on the destination computer, not in the backup.
loss_changed = { $computer ->
        [here] What would be deleted on this computer has changed since you saw the plan.
        [unnamed] What would be deleted on that computer has changed since you saw the plan.
       *[other] What would be deleted on { $computer } has changed since you saw the plan.
    }
    .short = The list of data to be deleted has changed
    .help = Make a new plan.

# This version doesn’t understand the request about which of the two computers to use.
machine_bad_args = This version doesn’t understand the request to choose which computer you go on with.
    .short = This version doesn’t understand the choice
    .help = Check for updates.

# This version can’t keep both computers. Until a choice is made, CortexKit doesn’t run on the copy.
machine_keep_both_not_yet = This version can’t keep both computers yet. Nothing in { -cortexkit } runs on the copied computer until you choose.
    .short = The copied computer is waiting for your choice
    .help = Choose which of the two computers you go on with.
    .command = ck machine

# The vault needs a recovery key or password, but couldn’t ask the person for it there.
machine_needs_person = The vault needs your recovery key or password, but couldn’t ask you for it.
    .short = The vault needs a recovery key or password
    .help = Open the vault from a terminal.
    .command = ck machine

# There is no pending choice on the computer the message is about.
machine_not_waiting = { $computer ->
        [here] This computer isn’t waiting for you to choose which computer you go on with.
        [unnamed] That computer isn’t waiting for you to choose which computer you go on with.
       *[other] { $computer } isn’t waiting for you to choose which computer you go on with.
    }
    .short = No choice is pending

# The running CortexKit service needs an update before it can ask which computer to use.
machine_service_too_old = The { -cortexkit } service is too old to ask which computer you go on with.
    .short = The service is too old to ask
    .help = Install the update.

# The service didn’t say whether CortexKit was copied to the computer; don’t say it was or wasn’t.
machine_service_unreadable = { $computer ->
        [here] The service didn’t say whether { -cortexkit } was copied to this computer.
        [unnamed] The service didn’t say whether { -cortexkit } was copied to that computer.
       *[other] The service didn’t say whether { -cortexkit } was copied to { $computer }.
    }
    .short = The service didn’t say if the computer was copied
    .help = Check that { -cortexkit } is running, then try again.
    .command = ck machine

# The computer’s state changed while the question about which computer to use was open.
machine_state_changed = { $computer ->
        [here] This computer’s state has changed since you were asked which computer to use.
        [unnamed] That computer’s state has changed since you were asked which computer to use.
       *[other] The state of { $computer } has changed since you were asked which computer to use.
    }
    .short = The computer’s state has changed
    .help = Open the question again.
    .command = ck machine

# Somebody wants to go back to a computer that another one replaced. It protects their data: nobody may read it as "not possible at all".
machine_use_again_not_yet = This version can’t use a computer again after another one took its place, because its Fonsos and their chats would be deleted. Nothing was changed.
    .help = Go on with the other computer, and check for updates.
# The vault’s saved keys can’t be opened on the computer the message is about.
machine_vault_closed = { $computer ->
        [here] The saved keys can’t be opened on this computer.
        [unnamed] The saved keys can’t be opened on that computer.
       *[other] The saved keys can’t be opened on { $computer }.
    }
    .help = Use the recovery key or the password to open the vault.
    .command = ck machine

# The vault couldn’t be opened from where the request came from; use the affected computer’s terminal.
machine_vault_not_opened = The saved keys couldn’t be opened from where you made the request.
    .short = The saved keys couldn’t be opened
    .help = { $computer ->
            [here] Open the vault from a terminal on this computer.
            [unnamed] Open the vault from a terminal on that computer.
           *[other] Open the vault from a terminal on { $computer }.
        }
    .command = ck machine

# This version of Credential Vault can’t check whether its saved keys open on the computer.
machine_vault_too_old = { $computer ->
        [here] { -credential-vault } is too old to say whether the saved keys can be opened on this computer.
        [unnamed] { -credential-vault } is too old to say whether the saved keys can be opened on that computer.
       *[other] { -credential-vault } is too old to say whether the saved keys can be opened on { $computer }.
    }
    .short = The vault is too old to check the saved keys
    .help = Install the update.

# The vault couldn’t tell whether the keys open; neither success nor failure is known.
machine_vault_unsure = { $computer ->
        [here] { -credential-vault } couldn’t tell whether the saved keys can be opened on this computer.
        [unnamed] { -credential-vault } couldn’t tell whether the saved keys can be opened on that computer.
       *[other] { -credential-vault } couldn’t tell whether the saved keys can be opened on { $computer }.
    }
    .short = Couldn’t check whether the saved keys open
    .help = Try again.
    .command = ck machine

# One part of CortexKit didn’t send a complete answer about its own restore.
module_restore_failed = A part of { -cortexkit } didn’t report the full result of its restore.
    .short = A part didn’t report its restore result

# A part couldn’t start with the data restored from the backup.
module_start_failed = A part of { -cortexkit } couldn’t start with the backup’s data.
    .short = A part couldn’t start with the backup’s data

# To approve a stopped restore again, the person needs a new plan showing what would be lost now.
new_plan_needed = { $computer ->
        [here] Nothing changed on this computer.
        [unnamed] Nothing changed on that computer.
       *[other] Nothing changed on { $computer }.
    }
    .help = Make a new restore plan to check what would be lost now.

# A checklist title: set a new way to open the vault if its own key is ever lost.
new_recovery_key = Create a new recovery key
    .help = You can use it to open the vault if the vault loses its own key.

# Connected Devices hasn’t read the list yet; this is not the same as an empty list.
no_device_list = { -connected-devices } hasn’t read your account’s list of computers yet.
    .short = The account’s list of computers isn’t ready
    .help = Check the internet connection.

# The restore needs more disk space than is available. The two sizes are supplied by the caller.
no_room = There isn’t enough room to bring this data back. Space available: { $free_bytes }. Space needed: { $needed_bytes }.
    .short = Not enough room for the restore
    .help = Free up space and try again.

# The destination computer hasn’t joined the person’s CortexKit account.
not_in_account = { $computer ->
        [here] This computer isn’t in your { -cortexkit } account yet.
        [unnamed] That computer isn’t in your { -cortexkit } account yet.
       *[other] { $computer } isn’t in your { -cortexkit } account yet.
    }
    .help = Join your account on that computer before restoring the backup.

# The person didn’t approve starting, continuing or undoing the restore. Nothing changed in this attempt.
operator_declined = The request wasn’t approved. Nothing has changed.

# The service couldn’t get the person’s confirmation; this is not a refusal by the person.
operator_presence_unavailable = { -cortexkit } couldn’t ask you to verify it’s you.

# The restore details couldn’t be printed, regardless of the state of the restore itself.
output_unavailable = { -cortexkit } could not print the restore details.

# A checklist title: pair the phone with the computer that received the restored data.
pair_phone = { $computer ->
        [here] Pair your phone with this computer
        [unnamed] Pair your phone with that computer
       *[other] Pair your phone with { $computer }
    }

# The plan couldn’t be made for this backup; this does not say the backup itself is bad.
plan_invalid = { -cortexkit } could not make a restore plan for this backup.
    .help = Check for an update.

# At least one installed program changed after the restore began. Undo needs the restore’s ID.
programs_changed = { $computer ->
        [here] The programs on this computer changed since this restore began.
        [unnamed] The programs on that computer changed since this restore began.
       *[other] The programs on { $computer } changed since this restore began.
    }
    .short = Programs changed during the restore
    .help = Undo the restore, then make a new plan.

# After a restore, while the account still lists the computer that the backup came from. It names no command, because the person may read it on a
# phone. An app can put its own button beside it.
remove_lost_computer = Remove the old computer from your account: in Alfonso on another computer or your phone, or at account.cortexkit.io.

# This version can’t remove the lost computer from the account as part of the restore.
remove_lost_unavailable = This version of { -cortexkit } can’t remove a lost computer from your account during a restore.
    .short = The restore can’t remove the lost computer
    .help = Remove the lost computer from your account first, then start again.

# No outcome came back. Don’t imply that the restore stopped, finished or will go on by itself.
restore_interrupted = It isn’t clear how far the restore got.
    .help = Check the restore’s status before trying again.

# A restore is already open, whether it’s being confirmed, underway or waiting to continue.
restore_open = A restore is already open.

# The record couldn’t be written or checked. Moving a data folder now could put data at risk.
restore_record_unreadable = Leave the data folders where they are. { -cortexkit } couldn’t check or record what changed.
    .short = Leave the data folders where they are.
    .help = Try continuing the restore without moving the folders.

# Another process is already carrying out this same restore.
restore_running = This restore is already running.

# Continuing is not possible from the restore’s current state.
resume_not_allowed = This restore can’t go on from where it is.
    .help = Check its status.

# There are too many local deletions to show in one question. The backup isn’t the thing being deleted.
review_too_long = { $computer ->
        [here] This restore would delete more data on this computer than one question can show.
        [unnamed] This restore would delete more data on that computer than one question can show.
       *[other] This restore would delete more data on { $computer } than one question can show.
    }
    .short = Too much data would be deleted to list
    .help = Move or delete some of that data first.

# The service couldn’t match the ID to a restore it knows about.
run_unknown = { -cortexkit } could not find that restore.
    .help = Check its restore ID.

# The service couldn’t be reached or didn’t confirm the request. Don’t say whether it went through.
service_unavailable = { -cortexkit } couldn’t confirm what happened to the restore request.
    .short = What happened to the request is unclear
    .help = Check the restore’s status before trying again.

# This version can’t apply the settings in a plan that was already confirmed.
settings_unavailable = This version of { -cortexkit } can’t apply the settings in that restore plan.
    .short = Settings in the plan can’t be applied
    .help = Make a new plan before continuing.

# CortexKit couldn’t work out how much space this restore would need. Nothing changed.
space_unknown = { -cortexkit } could not check how much room this backup needs. Nothing has changed.
    .short = Space needed unknown. Nothing changed.

# One part didn’t finish starting with the backup’s data. Don’t say that startup failed for good.
start_timed_out = This part didn’t finish starting with the backup’s data.
    .short = A part hasn’t finished starting

# A program from an earlier attempt is still changing this part’s data. Nothing else was changed.
still_writing = A program from an earlier attempt is still working on this part’s data. Nothing else was changed.
    .short = Still working on the data. Nothing else changed.
    .help = Try again when it has ended.

# The plan would delete more than 200 Fonsos on the destination computer, not Fonsos in the backup.
too_many_fonsos = { $computer ->
        [here] More than 200 Fonsos on this computer would be deleted, too many to show one by one.
        [unnamed] More than 200 Fonsos on that computer would be deleted, too many to show one by one.
       *[other] More than 200 Fonsos on { $computer } would be deleted, too many to show one by one.
    }
    .short = Too many Fonsos would be deleted to list
    .help = Move or delete them first.

# There’s nothing from this restore that can be undone now.
undo_not_allowed = There’s nothing to undo from this restore now.

# The restore needs an update to CortexKit or one of its parts before it can proceed.
# $parts: which ones, if they’re known.
update_first = { $parts ->
        [missing] { -cortexkit } needs an update before you can continue the restore.
        [one] { $parts } needs an update before you can continue the restore.
       *[other] These parts need an update before you can continue the restore: { $parts }.
    }
    .short = An update is needed to continue the restore
    .help = Update { -cortexkit } first.

# At least one installed part is too old to use the data in this backup.
update_required = This backup needs a newer version.
    .help = Update { -cortexkit } first.

# The backup is from an account other than the one the person is using for this restore.
wrong_account = The backup is from a different account.
    .help = Choose a backup from this account.

# The backup is sealed with the recovery key of the account. Nothing is wrong with the backup.
needs_recovery_key = The backup can’t be opened without the recovery key of your account.
    .short = The backup needs your recovery key
    .help = Enter the recovery key to continue the restore.

# The restore reads the backup through the person’s CortexKit account.
needs_sign_in = You need to be signed in to your { -cortexkit } account to restore a backup.
    .short = Sign in to restore the backup
    .help = Sign in, then continue the restore.

# The account’s backup or its list of computers couldn’t be checked just now. That doesn’t say that either is wrong.
plan_not_confirmed = { -cortexkit } couldn’t check the backup or the computers in your account just now.
    .short = Couldn’t check the backup or the computers
    .help = Check the internet connection, then try again.

# The missing key is one inside the account’s own recovery copy, not the recovery key that the person has.
recovery_incomplete = The recovery copy of your account is missing a key. Another recovery key doesn’t help.
    .short = The account’s recovery copy is missing a key

# The key that was typed doesn’t fit. The backup is all right.
recovery_key_wrong = That recovery key didn’t open your account’s backup.
    .help = Check the recovery key, then enter it again.

# A backup that was finished before the first recovery key can’t be opened with a later one, only a new backup can. Don’t say that the account
# has no key: maybe only its copy in the account is missing. Don’t advise replacing a key that is there.
recovery_not_set_up = This backup can’t be opened with a recovery key, because none was set up when it was made.
    .short = No recovery key was set up for this backup
    .help = If the old computer still works, set up a recovery key there and make a new backup. Then restore that one.

# The key isn’t wrong, and somebody who throws it away loses something else. So say that it’s valid, and that it has to be kept, in the short
# form, too. What it belongs to isn’t known.
recovery_other_key = This recovery key is valid, but it belongs to something else, not to your account’s backups.
    .short = Keep this recovery key: it belongs to something else
    .help = Be sure to keep this recovery key.

# The vault itself failed at the check. That says nothing about the key.
recovery_unavailable = The vault couldn’t check the recovery key.
    .help = Try again.

# No connection to the account. That says nothing about the key.
recovery_unreachable = Your { -cortexkit } account couldn’t be reached, so the recovery key wasn’t checked.
    .short = Couldn’t check the recovery key
    .help = Check the internet connection, then try again.

# There are two ways to open the backups of an account, and this account still has the older one, a recovery code. The recovery words are the
# newer one. Keep the two apart in every language.
recovery_uses_old_code = Your account’s backups still open with the older recovery code, not with the 24 recovery words.
    .short = The older recovery code is needed
    .help = Enter the older recovery code to continue the restore.

# Undoing would put the old data back, but the setting for the folder names another place now. $module: the part whose folder it is.
restore_data_moved = The setting for the data folder of { $module } has changed since the restore, so nothing was moved.
    .short = The setting for a data folder has changed
    .help = Change the setting for the folder back, then try again.

# A file or folder stands where the restore has to put one. It may be the person’s own. $path: where it is.
restore_name_taken = Something already exists where the restore has to put something: { $path }.
    .short = A name that the restore needs is taken
    .help = Look at what’s there. If you don’t need it, move it somewhere else, then try again.
