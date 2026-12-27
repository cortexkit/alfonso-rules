# Bringing the data of one part back from a backup, mostly on a new computer or after one was lost. The person sees each sentence below the name of the
# part and is worried, so it says what is safe. Each of these is said before anything on the computer was replaced or deleted, and the backup stays as it is.

# What was fetched from the backup lies in a folder on the computer. Only this copy can't be read.
folder_unreadable = The data was fetched from the backup, but this copy can’t be read. So nothing was replaced.
    .help = Start bringing your data back once more. Then it’s fetched from the backup again.
# There is data already, and nobody knows what's in it.
here_unreadable = { $computer ->
        [here] There’s already data on this computer, but it can’t be read. So nothing was replaced.
        [unnamed] There’s already data on that computer, but it can’t be read. So nothing was replaced.
       *[other] There’s already data on { $computer }, but it can’t be read. So nothing was replaced.
    }
    .help = Let { -cortexkit } check itself to find out what’s wrong.
    .command = ck doctor
in_use = The data is still in use, so nothing was replaced.
    .help = Try again in a moment.
no_destination = { -cortexkit } doesn’t know where the data from the backup belongs, so nothing was replaced. That’s our mistake, not yours.
    .help = Send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
no_room = There isn’t enough free space on the disk for the data from the backup.
    .help = { $needs_bytes ->
        [missing] Free up some space, then try again.
       *[other] { $free_bytes ->
            [missing] It needs { $needs_bytes }. Free up some space, then try again.
           *[other] It needs { $needs_bytes }, and { $free_bytes } is free. Free up some space, then try again.
        }
    }
other_module = What came from the backup belongs to another part of { -cortexkit }, so it wasn’t used. That’s our mistake, not yours.
    .help = Send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
# What would be deleted isn't any more what the person said yes to.
plan_changed = { $computer ->
        [here] Something on this computer has changed since you confirmed what will be deleted. So nothing was deleted.
        [unnamed] Something on that computer has changed since you confirmed what will be deleted. So nothing was deleted.
       *[other] Something on { $computer } has changed since you confirmed what will be deleted. So nothing was deleted.
    }
    .help = Look at what would be deleted now, and confirm it once more if you don’t need any of it.
run_unknown = { -cortexkit } can’t find the restore that this step belongs to, so nothing was replaced. That’s our mistake, not yours.
    .help = Send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
# Something that is meant for another part or another computer hasn't left yet. If the data were replaced now, it would be lost.
undelivered = { $computer ->
        [here] Something on this computer is still waiting to go to another part of { -cortexkit } or to another computer. So that it doesn’t get lost, nothing was replaced.
        [unnamed] Something on that computer is still waiting to go to another part of { -cortexkit } or to another computer. So that it doesn’t get lost, nothing was replaced.
       *[other] Something on { $computer } is still waiting to go to another part of { -cortexkit } or to another computer. So that it doesn’t get lost, nothing was replaced.
    }
    .help = Wait until it has arrived, then try again.
update_required = { $computer ->
        [here] The backup comes from a newer version of { -cortexkit } than the one on this computer, so this data can’t be brought back yet.
        [unnamed] The backup comes from a newer version of { -cortexkit } than the one on that computer, so this data can’t be brought back yet.
       *[other] The backup comes from a newer version of { -cortexkit } than the one on { $computer }, so this data can’t be brought back yet.
    }
    .help = Check for updates.
would_delete = { $computer ->
        [here] There’s data on this computer that would be deleted, and you haven’t confirmed that yet. So nothing was deleted.
        [unnamed] There’s data on that computer that would be deleted, and you haven’t confirmed that yet. So nothing was deleted.
       *[other] There’s data on { $computer } that would be deleted, and you haven’t confirmed that yet. So nothing was deleted.
    }
    .help = Look at what would be deleted, and confirm it if you don’t need any of it any more.
