# The person selected the new location of a project folder, but the chats could not follow it.
agent_coordination_not_running = Wait for Agent Coordination to start
    .help = Then select the project’s new folder again.

agent_coordination_too_old = Update Agent Coordination first
    .help = Then select the project’s new folder again.

agents_and_projects_too_old = Update Fonsos and Projects first
    .help = Then select the project’s new folder again.

# A row of "What's left to do" after a backup was brought back, so the first text is a title that says what to do. "Take over": from then on the
# Fonsos live on this computer. Usually this happens by itself. This backup doesn't say which computer it's from, and nobody may guess one.
# "Computers" is the page of the app with the person's computers.
fonsos_not_taken_over = Take over the Fonsos from the backup
    .help = The backup doesn’t say which computer it’s from, so they weren’t taken over automatically. You can do it under Computers.

# A row of “What’s left to do”, or the answer when a restore can’t begin yet: a title that says what to do. The lost computer was in sync with others
# of the person. The computer that gets the backup has to be connected with one of them first.
# $computer is the one of these others that it has to be connected with. Older versions don’t send it; then any of them will do.
connect_first = { $computer ->
        [missing] Connect the computer with one of your others first
       *[other] Connect the computer with { $computer } first
    }
    .help = { $computer ->
        [missing] The lost computer was in sync with others of yours. The computer on which you want to restore the backup has to be connected with one of them. Connect the two, then start the restore again.
       *[other] The lost computer was in sync with others of yours. The computer on which you want to restore the backup has to be connected with { $computer }. Connect the two, then start the restore again.
    }

# The restore was refused and changed nothing. The computer is in sync with others that the lost one never knew, so the backup can’t take its place.
other_group = This backup can’t be restored on a computer that’s already in sync with others.
    .help = Restore it on a computer that isn’t in sync with any other.

# A row of “What’s left to do” after a restore, so the first text is a title. Nothing is wrong: who lives where is settled by the main computer.
fonsos_waiting_for_fleet = Wait until your main computer can be reached
    .help = Then the Fonsos of the lost computer come back by themselves. If the main computer is off, turn it on.

# A row of “What’s left to do” after a restore, so the first text is a title. The Fonsos of these projects are back, but the folders with the
# projects’ files were on the lost computer. $projects is the names of one or more projects; a long list is cut, as in “A, B and 3 more”. $count
# is how many there are. $computer is the computer that got the backup. It may not be the one on which this is read.
projects_need_folder = { $projects ->
        [one] Choose a folder for the project { $projects }
       *[other] Choose folders for the projects { $projects }
    }
    .help = { $projects ->
        [one] { $computer ->
                [here] Its folder was on the lost computer. Choose where the project’s files are on this computer. If they aren’t there yet, first get them from where you keep them.
                [unnamed] Its folder was on the lost computer. Choose where the project’s files are on the computer where the backup was restored. If they aren’t there yet, first get them from where you keep them.
               *[other] Its folder was on the lost computer. Choose where the project’s files are on { $computer }. If they aren’t there yet, first get them from where you keep them.
            }
       *[other] { $computer ->
                [here] Their folders were on the lost computer. Choose where the files of each project are on this computer. If they aren’t there yet, first get them from where you keep them.
                [unnamed] Their folders were on the lost computer. Choose where the files of each project are on the computer where the backup was restored. If they aren’t there yet, first get them from where you keep them.
               *[other] Their folders were on the lost computer. Choose where the files of each project are on { $computer }. If they aren’t there yet, first get them from where you keep them.
            }
    }

# The answer when the person chooses a new main computer and it’s too early. Each computer has its own copy of the permissions that the person
# gave for all computers, and they first make one out of these. $computers is a finished text with one or more names, such as “studio, attic”:
# the computers that haven’t finished.
recovery_open = You can’t choose a new main computer yet, because your computers are still bringing together the permissions that count for all of them. Computers that haven’t finished: { $computers }.
    .help = Wait until this is finished, then choose the new main computer.

# A Fonso’s move didn’t begin and it stays where it was. $part is the name of a part of CortexKit that isn’t there on the other computer, or doesn’t
# answer. $computer is that other computer. The service doesn’t say which of the two it is.
move_part_not_on_target = { $part } isn’t ready on { $computer }, and the Fonso needs it.
    .help = Check in Alfonso on { $computer } that it’s installed and running. Then move the Fonso again.

# A project couldn’t be moved to another workspace and stays where it was. Several of these three reasons can stand below each other. $workspace
# is the workspace it was to go to. $name is the name of a Fonso there and of one in the moving project. $project is the project of the Fonso that
# is there already; the service doesn’t always know it.
name_taken_in_workspace = { $project ->
        [missing] The workspace “{ $workspace }” already has a Fonso named { $name }.
       *[other] The workspace “{ $workspace }” already has a Fonso named { $name }, in the project “{ $project }”.
    }
    .help = A Fonso in the project that you want to move has the same name. Give one of the two another name, then move the project again.

# The same: “reports to” as in a company. $fonso would move with the project, and $supervisor, to whom it reports, wouldn’t. $workspace is where
# $supervisor is, not where the project was to go; the service doesn’t always know it.
reports_across_workspaces = { $workspace ->
        [missing] { $fonso } reports to { $supervisor }, who stays behind.
       *[other] { $fonso } reports to { $supervisor }, who stays in the workspace “{ $workspace }”.
    }
    .help = Both have to be in the same workspace. Change who { $fonso } reports to, then move the project again.

# It follows one or two sentences of the kind above and has no advice of its own, because theirs says what to do. $count is how many other Fonsos
# of the project there are for which the same is true.
more_reports_across_workspaces = { $count ->
        [0] More Fonsos report to somebody who stays behind.
        [one] One more Fonso reports to somebody who stays behind.
       *[other] { $count } more Fonsos report to somebody who stays behind.
    }

# The answer where somebody writes to a Fonso or starts work on a computer that was removed from the account. Its Fonsos may work on another computer
# by now, so nothing runs on the removed one until the person allows it there. The page “Computers” has the button for that.
# “Rest” here isn’t Sleep, which the person chooses for a Fonso and ends by waking it up. Use a word that nobody takes for that, and the same one in
# the next two sentences.
computer_removed = { $computer ->
        [here] This computer was removed from your account, so its Fonsos rest here for now.
        [unnamed] That computer was removed from your account, so its Fonsos rest there for now.
       *[other] { $computer } was removed from your account, so its Fonsos rest there for now.
    }
    .help = { $computer ->
        [here] They might already be working on another of your computers. If you want them to work here again, open the page “Computers” on this computer and allow it.
        [unnamed] They might already be working on another of your computers. If you want them to work on that computer again, open the page “Computers” there and allow it.
       *[other] They might already be working on another of your computers. If you want them to work on { $computer } again, open the page “Computers” there and allow it.
    }

# The person wanted to let the Fonsos of a removed computer work there again. Meanwhile somebody else did so, or the computer was removed once more.
rest_changed = { $computer ->
        [here] Something about this computer has changed since you opened the page “Computers”.
        [unnamed] Something about that computer has changed since you opened the page “Computers”.
       *[other] Something about { $computer } has changed since you opened the page “Computers”.
    }
    .help = { $computer ->
        [here] Open the page again and check whether the Fonsos still rest here. If they do, you can let them work again.
        [unnamed] Open the page again on that computer and check whether its Fonsos still rest. If they do, you can let them work again.
       *[other] Open the page again on { $computer } and check whether its Fonsos still rest. If they do, you can let them work again.
    }

# The person wanted to let the Fonsos of a computer work there again, but nothing keeps them from it.
not_resting = { $computer ->
        [here] The Fonsos on this computer aren’t resting.
        [unnamed] The Fonsos on that computer aren’t resting.
       *[other] The Fonsos on { $computer } aren’t resting.
    }
    .help = { $computer ->
        [here] You don’t need to allow them to work here again.
        [unnamed] You don’t need to allow them to work there again.
       *[other] You don’t need to allow them to work there again.
    }

# The computer is to be kept in sync with others of the person. For that it has to be known which Fonso works on which computer. Its former main
# computer had the answer, and no other computer knows it. $fonsos is one or more names; a long list is cut, as in “A, B and 3 more”.
join_residence_unknown = { $computer ->
        [here] { $fonsos ->
                [one] This computer can’t get in sync with your other computers, because it isn’t known on which computer this Fonso works: { $fonsos }.
               *[other] This computer can’t get in sync with your other computers, because it isn’t known on which computers these Fonsos work: { $fonsos }.
            }
        [unnamed] { $fonsos ->
                [one] That computer can’t get in sync with your other computers, because it isn’t known on which computer this Fonso works: { $fonsos }.
               *[other] That computer can’t get in sync with your other computers, because it isn’t known on which computers these Fonsos work: { $fonsos }.
            }
       *[other] { $fonsos ->
                [one] { $computer } can’t get in sync with your other computers, because it isn’t known on which computer this Fonso works: { $fonsos }.
               *[other] { $computer } can’t get in sync with your other computers, because it isn’t known on which computers these Fonsos work: { $fonsos }.
            }
    }
    .help = { $computer ->
        [here] The former main computer of this computer could tell, but it can’t be reached. If you still have it, turn it on and try again.
        [unnamed] The former main computer of that computer could tell, but it can’t be reached. If you still have it, turn it on and try again.
       *[other] The former main computer of { $computer } could tell, but it can’t be reached. If you still have it, turn it on and try again.
    }

# The database with the person’s Fonsos and projects came from another computer as a copy. Before it’s used here, this computer has to be connected with
# one of the computers that the database was in sync with, and none of them can be reached.
shared_list_not_reached = { $computer ->
        [here] The data about Fonsos and projects on this computer was copied from another computer. It can’t be used yet, because none of the computers that it was in sync with can be reached.
        [unnamed] The data about Fonsos and projects on that computer was copied from another computer. It can’t be used yet, because none of the computers that it was in sync with can be reached.
       *[other] The data about Fonsos and projects on { $computer } was copied from another computer. It can’t be used yet, because none of the computers that it was in sync with can be reached.
    }
    .help = { $computer ->
        [here] Turn one of them on and make sure that it’s connected with this computer. Nothing was changed.
        [unnamed] Turn one of them on and make sure that it’s connected with that computer. Nothing was changed.
       *[other] Turn one of them on and make sure that it’s connected with { $computer }. Nothing was changed.
    }

# The next seven are about themes: looks for the app Alfonso from the Catalog, with colors, a picture behind the page or a moving pattern. They're
# shown on a computer, on the page where the person chooses, installs or updates a theme. Use the same word for “theme” in all of them.
# The theme exists, but the Catalog has no version of it to offer, not yet or not any more. Nobody knows whether that will change, so don't promise it.
theme_not_listed = The Catalog doesn’t offer this theme at the moment.
    .help = Choose another theme, or try again later.

# CortexKit itself took this version out of the Catalog, for example because it used a picture that belongs to somebody else.
# Say that it was removed from the Catalog, so that nobody thinks it was removed from their computer. Another try doesn't help, only another choice.
package_removed = CortexKit removed this version of the theme from the Catalog.
    .help = Choose another version or another theme.

# Here it was the publisher, who made the theme, and not CortexKit. Where this version is installed, it goes on working, so don't make it sound
# dangerous. Another try doesn't help, only another choice.
version_withdrawn = The publisher no longer offers this version of the theme.
    .help = Choose another version or another theme.

theme_service_unreachable = The Catalog can’t be reached at the moment.
    .help = Check the internet connection, then try again.

# $computer is the computer on which the theme was to be saved.
theme_disk_full = { $computer ->
        [here] There isn’t enough free space on this computer for the theme.
        [unnamed] There isn’t enough free space on that computer for the theme.
       *[other] There isn’t enough free space on { $computer } for the theme.
    }
    .help = Free up some space, then try again.

# The downloaded files aren't the ones that the publisher signed, or they break the rules for themes. The app doesn't say which, so “damaged” could be
# wrong.
theme_package_broken = Something is wrong with the files of this theme, so it wasn’t used.
    .help = Try again later, or choose another theme.

# A new version arrived at the very moment when the theme was being opened. The app tries again by itself, too, but the sentence doesn't promise it.
theme_changed = The theme was updated while it was being opened.
    .help = Open it again.

# Questions in “Verify it’s you”, asked by a paired phone’s own change. $computer is the computer on which it happens.
# Before a new project without a folder is made. $name is the project.
ask_create_project = Create project “{ $name }” on “{ $computer }”?

# Before a new project is made in a workspace that is there already.
ask_create_project_in = Create project “{ $name }” in the workspace “{ $workspace }” on “{ $computer }”?

# Before a new workspace and a new project in it are made together.
ask_create_project_and_workspace = Create project “{ $name }” in the new workspace “{ $workspace }” on “{ $computer }”?

# Before a new, empty workspace is made. $name is the workspace.
ask_create_workspace = Create workspace “{ $name }” on “{ $computer }”?

# Before a project is moved into a workspace that is there already. It stays on the same computer.
ask_move_project_to_workspace = Move project “{ $name }” into the workspace “{ $workspace }” on “{ $computer }”?

# The same, and some Fonsos of the project report to one who stays behind. That ends with a yes, and then they report to the person. $fonso reports to
# $supervisor, who works in the workspace $report_workspace. The names with _2 are a second such pair, and $more counts all others. Keep it as short
# as you can: the window has room for 200 characters with the names.
ask_move_project_and_end_links = Move project “{ $name }” into the workspace “{ $workspace }” on “{ $computer }”? { $fonso_2 ->
        [missing] { $report_workspace ->
                [missing] { $more ->
                        [missing] “{ $fonso }” then reports to you, not to “{ $supervisor }”.
                        [1] “{ $fonso }” then reports to you, not to “{ $supervisor }”. So does one more Fonso.
                       *[other] “{ $fonso }” then reports to you, not to “{ $supervisor }”. So do { $more } more Fonsos.
                    }
               *[other] { $more ->
                        [missing] “{ $fonso }” then reports to you, not to “{ $supervisor }” (“{ $report_workspace }”).
                        [1] “{ $fonso }” then reports to you, not to “{ $supervisor }” (“{ $report_workspace }”). So does one more Fonso.
                       *[other] “{ $fonso }” then reports to you, not to “{ $supervisor }” (“{ $report_workspace }”). So do { $more } more Fonsos.
                    }
            }
       *[other] { $supervisor_2 ->
                [missing] “{ $fonso }” then reports to you, not to “{ $supervisor }”. “{ $fonso_2 }” then reports to you, not to another Fonso.
               *[other] { $report_workspace ->
                        [missing] { $report_workspace_2 ->
                                [missing] { $more ->
                                        [missing] “{ $fonso }” then reports to you, not to “{ $supervisor }”. “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }”.
                                        [1] “{ $fonso }” then reports to you, not to “{ $supervisor }”. “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }”. So does one more Fonso.
                                       *[other] “{ $fonso }” then reports to you, not to “{ $supervisor }”. “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }”. So do { $more } more Fonsos.
                                    }
                               *[other] { $more ->
                                        [missing] “{ $fonso }” then reports to you, not to “{ $supervisor }”. “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }” (“{ $report_workspace_2 }”).
                                        [1] “{ $fonso }” then reports to you, not to “{ $supervisor }”. “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }” (“{ $report_workspace_2 }”). So does one more Fonso.
                                       *[other] “{ $fonso }” then reports to you, not to “{ $supervisor }”. “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }” (“{ $report_workspace_2 }”). So do { $more } more Fonsos.
                                    }
                            }
                       *[other] { $report_workspace_2 ->
                                [missing] { $more ->
                                        [missing] “{ $fonso }” then reports to you, not to “{ $supervisor }” (“{ $report_workspace }”). “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }”.
                                        [1] “{ $fonso }” then reports to you, not to “{ $supervisor }” (“{ $report_workspace }”). “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }”. So does one more Fonso.
                                       *[other] “{ $fonso }” then reports to you, not to “{ $supervisor }” (“{ $report_workspace }”). “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }”. So do { $more } more Fonsos.
                                    }
                               *[other] { $more ->
                                        [missing] “{ $fonso }” then reports to you, not to “{ $supervisor }” (“{ $report_workspace }”). “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }” (“{ $report_workspace_2 }”).
                                        [1] “{ $fonso }” then reports to you, not to “{ $supervisor }” (“{ $report_workspace }”). “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }” (“{ $report_workspace_2 }”). So does one more Fonso.
                                       *[other] “{ $fonso }” then reports to you, not to “{ $supervisor }” (“{ $report_workspace }”). “{ $fonso_2 }” then reports to you, not to “{ $supervisor_2 }” (“{ $report_workspace_2 }”). So do { $more } more Fonsos.
                                    }
                            }
                    }
            }
    }

# Before a Fonso gets the mail of one address. It’s limited to assigned mail already, or its other access doesn’t change.
ask_mail_assign = Let “{ $fonso }” read the mail of “{ $address }” on “{ $computer }”?

# The same, and from then on the Fonso can read no mail but the assigned one, on all computers.
ask_mail_assign_and_limit = Let “{ $fonso }” read the mail of “{ $address }” on “{ $computer }”, and no other mail on any computer?

# Before the mail of an address is taken from one Fonso and given to another.
ask_mail_move = Give the mail of “{ $address }” on “{ $computer }” to “{ $fonso }” instead?

# The same, and from then on that other Fonso can read no mail but the assigned one, on all computers.
ask_mail_move_and_limit = Give the mail of “{ $address }” on “{ $computer }” to “{ $fonso }” instead, who can then read no other mail on any computer?

# Before a Fonso’s rule for an address lets in mail that it didn’t before. That’s more mail, or other mail instead, for example from another sender.
ask_mail_widen = Let “{ $fonso }” read mail of “{ $address }” on “{ $computer }” that it can’t read today?

# Before a Fonso that could read only assigned mail may use all mail again. The phones don’t offer it yet.
ask_mail_lift_limit = Let “{ $fonso }” use all mail again through Gmail and Apple Mail, on every computer that allows it?

# Before a Fonso may read all mail again that it’s allowed to read at all, and not only that of its addresses. It’s no longer responsible for these
# addresses then. $addresses is a finished text that can be shortened, such as “bills@example.com, … (12)”. Keep it as short as you can: the window
# has room for 200 characters with the names.
ask_mail_end_all_and_lift = Let “{ $fonso }” read all the mail it’s allowed to again? It then stops looking after “{ $addresses }”.

## The cards on which a Fonso asks to create a workspace, to add a project or to install packages.

# Allows this Fonso to register projects in the same workspace later without asking again.
always_approve_for_workspace = Always allow new projects in this workspace

# Approves only the request shown on this card.
approve_once = Allow once

# With a yes, this computer also trusts the outside publishers that the card names. It holds for the releases in this installation only, not for later ones.
approve_outside_publishers_here = If you allow it, this computer also trusts the outside publishers named here, for this installation only.

# Adding the project also lets every Fonso on this computer use its folder.
approve_project_folder_here = All Fonsos on this computer may then use the project’s folder.

# A kind of package, beside the name of the program that will use it: “Service Connections · Plugins · Skills”.
catalog_kind = { $kind ->
    [ability] Abilities
    [flow] Automations
    [memory_profile] Memory profiles
    [persona] Personas
    [plugin] Plugins
    [role] Roles
   *[skill] Skills
}

# The kind of package and the name of the program that will use it.
catalog_module_kind = { $kind ->
    [ability] Abilities ({ $name })
    [flow] Automations ({ $name })
    [memory_profile] Memory profiles ({ $name })
    [persona] Personas ({ $name })
    [plugin] Plugins ({ $name })
    [role] Roles ({ $name })
   *[skill] Skills ({ $name })
}

# A Fonso asks to create the named workspace.
create_workspace_prompt = { $caller } wants to create the workspace “{ $target }”.

# Shows the Fonso and workspace in a request to create a workspace.
create_workspace_title = { $caller }: create workspace { $target }

# Declines the request on this card.
deny = Don’t allow

# Git’s own word for one saved version. $commit is its short number.
github_skill_commit = Commit: { $commit }

# Shows the SHA-256 digest identifying the exact skill contents being installed.
github_skill_hash = SHA-256: { $hash }

# Labels the source and version information for a skill installed from GitHub.
github_skill_label = GitHub skill ({ -fonsos-and-projects })

# About one skill: instructions for a Fonso. “Take it back”: withdraw it later if it turns out to be harmful.
github_skill_not_checked = From GitHub. CortexKit doesn’t check it and can’t take it back.

# Stands right behind “Juniper wants to install …”. “It” is what would be installed.
install_has_unapproved_publisher = It includes packages from an outside publisher that you haven’t approved yet.

# $target is the package with its version, for example “@cortexkit/plugin-birch@2.0.0”.
install_packages_prompt = { $caller } wants to install { $target }.

# Shows the Fonso and the requested package with its exact version on an install card.
install_packages_title = { $caller }: install { $target }

# A label. Beside it stands whose package it is: “@example · 777777777777”, with its packages in the lines below. Not CortexKit itself.
outside_publisher = Outside publisher

# Labels what kind of work a new project is for, such as Software. Its Fonsos remember things in the way that fits this kind.
project_kind = Kind of project

# A Fonso asks to add the named project, so that Fonsos can work in it.
register_project_prompt = { $caller } wants to add the project “{ $target }”.

# Shows the Fonso and the project that it wants to add.
register_project_title = { $caller }: add project { $target }

# A button. Installs what the card names, and trusts its outside publisher for this installation only, not for later ones.
trust_publisher_for_install = Install and trust this publisher once
