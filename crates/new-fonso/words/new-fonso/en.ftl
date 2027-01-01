# Making a new Fonso, one of the person’s AI partners. The person picks a workspace, which is a group of projects, then a project in it, and then fills in a form. Each step is a list with a search field above it. Nothing is made before the last button of the form.

# What stands around the lists.
# The command that opens the first list. The dots say that questions follow.
start = New Fonso…
# Small, below that command.
start_detail = Pick a workspace and a project, then hire
# On a computer: the heading in the list of all commands above those that make something new.
create = Create
# The title over all of these steps, also read aloud as the name of the lists.
new_fonso = New Fonso
# The title of the system’s window in which the person chooses the folder of a new project.
choose_folder = Choose a project folder
# On a computer, at the bottom of a list beside a picture of the Return key: takes the marked row.
pick = Pick
# On a computer, at the bottom of a list beside a picture of the Esc key: goes back one step.
back = Back
# The title of a later step: a workspace or project that isn’t there yet and will be made with the last button. $name is its name.
made_new = { $name } (new)

# Above a list.
# In the empty search field over the workspaces.
pick_workspace = Pick a workspace, or type a new one’s name
# In the empty search field over the projects of a workspace.
pick_project = Pick a project, or type a new one’s name
# In the empty search field over the workspaces, where no new one can be made.
pick_listed_workspace = Pick a workspace
# In the empty search field over projects, where no new one can be made.
pick_listed_project = Pick a project
# A question over the workspaces, for a project that belongs to none yet. $project is its name.
which_workspace = { $project ->
    [unnamed] Which workspace should this project go into?
   *[other] Which workspace should { $project } go into?
}
# In place of the list while it’s read.
reading_workspaces = Reading the workspaces…
workspaces_unread = The workspaces can’t be read right now.
reading_projects = Reading the projects…
projects_unread = The projects can’t be read right now.

# The rows of the workspaces.
# The row that leads to the projects that belong to no workspace. Also the title of that list.
no_workspace = No workspace
# In place of a missing name.
unnamed_workspace = Unnamed workspace
unnamed_project = Unnamed project
# Small, below a workspace: how many projects it has. Also the heading over the projects of one.
project_count = { $count ->
    [one] { NUMBER($count) } project
   *[other] { NUMBER($count) } projects
}
# Small, below a workspace: how many Fonsos work in it.
fonso_count = { $count ->
    [one] { NUMBER($count) } Fonso
   *[other] { NUMBER($count) } Fonsos
}
# Joins the two before: “2 projects · 3 Fonsos”.
counts = { $projects } · { $fonsos }
# Small, below a workspace, only when two have the same name. $names is who works in it, and $counts are the numbers as above: “Reedling · 2 projects · 3 Fonsos”.
known_by = { $names } · { $counts }
# The last row while nothing is typed. The person then types a name into the search field.
new_workspace = New workspace…
# Small, below “New workspace…”, “New project without a folder…” and “New project…”.
type_name = Type its name
# The last row while something is typed that no workspace is called. $name is what is typed.
create_workspace = Create workspace “{ $name }”
# Small, below that row: what the next step is.
first_project_next = Next, make its first project
# Small, below the same row, when the new workspace is for a project that’s already there. $project is its name.
first_project_is = { $project ->
    [unnamed] This project will be its first
   *[other] Its first project is { $project }
}

# The rows of the projects.
# The first row, for a Fonso that isn’t meant to work on one project.
no_project = No project
# Small, below that row.
no_project_detail = For work that doesn’t belong to a project
# Nobody sees this. It’s another word for that row that a person may type into the search.
no_project_search = none
# The heading over the projects of a workspace. In an app with the row “No project” it stands there only during a search. Otherwise it’s their number, such as “38 projects”.
projects = Projects

# A heading over the projects of all other workspaces, below those of the one that the form has now.
other_projects = Other projects
# Small, below a project that no Fonso leads yet.
becomes_head = No head yet: the new Fonso becomes its head
# Small, below a project that a Fonso leads. $head is that Fonso. The new one will report to it.
joins_head = { $head ->
    [unnamed] Has a head: the new Fonso joins under it
   *[other] Has a head: the new Fonso joins under { $head }
}
# Small, below a project in a list of the projects of all workspaces, when another one there has the same name. Nobody knows yet who leads it. $workspace is the name of its workspace, missing when it belongs to none.
in_workspace = { $workspace ->
    [missing] In no workspace
   *[other] In { $workspace }
}
# The same for a project that no Fonso leads yet.
in_workspace_becomes_head = { $workspace ->
    [missing] In no workspace, no head yet: the new Fonso becomes its head
   *[other] In { $workspace }, no head yet: the new Fonso becomes its head
}
# The same for a project that a Fonso leads. $head is that Fonso.
in_workspace_joins_head = { $workspace ->
    [missing] { $head ->
        [unnamed] In no workspace, has a head: the new Fonso joins under it
       *[other] In no workspace, has a head: the new Fonso joins under { $head }
    }
   *[other] { $head ->
        [unnamed] In { $workspace }, has a head: the new Fonso joins under it
       *[other] In { $workspace }, has a head: the new Fonso joins under { $head }
    }
}
# A row that lets the person choose a folder on the computer. The new project is called like the folder.
from_folder = New project from a folder…
# Small, below that row.
opens_folder_picker = Opens the folder picker
# A row while nothing is typed, below the one before. The person then types a name into the search field.
without_folder = New project without a folder…
# The same row in an app in which no folder can be chosen, such as on a phone.
new_project = New project…
# The last row while something is typed that no project here is called. $name is what is typed.
create_project = Create project “{ $name }”
# Small, below that row: what a project without a folder is good for.
without_folder_detail = No folder: for work that isn’t code or files
# The heading over the one row below it.
workspace = Workspace
# A row for a Fonso that leads the whole workspace and not one project. $workspace is the name of the workspace.
workspace_head = { $workspace ->
    [unnamed] Head of the workspace
   *[other] Head of { $workspace }
}
# Small, below that row: what such a Fonso does. “You” is the person.
leads = { $workspace ->
    [unnamed] Leads every project in this workspace, reports to you
   *[other] Leads every project in { $workspace }, reports to you
}

# The row for a project on another computer. It leads to the page on which projects are made.
another_computer = On another computer…
# Small, below that row, when there’s only one other computer. $computer is its name.
project_on_computer = Make the project on { $computer } first
# The same when there are several, or when the name of the one isn’t known.
project_on_other_computers = Make the project on one of your other computers first
# Nobody sees this. It’s another word for such a computer that a person may type into the search.
another_computer_search = server

# Making the project, with the last button of the form. All of this happens before the Fonso is hired.

# Small, below the rows of the form while “No project” is chosen. The last press makes a project for the Fonso all the same, and the person should know that before. $name is the Fonso’s name.
own_project = { $name } gets a project of its own, with the same name.
# The same while the form has no name yet.
own_project_unnamed = It gets a project of its own, with the same name.
# While the computer makes it. The second when a new workspace is made together with it.
making_project = Making the project…
making_both = Making the workspace and the project…
# Below the field, or at the row of the project: another one is called that already. $name is the name.
project_taken = There’s already a project called “{ $name }”. Pick it, or choose another name.
# The same for the workspace.
workspace_taken = There’s already a workspace called “{ $name }”. Pick it, or choose another name.
# The person chose “No project”. Behind it the computer makes a project that is called like the new Fonso, and that name is taken. $name is the name.
no_project_taken = A project called “{ $name }” is already there. Give the Fonso another name, or pick a project.
# The same choice, and the Fonso’s name is too long for a project.
no_project_too_long = A project’s name can have at most { $count } characters. Give the Fonso a shorter name, or pick a project.
# At the row of the workspace: it was removed while the form was open.
workspace_gone = This workspace isn’t there any more. Pick another one.
# The computer didn’t accept the name of a new project or workspace.
name_characters = This name has characters that can’t be used.
# The answer got lost. Trying again can’t make a second one.
maybe_made = It isn’t known whether the project was made. Try again: it won’t be made twice.
# The person was asked whether it’s them, and that failed or was closed.
not_made = You weren’t verified. Nothing was made.
# Above the reason why the hire didn’t work. $name is the new project.
made_not_hired = The project “{ $name }” is there now, but nobody has been hired yet.
