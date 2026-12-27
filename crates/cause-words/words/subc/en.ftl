# "Verify it's you" is the name of the question that a computer asks before something important: fingerprint, face or password. Each
# language has one form for it, the same as in the apps. Whoever reads this may hold a phone, and the question was on the computer.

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
