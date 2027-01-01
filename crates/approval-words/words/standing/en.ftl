### Whether approvals from this device count on a computer, said before the person answers.
### A computer asks its owner once, on the computer itself, whether a phone may approve there. Until their yes, no answer from the phone counts.

# Title of the note above the buttons of a change of settings. The person hasn’t said yet on that computer whether this device may approve
# there. The question comes there once, after this device’s first answer. $home: that computer, e.g. studio, or unnamed. $device: the device that
# shows the page. A title, without a full stop.
settings_waits = { $home ->
    [unnamed] The computer asks once about { WORDS($device, -this-device) }
   *[other] { $home } asks once about { WORDS($device, -this-device) }
}

# Below that title. The answer given here is kept on the computer and counts as soon as the person has said yes to this device there.
settings_waits_then = { $home ->
    [unnamed] Answer here, then say yes to { WORDS($device, -this-device) } on the computer. After that, your answer counts.
   *[other] Answer here, then say yes to { WORDS($device, -this-device) } on { $home }. After that, your answer counts.
}

# Title of the same note after the person has said no to this device on that computer. The page has only “Close” then.
settings_not_listed = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } can’t approve on the computer
   *[other] { WORDS($device, -this-device-first) } can’t approve on { $home }
}

# Below that title. “Undo” is the word on the other button of such a card, see settings_undo in the folder approval.
settings_not_listed_there = { $home ->
    [unnamed] The computer doesn’t accept answers from { WORDS($device, -this-device) }. Approve or undo this change on the computer itself.
   *[other] { $home } doesn’t accept answers from { WORDS($device, -this-device) }. Approve or undo this change on { $home } itself.
}

# Link below that note, to the computer’s page, where the person can ask again. A label: this device, as that computer sees it.
settings_open_computer = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } on the computer
   *[other] { WORDS($device, -this-device-first) } on { $home }
}

# Title of the note on the sheet “Verify it’s you”, which has only “Close” then. “This” is what the sheet asks for.
verify_there = { $home ->
    [unnamed] Confirm this on the computer
   *[other] Confirm this on { $home }
}

# Below that title, while the person hasn’t said yet on that computer whether this device may approve there. “Yet”: they still can.
verify_waits = { $home ->
    [unnamed] The computer hasn’t allowed approvals from { WORDS($device, -this-device) } yet, so a yes from here doesn’t count.
   *[other] { $home } hasn’t allowed approvals from { WORDS($device, -this-device) } yet, so a yes from here doesn’t count.
}

# Below that title, after the person has said no to this device there. Nothing is being waited for, so no “yet”.
verify_not_listed = { $home ->
    [unnamed] The computer doesn’t accept approvals from { WORDS($device, -this-device) }, so a yes from here doesn’t count.
   *[other] { $home } doesn’t accept approvals from { WORDS($device, -this-device) }, so a yes from here doesn’t count.
}

# Title of a card on the page of that computer, after the person has said no to this device there.
computer_not_listed = { $home ->
    [unnamed] The computer doesn’t accept approvals from { WORDS($device, -this-device) }
   *[other] { $home } doesn’t accept approvals from { WORDS($device, -this-device) }
}

# Below that title. “Verify it’s you” is the name of a sheet, with the words that it has everywhere. The second sentence says what the button
# below does: the computer asks its question again, but only after this device has approved something once more.
computer_not_listed_then = { $home ->
    [unnamed] Confirm changes to settings and “Verify it’s you” on the computer itself. If you ask again, the computer asks once more after the next approval from { WORDS($device, -this-device) }.
   *[other] Confirm changes to settings and “Verify it’s you” on { $home } itself. If you ask again, { $home } asks once more after the next approval from { WORDS($device, -this-device) }.
}

# The button on that card. It lets that computer ask once more whether this device may approve there.
ask_again = Ask again

# After a tap on that button: the computer refused it, or it couldn’t be sent. Either way nothing is different there.
ask_again_refused = { $home ->
    [unnamed] That didn’t work. Nothing has changed on the computer.
   *[other] That didn’t work. Nothing has changed on { $home }.
}

# After a tap on that button when no answer came. Nobody knows whether it arrived.
ask_again_unknown = It isn’t known whether this worked.

# In the place of the person’s sign-ins, keys and passwords, when that computer keeps this device away from its vault: the device was added on
# another computer, and nobody has allowed it on this one yet. “Computers” is the name of a page in Alfonso there. A command stands below, to
# be typed on that computer.
vault_waits = { $home ->
    [unnamed] Confirm { WORDS($device, -this-device) } on the computer first. Until then, its secrets can’t be used from { WORDS($device, -this-device) }. On the computer, open Computers and allow vault use for { WORDS($device, -this-device) }, or run the command below.
   *[other] Confirm { WORDS($device, -this-device) } on { $home } first. Until then, its secrets can’t be used from { WORDS($device, -this-device) }. On { $home }, open Computers and allow vault use for { WORDS($device, -this-device) }, or run the command below.
}
