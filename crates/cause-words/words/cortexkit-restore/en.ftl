# Bringing the data of one part back from a backup, mostly on a new computer or after one was lost. The person sees each sentence below the name of the
# part and is worried, so it says what is safe. Each of these is said before anything of this part was replaced or deleted, and the backup stays as it is.
# Other parts may be back already, so no sentence may sound as if it were about the whole computer.

# What was fetched from the backup lies in a folder on the computer. Only this copy can't be read.
folder_unreadable = This part’s data was fetched from the backup, but this copy can’t be read. So its data on the computer wasn’t replaced.
    .help = Start bringing your data back once more. Then it’s fetched from the backup again.
# There is data already, and nobody knows what's in it.
here_unreadable = { $computer ->
        [here] There’s already data of this part on this computer, but it can’t be read. So this data wasn’t replaced.
        [unnamed] There’s already data of this part on that computer, but it can’t be read. So this data wasn’t replaced.
       *[other] There’s already data of this part on { $computer }, but it can’t be read. So this data wasn’t replaced.
    }
    .help = Let { -cortexkit } check itself to find out what’s wrong.
    .command = ck doctor
in_use = This part’s data is still in use, so it wasn’t replaced.
    .help = Try again in a moment.
no_destination = { -cortexkit } doesn’t know where this part’s data from the backup belongs, so nothing of this part was replaced. That’s our mistake, not yours.
    .help = Send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
no_room = There isn’t enough free space on the disk for this part’s data from the backup.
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
        [here] Something on this computer has changed since you confirmed what will be deleted. So this part’s data wasn’t deleted.
        [unnamed] Something on that computer has changed since you confirmed what will be deleted. So this part’s data wasn’t deleted.
       *[other] Something on { $computer } has changed since you confirmed what will be deleted. So this part’s data wasn’t deleted.
    }
    .help = Look at what would be deleted now, and confirm it once more if you don’t need any of it.
run_unknown = { -cortexkit } can’t find the restore that this step belongs to, so nothing of this part was replaced. That’s our mistake, not yours.
    .help = Send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
# Something that is meant for another part or another computer hasn't left yet. If the data were replaced now, it would be lost. Only here “nothing”
# is all of it: the whole restore stops before the first change, and another try asks every part anew.
# “computer” is where it waits, as in every sentence. “module” or “to_computer” is who hasn’t received it yet, and never both.
undelivered = { $computer ->
        [here] { $module ->
            [missing] { $to_computer ->
                [missing] Something on this computer is still waiting to go to another part of { -cortexkit } or to another computer. So that it doesn’t get lost, nothing was replaced.
                [unnamed] Something on this computer is still waiting to go to another computer. So that it doesn’t get lost, nothing was replaced.
               *[other] Something on this computer is still waiting to go to { $to_computer }. So that it doesn’t get lost, nothing was replaced.
            }
           *[other] Something on this computer is still waiting to go to { $module }. So that it doesn’t get lost, nothing was replaced.
        }
        [unnamed] { $module ->
            [missing] { $to_computer ->
                [missing] Something on that computer is still waiting to go to another part of { -cortexkit } or to another computer. So that it doesn’t get lost, nothing was replaced.
                [unnamed] Something on that computer is still waiting to go to another computer. So that it doesn’t get lost, nothing was replaced.
               *[other] Something on that computer is still waiting to go to { $to_computer }. So that it doesn’t get lost, nothing was replaced.
            }
           *[other] Something on that computer is still waiting to go to { $module }. So that it doesn’t get lost, nothing was replaced.
        }
       *[other] { $module ->
            [missing] { $to_computer ->
                [missing] Something on { $computer } is still waiting to go to another part of { -cortexkit } or to another computer. So that it doesn’t get lost, nothing was replaced.
                [unnamed] Something on { $computer } is still waiting to go to another computer. So that it doesn’t get lost, nothing was replaced.
               *[other] Something on { $computer } is still waiting to go to { $to_computer }. So that it doesn’t get lost, nothing was replaced.
            }
           *[other] Something on { $computer } is still waiting to go to { $module }. So that it doesn’t get lost, nothing was replaced.
        }
    }
    .help = Nothing is lost by waiting. Try again once it has arrived.
update_required = { $computer ->
        [here] The backup comes from a newer version of { -cortexkit } than the one on this computer, so this data can’t be brought back yet.
        [unnamed] The backup comes from a newer version of { -cortexkit } than the one on that computer, so this data can’t be brought back yet.
       *[other] The backup comes from a newer version of { -cortexkit } than the one on { $computer }, so this data can’t be brought back yet.
    }
    .help = Check for updates.
would_delete = { $computer ->
        [here] There’s data of this part on this computer that would be deleted, and you haven’t confirmed that yet. So this part’s data wasn’t deleted.
        [unnamed] There’s data of this part on that computer that would be deleted, and you haven’t confirmed that yet. So this part’s data wasn’t deleted.
       *[other] There’s data of this part on { $computer } that would be deleted, and you haven’t confirmed that yet. So this part’s data wasn’t deleted.
    }
    .help = Look at what would be deleted, and confirm it if you don’t need any of it any more.
