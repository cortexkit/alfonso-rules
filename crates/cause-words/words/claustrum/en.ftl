# The person has signed in anew. The old sign-in is still there.
account_changed = The new sign-in is for a different account, organization, workspace or person.
    .help = Check which sign-in you want to keep. Nothing was replaced.
account_deletion_requested = Someone asked to delete your account.
    .help = If that wasn’t you, cancel the request now.
account_device_requested = A new device wants to join your account.
    .help = If you don’t recognize it, stop the request.
account_link_requested = Someone asked to link another account to yours.
    .help = If that wasn’t you, stop the request.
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
key_source_unreadable = The vault can’t read the record of where its key is kept.
    .help = Send a diagnostic report so the record can be repaired.
# Where the system itself keeps passwords, such as the keychain of macOS.
key_store_unavailable = { $computer ->
        [here] This computer’s password store is locked or isn’t responding.
        [unnamed] A computer’s password store is locked or isn’t responding.
       *[other] The password store of { $computer } is locked or isn’t responding.
    }
    .help = Unlock the password store so that the vault can read its key.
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
recovery_key_elsewhere = Another computer has a recovery key this vault doesn’t use yet.
    .help = { $computer ->
        [here] Use the same recovery key here.
        [unnamed] Use the same recovery key for this vault.
       *[other] Use the same recovery key on { $computer }.
    }
recovery_key_unreadable = The vault can’t read its saved recovery key.
    .help = Check the recovery key before relying on it.
recovery_key_wrong = This recovery key doesn’t open the backup.
    .help = Enter the one that you had when this backup was made. It may be older than the one you use now.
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
        [unnamed] Update CortexKit on the computer with this vault.
       *[other] Update CortexKit on { $computer }.
    }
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
writer_changed = Another program took over the vault’s data. This vault is no longer saving changes.
    .help = Restart the { -credential-vault }.
