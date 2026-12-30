# The devices of one computer, on that computer’s page in the phone app. $computer is what the app calls that computer. $device, $left and $right are other computers, phones or tablets.
# The heading.
devices = Devices
# While the list is read for the first time.
reading = Reading the devices…
# A small label above the computer’s own name.
name_label = Name
# In the place of the computer’s name, when it has none in the account.
no_name = No name
# A button beside the name.
rename = Rename
# The title above the field for a new name.
rename_title = Rename { $computer }
# Below the field.
rename_text = Your other devices show the new name, too.
# The button that saves the new name.
save = Save
# Closes a question without doing anything.
cancel = Cancel

# The rows.
# Below the name of the phone that shows this page.
this_phone = This phone
# Below the name of the person’s main computer.
main_computer = Main computer
# Below the name of a pretend phone that developers use on a computer.
simulator = Simulator
# In the place of the name of a device that has none. $mark is the beginning of its key.
unnamed = Device without a name · { $mark }
connected = Connected
not_connected = Not connected
# $at is a time or a date.
last_seen = Last seen: { $at }
# A button beside a device, and in the question before.
unpair = Unpair
# Two of the person’s computers can’t reach each other yet.
not_paired = { $left } isn’t paired with { $right }
# The button beside that sentence.
pair_them = Pair them
# The last line of the section.
permissions = What each device may do is set on the computer.

# The question before a device is unpaired.
ask_unpair = Unpair { $device } from { $computer }?
ask_unpair_text = The two devices won’t be able to reach each other until you pair them again.
# After that text, for a device that can approve things on the computer.
ask_unpair_check = The device you’re unpairing can approve requests on this computer. Your phone will ask you to verify your identity.

# Why something can’t be done now. A line below the devices, or below one of them.
why_offline = { $computer } isn’t connected, so nothing can be changed here now.
# The computer hasn’t checked yet that this is the real Alfonso app.
why_unproven = { $computer } hasn’t confirmed this app yet, so nothing can be changed here now.
# The computer’s answer didn’t fit the pairing.
why_unreadable = The devices of { $computer } can’t be read right now.
# Below the name.
why_rename_signed_out = { $computer } isn’t signed in to your account, so it can’t be renamed from here.
# Below “… isn’t paired with …”.
why_pair_signed_out = { $computer } isn’t signed in to your account, so it can’t pair them.
why_not_now = { $computer } can’t do this right now.
# This phone isn’t set up for approvals on that computer yet. Below a device that can approve things there.
why_no_key = This phone can’t approve anything on { $computer } yet, so it can’t unpair this device.
why_unsettled = It isn’t known yet whether the last try worked.

# What came of it. One line that stays until the next step.
# $name is the new name.
did_rename = The computer is called { $name } now.
did_unpair = { $device } is unpaired from { $computer }.
did_pair = { $left } and { $right } are paired.
# The list changed between the press and the sending.
not_changed = Something changed meanwhile, so nothing was done. Look at the list again.
not_name = This name doesn’t work. Take a shorter one, without the | sign.
not_in_time = Your phone couldn’t confirm the request was still valid. Nothing was sent.
not_signed = Your phone couldn’t sign the request. Nothing was sent.
not_reached = The request wasn’t sent to { $computer }.
# This attempt was refused. Do not infer the current state from an old request.
needs_check = { $computer } requires an identity check to unpair { $device }. Nothing was changed.
not_accepted = { $computer } didn’t accept this phone’s confirmation, so nothing was done.
refused = { $computer } refused this, so nothing was done.
# No answer came. The list alone doesn’t prove it either way.
unknown = It isn’t known whether this worked.
