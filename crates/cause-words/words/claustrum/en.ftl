# The person has signed in anew. The old sign-in is still there.
account_changed = The new sign-in is for a different account, organization, workspace or person.
    .help = Check which sign-in you want to keep. Nothing was replaced.
account_deletion_requested = Someone asked to delete your account.
    .help = If that wasn’t you, cancel the request now.
account_device_requested = A new device wants to join your account.
    .help = If you don’t recognize it, stop the request.
account_link_requested = Someone asked to link another account to yours.
    .help = If that wasn’t you, stop the request.
# The vault wanted to ask “Verify it’s you” on its own computer. The account is the person’s user account there, not the one of CortexKit.
account_password_missing = { $computer ->
        [here] Your account on this computer has no password, so the vault can’t check that it’s you.
        [unnamed] Your account on that computer has no password, so the vault can’t check that it’s you.
       *[other] Your account on { $computer } has no password, so the vault can’t check that it’s you.
    }
    .help = Give the account a password, then try again.
account_removal_requested = Someone asked to remove a device from your account.
    .help = If that wasn’t you, stop the request.
# The person was asked to confirm a change and said no.
approval_declined = You declined the confirmation.
approval_unavailable = The vault couldn’t get confirmation.
    .help = Check whether the change went through before trying again.
bus_unreachable = Your computers can’t share updates right now.
    .help = Changes may take longer to reach your other computers.
claude_ended = A Claude sign-in has ended.
    .help = Sign in again to keep using it.
claude_ending = A Claude sign-in ends soon.
    .help = Sign in again to keep using it.
# Permissions that a person gave for all their computers are exchanged through Connected Devices, and the one on this computer is too old for it.
connected_devices_update_needed = { $computer ->
        [here] Permissions that count on all your computers are paused, because { -connected-devices } on this computer is too old.
        [unnamed] Permissions that count on all your computers are paused, because { -connected-devices } on that computer is too old.
       *[other] Permissions that count on all your computers are paused, because { -connected-devices } on { $computer } is too old.
    }
    .help = { $computer ->
        [here] Update CortexKit on this computer.
        [unnamed] Update CortexKit on that computer.
       *[other] Update CortexKit on { $computer }.
    }
# A recovery key opens the vault when its own key is lost.
earlier_recovery_key = An earlier recovery key is in use again.
    .help = Check which recovery key opens this vault. A newer one may no longer work.
empty_vault_key_missing = This vault’s key is missing.
    .help = You haven’t saved anything in this vault. Start again with a new vault.
    .command = ck auth bootstrap --replace-empty
grant_revocations_pending = The { -credential-vault } is checking permissions that were revoked while it was off.
    .help = Some permissions already given have to wait. If this continues, let CortexKit check itself.
    .command = ck doctor
key_file_missing = The vault’s key file is missing or doesn’t open this vault.
    .help = Put the original key file back.
key_file_recoverable = The vault’s key file is missing or doesn’t open this vault.
    .help = Put the original key file back or use your recovery key.
key_missing_recoverable = { $computer ->
        [here] This computer can’t find a key that opens the vault.
        [unnamed] A computer can’t find a key that opens the vault.
       *[other] { $computer } can’t find a key that opens the vault.
    }
    .help = Open the vault with your recovery key.
    .command = ck auth recover
key_missing_without_recovery = { $computer ->
        [here] This computer can’t open the vault, and there’s no recovery key.
        [unnamed] A computer can’t open the vault, and there’s no recovery key.
       *[other] { $computer } can’t open the vault, and there’s no recovery key.
    }
    .help = Without the original key, the saved items can’t be opened.
# The vault keeps a small record from which it knows its own key if its folder is ever lost. The record is missing or no longer fits this computer. The vault may work all the same. Restarting the computer also restarts the CortexKit service, which helps if the computer’s own id couldn’t be read.
key_name_not_current = The record that helps the vault find its own key again isn’t up to date.
    .help = Restart the { -credential-vault }. If this continues, restart the computer.
# The same record can’t be read or checked. The check of CortexKit names the step for each reason. Without the record the vault may later look for its key under an old name, so it must not be deleted.
key_name_unreadable = The vault can’t check the record that helps it find its own key again.
    .help = Don’t delete the record. Let CortexKit check itself to see what to do.
    .command = ck doctor
# The record that says where the vault’s key is kept doesn’t fit this computer, for example after a folder was copied. What helps depends on whether anything was ever saved in this vault, and the command shows it.
key_source_not_this_computer = { $computer ->
        [here] The record of where the vault’s key is kept doesn’t belong to this computer.
        [unnamed] The record of where the vault’s key is kept doesn’t belong to that computer.
       *[other] The record of where the vault’s key is kept doesn’t belong to { $computer }.
    }
    .help = Don’t delete the record. Look at the state of the vault’s key to see the next step.
    .command = ck auth key status
key_source_unreadable = The vault can’t read the record of where its key is kept.
    .help = Send a diagnostic report so the record can be repaired.
# Where the system itself keeps passwords, such as the keychain of macOS.
key_store_unavailable = { $computer ->
        [here] This computer’s password store is locked or isn’t responding.
        [unnamed] A computer’s password store is locked or isn’t responding.
       *[other] The password store of { $computer } is locked or isn’t responding.
    }
    .help = Unlock the password store so that the vault can read its key.

# A line on the list after a restore. Without a recovery key at the time of the backup, the copy of the vault has no key that opens it, so what was
# in it is lost. Say plainly that the rest isn’t.
restore_no_recovery_key = The vault in this backup never had a recovery key, so nobody can open its copy. Your other data can still come back.
    .help = Sign in again on this computer, and save your keys and passwords again.
# The vault is being brought back from a backup, here, in recovery_key_wrong and in each restore_…. Those with a $count stay on a list until the
# person has done something about them or puts them away.
needs_recovery_key = The vault needs the recovery key for this backup.
    .help = Enter the recovery key that you had when the backup was made.
needs_sign_in = A saved key or sign-in needs your attention.
    .help = Check which key to replace or which account to sign in to again.
password_needed = The vault needs its password.
    .help = Enter the password for the vault, not the password for a recovery file.
recovery_busy = The vault is busy with another recovery.
    .help = Wait for it to finish.
recovery_change_unfinished = A recovery key change didn’t finish.
    .help = Check the recovery key before relying on it.
recovery_file_invalid = The vault can’t read this recovery file.
    .help = Choose the original recovery file.
# The recovery words are the recovery key as 24 words.
recovery_input_invalid = The vault couldn’t open the recovery data.
    .help = Check your recovery words, file password or passkey. The file may also have changed.
recovery_key_absent = This vault doesn’t have a recovery key.
    .help = Create one before you need to restore the vault.
    .command = ck auth recovery-key create
# While somebody was creating, saving, importing or requesting a recovery key, the vault got another one. Never suggest creating a new key: one is kept, and the command shows which.
recovery_key_changed = { $computer ->
        [here] The recovery key on this computer changed while the request was open.
        [unnamed] The recovery key on that computer changed while the request was open.
       *[other] The recovery key on { $computer } changed while the request was open.
    }
    .help = Look at the vault’s status to see which recovery key is kept now.
    .command = ck auth status
# Two different recovery keys are kept in the vaults of the same person. Nothing is broken. The one that gets replaced can be the only key to older backups.
recovery_key_differs_from_fleet = { $computer ->
        [here] The recovery key on this computer differs from the one on your other computers.
        [unnamed] The recovery key on one of your computers differs from the one on the others.
       *[other] The recovery key on { $computer } differs from the one on your other computers.
    }
    .help = Use the same recovery key on all of them. Your backups in the cloud may still need the one that you replace.
# During a restore. The person has entered the recovery key of the account, and that was right, but the vault’s part of the backup needs an earlier
# one as well. So it must not sound as if the key or its words were wrong: that is recovery_key_wrong. In needs_recovery_key none has been entered
# yet, and earlier_recovery_key isn’t about a restore. What the person can do is try the 24 words of an earlier key. The Key ID is a public code
# of 32 letters and digits. It stands below the words where they were written down, and nobody can read it off the words themselves, so it’s only a
# help for those who have it. Without the id, the vault doesn’t know which earlier key it is.
recovery_key_earlier = The sign-ins and keys in this backup open only with an earlier recovery key.
    .help = { $needs_key_id ->
        [missing] Also enter the recovery words of an earlier recovery key. A wrong key changes nothing, and you can enter another.
       *[other] Also enter the recovery words of an earlier recovery key. If you wrote down Key IDs, look for { $needs_key_id }. A wrong key changes nothing, and you can enter another.
    }
recovery_key_elsewhere = Another computer has a recovery key this vault doesn’t use yet.
    .help = { $computer ->
        [here] Use the same recovery key here.
        [unnamed] Use the same recovery key for this vault.
       *[other] Use the same recovery key on { $computer }.
    }
# Another recovery key was to be created or brought in, and nobody had asked to replace the one that is there. The old one can be the only key to older backups, so the sentence must not push anybody to replace it.
recovery_key_exists = { $computer ->
        [here] This computer already has a different recovery key.
        [unnamed] That computer already has a different recovery key.
       *[other] { $computer } already has a different recovery key.
    }
    .help = Replace it only if you really want to. Your backups in the cloud may still need it.
recovery_key_unreadable = The vault can’t read its saved recovery key.
    .help = Check the recovery key before relying on it.
recovery_key_wrong = This recovery key doesn’t open the backup.
    .help = Enter the one that you had when this backup was made. It may be older than the one you use now.
# The entry names a recovery key but doesn’t match it. Nothing changes on the affected computer. This needs checking if it persists, but unlike
# recovery_lock_wrong_entry it is not a warning that somebody may control a computer. There is no command to offer.
recovery_lock_mismatch = { $computer ->
        [here] The entry in your cloud backup doesn’t match the recovery key that it names, so this computer can’t use it. Nothing changes on this computer.
        [unnamed] The entry in your cloud backup doesn’t match the recovery key that it names, so that computer can’t use it. Nothing changes on that computer.
       *[other] The entry in your cloud backup doesn’t match the recovery key that it names, so { $computer } can’t use it. Nothing changes on that computer.
    }
    .help = If this stays, check the computers in your backup for one that you don’t know.
# The account’s recovery key doesn’t open the saved sign-ins and keys for this computer in the cloud backup yet. The person can ask the vault to
# accept the key only if it’s theirs. Older vaults also use this reason when the key doesn’t match its entry; then the command changes nothing.
# Don’t promise that the key will be accepted or make this sound like a warning about someone taking control of a computer.
recovery_lock_needs_person = { $computer ->
        [here] Your account’s recovery key doesn’t open the sign-ins and keys of this computer in the cloud backup yet.
        [unnamed] Your account’s recovery key doesn’t open the sign-ins and keys of that computer in the cloud backup yet.
       *[other] Your account’s recovery key doesn’t open the sign-ins and keys of { $computer } in the cloud backup yet.
    }
    .help = If this recovery key is yours, ask the vault to accept it and verify it’s you. You don’t need your recovery words for that.
    .command = ck auth recovery-key cover
# A warning. The entry in the cloud backup names the person’s recovery key, but the vault has found that it doesn’t belong to that key. So somebody
# may have put it there from one of the person’s computers. Plain and serious: don’t make it sound harmless or like a mistake of the person, and don’t
# make it sound certain that somebody is in. The backup warns with the same words, so keep the main warning and help in sync with it.
# Only [open] means the vault knows the person’s 24 words still open the affected computer’s backup. Put that fact after the warning. When the
# value is absent, whether the words open the backup is unknown; say nothing about them.
recovery_lock_wrong_entry = { $own_words ->
        [open] The entry for your recovery key in the cloud backup isn’t yours. Somebody may control one of your computers. { $computer ->
                [here] Your 24 words still open this computer’s backup.
                [unnamed] Your 24 words still open that computer’s backup.
               *[other] Your 24 words still open the backup of { $computer }.
            }
        [missing] The entry for your recovery key in the cloud backup isn’t yours. Somebody may control one of your computers.
       *[other] The entry for your recovery key in the cloud backup isn’t yours. Somebody may control one of your computers.
    }
    .help = Check the computers in your backup, and remove any that you don’t know.
recovery_write_failed = The vault couldn’t finish checking or saving its recovery data.
    .help = Check disk space and folder permissions, then restart the { -credential-vault }.
# The vault renews a sign-in by itself, without the person.
renewal_delayed = A sign-in is taking too long to renew.
    .help = Restart the { -credential-vault } to check whether you need to sign in again.
renewal_failing = The vault has been unable to renew a sign-in for more than a day.
    .help = If the sign-in stops working, sign in again.
renewal_interrupted = The { -credential-vault } stopped during a sign-in renewal.
    .help = Sign in again. The service may already have replaced the old sign-in.
# The keys open the texts of older chats. The vault already has another key under the same name and keeps that one. $count is keys, not chats.
restore_chat_key_conflict = { $count ->
        [one] Some older chats may not open, because one of their keys couldn’t be taken over from the backup.
       *[other] Some older chats may not open, because { $count } of their keys couldn’t be taken over from the backup.
    }
    .help = Keep the backup. What’s missing may be nowhere else.
# A line on the list after a restore. The person went on without the earlier recovery key, so the sign-ins and keys are missing now and the other
# data could come back. They aren’t lost: another restore of the same backup can still bring them. Don’t make it sound final, as in
# restore_no_recovery_key, and don’t blame the person.
restore_earlier_recovery_key = The sign-ins and keys in this backup weren’t restored, because they open only with an earlier recovery key.
    .help = { $needs_key_id ->
        [missing] Restore this backup again, and also enter the recovery words of an earlier recovery key.
       *[other] Restore this backup again, and also enter the recovery words of an earlier recovery key. If you wrote down Key IDs, look for { $needs_key_id }.
    }
restore_not_accepted = { $count ->
        [one] The vault couldn’t take over one saved item from the backup.
       *[other] The vault couldn’t take over { $count } saved items from the backup.
    }
    .help = Keep the backup. If a service no longer works, check its settings, or ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
restore_sign_in_again = { $count ->
        [one] One sign-in from the backup couldn’t be taken over safely, because it may have ended or changed since then.
       *[other] { $count } sign-ins from the backup couldn’t be taken over safely, because they may have ended or changed since then.
    }
    .help = See which services are missing from your sign-ins and keys, and sign in to them again.
restore_unreadable = { $count ->
        [one] The vault couldn’t read one saved item in the backup. It left it out and went on with the others.
       *[other] The vault couldn’t read { $count } saved items in the backup. It left them out and went on with the others.
    }
    .help = Keep the backup. If something that you need is missing, ask for help at cortexkit.io/support.
    .link = https://cortexkit.io/support
saved_account_unknown = The vault can’t tell which account the saved sign-in belongs to.
    .help = Check before you replace it. Nothing was replaced.
saved_item_unreadable = The vault can’t read a saved item.
    .help = Check which item needs to be replaced.
secret_key_placeholder = This looks like example text rather than a key.
    .help = Paste the key from the service.
secret_key_too_short = This key is too short.
    .help = Paste the complete key from the service.
secret_key_unsendable = The key contains a character that can’t be sent to the service.
    .help = Copy the key again and check for extra characters.
shared_login_update_needed = { $computer ->
        [here] Some shared sign-ins are missing or out of date here.
        [unnamed] Some shared sign-ins are missing or out of date on a computer.
       *[other] Some shared sign-ins are missing or out of date on { $computer }.
    }
    .help = { $computer ->
        [here] Update CortexKit on this computer.
        [unnamed] Update CortexKit on that computer.
       *[other] Update CortexKit on { $computer }.
    }
store_damaged = The vault’s data is damaged.
    .help = Send a diagnostic report before changing anything. A recovery key can’t repair damaged data.
store_newer = A newer version of the { -credential-vault } saved this data.
    .help = Update CortexKit to open it.
store_not_private = { $computer ->
        [here] Other accounts on this computer can access some vault files.
        [unnamed] Other accounts on that computer can access some vault files.
       *[other] Other accounts on { $computer } can access some vault files.
    }
    .help = Make sure that only your own user account can open the vault’s folder and its files.
store_unreadable = The vault can’t read its data.
    .help = Check that the disk isn’t full, then restart the { -credential-vault }.
sync_failed = Saved keys aren’t syncing with another computer.
    .help = Look at the state of the sync to see why.
    .command = ck auth sync status
sync_item_unreadable = { $computer ->
        [here] A saved key can’t be opened here, so this computer isn’t sending changes.
        [unnamed] A saved key can’t be opened on a computer, so no changes are sent from there.
       *[other] A saved key can’t be opened on { $computer }, so no changes are sent from there.
    }
    .help = Look at the state of the sync to check the problem.
    .command = ck auth sync status
sync_key_unverified = The vault can’t verify the key used to sync with another computer.
    .help = Update CortexKit on both computers.
sync_too_many_keys = { $computer ->
        [here] This computer has too many saved keys to sync.
        [unnamed] A computer has too many saved keys to sync.
       *[other] { $computer } has too many saved keys to sync.
    }
    .help = Check which keys you no longer need.
sync_update_needed = This vault can’t read a change made on another computer.
    .help = { $computer ->
        [here] Update CortexKit here.
        [unnamed] Update CortexKit on that computer.
       *[other] Update CortexKit on { $computer }.
    }
# In each transfer_… cause, a computer asked another one of the same person for its recovery key. “The other computer” is the one that has the key. None of them says that the key was sent, and none that it is lost.
transfer_approval_invalid = The vault on the other computer couldn’t verify the approval.
    .help = Check that the device you approve with is still connected there. Then try again.
# The other computer couldn’t find out whether there is an app on which somebody can answer. So nobody has said no.
transfer_approvals_unavailable = The vault on the other computer couldn’t check whether it can ask for approval there.
    .help = Check Alfonso on that computer, then try again.
# What the two computers know of each other no longer fitted together during the request, for example after they were paired anew.
transfer_binding_changed = The connection to the other computer could no longer be verified.
    .help = Look at the other computer in { -connected-devices } before you try again.
# The other computer has as many open requests as it takes at once.
transfer_capacity = The vault on the other computer can’t take another request at the moment.
    .help = Try again when its open requests are finished.
# Nobody knows which of the two clocks is wrong, or whether it is the clock at all.
transfer_clock = The clocks of the two computers may not show the same time.
    .help = Check the date and time on both computers, then try again.
# The account no longer has the computer that asked. That is more than a lost connection: it has to sign in again.
transfer_computer_removed = { $computer ->
        [here] This computer was removed from your account.
        [unnamed] That computer was removed from your account.
       *[other] { $computer } was removed from your account.
    }
    .help = Sign it in to the account again and then try again.
# Nobody answered in time. That isn’t a no, and it says nothing about the key itself.
transfer_expired = The time to approve the request ran out.
    .help = Ask again if you still need the recovery key.
# The other computer can’t give exactly the key that was asked for. It may have another one by now. Nobody knows whether the key itself is gone, so the sentence doesn’t say so.
transfer_key_unavailable = The other computer can’t share the recovery key that was asked for.
    .help = Check the recovery key on that computer before you try again.
# The question to the person would have contained the name, but it can’t be used for that.
transfer_name_unusable = The vault couldn’t use the computer names that the other computer sent.
    .help = Check the names in { -connected-devices }, then try again.
# No app is there that can show the question on the other computer, or the one that is there is too old for it.
transfer_no_reader = Nobody can approve this on the other computer at the moment.
    .help = Open Alfonso there and sign in if it asks you to, or use a phone that is paired with that computer. Alfonso may need an update.
# The other vault no longer knows the request, because it started anew in between.
transfer_process_changed = The vault on the other computer restarted during the request.
    .help = Try again when it’s running.
# The computer that asks has asked before, and that question is still open on the other computer. It closes with an answer or when its time is over.
transfer_receiver_busy = { $computer ->
        [here] The other computer already has an open request from this computer.
        [unnamed] The other computer already has an open request from the same computer.
       *[other] The other computer already has an open request from { $computer }.
    }
    .help = Try again when that request is closed, or decline it there.
# The answer didn’t fit the question, or its signature wasn’t right. That’s no proof of an attack, and none that a version is too old.
transfer_reply_invalid = The vault couldn’t verify the answer from the other computer.
    .help = Check that Alfonso is up to date on both computers, then try again.
# Both computers have a request with the same number, but not with the same content. Look first: a request may still be going on.
transfer_request_conflict = The vault on the other computer has different details for this request.
    .help = Look at the vault’s status before you try again.
    .command = ck auth status
# The other computer has no such request, or no longer. Whether it was answered before isn’t known.
transfer_request_unknown = The vault on the other computer couldn’t find the request.
    .help = Look at the vault’s status before you try again.
    .command = ck auth status
# The request began on one connection to the other computer, and now there is another one. A restart of that computer is enough for this, so the sentence must not sound as if something were wrong with it.
transfer_sender_changed = The connection to the other computer changed during the request, for example because that computer restarted.
    .help = Try again when that computer is connected. If this happens again, look at it in { -connected-devices }.
# No answer came in time. The computer may be off or without a network, or its vault may still be closed.
transfer_sender_unavailable = The vault on the other computer didn’t answer.
    .help = Make sure that computer is online and its vault is open. Then try again.
# The other vault doesn’t know the version of the request.
transfer_version = The { -credential-vault } on the other computer doesn’t support this request.
    .help = Update it on that computer.
vault_folder_moved = The vault’s key only works at the folder’s original location.
    .help = Put the folder back at its original path. A shortcut won’t work.
vault_folder_moved_recoverable = The vault’s key only works at the folder’s original location.
    .help = Put the folder back at its original path or use your recovery key.
# “Roaming” and “Local” are names of folders in Windows. They stay as they are.
vault_in_roaming_folder = The vault is still in the Windows Roaming folder.
    .help = Move it to the Local folder before starting the { -credential-vault }.
vault_locked = The vault is locked.
    .help = { $computer ->
        [here] Check the vault’s status on this computer.
        [unnamed] Check the vault’s status on that computer.
       *[other] Check the vault’s status on { $computer }.
    }
vault_stalled = The { -credential-vault } stopped checking its own status.
    .help = Restart the { -credential-vault }.
# The other vault doesn’t know what it was asked for: to give its recovery key, but also to hand over a sign-in or to use a saved secret. So the sentence names none of them.
vault_update_needed = The { -credential-vault } on the other computer doesn’t support this request.
    .help = Update it on that computer.
writer_changed = Another program took over the vault’s data. This vault is no longer saving changes.
    .help = Restart the { -credential-vault }.
