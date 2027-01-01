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

# Questions in “Verify it’s you”, asked by a paired phone’s own change. $computer is the computer on which it happens.
# Before a new project without a folder is made. $name is the project.
ask_create_project = Create project “{ $name }” on “{ $computer }”?

# Before a new project is made in a workspace that is there already.
ask_create_project_in = Create project “{ $name }” in the workspace “{ $workspace }” on “{ $computer }”?

# Before a new workspace and a new project in it are made together.
ask_create_project_and_workspace = Create project “{ $name }” in the new workspace “{ $workspace }” on “{ $computer }”?

# Before a new, empty workspace is made. $name is the workspace.
ask_create_workspace = Create workspace “{ $name }” on “{ $computer }”?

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
