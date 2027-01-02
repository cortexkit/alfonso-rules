# “Browser and Computer Use” lets a person’s Fonsos use browsers and apps on a computer, each only as far as the person allowed it.
# Whoever reads this may hold a phone, and the computer is in another room.

# --- How this part is doing.
#
# Three things must never be mixed up: a permission that the person GAVE and that doesn’t count for now, one that they REVOKED and that
# may still count, and something that they FORBADE and that isn’t forbidden. The last two are dangers. “May still count” is no “still
# counts”. An “approval card” is the question that a Fonso puts to the person, with “Allow” and “Don’t allow”.

# Switched off, nothing on that computer can use the permission. That’s the one thing that helps at once, so it stands first. The help shows the
# address of the support page and also has it as a link, because somebody may want to type it on another device.
removal_refused = { $computer ->
        [here] A permission that you revoked still counts on this computer, because revoking it couldn’t be saved.
        [unnamed] A permission that you revoked still counts on that computer, because revoking it couldn’t be saved.
       *[other] A permission that you revoked still counts on { $computer }, because revoking it couldn’t be saved.
    }
    .help = { $computer ->
        [here] Switch { -browser-and-computer-use } off for now, so that nothing can use the permission. Then ask for help at cortexkit.io/support.
        [unnamed] Switch { -browser-and-computer-use } off on that computer for now, so that nothing can use the permission. Then ask for help at cortexkit.io/support.
       *[other] Switch { -browser-and-computer-use } off on { $computer } for now, so that nothing can use the permission. Then ask for help at cortexkit.io/support.
    }
    .link = https://cortexkit.io/support
shared_change_not_saved = { $computer ->
        [here] A change to the permissions shared between your computers couldn’t be saved, so the older ones still count on this computer.
        [unnamed] A change to the permissions shared between your computers couldn’t be saved, so the older ones still count on that computer.
       *[other] A change to the permissions shared between your computers couldn’t be saved, so the older ones still count on { $computer }.
    }
    .help = { $computer ->
        [here] Check that the disk of this computer isn’t full.
        [unnamed] Check that the disk of that computer isn’t full.
       *[other] Check that the disk of { $computer } isn’t full.
    }
removal_unfinished = { $computer ->
        [here] A permission that you revoked may still count on this computer, because revoking it isn’t finished. What you allowed on approval cards waits for that.
        [unnamed] A permission that you revoked may still count on that computer, because revoking it isn’t finished. What you allowed on approval cards waits for that.
       *[other] A permission that you revoked may still count on { $computer }, because revoking it isn’t finished. What you allowed on approval cards waits for that.
    }
    .help = { $computer ->
        [here] Until that’s done, switch { -browser-and-computer-use } off. If this lasts longer than a few minutes, restart { -connected-devices }.
        [unnamed] Until that’s done, switch { -browser-and-computer-use } off on that computer. If this lasts longer than a few minutes, restart { -connected-devices }.
       *[other] Until that’s done, switch { -browser-and-computer-use } off on { $computer }. If this lasts longer than a few minutes, restart { -connected-devices }.
    }
# “Forbidden” is what the button “Don’t allow” does.
deny_unread = { $computer ->
        [here] Something that you have forbidden on several computers isn’t forbidden on this computer, because this version of { -browser-and-computer-use } can’t read that.
        [unnamed] Something that you have forbidden on several computers isn’t forbidden on one of them, because this version of { -browser-and-computer-use } can’t read that.
       *[other] Something that you have forbidden on several computers isn’t forbidden on { $computer }, because this version of { -browser-and-computer-use } can’t read that.
    }
    .help = { $computer ->
        [here] Update { -browser-and-computer-use }. Until then, switch it off if no Fonso may do that.
        [unnamed] Update { -browser-and-computer-use }. Until then, switch it off there if no Fonso may do that.
       *[other] Update { -browser-and-computer-use }. Until then, switch it off on { $computer } if no Fonso may do that.
    }
# The person’s own computers form a group. This one has left it. Only sending emails with Apple Mail can be forbidden for several computers, so the
# help speaks of that. For one computer alone nothing can be forbidden, only switched off.
deny_of_another_group = { $computer ->
        [here] Something that you have forbidden on several computers isn’t forbidden on this computer any more, because this computer isn’t in that group of computers any more.
        [unnamed] Something that you have forbidden on several computers isn’t forbidden on one of them any more, because it isn’t in that group of computers any more.
       *[other] Something that you have forbidden on several computers isn’t forbidden on { $computer } any more, because { $computer } isn’t in that group of computers any more.
    }
    .help = { $computer ->
        [here] If you still want that, switch off your Fonsos’ ability to write and send emails with Apple Mail on this computer.
        [unnamed] If you still want that, switch off your Fonsos’ ability to write and send emails with Apple Mail on that computer.
       *[other] If you still want that, switch off your Fonsos’ ability to write and send emails with Apple Mail on { $computer }.
    }
# The accounts here are email accounts: it can’t be forbidden for only one of them.
deny_without_effect = { $computer ->
        [here] Something that you have forbidden on several computers isn’t forbidden on this computer, or only in part.
        [unnamed] Something that you have forbidden on several computers isn’t forbidden on one of them, or only in part.
       *[other] Something that you have forbidden on several computers isn’t forbidden on { $computer }, or only in part.
    }
    .help = { $computer ->
        [here] On several computers at once, you can only forbid sending emails with Apple Mail, for all email accounts together. For anything else, revoke the permission on this computer, or switch the ability off.
        [unnamed] On several computers at once, you can only forbid sending emails with Apple Mail, for all email accounts together. For anything else, revoke the permission on that computer, or switch the ability off there.
       *[other] On several computers at once, you can only forbid sending emails with Apple Mail, for all email accounts together. For anything else, revoke the permission on { $computer }, or switch the ability off there.
    }
# Accounts are the users that can sign in to the computer.
permissions_were_open = { $computer ->
        [here] Other accounts on this computer could change your saved permissions. They can’t any more.
        [unnamed] Other accounts on that computer could change your saved permissions. They can’t any more.
       *[other] Other accounts on { $computer } could change your saved permissions. They can’t any more.
    }
    .help = Look through your permissions, because another account may have changed them.
# Whatever the person decided, it’s the decision that may not count yet. A thing that they revoked may still be allowed. The help doesn’t say
# “forbid”, because nothing can be forbidden for one computer alone.
signer_unread = { $computer ->
        [here] If you allow, forbid or revoke something with one of your phones or computers, that may not count on this computer yet, because this version of { -browser-and-computer-use } can’t check it.
        [unnamed] If you allow, forbid or revoke something with one of your phones or computers, that may not count on one of your computers yet, because this version of { -browser-and-computer-use } can’t check it.
       *[other] If you allow, forbid or revoke something with one of your phones or computers, that may not count on { $computer } yet, because this version of { -browser-and-computer-use } can’t check it.
    }
    .help = { $computer ->
        [here] Update { -browser-and-computer-use }. Until then, allow or revoke it on this computer itself.
        [unnamed] Update { -browser-and-computer-use }. Until then, allow or revoke it on that computer itself.
       *[other] Update { -browser-and-computer-use }. Until then, allow or revoke it on { $computer } itself.
    }
# As above, the help can’t say “forbid”.
connected_devices_silent = { $computer ->
        [here] { -connected-devices } doesn’t answer, so this computer doesn’t hear what you allow, forbid or revoke on your other devices.
        [unnamed] { -connected-devices } doesn’t answer, so that computer doesn’t hear what you allow, forbid or revoke on your other devices.
       *[other] { -connected-devices } doesn’t answer, so { $computer } doesn’t hear what you allow, forbid or revoke on your other devices.
    }
    .help = { $computer ->
        [here] Until it answers, allow or revoke things on this computer itself. If this lasts, restart { -connected-devices }.
        [unnamed] Until it answers, allow or revoke things on that computer itself. If this lasts, restart { -connected-devices }.
       *[other] Until it answers, allow or revoke things on { $computer } itself. If this lasts, restart { -connected-devices }.
    }
# As above, it’s the decision that doesn’t count yet.
permission_dated_ahead = { $computer ->
        [here] One of your decisions to allow, forbid or revoke something doesn’t count on this computer yet, because its date is in the future.
        [unnamed] One of your decisions to allow, forbid or revoke something doesn’t count on that computer yet, because its date is in the future.
       *[other] One of your decisions to allow, forbid or revoke something doesn’t count on { $computer } yet, because its date is in the future.
    }
    .help = Check that the clocks of your computers and phones are right.
# The parts of CortexKit tell each other over the Message Bus what the person has revoked. Nobody has to know its name.
message_service_unreachable = { -browser-and-computer-use } can’t hear from the other parts of { -cortexkit } at the moment, so a permission that you revoke may still count for a while.
    .help = { $computer ->
        [here] If this lasts, restart this computer.
        [unnamed] If this lasts, restart that computer.
       *[other] If this lasts, restart { $computer }.
    }
permission_files_unsafe = { $computer ->
        [here] Your saved permissions don’t count at the moment, because other accounts on this computer could change them.
        [unnamed] Your saved permissions don’t count at the moment, because other accounts on that computer could change them.
       *[other] Your saved permissions don’t count at the moment, because other accounts on { $computer } could change them.
    }
    .help = Let { -cortexkit } check itself. It says what to do.
    .command = ck doctor
permissions_unreadable = Your saved permissions can’t be read, so your Fonsos ask again for what you had allowed.
    .help = Let { -cortexkit } check itself. It says what to do.
    .command = ck doctor
# In this one and the next three, the person’s yes doesn’t count for a while, for safety. That’s a nuisance and no danger.
removal_newer = { $computer ->
        [here] What you allowed on approval cards doesn’t count on this computer, because this version of { -browser-and-computer-use } can’t read something that you revoked.
        [unnamed] What you allowed on approval cards doesn’t count on that computer, because this version of { -browser-and-computer-use } can’t read something that you revoked.
       *[other] What you allowed on approval cards doesn’t count on { $computer }, because this version of { -browser-and-computer-use } can’t read something that you revoked.
    }
    .help = Update { -browser-and-computer-use }.
removal_not_saved = What you allowed on approval cards doesn’t count for now, because something that you revoked couldn’t be saved.
    .help = { $computer ->
        [here] Check that the disk of this computer isn’t full.
        [unnamed] Check that the disk of that computer isn’t full.
       *[other] Check that the disk of { $computer } isn’t full.
    }
removals_unreachable = What you allowed on approval cards doesn’t count for now, because { -browser-and-computer-use } can’t find out what you revoked.
    .help = { $computer ->
        [here] If this lasts, restart this computer.
        [unnamed] If this lasts, restart that computer.
       *[other] If this lasts, restart { $computer }.
    }
removals_still_checked = What you allowed on approval cards doesn’t count for now, because { -browser-and-computer-use } is still checking what you revoked.
    .help = { $computer ->
        [here] If this lasts, restart this computer.
        [unnamed] If this lasts, restart that computer.
       *[other] If this lasts, restart { $computer }.
    }
# A restart finishes the change. That’s the real cure here.
permission_change_interrupted = A change to your permissions was interrupted, so for now you can’t allow or revoke anything for websites and apps.
    .help = Restart { -browser-and-computer-use } to finish the change. If that doesn’t help, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
# In this one and the next three, a permission doesn’t count, but something forbidden does. So nothing is allowed that shouldn’t be.
shared_permissions_unreadable = { $computer ->
        [here] The permissions shared between your computers can’t be read, so none of them counts on this computer. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
        [unnamed] The permissions shared between your computers can’t be read, so none of them counts on that computer. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
       *[other] The permissions shared between your computers can’t be read, so none of them counts on { $computer }. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
    }
    .help = Restart { -browser-and-computer-use }. If that doesn’t help, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
shared_permissions_newer = { $computer ->
        [here] A newer version of { -browser-and-computer-use } saved the permissions shared between your computers, so none of them counts on this computer. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
        [unnamed] A newer version of { -browser-and-computer-use } saved the permissions shared between your computers, so none of them counts on that computer. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
       *[other] A newer version of { -browser-and-computer-use } saved the permissions shared between your computers, so none of them counts on { $computer }. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
    }
    .help = Update { -browser-and-computer-use }.
shared_permissions_not_opened = { $computer ->
        [here] The permissions shared between your computers couldn’t be saved, so none of them counts on this computer. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
        [unnamed] The permissions shared between your computers couldn’t be saved, so none of them counts on that computer. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
       *[other] The permissions shared between your computers couldn’t be saved, so none of them counts on { $computer }. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
    }
    .help = { $computer ->
        [here] Check that the disk of this computer isn’t full. It’s tried again by itself.
        [unnamed] Check that the disk of that computer isn’t full. It’s tried again by itself.
       *[other] Check that the disk of { $computer } isn’t full. It’s tried again by itself.
    }
shared_permissions_missing = { $computer ->
        [here] The permissions shared between your computers are missing on this computer, so none of them counts here. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
        [unnamed] The permissions shared between your computers are missing on that computer, so none of them counts there. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
       *[other] The permissions shared between your computers are missing on { $computer }, so none of them counts there. If it’s a Mac, no Fonso can send emails from it either. What you have forbidden stays forbidden.
    }
    .help = If this lasts longer than a few minutes, restart { -connected-devices }.
# “it” in “Until it knows” is the computer: it has to find out first whether it missed one. “Computers” is the name of a page of the app, exactly as the app has it in your language.
shared_permissions_paused = { $computer ->
        [here] This computer may have missed a change from your other computers. Until it knows, shared permissions don’t count here, and Fonsos ask again.
        [unnamed] That computer may have missed a change from your other computers. Until it knows, shared permissions don’t count there, and Fonsos ask again.
       *[other] { $computer } may have missed a change from your other computers. Until it knows, shared permissions don’t count there, and Fonsos ask again.
    }
    .help = If this lasts, the page “Computers” in Alfonso says why.
# A phone can have an app called Mail, too, so the help always says on which computer.
email_still_handed_over = What you allowed on approval cards doesn’t count for now, because Apple Mail is still busy with an email.
    .help = { $computer ->
        [here] If this lasts longer than a few minutes, quit Mail on this computer and open it again.
        [unnamed] If this lasts longer than a few minutes, quit Mail on that computer and open it again.
       *[other] If this lasts longer than a few minutes, quit Mail on { $computer } and open it again.
    }
deleted_fonso_browser_left = { $computer ->
        [here] The browser of a deleted Fonso couldn’t be removed yet, so its sign-ins may still be on this computer.
        [unnamed] The browser of a deleted Fonso couldn’t be removed yet, so its sign-ins may still be on that computer.
       *[other] The browser of a deleted Fonso couldn’t be removed yet, so its sign-ins may still be on { $computer }.
    }
    .help = { $computer ->
        [here] Restart this computer. Then it’s tried again.
        [unnamed] Restart that computer. Then it’s tried again.
       *[other] Restart { $computer }. Then it’s tried again.
    }
# Alfonso puts the text into Mail as a signature for a moment. “Alfonso temporary text” is the name of that signature and stays in
# English in every language.
mail_text_left_no_permission = The text of an email may be left in Mail, and Alfonso isn’t allowed to remove it.
    .help = { $computer ->
        [here] Delete the signature “Alfonso temporary text” in Mail on this computer.
        [unnamed] Delete the signature “Alfonso temporary text” in Mail on that computer.
       *[other] Delete the signature “Alfonso temporary text” in Mail on { $computer }.
    }
# “Alfonso temporary text” is the name of the signature and stays in English in every language.
mail_text_left = The text of an email may be left in Mail, as the signature “Alfonso temporary text”.
    .help = { $computer ->
        [here] Open Mail on this computer, and Alfonso removes the signature.
        [unnamed] Open Mail on that computer, and Alfonso removes the signature.
       *[other] Open Mail on { $computer }, and Alfonso removes the signature.
    }
# A person can limit what their Fonsos may read and send with Apple Mail. If these limits can’t be read, nothing with Apple Mail is allowed at all, so
# nobody reads more than they may. “Abilities” are what the person can switch on for a Fonso.
mail_limits_damaged = { -browser-and-computer-use } can’t read the limits on Apple Mail access. Fonsos can’t use Apple Mail abilities.
    .help = Ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
# An older version was put back after a newer one had saved these limits.
mail_limits_newer = A newer version saved the limits on Apple Mail access.
    .help = Update { -browser-and-computer-use }.
service_too_old = { -cortexkit } is too old for { -browser-and-computer-use }, so some things don’t work.
    .help = Update { -cortexkit }.
settings_refused = { -browser-and-computer-use } can’t use its settings, so it turns down everything that your Fonsos ask for.
    .help = Look at what is wrong with them.
    .command = ck config status
settings_missing = { -browser-and-computer-use } hasn’t received its settings yet. Until then, it turns down everything that your Fonsos ask for.
    .help = If this lasts, look why they’re missing.
    .command = ck config status
still_starting = { -browser-and-computer-use } is taking long to start. Until then, it turns down everything that your Fonsos ask for.
    .help = If this lasts, look whether it’s waiting for its settings.
    .command = ck config status
moves_unreadable = { -browser-and-computer-use } turns down everything that your Fonsos ask for, because it can’t read which Fonsos have moved to another computer.
    .help = If this lasts, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
# This log is only for looking up what Fonsos did. Nothing waits for it.
activity_not_saved = What your Fonsos do in browsers and apps can’t be written to the log. They can go on working.
    .help = { $computer ->
        [here] Check that the disk of this computer isn’t full.
        [unnamed] Check that the disk of that computer isn’t full.
       *[other] Check that the disk of { $computer } isn’t full.
    }
calls_not_saved = { -browser-and-computer-use } turns down everything that your Fonsos ask for, because it can’t save its records.
    .help = If this lasts, free up disk space and restart { -browser-and-computer-use }. If that doesn’t help, let { -cortexkit } check itself.
    .command = ck doctor
cards_newer = Your Fonsos can’t ask you for anything new, because a newer version of { -browser-and-computer-use } saved the list of open approval cards.
    .help = Update { -browser-and-computer-use }.
cards_unreadable = Your Fonsos can’t ask you for anything new, because the list of open approval cards can’t be read.
    .help = Let { -cortexkit } check itself. It says what to do.
    .command = ck doctor
# An extension in the person’s own Chrome lets Fonsos use it.
chrome_not_listened = { $computer ->
        [here] Your Fonsos can’t reach your Chrome on this computer, because the connection to the Alfonso extension couldn’t be opened.
        [unnamed] Your Fonsos can’t reach your Chrome on that computer, because the connection to the Alfonso extension couldn’t be opened.
       *[other] Your Fonsos can’t reach your Chrome on { $computer }, because the connection to the Alfonso extension couldn’t be opened.
    }
    .help = { $computer ->
        [here] If this lasts, restart this computer.
        [unnamed] If this lasts, restart that computer.
       *[other] If this lasts, restart { $computer }.
    }
# It remembers which chats have seen something private, such as an email.
private_record_unreadable = { -browser-and-computer-use } can’t read which chats have seen something private, such as an email. For now, it treats all chats as private, so you may be asked before a chat goes to an AI provider.
    .help = Let { -cortexkit } check itself. It says what to do.
    .command = ck doctor
computer_id_missing = { $computer ->
        [here] The ID of this computer can’t be read, so permissions can’t be saved or revoked for good.
        [unnamed] The ID of that computer can’t be read, so permissions can’t be saved or revoked for good.
       *[other] The ID of { $computer } can’t be read, so permissions can’t be saved or revoked for good.
    }
    .help = { $computer ->
        [here] Restart this computer. If that doesn’t help, ask for help at cortexkit.io/support.
        [unnamed] Restart that computer. If that doesn’t help, ask for help at cortexkit.io/support.
       *[other] Restart { $computer }. If that doesn’t help, ask for help at cortexkit.io/support.
    }
    .link = https://cortexkit.io/support
shared_permissions_nearly_full = There’s hardly any room left for changes to the permissions shared between your computers. Everything still works.
    .help = Revoking permissions frees no room. Ask for help at cortexkit.io/support before it’s full.
    .link = https://cortexkit.io/support
action_doesnt_end = An action in an app or a browser doesn’t end, so the next ones may have to wait.
    .help = If this lasts longer than a few minutes, restart { -browser-and-computer-use }.
action_takes_long = An action of a Fonso in an app or a browser is taking unusually long, so others may have to wait.
    .help = If it doesn’t end, restart { -browser-and-computer-use }.
answers_slowly = { -browser-and-computer-use } is answering slowly at the moment, so your Fonsos may have to wait.
    .help = If this lasts longer than a few minutes, restart { -browser-and-computer-use }.
saves_slowly = { -browser-and-computer-use } can save only very slowly, so some actions of your Fonsos are turned down.
    .help = { $computer ->
        [here] If this lasts, check that the disk isn’t full, and restart this computer.
        [unnamed] If this lasts, check that the disk isn’t full, and restart that computer.
       *[other] If this lasts, check that the disk isn’t full, and restart { $computer }.
    }

# --- Switching an ability on or off for a Fonso. An ability lets a Fonso read something of the person, such as a calendar, or use an app.

abilities_being_checked = The list of installed abilities is being checked.
    .help = Try again in a moment.
ability_changed = This ability, or what you can choose for it, has changed in the meantime.
    .help = Look at it again before you switch it on.
ability_copy_invalid = This ability doesn’t work, because its files are missing or were changed.
    .help = Remove the ability and install it again.
# Some abilities are built in. Others are installed from a catalog.
ability_host_unavailable = This version of { -browser-and-computer-use } can only use built-in abilities, not installed ones.
    .help = Use a built-in ability, or update { -browser-and-computer-use }.
ability_not_installed = This ability isn’t installed any more.
    .help = Install it again if you still want to use it.
ability_permissions_newer = A newer version of { -browser-and-computer-use } saved which abilities are on, and this one can’t read that.
    .help = Update { -browser-and-computer-use }.
ability_permissions_not_saved = The change couldn’t be saved.
    .help = { $computer ->
        [here] Check that the disk of this computer isn’t full. Then look whether the ability is on or off.
        [unnamed] Check that the disk of that computer isn’t full. Then look whether the ability is on or off.
       *[other] Check that the disk of { $computer } isn’t full. Then look whether the ability is on or off.
    }
ability_permissions_unreadable = { -browser-and-computer-use } can’t read which abilities are on, so none can be used, switched on or switched off.
    .help = Let { -cortexkit } check itself. It says what to do.
    .command = ck doctor
ability_unknown = { $computer ->
        [here] This ability doesn’t exist on this computer.
        [unnamed] This ability doesn’t exist on that computer.
       *[other] This ability doesn’t exist on { $computer }.
    }
    .help = Look at the list of abilities again.
ability_version_revoked = The publisher withdrew this version of the ability.
    .help = Remove the ability, or install a corrected version.
# The person typed the address of which a Fonso may read the mail.
address_invalid = This isn’t a single, complete email address.
    .help = Enter one email address, such as billing@example.com.
# An email address can belong to one Fonso only.
address_taken = Another Fonso already has this address.
    .help = Enter another one, or switch the ability off for the other Fonso first.
nothing_to_pick = { $computer ->
        [here] There is nothing on this computer that you could choose for this ability.
        [unnamed] There is nothing on that computer that you could choose for this ability.
       *[other] There is nothing on { $computer } that you could choose for this ability.
    }
    .help = Add something first, for example a calendar. Then try again.
platform_unlisted = { $computer ->
        [here] The publisher doesn’t offer this ability for the system of this computer.
        [unnamed] The publisher doesn’t offer this ability for the system of that computer.
       *[other] The publisher doesn’t offer this ability for the system of { $computer }.
    }
    .help = Use it on a computer that it supports.
# Its limits say which apps and websites the ability may use.
reach_unenforceable = { $computer ->
        [here] { -browser-and-computer-use } can’t make sure on this computer that this ability uses only the apps and websites that it may use, so the ability stays off.
        [unnamed] { -browser-and-computer-use } can’t make sure on that computer that this ability uses only the apps and websites that it may use, so the ability stays off.
       *[other] { -browser-and-computer-use } can’t make sure on { $computer } that this ability uses only the apps and websites that it may use, so the ability stays off.
    }
    .help = Use this ability on another computer.
# Good news: the person switched off an ability or revoked a permission for sending email, and that has worked. Only what Apple Mail
# already had may still go out or be saved as a draft. It must not sound like an error.
mail_may_still_finish = What you switched off or revoked no longer counts. At most, one email that Apple Mail already had is still sent or saved as a draft.
# While a backup is being brought back, before anything has changed.
records_not_moved = { $computer ->
        [here] The record of recent actions on this computer can’t be read or moved. So nothing is brought back from a backup, and everything stays as it is.
        [unnamed] The record of recent actions on one of your computers can’t be read or moved. So nothing is brought back from a backup, and everything stays as it is.
       *[other] The record of recent actions on { $computer } can’t be read or moved. So nothing is brought back from a backup, and everything stays as it is.
    }
    .help = Check that the disk isn’t full, restart { -browser-and-computer-use } and try again.
    .command = ck module restart cerebellum

# --- Reading what is on the person’s computer. { $store } says what: calendars, contacts, mail, chats of Apple’s app Messages, notes of Apple’s
# app Notes, or reminders. Messages and Notes have names of their own in each language on a Mac.

# The system of the computer has to allow it. That works only on the computer, not from a phone.
store_setup_needed = { $store ->
        [calendar] { -browser-and-computer-use } isn’t allowed to read your calendars yet.
        [contacts] { -browser-and-computer-use } isn’t allowed to read your contacts yet.
        [mail] { -browser-and-computer-use } isn’t allowed to read your mail yet.
        [messages] { -browser-and-computer-use } isn’t allowed to read your chats in Messages yet.
        [notes] { -browser-and-computer-use } isn’t allowed to read your notes in Notes yet.
        [reminders] { -browser-and-computer-use } isn’t allowed to read your reminders yet.
       *[other] { -browser-and-computer-use } isn’t allowed to read this yet.
    }
    .help = { $computer ->
        [here] Allow it on this computer, then try again.
        [unnamed] Allow it on that computer itself, then try again.
       *[other] Allow it on { $computer } itself, then try again.
    }
# The system asked the person, and the answer was no or none.
store_setup_declined = { $store ->
        [calendar] { -browser-and-computer-use } wasn’t given access to your calendars.
        [contacts] { -browser-and-computer-use } wasn’t given access to your contacts.
        [mail] { -browser-and-computer-use } wasn’t given access to your mail.
        [messages] { -browser-and-computer-use } wasn’t given access to your chats in Messages.
        [notes] { -browser-and-computer-use } wasn’t given access to your notes in Notes.
        [reminders] { -browser-and-computer-use } wasn’t given access to your reminders.
       *[other] { -browser-and-computer-use } wasn’t given access to this.
    }
    .help = { $computer ->
        [here] Allow it in the system settings of this computer, then try again.
        [unnamed] Allow it in the system settings of that computer, then try again.
       *[other] Allow it in the system settings of { $computer }, then try again.
    }
store_slow = { $store ->
        [calendar] It took too long to read your calendars.
        [contacts] It took too long to read your contacts.
        [mail] It took too long to read your mail.
        [messages] It took too long to read your chats in Messages.
        [notes] It took too long to read your notes in Notes.
        [reminders] It took too long to read your reminders.
       *[other] It took too long to read this.
    }
    .help = Try again in a moment.
store_unsupported = { $computer ->
        [here] { $store ->
            [calendar] Your calendars can’t be read with the system of this computer.
            [contacts] Your contacts can’t be read with the system of this computer.
            [mail] Your mail can’t be read with the system of this computer.
            [messages] Your chats in Messages can’t be read with the system of this computer.
            [notes] Your notes in Notes can’t be read with the system of this computer.
            [reminders] Your reminders can’t be read with the system of this computer.
           *[other] This can’t be read with the system of this computer.
        }
        [unnamed] { $store ->
            [calendar] Your calendars can’t be read with the system of that computer.
            [contacts] Your contacts can’t be read with the system of that computer.
            [mail] Your mail can’t be read with the system of that computer.
            [messages] Your chats in Messages can’t be read with the system of that computer.
            [notes] Your notes in Notes can’t be read with the system of that computer.
            [reminders] Your reminders can’t be read with the system of that computer.
           *[other] This can’t be read with the system of that computer.
        }
       *[other] { $store ->
            [calendar] Your calendars can’t be read with the system of { $computer }.
            [contacts] Your contacts can’t be read with the system of { $computer }.
            [mail] Your mail can’t be read with the system of { $computer }.
            [messages] Your chats in Messages can’t be read with the system of { $computer }.
            [notes] Your notes in Notes can’t be read with the system of { $computer }.
            [reminders] Your reminders can’t be read with the system of { $computer }.
           *[other] This can’t be read with the system of { $computer }.
        }
    }
    .help = Updating the system may help. Otherwise, use another computer.
# That happens mostly after the system was updated.
store_format_unknown = { $store ->
        [calendar] Your calendars can’t be read, because this version of { -browser-and-computer-use } doesn’t know how they’re saved.
        [contacts] Your contacts can’t be read, because this version of { -browser-and-computer-use } doesn’t know how they’re saved.
        [mail] Your mail can’t be read, because this version of { -browser-and-computer-use } doesn’t know how it’s saved.
        [messages] Your chats in Messages can’t be read, because this version of { -browser-and-computer-use } doesn’t know how they’re saved.
        [notes] Your notes in Notes can’t be read, because this version of { -browser-and-computer-use } doesn’t know how they’re saved.
        [reminders] Your reminders can’t be read, because this version of { -browser-and-computer-use } doesn’t know how they’re saved.
       *[other] This can’t be read, because this version of { -browser-and-computer-use } doesn’t know how it’s saved.
    }
    .help = Update { -browser-and-computer-use }.
store_failed = { $store ->
        [calendar] Your calendars can’t be read at the moment.
        [contacts] Your contacts can’t be read at the moment.
        [mail] Your mail can’t be read at the moment.
        [messages] Your chats in Messages can’t be read at the moment.
        [notes] Your notes in Notes can’t be read at the moment.
        [reminders] Your reminders can’t be read at the moment.
       *[other] This can’t be read at the moment.
    }
    .help = Try again in a moment. If this continues, check that the app with this data still works.
# A small program of ours reads the data. It’s started only if it belongs to this version.
reader_unverified = { $store ->
        [calendar] Your calendars can’t be read, because a part of { -browser-and-computer-use } doesn’t belong to this version.
        [contacts] Your contacts can’t be read, because a part of { -browser-and-computer-use } doesn’t belong to this version.
        [mail] Your mail can’t be read, because a part of { -browser-and-computer-use } doesn’t belong to this version.
        [messages] Your chats in Messages can’t be read, because a part of { -browser-and-computer-use } doesn’t belong to this version.
        [notes] Your notes in Notes can’t be read, because a part of { -browser-and-computer-use } doesn’t belong to this version.
        [reminders] Your reminders can’t be read, because a part of { -browser-and-computer-use } doesn’t belong to this version.
       *[other] This can’t be read, because a part of { -browser-and-computer-use } doesn’t belong to this version.
    }
    .help = Update { -browser-and-computer-use }, or install it again.
mail_missing = { $computer ->
        [here] There is no mail in Apple Mail on this computer.
        [unnamed] There is no mail in Apple Mail on that computer.
       *[other] There is no mail in Apple Mail on { $computer }.
    }
    .help = { $computer ->
        [here] Open Mail on this computer, add an email account and wait until your mail is there. Then try again.
        [unnamed] Open Mail on that computer, add an email account and wait until your mail is there. Then try again.
       *[other] Open Mail on { $computer }, add an email account and wait until your mail is there. Then try again.
    }
# Messages is Apple’s app.
messages_missing = { $computer ->
        [here] There are no chats in Messages on this computer.
        [unnamed] There are no chats in Messages on that computer.
       *[other] There are no chats in Messages on { $computer }.
    }
    .help = { $computer ->
        [here] Open Messages on this computer, sign in and wait until your chats are there. Then try again.
        [unnamed] Open Messages on that computer, sign in and wait until your chats are there. Then try again.
       *[other] Open Messages on { $computer }, sign in and wait until your chats are there. Then try again.
    }
# Only on Linux, in this one and the next two. GNOME Calendar, GNOME Contacts and Evolution are apps.
calendar_missing = { $computer ->
        [here] There is no calendar on this computer that can be read.
        [unnamed] There is no calendar on that computer that can be read.
       *[other] There is no calendar on { $computer } that can be read.
    }
    .help = Install GNOME Calendar or Evolution and add a calendar. Then try again.
reminders_missing = { $computer ->
        [here] There is no task list on this computer that can be read.
        [unnamed] There is no task list on that computer that can be read.
       *[other] There is no task list on { $computer } that can be read.
    }
    .help = Install Evolution and add a task list. Then try again.
contacts_missing = { $computer ->
        [here] There is no address book on this computer that can be read.
        [unnamed] There is no address book on that computer that can be read.
       *[other] There is no address book on { $computer } that can be read.
    }
    .help = Install GNOME Contacts or Evolution and add an address book. Then try again.

# --- “Verify it’s you”: before an ability is switched on, the person confirms with a fingerprint, a face or a password. The words are the
# same as in the list of the CortexKit service.

check_declined = “Verify it’s you” was answered with no, or it failed too often.
    .help = Try again if you still want to switch the ability on.
check_not_completed = “Verify it’s you” was closed, or nobody answered it in time.
    .help = Try again and answer the question.
check_unavailable = { $computer ->
        [here] “Verify it’s you” can’t be shown on this computer at the moment.
        [unnamed] “Verify it’s you” can’t be shown on that computer at the moment.
       *[other] “Verify it’s you” can’t be shown on { $computer } at the moment.
    }
    .help = { $computer ->
        [here] If the screen of this computer is locked, unlock it. Then try again.
        [unnamed] If the screen of that computer is locked, unlock it. Then try again.
       *[other] If the screen of { $computer } is locked, unlock it. Then try again.
    }
check_failed = “Verify it’s you” couldn’t be shown, because of a fault of ours.
    .help = Try again. If this continues, look for a newer version.

# --- Revoking or confirming a permission that the person gave earlier.

# “Allow again” is a button. Take the word that the apps have for it.
deny_needs_your_device = You have forbidden this on several of your computers, so you can’t simply take that back.
    .help = Choose “Allow again” for it and verify it’s you.
email_permissions_unavailable = What you allowed or forbade for sending emails can’t be read or changed at the moment.
    .help = { $computer ->
        [here] Check that the disk of this computer isn’t full. Then try again.
        [unnamed] Check that the disk of that computer isn’t full. Then try again.
       *[other] Check that the disk of { $computer } isn’t full. Then try again.
    }
permission_gone = This permission isn’t there any more, or it counts on one computer only.
    .help = Look at your permissions again.
permission_not_removed = Revoking this permission couldn’t be saved, so it may still count.
    .help = { $computer ->
        [here] Check that the disk of this computer isn’t full, then try again. If that doesn’t help, ask for help at cortexkit.io/support.
        [unnamed] Check that the disk of that computer isn’t full, then try again. If that doesn’t help, ask for help at cortexkit.io/support.
       *[other] Check that the disk of { $computer } isn’t full, then try again. If that doesn’t help, ask for help at cortexkit.io/support.
    }
    .link = https://cortexkit.io/support
shared_permission_unusable = { $computer ->
        [here] This permission is shared between your computers, but this computer can’t use it.
        [unnamed] This permission is shared between your computers, but one of them can’t use it.
       *[other] This permission is shared between your computers, but { $computer } can’t use it.
    }
    .help = { $computer ->
        [here] Check that this computer is still connected to your other computers.
        [unnamed] Check that the computer is still connected to your others.
       *[other] Check that { $computer } is still connected to your other computers.
    }

# --- What a check of this part finds. Some of it can only be so on Windows.

# An older version was put back after a newer one had saved its data.
data_newer = { $computer ->
        [here] A newer version of { -browser-and-computer-use } saved its data on this computer, and this version can’t open it.
        [unnamed] A newer version of { -browser-and-computer-use } saved its data on that computer, and this version can’t open it.
       *[other] A newer version of { -browser-and-computer-use } saved its data on { $computer }, and this version can’t open it.
    }
    .help = Update { -browser-and-computer-use }.
# One of the files with permissions, open approval cards or records of what is private is damaged. “For example”, because it needn’t be the
# permissions.
data_unreadable = { $computer ->
        [here] { -browser-and-computer-use } can’t read a part of its data on this computer, for example permissions. So it turns down some of what your Fonsos ask for. What you have forbidden stays forbidden.
        [unnamed] { -browser-and-computer-use } can’t read a part of its data on that computer, for example permissions. So it turns down some of what your Fonsos ask for. What you have forbidden stays forbidden.
       *[other] { -browser-and-computer-use } can’t read a part of its data on { $computer }, for example permissions. So it turns down some of what your Fonsos ask for. What you have forbidden stays forbidden.
    }
    .help = Bring { -browser-and-computer-use } back from a backup.
# Reading, not changing: other people with an account on the same computer could look at what is saved.
data_folder_open = { $computer ->
        [here] Other accounts on this computer can read what { -browser-and-computer-use } has saved.
        [unnamed] Other accounts on that computer can read what { -browser-and-computer-use } has saved.
       *[other] Other accounts on { $computer } can read what { -browser-and-computer-use } has saved.
    }
    .help = Let { -cortexkit } check itself. It can prevent that from now on.
    .command = ck doctor
# The same trouble and the same sentence as permission_files_unsafe, but here with what to do.
permission_folder_unsafe = { $computer ->
        [here] Your saved permissions don’t count at the moment, because other accounts on this computer could change them.
        [unnamed] Your saved permissions don’t count at the moment, because other accounts on that computer could change them.
       *[other] Your saved permissions don’t count at the moment, because other accounts on { $computer } could change them.
    }
    .help = { $folder ->
        [missing] Make sure that only your own account can change the folder that they’re saved in. Then restart { -browser-and-computer-use }.
       *[other] Make sure that only your own account can change { $folder }. Then restart { -browser-and-computer-use }.
    }
# The browser that Fonsos have for themselves, not the person’s own Chrome.
fonso_browser_moved = { $computer ->
        [here] Your Fonsos can’t open their browser on this computer, because its folder was moved or brought back from a backup.
        [unnamed] Your Fonsos can’t open their browser on that computer, because its folder was moved or brought back from a backup.
       *[other] Your Fonsos can’t open their browser on { $computer }, because its folder was moved or brought back from a backup.
    }
    .help = Ask a Fonso to use its browser. You then get an approval card, where you can say that the folder is right.
# A small program that belongs to Browser and Computer Use is gone.
calendar_reader_missing = { $computer ->
        [here] A part of { -browser-and-computer-use } is missing on this computer, so your Fonsos can’t read your calendars, reminders or contacts.
        [unnamed] A part of { -browser-and-computer-use } is missing on that computer, so your Fonsos can’t read your calendars, reminders or contacts.
       *[other] A part of { -browser-and-computer-use } is missing on { $computer }, so your Fonsos can’t read your calendars, reminders or contacts.
    }
    .help = Set { -browser-and-computer-use } up again. That puts the missing part back.
    .command = ck setup cerebellum
# As the one above, for Apple’s apps Mail and Messages.
mail_reader_missing = { $computer ->
        [here] A part of { -browser-and-computer-use } is missing on this computer, so your Fonsos can’t read your mail or your chats in Messages.
        [unnamed] A part of { -browser-and-computer-use } is missing on that computer, so your Fonsos can’t read your mail or your chats in Messages.
       *[other] A part of { -browser-and-computer-use } is missing on { $computer }, so your Fonsos can’t read your mail or your chats in Messages.
    }
    .help = Set { -browser-and-computer-use } up again. That puts the missing part back.
    .command = ck setup cerebellum
# The check can’t see whether Alfonso may control Mail. “Alfonso temporary text” is the name of the signature and stays in English in every
# language.
mail_text_may_be_left = { $computer ->
        [here] The text of an email may be left in Mail on this computer, as the signature “Alfonso temporary text”.
        [unnamed] The text of an email may be left in Mail on that computer, as the signature “Alfonso temporary text”.
       *[other] The text of an email may be left in Mail on { $computer }, as the signature “Alfonso temporary text”.
    }
    .help = { $computer ->
        [here] Open Mail on this computer, and Alfonso removes the signature if it’s allowed to control Mail. Otherwise, delete it in the settings of Mail.
        [unnamed] Open Mail on that computer, and Alfonso removes the signature if it’s allowed to control Mail. Otherwise, delete it in the settings of Mail.
       *[other] Open Mail on { $computer }, and Alfonso removes the signature if it’s allowed to control Mail. Otherwise, delete it in the settings of Mail.
    }
# Windows only. A Chrome that was installed for one person only lies in a folder that every program of this person can change.
chrome_folder_open = { $computer ->
        [here] Other programs on this computer can change the Chrome that your Fonsos use. Alfonso checks only Chrome’s main file, so it wouldn’t notice every change.
        [unnamed] Other programs on that computer can change the Chrome that your Fonsos use. Alfonso checks only Chrome’s main file, so it wouldn’t notice every change.
       *[other] Other programs on { $computer } can change the Chrome that your Fonsos use. Alfonso checks only Chrome’s main file, so it wouldn’t notice every change.
    }
    .help = Install Chrome for all users of the computer. Then it’s protected against that.
# Windows only. Only information: nothing is known to be wrong.
chrome_folder_not_checked = { $computer ->
        [here] It couldn’t be checked whether other programs on this computer can change the Chrome that your Fonsos use. That doesn’t mean that something is wrong.
        [unnamed] It couldn’t be checked whether other programs on that computer can change the Chrome that your Fonsos use. That doesn’t mean that something is wrong.
       *[other] It couldn’t be checked whether other programs on { $computer } can change the Chrome that your Fonsos use. That doesn’t mean that something is wrong.
    }
# Windows only. The settings name a Chrome in another folder than the protected one.
chrome_for_everyone_not_used = { $computer ->
        [here] This computer has a Chrome that is protected against changes, but your Fonsos use another one.
        [unnamed] That computer has a Chrome that is protected against changes, but your Fonsos use another one.
       *[other] { $computer } has a Chrome that is protected against changes, but your Fonsos use another one.
    }
    .help = Choose the Chrome that is installed for all users.
# Windows only. A window of the Fonsos’ own Chrome, not of the person’s.
fonso_chrome_left_open = { $computer ->
        [here] A Chrome window that was opened for a Fonso may still be open on this computer.
        [unnamed] A Chrome window that was opened for a Fonso may still be open on that computer.
       *[other] A Chrome window that was opened for a Fonso may still be open on { $computer }.
    }
    .help = It has none of your bookmarks and sign-ins. Close it, or restart { -browser-and-computer-use }.
# Windows only. Only information, and a way out if it lasts.
fonso_chrome_not_checked = { $computer ->
        [here] It couldn’t be found out whether a Chrome window that was opened for a Fonso on this computer is still in use. That doesn’t mean that something is wrong.
        [unnamed] It couldn’t be found out whether a Chrome window that was opened for a Fonso on that computer is still in use. That doesn’t mean that something is wrong.
       *[other] It couldn’t be found out whether a Chrome window that was opened for a Fonso on { $computer } is still in use. That doesn’t mean that something is wrong.
    }
    .help = If this continues, restart { -browser-and-computer-use }.

# --- What it asks on approval cards, one phrase for each text of a card. A service compares each of them letter for letter with the English
# that it sent, so nothing here changes without the part of CortexKit that sends the cards.
#
# What decides how far a yes goes has to stay in every form: “domains” include all their subdomains and “sites” count without them.
# “this_computer” means this one only, although the person has others. “Up to” a time is at most that long.

a_browser_on_this_computer = A browser on this computer.
# Label in the history of permissions. { $ability } is the name of the ability as the service gives it, such as Messages. Its permission covers every chat, so no number stands there.
ability_all_chats = { $ability }: All chats
# Label in the history of permissions: how many things of one kind an ability could use, such as “Calendar: 2 calendars”. Never “calendar(s)”: write a form for each number that the language has.
ability_with_count = { $ability }: { $noun ->
    [noun_app] { $count ->
        [one] { $count } app
       *[other] { $count } apps
    }
    [noun_calendar] { $count ->
        [one] { $count } calendar
       *[other] { $count } calendars
    }
    [noun_chat] { $count ->
        [one] { $count } chat
       *[other] { $count } chats
    }
    [noun_command] { $count ->
        [one] { $count } command
       *[other] { $count } commands
    }
    [noun_contact_group] { $count ->
        [one] { $count } contact group
       *[other] { $count } contact groups
    }
    [noun_mail_command] { $count ->
        [one] { $count } mail command
       *[other] { $count } mail commands
    }
    [noun_mailbox] { $count ->
        [one] { $count } mailbox
       *[other] { $count } mailboxes
    }
    [noun_note_folder] { $count ->
        [one] { $count } note folder
       *[other] { $count } note folders
    }
    [noun_reminder_list] { $count ->
        [one] { $count } reminder list
       *[other] { $count } reminder lists
    }
   *[noun_site] { $count ->
        [one] { $count } site
       *[other] { $count } sites
    }
 }
# As above, for an ability with two kinds of things, such as “Unified Inbox: 1 calendar and 2 chats”. Each noun follows its own number.
ability_with_two_counts = { $ability }: { $noun ->
    [noun_app] { $count ->
        [one] { $count } app
       *[other] { $count } apps
    }
    [noun_calendar] { $count ->
        [one] { $count } calendar
       *[other] { $count } calendars
    }
    [noun_chat] { $count ->
        [one] { $count } chat
       *[other] { $count } chats
    }
    [noun_command] { $count ->
        [one] { $count } command
       *[other] { $count } commands
    }
    [noun_contact_group] { $count ->
        [one] { $count } contact group
       *[other] { $count } contact groups
    }
    [noun_mail_command] { $count ->
        [one] { $count } mail command
       *[other] { $count } mail commands
    }
    [noun_mailbox] { $count ->
        [one] { $count } mailbox
       *[other] { $count } mailboxes
    }
    [noun_note_folder] { $count ->
        [one] { $count } note folder
       *[other] { $count } note folders
    }
    [noun_reminder_list] { $count ->
        [one] { $count } reminder list
       *[other] { $count } reminder lists
    }
   *[noun_site] { $count ->
        [one] { $count } site
       *[other] { $count } sites
    }
 } and { $second_noun ->
    [noun_app] { $second_count ->
        [one] { $second_count } app
       *[other] { $second_count } apps
    }
    [noun_calendar] { $second_count ->
        [one] { $second_count } calendar
       *[other] { $second_count } calendars
    }
    [noun_chat] { $second_count ->
        [one] { $second_count } chat
       *[other] { $second_count } chats
    }
    [noun_command] { $second_count ->
        [one] { $second_count } command
       *[other] { $second_count } commands
    }
    [noun_contact_group] { $second_count ->
        [one] { $second_count } contact group
       *[other] { $second_count } contact groups
    }
    [noun_mail_command] { $second_count ->
        [one] { $second_count } mail command
       *[other] { $second_count } mail commands
    }
    [noun_mailbox] { $second_count ->
        [one] { $second_count } mailbox
       *[other] { $second_count } mailboxes
    }
    [noun_note_folder] { $second_count ->
        [one] { $second_count } note folder
       *[other] { $second_count } note folders
    }
    [noun_reminder_list] { $second_count ->
        [one] { $second_count } reminder list
       *[other] { $second_count } reminder lists
    }
   *[noun_site] { $second_count ->
        [one] { $second_count } site
       *[other] { $second_count } sites
    }
 }
access_on_listed_sites = { $access ->
    [browse] Browse on the sites named on this card
    [edit] Edit on the sites named on this card
   *[full] Full site access on the sites named on this card
 }
access_on_public_sites = { $access ->
    [browse] Browse on all public websites
    [edit] Edit on all public websites
   *[full] Full site access on all public websites
 }
accessibility = Accessibility
account = Account
account_without_junk = { $account ->
    [missing] { $number ->
        [missing] { $address ->
            [missing] Another account · all mailboxes except Junk, Spam and Trash
           *[other] Another account ({ $address }) · all mailboxes except Junk, Spam and Trash
        }
       *[other] { $address ->
            [missing] Another account { $number } · all mailboxes except Junk, Spam and Trash
           *[other] Another account { $number } ({ $address }) · all mailboxes except Junk, Spam and Trash
        }
    }
   *[other] { $address ->
        [missing] { $account } · all mailboxes except Junk, Spam and Trash
       *[other] { $account } ({ $address }) · all mailboxes except Junk, Spam and Trash
    }
 }
# Sentence. A Fonso wants to add text to a note in Apple’s app Notes, and the text becomes one more item of the list at the end of the note.
added_as_a_list_item = Added as a list item.
# As above, for a list whose items can be ticked off. The new item isn’t ticked yet.
added_as_an_unticked_item = Added as an unticked item.
all_chats = All chats
all_public_websites_in_browser = { $browser ->
    [own] All public websites, in the Fonso’s own browser.
   *[yours] All public websites, in your Chrome.
 }
all_public_websites_permission = All public websites: { $access ->
    [browse] Browse
    [edit] Edit
    [full] Full site access
    [read_only] Read only
    [read] Read
    [read_and_click] Read and use ordinary links and buttons
    [read_and_type] Read, type and change form fields
   *[read_and_change] Read, fill in forms and make lasting changes
 }
allow = Allow
allow_ability = Allow { $ability }?
allow_access_in_your_chrome = Allow access in your Chrome
allow_app_control = Allow app control
allow_browser_access = Allow browser access
allow_in_app_for_a_while = { $app ->
    [missing] Allow in an app without a readable name for { $time }
   *[other] Allow in { $app } for { $time }
 }
allow_mouse_and_keyboard = Allow mouse and keyboard control
allow_mouse_in_app = { $app ->
    [missing] Allow mouse control in an app without a readable name for { $time }
   *[other] Allow mouse control in { $app } for { $time }
 }
allow_on_listed_sites_for_a_while = Allow for up to { $time } on the sites named below
allow_on_public_sites_for_a_while = Allow on all public websites for up to { $time }
allow_on_sites_for_a_while = Allow on { $sites } for up to { $time }, without subdomains
# Button: the yes to this one change in Calendar, Contacts, Reminders or Notes, and to nothing after it.
allow_once = Allow once
allow_this_call_once = Allow once, only for this one action
allow_this_takeover_once = Allow your mouse and keyboard once, only for this one action
allow_until_app_closes = Allow until the app closes
always_allow_app = { $app ->
    [missing] Always allow an app without a readable name
   *[other] Always allow { $app }
 }
# Button: the yes to this change and to every later one of the same kind in the same list, calendar, place or folder. A short command. In Turkish no word in it may address the person formally. “This place” is an account or a group of contacts. Each button has to contain the words that the sentence below puts between quotation marks.
always_allow_change = { $change ->
    [reminders_complete] Always allow marking reminders as done in this list
    [reminders_reopen] Always allow marking reminders as not done in this list
    [reminders_create] Always allow creating reminders in this list
    [reminders_edit] Always allow editing reminders in this list
    [events_create] Always allow creating events in this calendar
    [events_edit] Always allow editing events in this calendar
    [contacts_create] Always allow creating contacts in this place
    [contacts_edit] Always allow editing contacts in this place
    [notes_create] Always allow creating notes in this folder
    [notes_append] Always allow adding text to notes in this folder
   *[notes_edit] Always allow replacing text in notes in this folder
 }
# Sentence that explains the button above, and the most important one on the card. It says what a tap allows from now on, that nobody is asked any more, how long that lasts, and where it’s taken back. It must not sound smaller than it is. “Permissions” is the name of the page in the apps.
always_allow_change_note = { $change ->
    [reminders_complete] “Always allow” also approves this change. This Fonso can then go on marking reminders as done in this list without asking, until you revoke that in Permissions.
    [reminders_reopen] “Always allow” also approves this change. This Fonso can then go on marking reminders as not done in this list without asking, until you revoke that in Permissions.
    [reminders_create] “Always allow” also approves this change. This Fonso can then go on creating reminders in this list without asking, until you revoke that in Permissions.
    [reminders_edit] “Always allow” also approves this change. This Fonso can then go on editing reminders in this list without asking, until you revoke that in Permissions.
    [events_create] “Always allow” also approves this change. This Fonso can then go on creating events in this calendar without asking, until you revoke that in Permissions.
    [events_edit] “Always allow” also approves this change. This Fonso can then go on editing events in this calendar without asking, until you revoke that in Permissions.
    [contacts_create] “Always allow” also approves this change. This Fonso can then go on creating contacts in this place without asking, until you revoke that in Permissions.
    [contacts_edit] “Always allow” also approves this change. This Fonso can then go on editing contacts in this place without asking, until you revoke that in Permissions.
    [notes_create] “Always allow” also approves this change. This Fonso can then go on creating notes in this folder without asking, until you revoke that in Permissions.
    [notes_append] “Always allow” also approves this change. This Fonso can then go on adding text to notes in this folder without asking, until you revoke that in Permissions.
   *[notes_edit] “Always allow” also approves this change. This Fonso can then go on replacing text in notes in this folder without asking, until you revoke that in Permissions.
 }
always_allow_computer = Always allow the whole computer, except terminals
always_allow_emails_to = { $where ->
    [this_computer] { $fonso ->
        [missing] Send, and always allow this Fonso to email { $address }, on this computer only
       *[other] Send, and always allow { $fonso } to email { $address }, on this computer only
    }
   *[unsaid] { $fonso ->
        [missing] Send, and always allow this Fonso to email { $address }
       *[other] Send, and always allow { $fonso } to email { $address }
    }
 }
always_allow_on_listed_sites = { $where ->
    [this_computer] Always allow on the sites named below, on this computer only
   *[unsaid] Always allow on the sites named below
 }
always_allow_on_public_sites = { $where ->
    [this_computer] Always allow on all public websites, on this computer only
   *[unsaid] Always allow on all public websites
 }
always_allow_on_sites = { $where ->
    [this_computer] { $domains ->
        [missing] { $sites ->
            [missing] Always allow, on this computer only: these sites
           *[other] Always allow, on this computer only: { $sites }, without subdomains
        }
        [one] { $sites ->
            [missing] Always allow, on this computer only: { $domains } and its subdomains
           *[other] Always allow, on this computer only: { $domains } and its subdomains, and { $sites } without subdomains
        }
       *[other] { $sites ->
            [missing] Always allow, on this computer only: { $domains } and their subdomains
           *[other] Always allow, on this computer only: { $domains } and their subdomains, and { $sites } without subdomains
        }
    }
   *[unsaid] { $domains ->
        [missing] { $sites ->
            [missing] Always allow on these sites
           *[other] Always allow on { $sites }, without subdomains
        }
        [one] { $sites ->
            [missing] Always allow on { $domains } and its subdomains
           *[other] Always allow on { $domains } and its subdomains, and on { $sites } without subdomains
        }
       *[other] { $sites ->
            [missing] Always allow on { $domains } and their subdomains
           *[other] Always allow on { $domains } and their subdomains, and on { $sites } without subdomains
        }
    }
 }
an_app_without_a_readable_name = an app without a readable name
another_account = { $number ->
    [missing] Another account
   *[other] Another account { $number }
 }
app = App
app_by_identifier = The app { $app }
application_changed = This app has changed
apps_it_may_use = Apps it may use
ask_for_app = { $app ->
    [missing] Allow access to an app without a readable name?
   *[other] Allow access to { $app }?
 }
ask_for_more_website_access = { $browser ->
    [own] Fonso’s own browser
   *[yours] Your Chrome
 }: { $access ->
    [edit] { $public ->
        [none] increase access to Edit?
        [browse] increase access to Edit on the sites named on this card, or Browse on all public websites?
       *[edit] increase access to Edit on the sites named on this card, or Edit on all public websites?
     }
   *[full] { $public ->
        [none] switch to Full site access, including sign-in and payment forms?
        [browse] switch to Full site access on the sites named on this card, including sign-in and payment forms, or Browse on all public websites?
       *[edit] switch to Full site access on the sites named on this card, including sign-in and payment forms, or Edit on all public websites?
     }
 }
ask_for_mouse_and_keyboard = Allow control of your mouse and keyboard?
ask_for_mouse_in_app = { $app ->
    [missing] Allow use of your mouse in an app without a readable name for { $time }?
   *[other] Allow use of your mouse in { $app } for { $time }?
 }
ask_for_website_access = { $browser ->
    [own] Fonso’s own browser
   *[yours] Your Chrome
 }: { $access ->
    [browse] { $public ->
        [none] allow Browse access?
        [browse] allow Browse access on the sites named on this card, or Browse on all public websites?
       *[edit] allow Browse access on the sites named on this card, or Edit on all public websites?
     }
    [edit] { $public ->
        [none] allow Edit access?
        [browse] allow Edit access on the sites named on this card, or Browse on all public websites?
       *[edit] allow Edit access on the sites named on this card, or Edit on all public websites?
     }
   *[full] { $public ->
        [none] allow Full site access, including sign-in and payment forms?
        [browse] allow Full site access on the sites named on this card, including sign-in and payment forms, or Browse on all public websites?
       *[edit] allow Full site access on the sites named on this card, including sign-in and payment forms, or Edit on all public websites?
     }
 }
# The question on a card before a Fonso changes one thing in Calendar, Contacts, Reminders or Notes. The change itself stands below it. “Replace” means that other words stand there afterwards.
ask_to_change_item = { $change ->
    [reminders_complete] Mark this reminder as done?
    [reminders_reopen] Mark this reminder as not done?
    [reminders_create] Create this reminder?
    [reminders_edit] Edit this reminder?
    [events_create] Create this event?
    [events_edit] Edit this event?
    [contacts_create] Create this contact?
    [contacts_edit] Edit this contact?
    [notes_create] Create this note?
    [notes_append] Add this text to the note?
    [notes_edit] Replace this text in the note?
    [reminders_delete] Delete this reminder?
    [events_delete] Delete this event?
    [contacts_delete] Delete this contact?
   *[notes_delete] Delete this note?
 }
ask_to_clear_the_record = Forget the last Fonso browser, so that a new one can open?
ask_to_copy_login = Copy your { $site } login into the Fonso browser?
ask_to_save_login = Save your { $site } login in the Credential Vault?
ask_to_send_this_email = Send this email with Apple Mail?
ask_to_send_this_reply = Send this reply with Apple Mail?
ask_to_use_profiles_here = Use the Fonso browser profiles at their new location?
before_clearing = Before that
block_email = Block email
block_email_anywhere = Block email with Apple Mail, from any account
block_email_anywhere_to = Block email to { $to } with Apple Mail, from any account
block_email_anywhere_to_anyone = Block email to anyone with Apple Mail, from any account
block_email_anywhere_to_domain = Block email to anyone at { $domain } with Apple Mail, from any account
block_email_from_this_account = Block email from this account
browser = Browser
browser_checks = { $programs ->
    [none_uses_it] No running program is using the Fonso browser profile
    [one_uses_it] A running program is using the Fonso browser profile
   *[not_all_checked] The running programs could not all be checked
 }; { $lock ->
    [gone] The browser’s lock file is gone
    [closed_program] The browser’s lock points to a program that has closed
    [other_program] The browser’s lock points to a program that isn’t a browser
    [running_browser] The browser’s lock points to a running browser
    [other_computer] The browser’s lock was created on another computer
   *[unreadable] The browser’s lock could not be read
 }
browser_launched = Browser launched
browser_profiles_moved = Browser profiles moved
browser_state = { $state ->
    [available] login available
    [other_keychain] can’t be copied (different keychain)
    [temporary] only a temporary login is saved
    [nothing_saved] nothing saved
    [protected_by_system] The operating system protects this browser’s data
    [unreadable] can’t read saved logins
    [safari] can’t be copied from Safari
   *[not_copyable] can’t be copied
 }
calendars_it_may_read = Calendars it may read
can_read = It can read.
can_read_and_act = It can read, and press, fill and type.
# Label above the full text of what would change.
change = Change
# Sentence that protects somebody: it stands on a card before something is deleted. Alfonso itself has no way back, whatever the app with the item can do.
change_cannot_be_undone = { $item ->
    [reminder] The reminder may have details that aren’t shown here. This can’t be undone in Alfonso.
    [event] The event may have details that aren’t shown here. This can’t be undone in Alfonso.
    [contact] The contact may have details that aren’t shown here. This can’t be undone in Alfonso.
   *[note] The note may have details that aren’t shown here. This can’t be undone in Alfonso.
 }
# The title of the card, a short name for what the Fonso wants to do. In languages where a title of a card isn’t a command, it isn’t one here either.
change_item = { $change ->
    [reminders_complete] Mark a reminder as done
    [reminders_reopen] Mark a reminder as not done
    [reminders_create] Create a reminder
    [reminders_edit] Edit a reminder
    [events_create] Create an event
    [events_edit] Edit an event
    [contacts_create] Create a contact
    [contacts_edit] Edit a contact
    [notes_create] Create a note
    [notes_append] Add to a note
    [notes_edit] Replace text in a note
    [reminders_delete] Delete a reminder
    [events_delete] Delete an event
    [contacts_delete] Delete a contact
   *[notes_delete] Delete a note
 }
# The name of a row on the Permissions page: what a Fonso may do without asking, always for many things and not for one. Where it may do that stands below it.
change_permission = { $change ->
    [reminders_complete] Mark reminders as done
    [reminders_reopen] Mark reminders as not done
    [reminders_create] Create reminders
    [reminders_edit] Edit reminders
    [events_create] Create events
    [events_edit] Edit events
    [contacts_create] Create contacts
    [contacts_edit] Edit contacts
    [notes_create] Create notes
    [notes_append] Add text to notes
    [notes_edit] Replace text in notes
    [reminders_delete] Delete reminders
    [events_delete] Delete events
   *[contacts_delete] Delete contacts
 }
# The line below that name: where it counts. { $account } is the account, such as iCloud. A list, calendar or folder can lack a name. For contacts, { $place } is a group or an account.
change_permission_place = { $kind ->
    [list] { $place ->
        [missing] { $account ->
            [missing] The list “Untitled”
           *[other] The list “Untitled” ({ $account })
        }
       *[other] { $account ->
            [missing] The list “{ $place }”
           *[other] The list “{ $place }” ({ $account })
        }
    }
    [calendar] { $place ->
        [missing] { $account ->
            [missing] The calendar “Untitled”
           *[other] The calendar “Untitled” ({ $account })
        }
       *[other] { $account ->
            [missing] The calendar “{ $place }”
           *[other] The calendar “{ $place }” ({ $account })
        }
    }
    [contacts] { $place ->
        [missing] { $account ->
            [missing] The contacts in “Untitled”
           *[other] The contacts in “Untitled” ({ $account })
        }
       *[other] { $account ->
            [missing] The contacts in “{ $place }”
           *[other] The contacts in “{ $place }” ({ $account })
        }
    }
   *[folder] { $place ->
        [missing] { $account ->
            [missing] The folder “Untitled”
           *[other] The folder “Untitled” ({ $account })
        }
       *[other] { $account ->
            [missing] The folder “{ $place }”
           *[other] The folder “{ $place }” ({ $account })
        }
    }
 }
chats_it_may_read = Chats it may read
checked = What the check found
checks_run_again = These checks run again.
choose_people_in_abilities = To choose specific people instead, turn { $ability } on in Abilities.
# Sentence that protects somebody: it stands on the card that turns on reading in Apple Mail, if the Fonso may write emails already. “It” is the Fonso. The person picks the accounts on this same card, so each account they pick is also one from which the Fonso can write emails in their name. An account counts as picked as soon as one of its mailboxes is ticked.
chosen_mail_accounts_also_allow_writing = It can also write emails from the accounts you pick.
clear_it = Forget it
commands = Commands
contact_groups_it_may_read = Contact groups it may read
# Sentence that protects somebody: a contact is about to be deleted. The card names one place, but the contact disappears everywhere. An app can show this sentence above the text that names the place, so a translation says “on this card” and not “above”.
contact_leaves_every_group = This removes the contact from its account and from every group it is in, not only from the place on this card.
copy_a_login = Copy a login
copy_login_from = Copy my login from { $browser }
covers = Covers
covers_every_app = Covers every app, including taking over your mouse and keyboard.
covers_every_app_but_terminals = Covers every app except terminals, including taking over your mouse and keyboard.
create_draft_in_mail = Create draft emails in Mail
decline = Decline
different_apps_run_in_it = Different apps can run in this program. Your yes covers all of them.
domains_are = Sites with their subdomains: { $domains }
dont_allow = Don’t allow
dont_reply = Don’t send the reply
dont_send = Don’t send
email = Email
email_already_answered = This email was already answered.
email_looks_automatic = This looks like an automatic email. Maybe nobody reads the answer.
email_not_checked = Alfonso couldn’t check this email. It may be faked or already answered.
email_sender_not_proven = Alfonso can’t tell whether this email really comes from this address.
ends_early_after_a_restart = Ends early if Browser and Computer Use restarts.
# Label. One of the commands. Pictures › Alfonso is the folder Alfonso in the Pictures folder of macOS, which has a name of its own in each language.
export_photoshop_document = Export an open Photoshop document to Pictures › Alfonso
fix_the_fonso_browser = Fix the Fonso browser
from = Copied from
front_and_pointer_in_any_app = Bringing apps to the front, typing into them and moving your real pointer, in any app on the screen.
i_sign_in_myself = I’ll sign in myself
in_a_new_empty_window = { $system ->
    [windows] You sign in in a new, empty browser window. Your own browser is not touched. On Windows, the temporary sign-in folder isn’t excluded from backup programs other than Windows’ own, for the few minutes it exists.
   *[any] You sign in in a new, empty browser window. Your own browser is not touched.
 }
in_your_login_store = In the Credential Vault on this computer.
# Sentence that protects somebody: other people were invited to this event, and the calendar may tell them about the change. Nobody knows for certain whether it does.
invitees_may_be_notified = The invitees may be notified.
keep_it_locked = Keep it locked
keeps_profiles = { $count ->
    [1] Keeps 1 browser profile.
   *[other] Keeps { $count } browser profiles.
 }
last_browser_not_confirmed_closed = After a restart, CortexKit couldn’t confirm the last Fonso browser had closed.
launched_at = { $at }
let_fonso_use_ability = Let { $fonso } use { $ability }?
limit = What it affects
location = New location
mail_adds_it_below = Mail adds it below the reply.
# Sentence that protects somebody: it stands on the card that turns on writing in Apple Mail. “It” is the Fonso, both times. It can write emails from the accounts that the person lets it read, and from no others. They pick those on another card.
mail_drafts_uses_readable_accounts = It writes only from accounts that it may read.
mail_it_may_read = Mail it may read
mailboxes_it_may_read = Mailboxes it may read
# Sentence. An event can have its location as text and as a point on a geographical map. Take a word for the map that can’t be read as the card on which this stands.
map_place_removed = The event’s location is also a place on the map. This change removes that place and leaves only the text of the location, if there is any.
may_sign_you_out_elsewhere = Some sites allow one sign-in at a time; signing in here may sign you out of this site in your other browsers.
may_submit_forms = It may submit { WORDS($forms, -cerebellum-forms) }.
mouse_by_identifier = Using your mouse in the app { $app }
mouse_control_in_app = { $app ->
    [missing] Mouse control in an app without a readable name
   *[other] Mouse control in { $app }
 }
mouse_in_app_covers = { $app ->
    [missing] This covers the use of your mouse in an app without a readable name for the next { $time }. This app may come to the front during that time.
   *[other] This covers the use of your mouse in { $app } for the next { $time }. This app may come to the front during that time.
 }
named_access_covers = { $access ->
    [browse] Browse: Read pages and click ordinary links and buttons.
    [edit] Edit: Browse, type and change form fields.
   *[full] Full site access: Read, click, fill in forms and make lasting changes. This includes saving, sending, posting and submitting sign-in forms, payment forms and forms the browser can’t fully check.
 }
# Sentence. A Fonso wants to create a reminder with a time. The device won’t ring or show anything at that time.
no_alert_for_due_time = No alert is added for the due time.
no_cookie_is_read = The Fonso can then use this site as you. No Fonso or worker reads the cookies themselves.
not_audited = Not audited by CortexKit.
note = Note
# Label above the folders of Apple’s app Notes that the person can choose. “It” is the Fonso.
note_folders_it_may_read = Note folders it may read
# Sentence below a note that is about to be deleted, and “it” is that note. Notes is Apple’s app, and Recently Deleted is a folder in it. Both have the names that Apple gives them in each language.
notes_keeps_recently_deleted = Notes keeps the note in Recently Deleted for up to 30 days.
# Sentence. The Fonso asked for a change, but everything already is as it wants it.
nothing_would_be_different = { $item ->
    [reminder] Nothing in this reminder would be different.
    [event] Nothing in this event would be different.
   *[contact] Nothing in this contact would be different.
 }
noun_app = app
noun_calendar = calendar
noun_chat = chat
# One command for another app, as it stands in a sentence such as “Choose at least one command first”.
noun_command = command
noun_contact_group = contact group
noun_mail_command = command
noun_mailbox = mailbox
# One folder in Apple’s app Notes, as it stands in a sentence such as “Choose at least one note folder first”.
noun_note_folder = note folder
noun_reminder_list = reminder list
noun_site = site
number_of_profiles = { $count }
only_fonso_profiles = Only Fonso browser profiles are affected.
only_over_https = Only over HTTPS on the standard port (443).
opened_after_sign_in = Opened after sign-in
# On the card that asks whether a Fonso may read a store of the person, such as calendars or reminders. A yes there never allows changes.
organizer_turn_on_read_only = This gives the Fonso read access only. Making changes is a separate setting.
original_email = Original email
other_browsers = Other browsers
other_programs_can_change_it = Other programs can change this app’s files.
permission_catching_up = This permission is on hold while this computer checks for changes.
# Label. Above the commands that the person may allow a Fonso to send to Photoshop, only on macOS. Photoshop is the app of Adobe, here and in the five below.
photoshop_commands = Photoshop commands
photoshop_export_location = Saves an open Photoshop document as a picture in Pictures › Alfonso.
# The question that macOS itself shows the first time a command reaches Photoshop.
photoshop_permission_prompt = macOS asks once whether { -browser-and-computer-use } may control Photoshop.
privacy = Privacy
profiles_affected = Profiles affected
public_sites_ask_again = The Fonso needs separate approval for actions the browser recognizes as saving, sending, posting or submitting forms.
publisher = Publisher
publisher_and_version = { $publisher } · version { $version }
reading_and_acting_in_app = Reading and acting inside this app.
reminder_lists_it_may_read = Reminder lists it may read
reply = Send the reply
reply_to_this_email = Reply to this email?
save_a_login = Save a login
# Label. One of the commands. It gives only the names, not what’s in the documents.
see_photoshop_documents = See the names of documents open in Photoshop
send = Send
send_email = Send email
send_email_from_this_account = Send email from this account
send_email_from_to = Send email from { $from } to { $to }
send_email_from_to_anyone = Send email from { $from } to anyone
send_email_from_to_domain = Send email from { $from } to anyone at { $domain }
send_email_in_mail = Send emails with Mail
send_email_with_apple_mail = Send email with Apple Mail
shows_your_own_network = This page also shows content from your own network. If you allow it, the Fonso sees that, too.
sign_in_page = Sign-in page
signature_has_changed = This app’s digital signature has changed since you allowed it. It may not be the same app any more.
site = Site
site_can_save_by_itself = A site can save changes when the Fonso clicks or types. These limits apply to the Fonso’s actions, not to how the site responds.
site_with_subdomains_in_browser = { $browser ->
    [own] { $site } and its subdomains, in the Fonso’s own browser.
   *[yours] { $site } and its subdomains, in your Chrome.
 }
site_without_subdomains_in_browser = { $browser ->
    [own] { $site } without its subdomains, in the Fonso’s own browser.
   *[yours] { $site } without its subdomains, in your Chrome.
 }
sites_are = Sites without their subdomains: { $sites }
sites_it_may_open = Sites it may open
storage = Storage
subdomains_only_over_https = Entries that include subdomains: only over HTTPS on the standard port (443).
switches_accessibility_on = This also switches on your desktop’s accessibility support. Without it, Fonsos can’t see your apps.
terminal_runs_commands = In a terminal, { $fonso ->
    [missing] this Fonso
   *[other] { $fonso }
 } can run any command as you.
the_ability = { $ability }
the_fonso_browser_profile = the Fonso browser profile
the_fonso_browser_profiles = the Fonso browser profiles
these_sites = { $sites }
time_not_recorded = Time not recorded
to_stop = To stop
touch_mouse_or_keyboard = Move your mouse or press a key.
unknown = unknown
use_app_for_a_while = { $app ->
    [missing] Allow an app without a readable name for { $time }
   *[other] Allow { $app } for { $time }
 }
use_computer_for_a_while = Allow the whole computer for { $time }
use_them_here = Use them here
warning = Warning
website_permission = { $reach ->
    [exact] { $site }
   *[with_subdomains] { $site } and its subdomains
 }: { $access ->
    [browse] Browse
    [edit] Edit
    [full] Full site access
    [read_only] Read only
    [read] Read
    [read_and_click] Read and use ordinary links and buttons
    [read_and_type] Read, type and change form fields
   *[read_and_change] Read, fill in forms and make lasting changes
 }
what_access_covers = { $access ->
    [browse] Read pages and click ordinary links and buttons.
    [edit] Browse, type and change form fields.
   *[full] Read, click, fill in forms and make lasting changes. This includes saving, sending, posting and submitting sign-in forms, payment forms and forms the browser can’t fully check.
 }
whole_computer = Whole computer
whole_computer_with_mouse = The whole computer, including your mouse and keyboard
why = Why
writing_in_apple_mail = Writing in Apple Mail
your_chrome = Your Chrome
your_mouse_and_keyboard = your mouse and keyboard
your_own_chrome = Your own Chrome, signed in as you
your_own_network = Your own network

# --- The shorter texts of the approval cards of Browser and Computer Use. They all begin with “card_”. Older versions go on sending the phrases
# above, so both stay. A service compares each English text letter for letter with the one that it sent, so the English follows that service.
# Most sentences below are pieces of ONE running text under the title of a card, and a card joins them in a fixed order. Read them one after
# the other, as the pages in crates/card-words/tests/pages show them. “It” is always the Fonso. Its name stands in the title, and a name can
# be anyone’s, so a translation says “the Fonso” or a pronoun for that word, never one that follows from the name.
# The names of the three kinds of access (Browse, Edit, Full) aren’t on these cards. The titles say them as verbs: browse, type, do everything.

# The title of a card about websites, and the question that the person answers. The sites stand in it by name. “Browse” is reading pages and following links. “Type on” means entering text on the site, not editing the site and not tapping it. “Do everything” is the widest kind: everything that the person could do there, with sign-in and payment. It must not sound smaller. Long names come, so the verb may stand at the end only if it can’t be overlooked.
card_site_question = { $access ->
    [browse] { $fonso ->
        [missing] Let this Fonso browse { $sites }?
       *[other] Let { $fonso } browse { $sites }?
     }
    [edit] { $fonso ->
        [missing] Let this Fonso type on { $sites }?
       *[other] Let { $fonso } type on { $sites }?
     }
   *[full] { $fonso ->
        [missing] Let this Fonso do everything on { $sites }?
       *[other] Let { $fonso } do everything on { $sites }?
     }
 }

# The same title for two or more sites whose names are too many or too long for it. They stand in a row below (“Sites”, card_sites). “These” points to that row, so a translation must not read like any sites at all.
card_site_question_count = { $access ->
    [browse] { $fonso ->
        [missing] Let this Fonso browse these { $count } sites?
       *[other] Let { $fonso } browse these { $count } sites?
     }
    [edit] { $fonso ->
        [missing] Let this Fonso type on these { $count } sites?
       *[other] Let { $fonso } type on these { $count } sites?
     }
   *[full] { $fonso ->
        [missing] Let this Fonso do everything on these { $count } sites?
       *[other] Let { $fonso } do everything on these { $count } sites?
     }
 }

# The same title for one site whose address alone is too long for it. The address stands in the row below.
card_site_question_this = { $access ->
    [browse] { $fonso ->
        [missing] Let this Fonso browse this site?
       *[other] Let { $fonso } browse this site?
     }
    [edit] { $fonso ->
        [missing] Let this Fonso type on this site?
       *[other] Let { $fonso } type on this site?
     }
   *[full] { $fonso ->
        [missing] Let this Fonso do everything on this site?
       *[other] Let { $fonso } do everything on this site?
     }
 }

# The label of the row with all the sites of the card, when the title only counts them.
card_sites = Sites

# The first sentence of the running text on a card about websites: the Fonso works in a browser of its own, where the person isn’t signed in, and not in the person’s browser. A translation mustn’t let “own” be read as the person’s own browser. What it may do there follows.
card_site_own_browser = In its own browser.

# The first sentence of the running text instead of the one above, and the riskier one: the Fonso works in the person’s own Chrome, where the sites take it for the person because they are signed in there.
card_site_chrome = In your Chrome, signed in as you.

# Comes after the sentence about the browser and before what Edit includes, when the Fonso has the smaller access already: until now only browsing, and this card would widen it. “There” is the site in the title, not the browser.
card_site_browse_already = So far it can only browse there.

# What the smallest access, Browse, includes. Comes after the sentence about the browser. “Ordinary” leaves out links and buttons that the browser takes for more, such as one that sends a form.
card_site_browse = It can read pages and use ordinary links and buttons.

# The last sentence on a card for Browse. A warning: even this small access isn’t harmless everywhere, because a site may save something after a mere click. Nobody decides that but the site.
card_site_browse_can_save = A click can already save something on some sites.

# What the middle access, Edit, includes, and its condition. Both halves of the second sentence count: the Fonso asks again before it sends a form, but only where the browser notices that it is one. Without the second half it would promise too much.
card_site_edit = It can read, click and fill in fields. It asks again before it sends a form, as far as the browser can tell.

# The same, right after “So far it can only browse there”. There the sentence must not sound as if the Fonso could do all that already.
card_site_edit_if_allowed = If you allow it, it can read, click and fill in fields. It asks again before it sends a form, as far as the browser can tell.

# Comes between what Edit or Browse includes and the last warning, when a page also shows something from the person’s home or office network, which strangers can’t see. “That” is this content.
card_site_local_network = The page also shows content from your own network. { $fonso ->
    [missing] This Fonso
   *[other] { $fonso }
 } would see that, too.

# The last sentence on a card for Edit. A warning that goes with “asks again before it sends a form”: some sites save without any form, while somebody clicks or types.
card_site_edit_can_save = Clicks and typing can already save something on some sites.

# The widest access, Full, as one sentence after the one about the browser. Everything that the person can do there, without asking again. The four examples are the ones that hurt most: none may be left out, and the list must not read as if it were complete.
card_site_full = Everything you can do there, including signing in, paying, sending and posting.

# A button: yes to what the title asks, for the time named. The app writes the time, such as “30 minutes”.
card_allow_for_minutes = Allow for { $time }

# A button: a yes to what the title asks that lasts until the person takes it back. “On this computer only” limits it where the person has several computers.
card_allow_always = { $where ->
    [this_computer] Always allow, on this computer only
   *[unsaid] Always allow
 }

# The second line of the button “Always allow” on a card about websites. The yes reaches further than the title says: to every address below the one or the ones in it, such as shop.example.com below example.com.
card_site_subdomains = { $sites ->
    [one] Also on its subdomains.
   *[several] Also on their subdomains.
 }

# The same line when only some of the sites in the title have subdomains that count. The sites named here are those; for the others the yes stays with the site alone.
card_site_subdomains_some = Also on the subdomains of { $sites }.

# The same line when the yes goes up to the whole domain: the title asks for shop.example.com, and this button allows example.com itself and everything below it. The names here are those domains.
card_site_subdomains_of_domains = { $domains ->
    [one] Also on { $domains } and its subdomains.
   *[other] Also on { $domains } and their subdomains.
 }

# A button that allows far more than the title asks: every website that anybody can open, not only the one in the title, for the time named.
card_allow_public_for_minutes = Allow on all public websites for { $time }

# The same button without an end: every public website, until the person takes it back.
card_allow_public_always = { $where ->
    [this_computer] Always allow on all public websites, on this computer only
   *[unsaid] Always allow on all public websites
 }

# The second line of the two buttons for all public websites, when the title asks for everything on one site. “There” is all those websites. The yes is smaller than the title there: it allows typing and not sending.
card_site_public_type_not_send = There it can type, but not send.

# Below the two buttons for all public websites. “It” is the Fonso. These three stay out of the permission.
card_site_public_chat_exception = In Slack, Discord and Telegram, it still asks you before it types.

# On a card for Slack, Discord or Telegram, as an app or as a website in the person’s Chrome. “It” is the Fonso that asks, “there” is that app or website. Whoever
# reads the message there takes it for the person’s own, and other Fonsos do, too. That’s the danger, so it’s said in full.
card_chat_write_as_you = It can write to anybody there in your name, also to your other Fonsos.

# The title of a card about a program on the person’s computer, and the question that they answer. An app without a readable name has to read as that, not as an app of this name.
card_app_question = { $app ->
    [missing] { $fonso ->
        [missing] Let this Fonso use an app without a readable name?
       *[other] Let { $fonso } use an app without a readable name?
     }
   *[other] { $fonso ->
        [missing] Let this Fonso use { $app }?
       *[other] Let { $fonso } use { $app }?
     }
 }

# Comes first in the running text of a card about an app that the person had allowed before. A warning: another program may stand behind the same name. What “it” may do follows, and there “it” is the Fonso, not the app.
card_app_signature_changed = This app’s signature has changed since you allowed it. It may not be the same app any more.

# What a yes to an app includes: the Fonso sees what the app shows and works in it, as a person would. Comes first, or after the warning above.
card_app_access = It can read this app and act in it.

# The same, right after the warning that the app may be another one by now. There “it” would be the app, so this sentence names the Fonso.
card_app_access_named = { $fonso ->
    [missing] This Fonso
   *[other] { $fonso }
 } can read this app and act in it.

# The strongest sentence on these cards. Comes after what an app includes, if the app is a terminal, and also in the second line of the button for the whole computer. “As you” means with all rights of the person’s account on this computer.
card_terminal_access = In a terminal it can run any command as you.

# The last sentence about an app whose files aren’t protected. It gives the reason and the limit: the yes ends as soon as the app closes, because afterwards something else may start under its name. “This” is the yes, not the app.
card_app_files_can_change = Other programs can change this app’s files, so this ends when it closes.

# Comes after what an app includes, if the app is one in which others run, such as Python or Java. A warning: the yes reaches further than the name in the title says. Where the app has no readable name, the title has just said so, and a translation may say “this app”.
card_shared_runtime = { $app ->
    [missing] Different apps can run in an app without a readable name. Your yes covers all of them.
   *[other] Different apps can run in { $app }. Your yes covers all of them.
 }

# A button: yes, for this one use and no more.
card_allow_once = Allow once

# A button: yes, as long as the app in the title runs. “It” is the app, not the Fonso and not the card.
card_allow_until_closed = Allow until it closes

# The title of a card about the person’s own mouse and keyboard. The Fonso would work on the screen in place of the person.
card_mouse_keyboard_question = { $fonso ->
    [missing] Let this Fonso use your mouse and keyboard?
   *[other] Let { $fonso } use your mouse and keyboard?
 }

# What a yes to that title includes. “Any app”, with no exception: also one that the person never allowed by itself.
card_mouse_keyboard_access = It can bring any app to the front, type, and move your pointer.

# The title of the smaller card: only the mouse, only in this app, and only for the time named. All three limits have to stay.
card_mouse_app_question = { $app ->
    [missing] { $fonso ->
        [missing] Let this Fonso use your mouse in an app without a readable name for { $time }?
       *[other] Let { $fonso } use your mouse in an app without a readable name for { $time }?
     }
   *[other] { $fonso ->
        [missing] Let this Fonso use your mouse in { $app } for { $time }?
       *[other] Let { $fonso } use your mouse in { $app } for { $time }?
     }
 }

# Comes first below that title. A side effect that would surprise the person: the window of this app may move in front of what they are doing.
card_mouse_app_front = { $app ->
    [missing] This app may come to the front.
   *[other] { $app } may come to the front.
 }

# The last sentence of both cards about the mouse, and the way out. “It” is the Fonso, not the app that was named just before.
card_mouse_stop = Move the mouse or press a key to stop it.

# A button that allows far more than the title asks: every app on this computer, for the time named.
card_computer_for_minutes = Allow the whole computer for { $time }

# The second line of the button above. With these apps the Fonso also gets the person’s own mouse and keyboard. The sentence about the terminal can follow it, so this one may not say “except”.
card_computer_for_minutes_detail = Every app, with your mouse and keyboard.

# The button for the whole computer without an end. It leaves out terminals, and “except terminals” has to be on the button itself.
card_computer_always = Always allow the whole computer, except terminals

# The second line of the button above. “Other” is every app that isn’t a terminal, which the button has just left out.
card_computer_always_detail = Every other app, with your mouse and keyboard.

# From the version after 0.6.0 on, in the place of `card_computer_always`. The exceptions stand in the line below.
card_computer_always_with_exceptions = Always allow the whole computer, with exceptions

# The line below the button above. “It” is the Fonso that asks. It asks the person each time before it uses a terminal, Slack, Discord or Telegram.
card_computer_always_exceptions_detail = Every app, with your mouse and keyboard. It still asks you for terminals, Slack, Discord and Telegram.

# The title of a card: the person signs in once, and the sign-in is kept in the Credential Vault for Fonsos to use. Not a password that is saved.
card_login_capture_question = Save your { $site } login in the Credential Vault?

# The first sentence below that title. Stress “yourself”: no Fonso does it, and the person’s usual browser window isn’t used.
card_login_new_window = You sign in yourself, in a new browser window.

# The next sentence. A side effect of some sites, not something that CortexKit does, and not of all sites.
card_login_may_sign_out = Some sites then sign you out in your other browsers.

# The last sentence, only on Windows. The folder in which the sign-in happens exists for a few minutes, and a backup program of another company could copy it in that time, with the sign-in inside. Windows’ own backup leaves it out.
card_login_windows_backup = On Windows, the temporary sign-in folder isn’t excluded from backup programs other than Windows’ own, for the few minutes it exists.

# The title of a card: a sign-in that the person has in their own browser is copied, so that the site also takes the Fonso browser for them.
card_login_copy_question = Copy your { $site } login into the Fonso browser?

# The text below that title. First what the yes opens: the site takes the Fonso for the person. Then the limit: the cookies, which hold the sign-in, stay hidden from it.
card_login_copy_access = { $fonso ->
    [missing] This Fonso
   *[other] { $fonso }
 } can then use this site as you. It can’t read the cookies themselves.

# The title of a card that asks whether CortexKit may treat the last browser as closed. Only the record of it is forgotten, no sites, logins or history.
card_browser_forget_question = Forget the last Fonso browser, so that a new one can open?

# The text below that title: why CortexKit asks, and what still protects the person after a yes. The first “it” is CortexKit, the last one is the browser.
card_browser_forget_recheck = After a restart, CortexKit couldn’t confirm that the last one had closed. It checks once more before it forgets it.

# The label of the row with the time at which that last browser was started, above what the check found.
card_browser_started = Started

# The title of a card after the folder with the browser profiles of the Fonsos was moved. The new place stands in a row below.
card_browser_profiles_question = Use the Fonso browser profiles at their new location?

# The text below that title. It reassures: no profile is lost. The profiles are those of the Fonso browser, as the title says, never the person’s own.
card_browser_profiles_kept = { $count ->
    [1] Keeps 1 browser profile.
   *[other] Keeps { $count } browser profiles.
 }
