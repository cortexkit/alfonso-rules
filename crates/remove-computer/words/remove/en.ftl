# Removing a computer from the person’s CortexKit account, on a phone: a computer that was lost, sold or given away. $name is what the app calls that computer.
question = Remove { $name } from your account?
for_whom = For a computer that you lost, sold or gave away.
# In its place, when the person has pressed “That wasn’t me: remove it” on the notice that a new computer was added. “It” is that computer. $by: the name of the device on which somebody allowed it, such as “Juniper’s iPhone”.
added_on = It was added to your account, allowed on { $by }.
# The same when that device has no name.
added_elsewhere = It was added to your account, allowed on another device.

# The first card. “Its” is the computer.
loses = What it loses
loses_place = Its place in your account
loses_connection = Its connection to your other computers and phones

# The second card.
stays = What stays on it
stays_files = Its files, and the keys and passwords that were synced to it. Change those afterwards.
stays_backup = If it used your cloud backup, it may still be able to read your backups.

# The Fonsos that live on the computer. $count is how many there are besides the two that are named.
fonsos_one = { $first }. It works on that computer and won’t show in this app any more.
fonsos_two = { $first } and { $second }. They work on that computer and won’t show in this app any more.
fonsos_three = { $first }, { $second } and { $third }. They work on that computer and won’t show in this app any more.
fonsos_more = { $first }, { $second } and { NUMBER($count) } more. They work on that computer and won’t show in this app any more.

# Above the messages on this phone that only this computer could take.
lost = Lost if you remove it

# Lines above the buttons.
last_approver = After this, none of your devices can approve a new one.
unreached = Your account didn’t answer, so nothing can be removed now.
changed = Something changed on your account. Read it again.
too_late = That took too long, so nothing was removed. You can still do it.
# The person pressed, and nobody can be checked on this phone: on an iPhone, and on Android. “Settings” is the phone’s own app.
no_passcode = This phone has no passcode, so it can’t check that it’s you. Set one up in Settings first.
no_screen_lock = This phone has no screen lock, so it can’t check that it’s you. Set one up in Settings first.
remove = Remove it
keep = Keep it
try_again = Try again
close = Close
done = Done

# It was removed.
removed_title = { $name } is removed from your account
removed_text = It has lost its connection to your other devices.
removed_text_later = It has lost its connection to your other devices. Devices that are switched off hear of it when they connect again.

# The service removed one entry of the computer and can’t say whether there is another. “ck account” is a command.
entry_title = { $name }’s connection was removed
entry_text = Its other entry may still be in your account. Check with “ck account” on a computer.
gone_title = { $name } is no longer in this list

# No answer came, so nobody knows.
unknown_title = It isn’t known whether { $name } was removed
unknown_text = Your account didn’t answer. Try again: it can’t be removed twice.

# It wasn’t removed, and why.
refused_title = { $name } wasn’t removed
refused = Your account refused this.
not_allowed_title = This phone can’t remove it
not_allowed_text = Remove a phone on one of your computers.
too_many = There were too many tries. Try again later.
no_key = This phone can’t approve anything for your account yet.
phone_removed = This phone was removed from your account.

# Card after a removal: other entries of computers in the account, which can be Alfonso on a computer or an older version of CortexKit. Nobody knows to which computer each of them belongs.
others = Other connections
others_text = Alfonso on a computer, or an older version of CortexKit, can have a connection of its own in your account. Remove one only if it belonged to { $name }.
others_remove = Remove…

# Card after a removal.
keys = Change the keys and passwords that it had
keys_text = Whoever has the computer may be able to use them. Change each one at the company that gave it to you, then save the new one in Sign-ins & keys.
keys_open = Open Sign-ins & keys

# The names of the keys and passwords that it had. Some stand in the card above. All of them stand in a list that stays on the phone until the person has changed each one. $name is the computer.
keys_more = { NUMBER($count) } more
keys_incomplete = This list may be incomplete. Check your other computers, too.
list_open = Open the list
list_title = Keys and passwords to change
list_text = { $name } had these. Whoever has the computer may be able to use them. Change each one at the company that gave it to you, then save the new one in Sign-ins & keys.
list_delete = Delete this list

# What VoiceOver says about a row of the list, which the person ticks off once they have changed that key or password.
row_changed = Changed
row_open = Not changed yet

# On the page “Sign-ins & keys”, a card that leads to the list: how many are left, and below it where they were.
left = { $count ->
    [one] { $count } key or password to change
   *[other] { $count } keys and passwords to change
}
left_from = { $count ->
    [one] { $name } had it.
   *[other] { $name } had them.
}

# Below a name: what it is. A Fonso is one of the person’s AI partners. The last two are passwords of a program such as sudo on another computer.
kind_api_key = API key
kind_sign_in = Sign-in
kind_fonso_key = API key for Fonsos
kind_login = Website login
kind_password_on = Password on { $name }
kind_password = Password on a computer

# The computer’s own page, below “Remove from this phone”, and the foot of the page for pairing a computer.
offer = Did you lose it, sell it or give it away? Then remove it from your account, too. That ends its connection to your other devices.
offer_button = Remove from your account…
offer_unpaired = Don’t have this computer any more?
offer_unpaired_link = Remove it from your account…
