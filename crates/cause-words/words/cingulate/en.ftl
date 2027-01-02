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
       *[other] You revoked { $count } permissions more than six days ago, but { $module } hasn’t confirmed them. Until it does, it may still use them.
    }
    .help = Start { $module }, or restart it if it’s running. If you uninstalled it, there’s nothing to do.
# The setting says whether everyday approvals need a tap or "Verify it's you". Without it, the careful way applies.
settings_unreadable = { -approvals } can’t read its settings. Until it can, everyday approvals ask you to verify it’s you, too.
    .help = Check the settings of { -approvals }.
# Several permissions were chosen to be confirmed together.
too_many_permissions = These are too many permissions to confirm at once.
    .help = Choose fewer.

# --- The approval cards that Approvals writes itself, since 0.90.0.

# Sentence. The same question when a worker asks. $lead is the name of the Fonso whose worker it is.
a_worker_wants_to_change = One of { $lead }’s workers wants to change { $path }

# Sentence. The same question when a worker asks. $lead is the name of the Fonso whose worker it is.
a_worker_wants_to_change_in = { $count ->
    [one] One of { $lead }’s workers wants to change { $count } file or folder in { $folder }
   *[other] One of { $lead }’s workers wants to change { $count } files or folders in { $folder }
}

# Sentence. The same question when a worker asks. $lead is the name of the Fonso whose worker it is.
a_worker_wants_to_change_these = { $count ->
    [one] One of { $lead }’s workers wants to change { $count } file or folder: { $paths }
   *[other] One of { $lead }’s workers wants to change { $count } files or folders: { $paths }
}

# Sentence. The same question when a worker asks. $lead is the name of the Fonso whose worker it is.
a_worker_wants_to_change_unnamed_file = One of { $lead }’s workers wants to change a file, but didn’t say which one. Only allow it if you expected this.

# Sentence. The same question when a worker asks. $lead is the name of the Fonso whose worker it is.
a_worker_wants_to_read = One of { $lead }’s workers wants to read { $path }

# Sentence. The same question when a worker asks. $lead is the name of the Fonso whose worker it is.
a_worker_wants_to_read_in = { $count ->
    [one] One of { $lead }’s workers wants to read { $count } file or folder in { $folder }
   *[other] One of { $lead }’s workers wants to read { $count } files or folders in { $folder }
}

# Sentence. The same question when a worker asks. $lead is the name of the Fonso whose worker it is.
a_worker_wants_to_read_these = { $count ->
    [one] One of { $lead }’s workers wants to read { $count } file or folder: { $paths }
   *[other] One of { $lead }’s workers wants to read { $count } files or folders: { $paths }
}

# Sentence. The same question when a worker asks. $lead is the name of the Fonso whose worker it is.
a_worker_wants_to_read_unnamed_file = One of { $lead }’s workers wants to read a file, but didn’t say which one. Only allow it if you expected this.

# Sentence. The same question when a worker asks. $lead is the name of the Fonso whose worker it is.
a_worker_wants_to_run = One of { $lead }’s workers wants to run: { $command }

# Label. Label of a fact: what is to be done, such as "Reads files".
action = Action

# Button. Allows this one request.
allow_once = Allow once

# Button. Allows it until the person takes it back.
always_allow_changes = Always allow changes to { $file }

# Button. Allows it until the person takes it back.
always_allow_changes_covered = Always allow changes to everything under “Covers”

# Button. Allows changes to everything in this folder until the person takes the permission back.
always_allow_changes_to_everything_in = Always allow changes to everything in { $folder }

# Button. Allows it until the person takes it back.
always_allow_reading = Always allow reading { $file }

# Button. Allows it until the person takes it back.
always_allow_reading_covered = Always allow reading everything under “Covers”

# Button. Allows reading everything in this folder until the person takes the permission back.
always_allow_reading_everything_in = Always allow reading everything in { $folder }

# Button. Lets the programs shown on the card run outside the sandbox in this project, until the person takes it back.
always_let_programs_run_outside = Always let these programs run outside the sandbox in this project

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

# Value. Beside the label Covers when the pattern covers everything.
everything = Everything

# Label. Label of a fact: one or more files or folders.
files_and_folders = Files and folders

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

# Sentence. What it means when a command runs outside the sandbox. Use the same words for the three levels as in the settings.
runs_outside_sandbox_level = { $level ->
    [credentials] Runs outside the “Credentials only” sandbox, with full access to your logins and files.
    [strict] Runs outside the “Strict” sandbox, with full access to your logins and files.
   *[standard] Runs outside the “Standard” sandbox, with full access to your logins and files.
}

# Title. Title of the same card when a quick session asks, a chat without a Fonso.
session_permission = Session permission

# Label. What the card outside the sandbox is about.
shell_command = Shell command

# Button. Start with the time limit: this permission ends when the worker finishes, and the end of the label can be cut off on a phone.
until_worker_ends_changes = Until this worker ends, allow changes to { $file }

# Button. Start with the time limit: this permission ends when the worker finishes, and the end of the label can be cut off on a phone.
until_worker_ends_changes_covered = Until this worker ends, allow changes to everything under “Covers”

# Button. Start with the time limit: this permission ends when the worker finishes, and the end of the label can be cut off on a phone.
until_worker_ends_changes_to_everything_in = Until this worker ends, allow changes to everything in { $folder }

# Button. Start with the time limit: this permission ends when the worker finishes, and the end of the label can be cut off on a phone.
until_worker_ends_reading = Until this worker ends, allow reading { $file }

# Button. Start with the time limit: this permission ends when the worker finishes, and the end of the label can be cut off on a phone.
until_worker_ends_reading_covered = Until this worker ends, allow reading everything under “Covers”

# Button. Start with the time limit: this permission ends when the worker finishes, and the end of the label can be cut off on a phone.
until_worker_ends_reading_everything_in = Until this worker ends, allow reading everything in { $folder }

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
        [missing] { $count ->
            [one] A Fonso wants to change { $count } file or folder in { $folder }
           *[other] A Fonso wants to change { $count } files or folders in { $folder }
        }
       *[other] { $count ->
            [one] { $asker } wants to change { $count } file or folder in { $folder }
           *[other] { $asker } wants to change { $count } files or folders in { $folder }
        }
    }
    [session] { $count ->
        [one] A quick session wants to change { $count } file or folder in { $folder }
       *[other] A quick session wants to change { $count } files or folders in { $folder }
    }
   *[unnamed] { $count ->
        [one] A Fonso wants to change { $count } file or folder in { $folder }
       *[other] A Fonso wants to change { $count } files or folders in { $folder }
    }
}

# Sentence. The question when the files or folders are in different places. paths has all of them, count is how many. With who = named, asker is its name.
wants_to_change_these = { $who ->
    [named] { $asker ->
        [missing] { $count ->
            [one] A Fonso wants to change { $count } file or folder: { $paths }
           *[other] A Fonso wants to change { $count } files or folders: { $paths }
        }
       *[other] { $count ->
            [one] { $asker } wants to change { $count } file or folder: { $paths }
           *[other] { $asker } wants to change { $count } files or folders: { $paths }
        }
    }
    [session] { $count ->
        [one] A quick session wants to change { $count } file or folder: { $paths }
       *[other] A quick session wants to change { $count } files or folders: { $paths }
    }
   *[unnamed] { $count ->
        [one] A Fonso wants to change { $count } file or folder: { $paths }
       *[other] A Fonso wants to change { $count } files or folders: { $paths }
    }
}

# Sentence. The question when the request names no file. The second sentence is a warning. With who = named, asker is its name.
wants_to_change_unnamed_file = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to change a file, but didn’t say which one. Only allow it if you expected this.
       *[other] { $asker } wants to change a file, but didn’t say which one. Only allow it if you expected this.
    }
    [session] A quick session wants to change a file, but didn’t say which one. Only allow it if you expected this.
   *[unnamed] A Fonso wants to change a file, but didn’t say which one. Only allow it if you expected this.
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
        [missing] { $count ->
            [one] A Fonso wants to read { $count } file or folder in { $folder }
           *[other] A Fonso wants to read { $count } files or folders in { $folder }
        }
       *[other] { $count ->
            [one] { $asker } wants to read { $count } file or folder in { $folder }
           *[other] { $asker } wants to read { $count } files or folders in { $folder }
        }
    }
    [session] { $count ->
        [one] A quick session wants to read { $count } file or folder in { $folder }
       *[other] A quick session wants to read { $count } files or folders in { $folder }
    }
   *[unnamed] { $count ->
        [one] A Fonso wants to read { $count } file or folder in { $folder }
       *[other] A Fonso wants to read { $count } files or folders in { $folder }
    }
}

# Sentence. The question when the files or folders are in different places. paths has all of them, count is how many. With who = named, asker is its name.
wants_to_read_these = { $who ->
    [named] { $asker ->
        [missing] { $count ->
            [one] A Fonso wants to read { $count } file or folder: { $paths }
           *[other] A Fonso wants to read { $count } files or folders: { $paths }
        }
       *[other] { $count ->
            [one] { $asker } wants to read { $count } file or folder: { $paths }
           *[other] { $asker } wants to read { $count } files or folders: { $paths }
        }
    }
    [session] { $count ->
        [one] A quick session wants to read { $count } file or folder: { $paths }
       *[other] A quick session wants to read { $count } files or folders: { $paths }
    }
   *[unnamed] { $count ->
        [one] A Fonso wants to read { $count } file or folder: { $paths }
       *[other] A Fonso wants to read { $count } files or folders: { $paths }
    }
}

# Sentence. The question when the request names no file. The second sentence is a warning. With who = named, asker is its name.
wants_to_read_unnamed_file = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to read a file, but didn’t say which one. Only allow it if you expected this.
       *[other] { $asker } wants to read a file, but didn’t say which one. Only allow it if you expected this.
    }
    [session] A quick session wants to read a file, but didn’t say which one. Only allow it if you expected this.
   *[unnamed] A Fonso wants to read a file, but didn’t say which one. Only allow it if you expected this.
}

# Sentence. The question about a command. command stands exactly as written. With who = named, asker is its name.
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

# --- The history of answers, since 0.91.0.
#
# In the two sentences about permissions, a value that comes only with some words of a choice has a `[missing]` form, because the list calls it
# optional. If a program leaves out such a value by mistake, this form doesn’t have the English that the program sent, and the app shows the
# program’s English instead.

# Value. A change that replaces all settings of module, the installed module whose settings could not be read.
all_settings = { $module }: all settings

# Label. Beside the project's worktree folders, where this permission also counts.
also_in_worktrees = Also in its worktrees

# Label. Beside the programs allowed to run outside the sandbox in this project.
always_programs = Always allowed programs

# Value. The finished answer allowed the request. This does not say how long.
answer_allowed = Allowed

# Value. The finished answer allowed it until someone takes the permission back.
answer_always = Always allowed

# Value. The finished answer deleted the approval history.
answer_deleted = Deleted

# Value. The finished answer allowed it for one day.
answer_for_a_day = Allowed for a day

# Value. The finished answer allowed it for one hour.
answer_for_an_hour = Allowed for an hour

# Value. The finished answer allowed the remaining steps of this one run.
answer_for_this_run = Allowed for this run

# Value. The finished answer allowed it for this task only.
answer_for_this_task = Allowed for this task

# Value. The finished answer allowed it until this worker ends.
answer_for_this_worker = Allowed for this worker

# Value. The finished answer allowed some but not all of what was requested.
answer_in_part = Allowed in part

# Value. The finished answer did not allow the request.
answer_not_allowed = Not allowed

# Value. The finished answer allowed one use.
answer_once = Allowed once

# Value. The permission applies only to version, the automation's numeric version, on computer, the named computer where it is installed.
automation_version = Version { $version } on { $computer }

# Label. Beside the saved settings version that this change would restore.
back_to_version = Goes back to version

# Value. The permission allows changes. what has the names of the change actions or action groups, several with commas; they stay in English.
can_change = Can change: { $what }

# Label. Beside the names of the change actions or action groups a permission allows.
can_change_label = Can change

# Value. The permission allows reading. what has the names of the read actions or action groups, several with commas; they stay in English.
can_read = Can read: { $what }

# Label. Beside the names of the read actions or action groups a permission allows.
can_read_label = Can read

# Value. The permission allows sending. what has the names of the send actions or action groups, several with commas; they stay in English.
can_send = Can send: { $what }

# Label. Beside the names of the send actions or action groups a permission allows.
can_send_label = Can send

# Label. Beside the names of the computers where these permissions count.
computers = Computers

# Value. The permission applies to the Fonso alone and excludes its workers.
covers_fonso_only = Covers only this Fonso, not its workers

# Value. The permission applies to the Fonso and all of its workers.
covers_workers = Covers the Fonso and all its workers

# Value. How long the approval lasts: one day.
for_a_day = For a day

# Value. How long the approval lasts: one hour.
for_an_hour = For an hour

# Title. A request to change files or folders in different places. count is how many.
history_change_files = { $count ->
    [one] Change { $count } file or folder
   *[other] Change { $count } files or folders
}

# Title. A request to change several files or folders in one folder. count is how many, and folder is the parent folder they share.
history_change_files_in = { $count ->
    [one] Change { $count } file or folder in { $folder }
   *[other] Change { $count } files or folders in { $folder }
}

# Title. A request to change one file or folder. path is its full path.
history_change_path = Change { $path }

# Title. A request to change settings of the CortexKit service itself, not settings of an installed module.
history_change_service_settings = Change settings of the CortexKit service

# Title. A request to change the settings of one part of CortexKit.
history_change_settings = Change settings of { $module }

# Several parts of CortexKit at once. $modules: their English names, with commas.
history_change_settings_of_several = Change settings of { $modules }

# Title. A request to change a file when the request named no file.
history_change_unnamed_file = Change a file

# Title. The history's own record that the person deleted the history on this computer.
history_deleted = History deleted

# Title. A request to let a program already in the vault see or read more. program is its name in the vault.
history_give_program_more_access = Give { $program } more access to the vault

# Title. A request to install or update an automation. automation is the name shown on the request, including its version if supplied.
history_install_automation = Install the automation “{ $automation }”

# Title. A request to install a package. package is the package's name and version is its release number.
history_install_package = Install { $package } v{ $version }

# Title. A request to add a new program to the vault. program is its name in the vault.
history_let_program_use_vault = Let the new program { $program } use the vault

# Title. One permission. subject is what's being used: is=named is an ability, account or credential; is=secret adds the word Secret. place says how resource relates to the subject: none has no resource; in is a folder, repository or account; to is an email destination; on is a website. what=nothing gives no action clause; named names one or two actions in named, with a comma; read, change, send and their combinations summarize the actions. sent_only_to limits use to places; sign_in_to uses places as login sites; sudo_on names sudo_computer. holder says who may use it: a Fonso alone, that Fonso and its workers, a project, an automation or package (who), or the whole computer (no who). computers counts where the permission applies; computer names the single computer when the count is one.
history_permission = { $place ->
        [none] { $is ->
                [secret] Secret { $subject }
               *[named] { $subject }
            }
        [to] { $is ->
                [secret] Secret { $subject }
               *[named] { $subject }
            } { $resource ->
                [missing] to one recipient
               *[other] to { $resource }
            }
        [on] { $is ->
                [secret] Secret { $subject }
               *[named] { $subject }
            } { $resource ->
                [missing] on one website
               *[other] on { $resource }
            }
       *[in] { $is ->
                [secret] Secret { $subject }
               *[named] { $subject }
            } { $resource ->
                [missing] in one place
               *[other] in { $resource }
            }
    }{ $what ->
        [nothing] .
        [named] : { $named }.
        [read] : read.
        [change] : change.
        [send] : send.
        [read_change] : read and change.
        [read_send] : read and send.
        [change_send] : change and send.
        [all_three] : read, change and send.
        [sent_only_to] { $places ->
                [missing] , sent only to certain places.
               *[other] , sent only to { $places }.
            }
        [sign_in_to] { $places ->
                [missing] , to sign in to certain places.
               *[other] , to sign in to { $places }.
            }
       *[sudo_on] { $sudo_computer ->
                [missing] , used by sudo on a computer.
                [unnamed] , used by sudo on a computer.
               *[other] , used by sudo on { $sudo_computer }.
            }
    } { $holder ->
        [fonso] { $who ->
                [missing] For a Fonso
               *[other] For { $who }
            }
        [fonso_and_workers] { $who ->
                [missing] For a Fonso and its workers
               *[other] For { $who } and its workers
            }
        [project] { $who ->
                [missing] For a project
               *[other] For the project { $who }
            }
        [package] { $who ->
                [missing] For a package
               *[other] For the package { $who }
            }
        [automation] { $who ->
                [missing] For an automation
               *[other] For the automation { $who }
            }
       *[computer] For the whole computer
    }, { $computers ->
        [1] { $computer ->
                [missing] on a computer
                [unnamed] on a computer
               *[other] on { $computer }
            }
       *[other] on { $computers } computers
    }.

# Title. Several permissions. count is how many permissions. fonsos and automations count the distinct Fonsos and automations they are for, where those are the only holders. computers counts where they apply; computer names the single computer when the count is one.
history_permissions = { $fonsos ->
    [missing] { $automations ->
        [missing] { $count ->
            [one] { $count } permission
           *[other] { $count } permissions
        }, { $computers ->
            [1] { $computer ->
                [missing] on a computer
                [unnamed] on a computer
               *[other] on { $computer }
            }
           *[other] on { $computers } computers
        }.
       *[other] { $count ->
            [one] { $count } permission
           *[other] { $count } permissions
        } for { $automations ->
            [1] 1 automation
           *[other] { $automations } automations
        }, { $computers ->
            [1] { $computer ->
                [missing] on a computer
                [unnamed] on a computer
               *[other] on { $computer }
            }
           *[other] on { $computers } computers
        }.
    }
   *[other] { $automations ->
        [missing] { $count ->
            [one] { $count } permission
           *[other] { $count } permissions
        } for { $fonsos ->
            [1] 1 Fonso
           *[other] { $fonsos } Fonsos
        }, { $computers ->
            [1] { $computer ->
                [missing] on a computer
                [unnamed] on a computer
               *[other] on { $computer }
            }
           *[other] on { $computers } computers
        }.
       *[other] { $count ->
            [one] { $count } permission
           *[other] { $count } permissions
        } for { $fonsos ->
            [1] 1 Fonso
           *[other] { $fonsos } Fonsos
        } and { $automations ->
            [1] 1 automation
           *[other] { $automations } automations
        }, { $computers ->
            [1] { $computer ->
                [missing] on a computer
                [unnamed] on a computer
               *[other] on { $computer }
            }
           *[other] on { $computers } computers
        }.
    }
}

# Title. A request to read files or folders in different places. count is how many.
history_read_files = { $count ->
    [one] Read { $count } file or folder
   *[other] Read { $count } files or folders
}

# Title. A request to read several files or folders in one folder. count is how many, and folder is the parent folder they share.
history_read_files_in = { $count ->
    [one] Read { $count } file or folder in { $folder }
   *[other] Read { $count } files or folders in { $folder }
}

# Title. A request to read one file or folder. path is its full path.
history_read_path = Read { $path }

# Title. A request to read a file when the request named no file.
history_read_unnamed_file = Read a file

# Title. A request to make a recovery passkey file for a computer. computer is the computer whose vault can be recovered.
history_recovery_file = Make a recovery passkey file for { $computer }

# Title. A request to run a command. command is the command as typed.
history_run_command = Run: { $command }

# Title. A request to run a command with several lines. command is its first line; end with an ellipsis to show there is more.
history_run_command_more = Run: { $command }…

# Title. The history of a request to run a command outside the sandbox.
history_run_outside_sandbox = Run a command outside the sandbox

# Title. A request to sign in with a saved login. secret is its name; places are the sites to sign in to, several with commas.
history_sign_in_with = Sign in to { $places } with “{ $secret }”

# Title. A request to use a saved secret. secret is its name; places are the destinations it may be sent to, several with commas.
history_use_secret = Use “{ $secret }” for { $places }

# Title. A request to connect with SSH. secret is the saved key's name, user is the account on the other computer, and host is its address.
history_use_secret_for_ssh = Use “{ $secret }” for SSH to { $user }@{ $host }

# Title. A request to use a saved password with sudo. secret is the saved password's name, not the password.
history_use_secret_for_sudo = Use “{ $secret }” for sudo

# Title. A request to use several saved secrets at once. count is how many.
history_use_secrets = { $count ->
    [one] Use { $count } saved secret
   *[other] Use { $count } saved secrets
}

# Label. The permission is for a whole computer rather than for a Fonso or an automation. $computer is named when a phone shows the history of another computer.
holder_computer = { $computer ->
    [missing] This computer
    [unnamed] That computer
   *[other] { $computer }
}

# Label. Beside the duration of a permission.
how_long = How long

# Value. The program may read all saved entries in category, the name of a vault category.
may_read_category = read every entry of { $category }

# Value. The program may read one saved entry. entry is its name in the vault.
may_read_entry = read { $entry }

# Value. The program may list the entries in category, the name of a vault category, but not read them.
may_see_category = see every entry of { $category }

# Value. The program may see that the saved entry exists but not read it. entry is its name in the vault.
may_see_entry = see that { $entry } exists

# Value. A change to what a module declares. If supplied, module is the affected installed module.
module_declares = { $module ->
    [missing] what the module declares
   *[other] { $module }: what the module declares
}

# Value. subject is an ability or account; resource is where it may be used, such as a repository or folder.
named_in = { $subject } in { $resource }

# Value. subject is an ability; resource is the website on which it may be used.
named_on = { $subject } on { $resource }

# Value. The subject of a permission that uses a saved secret. secret is its name, not the secret itself.
named_secret = Secret { $secret }

# Value. subject is an ability for sending messages; resource is the recipient or destination it is allowed to send to.
named_to = { $subject } to { $resource }

# Label. Beside the program that would be added to the vault.
new_program = New program

# Value. How long the approval lasts: for one use.
once = Once

# Value. The program that module, an installed module, will run. program is as named in its launch settings.
program = { $module }: program { $program }

# Value. The program that module, an installed module, runs has changed. No individual program name was given.
program_changed = { $module }: its program changed

# Label. Beside the project's folder, where this permission counts.
project = Project

# Value. A change to the program that somebody has approved before. If supplied, module is the installed module it belongs to.
reviewed_program = { $module ->
    [missing] the approved program
   *[other] { $module }: the approved program
}

# Value. The setting that decides which restrictions apply when a Fonso runs a command.
safety_level = Safety level

# Value. The secret may be sent to these destinations only. places has the destinations, several with commas.
sent_to = Sent only to { $places }

# Value. A change to the CortexKit service's settings. If supplied, module is the installed module named beside it.
service_settings = { $module ->
    [missing] the CortexKit service
   *[other] { $module }: the CortexKit service
}

# Label. Beside a setting that a request would change.
setting = Setting

# Value. One changed setting. module is the installed module, setting is the setting's display name or path, and project is present if this is a project-specific setting.
setting_name = { $project ->
    [missing] { $module }: { $setting }
   *[other] { $module }: { $setting } (project { $project })
}

# Label. Beside a description of a settings file change.
settings_file = Settings file

# Value. The request accepts a settings file as it was at that moment, without changing it. The line also stands beside “Not allowed”, so it must not sound done. file is its name and folder is the folder containing it.
settings_file_accepted = Accept { $file } in { $folder } as it was then

# Value. The request changes a settings file. file is its name and folder is the folder containing it.
settings_file_changes = Change { $file } in { $folder }

# Value. The request accepts that a settings file was deleted. The line also stands beside “Not allowed”. file is its name and folder is where it was kept.
settings_file_deletion_accepted = Accept that { $file } in { $folder } was deleted

# Value. A change to the settings file but not to a setting. If supplied, module is the affected installed module.
settings_file_only = { $module ->
    [missing] settings file changed; no setting changed
   *[other] { $module }: settings file changed; no setting changed
}

# Value. A saved login may be used to sign in, rather than to read its secret.
sign_in_with_this_login = Sign in with this login

# Value. How long the approval lasts: until the person takes it back.
until_revoked = Until you revoke it

# Value. A key may be used to connect with SSH. user is the account, host is the address and port is the numeric network port.
used_by_ssh_for = Used by SSH for { $user }@{ $host }:{ $port }

# Value. A password may be used with sudo on computer, the named computer where the command runs.
used_by_sudo_on = Used by sudo on { $computer }

# A program receives a saved password. Only the name of the password is shown.
arguments = Arguments
history_use_secret_for_program = Use “{ $secret }” for { $program }
no_arguments = none
program_file = Actual program file
program_path = Program
used_by_program_on = Used by { $program } on { $computer }

# Label. In the history, beside a sentence that the card showed as a warning before the person answered.
warning = Warning

# Label. Beside the reason someone gave for asking, in their own words.
what_for = What for

# --- Only on cards of Approvals 0.89.0. Keep them as they are.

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

# Button. Allows it until this worker has finished its task, not longer.
allow_reading_covered_for_worker = Allow reading everything under “Covers” until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_reading_for_worker = Allow reading { $file } until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_reading_in_for_worker = Allow reading in { $folder } until this worker ends

# Button. Allows it until this worker has finished its task, not longer.
allow_this_command_for_worker = Allow this command until this worker ends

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
always_allow_reading_in = Always allow reading in { $folder }

# Button. Allows it until the person takes it back.
always_allow_this_command = Always allow this command

# Label. Label of a fact: one or more files or folders.
paths = Paths

# Sentence. What it means when a command runs without the limits. level is the name of the limits that would count otherwise.
runs_outside_sandbox = { $level ->
    [credentials] Runs outside the credentials sandbox, with full access to your logins and files.
    [strict] Runs outside the strict sandbox, with full access to your logins and files.
   *[standard] Runs outside the standard sandbox, with full access to your logins and files.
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

# Sentence. The question when the request names no file. With who = named, asker is its name.
wants_to_read_unknown = { $who ->
    [named] { $asker ->
        [missing] A Fonso wants to read a file, but didn’t say which one
       *[other] { $asker } wants to read a file, but didn’t say which one
    }
    [session] A quick session wants to read a file, but didn’t say which one
   *[unnamed] A Fonso wants to read a file, but didn’t say which one
}

# Value. A permission whose listing supplied no display text. module is the part that kept the permission.
a_permission_in = a permission in { $module }

# Label. Introduces what the removed permission concerned, such as a saved key or an account.
about = About

# Value. The permission or rule was removed on all the person's computers.
all_computers = All computers

# Value. A separate part of a history summary or detail reporting count other permissions.
and_more = and { $count } more

# Value. The finished answer after a shared Don't allow rule was lifted.
answer_allowed_again = Allowed again

# Value. The finished answer for removal of a local Don't allow rule.
answer_removed = Removed

# Value. The finished answer for a revoked permission.
answer_revoked = Revoked

# Value. A permission or rule ended when the person switched off an ability.
by_ability_off = Switching the ability off

# Value. A permission or rule ended when the person kept fewer choices for an ability.
by_ability_reduced = Keeping fewer choices for the ability

# Value. A person verified their identity and ran the command that gave or ended the permission or rule.
by_command_line = Using the command line

# A permission or rule set on a page rather than in response to a request.
history_allowed = Allowed
history_denial_given = Set a “Don’t allow”
allowed_with = Allowed with
set_with = Set with
counts_on = Counts on
by_plugin_on = Switching the plugin on
by_server_added = Adding the tool server
by_rule_added = Adding the rule
by_ability_on = Switching the ability on
by_ability_widened = Keeping more choices for the ability
by_ability_changed = Changing the choices for abilities
# The command was not verified. Do not attribute it to the person or a Fonso.
by_command = A command (who ran it isn’t known)

# Value. A permission or rule ended when the person switched off a plugin.
by_plugin_off = Switching the plugin off
# “Only read” and “Read and write” are the two levels that the person chooses between on the page of a plugin. Use the words of that page.
by_plugin_only_read = Choosing “Only read”
by_plugin_read_and_write = Choosing “Read and write”

# Value. A permission or rule ended when the person removed a tool server.
by_server = Removing the tool server

# Value. A permission or rule ended when the person accepted a change to a tool server.
by_server_change = Accepting a change to the tool server

# Label. Introduces a Don't allow rule in a history entry about several removals.
do_not_allow_rule = Don’t allow

# Value. A lifted rule had applied to every Fonso. Used as a separate part of the summary.
every_fonso = Every Fonso

# Value. The holder of the removed permission was everyone in the named project.
everyone_in = Everyone in { $project }

# Title. Starts a history summary when a person removed a local Don't allow rule.
history_denial_removed = Removed a “Don’t allow”

# Title. Starts a history summary when a person took back one or more Don't allow rules everywhere. Use the singular form when count is one.
history_denials_lifted = { $count ->
    [1] Took back a “Don’t allow” on all computers
   *[other] Took back { $count } “Don’t allow” rules on all computers
}

# Title. Starts a history summary when a person revoked a permission. The text of the permission follows separately.
history_revoked = Revoked

# Label. Introduces the part of CortexKit that kept the permission.
kept_by = Kept by

# Value. The name of the part of CortexKit that kept a removed permission. Use your own name for that part if you know it.
module_name = { $module }

# Label. Introduces the sentence of a lifted Don't allow rule. The rule no longer applies.
no_longer_counts = No longer counts

# Label. Introduces the description of a permission that was revoked.
permission = Permission

# Label. Introduces the computer or computers where a Don't allow rule was removed.
removed_on = Removed on

# Label. Introduces the action that also removed a Don't allow rule.
removed_with = Removed with

# Sentence. On the Permissions page, Approvals cannot read which computers a permission covers and can offer to revoke it only on this computer.
revoke_only_here = { $computer ->
    [here] This may also count on your other computers. This version of CortexKit can only revoke it on this computer.
    [unnamed] This may also count on your other computers. Its version of CortexKit can only revoke it on that computer.
   *[other] This may also count on your other computers. The version of CortexKit on { $computer } can only revoke it there.
}

# Label. Introduces the computer or computers where a permission was revoked.
revoked_on = Revoked on

# Label. Introduces the action that also revoked a permission, such as switching off a plugin.
revoked_with = Revoked with

# Sentence. On the Permissions page, a permission has no effect because a Don't allow rule that isn't in the list stops it.
stopped_by_a_denial = Has no effect now: a “Don’t allow” stops it.

# Value. Only the computer the history entry comes from. A phone may name that computer instead.
this_computer = { $computer ->
    [here] This computer
    [unnamed] That computer
   *[other] { $computer }
}

# Value. The removed permission belonged to the person looking at the history.
you = You

# --- Giving a recovery key to another computer.

# Title. The title of the card asking whether to give a recovery key to another computer.
recovery_transfer = Recovery key for another computer

# Sentence. sender and receiver are the signed display names of two computers of the same person.
give_recovery_key_question = Give the recovery key of { $sender } to { $receiver }?

# Label. Introduces the computer that gives its recovery key.
recovery_transfer_from = From

# Label. Introduces the computer that receives the recovery key.
recovery_transfer_to = To

# Value. A computer’s name with its id in parentheses. id already includes the ellipsis if it’s shortened. Keep the parentheses.
computer_with_id = { $computer } ({ $id })

# Label. Introduces what can be unlocked with the recovery key.
recovery_transfer_opens = What it opens

# Value. Use the approved wording below instead of the quoted setting requested in the phrase’s `about` text.
recovery_key_opens = Any cloud backup or copy of a vault that this key protects, including keys in it that are kept on one computer only.

# Label. Introduces something that still holds afterwards.
recovery_transfer_later = Later

# Value. Stands after “Later”. A warning: taking the receiving computer out of the account later doesn’t undo this.
recovery_key_stays = Removing { $receiver } doesn’t take the key back

# Button. Gives the recovery key to the computer that the card shows. It protects somebody, so say what it does, not just “Allow”.
give_recovery_key = Give recovery key

# Button. Nothing is given.
decline = Decline
