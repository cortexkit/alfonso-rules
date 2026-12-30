# Linux prevents the installed bubblewrap program from working. Commands still run, with less protection.
bubblewrap_blocked = { $computer ->
        [here] Linux doesn’t let the program bubblewrap work here. Fonsos’ commands are less protected on this computer.
        [unnamed] Linux doesn’t let the program bubblewrap work on that computer. Fonsos’ commands are less protected there.
       *[other] Linux doesn’t let the program bubblewrap work on { $computer }. Fonsos’ commands are less protected there.
    }
    .short = Commands are less protected

# This is an installation option shown alongside the warning about missing bubblewrap. apt is the program that
# installs the package.
bubblewrap_install_apt = Fonsos’ commands need bubblewrap for stronger protection.
    .help = Install bubblewrap using apt.
    .command = sudo apt install bubblewrap

# This is an installation option shown alongside the warning about missing bubblewrap. dnf is the program that
# installs the package.
bubblewrap_install_dnf = Fonsos’ commands need bubblewrap for stronger protection.
    .help = Install bubblewrap using dnf.
    .command = sudo dnf install bubblewrap

# The program bubblewrap is missing and commands are less protected. Install bubblewrap.
bubblewrap_missing = { $computer ->
        [here] Fonsos’ commands are less protected on this computer. The program bubblewrap is missing.
        [unnamed] Fonsos’ commands are less protected on that computer. The program bubblewrap is missing.
       *[other] Fonsos’ commands are less protected on { $computer }. The program bubblewrap is missing.
    }
    .short = Commands are less protected
    .help = Install the package bubblewrap and let CortexKit check itself again.

# Commands still run with less protection. On Ubuntu, bubblewrap also needs an AppArmor profile, which sets rules for
# what it can do.
bubblewrap_needs_ubuntu_setup = { $computer ->
        [here] Fonsos’ commands are less protected on this computer. Ubuntu needs extra setup for bubblewrap.
        [unnamed] Fonsos’ commands are less protected on that computer. Ubuntu needs extra setup for bubblewrap.
       *[other] Fonsos’ commands are less protected on { $computer }. Ubuntu needs extra setup for bubblewrap.
    }
    .short = Commands are less protected
    .help = Install bubblewrap and load Ubuntu’s profile for it.
    .command = sudo sh -c "apt install bubblewrap apparmor-profiles && cd /etc/apparmor.d && cp /usr/share/apparmor/extra-profiles/bwrap-userns-restrict . && apparmor_parser -r bwrap-userns-restrict"

# Commands still run with less protection. A later release of this Linux distribution should include newer bubblewrap.
bubblewrap_needs_update = { $computer ->
        [here] Fonsos’ commands are less protected on this computer. The program bubblewrap here is too old.
        [unnamed] Fonsos’ commands are less protected on that computer. The program bubblewrap there is too old.
       *[other] Fonsos’ commands are less protected on { $computer }. The program bubblewrap there is too old.
    }
    .short = Commands are less protected
    .help = { $computer ->
        [here] A later main version of this Linux system should bring a newer one. Until then, you can use CortexKit as it is.
        [unnamed] A later main version of the Linux system on that computer should bring a newer one. Until then, you can use CortexKit as it is.
       *[other] A later main version of the Linux system on { $computer } should bring a newer one. Until then, you can use CortexKit as it is.
    }

# A call graph shows which functions call one another. Only those lookups may be incomplete; files and commands work.
call_graph_late = { -agent-foundational-toolkit } hasn’t got its call graph ready for over an hour. Files and commands work; lookups of which functions call one another may be incomplete.
    .short = Function lookups may be incomplete

# Approvals now owns the setting that asks a person to verify their identity. approvals.card_check is the old setting
# name.
card_check_moved = The check that it’s you before an approval is a setting of { -approvals } now. { -agent-foundational-toolkit } no longer reads approvals.card_check.
    .short = Identity check setting moved to { -approvals }

# The undo history is in use, so it can’t be copied yet.
chat_busy = This chat’s undo history is in use at the moment.
    .help = Try again in a minute.

# The toolkit could not find a live command to stop. It did not issue a stop request and does not know whether the
# command is running.
command_lookup_unconfirmed = { -agent-foundational-toolkit } can’t tell whether this command still runs, so it didn’t stop anything.
    .short = Command state couldn’t be confirmed
    .help = Look at the command’s state.

# Agent Foundational Toolkit is checking for a missed command message. No action is needed.
command_message_check = { -agent-foundational-toolkit } is checking whether it missed a message about a running command. There’s nothing to do.
    .short = Checking for a missed command message

# A message about the command may be missing, not the command’s output. The command itself is unaffected.
command_message_missed = { -agent-foundational-toolkit } may have missed a message about a command. The command isn’t affected; check its output directly.
    .short = A command message may be missing

# There is no entry for the command in the list on the computer that should have its record.
command_record_gone = { $computer ->
        [here] This command is not listed here.
        [unnamed] This command is not listed on that computer.
       *[other] This command is not listed on { $computer }.
    }
    .help = Refresh the list of commands.

# The delay is in delivering the results of background commands, not in running them. The toolkit keeps trying to
# deliver them.
command_results_delayed = { -agent-foundational-toolkit } can’t deliver some results of background commands at the moment. Files and commands work. It goes on trying by itself.
    .short = Some command results are delayed

# A stop was attempted, but the result is unknown. The command may already have stopped.
command_stop_unconfirmed = { -agent-foundational-toolkit } couldn’t confirm that the command stopped.
    .help = Check the command’s state before trying again.

# Agent Foundational Toolkit cannot use its data folder. Check that the disk is available and writable.
data_folder_unusable = { -agent-foundational-toolkit } can’t start because it can’t use its data folder.
    .help = Check that the disk is there and not write-protected.

# This file tells the toolkit which format its stored data uses. The path may be absent.
data_format_file_unreadable = { $path ->
        [missing] { -agent-foundational-toolkit } can’t read its data format file, so it can’t start.
       *[other] { -agent-foundational-toolkit } can’t read its data format file { $path }, so it can’t start.
    }
    .short = Can’t start: data format file unreadable
    .help = Send us a report, so that we can look at it.
    .command = ck doctor --issue

# Some data needs a newer Agent Foundational Toolkit. Install the newest release.
data_format_needs_update = The stored data needs a newer version of { -agent-foundational-toolkit }.
    .help = Update { -agent-foundational-toolkit }.

# Nothing works while the database is damaged. The check is the same as in `tools_not_ready`.
database_damaged = { -agent-foundational-toolkit } can’t edit files or run commands, because its database is damaged.
    .short = Can’t edit files or run commands
    .help = Let CortexKit check itself. It says what to do.
    .command = ck doctor

# Only a part is damaged. “May” and “some”: other edits and commands still work.
database_part_damaged = Part of the database of { -agent-foundational-toolkit } is damaged, so some edits or commands may be refused.
    .short = Some edits or commands may be refused
    .help = Let CortexKit check itself. It says what to do.
    .command = ck doctor

# The value is space available on the disk that holds the toolkit’s data.
disk_almost_full = Only { $free } is free on the disk that holds the data of { -agent-foundational-toolkit }.
    .help = Free some space.

# Could not check free disk space.
disk_check_unavailable = { -agent-foundational-toolkit } couldn’t check how much space is free on its disk.

# The first health check is not ready yet. Look again in a few minutes.
first_check_pending = { -agent-foundational-toolkit } works, but its first health check isn’t ready.
    .help = Look again in a few minutes.

# Agent Foundational Toolkit cannot start until its settings are approved.
first_settings_wait_for_approval = { -agent-foundational-toolkit } waits for you: review and approve its settings in CortexKit, then its tools start.
    .short = Approve settings to start the tools

# Service Connections cannot confirm your GitHub bot. Agents cannot write as that bot yet.
github_bot_unconfirmed = Fonsos can’t write on GitHub as your bot at the moment, because { -service-connections } can’t confirm the bot. Other features of { -agent-foundational-toolkit } are unaffected.
    .short = Fonsos can’t write as your GitHub bot

# The person chose a sandbox level that Linux cannot enforce. A Fonso cannot run commands at that level. Landlock is a
# Linux feature that limits what commands can access.
head_landlock_unavailable = Your Fonsos can’t run commands themselves at the sandbox level that was chosen. The sandbox needs Linux 5.13 or newer with Landlock switched on.
    .short = Fonsos can’t run commands at this level

# No level was chosen, so a Fonso’s commands run without a sandbox if Linux cannot enforce the usual one. This is a
# warning, not a refusal to run.
head_sandbox_needs_landlock = Your Fonsos’ own commands run without a sandbox, because Landlock isn’t available. The sandbox needs Linux 5.13 or newer with Landlock switched on.
    .short = Fonsos’ commands run without a sandbox

# An index is information prepared in advance to make searches faster. This one was made by a newer version.
index_from_newer_version = An index was made by a newer version of { -agent-foundational-toolkit }.
    .help = Update { -agent-foundational-toolkit }.

# The count is the number of projects affected. A search index helps find things faster; files and commands are
# unaffected.
index_update_failed = { $projects ->
        [0] { -agent-foundational-toolkit } couldn’t update some project indexes. Files and commands work; searches there may be slower or miss the newest changes.
        [1] { -agent-foundational-toolkit } couldn’t update its index for a project. Files and commands work; searches there may be slower or miss the newest changes.
       *[other] { -agent-foundational-toolkit } couldn’t update its indexes for { $projects } projects. Files and commands work; searches there may be slower or miss the newest changes.
    }
    .short = Some project searches may miss changes

# The toolkit is making lists that speed up project searches. Its tools are already usable.
indexes_preparing = { -agent-foundational-toolkit } is preparing indexes for your projects. You can keep using its tools meanwhile.

# Workers, not Fonsos, are blocked from running commands. Landlock is the Linux feature that limits what commands can
# access.
landlock_unavailable = { $computer ->
        [here] Workers can’t run commands on this computer. The sandbox of { -agent-foundational-toolkit } needs Linux 5.13 or newer with Landlock switched on.
        [unnamed] Workers can’t run commands on that computer. The sandbox of { -agent-foundational-toolkit } needs Linux 5.13 or newer with Landlock switched on.
       *[other] Workers can’t run commands on { $computer }. The sandbox of { -agent-foundational-toolkit } needs Linux 5.13 or newer with Landlock switched on.
    }
    .short = Workers can’t run commands

# The missing part is the Local AI Engine. Searching for the exact text still works.
meaning_engine_missing = Search by meaning is off because { $module } isn’t installed. Text search works.
    .help = Install { $module }.

# This computer’s graphics cannot run search by meaning. Text search still works.
meaning_graphics_unsupported = { $computer ->
        [here] Search by meaning is off because this computer’s graphics can’t run it. Text search works.
        [unnamed] Search by meaning is off because that computer’s graphics can’t run it. Text search works.
       *[other] Search by meaning is off because the graphics on { $computer } can’t run it. Text search works.
    }
    .short = Only text search is available

# Search by meaning has not been ready for over an hour. Searches can be slower or find less.
meaning_index_late = { -agent-foundational-toolkit } hasn’t got search by meaning ready for over an hour. Files and commands work; searches may be slower or find less.
    .short = Search by meaning isn’t ready

# The missing model is for search by meaning. The download value is its size.
meaning_model_missing = Search by meaning is off because { $model } isn’t installed. Text search works.
    .help = Download the model ({ $download }).

# The person’s access rules deny reading this file. The file name may be absent.
page_file_closed = { $file ->
        [missing] { -agent-foundational-toolkit } can’t open the page file, because your access rules don’t allow it.
       *[other] { -agent-foundational-toolkit } can’t open { $file }, because your access rules don’t allow it.
    }
    .short = Access rules block opening the page file

# The selected file was not found. Its name may be absent.
page_file_missing = { $file ->
        [missing] The page file wasn’t found.
       *[other] The page file { $file } wasn’t found.
    }
    .help = Check that the selected file exists.

# The toolkit could not determine the reason for the read failure. The file name may be absent.
page_file_unconfirmed = { $file ->
        [missing] { -agent-foundational-toolkit } couldn’t find out why it couldn’t read the page file.
       *[other] { -agent-foundational-toolkit } couldn’t find out why it couldn’t read { $file }.
    }
    .short = Why the page file can’t be read is unknown
    .help = Check that the file is available.

# The page file exceeds the read limit. Choose a smaller page.
page_too_big = The page is larger than { $limit }, so it can’t be shown.

# This saved permission is no longer listed. Refresh the list of permissions.
permission_gone = This saved permission is no longer listed.
    .help = Refresh the list of permissions.

# This Agent Foundational Toolkit plugin can no longer edit files or run commands. Update the plugin.
plugin_needs_update = The plugin { $plugin } is older than the installed { -agent-foundational-toolkit }. It can no longer edit files or run commands.
    .short = Update { $plugin } to edit files or run commands
    .help = Update the plugin.
    .command = npx @cortexkit/aft@latest doctor --fix

# Commands can start programs outside their limits, which exposes saved keys and passwords and CortexKit’s own files.
sandbox_sockets_open = A command can reach your saved keys and passwords, and CortexKit’s own files, because it can start programs outside its limits.
    .short = Commands can reach saved keys and passwords

# Only access to other programs is restricted here. Commands can still change most of the person’s files and read
# CortexKit’s own files.
sandbox_sockets_restricted = Commands can still change most of your files and read CortexKit’s own files. Docker, your SSH agent and other programs outside the project don’t work in them.
    .short = Commands still have broad file access

# A saved folder now points elsewhere, so its index is no longer updated.
saved_folder_moved = { -agent-foundational-toolkit } no longer keeps the index of a saved folder up to date, because the folder leads somewhere else now. Other folders can still be indexed.
    .short = A moved folder’s index isn’t kept up to date

# Fonsos cannot use saved keys. This Linux system does not support the protection that keeps programs from reading
# each other’s memory.
saved_keys_memory_unsupported = { $computer ->
        [here] Fonsos can’t use saved keys on this computer, because this Linux system can’t keep programs from reading each other’s memory.
        [unnamed] Fonsos can’t use saved keys on that computer, because its Linux system can’t keep programs from reading each other’s memory.
       *[other] Fonsos can’t use saved keys on { $computer }, because its Linux system can’t keep programs from reading each other’s memory.
    }
    .short = Saved keys blocked: protection unavailable

# Fonsos cannot use saved keys. The protection that keeps programs from reading each other’s memory is supported but
# not on.
saved_keys_need_memory_protection = { $computer ->
        [here] Fonsos can’t use saved keys on this computer, because Linux lets programs read each other’s memory here.
        [unnamed] Fonsos can’t use saved keys on that computer, because Linux lets programs read each other’s memory there.
       *[other] Fonsos can’t use saved keys on { $computer }, because Linux lets programs read each other’s memory there.
    }
    .short = Saved keys blocked: protection is off
    .help = Switch that off with this command.
    .command = ck setup operator-prompt

# The disk is full; search can miss the newest changes until space is freed.
search_paused_disk_full = The disk is full. { -agent-foundational-toolkit } works, but its search may miss the newest changes until there’s space again.
    .short = Disk full; search may miss recent changes

# Setup between Agent Foundational Toolkit and CortexKit has not finished. Agent Foundational Toolkit keeps trying.
service_setup_unfinished = { -agent-foundational-toolkit } can’t start its tools because setup with the CortexKit service hasn’t finished. It goes on trying by itself.
    .short = Tools can’t start until setup finishes

# Some parts of Agent Foundational Toolkit need a newer CortexKit. Update CortexKit.
service_too_old = Some parts of { -agent-foundational-toolkit } need a newer CortexKit. Files, search and commands work.
    .short = Some tools need a newer CortexKit
    .help = Update CortexKit.

# Agent Foundational Toolkit and CortexKit do not agree about the settings. Check the settings and update CortexKit.
settings_disagree = { -agent-foundational-toolkit } can’t start because it and CortexKit don’t agree about its settings.
    .short = Can’t start: settings don’t agree
    .help = Check its settings, then update CortexKit.

# The settings file could not be read. Its path may be absent.
settings_file_could_not_read = { $path ->
        [missing] { -agent-foundational-toolkit } couldn’t read its settings file.
       *[other] { -agent-foundational-toolkit } couldn’t read its settings file { $path }.
    }
    .help = Check that the file is available and readable.

# UTF-8 is the required text format, not a setting name. The path may be absent.
settings_file_not_utf8 = { $path ->
        [missing] The settings file is not written in UTF-8.
       *[other] The settings file { $path } is not written in UTF-8.
    }
    .help = Save the file as UTF-8.

# The settings file is over the read limit. Its path may be absent.
settings_file_too_large = { $path ->
        [missing] The settings file is too large to read.
       *[other] The settings file { $path } is too large to read.
    }
    .help = Reduce the size of the file.

# Agent Foundational Toolkit cannot use the settings file and is using standard settings. Check the file.
settings_file_unusable = { -agent-foundational-toolkit } can’t use its settings file, so it works with the standard settings and may apply stricter limits.
    .short = Using standard settings
    .help = Check which settings couldn’t be read.

# The file uses a text format for settings that accepts comments. The file path and the line number may each be
# absent.
settings_invalid_jsonc = { $path ->
        [missing] The settings file of { -agent-foundational-toolkit } has a typing mistake.
       *[other] The settings file { $path } has a typing mistake.
    }
    .help = { $line ->
        [missing] Look for a missing comma, quote or bracket.
       *[other] Look near line { $line } for a missing comma, quote or bracket.
    }

# The old names appear separately in the app.
settings_retired_keys = The settings file of { -agent-foundational-toolkit } uses old setting names.
    .help = Let CortexKit rename them.
    .command = ck doctor --fix

# Setting names appear separately in the app. The toolkit skips only the settings it cannot use.
settings_skipped = { -agent-foundational-toolkit } leaves out some settings in its file because it can’t use them. The rest works.
    .short = Some settings were skipped
    .help = Check the skipped settings.

# New settings are waiting for approval. Agent Foundational Toolkit still uses the approved settings.
settings_wait_for_approval = New settings for { -agent-foundational-toolkit } wait for your approval. Until then it works with the ones you approved last.
    .short = New settings await approval

# Agent Foundational Toolkit is starting and its tools are not ready.
starting = { -agent-foundational-toolkit } is starting. Its tools aren’t ready yet.

# The way you reached the command list allows reading it but not stopping commands. It does not say that the computer
# cannot stop commands.
stop_not_allowed_here = { $computer ->
        [here] From here you can see commands, but not stop them.
        [unnamed] You can see commands on that computer this way, but not stop them.
       *[other] You can see commands on { $computer } this way, but not stop them.
    }

# The toolkit prepares a list that makes text searches faster; that list is late. Files and commands still work.
text_index_late = { -agent-foundational-toolkit } hasn’t got its text index ready for over an hour. Files and commands work; searches may be slower or find less.
    .short = Text searches may be incomplete

# Agent Foundational Toolkit is too busy to check itself. Look again in a few minutes.
too_busy_to_check = { -agent-foundational-toolkit } works, but is too busy to check itself.
    .help = Look again in a few minutes.

# Restarting the toolkit may bring its tools back without restarting the rest of CortexKit.
tools_not_ready = { -agent-foundational-toolkit } couldn’t get its tools ready.
    .help = Restart { -agent-foundational-toolkit }. If that doesn’t help, let CortexKit check itself.
    .command = ck doctor

# The target session already has history. Choose a session without undo history.
undo_history_exists = The chat that should get the undo history already has one of its own.

# The undo history cannot be copied across Fonso boundaries.
undo_history_of_another_fonso = Undo history can’t be copied from one Fonso to another.

# The result of the copy is unknown. Check the destination chat before trying again.
undo_history_unconfirmed = { -agent-foundational-toolkit } couldn’t confirm that the undo history was copied.
    .help = Look in the new chat whether undo works before you try again.

# Agent Foundational Toolkit could not verify its Windows sandbox launcher. Install a matching release.
windows_sandbox_launcher_invalid = { -agent-foundational-toolkit } couldn’t verify the Windows sandbox launcher { $program }.
    .help = Install { -agent-foundational-toolkit } again.

# The Windows sandbox launcher is missing. Install Agent Foundational Toolkit from a release package.
windows_sandbox_launcher_missing = The Windows sandbox launcher { $program } is missing.
    .help = Install { -agent-foundational-toolkit } again.

# The sandbox needs one of these two programs to run commands. The terminal command installs PowerShell 7.
windows_sandbox_needs_shell = The Windows sandbox needs PowerShell 7 or Git Bash.
    .help = Install PowerShell 7 with this command, or install Git Bash.
    .command = winget install --id Microsoft.PowerShell --source winget

# The Windows sandbox needs a newer Windows 11 build. Run Windows Update and restart.
windows_sandbox_needs_update = The sandbox needs Windows 11 with its newest updates.
    .help = Run Windows Update and restart the computer.

# The English here is letter for letter what the cards show, because a card is only shown in another language if its English fits. The
# translations already say more plainly what is meant, for example what somebody can do with a shell.

# Answer allowing use of a local credential for one hour.
local_secret_allow_hour = Allow for an hour

# Answer allowing use of a local credential for the stated number of hours.
local_secret_allow_hours = Allow for { $hours } hour

# Answer allowing use of a local credential once.
local_secret_allow_once = Allow once

# Answer allowing use of a local credential for the current session.
local_secret_allow_session = Allow until this chat ends

# Label for the command that needs local credentials.
local_secret_command = Command

# Answer declining use of a local credential.
local_secret_decline = Decline

# Label for the Fonso's description of what sudo will do.
local_secret_expects = What the Fonso expects to happen

# Label for the folder where the command runs.
local_secret_folder = Folder

# Question asking to use saved credentials to fetch from a git repository.
local_secret_git_fetch_prompt = Let Git download from { $repository } with your saved sign-in?

# Title asking to allow a git fetch.
local_secret_git_fetch_title = Allow downloading with Git?

# Label for the fact explaining how saved git sign-in is used.
local_secret_git_how = How it works

# Question asking to use saved credentials to push to a git repository.
local_secret_git_push_prompt = Let Git upload changes to { $repository } with your saved sign-in?

# Title asking to allow a git push.
local_secret_git_push_title = Allow uploading changes with Git?

# Fact explaining which host receives the saved git sign-in and that git never sees the token.
local_secret_git_token = Git itself never sees your sign-in. The Agent Foundational Toolkit adds it only to requests to { $host }.

# Label for the Fonso's own explanation of the command.
local_secret_purpose = The Fonso says

# Answer sending the typed password or passphrase for this command.
local_secret_send = Send

# Label for the fact explaining the access an ssh login gives.
local_secret_ssh_allows = What a yes allows

# Label of the passphrase input for a key file.
local_secret_ssh_passphrase = Password of the SSH key { $file }

# Explains custody of the passphrase and the shell access that an ssh login gives.
local_secret_ssh_passphrase_prompt = The Agent Foundational Toolkit gets the password and unlocks the SSH key with it. Neither the Fonso nor the SSH program ever sees it. After logging in, the Fonso can run any command on { $host } as { $user }.

# Title asking for the passphrase to a key used for an ssh login.
local_secret_ssh_passphrase_title = Type the password of the SSH key { $file } to log in to { $user }@{ $host }?

# Question asking to use an ssh key to log in as the named user at the named host.
local_secret_ssh_prompt = Log in to { $user }@{ $host } with your SSH key?

# Fact explaining that ssh gives the Fonso a shell on a host as a user.
local_secret_ssh_shell = After logging in, the Fonso can run any command on { $host } as { $user }.

# Title asking to allow an ssh login.
local_secret_ssh_title = Allow logging in with SSH?

# Label of the password input for a sudo user on a computer.
local_secret_sudo_password = Password for { $user } on { $computer }

# Warning shown when asking for a sudo password.
local_secret_sudo_prompt = Runs as the administrator and outside the sandbox, with full access to the whole computer. The password is used for this command only, and the Fonso never sees it.

# Title asking for a one-use sudo password on a computer.
local_secret_sudo_title = Type the password to run a command as the administrator on { $computer }?

# Label introducing the Fonso's claim about whether sudo can be undone.
local_secret_undoable = Can it be undone, according to the Fonso?

# The Fonso says the command cannot be undone.
local_secret_undoable_no = No

# The Fonso does not know whether the command can be undone.
local_secret_undoable_unknown = The Fonso doesn’t know

# The Fonso says the command can be undone.
local_secret_undoable_yes = Yes

# Reason for permission to run a shell command.
sandbox_escape_agent_writable = You’re asked each time, because a Fonso could change a program that this command may start.

permission_bash = This command needs your permission.

# Instructions for allowing a program to read a folder in macOS System Settings.
permission_macos_steps = In System Settings → Privacy & Security → Files and Folders, allow { $program } to access this folder. Then try again.

# Reason for permission to read one file.
permission_read_file = Covers reading this file only.

# Reason for permission to read a folder tree.
permission_read_tree = Covers reading everything in this folder and the folders in it. Places that are always closed, such as saved logins, stay closed.

# Reason for a Fonso on another computer to read a folder.
permission_remote_read = { $agent } on { $computer } wants to read files in { $folder }.

# Reason for a Fonso on another computer to read and edit a folder.
permission_remote_write = { $agent } on { $computer } wants to read and edit files in { $folder }.

# Reason for permission to read and change one file.
permission_write_file = Covers reading and changing this file only.

# Reason for permission to read and change a folder tree.
permission_write_tree = Covers reading and changing everything in this folder and the folders in it. Places that are always closed, such as saved logins, stay closed.

# Line below the project name of a program grant on the Permissions page.
permission_row_programs = Can run outside the sandbox: { $programs }

# Line below the project name of a program grant that also covers checkouts on the Permissions page.
permission_row_programs_with_checkouts = Can run outside the sandbox: { $programs }. Also in these checkouts: { $checkouts }

# Line below the path of a read-only file grant on the Permissions page.
permission_row_read_file = read the file { $file }

# Line below the path of a read-only folder grant on the Permissions page.
permission_row_read_tree = read files in { $folder }

# Line below the path of a remote read-only folder grant on the Permissions page; names the Fonso and its computer.
permission_row_remote_read = { $agent } on { $computer }, read only

# Line below the path of a remote read-and-write folder grant on the Permissions page; names the Fonso and its computer.
permission_row_remote_write = { $agent } on { $computer }, read and change

# Line below the path of a read-and-write file grant on the Permissions page.
permission_row_write_file = read and change the file { $file }

# Line below the path of a read-and-write folder grant on the Permissions page.
permission_row_write_tree = read and change files in { $folder }

# First line of the note under the command on a sandbox escape card for one program.
only_this_program_runs_outside = Only this program runs outside the sandbox. The rest of the command stays inside.

# Warning in the note under the command, for a program with all of the person’s own rights, such as one for a cloud. “Login” is the person’s user account.
program_door_can_change_whole_login = “{ $program }” can change everything that your login can change.

# Warning in the note under the command, for a program that gives other commands access to folders, such as one that runs containers.
program_door_can_open_any_folder = “{ $program }” can open any folder on this computer for a command.

# Last line of the note when a program that the person allowed before isn’t the same file any more. Whether it was an update isn’t known.
program_door_pin_changed = “{ $program }” has changed since you allowed it.

# Warning in the note under the command, for a program that runs code from the project. The words between the marks are the beginning of the lasting answer below.
program_door_runs_project_code = “{ $program }” runs files from this project. With “Always allow”, a Fonso can run anything outside the sandbox through it.

# The same warning on a card that has no lasting answer.
program_door_runs_project_files = “{ $program }” runs files from this project.

# Button: the no to a command as the administrator. The same words as for a command outside the sandbox.
sudo_consent_dont_run = Don’t run

# Question of the card on a Mac. The yes can come from a phone, but the Mac then asks on its own screen, so “there” has to be clear.
sudo_consent_fingerprint = The command gets full access to the whole computer. After your yes, your Mac asks for your fingerprint or password there.

# Question of the card where nothing more is asked after the yes.
sudo_consent_full_access = The command gets full access to the whole computer.

# Button: the yes to exactly one command as the administrator.
sudo_consent_run_once = Run once

# Title of a card that asks to run one command as the administrator.
sudo_consent_title = Run a command as the administrator on { $computer }?
