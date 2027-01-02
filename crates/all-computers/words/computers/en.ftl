### The parts of CortexKit on all of a person’s computers, in Alfonso on a computer and on a phone. CortexKit runs on each computer and consists of about twenty parts, such as “Service Connections”, each with a version of its own. “It” is always the computer whose name stands beside or above the sentence. The names of parts stay in English and are never changed.

## The page with all computers side by side: one column for each computer, one row for each part. On a phone each computer has a page of its own.

# Small, below a computer’s name: everything on it runs and is well.
healthy = Healthy
# In the same place: so many parts of CortexKit on this computer need the person to look at them. The column is narrow.
need_attention = { $count ->
    [one] { NUMBER($count) } needs attention
   *[other] { NUMBER($count) } need attention
}
# In the same place: the computer is off or can’t be reached. Everything below it is what was known last. $at is a time, or a day with a time.
off_as_of = Off, as of { $at }
# The same when nobody knows since when. Also on the page with the updates.
off = Off
# In the same place, for a computer that can’t say anything about its parts yet.
too_old = Its CortexKit is too old to show its parts here.
# In the same place: the person hasn’t allowed this device, for example this phone, to see that computer’s parts.
refused = Doesn’t show its parts to this device.
# In a cell, in place of a version: this part comes along with another one and has no version of its own. $parts is the name of that other part, or of several.
with = With { $parts }
# In a cell: this part isn’t installed on this computer.
missing = –
# In a cell, in place of a version: nobody can say which version is there.
version_unknown = Unknown
# In place of a missing name.
unnamed_computer = Unnamed computer

## A phone. It shows one computer at a time.

# Small, below a computer’s name in the list of computers, and below the version of its CortexKit: so many parts of CortexKit need the person to look at them.
parts_need_attention = { $count ->
    [one] { NUMBER($count) } part needs attention
   *[other] { NUMBER($count) } parts need attention
}
# Small, below the version of a computer’s CortexKit: so many of its parts have an older version than on another computer. $computer is the name of that other computer.
older_than_on = { $computer ->
    [unnamed] { $count ->
        [one] { NUMBER($count) } older than on another computer
       *[other] { NUMBER($count) } older than on another computer
    }
   *[other] { $count ->
        [one] { NUMBER($count) } older than on { $computer }
       *[other] { NUMBER($count) } older than on { $computer }
    }
}
# The same when no single computer has the newest version of all these parts.
older_than_on_others = { $count ->
    [one] { NUMBER($count) } older than on your other computers
   *[other] { NUMBER($count) } older than on your other computers
}
# In a computer’s list of parts, beside a part: the version there, and the newest one on any of the person’s computers.
version_and_newest = { $version }, newest { $newest }
# Below a part that should run and doesn’t. “It” is the part.
not_running = It isn’t running.

## Updates. The upper list has one row for each computer, the lower one a row for each part that has an update.

# At the end of a part’s row: from which version to which. $from is the oldest one on any computer.
from_to = { $from } → { $to }
# The same when nobody knows the old version.
only_to = { $to }
# Small, in a part’s row when the computers have different versions of it: “Oak server has 0.1.20, Willow 0.1.18.” This is the beginning, for the first computer. Without a full stop it also stands by itself, small, below a part that is older here: “Birch has 0.1.21”.
others_first = { $computer ->
    [unnamed] An unnamed computer has { $version }
   *[other] { $computer } has { $version }
}
# The same sentence goes on with one more computer. $before is everything up to here.
others_next = { $computer ->
    [unnamed] { $before }, an unnamed computer { $version }
   *[other] { $before }, { $computer } { $version }
}
# The end of the same sentence. $before is everything up to here.
others_end = { $before }.
# Small, in a part’s row, in place of what its new version brings: this part is released together with another one, and the notes of both stand in the row of that one. $part is its name, always “CortexKit” today.
comes_with = Released with { $part }.
# The last row below what the new versions of a part bring: some older versions changed something, too, and nobody can say here what. “Notes” are release notes.
older_notes_missing = Older notes aren’t available.
# In a computer’s row, and on a phone below a computer’s name: how many updates it has.
updates = { $count ->
    [one] { NUMBER($count) } update
   *[other] { NUMBER($count) } updates
}
# In a computer’s row: there’s nothing to update.
up_to_date = Up to date
# In the row of a computer that’s off: so many updates were waiting for it when it was on last.
off_updates = { $count ->
    [one] Off. { NUMBER($count) } update when it’s on
   *[other] Off. { NUMBER($count) } updates when it’s on
}
# In a computer’s row: it doesn’t say enough about its updates.
updates_unknown = It isn’t known whether it has updates.
# In a computer’s row: the person has switched off, on that computer, that this device updates it.
switched_off = { $computer ->
    [unnamed] Updates from here are switched off on that computer.
   *[other] Updates from here are switched off on { $computer }.
}
# In a computer’s row: that computer has to learn first that this device may confirm something for the person. Also when it refuses an update for that reason.
doesnt_count = { $computer ->
    [unnamed] That computer doesn’t count what you confirm here yet.
   *[other] { $computer } doesn’t count what you confirm here yet.
}
# In a computer’s row: that computer always asks the person itself, on its own screen. “Verify it’s you” is the title of that window.
asks_there = It asks “Verify it’s you” on its own screen. Start the update there.
# In a computer’s row: why it can’t be updated now.
no_room = Its disk has no room for the backup before the update.
# In a computer’s row. “Setup” is the program that installs CortexKit. Somebody has to finish it in front of that computer.
unfinished = An earlier update or Setup has to be finished there first.
# In a computer’s row: it looks for updates by itself, and hasn’t come to an end with that.
not_checked = It hasn’t finished checking for updates yet.
# In a computer’s row, before the person confirms an update: the computer would refuse it, because it couldn’t tell how old it is.
clocks_differ = Its clock and this device’s differ too much. Check the time on both.
# In a computer’s row, also after the person confirmed the update: that computer can’t start it for another device.
start_there = The update couldn’t be started from here. Start it there.
# In a computer’s row, for a reason that this version of Alfonso doesn’t know. What the computer itself says about it may stand below, in English.
not_from_here = It can’t be updated from here at the moment.

# In a computer’s row, while it’s updated.
updating = Updating…
# While it fetches the new versions. $percent is a number from 0 to 100.
downloading = Downloading, { $percent }%
# The same while nobody knows how much has arrived.
downloading_some = Downloading…
# While it makes the backup that comes before each update.
backing_up = Backing up…
installing = Installing…
restarting = Restarting…
# After the restart it looks whether everything works.
checking = Checking…

## Headings and rows of these pages.

# The page with the updates, and the row that leads to it.
updates_heading = Updates
# Above the list of the person’s computers.
your_computers = Your computers
# Above the list of what the updates bring.
whats_new = What’s new
# On the page of one computer, above those of its parts that have an older version than on another computer.
older_heading = Older than on another computer
# Below that, above all other parts.
other_parts = Other parts
# At the top of the same page, above the parts that need the person to look at them.
needs_attention_heading = Needs attention
# Small, in the row that leads to the updates: for which computers there are some. $computers is the names of one to three computers.
for_computers = For { $computers }
# The same for more computers, or if one of them has no name.
for_count = { $count ->
    [one] For { NUMBER($count) } computer
   *[other] For { NUMBER($count) } computers
}
# Small, below the name CortexKit: on which computer it is.
on_computer = { $computer ->
    [unnamed] on an unnamed computer
   *[other] on { $computer }
}

## The window in which the person updates several computers, one after the other, with one confirmation.

# A button. It opens the window.
update_all = Update all computers…
# The title of the window.
update_all_title = Update all computers?
# The button in place of “Update all computers…” if only one computer can be updated.
open_one = { $computer ->
    [unnamed] Update the computer…
   *[other] Update { $computer }…
}
# The title of the window that this button opens.
open_one_title = { $computer ->
    [unnamed] Update the computer?
   *[other] Update { $computer }?
}
# Below the title, when only this computer is ticked.
what_happens_on_one = { $computer ->
    [unnamed] Fonsos on the computer stop for about a minute, then go on by themselves.
   *[other] Fonsos on { $computer } stop for about a minute, then go on by themselves.
}
# Below the title: what happens to the Fonsos, the person’s long-lived AI partners.
what_happens = Fonsos on each computer stop for about a minute, then go on by themselves.
# The same with a second sentence, when several computers are ticked.
what_happens_in_turn = Fonsos on each computer stop for about a minute, then go on by themselves. The computers go one after the other.
# The same on a computer. $computer is the one that the person sits at. Alfonso is the app that shows the window, and its update is a part of that.
what_happens_here_last = { $computer ->
    [unnamed] Fonsos on each computer stop for about a minute, then go on by themselves. This computer comes last, because Alfonso restarts with it.
   *[other] Fonsos on each computer stop for about a minute, then go on by themselves. { $computer } comes last, because Alfonso restarts with it.
}
# The button that begins the updates: so many computers are ticked.
update_some = { $count ->
    [one] Update { NUMBER($count) } computer
   *[other] Update { NUMBER($count) } computers
}
# The same button when one is ticked. Also the button below the question whether this one is updated all the same.
update_one = { $computer ->
    [unnamed] Update the computer
   *[other] Update { $computer }
}
# The title of the window while the computers are updated.
updating_computers = Updating your computers
# Below that, on a computer.
may_close_window = You can close this window. The updates go on.
# Below that, on a phone. The update that is under way goes on without the phone, and only the phone starts the next one.
may_close_app = You can close Alfonso. Open it again for the next computer.
# A button below the lines, while one computer is being updated and others would follow. After it was pressed, that one is finished, and the others aren’t updated. $computer: the one that is being updated.
stop_after = { $computer ->
    [unnamed] Stop after this computer
   *[other] Stop after { $computer }
}
# In the place of “You can close this window.” after that button was pressed, until $computer is finished. $count: how many computers aren’t updated.
stops_after = { $computer ->
    [unnamed] This computer is finished first.
   *[other] { $computer } is finished first.
} { $count ->
    [one] The other one stays as it is.
   *[other] The others stay as they are.
}

## One line for each computer in that window. The computer’s name stands in front of it or above it.

# This computer’s turn comes after that of the other one.
waits_for = { $computer ->
    [unnamed] Waits for another computer
   *[other] Waits for { $computer }
}
# Its update begins at this moment.
starting = Starting…
# The connection was lost during the update and hasn’t come back. $at is a time, or a day with a time.
away_since = { $computer ->
    [unnamed] The computer hasn’t come back since { $at }.
   *[other] { $computer } hasn’t come back since { $at }.
}
# The same when nobody knows since when. Also the beginning of a question, see “all_the_same”.
away = { $computer ->
    [unnamed] The computer hasn’t come back yet.
   *[other] { $computer } hasn’t come back yet.
}
updated = Updated
# The update is done, and these parts of CortexKit ran before it and don’t now. $parts is their names, $count how many they are.
updated_not_running = { $count ->
    [one] Updated, but { $parts } doesn’t run there.
   *[other] Updated, but { $parts } don’t run there.
}
# The same for parts that run and have a problem.
updated_need_attention = { $count ->
    [one] Updated, but { $parts } needs attention there.
   *[other] Updated, but { $parts } need attention there.
}
# The update failed, and everything on that computer is as before.
nothing_changed = Didn’t work. Nothing changed there.
# The update failed or was cut off, and something may be half done. The person has to look on that computer.
not_finished = Didn’t finish. Look at it there.
# Some parts are updated, others still have their old version, and nothing is worse than before. Starting the update again finishes the rest.
not_finished_yet = Not finished yet. Start the update once more.
# The computer is off, so it can’t be updated now. Also in the window before, for a computer that can’t be ticked.
off_now = Off now. Update it when it’s on.
# Somebody started another update on that computer, or from another device.
busy = Another update is under way there.
# In the window before, below a computer that can be ticked: somebody has to say yes on that computer itself as well, because this device is new to it.
asks_first = You have to allow this device on that computer, too.
# The computer has asked on its own screen whether this device may confirm something there. Its update begins after a yes there. Nothing has to be
# done here meanwhile.
allow_there = { $computer ->
    [unnamed] Allow this device on the computer first. The question is on its screen now.
   *[other] Allow this device on { $computer } first. The question is on its screen now.
}
# It’s connected and was told to start its update many times, and nothing has begun. Also the beginning of a question, see “all_the_same”.
doesnt_start = { $computer ->
    [unnamed] The computer hasn’t started its update yet.
   *[other] { $computer } hasn’t started its update yet.
}
# It wasn’t its turn in time, or something else came in between.
not_started = Not started.

## A question in that window. One computer isn’t well after its update, and the next ones wait because of it.

# The beginning of the question, for a computer on which parts of CortexKit don’t run any more. $parts is their names, $count how many they are.
but_not_running = { $computer ->
    [unnamed] { $count ->
        [one] The computer is updated, but { $parts } doesn’t run there.
       *[other] The computer is updated, but { $parts } don’t run there.
    }
   *[other] { $count ->
        [one] { $computer } is updated, but { $parts } doesn’t run there.
       *[other] { $computer } is updated, but { $parts } don’t run there.
    }
}
# The same for parts that run and have a problem.
but_need_attention = { $computer ->
    [unnamed] { $count ->
        [one] The computer is updated, but { $parts } needs attention there.
       *[other] The computer is updated, but { $parts } need attention there.
    }
   *[other] { $count ->
        [one] { $computer } is updated, but { $parts } needs attention there.
       *[other] { $computer } is updated, but { $parts } need attention there.
    }
}
# The same for a computer whose update failed or was cut off.
didnt_finish = { $computer ->
    [unnamed] The computer didn’t finish its update.
   *[other] { $computer } didn’t finish its update.
}
# The whole question. $before is one of the sentences above, about the computer that isn’t well. $computer is the next one.
all_the_same = { $computer ->
    [unnamed] { $before } Update the next computer all the same?
   *[other] { $before } Update { $computer } all the same?
}

## The person has to confirm once more. $computers is the names of one to three computers; for more, or for one without a name, there is a sentence with their number.

# A confirmation counts for two hours, and these computers didn’t get their turn in that time.
again_too_late = More time has passed than one confirmation allows. Confirm once more for { $computers }.
again_too_late_count = { $count ->
    [one] More time has passed than one confirmation allows. Confirm once more for { NUMBER($count) } computer.
   *[other] More time has passed than one confirmation allows. Confirm once more for { NUMBER($count) } computers.
}
# The computers have found other updates than the ones that the person confirmed.
again_changed = The updates have changed. Confirm once more for { $computers }.
again_changed_count = { $count ->
    [one] The updates have changed. Confirm once more for { NUMBER($count) } computer.
   *[other] The updates have changed. Confirm once more for { NUMBER($count) } computers.
}
# For any other reason.
again = Confirm once more for { $computers }.
again_count = { $count ->
    [one] Confirm once more for { NUMBER($count) } computer.
   *[other] Confirm once more for { NUMBER($count) } computers.
}

## A computer refuses the update that the person has just confirmed.

# It has found other updates in the meantime.
refused_changed = { $computer ->
    [unnamed] The computer has different updates now. Look at them and confirm once more.
   *[other] { $computer } has different updates now. Look at them and confirm once more.
}
refused_too_late = More time has passed than one confirmation allows. Confirm once more.
# The time on one of the two is wrong, so the computer can’t tell how old the confirmation is.
refused_clocks = { $computer ->
    [unnamed] The clocks of this device and the computer differ too much. Check the time on both, then confirm once more.
   *[other] The clocks of this device and { $computer } differ too much. Check the time on both, then confirm once more.
}
refused_not_kept = { $computer ->
    [unnamed] The computer doesn’t have your confirmation any more. Confirm once more.
   *[other] { $computer } doesn’t have your confirmation any more. Confirm once more.
}
# It couldn’t read or check what this device sent as the person’s confirmation.
refused_not_valid = { $computer ->
    [unnamed] The computer couldn’t accept your confirmation, so it wasn’t updated.
   *[other] { $computer } couldn’t accept your confirmation, so it wasn’t updated.
}
# In the list of Fonsos on a phone, below the Fonso's name. The computer was removed from the person's account, and the Fonso does nothing there
# until somebody lets it work again. It isn't Sleep, which a person chooses for a Fonso. Say that it doesn't work there for now, and no word for
# sleeping or for switching off.
rests_on = { $computer ->
        [unnamed] Resting for now
       *[other] Resting on { $computer }
    }
# The same Fonso, in its empty chat. “Computers” is a page of Alfonso on that computer, with the button that lets its Fonsos work again.
rests_removed = { $computer ->
        [unnamed] This Fonso rests on a computer that was removed from your account.
       *[other] This Fonso rests on { $computer }, because that computer was removed from your account.
    }
rests_open_there = To let it work again, open Computers in Alfonso there.
# The same for a reason that this version doesn't know.
rests_for_now = { $computer ->
        [unnamed] This Fonso rests for now.
       *[other] This Fonso rests on { $computer } for now.
    }
# The five below stand on the page “Computers” of a computer that was removed from the person's account, on that computer itself. Its Fonsos do
# nothing there until the person decides. They may work on another computer already, so nobody may think that they are lost. “It” is the Fonso.
removed_here = This computer was removed from your account
rest_here_one = { $fonso ->
        [unnamed] This computer’s Fonso may work on another computer now, so it and its automations rest here. Messages to it wait. Add this computer again, and it goes on by itself.
       *[other] { $fonso } may work on another computer now, so it and its automations rest here. Messages to it wait. Add this computer again, and it goes on by itself.
    }
rest_here_several = Its { $count } Fonsos may work on another computer now, so they and their automations rest here. Messages to them wait. Add this computer again, and they go on by themselves.
add_again = Add this computer…
# A button. Afterwards they work on this computer again, without adding it to the account.
let_one_work = Let it work here
let_several_work = Let them work here
# Below that button, for one Fonso and for several. The danger is that the same Fonso then works on two computers.
only_if_one = Let it work here only if no other computer has it. Otherwise two would work at the same time.
only_if_several = Let them work here only if no other computer has them. Otherwise two of each would work at the same time.
# In the list of Fonsos on that computer, and what the mouse shows over it.
rests_here = Resting
rests_here_because = Rests here, because this computer was removed from your account.
# In the chat of such a Fonso on that computer, above the field for a message. The button leads to the page “Computers”.
rests_here_in_chat = { $fonso ->
        [unnamed] This Fonso rests here, because this computer was removed from your account. Your messages wait.
       *[other] { $fonso } rests here, because this computer was removed from your account. Your messages wait.
    }
open_computers = Open Computers
# Below a message that the person wrote to it.
waits_while_resting = { $fonso ->
        [unnamed] Waits. This Fonso rests here.
       *[other] Waits. { $fonso } rests here.
    }
