answered_elsewhere = The question was answered elsewhere or had already closed. Your answer didn’t count.
approval_key_unknown = This device can’t approve requests on that computer yet.
    .help = Answer on the computer itself or on another device that can approve there.
approval_key_waits = This device is waiting for permission to approve requests on that computer.
    .help = Answer the question about this device on the computer. Then try again.
approval_proof_invalid = The computer couldn’t verify your approval. Nothing was approved.
    .help = Answer on the computer itself or on another device that can approve there.
computer_needs_sign_in = Sign in to your account to start { -cortexkit } on this computer.
    .help = Sign in on this computer.
    .command = ck account login --pair

ask_approver_device = allow “{ $device }” ({ $kind ->
        [phone] phone
        [paired_computer] paired computer
       *[this_computer] this computer
    }, { $fingerprint }) to approve on this computer. If you did not expect this, don’t approve it
    .alone = Allow “{ $device }” ({ $kind ->
        [phone] phone
        [paired_computer] paired computer
       *[this_computer] this computer
    }, { $fingerprint }) to approve on this computer? If you did not expect this, don’t approve it.
ask_approver_key = allow “{ $device }” ({ $kind }, { $fingerprint }) to approve on this computer. If you did not expect this, don’t approve it
    .alone = Allow “{ $device }” ({ $kind }, { $fingerprint }) to approve on this computer? If you did not expect this, don’t approve it.
ask_reset_approvers = start a new list of approving devices because this computer has a new identity in your account
    .alone = This computer has a new identity in your account. Start its list of approving devices anew?

# "Verify it's you" is the name of the question that a computer asks before something important: fingerprint, face or password. Each
# language has one form for it, the same as in the apps. Whoever reads this may hold a phone, and the question was on the computer.

# A part was stopped, for example for an update. It had started other programs, and it isn’t clear whether they have ended. They might still
# be writing, so CortexKit left the part’s data as it was. Each language has to say that: it’s what the person worries about.
helpers_not_ended = { -cortexkit } couldn’t confirm that the programs that a part had started have ended. The part’s data wasn’t changed.
# The part can't take one more task for a short moment.
part_busy = { $module } is busy with something else right now.
    .help = Try again in a moment.
# What the part keeps is being copied back from a backup. The person has to be told that it isn't over soon. The part starts again
# without the person, but what was asked of it in the meantime was refused and has to be asked again.
part_coming_back = The data of { $module } is being brought back from a backup. This can take hours.
    .help = { $module } starts again afterwards. Try again then.
# Something that the part needs from another part is missing or too old.
part_needs_update = { $module } needs another part of { -cortexkit } that’s missing or too old.
    .help = Check for updates, and that everything is installed.
part_not_installed = { $computer ->
        [here] { $module } isn’t installed on this computer.
        [unnamed] { $module } isn’t installed on that computer.
       *[other] { $module } isn’t installed on { $computer }.
    }
    .help = Install it if you want to use it.
# Only that the part can’t work is known, not why. So there’s nothing to advise.
part_not_working = { $module } can’t work right now.
# The service keeps a record of the settings that the person has approved. It can't read that any more, so it starts no part.
part_settings_unreadable = { -cortexkit } can’t read your approved settings, so { $module } can’t start.
    .help = Approve the settings again, or let { -cortexkit } check itself.
    .command = ck doctor
part_starting = { $module } is still starting.
    .help = Try again in a moment.
part_stopped = { $module } isn’t running.
    .help = Start it again. If it stops again, let { -cortexkit } check itself.
    .command = ck doctor
part_switched_off = { $module } is switched off.
    .help = Switch it on if you want to use it.
# Settings are protected here, so a change of them waits for the person, and so does a new version of the program.
part_waits_for_settings = { $module } can’t start until a change to its settings or its program is approved.
    .help = Look at the changes that wait for your approval.
# An update that ended without a word about its result, for example because the computer was switched off.
update_cut_off = The last update ended without saying how it went.
    .help = Start the update again. It finishes what’s left, or undoes it.
# An earlier question is still open, or too many of them wait.
verify_another_open = { -cortexkit } is still waiting for an earlier “Verify it’s you”.
    .help = Answer or close that question, then try again.
# No help on purpose: the person knows what they did.
verify_declined = “Verify it’s you” was answered with no.
verify_failed = { -cortexkit } couldn’t check that it’s you.
    .help = Try again. If this continues, let { -cortexkit } check itself.
    .command = ck doctor
# Linux: a small file that an administrator installs once is missing.
verify_needs_setup = { $computer ->
        [here] This computer isn’t set up yet for “Verify it’s you”.
        [unnamed] That computer isn’t set up yet for “Verify it’s you”.
       *[other] { $computer } isn’t set up yet for “Verify it’s you”.
    }
    .help = Run the setup again. It does what’s missing.
    .command = ck setup
# The account here is the one with which the person signs in to the computer, not the CortexKit account.
verify_no_password = { $computer ->
        [here] Your account on this computer has no password, so { -cortexkit } can’t check that it’s you.
        [unnamed] Your account on that computer has no password, so { -cortexkit } can’t check that it’s you.
       *[other] Your account on { $computer } has no password, so { -cortexkit } can’t check that it’s you.
    }
    .help = Give the account a password, then try again.
verify_nobody_here = { $computer ->
        [here] Nobody is signed in at this computer, so “Verify it’s you” couldn’t be shown.
        [unnamed] Nobody is signed in at that computer, so “Verify it’s you” couldn’t be shown.
       *[other] Nobody is signed in at { $computer }, so “Verify it’s you” couldn’t be shown.
    }
    .help = Sign in at its screen, then try again.
# “root” is the name of the administrator's account and stays as it is. Nobody sits in front of it who could be asked.
verify_not_for_root = { $computer ->
        [here] { -cortexkit } runs with the account “root” on this computer, and “Verify it’s you” doesn’t work for that account.
        [unnamed] { -cortexkit } runs with the account “root” on that computer, and “Verify it’s you” doesn’t work for that account.
       *[other] { -cortexkit } runs with the account “root” on { $computer }, and “Verify it’s you” doesn’t work for that account.
    }
    .help = Install and use { -cortexkit } with your own account.
# Either the system of the computer has no such question, or it was asked for the administrator's account. "root" is the name of that
# account and stays as it is.
verify_not_possible = { $computer ->
        [here] “Verify it’s you” doesn’t work on this computer.
        [unnamed] “Verify it’s you” doesn’t work on that computer.
       *[other] “Verify it’s you” doesn’t work on { $computer }.
    }
# Somebody wanted to do it with a command.
verify_only_in_app = This can’t be confirmed from a terminal.
    .help = Do it in Alfonso.
verify_timed_out = Nobody answered “Verify it’s you” in time.
    .help = Try again and answer the question.
# After several answers with no, the next question has to wait for a few minutes. It must not read as a punishment.
verify_wait_a_moment = “Verify it’s you” was answered with no several times, so the next question has to wait.
    .help = Try again in { LEFT($until) }.
# The program that asked took the question back, or was closed.
verify_withdrawn = “Verify it’s you” was closed before an answer counted.
    .help = Try again if you still want to.
# Also when the password window was closed.
verify_wrong_password = The password wasn’t confirmed.
    .help = Try again with the password that you sign in to the computer with.

# The questions of the system's own window, "Verify it's you". Somebody reads them for two seconds, in the middle of something else, and allows it with
# a finger. So what will happen comes first, and who wants it comes last, in a sentence of its own.
# That is Alfonso, a program with its path, or a program that CortexKit can't identify, and this one is a warning. Anybody can give a program a path
# that sounds like Alfonso. So the path stands behind the word "program" and between quotation marks, and nothing of ours follows it.
# The first form follows "CortexKit is trying to" on macOS, which puts a full stop behind it. The other form has its question mark behind what will
# happen, and not behind who asked.

# Parts are installed. If there are more than three, the rest is only a number.
ask_add_parts = add { WORDS($parts, -cortexkit-part) } to { -cortexkit }. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Add { WORDS($parts, -cortexkit-part) } to { -cortexkit }? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The person has read the request in Alfonso and approves it here. The code has to be the one that the other computer shows, so the sentence
# says to compare the two. Without that, somebody else’s request could be approved.
ask_approve_review = approve the request from { $computer }. First check that { $computer } shows the same code: { $code }
    .alone = Approve the request from { $computer }? First check that { $computer } shows the same code: { $code }
# “from” is missing if today’s settings fit none of the four levels. The names of both levels stand there, and no word says whether the new one
# is better or worse. The warning is the short one if a language has no room for the long one.
ask_change_level = { $from ->
        [missing] set the safety level to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”
        [open] change the safety level from “Open” to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”
        [balanced] change the safety level from “Balanced” to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”
        [careful] change the safety level from “Careful” to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”
       *[locked] change the safety level from “Locked” to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”
    }. { $count ->
        [0] Nothing else changes
        [one] { $count } setting changes
       *[other] { $count } settings change
    }. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = { $from ->
        [missing] Set the safety level to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”?
        [open] Change the safety level from “Open” to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”?
        [balanced] Change the safety level from “Balanced” to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”?
        [careful] Change the safety level from “Careful” to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”?
       *[locked] Change the safety level from “Locked” to “{ $to ->
                [open] Open
                [balanced] Balanced
                [careful] Careful
               *[locked] Locked
            }”?
    } { $count ->
        [0] Nothing else changes
        [one] { $count } setting changes
       *[other] { $count } settings change
    }. { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The yes lasts for at most half an hour, and it’s for the program that asks. The time has to be there in every language, and not in a
# place where it sounds as if a part was stopped for 30 minutes.
ask_control_parts = allow up to 30 min: stop, start and replace parts of { -cortexkit } and apply changed settings. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: unknown program
       *[program] { $program ->
            [missing] Warning: unknown program
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Allow up to 30 min: stop, start and replace parts of { -cortexkit } and apply changed settings? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: unknown program.
       *[program] { $program ->
            [missing] Warning: unknown program.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The deletion starts some time after the yes and can be cancelled until then. That’s why it says “once the deletion starts”.
ask_delete_account = delete your { -cortexkit } account. Once the deletion starts, it can’t be undone
    .alone = Delete your { -cortexkit } account? Once the deletion starts, it can’t be undone.
# The settings of the level are written down as they are today, so that an update can’t change them.
ask_keep_level = keep the safety level as it is, also after updates. No setting changes now. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Keep the safety level as it is, also after updates? No setting changes now. { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# This only prepares the update. The new program is checked before it starts.
ask_prepare_update = prepare an update of the { -cortexkit } service. It’s checked before it starts. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Prepare an update of the { -cortexkit } service? It’s checked before it starts. { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The consequence has to stand here: without the protection, any program that the person runs can change the settings, and nobody is asked.
ask_protection_off = turn off Settings protection. Any program you run can then change { -cortexkit }’s settings. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: unknown program
       *[program] { $program ->
            [missing] Warning: unknown program
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Turn off Settings protection? Any program you run can then change { -cortexkit }’s settings. { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: unknown program.
       *[program] { $program ->
            [missing] Warning: unknown program.
           *[other] Requested by the program “{ $program }”.
        }
    }
# Afterwards a changed setting counts only when the person has approved it.
ask_protection_on = turn on Settings protection. A changed setting then waits for your approval. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Turn on Settings protection? A changed setting then waits for your approval. { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# A few names are kept for parts of CortexKit, so that no other program can call itself that. Only developers see this question.
ask_release_name = give up the name reserved for { $module }, so that another program can use it. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Give up the name reserved for { $module }, so that another program can use it? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The same as a restart, only that the part also reads its settings again.
ask_reload = restart { $module } so that it reads its settings again. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Restart { $module } so that it reads its settings again? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The parts are uninstalled. Their data folders and their own settings files stay, and adding a part again finds both.
ask_remove_parts = remove { WORDS($parts, -cortexkit-part) } from { -cortexkit }. The data stays on this computer. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Remove { WORDS($parts, -cortexkit-part) } from { -cortexkit }? The data stays on this computer. { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# Each part has a few lines in CortexKit’s settings, and these are put right. The part itself stays as it is.
ask_repair_parts = repair the entries for { WORDS($parts, -cortexkit-part) } in { -cortexkit }’s settings. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Repair the entries for { WORDS($parts, -cortexkit-part) } in { -cortexkit }’s settings? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The service has settings of its own, in one file. Whatever is in the file at the moment of the yes counts afterwards.
ask_rescan = apply what the { -cortexkit } service’s settings file says at the moment you confirm. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Apply what the { -cortexkit } service’s settings file says at the moment you confirm? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# Restart, start, stop, replace, add, remove and repair are seven different things here. Each needs a word of its own in every language.
ask_restart = restart { $module }. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Restart { $module }? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# Somebody had stopped this part.
ask_start = start { $module }, which was stopped. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Start { $module }, which was stopped? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# Nothing starts the part again by itself. So this isn’t a restart.
ask_stop = stop { $module }. It won’t run until somebody starts it. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Stop { $module }? It won’t run until somebody starts it. { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The new copy takes over while the old one still works, so nobody notices a pause. The list doesn’t say that it’s another version. In no language may it sound like
# a backup copy.
ask_swap = replace the running copy of { $module } with a new one, without a pause. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Replace the running copy of { $module } with a new one, without a pause? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The service takes over its new version while it runs.
ask_update_service = update the { -cortexkit } service without restarting it. { $who ->
        [alfonso] Requested by Alfonso
        [unknown] Warning: an unknown program wants this
       *[program] { $program ->
            [missing] Warning: an unknown program wants this
           *[other] Requested by the program “{ $program }”
        }
    }
    .alone = Update the { -cortexkit } service without restarting it? { $who ->
        [alfonso] Requested by Alfonso.
        [unknown] Warning: an unknown program wants this.
       *[program] { $program ->
            [missing] Warning: an unknown program wants this.
           *[other] Requested by the program “{ $program }”.
        }
    }
# The service starts a restore again by itself, for example after a restart. After three starts without one finished step it waits for the person.
continue_no_progress = The restore was started again three times and got no further.
    .help = Continue it, or undo it.
# During a restore: nobody may replace the data of a part that still runs.
module_not_stopped = A part of { -cortexkit } didn’t stop, so its data couldn’t be replaced yet.
    .help = Continue the restore to try again.
# The next two hold everything back until the person has decided. The command shows the choices and what each of them means.
# Somebody has put a copy of the whole disk, or of the folder with the data, on a second computer.
copied_computer = { $computer ->
        [here] { -cortexkit } on this computer was copied from another computer, so it doesn’t run here yet.
        [unnamed] { -cortexkit } on that computer was copied from another computer, so it doesn’t run there yet.
       *[other] { -cortexkit } on { $computer } was copied from another computer, so it doesn’t run there yet.
    }
    .help = Choose which of the two computers you go on with.
    .command = ck machine
# The person has said on another computer that it replaces this one, for example after moving to a new computer.
# The advice protects somebody’s data. It names no command: the one for going back can delete the Fonsos and chats.
replaced_computer = { $computer ->
        [here] Another computer took the place of this one, so { -cortexkit } doesn’t run here.
        [unnamed] Another computer took the place of that one, so { -cortexkit } doesn’t run there.
       *[other] Another computer took the place of { $computer }, so { -cortexkit } doesn’t run there.
    }
    .help = { $computer ->
            [here] Go on with the other computer. If you use this one again, its Fonsos and their chats can be deleted for good.
            [unnamed] Go on with the other computer. If you use the old one again, its Fonsos and their chats can be deleted for good.
           *[other] Go on with the other computer. If you use { $computer } again, its Fonsos and their chats can be deleted for good.
        }

# Stands behind the question `start_as_new_computer` of Connected Devices, in the same window. The two together, with a space between them, have
# room for 200 characters, and `service_questions.rs` checks that. Leave out neither what stops nor until when.
note_approvers_start_anew = Your devices can’t approve here until you allow them again.

# Stands behind the question `show_add_computer_code` of Connected Devices, in the same window, and the same limit of 200 characters holds for the
# two together. “It” is the computer that the question names. What it “asks for” are requests that somebody approves or declines, so it’s a warning:
# a stranger with the code could approve there.
note_approvers_place_adder = Whoever adds it with this code can then also approve what this computer asks for.
