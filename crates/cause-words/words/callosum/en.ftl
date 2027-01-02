# "This device" is the one that has asked. "The device" and "the phone" are the other one. A phone reads most of these sentences, and the
# computer that they’re about is somewhere else.

# The account of this computer was deleted, so the computer is signed out. Pairings stay.
account_deleted = { $computer ->
        [here] This computer is signed out, because its CortexKit account was deleted. Its paired devices stay paired.
        [unnamed] That computer is signed out, because its CortexKit account was deleted. Its paired devices stay paired.
       *[other] { $computer } is signed out, because its CortexKit account was deleted. Its paired devices stay paired.
    }
# The account presents another signing key than the one this computer knows. An account's key never changes, so there's no harmless reason, and
# this can be an attack. Exact and calm. `account_key_mismatch` in the list of the account has the same help.
account_key_changed = { $computer ->
        [here] Your account shows a different signing key than the one known to this computer, so the computer doesn’t connect to the account.
        [unnamed] Your account shows a different signing key than the one known to that computer, so the computer doesn’t connect to the account.
       *[other] Your account shows a different signing key than the one known to { $computer }, so the computer doesn’t connect to the account.
    }
    .help = { $computer ->
        [here] This never happens by itself. Don’t sign in on this computer, and ask for help at cortexkit.io/support.
        [unnamed] This never happens by itself. Don’t sign in on that computer, and ask for help at cortexkit.io/support.
       *[other] This never happens by itself. Don’t sign in on { $computer }, and ask for help at cortexkit.io/support.
    }
    .link = https://cortexkit.io/support
# The account service refused this computer's connection. Direct connections go on working.
account_refused_computer = { $computer ->
        [here] Your CortexKit account refused this computer’s connection. Direct connections still work.
        [unnamed] Your CortexKit account refused that computer’s connection. Direct connections still work.
       *[other] Your CortexKit account refused the connection of { $computer }. Direct connections still work.
    }
    .help = Check that the computer is still one of your devices.
# The account service couldn't be reached. Devices still connect directly in the same network. A phone can say the first form, too.
account_unreachable = { $computer ->
        [here] { $since ->
                [missing] Your CortexKit account can’t be reached at the moment. On the same network, your devices still connect.
               *[other] Your CortexKit account hasn’t been reached since { $since }. On the same network, your devices still connect.
            }
        [unnamed] { $since ->
                [missing] That computer can’t reach your CortexKit account at the moment. On the same network, your devices still connect.
               *[other] That computer hasn’t reached your CortexKit account since { $since }. On the same network, your devices still connect.
            }
       *[other] { $since ->
                [missing] { $computer } can’t reach your CortexKit account at the moment. On the same network, your devices still connect.
               *[other] { $computer } hasn’t reached your CortexKit account since { $since }. On the same network, your devices still connect.
            }
    }
    .help = Check whether a firewall or a proxy blocks rdv.cortexkit.io.
# On a computer where somebody wanted to show a code for adding it. Nothing is wrong and nothing has to be done, so it must not sound like an
# error. “This computer” is the one that would have shown the code.
add_computer_already_connected = { $computer ->
        [here] This computer is already in your account and works with your other computers.
        [unnamed] That computer is already in your account and works with your other computers.
       *[other] { $computer } is already in your account and works with your other computers.
    }
# On a computer where somebody wanted to show a code for adding it. The account can be another one of the person's own or somebody else's, and
# nobody knows which, so the sentence accuses nobody. The help has to be clear about which account the computer leaves: the one it's in now.
add_computer_in_other_account = { $computer ->
        [here] This computer is already in an account.
        [unnamed] That computer is already in an account.
       *[other] { $computer } is already in an account.
    }
    .help = To use it in another one, take it out of that account first.
# On a computer where somebody wanted to show a code for adding it. The question whether to show it was closed there or got no answer. Must not
# sound as if a code had been refused or the computer were locked.
add_computer_not_confirmed = { $computer ->
        [here] Nobody confirmed on this computer, so it shows no code.
        [unnamed] Nobody confirmed on that computer, so it shows no code.
       *[other] Nobody confirmed on { $computer }, so it shows no code.
    }
# Where the code for adding a computer stood, when that code no longer counts. It's harmless. In the help, “one” is a code, and it's shown on
# the same computer.
add_computer_over = This code isn’t in use any more.
    .help = Show a new one.
# On the computer that should be added, when it may not show another code for now. Somebody may have guessed codes, so it must not sound as if it
# were surely the person's own mistake, and the wait must not sound optional.
add_computer_too_many_codes = { $computer ->
        [here] Too many codes were used up without adding this computer.
        [unnamed] Too many codes were used up without adding that computer.
       *[other] Too many codes were used up without adding { $computer }.
    }
    .help = Wait a while, then show a new one.
# On a computer that somebody has allowed already, when a new code is asked for before the adding is complete. In the help, “that” is this
# adding. Must not sound as if the computer were ready, or as if it went on by itself.
add_computer_waiting = { $computer ->
        [here] This computer is already allowed and is still being added.
        [unnamed] That computer is already allowed and is still being added.
       *[other] { $computer } is already allowed and is still being added.
    }
    .help = Finish that first. To undo it, run the command.
    .command = ck account devices leave
# Connected Devices can't accept direct connections at the address in its settings. Devices connect through the account meanwhile.
# $address is an address with a port, for example 0.0.0.0:7841.
address_unusable = { $why ->
        [in_use] Another program uses { $address }, so devices connect through your account and not directly.
        [not_here] { $computer ->
                [here] This computer doesn’t have the address { $address }, so devices connect through your account and not directly.
                [unnamed] That computer doesn’t have the address { $address }, so devices connect through your account and not directly.
               *[other] { $computer } doesn’t have the address { $address }, so devices connect through your account and not directly.
            }
        [not_allowed] { $computer ->
                [here] This computer doesn’t allow { $address }, so devices connect through your account and not directly.
                [unnamed] That computer doesn’t allow { $address }, so devices connect through your account and not directly.
               *[other] { $computer } doesn’t allow { $address }, so devices connect through your account and not directly.
            }
       *[other] { $address } can’t be used, so devices connect through your account and not directly.
    }
    .help = Free the port or change the address, then restart { -connected-devices }.
# No valid proof came that the phone runs a released version of Alfonso. It isn't said that the app is a false one.
app_proof_missing = The phone couldn’t prove that it runs a released version of Alfonso.
    .help = Install Alfonso from the phone’s app store, then start again.
# The file that tells Backup and Restore what to save of Connected Devices is missing or old, so backups made since then may lack the paired
# devices. A restart writes it anew.
backup_list_old = The list of what to back up for { -connected-devices } is missing or out of date. Backups made since then may leave out your paired devices.
    .help = Restart { -connected-devices }.
# The message bus on this computer doesn't answer Connected Devices, so other parts don't hear about removed devices.
bus_unreachable = { -connected-devices } hasn’t reached the { -message-bus } for { $for }. Until it does, other parts of CortexKit don’t hear which devices you’ve removed.
    .help = Check that the { -message-bus } is running.
# A paired device has so many unconfirmed changes here that this computer takes no more from it. The two devices confirm them, not the person.
changes_full = { $computer ->
        [here] A paired device can’t change anything on this computer, because too many of its earlier changes are still unconfirmed.
        [unnamed] A paired device can’t change anything on that computer, because too many of its earlier changes are still unconfirmed.
       *[other] A paired device can’t change anything on { $computer }, because too many of its earlier changes are still unconfirmed.
    }
    .help = Open Alfonso on that device and leave it open for a minute.
# Connected Devices couldn't check its own state, so nothing is known about it.
check_failed = { -connected-devices } couldn’t check itself.
    .help = If this continues, restart { -connected-devices }.
# A check of Connected Devices' data couldn't be done this time. Nothing is known to be wrong, and the sentence says so: `check_failed` reads
# much the same and has other help.
check_unfinished = The data of { -connected-devices } couldn’t be checked this time. That doesn’t mean that something is wrong with it.
    .help = Let CortexKit check itself again.
    .command = ck doctor
# The pairing code is too old, or a newer one has replaced it.
code_expired = This code isn’t valid any more.
    .help = Show a new one on the computer.
# The computer in the pairing code isn't one of the account's computers, so the app doesn't connect to it.
code_not_from_account = The computer that shows this code isn’t in your account.
    .help = Check that both are signed in to the same account.
# The pairing code comes from a newer version than this app knows.
code_too_new = This code comes from a newer version of CortexKit.
    .help = Update Alfonso.
# What was scanned isn't a pairing code.
code_unknown = This isn’t a pairing code.
    .help = Scan the one that the computer shows.
# The two devices computed different codes. Somebody may have got in between. Nothing was paired. Never softer than this.
codes_differ = The codes on the two devices don’t match, so nothing was paired. Somebody may have got in between them.
    .help = Try it again on a network that you trust.
# On the new computer itself, when Alfonso there should get into the account before somebody has pressed “Continue” on that same computer.
# In a translation the button has quotation marks and the same word as on its page (`button_continue` in `add-computer-page`).
companion_not_accepted = { $computer ->
        [here] This computer isn’t added completely yet.
        [unnamed] That computer isn’t added completely yet.
       *[other] { $computer } isn’t added completely yet.
    }
    .help = Press Continue first.
# In Alfonso on a computer that came into the account without a code, such as by signing in. With a code, Alfonso is added together with the
# computer, and here it isn't. Nothing is wrong, and it must not sound as if the computer had to be added again.
companion_not_added_by_code = { $computer ->
        [here] This computer wasn’t added with a code, so Alfonso can’t come along by itself.
        [unnamed] That computer wasn’t added with a code, so Alfonso can’t come along by itself.
       *[other] { $computer } wasn’t added with a code, so Alfonso can’t come along by itself.
    }
    .help = { $computer ->
        [here] Sign in to Alfonso.
        [unnamed] Sign in to Alfonso there.
       *[other] Sign in to Alfonso there.
    }
# In Alfonso on a new computer: the computer is in the account, but the account wants somebody to sign in for Alfonso. Must not sound as if the
# computer itself had been refused.
companion_not_allowed = { $computer ->
        [here] Alfonso on this computer couldn’t be added to your account by itself.
        [unnamed] Alfonso on that computer couldn’t be added to your account by itself.
       *[other] Alfonso on { $computer } couldn’t be added to your account by itself.
    }
    .help = { $computer ->
        [here] Sign in to Alfonso.
        [unnamed] Sign in to Alfonso there.
       *[other] Sign in to Alfonso there.
    }
# On the computer that should add a new one, after somebody entered the new computer's code there. A phone can show it, too. Two machines are in
# these sentences: “this computer” adds, and “the new computer” shows the code. Say each time which one is meant, and never just “the computer”
# or “it” where both fit. The words are those of the page on which a computer is added (`add-computer-page`). None of the sentences may sound
# as if the new computer were in the account when it isn't.
# changed: what the person was shown about the new computer is no longer so. That can be an attack, so the person has to look again.
# not_stored, interrupted, ended: somebody had said yes already, and the yes came to nothing.
# For add_not_found and key_retired, show the code or start again on the new computer.
# enroll_limit and key_limit read the same, because each device has a key, and removing a device is what a person can do about both.
computer_add_unfinished = { $reason ->
        [code_unreadable] This isn’t a code for adding a computer. Enter the twelve digits that the new computer shows, or scan its code.
        [wrong_code] The code didn’t match. The new computer shows another one now; use that.
        [too_many_codes] Too many codes didn’t work. Wait a while before you try again.
        [no_answer] The new computer didn’t answer in time. Check that it’s on and still shows a code.
        [update_here] { $computer ->
                [here] This computer’s { -connected-devices } is too old for this. Update it, then try again.
                [unnamed] { -connected-devices } on the computer that adds the new one is too old for this. Update it there, then try again.
               *[other] { -connected-devices } on { $computer } is too old for this. Update it there, then try again.
            }
        [update_there] { -connected-devices } on the new computer is too old for this. Update it there, then try again.
        [in_other_account] The new computer is already in another account. Take it out of that account first.
        [this_computer] { $computer ->
                [here] This is the code of this computer. Enter it on a device that you already have in your account.
                [unnamed] This is the code of the same computer on which you entered it. Enter it on a device that you already have in your account.
               *[other] This is the code of { $computer } itself. Enter it on a device that you already have in your account.
            }
        [not_enrolled] { $computer ->
                [here] This computer isn’t in your CortexKit account, so it can’t add another one.
                [unnamed] The computer that should add the new one isn’t in your CortexKit account, so it can’t add another one.
               *[other] { $computer } isn’t in your CortexKit account, so it can’t add another one.
            }
        [not_offered] Your account can’t add computers with a code yet.
        [not_connected] Your account can’t be reached at the moment. Check the internet connection.
        [busy] { $computer ->
                [here] This computer is already adding another one. Finish that first.
                [unnamed] That computer is already adding another one. Finish that first.
               *[other] { $computer } is already adding another one. Finish that first.
            }
        [changed] Something about the new computer changed in the meantime. Look at it again before you allow it.
        [over] This was already answered, or the time for it ran out.
        [already_joined] The new computer is in your account already. To take it out again, remove it from your account.
        [declined] You didn’t allow the new computer, so it wasn’t added.
        [not_stored] The new computer couldn’t save your answer, so it wasn’t added. Try again with a new code.
        [interrupted] { $computer ->
                [here] This computer restarted too early, so the new one wasn’t added. Try again with a new code.
                [unnamed] The computer that should add the new one restarted too early, so the new one wasn’t added. Try again with a new code.
               *[other] { $computer } restarted too early, so the new one wasn’t added. Try again with a new code.
            }
        [ended] The new computer didn’t join in time, so it wasn’t added. Try again with a new code.
        [add_not_found] No computer waits with this code any more. Show a new one there.
        [enroll_limit] Your account has as many devices as it can hold. Remove one first.
        [key_limit] Your account has as many devices as it can hold. Remove one first.
        [account_deletion_pending] Your account is about to be deleted, so no computer can be added.
        [approval_unavailable] Your account doesn’t take approvals at the moment. Try again later.
        [add_limit] Your account asks you to wait before you add another computer.
        [rate_limited] Your account asks you to wait before you try again.
        [challenge_limit] Your account asks you to wait before you try again.
        [enrolled_elsewhere] The new computer is already in another account. Take it out of that account first.
        [enroll_conflict] The new computer is in your account already.
        [key_retired] The new computer needs a new key for your account. Start again there.
       *[other] The new computer couldn’t be added. Try again with a new code.
    }
# The computer can't be reached. Whether it's off, asleep or offline can't be known from here.
computer_away = { $target ->
        [unnamed] { $since ->
                [missing] That computer can’t be reached. It may be off, asleep or offline.
               *[other] That computer hasn’t been reached since { $since }. It may be off, asleep or offline.
            }
       *[other] { $since ->
                [missing] { $target } can’t be reached. It may be off, asleep or offline.
               *[other] { $target } hasn’t been reached since { $since }. It may be off, asleep or offline.
            }
    }
# Something at the computer's address closed the connection without a word. The cause can't be known, and neither can it be known that it was
# the computer itself.
computer_hung_up = { $target ->
        [unnamed] The connection to that computer was closed without a reason being given.
       *[other] The connection to { $target } was closed without a reason being given.
    }
# Two paired computers couldn't exchange the lists of what they offer each other, so something of the other computer can be missing here.
computer_lists_failed = A paired computer couldn’t say what it offers, so something of it may be missing.
    .help = Update CortexKit on both computers.
# The target computer doesn't let this computer add devices of that kind.
computer_needs_permission = { $computer ->
        [here] { $target ->
                [unnamed] Another computer doesn’t let this computer add devices.
               *[other] { $target } doesn’t let this computer add devices.
            }
        [unnamed] { $target ->
                [unnamed] Another computer doesn’t let that computer add devices.
               *[other] { $target } doesn’t let that computer add devices.
            }
       *[other] { $target ->
                [unnamed] Another computer doesn’t let { $computer } add devices.
               *[other] { $target } doesn’t let { $computer } add devices.
            }
    }
    .help = { $target ->
        [unnamed] Allow it there.
       *[other] Allow it on { $target }.
    }
# The computer's CortexKit is too old for this device or for what was asked. Nothing was done.
computer_needs_update = { $target ->
        [unnamed] CortexKit on that computer is too old for this.
       *[other] CortexKit on { $target } is too old for this.
    }
    .help = Update it there.
# This computer was taken out of the account. Add it again with a sign-in, then pair it again.
computer_removed = { $computer ->
        [here] This computer was removed from your account.
        [unnamed] That computer was removed from your account.
       *[other] { $computer } was removed from your account.
    }
    .help = { $computer ->
        [here] To add it again, sign in here, then pair it.
        [unnamed] To add it again, sign in there, then pair it.
       *[other] To add it again, sign in there, then pair it.
    }
    .command = ck account login --pair
# This computer's data was brought to another computer, and its Fonsos work there now.
computer_replaced = { $computer ->
        [here] Another of your computers replaced this one on { DAY($at) }. Its Fonsos work on the other one now.
        [unnamed] Another of your computers replaced that computer on { DAY($at) }. Its Fonsos work on the other one now.
       *[other] Another of your computers replaced { $computer } on { DAY($at) }. Its Fonsos work on the other one now.
    }
    .help = { $computer ->
        [here] You can also keep this computer as a new one. Its Fonsos stay on the other one.
        [unnamed] You can also keep that computer as a new one. Its Fonsos stay on the other one.
       *[other] You can also keep { $computer } as a new one. Its Fonsos stay on the other one.
    }
    .command = ck callosum keep-as-new
# The computer said that CortexKit restarts there. It comes back within a minute.
computer_restarting = { $target ->
        [unnamed] CortexKit is restarting on that computer.
       *[other] CortexKit is restarting on { $target }.
    }
    .help = Try again in a minute.
# On the person's other devices, about a computer that was allowed but isn't connected yet. Somebody has to go to that computer and press the
# button there. Must not sound as if it went on by itself, or as if the button were on the device that shows this.
# In a translation the button has quotation marks and the same word as on its page (`button_continue` in `add-computer-page`).
computer_waiting_for_continue = { $target ->
        [unnamed] That computer waits for somebody to press Continue there.
       *[other] { $target } waits for somebody to press Continue there.
    }
# The connection ended before the answer came. The work may have happened; the app says so below.
connection_lost = { $target ->
        [unnamed] The connection to that computer was lost before the answer came.
       *[other] The connection to { $target } was lost before the answer came.
    }
# The device or its place in the account changed while it was being paired. Nothing was paired.
device_changed = Something about the device changed during the pairing, so it wasn’t paired.
    .help = Start again.
# The device isn't in the account any more, or it was removed during the pairing.
device_gone = The device isn’t in your account any more, so it wasn’t paired.
    .help = Check that it’s signed in to your account.
# The program couldn't use this device's own key.
device_key_unusable = This device couldn’t use its own key.
    .help = Start the app again. If this continues, pair the device again.
# A connection to a paired device ended because one side sent something that the other can't accept. It clears after the next good connection.
device_link_failed = The connection to a paired device ended with an error.
    .help = If this continues, update CortexKit on both devices.
# This device is in the account but hasn't read the account's list of devices yet.
device_list_missing = The list of your devices hasn’t arrived yet.
    .help = Check the internet connection and wait a moment.
# This device's program is too old for the computer or for the account service. Nothing was done.
device_needs_update = This version of Alfonso is too old for this.
    .help = Update Alfonso.
# The device that was chosen can't be paired now, for example because it's paired already or left the account.
device_not_pairable = The device that you chose can’t be paired at the moment.
    .help = Look at the list again, then choose it once more.
# The saved devices and permission groups couldn't be read or applied.
device_settings_unread = The saved settings of your paired devices couldn’t be read.
    .help = Restart { -connected-devices }. If this continues, let CortexKit check itself.
    .command = ck doctor
# No device is connected, and at least one can't be used until something changes. A device that sleeps or is off never causes this. The others
# may be able to connect.
devices_cannot_connect = None of your paired devices is connected, and at least one of them can’t connect.
    .help = Look at the devices to see the reason.
# An older device list was put back, and nobody can tell which of its devices were unpaired since, so none may connect.
devices_held = An older device list was put back, and it isn’t known which devices you had unpaired since. So no device may connect.
    .help = Pair the devices again that you want to use.
# The record of what devices did here was changed or lost a part. Nothing can be repaired by the person; a report helps.
history_broken = { $computer ->
        [here] The record of what devices did on this computer is damaged. Something in it was changed or is missing.
        [unnamed] The record of what devices did on that computer is damaged. Something in it was changed or is missing.
       *[other] The record of what devices did on { $computer } is damaged. Something in it was changed or is missing.
    }
    .help = Send a diagnostic report, so that the cause can be found.
# What devices do here isn't being recorded at the moment. The devices work.
history_not_kept = { $computer ->
        [here] What devices do on this computer isn’t being recorded at the moment.
        [unnamed] What devices do on that computer isn’t being recorded at the moment.
       *[other] What devices do on { $computer } isn’t being recorded at the moment.
    }
    .help = Let CortexKit check itself.
    .command = ck doctor
# Another computer runs with the same identity, usually after a home folder was copied. Whose computer it is isn't known, so the sentence never
# says that it's the person's. Devices reach now one, now the other. There's no command, because nobody could tell on which of the two it has to be
# typed.
identity_in_two_places = { $computer ->
        [here] Another computer uses the same CortexKit identity as this one, for example after a home folder was copied. As long as that’s so, your devices sometimes reach one and sometimes the other.
        [unnamed] Another computer uses the same CortexKit identity as that computer, for example after a home folder was copied. As long as that’s so, your devices sometimes reach one and sometimes the other.
       *[other] Another computer uses the same CortexKit identity as { $computer }, for example after a home folder was copied. As long as that’s so, your devices sometimes reach one and sometimes the other.
    }
    .help = Remove CortexKit from the one that you don’t want to keep. Its settings and data stay.
# The vault doesn’t have this computer’s identity any more, so no paired device can connect. Put the vault’s earlier data back. If you don’t
# have it, the command makes this computer a new one, and then every device has to be paired again. That’s a real loss, so no translation may
# make it sound smaller.
identity_missing = { $computer ->
        [here] This computer’s identity isn’t in the vault any more, so no device can connect to the computer.
        [unnamed] That computer’s identity isn’t in the vault any more, so no device can connect to the computer.
       *[other] The identity of { $computer } isn’t in the vault any more, so no device can connect to the computer.
    }
    .help = { $computer ->
        [here] Put the earlier data of the vault back. If you don’t have it, this computer can start as a new one; you then pair your devices again.
        [unnamed] Put the earlier data of the vault back. If you don’t have it, that computer can start as a new one; you then pair your devices with it again.
       *[other] Put the earlier data of the vault back. If you don’t have it, { $computer } can start as a new one; you then pair your devices with it again.
    }
    .command = ck callosum start-anew
# The vault’s data is from another computer, so no paired device can connect. Put this computer’s own vault data back. If you don’t have it,
# the command makes this computer a new one, and then every device has to be paired again. That’s a real loss, so no translation may make it
# sound smaller.
identity_of_another_computer = { $computer ->
        [here] The vault on this computer holds the identity of another computer, so no device can connect.
        [unnamed] The vault on that computer holds the identity of another computer, so no device can connect.
       *[other] The vault on { $computer } holds the identity of another computer, so no device can connect.
    }
    .help = { $computer ->
        [here] Put this computer’s own vault data back. If you don’t have it, this computer can start as a new one; you then pair your devices again.
        [unnamed] Put that computer’s own vault data back. If you don’t have it, that computer can start as a new one; you then pair your devices with it again.
       *[other] Put { $computer }’s own vault data back. If you don’t have it, { $computer } can start as a new one; you then pair your devices with it again.
    }
    .command = ck callosum start-anew
# This computer's own identity lies beside its place in the vault, under another name. That's only so after an update was undone on a computer that
# had started anew. The command puts it back, and nothing has to be paired again. $name is that other name, such as identity.before-3. It
# belongs to the end of the command, where the code of this crate writes it, because a command in this file has no values.
identity_put_aside = { $computer ->
        [here] This computer’s own identity was put aside in the vault, so no device can connect to the computer.
        [unnamed] That computer’s own identity was put aside in the vault, so no device can connect to the computer.
       *[other] The identity of { $computer } was put aside in the vault, so no device can connect to the computer.
    }
    .help = { $computer ->
        [here] Run the command to put it back. Then restart { -connected-devices } with: ck module restart callosum
        [unnamed] Run the command on that computer to put it back. Then restart { -connected-devices } there with: ck module restart callosum
       *[other] Run the command on { $computer } to put it back. Then restart { -connected-devices } there with: ck module restart callosum
    }
    .command = ck auth module-secret put-back --module callosum --name
# The vault hasn't answered yet, so this computer's key isn't loaded and no device can connect.
identity_waiting = { -connected-devices } is waiting for the { -credential-vault }. Until it answers, no device can connect.
# A fault of Connected Devices that the person can't solve.
internal_fault = { -connected-devices } made a mistake.
    .help = If this happens again, send a diagnostic report.
# No answer came in time. The work may have happened; the app says so below.
no_answer_in_time = { $target ->
        [unnamed] That computer didn’t answer in time.
       *[other] { $target } didn’t answer in time.
    }
# This device has no network.
no_network = This device isn’t connected to a network.
# The computer's network interfaces couldn't be listed, so its addresses may be out of date for other devices.
no_network_address = { $computer ->
        [here] This computer’s network addresses couldn’t be read, so devices may not find it directly.
        [unnamed] That computer’s network addresses couldn’t be read, so devices may not find it directly.
       *[other] The network addresses of { $computer } couldn’t be read, so devices may not find it directly.
    }
    .help = Check the computer’s network connection.
# Neither a direct connection nor one through the account could be opened.
no_way_to_computer = No connection to the computer could be opened.
    .help = Check the internet connection of both devices.
# A phone couldn't reach this computer: no address accepts connections, and the account isn't connected.
nobody_can_connect = { $computer ->
        [here] A phone can’t reach this computer at the moment.
        [unnamed] A phone can’t reach that computer at the moment.
       *[other] A phone can’t reach { $computer } at the moment.
    }
    .help = Check the internet connection of the computer.
# The computer doesn't allow this device to do that. With `device`, it's a computer that isn't allowed to: the one that was asked first and passes
# the answer on.
not_allowed_there = { $device ->
        [missing] { $target ->
                [unnamed] That computer doesn’t allow this device to do that.
               *[other] { $target } doesn’t allow this device to do that.
            }
        [unnamed] { $target ->
                [unnamed] That computer isn’t allowed to do that on the other one.
               *[other] That computer isn’t allowed to do that on { $target }.
            }
       *[other] { $target ->
                [unnamed] { $device } isn’t allowed to do that on the other computer.
               *[other] { $device } isn’t allowed to do that on { $target }.
            }
    }
    .help = { $device ->
        [missing] { $target ->
                [unnamed] Allow it for this device there.
               *[other] Allow it for this device on { $target }.
            }
        [unnamed] { $target ->
                [unnamed] Allow it on the other computer.
               *[other] Allow it for that computer on { $target }.
            }
       *[other] { $target ->
                [unnamed] Allow it for { $device } on the other computer.
               *[other] Allow it for { $device } on { $target }.
            }
    }
# Only certain programs on this computer may ask for that. Nothing was done.
not_from_this_program = This program isn’t allowed to ask for that.
# This computer isn't in a CortexKit account yet, so it can't pair with anything.
not_in_account = { $computer ->
        [here] This computer isn’t in your CortexKit account yet.
        [unnamed] That computer isn’t in your CortexKit account yet.
       *[other] { $computer } isn’t in your CortexKit account yet.
    }
    .help = { $computer ->
        [here] Sign in here first.
        [unnamed] Sign in there first.
       *[other] Sign in there first.
    }
    .command = ck account login --pair
# This device has no pairing with the computer.
not_paired = { $target ->
        [unnamed] This device isn’t paired with that computer.
       *[other] This device isn’t paired with { $target }.
    }
    .help = Pair them.
# The connection ended before the change was sent. Nothing was done; the same can be sent again.
not_sent = { $target ->
        [unnamed] The connection to that computer was lost before this was sent.
       *[other] The connection to { $target } was lost before this was sent.
    }
# A paired device knows a newer key of this computer than the computer itself, usually after an older backup was put back. What that device seals
# for the computer can't be opened there until the two are paired again. Nobody has to know what “sealed” is, so the sentence says what may not
# arrive.
older_data_here = { $computer ->
        [here] A paired device knows newer keys of this computer than the computer itself. Maybe an older backup was put back. For now, notifications and messages from that device may not reach the computer.
        [unnamed] A paired device knows newer keys of that computer than the computer itself. Maybe an older backup was put back. For now, notifications and messages from that device may not reach the computer.
       *[other] A paired device knows newer keys of { $computer } than the computer itself. Maybe an older backup was put back. For now, notifications and messages from that device may not reach the computer.
    }
    .help = { $device ->
        [missing] Unpair the two, then pair them again.
        [unnamed] Unpair the two, then pair them again.
       *[other] Unpair { $device }, then pair it again.
    }
# The computer no longer knows how an earlier change ended.
outcome_forgotten = { $target ->
        [unnamed] That computer no longer knows how this ended.
       *[other] { $target } no longer knows how this ended.
    }
    .help = Look there to see how it stands.
# The device is already paired in another way, for example as a computer.
paired_otherwise = The device is already paired in another way.
    .help = Unpair it first.
# Another pairing is going on. It ends after a few minutes at most.
pairing_busy = { $for ->
        [missing] Another pairing is still going on.
       *[other] Another pairing is still going on. Try again in { $for }.
    }
# The two devices were unpaired or paired again while the person was asked. Nothing was changed.
pairing_changed_meanwhile = { $target ->
        [unnamed] The pairing with that computer changed in the meantime, so nothing was done.
       *[other] The pairing with { $target } changed in the meantime, so nothing was done.
    }
    .help = Look at the device again, then repeat it.
# Somebody said no, on this device or on the other one. Nothing was paired.
pairing_declined = { $where ->
        [here] You declined the pairing.
        [there] The pairing was declined on the other device.
       *[other] The pairing was declined.
    }
# Nobody answered in time. Nothing was paired.
pairing_expired = Nobody answered in time, so nothing was paired.
    .help = Start again on both devices.
# The pairing failed for a reason that the person can't change.
pairing_failed = The pairing failed.
    .help = Start again on both devices.
# The other device couldn't finish the pairing, or the connection to it was lost.
pairing_failed_there = { $target ->
        [unnamed] The pairing with that computer couldn’t be finished.
       *[other] The pairing with { $target } couldn’t be finished.
    }
    .help = Look there for the reason.
# The pairing broke off on this device. The other one may show it as paired.
pairing_interrupted = The pairing was interrupted.
    .help = If the other device shows this one as paired, unpair it there. Then start again.
# The person didn't confirm the words on this device. Nothing was saved here.
pairing_not_confirmed = You didn’t confirm the words, so nothing was paired here.
    .help = If the computer shows this device as paired, unpair it there.
# This pairing has ended: its time was over, it was stopped, or a newer one took its place. Nothing was paired. Never as if two devices had been
# unpaired.
pairing_over = This pairing attempt is over.
    .help = Start a new one.
# The computer ended the pairing: somebody declined there, the words were typed wrong, or it couldn't finish. Only the computer knows which, so
# the sentence must not sound as if somebody had said no.
pairing_refused = The computer ended this pairing attempt.
    .help = Look at the computer for the reason, then start again with a new code.
# The other device took the connection, but no pairing came of it. The cause can't be known.
pairing_unanswered = The other device didn’t finish the pairing.
    .help = Start again with a new code.
# The part of CortexKit that was asked doesn't answer on that computer.
part_not_answering = { $target ->
        [unnamed] { $part } doesn’t answer on that computer.
       *[other] { $part } doesn’t answer on { $target }.
    }
# The computer doesn't have the part that was asked, or doesn't offer it to this device.
part_not_offered = { $target ->
        [unnamed] That computer doesn’t offer { $part }.
       *[other] { $target } doesn’t offer { $part }.
    }
# The data of that part is being brought back from a backup on that computer, which can take hours. Nothing was done, and what was asked for
# isn't done later either.
part_restoring = { $target ->
        [unnamed] On that computer, { $part } is being brought back from a backup. This can take hours.
       *[other] On { $target }, { $part } is being brought back from a backup. This can take hours.
    }
# The part of CortexKit that was asked is starting on that computer. Nothing was done; the same can be asked again.
part_starting = { $target ->
        [unnamed] { $part } is starting on that computer.
       *[other] { $part } is starting on { $target }.
    }
# This computer is back in the account and waits to hear from another computer which shared permissions were taken away meanwhile. Shared
# permissions are those that the person has given for all computers at once.
permissions_paused = { $computer ->
        [here] Permissions that you gave for all your computers don’t count on this computer for now. It was out of your account for a while and first has to ask another of your computers whether you’ve revoked any since.
        [unnamed] Permissions that you gave for all your computers don’t count on that computer for now. It was out of your account for a while and first has to ask another of your computers whether you’ve revoked any since.
       *[other] Permissions that you gave for all your computers don’t count on { $computer } for now. It was out of your account for a while and first has to ask another of your computers whether you’ve revoked any since.
    }
    .help = Turn on another of your computers.
# Changes to shared permissions from the person's other computers couldn't be read since the given time, so one that was taken away can still count
# here. That's the danger, so it stands first. “Elsewhere” in the second form, because “another computer” and “that computer” would sound like one.
permissions_unread = { $computer ->
        [here] A permission that you revoked on another computer may still count on this computer, because it hasn’t been able to read changes from your other computers since { $since }.
        [unnamed] A permission that you revoked elsewhere may still count on that computer, because it hasn’t been able to read changes from your other computers since { $since }.
       *[other] A permission that you revoked on another computer may still count on { $computer }, because it hasn’t been able to read changes from your other computers since { $since }.
    }
    .help = Make sure that your main computer is on. If it is, send a diagnostic report.
    .command = ck doctor --issue
# It's no fault: some parts of CortexKit here wait for permissions that the person has given for all computers at once, and only the main computer
# can hand them out. They ask again by themselves. $target is the main computer, $computer the one that waits.
permissions_wait_for_main = { $computer ->
        [here] { $target ->
                [unnamed] Some parts of { -cortexkit } on this computer can’t use the permissions that you gave for all your computers at the moment, because your main computer can’t be reached.
               *[other] Some parts of { -cortexkit } on this computer can’t use the permissions that you gave for all your computers at the moment, because your main computer, { $target }, can’t be reached.
            }
        [unnamed] { $target ->
                [unnamed] Some parts of { -cortexkit } on that computer can’t use the permissions that you gave for all your computers at the moment, because your main computer can’t be reached.
               *[other] Some parts of { -cortexkit } on that computer can’t use the permissions that you gave for all your computers at the moment, because your main computer, { $target }, can’t be reached.
            }
       *[other] { $target ->
                [unnamed] Some parts of { -cortexkit } on { $computer } can’t use the permissions that you gave for all your computers at the moment, because your main computer can’t be reached.
               *[other] Some parts of { -cortexkit } on { $computer } can’t use the permissions that you gave for all your computers at the moment, because your main computer, { $target }, can’t be reached.
            }
    }
    .help = { $target ->
        [unnamed] Turn on your main computer and check its connection.
       *[other] Turn on { $target } and check its connection.
    }
# The phone isn't a paired and verified phone here any more.
phone_not_verified = { $computer ->
        [here] The phone is no longer paired and verified on this computer.
        [unnamed] The phone is no longer paired and verified on that computer.
       *[other] The phone is no longer paired and verified on { $computer }.
    }
    .help = Pair it again.
# Another program had the usual port, so Connected Devices took the next free one. Nothing to do, except for a firewall rule. Both are port numbers
# and stand as they are, without separators.
port_moved = Port { $taken } was in use, so { -connected-devices } uses port { $used }.
    .help = There’s nothing to do, unless you’ve made a firewall rule for the old port. Then change it.
# The person switched off tools of other computers in the settings of this computer. Nothing was done.
remote_tools_off = { $computer ->
        [here] Tools on other computers are switched off for this computer.
        [unnamed] Tools on other computers are switched off for that computer.
       *[other] Tools on other computers are switched off for { $computer }.
    }
    .help = You can switch them on in the settings of { -connected-devices }.
# A shared permission was taken away in a form that this version can't read, so it may still count here until the update.
removal_too_new = { $computer ->
        [here] This computer can’t read which permission you revoked, because that was done on a computer with a newer CortexKit.
        [unnamed] That computer can’t read which permission you revoked, because that was done on a computer with a newer CortexKit.
       *[other] { $computer } can’t read which permission you revoked, because that was done on a computer with a newer CortexKit.
    }
    .help = { $computer ->
        [here] Update CortexKit on this computer. Until then, the permission may still count here.
        [unnamed] Update CortexKit on the computer with the older version. Until then, the permission may still count there.
       *[other] Update CortexKit on { $computer }. Until then, the permission may still count there.
    }
# The computer proved that it no longer accepts this device. Pair it again.
removed_by_computer = { $target ->
        [unnamed] That computer no longer accepts this device.
       *[other] { $target } no longer accepts this device.
    }
    .help = Pair them again.
# The router ended the port mapping. Devices still connect in the local network and through the account.
router_port_lost = The router no longer lets your devices in directly from outside. Outside your network, they connect through your account.
    .help = Check the UPnP setting of your router.
# The other computer has the same id as another one of the person's, usually because it's a copy of it.
same_computer_id = { $target ->
        [unnamed] That computer has the same ID as another of your computers. One of them is probably a copy of the other.
       *[other] { $target } has the same ID as another of your computers. One of them is probably a copy of the other.
    }
    .help = Set up CortexKit from scratch on the copy.
# The saved request to join an account can't be read, so this computer can't sign in before it's removed.
saved_request_unreadable = { $computer ->
        [here] This computer’s saved request to join your account can’t be read.
        [unnamed] That computer’s saved request to join your account can’t be read.
       *[other] The saved request of { $computer } to join your account can’t be read.
    }
    .help = { $computer ->
        [here] Remove the request, then sign in again.
        [unnamed] Remove the request there, then sign in again.
       *[other] Remove the request there, then sign in again.
    }
    .command = ck callosum join cancel
# Connected Devices runs with its built-in settings until the person approves the saved ones.
settings_not_approved = { -connected-devices } uses its built-in settings until you approve yours.
    .help = Look at your settings and approve them.
# The settings of Connected Devices have a mistake, so they aren't used.
settings_refused = The settings of { -connected-devices } have a mistake, so they aren’t used.
    .help = Correct them.
# The switch for something shared with a device doesn't exist any more. Nothing was changed.
sharing_switch_gone = This switch isn’t there any more for that device.
    .help = Look at the device again.
# The sign-in to the account couldn't be renewed and ends soon. Connected Devices goes on trying.
sign_in_ending = { $computer ->
        [here] The sign-in to your CortexKit account couldn’t be renewed. It ends on { DAY($at) }.
        [unnamed] That computer’s sign-in to your CortexKit account couldn’t be renewed. It ends on { DAY($at) }.
       *[other] The sign-in of { $computer } to your CortexKit account couldn’t be renewed. It ends on { DAY($at) }.
    }
    .help = { $computer ->
        [here] It’s tried again by itself. If the sign-in has ended, sign in again.
        [unnamed] It’s tried again by itself. If the sign-in has ended, sign in there again.
       *[other] It’s tried again by itself. If the sign-in has ended, sign in there again.
    }
    .command = ck account login --pair
# Only a part of this computer's sign-in to the account is left, for example after a restore. Sign in again.
sign_in_needed = { $computer ->
        [here] This computer has to sign in to your CortexKit account again.
        [unnamed] That computer has to sign in to your CortexKit account again.
       *[other] { $computer } has to sign in to your CortexKit account again.
    }
    .help = { $computer ->
        [here] Sign in again.
        [unnamed] Sign in there again.
       *[other] Sign in there again.
    }
    .command = ck account login --pair
# Some paired devices can't be used until something changes. A device that sleeps or is off doesn't count.
some_devices_cannot_connect = { $count ->
        [one] { $total ->
                [1] The paired device can’t connect.
               *[other] One of { $total } paired devices can’t connect.
            }
       *[other] { $count } of { $total } paired devices can’t connect.
    }
    .help = Look at the devices to see the reason for each.
# CortexKit is starting on the computer. Nothing was done; the same can be asked again.
still_starting = { $target ->
        [unnamed] CortexKit is still starting on that computer.
       *[other] CortexKit is still starting on { $target }.
    }
# The database of Connected Devices with the paired devices and their permissions is damaged or can't be read. The command below repairs it, and
# nearly always the devices stay paired. Only if the list of devices itself is damaged, the person starts with an empty one and pairs them again;
# the button opens the page that says how.
store_damaged = { $computer ->
        [here] The data about your paired devices on this computer is damaged or can’t be read.
        [unnamed] The data about your paired devices on that computer is damaged or can’t be read.
       *[other] The data about your paired devices on { $computer } is damaged or can’t be read.
    }
    .help = Repair the data with the command below. Your devices usually stay paired. If the data can’t be repaired, the linked page says what to do.
    .command = ck doctor --fix
    .link = https://docs.cortexkit.io/callosum/#repair-a-damaged-store
# The log of recent changes beside the database has grown over 256 MiB. A restart of Connected Devices shrinks it.
store_log_large = The database of { -connected-devices } takes up much more space than it needs.
    .help = Restart { -connected-devices }.
# The computer was removed from the account. Nothing was done.
target_left_account = { $target ->
        [unnamed] That computer isn’t in your account any more.
       *[other] { $target } isn’t in your account any more.
    }
# What was sent, or the answer to it, is larger than the connection takes.
too_large = { $most ->
        [missing] That’s too large for the connection.
       *[other] That’s too large for the connection. At most { $most } are possible.
    }
# The computer takes no more changes from this device, because too many earlier ones are unconfirmed. Nothing was done. The two devices confirm
# them, not the person. With `device`, that's the computer that was asked first and passes the answer on. It confirms them
# without an app, as long as it's on.
too_many_unconfirmed = { $device ->
        [missing] { $target ->
                [unnamed] That computer takes no more changes from this device, because too many earlier ones are still unconfirmed.
               *[other] { $target } takes no more changes from this device, because too many earlier ones are still unconfirmed.
            }
        [unnamed] { $target ->
                [unnamed] That computer can’t send any more changes to the other one, because too many earlier ones are still unconfirmed.
               *[other] { $target } takes no more changes from that computer, because too many earlier ones are still unconfirmed.
            }
       *[other] { $target ->
                [unnamed] The other computer takes no more changes from { $device }, because too many earlier ones are still unconfirmed.
               *[other] { $target } takes no more changes from { $device }, because too many earlier ones are still unconfirmed.
            }
    }
    .help = { $device ->
        [missing] Leave the app open for a minute, so that they’re confirmed.
        [unnamed] Leave that computer on for a minute, so that they’re confirmed.
       *[other] Leave { $device } on for a minute, so that they’re confirmed.
    }
# Too much goes on between the two devices at once. Nothing was done; the same can be asked again.
too_much_at_once = { $target ->
        [unnamed] Too much is going on with that computer at once.
       *[other] Too much is going on with { $target } at once.
    }
    .help = Wait a moment.
# An older device list was put back. Devices that had been unpaired since were unpaired again. Nothing to do.
unpaired_again = { $count ->
        [one] A device that you had unpaired was unpaired again, after an older device list was put back.
       *[other] { $count } devices that you had unpaired were unpaired again, after an older device list was put back.
    }
    .help = { $count ->
        [one] If you want to use it, pair it again.
       *[other] If you want to use one of them, pair it again.
    }
# A device that isn't paired yet can't be used until something changes. The paired ones are fine.
unpaired_device_fault = A device that isn’t paired yet can’t connect.
    .help = Look at the device to see the reason.
# The record of unpaired devices is damaged or can't be read. Everything else works, but paired devices can't be brought back from a backup until
# it's repaired.
unpaired_record_damaged = The record of the devices that you unpaired is damaged or can’t be read. Until it’s repaired, paired devices can’t be brought back from a backup. Everything else works.
    .help = Send a diagnostic report, so that it can be repaired.
# The vault is too old for this version of Connected Devices, so no device can connect. Update the vault.
vault_too_old = { -connected-devices } can’t start, because the { -credential-vault } is too old.
    .help = Update the { -credential-vault }.
# The four words that were typed don't match the ones on the phone. Nothing was paired.
words_wrong = The words that were typed don’t match the ones on the phone.
    .help = Start again with a new code.
# This computer was signed in to another account than the one that it was in before. Until the person says yes to the question
# keep_work_in_new_account below, its Fonsos can't use the keys that are saved on it, or what the person allowed them before. “Its” is always the
# computer. The help says what comes after the yes: the devices that were paired in the former account have to be paired again.
work_not_confirmed = { $computer ->
        [here] This computer is in another account than before. Its Fonsos can’t use saved keys and permissions until you allow it.
        [unnamed] That computer is in another account than before. Its Fonsos can’t use saved keys and permissions until you allow it there.
       *[other] { $computer } is in another account than before. Its Fonsos can’t use saved keys and permissions until you allow it there.
    }
    .help = { $computer ->
        [here] Nothing was deleted. After you allow it, this computer’s work goes on. Then pair the devices from the former account again.
        [unnamed] Nothing was deleted. After you allow it there, that computer’s work goes on. Then pair the devices from the former account with it again.
       *[other] Nothing was deleted. After you allow it on { $computer }, the work there goes on. Then pair the devices from the former account with it again.
    }
    .command = ck callosum use-shared-permissions
# The device isn't of the kind that was chosen, for example a computer and not a phone.
wrong_kind_of_device = The device is of another kind than you chose.
    .help = Choose the right kind and start again.

### Phrases: the texts of the card that a computer files after its return into the account

# What the answer to wait for the other computers means: until one of them is on, Fonsos on this computer ask each time. A line below the button, without a full stop.
ask_until_then = Fonsos on { $target } ask you each time until then

# Which computer it is, and the day since which it's in the person's account again.
back_in_account = { $target }, back in your account since { DAY($since) }

# Stands before the names of the person's other computers that couldn't be reached.
could_not_reach = Couldn’t reach

# What happens without an answer: until another of the person's computers is on, Fonsos on this computer go on asking each time.
go_on_asking = Fonsos on { $target } go on asking you each time until another of your computers is on.

# The risk: what the person took away on another computer, while this one was out of the account, would be allowed on this one again until that computer is on.
removed_allowed_again = What you took away on another computer meanwhile would be allowed on { $target } again until that computer is on

# What the yes means: Fonsos on this computer no longer ask about what the person allowed for all computers. A line below the button, without a full stop.
stop_asking = Fonsos on { $target } no longer ask about what you allowed for all your computers

# Stands before the name of the computer that asks.
this_computer = This computer

# The names of the computers that couldn't be reached.
unreached_computers = { $computers }

# The question of the card: may this computer use the permissions for all the person's computers again, before it has heard from the others?
use_permissions_again = Use the permissions for all your computers again?

# The question with the computer's name: may Fonsos on it use what the person allowed for all computers?
use_permissions_here = Let Fonsos on { $target } use what you allowed for all your computers?

# The yes. "Them" are the permissions for all the person's computers.
use_them_now = Use them now

# The no: wait until one of the person's other computers is on.
wait_for_others = Wait for the others

# Stands before the risk of the yes.
what_can_happen = What can happen

### Phrases: the questions of "Verify it's you"

# A value that comes only with some words of a choice has a `[missing]` form here, because the list calls it optional. If a program leaves out
# such a value by mistake, this form doesn’t have the English that the program sent, and the app shows the program’s English instead.

# Asked when the CortexKit account presents another signing key. Yes trusts that key on this computer; the warning tells the person when it is safe to do so.
accept_new_account_key = { $computer ->
        [here] Accept the new signing key of your CortexKit account on this computer? Say yes only if CortexKit support asked you to. Otherwise somebody may be pretending to be the account service.
        [unnamed] Accept the new signing key of your CortexKit account on one of your computers? Say yes only if CortexKit support asked you to. Otherwise somebody may be pretending to be the account service.
       *[other] Accept the new signing key of your CortexKit account on { $computer }? Say yes only if CortexKit support asked you to. Otherwise somebody may be pretending to be the account service.
    }

# The successor of the question below, which older versions still ask. It has the same values and adds one fact.
# Asked on a device that the person has already, after the code of a new computer was entered there. Yes puts that computer into the account and
# pairs it. A wrong yes lets a stranger use everything, so what it gets stands right after the question and is never softened.
# $name: what the new computer calls itself. Whoever sits there chose that name, so it stands in quotation marks. “It” is always the new
# computer. $scope and $others: whether it works only with the computer that asks, or also with so many others.
# “It may add others later”: “others” are other computers, and “may” means that it’s allowed to, not that it perhaps will. It can add them by
# itself, and the computer that asks now doesn’t ask again. Use words that can’t mean keys, people or a maybe.
# $network: a computer on another network than the one that asks waits for ten minutes because of that, and this is a warning.
# $replaces: the computer whose pairing ends with this yes. It can have the same name as the new one.
# A window of the system shows no more than 200 characters with the names, so the forms with several additions may be shorter than the others,
# but they leave nothing out. A test counts.
add_computer_that_may_add = { $network ->
        [other] { $replacement ->
                [yes] Add “{ $name }”? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and others. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and others. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and others. It may add others later.
                                    }
                                [1] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and one other. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and one other. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and one other. It may add others later.
                                    }
                               *[other] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and { $others } others. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and { $others } others. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and { $others } others. It may add others later.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] It can use your sign-ins and keys, and works with this computer. It may add others later.
                                [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval. It may add others later.
                               *[other] It can use your sign-ins and keys, and works with { $computer }. It may add others later.
                            }
                    } It’s on another network and waits ten minutes. { $replaces ->
                        [missing] It replaces an earlier entry.
                       *[other] It replaces “{ $replaces }”.
                    }
               *[no] Add “{ $name }”? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and others. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and others. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and others. It may add others later.
                                    }
                                [1] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and one other. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and one other. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and one other. It may add others later.
                                    }
                               *[other] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and { $others } others. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and { $others } others. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and { $others } others. It may add others later.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] It can use your sign-ins and keys, and works with this computer. It may add others later.
                                [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval. It may add others later.
                               *[other] It can use your sign-ins and keys, and works with { $computer }. It may add others later.
                            }
                    } It’s on another network and waits ten minutes.
            }
       *[same] { $replacement ->
                [yes] Add “{ $name }”? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and others. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and others. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and others. It may add others later.
                                    }
                                [1] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and one other. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and one other. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and one other. It may add others later.
                                    }
                               *[other] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and { $others } others. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and { $others } others. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and { $others } others. It may add others later.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] It can use your sign-ins and keys, and works with this computer. It may add others later.
                                [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval. It may add others later.
                               *[other] It can use your sign-ins and keys, and works with { $computer }. It may add others later.
                            }
                    } { $replaces ->
                        [missing] It replaces an earlier entry.
                       *[other] It replaces “{ $replaces }”.
                    }
               *[no] Add “{ $name }”? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and others. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and others. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and others. It may add others later.
                                    }
                                [1] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and one other. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and one other. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and one other. It may add others later.
                                    }
                               *[other] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and { $others } others. It may add others later.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and { $others } others. It may add others later.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and { $others } others. It may add others later.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] It can use your sign-ins and keys, and works with this computer. It may add others later.
                                [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval. It may add others later.
                               *[other] It can use your sign-ins and keys, and works with { $computer }. It may add others later.
                            }
                    }
            }
    }

# Asked on a device that the person has already, after the code of a new computer was entered there. Yes puts that computer into the account and
# pairs it. A wrong yes lets a stranger use everything, so what it gets stands right after the question and is never softened.
# $name: what the new computer calls itself. Whoever sits there chose that name, so it stands in quotation marks. “It” is always the new
# computer. $scope and $others: whether it works only with the computer that asks, or also with so many others.
# $network: a computer from another network has to wait for ten minutes, and this is a warning. “Your network” is the one of the asking computer.
# $replaces: the computer whose pairing ends with this yes. It can have the same name as the new one.
# A window of the system shows no more than 200 characters, so the form with every addition may be shorter than the others, but it leaves
# nothing out. A test counts.
add_computer_to_account = { $network ->
        [other] { $replacement ->
                [yes] Add “{ $name }”? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and others.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and others.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and others.
                                    }
                                [1] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and one other.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and one other.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and one other.
                                    }
                               *[other] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and { $others } others.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and { $others } others.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and { $others } others.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] It can use your sign-ins and keys, and works with this computer.
                                [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval.
                               *[other] It can use your sign-ins and keys, and works with { $computer }.
                            }
                    } It isn’t on your network, so it has to wait ten minutes. { $replaces ->
                        [missing] It replaces an earlier entry.
                       *[other] It replaces “{ $replaces }”.
                    }
               *[no] Add “{ $name }”? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and others.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and others.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and others.
                                    }
                                [1] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and one other.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and one other.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and one other.
                                    }
                               *[other] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and { $others } others.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and { $others } others.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and { $others } others.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] It can use your sign-ins and keys, and works with this computer.
                                [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval.
                               *[other] It can use your sign-ins and keys, and works with { $computer }.
                            }
                    } It isn’t on your network, so it has to wait ten minutes.
            }
       *[same] { $replacement ->
                [yes] Add “{ $name }”? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and others.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and others.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and others.
                                    }
                                [1] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and one other.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and one other.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and one other.
                                    }
                               *[other] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and { $others } others.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and { $others } others.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and { $others } others.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] It can use your sign-ins and keys, and works with this computer.
                                [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval.
                               *[other] It can use your sign-ins and keys, and works with { $computer }.
                            }
                    } { $replaces ->
                        [missing] It replaces an earlier entry.
                       *[other] It replaces “{ $replaces }”.
                    }
               *[no] Add “{ $name }”? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and others.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and others.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and others.
                                    }
                                [1] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and one other.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and one other.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and one other.
                                    }
                               *[other] { $computer ->
                                        [here] It can use your sign-ins and keys, and works with this computer and { $others } others.
                                        [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval and { $others } others.
                                       *[other] It can use your sign-ins and keys, and works with { $computer } and { $others } others.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] It can use your sign-ins and keys, and works with this computer.
                                [unnamed] It can use your sign-ins and keys, and works with the computer asking for approval.
                               *[other] It can use your sign-ins and keys, and works with { $computer }.
                            }
                    }
            }
    }

# Asked before Alfonso can answer another computer's approval requests. Yes lets Alfonso on this computer answer them; target is the name of the computer that sends the requests.
allow_alfonso_to_answer_approvals = { $computer ->
        [here] Let Alfonso on this computer answer approvals from “{ $target }”?
        [unnamed] Let Alfonso on one of your computers answer approvals from “{ $target }”?
       *[other] Let Alfonso on { $computer } answer approvals from “{ $target }”?
    }

# Asked when turning actions back on for a paired device. Yes lets device use the actions here. Availability distinguishes actions available now, future actions with titles, and future actions without titles. Actions is the ready comma-separated list of titles; has_more says whether more counts omitted titles.
allow_device_actions = { $availability ->
        [future_unlisted] { $computer ->
                [here] Let “{ $device }” use these actions here when they become available?
                [unnamed] Let “{ $device }” use these actions on one of your computers when they become available?
               *[other] Let “{ $device }” use these actions on { $computer } when they become available?
            }
        [future_listed] { $actions ->
                [missing] { $computer ->
                        [here] Let “{ $device }” use these actions here when they become available?
                        [unnamed] Let “{ $device }” use these actions on one of your computers when they become available?
                       *[other] Let “{ $device }” use these actions on { $computer } when they become available?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] Let “{ $device }” use these actions here when they become available: { $actions }?
                                [unnamed] Let “{ $device }” use these actions on one of your computers when they become available: { $actions }?
                               *[other] Let “{ $device }” use these actions on { $computer } when they become available: { $actions }?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] Let “{ $device }” use these actions here when they become available: { $actions } and more?
                                        [unnamed] Let “{ $device }” use these actions on one of your computers when they become available: { $actions } and more?
                                       *[other] Let “{ $device }” use these actions on { $computer } when they become available: { $actions } and more?
                                    }
                               *[other] { $computer ->
                                        [here] Let “{ $device }” use these actions here when they become available: { $actions } and { $more } more?
                                        [unnamed] Let “{ $device }” use these actions on one of your computers when they become available: { $actions } and { $more } more?
                                       *[other] Let “{ $device }” use these actions on { $computer } when they become available: { $actions } and { $more } more?
                                    }
                            }
                       *[no] { $computer ->
                                [here] Let “{ $device }” use these actions here when they become available: { $actions }?
                                [unnamed] Let “{ $device }” use these actions on one of your computers when they become available: { $actions }?
                               *[other] Let “{ $device }” use these actions on { $computer } when they become available: { $actions }?
                            }
                    }
            }
       *[available] { $actions ->
                [missing] { $computer ->
                        [here] Let “{ $device }” do this again here?
                        [unnamed] Let “{ $device }” do this again on one of your computers?
                       *[other] Let “{ $device }” do this again on { $computer }?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] Let “{ $device }” do this again here: { $actions }?
                                [unnamed] Let “{ $device }” do this again on one of your computers: { $actions }?
                               *[other] Let “{ $device }” do this again on { $computer }: { $actions }?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] Let “{ $device }” do this again here: { $actions } and more?
                                        [unnamed] Let “{ $device }” do this again on one of your computers: { $actions } and more?
                                       *[other] Let “{ $device }” do this again on { $computer }: { $actions } and more?
                                    }
                               *[other] { $computer ->
                                        [here] Let “{ $device }” do this again here: { $actions } and { $more } more?
                                        [unnamed] Let “{ $device }” do this again on one of your computers: { $actions } and { $more } more?
                                       *[other] Let “{ $device }” do this again on { $computer }: { $actions } and { $more } more?
                                    }
                            }
                       *[no] { $computer ->
                                [here] Let “{ $device }” do this again here: { $actions }?
                                [unnamed] Let “{ $device }” do this again on one of your computers: { $actions }?
                               *[other] Let “{ $device }” do this again on { $computer }: { $actions }?
                            }
                    }
            }
    }

# Asked before a paired device can use the computer's sign-ins and keys. Yes allows that use. Identity says whether device is supplied as a name or only key is shown; key is the displayed short key fingerprint.
allow_device_sign_ins_and_keys = { $identity ->
        [named] { $device ->
                [missing] { $computer ->
                        [here] Allow the device with key { $key } to use sign-ins and keys here?
                        [unnamed] Allow the device with key { $key } to use sign-ins and keys on one of your computers?
                       *[other] Allow the device with key { $key } to use sign-ins and keys on { $computer }?
                    }
               *[other] { $computer ->
                        [here] Allow “{ $device }” (key { $key }) to use sign-ins and keys here?
                        [unnamed] Allow “{ $device }” (key { $key }) to use sign-ins and keys on one of your computers?
                       *[other] Allow “{ $device }” (key { $key }) to use sign-ins and keys on { $computer }?
                    }
            }
       *[key_only] { $computer ->
                [here] Allow the device with key { $key } to use sign-ins and keys here?
                [unnamed] Allow the device with key { $key } to use sign-ins and keys on one of your computers?
               *[other] Allow the device with key { $key } to use sign-ins and keys on { $computer }?
            }
    }

# Asked before a paired computer can add devices here. Yes lets the named target computer with the short fingerprint key add the kinds listed. New phones and desktops can confirm things here; new computers share as if paired by hand.
allow_named_computer_to_add_devices = { $kinds ->
        [all] { $computer ->
                [here] May “{ $target }” (key { $key }) add new phones, desktop apps and computers to this computer? Phones and desktop apps can then confirm things here, and computers share like ones you pair by hand.
                [unnamed] May “{ $target }” (key { $key }) add new phones, desktop apps and computers to one of your computers? Phones and desktop apps can then confirm things on that computer, and computers share like ones you pair by hand.
               *[other] May “{ $target }” (key { $key }) add new phones, desktop apps and computers to { $computer }? Phones and desktop apps can then confirm things on { $computer }, and computers share like ones you pair by hand.
            }
        [phones_and_desktops] { $computer ->
                [here] May “{ $target }” (key { $key }) add new phones and desktop apps to this computer? They can then confirm things here.
                [unnamed] May “{ $target }” (key { $key }) add new phones and desktop apps to one of your computers? They can then confirm things on that computer.
               *[other] May “{ $target }” (key { $key }) add new phones and desktop apps to { $computer }? They can then confirm things on { $computer }.
            }
        [phones_and_computers] { $computer ->
                [here] May “{ $target }” (key { $key }) add new phones and computers to this computer? Phones can then confirm things here, and computers share like ones you pair by hand.
                [unnamed] May “{ $target }” (key { $key }) add new phones and computers to one of your computers? Phones can then confirm things on that computer, and computers share like ones you pair by hand.
               *[other] May “{ $target }” (key { $key }) add new phones and computers to { $computer }? Phones can then confirm things on { $computer }, and computers share like ones you pair by hand.
            }
        [desktops_and_computers] { $computer ->
                [here] May “{ $target }” (key { $key }) add new desktop apps and computers to this computer? Desktop apps can then confirm things here, and computers share like ones you pair by hand.
                [unnamed] May “{ $target }” (key { $key }) add new desktop apps and computers to one of your computers? Desktop apps can then confirm things on that computer, and computers share like ones you pair by hand.
               *[other] May “{ $target }” (key { $key }) add new desktop apps and computers to { $computer }? Desktop apps can then confirm things on { $computer }, and computers share like ones you pair by hand.
            }
        [phones] { $computer ->
                [here] May “{ $target }” (key { $key }) add new phones to this computer? They can then confirm things here.
                [unnamed] May “{ $target }” (key { $key }) add new phones to one of your computers? They can then confirm things on that computer.
               *[other] May “{ $target }” (key { $key }) add new phones to { $computer }? They can then confirm things on { $computer }.
            }
        [desktops] { $computer ->
                [here] May “{ $target }” (key { $key }) add new desktop apps to this computer? They can then confirm things here.
                [unnamed] May “{ $target }” (key { $key }) add new desktop apps to one of your computers? They can then confirm things on that computer.
               *[other] May “{ $target }” (key { $key }) add new desktop apps to { $computer }? They can then confirm things on { $computer }.
            }
       *[computers] { $computer ->
                [here] May “{ $target }” (key { $key }) add new computers to this computer? Computers then share like ones you pair by hand.
                [unnamed] May “{ $target }” (key { $key }) add new computers to one of your computers? Computers then share like ones you pair by hand.
               *[other] May “{ $target }” (key { $key }) add new computers to { $computer }? Computers then share like ones you pair by hand.
            }
    }

# Asked before turning on a sharing switch for a paired computer. Yes lets the target computer, identified by its name and key fingerprint, use the actions under switch (its title). Count is the number of operations being shared.
allow_sharing_switch = { $count ->
        [one] { $computer ->
                [here] Allow “{ $target }” (key { $key }) on this computer: { $switch } ({ $count } operation)?
                [unnamed] Allow “{ $target }” (key { $key }) on one of your computers: { $switch } ({ $count } operation)?
               *[other] Allow “{ $target }” (key { $key }) on { $computer }: { $switch } ({ $count } operation)?
            }
       *[other] { $computer ->
                [here] Allow “{ $target }” (key { $key }) on this computer: { $switch } ({ $count } operations)?
                [unnamed] Allow “{ $target }” (key { $key }) on one of your computers: { $switch } ({ $count } operations)?
               *[other] Allow “{ $target }” (key { $key }) on { $computer }: { $switch } ({ $count } operations)?
            }
    }

# Asked before a paired computer without a name can add devices here. Yes lets the computer with the short fingerprint key add the selected devices (phones, desktops, both, or neither). Computers says whether it can also add other computers.
allow_unnamed_computer_to_add_devices = { $devices ->
        [none] { $computers ->
                [yes] { $computer ->
                        [here] May the computer with key { $key } add other computers here? They share like one you pair by hand.
                        [unnamed] May the computer with key { $key } add other computers to one of your computers? They share like one you pair by hand.
                       *[other] May the computer with key { $key } add other computers to { $computer }? They share like one you pair by hand.
                    }
               *[no] { $computer ->
                        [here] May the computer with key { $key } add other computers here?
                        [unnamed] May the computer with key { $key } add other computers to one of your computers?
                       *[other] May the computer with key { $key } add other computers to { $computer }?
                    }
            }
        [phones] { $computers ->
                [yes] { $computer ->
                        [here] May the computer with key { $key } confirm new phones here? They can then confirm here. May it also add other computers? They share like one you pair by hand. One yes allows both.
                        [unnamed] May the computer with key { $key } confirm new phones on one of your computers? They can then confirm on that computer. May it also add other computers? They share like one you pair by hand. One yes allows both.
                       *[other] May the computer with key { $key } confirm new phones on { $computer }? They can then confirm on { $computer }. May it also add other computers? They share like one you pair by hand. One yes allows both.
                    }
               *[no] { $computer ->
                        [here] May the computer with key { $key } confirm new phones for this computer? They can then confirm things here.
                        [unnamed] May the computer with key { $key } confirm new phones for one of your computers? They can then confirm things on that computer.
                       *[other] May the computer with key { $key } confirm new phones for { $computer }? They can then confirm things on { $computer }.
                    }
            }
        [desktops] { $computers ->
                [yes] { $computer ->
                        [here] May the computer with key { $key } confirm new desktop apps here? They can then confirm here. May it also add other computers? They share like one you pair by hand. One yes allows both.
                        [unnamed] May the computer with key { $key } confirm new desktop apps on one of your computers? They can then confirm on that computer. May it also add other computers? They share like one you pair by hand. One yes allows both.
                       *[other] May the computer with key { $key } confirm new desktop apps on { $computer }? They can then confirm on { $computer }. May it also add other computers? They share like one you pair by hand. One yes allows both.
                    }
               *[no] { $computer ->
                        [here] May the computer with key { $key } confirm new desktop apps for this computer? They can then confirm things here.
                        [unnamed] May the computer with key { $key } confirm new desktop apps for one of your computers? They can then confirm things on that computer.
                       *[other] May the computer with key { $key } confirm new desktop apps for { $computer }? They can then confirm things on { $computer }.
                    }
            }
       *[phones_and_desktops] { $computers ->
                [yes] { $computer ->
                        [here] May the computer with key { $key } confirm new phones and desktop apps here? They can then confirm here. May it also add other computers? They share like one you pair by hand. One yes allows both.
                        [unnamed] May the computer with key { $key } confirm new phones and desktop apps on one of your computers? They can then confirm on that computer. May it also add other computers? They share like one you pair by hand. One yes allows both.
                       *[other] May the computer with key { $key } confirm new phones and desktop apps on { $computer }? They can then confirm on { $computer }. May it also add other computers? They share like one you pair by hand. One yes allows both.
                    }
               *[no] { $computer ->
                        [here] May the computer with key { $key } confirm new phones and desktop apps for this computer? They can then confirm things here.
                        [unnamed] May the computer with key { $key } confirm new phones and desktop apps for one of your computers? They can then confirm things on that computer.
                       *[other] May the computer with key { $key } confirm new phones and desktop apps for { $computer }? They can then confirm things on { $computer }.
                    }
            }
    }

# Asked when changing the main computer. Set and clear concern all the person's computers. Rejoin keeps only this computer in sync with the other one. Leave takes
# only this computer back to what it had before: a yes means that it's not synced. The unnamed choices come without the other computer's name.
choose_computer_hub = { $choice ->
        [set] { $target ->
                [missing] Make a computer the main computer for all your computers?
               *[other] Make “{ $target }” the main computer for all your computers?
            }
        [rejoin] { $target ->
                [missing] { $computer ->
                        [here] Keep this computer in sync with the other computer from now on? Your other computers don’t change.
                        [unnamed] Keep the computer asking for approval in sync with the other computer from now on? Your other computers don’t change.
                       *[other] Keep { $computer } in sync with the other computer from now on? Your other computers don’t change.
                    }
               *[other] { $computer ->
                        [here] Keep this computer in sync with “{ $target }” from now on? Your other computers don’t change.
                        [unnamed] Keep the computer asking for approval in sync with “{ $target }” from now on? Your other computers don’t change.
                       *[other] Keep { $computer } in sync with “{ $target }” from now on? Your other computers don’t change.
                    }
            }
        [rejoin_unnamed] { $computer ->
                [here] Keep this computer in sync with the other computer from now on? Your other computers don’t change.
                [unnamed] Keep the computer asking for approval in sync with the other computer from now on? Your other computers don’t change.
               *[other] Keep { $computer } in sync with the other computer from now on? Your other computers don’t change.
            }
        [leave] { $target ->
                [missing] { $computer ->
                        [here] Don’t sync this computer with the other computer after all? It goes on with what it had before. Your other computers don’t change.
                        [unnamed] Don’t sync the computer asking for approval with the other computer after all? It goes on with what it had before. Your other computers don’t change.
                       *[other] Don’t sync { $computer } with the other computer after all? It goes on with what it had before. Your other computers don’t change.
                    }
               *[other] { $computer ->
                        [here] Don’t sync this computer with “{ $target }” after all? It goes on with what it had before. Your other computers don’t change.
                        [unnamed] Don’t sync the computer asking for approval with “{ $target }” after all? It goes on with what it had before. Your other computers don’t change.
                       *[other] Don’t sync { $computer } with “{ $target }” after all? It goes on with what it had before. Your other computers don’t change.
                    }
            }
        [leave_unnamed] { $computer ->
                [here] Don’t sync this computer with the other computer after all? It goes on with what it had before. Your other computers don’t change.
                [unnamed] Don’t sync the computer asking for approval with the other computer after all? It goes on with what it had before. Your other computers don’t change.
               *[other] Don’t sync { $computer } with the other computer after all? It goes on with what it had before. Your other computers don’t change.
            }
       *[clear] Go on without a main computer? Your computers then don’t stay in sync.
    }
# Asked while pairing a device to another computer. Yes pairs it if the displayed digits match. Device and target are names; platform is the device's operating system, key its short fingerprint. Class says whether the device is a phone or desktop app and how it can gain access to sign-ins and keys.
confirm_pairing_with_other_computer = Pair “{ $device }” ({ $platform ->
        [ios] iOS
        [android] Android
        [macos] macOS
        [windows] Windows
        [linux] Linux
       *[unknown] unknown system
    }, key { $key }) with “{ $target }”? Only if “{ $device }” shows { $digits }. { $class ->
        [phone] It gets standard phone access. Sign-ins and keys need a confirmation there.
       *[app] It gets standard desktop app access. Sign-ins and keys may need a confirmation there.
    }

# Asked when assigning a group that gives a paired device wider access. Yes gives the named device count additional operations.
give_device_more_operations = { $count ->
        [one] Give “{ $device }” access to { $count } more operation?
       *[other] Give “{ $device }” access to { $count } more operations?
    }

# Asked when widening the default permissions of devices added by another computer. Yes gives those devices count additional operations through the named group. Class says phones or desktop apps.
give_future_devices_more_operations = { $class ->
        [phone] { $count ->
                [one] Give { $count } more operation to phones that another computer adds, with the “{ $group }” group?
               *[other] Give { $count } more operations to phones that another computer adds, with the “{ $group }” group?
            }
       *[app] { $count ->
                [one] Give { $count } more operation to desktop apps that another computer adds, with the “{ $group }” group?
               *[other] Give { $count } more operations to desktop apps that another computer adds, with the “{ $group }” group?
            }
    }

# Asked before adding one operation to the named group. Yes allows the operation or adds it to the share sheet, according to grant. Used_by distinguishes current devices, future devices, or both. Devices is the ready comma-separated list; has_more says whether more counts omitted devices.
give_group_operation = Give the “{ $group }” group { $grant ->
        [share_sheet] 1 more share-sheet operation: { $operation }?
       *[operation] 1 more operation: { $operation }?
    } { $used_by ->
        [future] Used by devices that another computer adds.
        [current_and_future] { $devices ->
                [missing] Used by some of your devices and devices that another computer adds.
               *[other] { $has_more ->
                        [missing] Used by { $devices } and devices that another computer adds.
                        [yes] { $more ->
                                [missing] Used by { $devices } and more and devices that another computer adds.
                               *[other] Used by { $devices } and { $more } more and devices that another computer adds.
                            }
                       *[no] Used by { $devices } and devices that another computer adds.
                    }
            }
       *[current] { $devices ->
                [missing] Used by some of your devices.
               *[other] { $has_more ->
                        [missing] Used by { $devices }.
                        [yes] { $more ->
                                [missing] Used by { $devices } and more.
                               *[other] Used by { $devices } and { $more } more.
                            }
                       *[no] Used by { $devices }.
                    }
            }
    }

# Asked when the person wants two already paired computers to pair with each other. Yes has this computer vouch for them both; left and right are their names.
introduce_two_computers = { $computer ->
        [here] Pair “{ $left }” and “{ $right }” with each other? This computer then vouches for each of them. They share like computers you pair by hand.
        [unnamed] Pair “{ $left }” and “{ $right }” with each other? Another of your computers then vouches for each of them. They share like computers you pair by hand.
       *[other] Pair “{ $left }” and “{ $right }” with each other? { $computer } then vouches for each of them. They share like computers you pair by hand.
    }

# Asked when approving a computer's request to join and connect to other devices. Yes gives it both kinds of access. Device is its name and platform is its displayed operating system.
join_computer_to_account = Let the computer “{ $device }” ({ $platform }) join your account and connect to your other devices?

# Asked when approving a device's request to join the account. Yes lets it join. Device is its name and platform is its displayed operating system.
join_device_to_account = Let “{ $device }” ({ $platform }) join your account?

# Asked when rejecting a request to remove a device or replace its sign-in. Yes keeps the device or its current sign-in, according to request. Device and platform are its displayed name and operating system.
keep_account_device = { $request ->
        [sign_in] Leave the sign-in of “{ $device }” ({ $platform }) as it is? Somebody asked to replace it.
       *[membership] Keep “{ $device }” ({ $platform }) in your account? Somebody asked to remove it.
    }

# Asked on a computer that another computer took over. Yes keeps this one as a new computer, without bringing its Fonsos or sign-ins back. Identity says whether target, the name of the other computer, is available.
keep_replaced_computer = { $identity ->
        [named] { $target ->
                [missing] { $computer ->
                        [here] Keep this computer as a new one? The Fonsos and sign-ins that your other computer took over stay there.
                        [unnamed] Keep one of your computers as a new one? The Fonsos and sign-ins that your other computer took over stay there.
                       *[other] Keep { $computer } as a new one? The Fonsos and sign-ins that your other computer took over stay there.
                    }
               *[other] { $computer ->
                        [here] Keep this computer as a new one? The Fonsos and sign-ins that { $target } took over stay there.
                        [unnamed] Keep one of your computers as a new one? The Fonsos and sign-ins that { $target } took over stay there.
                       *[other] Keep { $computer } as a new one? The Fonsos and sign-ins that { $target } took over stay there.
                    }
            }
       *[unnamed] { $computer ->
                [here] Keep this computer as a new one? The Fonsos and sign-ins that your other computer took over stay there.
                [unnamed] Keep one of your computers as a new one? The Fonsos and sign-ins that your other computer took over stay there.
               *[other] Keep { $computer } as a new one? The Fonsos and sign-ins that your other computer took over stay there.
            }
    }

# A question of "Verify it's you", asked before or after a computer moves to another account. Yes keeps everything that is on the computer, also the
# permissions that the person gave its Fonsos, for the new account; without it, they can't use it. “Its” is the computer. In the first form, “here”
# is that same computer. The other two are read on a phone, so they never say “this computer” or “here”.
keep_work_in_new_account = { $computer ->
        [here] This computer was in another CortexKit account. Keep its chats, projects, saved keys and permissions, and go on here?
        [unnamed] The computer asking for approval was in another CortexKit account. Keep its chats, projects, saved keys and permissions, and go on there?
       *[other] { $computer } was in another CortexKit account. Keep its chats, projects, saved keys and permissions, and go on there?
    }

# The same question since version 0.1.22. The sign-ins that the account shares end on the computer, and keys that were saved on it stay. The
# older text said that it loses the keys, too. $main and $last_approver add the same warnings, and the same limit of 200 characters holds.
leave_account_keeps_keys = { $main ->
        [yes] { $last_approver ->
                [yes] Take “{ $target }” out of your account? Its pairings and shared sign-ins end. Saved keys stay on it. It’s the main computer of your others. Afterwards, no device can approve a new one.
               *[no] Take “{ $target }” out of your account? Its pairings and shared sign-ins end. Saved keys stay on it. It’s the main computer of your others.
            }
       *[no] { $last_approver ->
                [yes] Take “{ $target }” out of your account? Its pairings and shared sign-ins end. Saved keys stay on it. Afterwards, no device can approve a new one.
               *[no] Take “{ $target }” out of your account? Its pairings and shared sign-ins end. Saved keys stay on it.
            }
    }

# Asked on the computer that leaves the account; $target is its own name. Must not sound like signing out for a while: the computer loses what it
# shares through the account, and its pairings end. $main: the other computers use this one as their main computer, and lose it.
# $last_approver: after this yes, no device is left that can let a new one into the account. “A new one” is a new device. Both are warnings, and
# neither may be left out or sound like a note. A test counts the characters, because a window of the system shows no more than 200.
leave_account_on_this_computer = { $main ->
        [yes] { $last_approver ->
                [yes] Take “{ $target }” out of your account? It loses the shared sign-ins and keys, and its pairings end. It’s the main computer of your others. Afterwards, no device can approve a new one.
               *[no] Take “{ $target }” out of your account? It loses the shared sign-ins and keys, and its pairings end. It’s the main computer of your others.
            }
       *[no] { $last_approver ->
                [yes] Take “{ $target }” out of your account? It loses the shared sign-ins and keys, and its pairings end. Afterwards, no device can approve a new one.
               *[no] Take “{ $target }” out of your account? It loses the shared sign-ins and keys, and its pairings end.
            }
    }

# Asked on a computer that had declined or unpaired the computer $target before, when the person's phone has now allowed it. $introducer is that
# phone. “The new one” is $target. It shares and may bring its Alfonso; the phone only allowed it.
# “Allowed” says what happened on the phone and doesn't promise that the computer is safe. $key: the short fingerprint of $target, such
# as “ab12 cd34”. “By hand”: a pairing that the person makes, without another device that speaks for the computer. $local_computer: the computer
# that asks. A test counts the characters, because a window of the system shows no more than 200.
pair_approved_computer = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] Pair this computer with “{ $target }” (key { $key })? “{ $introducer }” allowed it. The new one shares like one you pair by hand, and may bring its own Alfonso.
                        [unnamed] Pair one of your computers with “{ $target }” (key { $key })? “{ $introducer }” allowed it. The new one shares like one you pair by hand, and may bring its own Alfonso.
                       *[other] Pair { $computer } with “{ $target }” (key { $key })? “{ $introducer }” allowed it. The new one shares like one you pair by hand, and may bring its own Alfonso.
                    }
               *[other] Pair “{ $local_computer }” with “{ $target }” (key { $key })? “{ $introducer }” allowed it. The new one shares like one you pair by hand, and may bring its own Alfonso.
            }
       *[this_computer] { $computer ->
                [here] Pair this computer with “{ $target }” (key { $key })? “{ $introducer }” allowed it. The new one shares like one you pair by hand, and may bring its own Alfonso.
                [unnamed] Pair one of your computers with “{ $target }” (key { $key })? “{ $introducer }” allowed it. The new one shares like one you pair by hand, and may bring its own Alfonso.
               *[other] Pair { $computer } with “{ $target }” (key { $key })? “{ $introducer }” allowed it. The new one shares like one you pair by hand, and may bring its own Alfonso.
            }
    }

# Asked before two computers pair. Yes pairs with the named target computer and short fingerprint key, only if the digits shown match. Access says what else the pairing allows; answers says whether Alfonso can answer confirmations there. Introduces says whether others, the number of the person's other computers paired along with this one, is shown.
pair_computer = { $access ->
        [add_devices] { $computer ->
                [here] Pair this computer with “{ $target }” (key { $key })? It may then add your phones and Alfonso, to use sign-ins and keys and confirm things here.
                [unnamed] Pair one of your computers with “{ $target }” (key { $key })? “{ $target }” may then add your phones and Alfonso, to use sign-ins and keys and confirm things on the computer asking for approval.
               *[other] Pair { $computer } with “{ $target }” (key { $key })? “{ $target }” may then add your phones and Alfonso, to use sign-ins and keys and confirm things on { $computer }.
            }
        [add_devices_and_computers] { $computer ->
                [here] Pair with “{ $target }” (key { $key })? It may then add computers that share like it, and phones and Alfonso to use sign-ins and keys and confirm things here.
                [unnamed] Pair one of your computers with “{ $target }” (key { $key })? “{ $target }” may then add computers that share like it, and phones and Alfonso to use sign-ins and keys and confirm things on the computer asking for approval.
               *[other] Pair { $computer } with “{ $target }” (key { $key })? “{ $target }” may then add computers that share like it, and phones and Alfonso to use sign-ins and keys and confirm things on { $computer }.
            }
        [add_computers] { $computer ->
                [here] Pair this computer with “{ $target }” (key { $key })? It may then add other computers here. They share like one you pair by hand.
                [unnamed] Pair one of your computers with “{ $target }” (key { $key })? “{ $target }” may then add other computers to the computer asking for approval. They share like one you pair by hand.
               *[other] Pair { $computer } with “{ $target }” (key { $key })? “{ $target }” may then add other computers to { $computer }. They share like one you pair by hand.
            }
        [alfonso_and_add_computers] { $answers ->
                [missing] { $computer ->
                        [here] Pair this computer and Alfonso with “{ $target }” (key { $key })? Alfonso can use it. “{ $target }” may add computers here sharing like it.
                        [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key })? Alfonso can use “{ $target }”. “{ $target }” may add computers that share like it to the computer asking for approval.
                       *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key })? Alfonso can use “{ $target }”. “{ $target }” may add computers that share like it to { $computer }.
                    }
                [yes] { $computer ->
                        [here] Pair this computer and Alfonso with “{ $target }” (key { $key })? Alfonso can use it and answer its confirmations. “{ $target }” may add computers here sharing like it.
                        [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key })? Alfonso can use “{ $target }” and answer its confirmations. “{ $target }” may add computers that share like it to the computer asking for approval.
                       *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key })? Alfonso can use “{ $target }” and answer its confirmations. “{ $target }” may add computers that share like it to { $computer }.
                    }
               *[no] { $computer ->
                        [here] Pair this computer and Alfonso with “{ $target }” (key { $key })? Alfonso can use it. “{ $target }” may add computers here sharing like it.
                        [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key })? Alfonso can use “{ $target }”. “{ $target }” may add computers that share like it to the computer asking for approval.
                       *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key })? Alfonso can use “{ $target }”. “{ $target }” may add computers that share like it to { $computer }.
                    }
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] Pair this computer and Alfonso with “{ $target }” (key { $key })? Alfonso can then use it.
                        [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key })? Alfonso can then use “{ $target }”.
                       *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key })? Alfonso can then use “{ $target }”.
                    }
                [yes] { $computer ->
                        [here] Pair this computer and Alfonso with “{ $target }” (key { $key })? Alfonso can then use it and answer its confirmations.
                        [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key })? Alfonso can then use “{ $target }” and answer its confirmations.
                       *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key })? Alfonso can then use “{ $target }” and answer its confirmations.
                    }
               *[no] { $computer ->
                        [here] Pair this computer and Alfonso with “{ $target }” (key { $key })? Alfonso can then use it.
                        [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key })? Alfonso can then use “{ $target }”.
                       *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key })? Alfonso can then use “{ $target }”.
                    }
            }
       *[pair_only] { $computer ->
                [here] Pair this computer with “{ $target }” (key { $key })?
                [unnamed] Pair one of your computers with “{ $target }” (key { $key })?
               *[other] Pair { $computer } with “{ $target }” (key { $key })?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] “{ $target }” is then also paired with your other computers.
                [1] “{ $target }” is then also paired with your other computer.
               *[other] “{ $target }” is then also paired with your { $others } other computers.
            } { $access ->
                [add_devices] Only if both show { $digits }.
                [add_devices_and_computers] Only if both show { $digits }.
                [add_computers] Only if both show { $digits }.
                [alfonso_and_add_computers] Only if both show { $digits }.
                [alfonso] Only if both computers show the code { $digits }.
               *[pair_only] Only if both computers show the code { $digits }.
            }
       *[none] { $access ->
                [add_devices] Only if both show { $digits }.
                [add_devices_and_computers] Only if both show { $digits }.
                [add_computers] Only if both show { $digits }.
                [alfonso_and_add_computers] Only if both show { $digits }.
                [alfonso] Only if both computers show the code { $digits }.
               *[pair_only] Only if both computers show the code { $digits }.
            }
    }

# A computer was set up again, and now it's paired once more. Yes pairs with the named target computer and also ends the pairing with old, the
# name of its earlier entry. Everything else is as in pair_computer above: the key is the target's short fingerprint, and the digits must match.
# The form for this computer stands in a window of the system with 200 characters. Whoever asks shortens both names for it, but to no fewer
# than 8 characters, so each translation has to leave that much room, and a test counts it. That's why these forms are shorter than the
# ones for another computer, which stand on a page. Never make room by saying less about what the yes allows or which pairing ends.
pair_computer_replacing = { $access ->
        [add_devices] { $computer ->
                [here] Pair this computer with “{ $target }” (key { $key }) instead of “{ $old }”? It may then add your phones and Alfonso, to use sign-ins and keys and confirm things here.
                [unnamed] Pair one of your computers with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? “{ $target }” may then add your phones and Alfonso, to use sign-ins and keys and confirm things on the computer asking for approval.
               *[other] Pair { $computer } with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? “{ $target }” may then add your phones and Alfonso, to use sign-ins and keys and confirm things on { $computer }.
            }
        [add_computers] { $computer ->
                [here] Pair this computer with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? It may then add other computers here. They share like one you pair by hand.
                [unnamed] Pair one of your computers with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? “{ $target }” may then add other computers to the computer asking for approval. They share like one you pair by hand.
               *[other] Pair { $computer } with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? “{ $target }” may then add other computers to { $computer }. They share like one you pair by hand.
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] Pair this computer and Alfonso with “{ $target }” (key { $key }) instead of “{ $old }”? Alfonso can then use it.
                        [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can then use “{ $target }”.
                       *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can then use “{ $target }”.
                    }
                [yes] { $computer ->
                        [here] Pair this computer and Alfonso with “{ $target }” (key { $key }) instead of “{ $old }”? Alfonso can then use it and answer its confirmations.
                        [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can then use “{ $target }” and answer its confirmations.
                       *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can then use “{ $target }” and answer its confirmations.
                    }
               *[no] { $computer ->
                        [here] Pair this computer and Alfonso with “{ $target }” (key { $key }) instead of “{ $old }”? Alfonso can then use it.
                        [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can then use “{ $target }”.
                       *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can then use “{ $target }”.
                    }
            }
       *[pair_only] { $computer ->
                [here] Pair this computer with “{ $target }” (key { $key }) and end the pairing with “{ $old }”?
                [unnamed] Pair one of your computers with “{ $target }” (key { $key }) and end the pairing with “{ $old }”?
               *[other] Pair { $computer } with “{ $target }” (key { $key }) and end the pairing with “{ $old }”?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] “{ $target }” is then also paired with your other computers.
                [1] “{ $target }” is then also paired with your other computer.
               *[other] “{ $target }” is then also paired with your { $others } other computers.
            } { $access ->
                [add_devices] Only if both show { $digits }.
                [add_computers] Only if both show { $digits }.
                [alfonso] Only if both computers show the code { $digits }.
               *[pair_only] Only if both computers show the code { $digits }.
            }
       *[none] { $access ->
                [add_devices] Only if both show { $digits }.
                [add_computers] Only if both show { $digits }.
                [alfonso] Only if both computers show the code { $digits }.
               *[pair_only] Only if both computers show the code { $digits }.
            }
    }

# The same, and the target may also add computers, phones and Alfonso here. It has a phrase of its own because the service asks it in shorter
# words, always for these permissions. Each computer that the target adds shares like the target. The phones and Alfonso can use sign-ins and
# keys here and confirm things here. “Credentials” may stand for “sign-ins and keys” where a language has no room for both words.
pair_computer_replacing_and_add_devices_and_computers = { $computer ->
        [here] Pair with “{ $target }” (key { $key }) instead of “{ $old }”? It may add computers sharing like it, and phones and Alfonso to use sign-ins and keys and confirm here.
        [unnamed] Pair one of your computers with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? “{ $target }” may then add computers that share like it, and phones and Alfonso to use sign-ins and keys and confirm things on the computer asking for approval.
       *[other] Pair { $computer } with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? “{ $target }” may then add computers that share like it, and phones and Alfonso to use sign-ins and keys and confirm things on { $computer }.
    } Only if both show { $digits }.

# The same, and Alfonso on this computer can use the target, and the target may add computers here that share like it. Answers says whether
# Alfonso can also answer the confirmations of the target. “It” is always the target and never Alfonso, so a translation says the name or puts
# Alfonso behind it.
pair_computer_replacing_with_alfonso_and_add_computers = { $answers ->
        [yes] { $computer ->
                [here] Pair with “{ $target }” (key { $key }) instead of “{ $old }”? Alfonso can use it and answer its confirmations. It may add computers here sharing like it.
                [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can use “{ $target }” and answer its confirmations. “{ $target }” may add computers that share like it to the computer asking for approval.
               *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can use “{ $target }” and answer its confirmations. “{ $target }” may add computers that share like it to { $computer }.
            }
       *[no] { $computer ->
                [here] Pair with “{ $target }” (key { $key }) instead of “{ $old }”? Alfonso can use it. It may add computers here sharing like it.
                [unnamed] Pair one of your computers and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can use “{ $target }”. “{ $target }” may add computers that share like it to the computer asking for approval.
               *[other] Pair { $computer } and Alfonso with “{ $target }” (key { $key }) and end the pairing with “{ $old }”? Alfonso can use “{ $target }”. “{ $target }” may add computers that share like it to { $computer }.
            }
    } { $introduces ->
        [some] { $others ->
                [missing] “{ $target }” is then also paired with your other computers.
                [1] “{ $target }” is then also paired with your other computer.
               *[other] “{ $target }” is then also paired with your { $others } other computers.
            } Only if both show { $digits }.
       *[none] Only if both show { $digits }.
    }

# Asked before pairing a phone or desktop app to multiple computers. Yes gives the named device standard access. Class says phone or desktop app, key is its short fingerprint, and targets says whether computers are listed. Computers is the ready comma-separated list with quotes and short keys to distinguish duplicate names.
pair_device_with_computers = { $class ->
        [phone] { $targets ->
                [none] Give phone “{ $device }” (key { $key }) standard access? None of your computers is available right now.
               *[listed] { $computers ->
                        [missing] Give phone “{ $device }” (key { $key }) standard access to your computers? Each still has to confirm sign-ins and keys.
                       *[other] Give phone “{ $device }” (key { $key }) standard access to: { $computers }? Each still has to confirm sign-ins and keys.
                    }
            }
       *[app] { $targets ->
                [none] Give desktop app “{ $device }” (key { $key }) standard access? None of your computers is available right now.
               *[listed] { $computers ->
                        [missing] Give desktop app “{ $device }” (key { $key }) standard access to your computers? Each may still have to confirm sign-ins and keys.
                       *[other] Give desktop app “{ $device }” (key { $key }) standard access to: { $computers }? Each may still have to confirm sign-ins and keys.
                    }
            }
    }

# Asked before pairing a phone or desktop app to one or more computers. Yes gives the named device standard access to them.
# $class: phone or desktop app. $key: its short fingerprint. $computers: every name in straight quotes; if two computers have the same name,
# each has its short key in brackets after it.
pair_device_with_listed_computers = { $class ->
        [phone] Give phone “{ $device }” (key { $key }) standard access to: { $computers }? Each still has to confirm sign-ins and keys.
       *[app] Give desktop app “{ $device }” (key { $key }) standard access to: { $computers }? Each may still have to confirm sign-ins and keys.
    }

# Only versions before 0.1.19 ask this. Newer ones ask `pair_introduced_computer_with_alfonso`.
# Asked on receiving a request from a computer that vouches for another one. Yes pairs with target, the new computer's name, whose short fingerprint is key. Introducer is the name of the computer vouching for it. Here says whether local_computer, this computer's name, is supplied.
pair_introduced_computer = { $here ->
        [named] { $local_computer ->
                [missing] Pair this computer with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. It shares like a computer you pair by hand.
               *[other] Pair “{ $local_computer }” with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. It shares like a computer you pair by hand.
            }
       *[this_computer] Pair this computer with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. It shares like a computer you pair by hand.
    }

# Asked when one computer, $introducer, vouches for another one, $target. Versions before 0.1.19 ask `pair_introduced_computer` in its place.
# Both are computers. “The new one” is $target, which shares and may bring its Alfonso. Only $introducer
# vouches, so this must not sound as if $target had been checked. “Its own Alfonso” is the app on $target. $key: the short fingerprint of
# $target, such as “ab12 cd34”. “By hand”: a pairing that the person makes, without another computer that vouches. $local_computer: the computer
# that asks. A test counts the characters, because a window of the system shows no more than 200.
pair_introduced_computer_with_alfonso = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] Pair this computer with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. The new one shares like one you pair by hand, and may bring its own Alfonso.
                        [unnamed] Pair one of your computers with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. The new one shares like one you pair by hand, and may bring its own Alfonso.
                       *[other] Pair { $computer } with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. The new one shares like one you pair by hand, and may bring its own Alfonso.
                    }
               *[other] Pair “{ $local_computer }” with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. The new one shares like one you pair by hand, and may bring its own Alfonso.
            }
       *[this_computer] { $computer ->
                [here] Pair this computer with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. The new one shares like one you pair by hand, and may bring its own Alfonso.
                [unnamed] Pair one of your computers with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. The new one shares like one you pair by hand, and may bring its own Alfonso.
               *[other] Pair { $computer } with “{ $target }” (key { $key })? “{ $introducer }” vouches for it. The new one shares like one you pair by hand, and may bring its own Alfonso.
            }
    }

# Asked before pairing a device by QR code. Yes pairs device, its name, with the displayed short fingerprint key. Class says what kind of device it is; access says where its permissions come from, and group names that group when used. Proof describes the app's release verification; approves says whether the device can also use sign-ins and keys and confirm things here.
pair_qr_device = Pair “{ $device }” (key { $key }) as { $class ->
        [app] an app
        [sim] a simulated phone
       *[phone] a phone
    } { $access ->
        [group] { $group ->
                [missing] with a group’s { $proof ->
                        [verified] access (release build verified)
                        [waiting] access (it can’t approve until Google’s key list is loaded)
                        [unlocked] access (bootloader unlocked, so it can’t approve)
                        [no_hardware] access (no secure hardware, so it can’t approve)
                        [other_app] access (not our app, so it can’t approve)
                        [withdrawn] access (its key was withdrawn, so it can’t approve)
                        [not_proven] access (the app isn’t proven, so it can’t approve)
                       *[none] access
                    }
               *[other] with “{ $group }” { $proof ->
                        [verified] access (release build verified)
                        [waiting] access (it can’t approve until Google’s key list is loaded)
                        [unlocked] access (bootloader unlocked, so it can’t approve)
                        [no_hardware] access (no secure hardware, so it can’t approve)
                        [other_app] access (not our app, so it can’t approve)
                        [withdrawn] access (its key was withdrawn, so it can’t approve)
                        [not_proven] access (the app isn’t proven, so it can’t approve)
                       *[none] access
                    }
            }
        [none] with no operations { $proof ->
                [verified] shared (release build verified)
                [waiting] shared (it can’t approve until Google’s key list is loaded)
                [unlocked] shared (bootloader unlocked, so it can’t approve)
                [no_hardware] shared (no secure hardware, so it can’t approve)
                [other_app] shared (not our app, so it can’t approve)
                [withdrawn] shared (its key was withdrawn, so it can’t approve)
                [not_proven] shared (the app isn’t proven, so it can’t approve)
               *[none] shared
            }
       *[declared] with standard { $proof ->
                [verified] access (release build verified)
                [waiting] access (it can’t approve until Google’s key list is loaded)
                [unlocked] access (bootloader unlocked, so it can’t approve)
                [no_hardware] access (no secure hardware, so it can’t approve)
                [other_app] access (not our app, so it can’t approve)
                [withdrawn] access (its key was withdrawn, so it can’t approve)
                [not_proven] access (the app isn’t proven, so it can’t approve)
               *[none] access
            }
    }{ $approves ->
        [yes] { $computer ->
                [here] ? It can then use sign-ins and keys and confirm things here.
                [unnamed] ? It can then use sign-ins and keys and confirm things on one of your computers.
               *[other] ? It can then use sign-ins and keys and confirm things on { $computer }.
            }
       *[no] ?
    }

# Asked when checking the release build on an already paired phone. Yes records that proof and lets the phone use sign-ins and keys and confirm things here once verified. Phone is its name, key is its short fingerprint, and verification says whether Google's list is still needed.
record_phone_release_build = { $verification ->
        [waiting] { $computer ->
                [here] Count “{ $phone }” (key { $key }) as running a release of Alfonso? It can use sign-ins and keys and confirm things here once Google’s list of withdrawn keys is loaded.
                [unnamed] Count “{ $phone }” (key { $key }) as running a release of Alfonso? It can use sign-ins and keys and confirm things on one of your computers once Google’s list of withdrawn keys is loaded.
               *[other] Count “{ $phone }” (key { $key }) as running a release of Alfonso? It can use sign-ins and keys and confirm things on { $computer } once Google’s list of withdrawn keys is loaded.
            }
       *[verified] { $computer ->
                [here] Count “{ $phone }” (key { $key }) as running a verified release of Alfonso? It can then use sign-ins and keys and confirm things here.
                [unnamed] Count “{ $phone }” (key { $key }) as running a verified release of Alfonso? It can then use sign-ins and keys and confirm things on one of your computers.
               *[other] Count “{ $phone }” (key { $key }) as running a verified release of Alfonso? It can then use sign-ins and keys and confirm things on { $computer }.
            }
    }

# Asked when approving an account device removal. Yes removes it. Device is its name and platform is its displayed operating system.
remove_account_device = Remove “{ $device }” ({ $platform }) from your account?

# Asked before resetting a paired device's access on this computer. Yes gives the named device back everything switched off here. Shows_count says whether count, the number of actions restored now, is shown.
restore_device_access = { $shows_count ->
        [yes] { $count ->
                [missing] { $computer ->
                        [here] Give “{ $device }” back everything that was switched off here?
                        [unnamed] Give “{ $device }” back everything that was switched off on one of your computers?
                       *[other] Give “{ $device }” back everything that was switched off on { $computer }?
                    }
                [one] { $computer ->
                        [here] Give “{ $device }” back everything that was switched off here ({ $count } action)?
                        [unnamed] Give “{ $device }” back everything that was switched off on one of your computers ({ $count } action)?
                       *[other] Give “{ $device }” back everything that was switched off on { $computer } ({ $count } action)?
                    }
               *[other] { $computer ->
                        [here] Give “{ $device }” back everything that was switched off here ({ $count } actions)?
                        [unnamed] Give “{ $device }” back everything that was switched off on one of your computers ({ $count } actions)?
                       *[other] Give “{ $device }” back everything that was switched off on { $computer } ({ $count } actions)?
                    }
            }
       *[no] { $computer ->
                [here] Give “{ $device }” back everything that was switched off here?
                [unnamed] Give “{ $device }” back everything that was switched off on one of your computers?
               *[other] Give “{ $device }” back everything that was switched off on { $computer }?
            }
    }

# The question above the full list of computers when pairing to more than a short prompt can show. Yes gives the named device standard access to count computers. Key is its short fingerprint; class says phone or desktop app and how it can gain access to sign-ins and keys.
review_pair_device_with_computers = { $class ->
        [phone] { $count ->
                [one] Give phone “{ $device }” (key { $key }) standard access to { $count } computer? It still has to confirm sign-ins and keys.
               *[other] Give phone “{ $device }” (key { $key }) standard access to { $count } computers? Each still has to confirm sign-ins and keys.
            }
       *[app] { $count ->
                [one] Give desktop app “{ $device }” (key { $key }) standard access to { $count } computer? It may still have to confirm sign-ins and keys.
               *[other] Give desktop app “{ $device }” (key { $key }) standard access to { $count } computers? Each may still have to confirm sign-ins and keys.
            }
    }

# Asked when declaring the kind of a paired device for the first time. Yes sets class, the kind, for the named device.
set_device_class = { $class ->
        [phone] Set “{ $device }” as a phone?
        [sim] Set “{ $device }” as a simulated phone?
        [app] Set “{ $device }” as an app?
       *[computer] Set “{ $device }” as a computer?
    }

# Asked before Alfonso gains a key for answering approval requests from this computer. Yes authorizes that key. Change says whether this is the first key or a replacement for the existing key.
set_local_approval_key = { $change ->
        [replace] { $computer ->
                [here] Replace the approval key Alfonso uses to approve requests from this computer?
                [unnamed] Replace the approval key Alfonso uses to approve requests from one of your computers?
               *[other] Replace the approval key Alfonso uses to approve requests from { $computer }?
            }
       *[register] { $computer ->
                [here] Let Alfonso use a new approval key to approve requests from this computer?
                [unnamed] Let Alfonso use a new approval key to approve requests from one of your computers?
               *[other] Let Alfonso use a new approval key to approve requests from { $computer }?
            }
    }

# Asked before Alfonso on this computer gains a new key for answering approvals, when the computer is paired with others. Yes also lets what the person allows with the key count on those computers that let this one add apps.
set_local_approval_key_on_computers = { $computer ->
        [here] Let Alfonso use a new approval key? What you allow with it can count on your other computers, too. You can switch that off on each of them.
        [unnamed] Let Alfonso on one of your computers use a new approval key? What you allow with it can count on your other computers, too. You can switch that off on each of them.
       *[other] Let Alfonso on { $computer } use a new approval key? What you allow with it can count on your other computers, too. You can switch that off on each of them.
    }

# Asked on a computer that may have been used before. Whoever sees the code can add this computer to an account, so it must not sound as if
# nothing could happen. “An account”: nobody knows yet whose.
show_add_computer_code = { $computer ->
        [here] Show the code for adding this computer to an account?
        [unnamed] Show the code for adding the computer asking for approval to an account?
       *[other] Show the code for adding { $computer } to an account?
    }

# Asked when starting over and the vault no longer has the identity of the computer. Yes gives the computer a new identity and ends its pairings with phones and other computers.
start_as_new_computer = { $computer ->
        [here] Give this computer a new identity in { -connected-devices }? Every pairing on it ends.
        [unnamed] Give one of your computers a new identity in { -connected-devices }? Every pairing on it ends.
       *[other] Give { $computer } a new identity in { -connected-devices }? Every pairing on it ends.
    }

# Asked before a returned computer uses shared permissions without hearing from the other computers. Yes starts using them here again; the warning says that permissions taken away meanwhile can count here temporarily.
use_shared_permissions_before_sync = { $computer ->
        [here] Use the permissions for all your computers here again? What you took away on another computer meanwhile would be allowed here again until that computer is on.
        [unnamed] Use the permissions for all your computers on one of your computers again? What you took away on another computer meanwhile would be allowed again on the computer asking for approval, until the other one is on.
       *[other] Use the permissions for all your computers on { $computer } again? What you took away on another computer meanwhile would be allowed on { $computer } again until the other computer is on.
    }
