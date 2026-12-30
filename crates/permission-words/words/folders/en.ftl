folders_approve = Approve…

folders_approved = Approved

# The list doesn’t say clearly which folder it is, and it may even call it approved.
folders_cant_verify = Can’t verify this folder, so it isn’t known whether it’s approved on { $computer }.

folders_changed = The folder changed. Check it again.

folders_checking = Checking…

folders_checking_one = Checking the folder…

# The rules did not record an approval. Do not infer that its time ran out.
folders_declined = You didn’t approve it.

# The computer couldn’t ask for the check of the person, for example because another one was open.
folders_no_check = { $computer } couldn’t ask you to confirm it, so the folder wasn’t approved there.

folders_none = No folders.

# The answer to the approval was lost, and a list that was read after that says that the folder isn’t approved.
folders_not_approved = The folder isn’t approved on { $computer }.

# No list says how the folder stands after the approval. The computer may have answered yes, so don’t say that it hasn’t.
folders_not_confirmed = It isn’t known whether the folder is approved on { $computer }.

# On a row. The line below it says what became of the approval.
folders_not_read = Couldn’t read the folders on { $computer }.

# On a page without a list.
folders_not_read_any = Couldn’t read the folders on { $computer }, so it isn’t known which ones are approved.

# On a page that still shows the last list, also one that says that there are no folders.
folders_not_read_older = Couldn’t read the folders on { $computer }, so what’s shown here may be out of date.

# On the sheet of one folder, in place of the button. Somebody can have approved it on another device since the last list.
folders_not_read_this = Couldn’t read the folders on { $computer }, so it isn’t known whether this one is approved now.

folders_not_sent = This didn’t reach { $computer }. Try again.

folders_not_shown = { $computer } refused to show its folders.

folders_on_computer = Approve it on { $computer }.

folders_project = Project folder

folders_projects = Projects

folders_reading = Reading folders…

folders_refused = { $computer } refused it, so the folder wasn’t approved there.

folders_title = Folder approvals

folders_too_old = { $computer } can’t show its folders here yet. Update CortexKit there.

folders_unreadable = { $count ->
    [one] { NUMBER($count) } folder can’t be shown here. Look at it on { $computer }.
   *[other] { NUMBER($count) } folders can’t be shown here. Look at them on { $computer }.
}

folders_waiting = Waiting for confirmation…

folders_warning = Approve only folders you trust. Fonsos can read and change the files in an approved folder.

folders_workspace = Workspace folder

folders_workspaces = Workspaces

folders_yes = Approve
