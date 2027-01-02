### The page on which a person adds a new computer to their account, on a phone, a tablet or another computer. The new computer shows a code, and here the person scans or types it and says yes once. $name is what the new computer calls itself. Whoever sits there chose that name, so it always stands between quotation marks. $device is the device on which this page stands.

## Titles. A title has no full stop.

# Above the scanner, above the field for the code, and above every sentence that says why it didn’t work.
title_start = Add a computer
# The question, once the code was right. Nothing has happened yet.
title_add = Add “{ $name }” to your computers?
# The question for a computer that is in the account already, but isn’t connected with any other one.
title_connect = Connect “{ $name }” with your computers?
# After the yes, while it’s under way.
title_adding = Adding “{ $name }”…
# The same for a computer that is in the account already.
title_connecting = Connecting “{ $name }”…
# The account’s service has confirmed it.
title_added = “{ $name }” is added
# For a computer that is in the account already: the others know of it now. The connections themselves can still take a while.
title_can_connect = “{ $name }” can connect now
# After “Remove”, until the service has answered.
title_removing = Removing “{ $name }”…
# The service has confirmed that it’s taken back.
title_removed = “{ $name }” was removed
# The person had pressed “Remove”, and then the check was stopped or wasn’t possible. Nothing is under way now, and the button “Remove” stands below.
title_remove = Remove “{ $name }”?

## Before the question.

# Above or below the picture of the camera.
point_camera = Point the camera at the code on the new computer.
# In the place of the camera’s picture, when the person has forbidden the app to use the camera. “Settings” is the phone’s own app.
camera_forbidden = Alfonso may not use the camera. Allow it in Settings, or type the code.
# Above the field for the digits.
type_digits = Type the 12 digits that the new computer shows.
# After the code was scanned or typed, for some seconds.
looking = Looking for the computer…

## In the card of the question, below the title. “It” is the new computer.

# Both devices are in the same network.
same_network = Only if it’s yours and you’re setting it up right now. It’s in { WORDS($device, -add-this-device-of) } network.
# A warning in bold. It’s followed by one of the next three.
other_network = It isn’t in { WORDS($device, -add-this-device-of) } network.
# $place: a city, or a city and a country, such as “Frankfurt, Germany”.
seen_near = CortexKit sees it near { $place }. Add it only if you’re setting it up yourself. If somebody sent you this code, don’t.
# $country: the name of a country without an article. The city isn’t known.
seen_in = CortexKit sees it in this country: { $country }. Add it only if you’re setting it up yourself. If somebody sent you this code, don’t.
# Nobody knows where it is.
only_yourself = Add it only if you’re setting it up yourself. If somebody sent you this code, don’t.
# The same three for a computer that is in the account already.
connect_seen_near = CortexKit sees it near { $place }. Connect it only if you’re setting it up yourself. If somebody sent you this code, don’t.
connect_seen_in = CortexKit sees it in this country: { $country }. Connect it only if you’re setting it up yourself. If somebody sent you this code, don’t.
connect_only_yourself = Connect it only if you’re setting it up yourself. If somebody sent you this code, don’t.
# A place: a city and its country.
place = { $city }, { $country }

## The rows of the question, and what stands on the right of them.

# The heading above the names of the computers with which the new one gets connected.
heading = It works together with
# The last row: the device on which the page stands.
this_device = { WORDS($device, -add-this-device-first) }
# In the question, beside a computer that is switched on and connected.
on_now = on now
# In the question, beside a computer that is off or away.
when_on_again = when it’s on again
# After the yes: the connection between the two computers stands.
connected = connected
# After the yes, beside a computer that is off or away.
connects_when_on = connects when it’s on again
# After the yes, beside a computer that waits until a moment. $time: a time of day, such as 18:42.
lets_in_at = lets it in at { $time }
# Beside a computer where somebody has to say yes, too, before it takes the new one. It stands there in the question if that’s known already, and after the yes. So it has to be right before the yes and after it.
asks_there = asks somebody there first
# After the yes, beside a computer that refused. The reason stands below the list.
didnt_take = didn’t take it
# After the yes, beside a computer with an old version of CortexKit.
needs_update = needs an update first

## Below the rows of the question. They stay there after the yes.

# Right below the list, before the next one. Below “first” and “only_this” as well. The new computer saves with this yes that it accepts computers that the same person adds later, and doesn’t ask about each of them. It’s part of what the person says yes to.
later_ones = It also connects with computers that you add later.
# Everything that the yes gives.
gives = It can then use your sign-ins, your saved keys and your Fonsos. { WORDS($device, -add-this-device-first) } can use it and answer its questions, and Alfonso there shows your Fonsos.
# In the place of the rows: this phone isn’t paired with any computer yet.
first = It’s { WORDS($device, -add-this-device-of) } first computer. { WORDS($device, -add-this-device-first) } can use it at once and answer its questions.
# The same for a computer from another network, which can be taken back for ten minutes.
first_later = It’s { WORDS($device, -add-this-device-of) } first computer. { WORDS($device, -add-this-device-first) } can use it after ten minutes and answer its questions. Until then you can still remove it.
# The same when it can’t be taken back here.
first_later_only = It’s { WORDS($device, -add-this-device-of) } first computer. { WORDS($device, -add-this-device-first) } can use it after ten minutes and answer its questions.
# In the place of the rows: this phone is paired with computers, but none of them gets connected with the new one. Their names follow in the next paragraph.
only_this = { WORDS($device, -add-this-device-first) } can use it at once and answer its questions.
only_this_later = { WORDS($device, -add-this-device-first) } can use it after ten minutes and answer its questions. Until then you can still remove it.
only_this_later_only = { WORDS($device, -add-this-device-first) } can use it after ten minutes and answer its questions.
# A computer that doesn’t take a yes from this phone. The new one isn’t connected with it. $computer: its name.
not_connected_with = Not connected with { $computer }. You can do that there later.
# Several of them. $computers: their names, such as “server and den”.
not_connected_with_several = Not connected with { $computers }. You can do that on each of them later.
# The same machine was in the account before. $old: what it was called.
replaces = It replaces the earlier entry “{ $old }”.
# Below the question and below “is added”: one of the person’s other computers is called the same as the new one. A short mark stands beside that one in the list.
same_name = Another one of your computers has the same name.
# For a computer from another network. “It” is the new computer.
let_in_later = Your other computers let it in after ten minutes. Until then you can still remove it.
# The same when it can’t be taken back here.
let_in_later_only = Your other computers let it in after ten minutes.

## After the yes.

# The new computer has stored everything, and only the account’s service is missing. It goes on by itself, also when the page is closed.
almost_done = Almost done. { WORDS($device, -add-this-device-first) } still has to reach CortexKit.
# Below “is added”. “Continue” is the button that stands on the new computer now. Nothing is connected before somebody presses it.
press_continue = Now press Continue on “{ $name }”. It works together with your computers after that.
# The same when it takes longer than that, or when there’s no other computer.
press_continue_only = Now press Continue on “{ $name }”.
# The computer comes from another network. $time: a time of day, such as 18:42.
works_from = It works with your other computers from { $time }. Until then you can still remove it.
works_from_only = It works with your other computers from { $time }.
# The same when there’s no other computer with which it gets connected.
this_works_from = { WORDS($device, -add-this-device-first) } can use it from { $time }. Until then you can still remove it.
this_works_from_only = { WORDS($device, -add-this-device-first) } can use it from { $time }.
# Below “was removed”.
nothing_happened = Nothing has happened on your computers.

## Below the rows after the yes, when one of the computers refused. $computer: its name.

not_taken = { $computer } didn’t take “{ $name }”.
# Somebody has removed the new computer there meanwhile.
not_taken_removed = { $computer } didn’t take “{ $name }”: somebody removed it there.
not_taken_paired = { $computer } didn’t take “{ $name }”: it’s paired with that machine already.
not_taken_late = { $computer } didn’t take “{ $name }”: it took too long.

## Why it didn’t work.

# The first three stand above the scanner or the field for the digits, so that the person can go on at once.
no_match = That code didn’t match. Use the one that the new computer shows now.
# Nobody has this code. Perhaps a digit was wrong, and perhaps the new computer shows another code by now: nobody can tell which, so the sentence is true for both. The second stands above the field for the digits, the third above the scanner.
code_over = The new computer doesn’t show this code now.
code_over_typed = The new computer doesn’t show this code now. Look at it again and type what it shows.
code_over_scanned = The new computer doesn’t show this code now. Scan what it shows.
no_code = That isn’t a code for adding a computer. Use the one that the new computer shows.
# The camera read the code of another app or a link.
other_use = That code is for something else. Use the one that the new computer shows.
# Above the field for the digits, and only on a computer. That computer shows a code itself, because somebody could add it elsewhere, and the person has typed that code instead of the one on the other screen.
this_computer = That code belongs to this computer itself. Use the one that the new computer shows.
no_answer = The new computer didn’t answer. Use the code that it shows now.
# One of the three sentences with “Try again” follows on the next ones.
too_many_wrong = Too many codes that didn’t match.
too_often = Too many tries in a short time.
busy = CortexKit can’t add a computer at the moment.
not_reached = { WORDS($device, -add-this-device-first) } can’t reach CortexKit.
three_far = You have added three computers from other networks in the last 24 hours.
# $time: a time of day today, such as 19:20.
try_at = Try again at { $time }.
try_tomorrow = Try again tomorrow at { $time }.
try_later = Try again later.
# After “three computers from other networks” and when to try again.
or_same_network = Or do it in the same network.
update_here = Update Alfonso on { WORDS($device, -add-this-device) }. Then use the code that the new computer shows.
update_there = The new computer needs a newer CortexKit.
full = Your account has as many computers as it can have. Remove one first.
elsewhere = “{ $name }” belongs to another account. Take it out there first.
# The next ones with “_unnamed” stand there when only the code was typed, so nobody knows the new computer’s name yet.
elsewhere_unnamed = The new computer belongs to another account. Take it out there first.
in_account = “{ $name }” is in your account already.
in_account_unnamed = The new computer is in your account already.
# The new computer needs new keys, which it makes when somebody begins again there.
key_retired = “{ $name }” can’t be added like this. Start again there.
key_retired_unnamed = The new computer can’t be added like this. Start again there.
deleting = Your account is being deleted. Cancel that first.
signed_out = Sign in first. Then use the code once more.
no_key = { WORDS($device, -add-this-device-first) } can’t approve anything for your account yet.
# The account’s service doesn’t let this account add a computer by its code. Signing in there works, as it did before.
switched_off = Adding with a code isn’t open for your account yet. Sign in on the new computer instead.
refused = CortexKit refused this. Start again with a new code.
# The new computer’s own answers after the yes.
account_not_accepted = “{ $name }” didn’t accept the account. Start again there.
storage = “{ $name }” couldn’t save it. See whether its disk is full.
# This phone couldn’t store the yes, so it wasn’t sent.
not_stored_here = { WORDS($device, -add-this-device-first) } couldn’t save it. See whether it has any space left.
# Right above the button, after the person pressed it: nobody can be checked here. $secured: what the lock is called on this device. “Settings” is the device’s own app.
no_screen_lock = { $secured ->
    [passcode] { WORDS($device, -add-this-device-first) } has no passcode, so it can’t check that it’s you. Set one up in Settings first.
    [screen_lock] { WORDS($device, -add-this-device-first) } has no screen lock, so it can’t check that it’s you. Set one up in Settings first.
   *[password] { WORDS($device, -add-this-device-first) } has no password, so it can’t check that it’s you. Set one up first.
}
too_long = It took too long. The new computer shows a new code.
# After the program that sends the approval has given a final refusal. This sentence is followed by the reason. $name: the new computer.
not_added = “{ $name }” wasn’t added.
# After the reason, when it doesn’t already say how to begin anew. The old code is used up and can’t be retried.
use_new_code = Use a new code to start again.
# After the yes the new computer’s receipt didn’t come within a minute.
not_confirmed = “{ $name }” wasn’t added. It didn’t confirm in time.
not_confirmed_connect = “{ $name }” wasn’t connected. It didn’t confirm in time.
# Nobody could be asked for a whole day.
added_unknown = It isn’t known whether “{ $name }” was added. Look at the list of your computers.
connected_unknown = It isn’t known whether “{ $name }” can connect. Look at the list of your computers.
removed_unknown = It isn’t known whether “{ $name }” was removed. Look at the list of your computers.
# “Remove” came too late: the computer has joined the account meanwhile.
joined = “{ $name }” is in your account by now. Remove it in the list of your computers.
# The next two stand below “Remove …?”, and on the card of another device after somebody pressed “That wasn’t me: remove it”. “It” is the new computer, and the title has its name. A button to remove it stands below. Nothing was sent from here, so this device hasn’t removed it.
not_removed_yet = { WORDS($device, -add-this-device-first) } hasn’t removed it yet. You can try again.
# It was sent, and no answer came. So it may be removed already.
maybe_removed = It isn’t known yet whether it was removed. You can try again.

## Buttons.

# Below the picture of the camera.
button_type_instead = Type the code instead
# When the camera is forbidden.
button_type = Type the code
button_settings = Open Settings
# Below the digits.
button_continue = Continue
# Before there’s a question.
button_cancel = Cancel
# The yes. The check of the person comes right after it. $check_by: which check that is.
button_add = { $check_by ->
    [icon] Add
    [then_verify] Add, then verify it’s you
   *[other] Add with { WORDS($check_by, -check-method) }
}
button_connect = { $check_by ->
    [icon] Connect
    [then_verify] Connect, then verify it’s you
   *[other] Connect with { WORDS($check_by, -check-method) }
}
# The yes for a computer from another network. The first press only leads to the next button.
button_add_anyway = Add it anyway
button_connect_anyway = Connect it anyway
# The same button after the first press. The check of the person comes right after the second one.
button_add_again = { $check_by ->
    [icon] Press again to add it
    [then_verify] Press again, then verify it’s you
   *[other] Press again: add with { WORDS($check_by, -check-method) }
}
button_connect_again = { $check_by ->
    [icon] Press again to connect it
    [then_verify] Press again, then verify it’s you
   *[other] Press again: connect with { WORDS($check_by, -check-method) }
}
# The no. It stands right below “Add” or beside it, so the two must not look alike: don’t use a word that differs from “Add” only by an ending. The word with which every other question in the apps is declined is good.
button_dont_add = Don’t add
# The no for a computer that is in the account already.
button_not_now = Not now
# Leaves the page. What was begun goes on.
button_close = Close
# Leaves the page when everything is done.
button_done = Done
# Takes the new computer back, within the first ten minutes.
button_remove = Remove
# Opens the new computer’s page.
button_open = Open “{ $name }”
# After something went wrong.
button_scan_again = Scan again
button_type_again = Type again
button_computers = Open the list of computers
button_sign_in = Sign in

## Outside of the page.

# In the list of the person’s computers, below the new one, until somebody has pressed “Continue” on it.
press_there = Press Continue there

# A notice on the person’s other devices.
notice_title = A computer was added
# $by: the name of the device on which somebody said yes, such as “Juniper’s iPhone”.
notice_text = “{ $name }” is in your account, allowed on { $by }.
# The same when that device has no name.
notice_text_only = “{ $name }” is in your account.
# The button of the notice. It leads to the page on which a computer is removed.
notice_remove = That wasn’t me: remove it

## On the card of another device, after somebody pressed “That wasn’t me: remove it”.

# The account’s list only goes back seven days, so nobody can say whether the computer is still there.
not_listed = It isn’t known how it stands with “{ $name }”. Look at the list of your computers.
sign_in_first = Sign in first.
not_now = CortexKit can’t do that at the moment. Try again later.

## The page before it, from which a button leads here.

# The first two sentences: on a computer without Alfonso, its setup shows the code. The other two: on a computer that has Alfonso, the person opens the page “Computers” there and presses the button “Add a phone”, and it shows a code. Use the two names exactly as the next two messages have them, in the quotation marks that buttons have elsewhere in this language.
before_text = Set up Alfonso on the new computer. It then shows a code to scan, and the same code as 12 digits. Is Alfonso there already? Open it there, choose Computers, then Add a phone.
# The name of a page in Alfonso on a computer.
before_computers = Computers
# The name of a button on that page.
before_add_phone = Add a phone
# The button that opens the scanner. “Its” is the new computer.
before_button = Scan or type its code
