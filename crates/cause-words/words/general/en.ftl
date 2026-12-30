# What the app says when it doesn't know the exact cause, because a program is newer than the app. Each sentence has to be true for
# every cause of its group.

# A sign-in or a key is missing, has ended or was refused.
sign_in = { $module } has a problem with a sign-in or a key.
# Saved keys can’t be read before the person unlocks them.
vault_locked = { $module } can’t read your saved keys until you unlock them.
# The person hasn’t allowed something, or took it back.
permission = { $module } is missing a permission.
# A setting is wrong, unknown or waits for an approval.
settings = { $module } has a problem with a setting.
# An amount is used up: a quota, money, a size, a number.
limit = { $module } ran into a limit.
# There’s no way to another computer, another part of CortexKit or a service.
connection = { $module } can’t reach a computer or a service that it needs.
# An outside service failed or refused.
provider = An outside service didn’t do what { $module } asked for.
# It ends by itself soon.
wait = { $module } needs a moment. You don’t have to do anything.
# Something is too old, or an update didn’t finish.
update = { $module } has a problem with an old version or an unfinished update.
# Storage is full, or can’t be read or written.
disk = { $module } can’t read or save something. The disk may be full.
# What was typed or chosen can’t be used.
input = { $module } can’t use what was entered or chosen.
# Something is gone or never was there.
not_found = { $module } can’t find something. It may have been deleted.
# A fault of ours that the person can’t solve.
defect = Something went wrong in { $module }. That’s our mistake, not yours.
# None of the others, or a kind that is newer than the app.
other = { $module } has a problem.

# A list that is longer than what the program has sent. At least one is missing.
names_and_more = { $names } and { $count } more
# Below a sentence, when nobody knows whether the request was carried out.
doubt = It may have gone through. Look before you try again.
# The same place, when this very request can go out again and is never done a second time.
doubt_same_again = It may have worked. You can safely try again: it can’t happen twice.
# Above a command that the person copies into a terminal. The command stands on its own line below.
command_title = { $computer ->
        [here] In a terminal on this computer:
        [unnamed] In a terminal on the computer:
       *[other] In a terminal on { $computer }:
    }
# On a button below a sentence. It opens a web page that helps with it.
link_title = Open the page
next_try = Next try: { $time }.
answer_not_accepted = { $computer ->
        [here] This computer didn’t accept your answer.
        [unnamed] The computer didn’t accept your answer.
       *[other] { $computer } didn’t accept your answer.
    }
# For somebody or something whose name the app doesn’t know, inside of a sentence and at its beginning.
a_fonso = a Fonso
a_fonso_first = A Fonso
a_computer = a computer
a_computer_first = A computer
a_project = a project
a_project_first = A project
# A line in a list of devices that the person has to pair again, in the place of the name of one that has none. It stands by itself.
unnamed_device = Device without a name

github_admin_left = CortexKit’s GitHub app is no longer connected to { $account }, because you are no longer an administrator there. An administrator of { $account } can connect it.
github_app_removed = CortexKit’s GitHub app was removed from { $account } on GitHub. Install it there again to hear about its repositories.
github_moved = { $account } is connected to another CortexKit account now.
github_disconnected = { $account } was disconnected from CortexKit’s GitHub app. Connect it again to hear about its repositories.
github_ended = CortexKit’s GitHub app is no longer connected to { $account }.
