# $lost is the computer in the backup, not the one being restored.
running_named = Bringing back { $lost }
running_day = Restoring a backup from { DAY($day) }
running = Bringing back a computer
interrupted = The restore was interrupted
undoing = Undoing the restore
undo_interrupted = Undo was interrupted
spending_stopped = This computer already has spending records
spending_advice = Use a computer with no spending history. Alfonso can’t combine the two histories.
download_stopped = The restore stopped during the download
stopped = The restore stopped
partial = Only part of the backup was restored
expired = The restore expired
undone = The restore was undone
done_named = { $lost } is back
done_day = Restored from the backup of { DAY($day) }
done = The restore is complete
unknown = Restore status

goes_on = It goes on by itself.
starts_again = { $computer ->
     [here] It goes on when this computer starts again.
     [unnamed] It goes on when this computer starts again.
    *[other] It goes on when { $computer } starts again.
    }
go_on_in_alfonso = { $computer ->
     [here] You can go on with it in Alfonso on this computer.
     [unnamed] You can go on with it in Alfonso on this computer.
    *[other] You can go on with it in Alfonso on { $computer }.
    }
unchanged = Nothing changed.
lost_removed = { $lost } has already left your account.

chats = { $computer ->
     [here] You can’t write in this computer’s chats until it’s done.
     [unnamed] You can’t write in this computer’s chats until it’s done.
    *[other] You can’t write in { $computer }’s chats until it’s done.
    }
unknown_part = Part of the backup
waiting = Waiting
downloading = Downloading
ready = Ready
placing = Being put back
back = Back
left_out = Left out
as_before = As before
bytes = { $done } of { $total }

checklist = What’s left to do
tick_not_sent = Your checklist change wasn’t sent.
tick_refused = The computer didn’t accept your checklist change.
tick_uncertain = Your checklist change may have reached the computer.
list_label = Being brought back
