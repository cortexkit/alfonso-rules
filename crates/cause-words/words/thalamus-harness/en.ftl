# Third-Party Harnesses runs chats in agent programs such as Claude Code, OpenCode, Antigravity and Pi. $program is one of them.

# --- Starting, and how it is

# $setting is the name of a setting as it stands in the file.
setting_unusable = { $effect ->
        [not_started] { $setting ->
                [missing] A setting of { -third-party-harnesses } can’t be used, so no chat starts in its programs.
               *[other] The setting { $setting } can’t be used, so no chat starts in the agent programs.
            }
        [part_left_out] { $setting ->
                [missing] A setting of { -third-party-harnesses } can’t be used, so that part is left out.
               *[other] The setting { $setting } can’t be used, so that part is left out.
            }
        [defaults] { $setting ->
                [missing] A setting of { -third-party-harnesses } can’t be used, so the default counts.
               *[other] The setting { $setting } can’t be used, so the default counts.
            }
       *[other] { $setting ->
                [missing] A setting of { -third-party-harnesses } can’t be used.
               *[other] The setting { $setting } can’t be used.
            }
    }
    .help = Correct it in the settings.
settings_not_approved = The settings of { -third-party-harnesses } wait for your approval. Until then, the defaults count.
    .help = Look at them and approve them.
vault_not_answering = { -third-party-harnesses } waits for the { -credential-vault }, so no chat starts in the agent programs yet.
    .help = If the vault is locked, unlock it.
# Somebody updated from a very old version in one step.
data_from_much_older = These chats come from a version that’s too old for this one.
    .help = Install a version in between first, then this one. Your chats are kept.
# After an update. The old programs finish their work first.
older_programs_running = Agent programs that an earlier version started are still at work. New chats start by themselves when they’re done.
folder_closed = The folder with your chats can’t be opened with your account: { $folder }.
    .help = Give your account the right to read and write it.
restore_unfinished = Bringing the chats back from the backup stopped halfway. No chat is lost.
    .help = Start the same restore again.
data_not_open = The chats aren’t open yet. That can take a moment after an update.
start_unclear = { -third-party-harnesses } doesn’t start, and the reason couldn’t be found.
    .help = Let { -cortexkit } check itself.
    .command = ck doctor
start_failed = { -third-party-harnesses } couldn’t start. It’s tried again by itself.
    .help = If it stays like this, let { -cortexkit } check itself.
    .command = ck doctor
service_not_connected = { -third-party-harnesses } has lost its connection to { -cortexkit }. It comes back by itself.
service_too_old = { -cortexkit } is too old for this version of { -third-party-harnesses }.
    .help = Install the updates.
bus_not_reachable = The { -message-bus } can’t be reached. Chats go on, but news about them may arrive late.
program_not_ready = { $program ->
        [missing] One of the agent programs doesn’t run yet. It’s tried again by itself.
       *[other] { $program } doesn’t run yet. It’s tried again by itself.
    }
# $chats is the number of chats that are at work and get no sign from their program.
program_silent = { $program ->
        [missing] { $chats ->
                [one] An agent program hasn’t said anything in a chat for a long time.
               *[other] An agent program hasn’t said anything in { $chats } chats for a long time.
            }
       *[other] { $chats ->
                [one] { $program } hasn’t said anything in a chat for a long time.
               *[other] { $program } hasn’t said anything in { $chats } chats for a long time.
            }
    }
    .help = Wait, or stop what doesn’t go on.
effort_unavailable = { $program } could not use { $effort } with { $model } on { $provider }.
    .help = Choose another effort.
events_not_kept = Some news about chats couldn’t be recorded, so a list may show something old.
    .help = Open the chat to see how it really is.
# Deleted chats are gone for the person. Only the program’s own copy is still there.
cleanup_waits = { $program ->
        [missing] The copies of deleted chats in an agent program aren’t removed yet. It’s tried again by itself.
       *[other] The copies of deleted chats in { $program } aren’t removed yet. It’s tried again by itself.
    }
usage_records_closed = What the agent programs’ answers cost can’t be recorded right now, so { -spending-tracker } may show too little.
    .help = Check that the disk isn’t full.
usage_reports_wait = Reports about your accounts wait for { -ai-model-routing }. They’re sent later by themselves.
restored_chats_unread = { $chats ->
        [missing] Some chats from the backup can’t be read, so you can’t write in them.
        [one] A chat from the backup can’t be read, so you can’t write in it.
       *[other] { $chats } chats from the backup can’t be read, so you can’t write in them.
    }
    .help = Bring them back once more from the backup.
# Chats that came from another computer or program.
moved_chats_differ = { $chats ->
        [missing] Some moved chats arrived differently from how they were sent, so they stay closed.
        [one] A moved chat arrived differently from how it was sent, so it stays closed.
       *[other] { $chats } moved chats arrived differently from how they were sent, so they stay closed.
    }
    .help = They’re still whole where they came from. Move them again.
backup_waits = { $since ->
        [missing] { $chats ->
                [missing] Some chats haven’t been backed up for more than an hour. It’s tried again by itself.
                [one] A chat hasn’t been backed up for more than an hour. It’s tried again by itself.
               *[other] { $chats } chats haven’t been backed up for more than an hour. It’s tried again by itself.
            }
       *[other] { $chats ->
                [missing] Some chats haven’t been backed up since { $since }. It’s tried again by itself.
                [one] A chat hasn’t been backed up since { $since }. It’s tried again by itself.
               *[other] { $chats } chats haven’t been backed up since { $since }. It’s tried again by itself.
            }
    }
login_part_failed = { $company ->
        [missing] { $program } couldn’t sign in.
       *[other] { $program } couldn’t sign in at { $company }.
    }
    .help = Check your sign-in, then try again.
# A part of CortexKit that runs inside of OpenCode or Pi.
extension_not_loaded = { $program ->
        [missing] A part of { -cortexkit } couldn’t be loaded into an agent program.
       *[other] A part of { -cortexkit } couldn’t be loaded into { $program }.
    }
    .help = Install the updates. If it stays like this, let { -cortexkit } check itself.
    .command = ck doctor
steps_refused = { $chats ->
        [missing] Some chats couldn’t go on several times in a row.
        [one] A chat couldn’t go on several times in a row.
       *[other] { $chats } chats couldn’t go on several times in a row.
    }
    .help = Open them. Each one says why.

# --- Agent programs: finding, installing, removing

program_missing = { $program } isn’t installed.
    .help = Install it to use it for chats.
program_missing_for_plan = { $provider ->
        [missing] Your plan works only with { $program }, and that isn’t installed.
       *[other] Your plan for { $provider } works only with { $program }, and that isn’t installed.
    }
    .help = Install { $program }.
program_missing_for_chats = You have chats in { $program }, but it isn’t installed, so they can’t go on.
    .help = Install { $program }.
# Pi is an agent program that the person installs themselves.
pi_from_npm_needed = Pi has to be installed by you. { -cortexkit } can’t do it.
    .help = Install it, then try again.
    .command = npm install -g @earendil-works/pi-coding-agent
program_too_old = { $needed ->
        [missing] { $program } is too old for { -cortexkit }.
       *[other] { $program } is too old for { -cortexkit }. It has to be { $needed } or newer.
    }
    .help = Update { $program }.
program_has_fault = { $program } { $version } has a known fault, so it isn’t used.
    .help = Install another version of { $program }.
program_does_not_start = { $program } is installed, but it doesn’t start.
    .help = Install it again.
program_incomplete = Files of { $program } are missing or were changed.
    .help = Install it again.
program_switched_off = { $program } is switched off.
    .help = Switch it on to use it for chats.
program_not_for_system = { $program } doesn’t exist for this kind of computer.
program_not_offered = { -cortexkit } has no tested version of { $program } that it could install.
    .help = Try again later, or install { $program } yourself.
company_forbids = Your company’s rules don’t allow what { -cortexkit } needs to run { $program }.
    .help = Ask whoever manages the computer.
# A file with settings that count for everybody on this computer.
machine_settings_in_way = { $program } isn’t started, because settings for the whole computer would change how it runs: { $file }.
    .help = Move that file away, or ask whoever manages the computer.
download_failed = { $program } couldn’t be downloaded.
    .help = { $computer ->
        [here] Check the internet connection of this computer, then try again.
        [unnamed] Check the internet connection of that computer, then try again.
       *[other] Check the internet connection of { $computer }, then try again.
    }
download_damaged = What was downloaded for { $program } isn’t the tested file, so it wasn’t used.
    .help = Try again. On a company network, something on the way may be changing files.
install_took_too_long = Installing { $program } took too long and was stopped.
    .help = Close other programs, then try again.
install_already_running = { $program } is being installed or removed already.
    .help = Wait until that’s done.
install_folder_unsafe = Other people may write into the folder for installed programs, so { -cortexkit } doesn’t use it: { $folder }.
    .help = Take the right to write there away from everybody but yourself.
install_records_damaged = The records of installed agent programs are damaged.
    .help = Install the programs again. Your chats are kept.
program_in_use = { $program } can’t be removed yet, because chats are using it.
    .help = Wait until they’re done, or stop them.
version_list_old = The list of tested agent programs ran out on { DAY($since) }, and no newer one could be fetched.
    .help = Check the internet connection, then try again.
version_list_missing = The list of tested agent programs couldn’t be fetched yet.
    .help = Check the internet connection, then try again.
version_list_damaged = The list of tested agent programs can’t be trusted, so nothing is installed from it.
    .help = Try again later.
clock_wrong = { $computer ->
        [here] The clock of this computer seems to be wrong. It says { $shown }.
        [unnamed] The clock of a computer seems to be wrong. It says { $shown }.
       *[other] The clock of { $computer } seems to be wrong. It says { $shown }.
    }
    .help = Set the date and the time.
newer_cortexkit_needed = { $program ->
        [missing] This needs a newer { -cortexkit }.
       *[other] { $program } needs a newer { -cortexkit }.
    }
    .help = Install the updates.
installation_damaged = A part of { -third-party-harnesses } is missing or was changed.
    .help = Install it again. Your chats are kept.
others_can_read = { $computer ->
        [here] Other people who use this computer can read your chats: { $folder }.
        [unnamed] Other people who use that computer can read your chats: { $folder }.
       *[other] Other people who use { $computer } can read your chats: { $folder }.
    }
    .help = Take the right to read this folder away from everybody but yourself.
