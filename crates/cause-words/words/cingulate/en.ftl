# The app on the person's device is older than the approval or the permission that it wants to answer.
app_too_old = This needs a newer version of Alfonso.
    .help = Update Alfonso and try again.
# Approvals can't open or write its database. The reason comes as a second entry, from the shared list for databases. The permissions are kept by the other parts, so they stay.
approvals_unavailable = { $computer ->
        [here] Nothing can be approved at the moment. Your permissions stay as they are.
        [unnamed] Nothing can be approved on that computer at the moment. Your permissions stay as they are.
       *[other] Nothing can be approved on { $computer } at the moment. Your permissions stay as they are.
    }
# Other accounts of the same computer have the right to read the folder. $folder is a path.
database_open_to_others = { $folder ->
        [missing] Other people with an account on the computer can read the data of { -approvals }.
       *[other] Other people with an account on the computer can read the data of { -approvals } in { $folder }.
    }
    .help = Change the rights of the folder with this data so that only you can open it.
# The CortexKit service didn't say in time which parts are there, so the list of permissions can't be shown.
modules_unknown = { -approvals } couldn’t find out which parts of CortexKit are there.
    .help = Try again in a moment.
# No fault: it's said when somebody has the installation checked before Approvals has run for the first time.
never_started = { -approvals } hasn’t started yet, so there’s nothing to check.
# The person had to verify who they are, for example by fingerprint, and stopped it or it took too long.
not_verified = Nothing was changed, because verifying it’s you didn’t complete.
    .help = Try again.
# A permission has to be confirmed again, but it doesn't fit into the form in which it's signed.
permission_too_large = This permission can’t be confirmed. It’s too long, or it took the place of too many earlier ones.
    .help = Revoke it and allow it again, with less in it if you can.
# The person allowed something for other computers, but none of them could be reached before the permission's time was over.
permissions_expired = { $count ->
        [one] A permission for your other computers expired before it could be sent.
       *[other] { $count } permissions for your other computers expired before they could be sent.
    }
    .help = Make sure that those computers are online, and allow it again when you’re asked.
# The person took a permission back, but the part that keeps it hasn't confirmed that. Mostly it's switched off, but it can also run. $module is the name of that part.
removals_waiting = { $count ->
        [one] You revoked a permission more than six days ago, but { $module } hasn’t confirmed it. Until it does, it may still use that permission.
       *[other] You revoked { $count } permissions more than six days ago, but { $module } hasn’t confirmed it. Until it does, it may still use them.
    }
    .help = Start { $module }, or restart it if it’s running. If you uninstalled it, there’s nothing to do.
# The setting says whether everyday approvals need a tap or "Verify it's you". Without it, the careful way applies.
settings_unreadable = { -approvals } can’t read its settings. Until it can, everyday approvals ask you to verify it’s you, too.
    .help = Check the settings of { -approvals }.
# Several permissions were chosen to be confirmed together.
too_many_permissions = These are too many permissions to confirm at once.
    .help = Choose fewer.

# --- The approval cards that Approvals writes itself (since 0.89.0).

# Label. Label of a fact: what is to be done, such as "Reads files".
action = Action

# Button. Allows it until this worker has finished its task, not longer.
allow_changes_covered_for_worker = Allow changes to everything under “Covers” until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_changes_for_worker = Allow changes to { $file } until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_changes_in_for_worker = Allow changes in { $folder } until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_commands_in_for_worker = Allow commands in { $folder } until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_commands_like_for_worker = Allow commands like { $pattern } until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_every_command_for_worker = Allow every command until this worker ends

# Button. Allows this one request.
allow_once = Allow once

# Button. Allows it until this worker has finished its task, not longer.
allow_reading_covered_for_worker = Allow reading everything under “Covers” until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_reading_for_worker = Allow reading { $file } until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_reading_in_for_worker = Allow reading in { $folder } until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_this_command_for_worker = Allow this command until this worker ends

# Button. Allows it until the person takes it back.
always_allow_changes = Always allow changes to { $file }

# Button. Allows it until the person takes it back.
always_allow_changes_covered = Always allow changes to everything under “Covers”

# Button. Allows it until the person takes it back.
always_allow_changes_in = Always allow changes in { $folder }

# Button. Allows it until the person takes it back.
always_allow_commands_in = Always allow commands in { $folder }

# Button. Allows it until the person takes it back.
always_allow_commands_like = Always allow commands like { $pattern }

# Button. Allows it until the person takes it back.
always_allow_every_command = Always allow every command

# Button. Lets the programs shown on the card run outside the sandbox in this project, until the person takes it back.
always_allow_programs = Always allow these programs for this project

# Button. Allows it until the person takes it back.
always_allow_reading = Always allow reading { $file }

# Button. Allows it until the person takes it back.
always_allow_reading_covered = Always allow reading everything under “Covers”

# Button. Allows it until the person takes it back.
always_allow_reading_in = Always allow reading in { $folder }

# Button. Allows it until the person takes it back.
always_allow_this_command = Always allow this command

# Value. Beside the label Action.
changes_files = Changes files

# Label. Label of a fact: a command.
command = Command

# Sentence. A note under the command. AFT is the part of CortexKit that runs commands (Agent Foundational Toolkit).
command_not_read_in_full = AFT couldn’t read every part of this command, so it may use files that aren’t shown here.

# Label. Label of a fact: what the lasting answer allows. Some buttons name this label in quotation marks.
covers = Covers

# Button. Allows nothing.
do_not_allow = Don’t allow

# Button. The command does not run.
do_not_run = Don’t run

# Label. Label of a fact: a folder.
folder = Folder

# Value. Beside the label Covers: the folder with all files and folders in it.
folder_and_everything = { $folder } and everything in it

# Label. Label of a fact: what the Fonso that leads the worker wrote about the request.
fonso_note = Fonso’s note

# Title. Title of the card on which a Fonso asks to use a file or to run a command.
fonso_permission = Fonso permission

# Title. Title of the card about a folder that macOS keeps closed for a program.
macos_permission = macOS permission

# Label. Label of a fact: one or more files or folders.
paths = Paths

# Sentence. The question on the card about a folder that macOS keeps closed.
program_needs_folder = { $program } needs macOS permission to access { $folder }

# Value. Beside the label Action.
reads_files = Reads files

# Label. Label of a fact: why it is asked, or what helps.
reason = Reason

# Button. Runs this command once outside the sandbox.
run_once = Run once

# Title. Title of the card about one command that would run without the limits for commands.
run_one_command_outside_sandbox = Run one command outside the sandbox?

# Value. Beside the label Action.
runs_command = Runs a command

# Sentence. What it means when a command runs without the limits. level is the name of the limits that would count otherwise.
runs_outside_sandbox = { $level ->
    [credentials] Runs outside the credentials sandbox, with full access to your logins and files.
    [strict] Runs outside the strict sandbox, with full access to your logins and files.
   *[standard] Runs outside the standard sandbox, with full access to your logins and files.
}

# Title. Title of the same card when a quick session asks, a chat without a Fonso.
session_permission = Session permission

# Label. What the card outside the sandbox is about.
shell_command = Shell command

# Sentence. The question on the card: somebody wants to change this file or folder. With who = named, asker is its name.
wants_to_change = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to change { $path }
       *[other] { $asker } wants to change { $path }
    }
    [session] A quick session wants to change { $path }
   *[unnamed] A Fonso wants to change { $path }
}

# Sentence. The question when several files or folders in one folder are to be changed. count is 2 or more. With who = named, asker is its name.
wants_to_change_in = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to change { $count } files or folders in { $folder }
       *[other] { $asker } wants to change { $count } files or folders in { $folder }
    }
    [session] A quick session wants to change { $count } files or folders in { $folder }
   *[unnamed] A Fonso wants to change { $count } files or folders in { $folder }
}

# Sentence. The question when the files or folders are in different places. paths has all of them, count is how many. With who = named, asker is its name.
wants_to_change_these = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to change { $count } files or folders: { $paths }
       *[other] { $asker } wants to change { $count } files or folders: { $paths }
    }
    [session] A quick session wants to change { $count } files or folders: { $paths }
   *[unnamed] A Fonso wants to change { $count } files or folders: { $paths }
}

# Sentence. The question when the request names no file. With who = named, asker is its name.
wants_to_change_unknown = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to change a file, but didn’t say which one
       *[other] { $asker } wants to change a file, but didn’t say which one
    }
    [session] A quick session wants to change a file, but didn’t say which one
   *[unnamed] A Fonso wants to change a file, but didn’t say which one
}

# Sentence. The question on the card: somebody wants to read this file or folder. With who = named, asker is its name.
wants_to_read = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to read { $path }
       *[other] { $asker } wants to read { $path }
    }
    [session] A quick session wants to read { $path }
   *[unnamed] A Fonso wants to read { $path }
}

# Sentence. The question when several files or folders in one folder are to be read. count is 2 or more. With who = named, asker is its name.
wants_to_read_in = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to read { $count } files or folders in { $folder }
       *[other] { $asker } wants to read { $count } files or folders in { $folder }
    }
    [session] A quick session wants to read { $count } files or folders in { $folder }
   *[unnamed] A Fonso wants to read { $count } files or folders in { $folder }
}

# Sentence. The question when the files or folders are in different places. paths has all of them, count is how many. With who = named, asker is its name.
wants_to_read_these = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to read { $count } files or folders: { $paths }
       *[other] { $asker } wants to read { $count } files or folders: { $paths }
    }
    [session] A quick session wants to read { $count } files or folders: { $paths }
   *[unnamed] A Fonso wants to read { $count } files or folders: { $paths }
}

# Sentence. The question when the request names no file. With who = named, asker is its name.
wants_to_read_unknown = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to read a file, but didn’t say which one
       *[other] { $asker } wants to read a file, but didn’t say which one
    }
    [session] A quick session wants to read a file, but didn’t say which one
   *[unnamed] A Fonso wants to read a file, but didn’t say which one
}

# Sentence. The question about a command. command stands exactly as it would run. With who = named, asker is its name.
wants_to_run = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to run: { $command }
       *[other] { $asker } wants to run: { $command }
    }
    [session] A quick session wants to run: { $command }
   *[unnamed] A Fonso wants to run: { $command }
}

# Title. Title of the same card when a worker of a Fonso asks.
worker_permission = Worker permission
