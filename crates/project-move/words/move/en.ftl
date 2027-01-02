# The page of a project on a phone or a computer. There the person moves the project into another workspace, which is a group of projects. The project stays on its computer.
# $project is the name of a project, $workspace, $from and $to are names of workspaces, and $fonso and $supervisor are names of Fonsos, the person’s AI partners. None of them can take an ending.

# The row on the page, and the list behind it.
# The name of the row in which the project’s workspace stands. Also the title of the list.
workspace = Workspace
# The button in that row. It opens the list.
change = Change
# In the row, in place of a name: the project belongs to no workspace.
no_workspace = No workspace
# In the row and in the list, in place of a name in which nothing can be seen.
unnamed_workspace = Unnamed workspace
# Small, above the list of all workspaces. First on which computer all of this is, then what the person does here.
choose = { $computer ->
    [here] { $project ->
        [unnamed] On this computer. Choose where this project belongs.
       *[other] On this computer. Choose where { $project } belongs.
    }
    [unnamed] { $project ->
        [unnamed] On that computer. Choose where this project belongs.
       *[other] On that computer. Choose where { $project } belongs.
    }
   *[other] { $project ->
        [unnamed] On { $computer }. Choose where this project belongs.
       *[other] On { $computer }. Choose where { $project } belongs.
    }
}
# Small, below a workspace: how many projects it has.
project_count = { $count ->
    [one] { NUMBER($count) } project
   *[other] { NUMBER($count) } projects
}
# The same when two workspaces have the same name: “2 projects: Bakery, Harbour walk”. $count is the text above, and $names is the names of these projects with commas between them.
known_by = { $count }: { $names }
# The same when there are more projects than these: “4 projects: Bakery, Harbour walk, …”.
known_by_more = { $count }: { $names }, …

# The sheet after a tap on a workspace. Nothing has been moved yet.
# Its title.
title = { $project ->
    [unnamed] { $workspace ->
        [unnamed] Move this project into that workspace?
       *[other] Move this project into { $workspace }?
    }
   *[other] { $workspace ->
        [unnamed] Move { $project } into that workspace?
       *[other] Move { $project } into { $workspace }?
    }
}
# The first paragraph when no Fonso works in the project. “Its” is the project’s. Memories are what the Fonsos have noted down about it.
stays = Its folders and its own memories stay with it.
# The same when Fonsos work in it. $fonsos is their names: “Juniper”, “Juniper and Wren”, or “Juniper, Wren, Maple and 2 more”. $count is how many they are, for the form of the word.
comes_along = { $count ->
    [one] { $fonsos } comes along. Its folders and its own memories stay with it.
   *[other] { $fonsos } come along. Its folders and its own memories stay with it.
}
# The same when none of them has a name that can be seen.
some_come_along = { $count ->
    [one] { NUMBER($count) } Fonso comes along. Its folders and its own memories stay with it.
   *[other] { NUMBER($count) } Fonsos come along. Its folders and its own memories stay with it.
}
# The second paragraph. A workspace has rules and memories that count for all of its projects. $from is where the project is now, and $to is where it goes.
shares = { $from ->
    [unnamed] { $to ->
        [unnamed] Rules and memories that all of the old workspace shares stay there. From now on, those of the new one count.
       *[other] Rules and memories that all of the old workspace shares stay there. From now on, those of { $to } count.
    }
   *[other] { $to ->
        [unnamed] Rules and memories that all of { $from } shares stay there. From now on, those of the new workspace count.
       *[other] Rules and memories that all of { $from } shares stay there. From now on, those of { $to } count.
    }
}
# The same for a project that belongs to no workspace yet.
shares_first = { $to ->
    [unnamed] From now on, the rules and memories that all of the new workspace shares count.
   *[other] From now on, the rules and memories that all of { $to } shares count.
}
# A paragraph for each of the first two: “reports to” as in a company. $fonso moves with the project and $supervisor doesn’t. $workspace is where $supervisor is, missing when that’s none. “You” is the person.
ends = { $workspace ->
    [missing] { $fonso } reports to { $supervisor }. That ends with the move, and { $fonso } then reports to you.
   *[other] { $fonso } reports to { $supervisor } in { $workspace }. That ends with the move, and { $fonso } then reports to you.
}
# Below these two: how many others there are.
more_end = { $count ->
    [one] { NUMBER($count) } more Fonso reports to somebody who stays behind. That ends too, and that Fonso then reports to you.
   *[other] { NUMBER($count) } more Fonsos report to somebody who stays behind. That ends too, and they then report to you.
}
# In place of all three, when no names of them can be seen.
some_end = { $count ->
    [one] { NUMBER($count) } Fonso reports to somebody who stays behind. That ends with the move, and that Fonso then reports to you.
   *[other] { NUMBER($count) } Fonsos report to somebody who stays behind. That ends with the move, and they then report to you.
}
# The button that moves the project. Beside it is the sign of the check, because the computer then asks the person to verify that it’s them.
move_now = Move
# The button below it. Nothing is changed then.
cancel = Cancel
# The button of a sheet on which there’s nothing more to decide.
close = Close
# The button that reads anew what the move would do, or that sends the same move once more when its answer got lost.
try_again = Try again

# The same sheet when something is different.
# Above the sentences: the computer refused the last press, and below it now stands how it is today.
changed = Something has changed in the meantime. Look at it again.
# The computer didn’t say what the move would do. Nothing was moved.
unread = It can’t be read right now what the move would change.
# The person’s computers keep a common record of what belongs where. Right now it can’t be written.
cant_agree = Your computers can’t agree on it right now. Nothing was moved. Try again in a moment.
# Somebody has removed the project.
gone = This project isn’t there any more.
# Somebody has removed the workspace since the list was read.
workspace_gone = This workspace isn’t there any more. Pick another one.
# “This device” is the phone or the computer that shows this. $computer is where the project is.
not_permitted = { $computer ->
    [here] This device may not move projects on this computer.
    [unnamed] This device may not move projects on that computer.
   *[other] This device may not move projects on { $computer }.
}
# The computer refused and didn’t say why, or the request couldn’t leave this device. “It” is the project.
not_moved = It couldn’t be moved.
# No answer came, and the list of projects doesn’t show the move either. Below it is “Try again”, which can’t move it twice.
not_known = It isn’t known yet whether it was moved.
