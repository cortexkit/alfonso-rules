# The computer was moved to another account of the person, or taken out of the old one. It backs up only into the account it is in. Nothing is lost.
account_changed = { $computer ->
        [here] This computer isn’t in the account of its backups any more, so it stopped backing up. The backups made before stay in that account.
        [unnamed] That computer isn’t in the account of its backups any more, so it stopped backing up. The backups made before stay in that account.
       *[other] { $computer } isn’t in the account of its backups any more, so it stopped backing up. The backups made before stay in that account.
    }
    .short = Backup stopped: left its account
    .help = Turn on backup in the account it’s in now. If it’s in none, add it to one first.

# The account and cloud copies really were deleted. It is the backup-making computer that stopped; nothing here says its original files were
# deleted.
account_gone = { $computer ->
        [here] The backup account and its cloud copies were deleted. This computer has stopped making backups.
        [unnamed] The backup account and its cloud copies were deleted. That computer has stopped making backups.
       *[other] The backup account and its cloud copies were deleted. { $computer } has stopped making backups.
    }
    .short = Backup account and cloud copies deleted
    .help = Keep your original files. Set up backup again to protect new changes.

# The computer was in no account or another one for a while and is back in the account of its backups. Usually an approval is still missing there.
account_not_confirmed = { $computer ->
        [here] This computer is back in its account, but the account doesn’t let it back up yet.
        [unnamed] That computer is back in its account, but the account doesn’t let it back up yet.
       *[other] { $computer } is back in its account, but the account doesn’t let it back up yet.
    }
    .short = Not allowed to back up yet
    .help = If it waits for approval, approve it on another computer or phone of the account.

# A computer was removed from the account. Several computers in the backup match it, so the backup can’t tell which one is meant. “The right one” is the
# computer that the person removed.
account_removal_unclear = More than one computer in this backup matches a computer that was removed from your account.
    .help = Check your computers and remove the right one from the backup.

# Cleanup after an interrupted archive task has not finished and will be tried again; the person must not move or delete archive files.
archive_cleanup_pending = The computer hasn’t finished cleaning up after an archive task was interrupted.
    .short = Archive cleanup isn’t finished
    .help = It will try again. Keep the archive files in place.

# Another task is using the archive. This is a wait, not an unreadable or lost file.
archive_in_use = The archive is in use.
    .help = Wait for the other task to finish.

# The requested archive is not available at the expected location. Do not say it was deleted.
archive_not_found = The archive isn’t available.
    .help = Check that the archive file is still on the computer.

# The requested way of protecting an archive is not available. Do not say the archive is corrupt or that protection was removed.
archive_protection_unavailable = The requested protection for this archive isn’t available.

# A previous password confirmation cannot be used for this archive now. It does not mean the password was wrong.
archive_ticket_unknown = The password for this archive needs to be confirmed again.
    .help = Enter the password again.

# The archive did not open. It could be the account or password; do not conclude the file is damaged or tell anyone to discard it.
archive_unreadable = The archive couldn’t be opened.
    .help = Keep the file. Check that you’re using the right account or password.

# Automatic cleanup stopped as a safety measure. Space in the cloud might run out, but that is not a reason to delete files without checking.
backup_cleanup_halted = Automatic cleanup stopped to protect backup data. Cloud storage may fill up.
    .short = Automatic backup cleanup stopped
    .help = Check the available storage and contact support before deleting anything.

# One rule about leaving data out could not be applied. Do not say whether the affected files made it into the backup.
backup_exclusion_refused = The computer couldn’t apply a rule about what to leave out of the backup.
    .short = A backup rule couldn’t be applied
    .help = Check the backup rules for the affected data.

# Some files are absent from this backup. The newest versions may be only on the source computer. The files are not necessarily lost.
backup_files_left_out = { $computer ->
        [here] Some files were left out of the backup. Their newest contents may exist only on this computer.
        [unnamed] Some files were left out of the backup. Their newest contents may exist only on that computer.
       *[other] Some files were left out of the backup. Their newest contents may exist only on { $computer }.
    }
    .short = Some files weren’t backed up
    .help = Check the affected files before removing the originals.

# The backup list, not the amount of storage left on the disk, is nearing a size limit. No claim that files are missing yet.
backup_journal_large = The list of files and changes in this backup is getting close to its size limit.
    .short = Backup list nearing its size limit
    .help = Check the backup selection before adding more folders.

# One part of CortexKit gave the backup a list of files it could not use. Recent changes might be absent; do not say they have been deleted.
backup_list_rejected = A part of { -cortexkit } supplied a backup list that couldn’t be used. Recent changes may be missing.
    .short = A backup list couldn’t be used
    .help = Check the affected part and its backup list before relying on this backup.

# The computer could not write the list, not necessarily the backup itself. Disk space and whether the drive accepts writes are worth checking.
backup_list_write_failed = The computer couldn’t save its backup list.
    .help = Check that the drive has free space and allows changes.

# Part of the backup was not ready. The person should check what was included, not assume all or none of it was backed up.
backup_not_ready = Part of the backup wasn’t ready.
    .help = Check which data was included before relying on this backup.

# The limit is on the number of pieces the backup can hold, not their size. Project files can be absent or older, not necessarily deleted.
backup_project_over_limit = The backup reached its limit on the number of pieces it can store. Some project files may be missing or out of date.
    .short = Project backup reached its limit
    .help = Keep the originals and reduce the selection before the next backup.

# One project folder was not included. It may still exist; the person can check access to the folder and its backup list.
backup_project_skipped = A project folder couldn’t be included in this backup.
    .short = A project folder wasn’t backed up
    .help = Check that the folder is available and the computer can read its backup list.

backup_retired_cache_kept = { -backup-and-restore } couldn’t remove an old cache.
    .short = Couldn’t remove an old cache
    .help = Check the warning details for the location before moving anything.

# The backup source cannot be found on the computer; the files may have moved or the drive may be disconnected. This says nothing about old
# copies.
backup_source_missing = { $computer ->
        [here] Data that used to be backed up couldn’t be found on this computer.
        [unnamed] Data that used to be backed up couldn’t be found on that computer.
       *[other] Data that used to be backed up couldn’t be found on { $computer }.
    }
    .short = Couldn’t find the data to back up
    .help = Check whether the files were moved or the drive was disconnected.

# The cloud backup check did find a problem. Some files might not restore, but it does not prove that all files are damaged.
backup_verification_failed = A check of the cloud backup found a problem. Some files may not come back from it.
    .short = Cloud backup check found a problem
    .help = Keep the originals and earlier backups. Check another restore point before relying on this one.

# A check ran but could not establish whether the data was intact. This is neither a pass nor evidence of damage.
backup_verification_inconclusive = The last backup check couldn’t tell whether the data was intact.
    .short = Backup check was inconclusive
    .help = Keep your other copies and check the backup again when the cloud is reachable.

# The result of the last check could not be read. Unlike an inconclusive check, nothing is known about the result itself.
backup_verification_unknown = The result of the last backup check couldn’t be read.
    .short = Backup check result couldn’t be read
    .help = Keep the originals and check the backup again.

# The computer cannot handle this request right now. Another task might be running, but do not say why it is busy as a fact.
busy = The computer can’t handle this backup request right now.
    .help = Check whether another task is running. If the problem continues, check the service.

# The app that sent this request is not allowed to do it. Do not say that the person declined the request.
caller_forbidden = This app isn’t allowed to do that.

# The computer is not making new backups. The person must check what stopped them before starting another, not just wait.
capture_halted = { $computer ->
        [here] This computer has stopped making new backups.
        [unnamed] That computer has stopped making new backups.
       *[other] { $computer } has stopped making new backups.
    }
    .help = Check for waiting uploads and failed backups. Fix the problem before starting another backup.

# Automatic backups stopped and need attention. The count is failed attempts in a row; zero means uncounted. The time is the first failure, not
# when backups stopped.
capture_repeated_failures = { $failures ->
        [missing] { $first_failure ->
            [missing] Automatic backups stopped after several attempts failed in a row.
           *[other] Automatic backups stopped after several attempts failed in a row. First failed attempt: { $first_failure }.
        }
        [0] { $first_failure ->
            [missing] Automatic backups stopped after several attempts failed in a row.
           *[other] Automatic backups stopped after several attempts failed in a row. First failed attempt: { $first_failure }.
        }
        [1] { $first_failure ->
            [missing] Automatic backups stopped after one failed attempt.
           *[other] Automatic backups stopped after one failed attempt. First failed attempt: { $first_failure }.
        }
       *[other] { $first_failure ->
            [missing] Automatic backups stopped after { $failures } attempts failed in a row.
           *[other] Automatic backups stopped after { $failures } attempts failed in a row. First failed attempt: { $first_failure }.
        }
    }
    .short = Automatic backups stopped after failures
    .help = Check the last backup error. Fix the problem, then start a backup to check that it’s fixed.

# The backlog of backups not yet uploaded holds up new backups. The count is waiting backups, not failed uploads. Zero means uncounted.
capture_waiting_for_uploads = { $computer ->
        [here] { $waiting ->
            [missing] This computer has stopped making new backups because earlier backups are waiting to upload.
            [0] This computer has stopped making new backups because earlier backups are waiting to upload.
            [1] This computer has stopped making new backups because one earlier backup is waiting to upload.
           *[other] This computer has stopped making new backups because { $waiting } earlier backups are waiting to upload.
        }
        [unnamed] { $waiting ->
            [missing] That computer has stopped making new backups because earlier backups are waiting to upload.
            [0] That computer has stopped making new backups because earlier backups are waiting to upload.
            [1] That computer has stopped making new backups because one earlier backup is waiting to upload.
           *[other] That computer has stopped making new backups because { $waiting } earlier backups are waiting to upload.
        }
       *[other] { $waiting ->
            [missing] { $computer } has stopped making new backups because earlier backups are waiting to upload.
            [0] { $computer } has stopped making new backups because earlier backups are waiting to upload.
            [1] { $computer } has stopped making new backups because one earlier backup is waiting to upload.
           *[other] { $computer } has stopped making new backups because { $waiting } earlier backups are waiting to upload.
        }
    }
    .short = Waiting uploads are blocking new backups
    .help = Check the connection and the storage limit. Automatic backups can resume when there’s room in the queue.

# The computer's clock prevents cloud backup. The person can turn on automatic date and time; no claim about existing backup data.
clock_wrong = The computer’s clock is wrong, so it can’t use cloud backup.
    .short = Wrong clock blocks cloud backup
    .help = Turn on automatic date and time.

# These cloud backups were deleted. What remains on the computer is not a complete backup; do not make it sound as if the missing data can be
# recovered from it.
cloud_purged = { $computer ->
        [here] These cloud backups were deleted. The files left on this computer aren’t a complete backup.
        [unnamed] These cloud backups were deleted. The files left on that computer aren’t a complete backup.
       *[other] These cloud backups were deleted. The files left on { $computer } aren’t a complete backup.
    }
    .short = Cloud backups deleted; remaining files aren’t a full backup
    .help = Keep your original files and any copies you exported.

# Part of the cloud backup did not read successfully. Do not confuse an access problem with known damage.
cloud_read_error = The computer couldn’t read part of the cloud backup. That alone doesn’t mean it’s damaged.
    .short = Couldn’t read part of the cloud backup
    .help = Check the connection and access to the backup.

# Either the backup service was out of reach or it could not answer. Do not infer the contents of the cloud backup were lost.
cloud_unavailable = The backup service couldn’t be reached or couldn’t answer.

# The computer was unable to reach the backup service. Unlike the broader service error, the known problem here is reaching it.
cloud_unreachable = The computer couldn’t reach the backup service.

# Somebody brings everything back on a new computer, and that computer can’t join the account. Each account keeps a list of its changes, such as an
# added computer or a changed key, and it has no room for another one. The person can’t see that list. Nothing of the backup is lost.
control_chain_full = No other computer can be added to this account, because its list of changes is full. Your backup isn’t affected.
    .help = Write to help@cortexkit.io from your account’s email address and ask for more room in that list.

# The computer is not set up to export from cloud backup. Say nothing about whether cloud backups exist for the account.
export_cloud_not_configured = { $computer ->
        [here] This computer isn’t set up to export from cloud backup.
        [unnamed] That computer isn’t set up to export from cloud backup.
       *[other] { $computer } isn’t set up to export from cloud backup.
    }

# An export failed. There may be incomplete files at the destination, but no one knows which or whether any are complete.
export_failed = The export failed. Files in the destination may be incomplete.
    .short = Export failed; files may be incomplete
    .help = Keep the original backup and check the destination before exporting again.

# Some files are known to be missing from the copy that was exported. Do not imply the original backup is incomplete for that reason.
export_incomplete = Some files are missing from the exported backup.
    .help = Don’t rely on this copy. Keep the original backup.

# The service reported an internal error without details. It does not identify a fault in any files, or say whether anything was changed.
internal_error = Something went wrong in { -backup-and-restore }.

# A restart interrupted the task. The computer does not say which files had already reached the destination.
interrupted_by_restart = A restart interrupted the task.
    .help = Check what’s already in the destination before trying again.

# The backup request was not valid. The cause does not say which part of the request was wrong or who was responsible.
invalid_request = The backup request couldn’t be used.

# The task was cancelled. This does not say who cancelled it or what work it did before then.
job_cancelled = The task was cancelled.

# The keys will not change without the person's action. The optional name is the computer that was removed, not the one showing the message. The
# risk concerns new backups only if that computer obtains them.
key_change_needs_person = Until the keys change, the removed computer could still read new backups if it gets hold of them.
    .short = Action needed to change backup keys
    .help = { $computer_name ->
        [missing] Remove that computer from the backup again to finish changing the keys.
       *[other] Remove { $computer_name } from the backup again to finish changing the keys.
    }

# The remaining computers will try the key change themselves. The removed computer has not necessarily obtained any new backups, and access is
# conditional on it doing so before the change.
key_change_owed = Until the keys change, the removed computer could still read new backups if it gets hold of them.
    .short = Backup key change still pending
    .help = The remaining computers will try to finish changing the keys automatically.

# The vault could not find the computer's backup keys. This says nothing about whether the cloud copies still exist. Do not advise deletion.
keys_missing = { $computer ->
        [here] The vault couldn’t find this computer’s backup keys. This doesn’t mean the cloud copies were deleted.
        [unnamed] The vault couldn’t find that computer’s backup keys. This doesn’t mean the cloud copies were deleted.
       *[other] The vault couldn’t find the backup keys for { $computer }. This doesn’t mean the cloud copies were deleted.
    }
    .short = Backup keys couldn’t be found
    .help = If the keys stay missing, use another computer in the backup or your recovery key. Don’t delete the backup.

# The computer needs current keys to make new backups; it cannot open backups that need the keys it lacks. The keys, not CortexKit or the data,
# need updating.
keys_out_of_date = { $computer ->
        [here] This computer needs updated keys to make new backups. It can’t open backups that need the missing keys.
        [unnamed] That computer needs updated keys to make new backups. It can’t open backups that need the missing keys.
       *[other] { $computer } needs updated keys to make new backups. It can’t open backups that need the missing keys.
    }
    .short = New backups need current keys
    .help = Bring another paired computer with the current keys online. The computers request the keys automatically.

# The computer did not get the keys from the vault and will check again by itself. This is not a finding that the keys are missing or gone.
keys_unavailable = The computer couldn’t get the backup keys from the vault. Work that needs those keys has to wait.
    .short = Waiting for backup keys from the vault
    .help = Check that the vault is running and unlocked. The computer checks again automatically.

# This is about the setup on disk, not a finding that the cloud copies are gone or damaged. Another computer might still be able to access them.
keystore_unreadable = { $computer ->
        [here] This computer can’t read its backup setup. The cloud copies may still be available from another computer.
        [unnamed] That computer can’t read its backup setup. The cloud copies may still be available from another computer.
       *[other] { $computer } can’t read its backup setup. The cloud copies may still be available from another computer.
    }
    .short = Backup setup couldn’t be read
    .help = Keep the backup files. Check that the computer can read its disk.

# The vault's keys and the computer's backup setup disagree. Do not guess which one is right or ask the person to overwrite either copy.
keystore_vault_conflict = { $computer ->
        [here] The keys in the vault don’t match this computer’s backup setup. They can’t be used together.
        [unnamed] The keys in the vault don’t match that computer’s backup setup. They can’t be used together.
       *[other] The keys in the vault don’t match the backup setup on { $computer }. They can’t be used together.
    }
    .short = The vault’s keys don’t match the backup setup
    .help = Keep both copies. Check whether the vault or the backup setup was restored from a different computer.

# Some backup files on disk could not be read. Do not claim that files in other copies were affected or that the unreadable ones are damaged.
local_read_error = The computer couldn’t read some of its local backup files.
    .short = Couldn’t read some backup files on disk
    .help = Check the drive and keep the original files.

# The computer marks this connection as one that may charge by how much data is used. Nobody knows whether it really does. The step opens
# settings to allow uploads, but the help also works without the button.
network_metered = Automatic uploads are waiting because this connection may charge by the amount of data used.
    .short = Uploads waiting: this connection may charge for data
    .help = Use another network or allow uploads on networks that may charge by data use.

# Somebody restores on a new computer, before the 24 words are asked for. The account they’re signed in to has no backup; another account of
# theirs may have one. Nothing was deleted.
no_backup = This account has no cloud backup.
    .help = Check that you’re signed in to the account whose backup you want.

# The computer lacks room to make the backup. Free space is measured; required space is an estimate. Either size may be absent. Automatic
# backups will try again.
not_enough_disk_space = { $computer ->
        [here] There isn’t enough room on this computer to make the backup.
        [unnamed] There isn’t enough room on that computer to make the backup.
       *[other] There isn’t enough room on { $computer } to make the backup.
    }
    .short = Not enough space to make the backup
    .help = { $free ->
        [missing] { $needed ->
            [missing] Free some disk space. Automatic backups will try again.
           *[other] The backup needs about { $needed }. Free some disk space. Automatic backups will try again.
        }
       *[other] { $needed ->
            [missing] There’s { $free } free. Free some disk space. Automatic backups will try again.
           *[other] There’s { $free } free. The backup needs about { $needed }. Free some disk space. Automatic backups will try again.
        }
    }

# The computer is not included in the requested backup. The person can check which computer and account they selected; no claim that it was
# removed.
not_enrolled = { $computer ->
        [here] This computer isn’t part of the requested backup.
        [unnamed] That computer isn’t part of the requested backup.
       *[other] { $computer } isn’t part of the requested backup.
    }
    .help = Check which account and computer you selected.

# The computer was removed from the person's backups. That does not, by itself, say that any backup files were deleted.
not_in_backup = { $computer ->
        [here] This computer was removed from your backups.
        [unnamed] That computer was removed from your backups.
       *[other] { $computer } was removed from your backups.
    }

# Unlike a read or connection error, this reports a backup part that is damaged or does not match the data expected. The originals must not be
# deleted.
object_corrupt = Part of the backup is damaged or doesn’t match the expected data.
    .short = Part of the backup is damaged or doesn’t match
    .help = Keep the originals and try another restore point.

# Some required backup data cannot be reached. It may come back or be gone for good, so say neither, and not that it was deleted or damaged.
objects_unavailable = Some of the data needed for this backup isn’t available.
    .short = Some backup data isn’t available
    .help = Keep the original files and try another restore point.

# The request must come from a trusted app. Do not imply that a person declined a confirmation.
operator_carrier_required = Only a trusted app can make this request.

# The request was not approved. Say no more about who responded or why.
operator_declined = The request wasn’t approved.

# The computer could not verify the person's identity. Verification is answered on the computer, even if the person reads this on a phone.
operator_presence_unavailable = The computer couldn’t verify it was you.
    .help = Check that you can answer the verification request on the computer.

# The computer is not set up for cloud backup, not necessarily removed or disconnected. This says nothing about local backup.
publish_cloud_not_configured = { $computer ->
        [here] This computer isn’t set up for cloud backup.
        [unnamed] That computer isn’t set up for cloud backup.
       *[other] { $computer } isn’t set up for cloud backup.
    }

# Existing cloud backups were deleted and the computer cannot add to them. Setting up backup again does not restore what was deleted.
publish_cloud_purged = { $computer ->
        [here] The cloud backups were deleted. This computer can’t add to them.
        [unnamed] The cloud backups were deleted. That computer can’t add to them.
       *[other] The cloud backups were deleted. { $computer } can’t add to them.
    }
    .short = Cloud backups deleted; can’t add to them
    .help = Keep your original files and set up backup again.

# The computer is no longer listed for cloud backup. Do not equate this with the deletion of its cloud copies.
publish_device_not_enrolled = { $computer ->
        [here] This computer is no longer listed for cloud backup.
        [unnamed] That computer is no longer listed for cloud backup.
       *[other] { $computer } is no longer listed for cloud backup.
    }

# No recent cloud backup has been confirmed on the source computer. The optional time is the last full upload confirmed, not the last attempt.
# Recent changes might exist only on that computer.
publish_stale = { $computer ->
        [here] { $last_upload ->
            [missing] This computer hasn’t confirmed a recent cloud backup. Recent changes may exist only on this computer.
           *[other] This computer hasn’t confirmed a recent cloud backup. Recent changes may exist only on this computer. Last full upload confirmed: { $last_upload }.
        }
        [unnamed] { $last_upload ->
            [missing] That computer hasn’t confirmed a recent cloud backup. Recent changes may exist only on that computer.
           *[other] That computer hasn’t confirmed a recent cloud backup. Recent changes may exist only on that computer. Last full upload confirmed: { $last_upload }.
        }
       *[other] { $last_upload ->
            [missing] { $computer } hasn’t confirmed a recent cloud backup. Recent changes may exist only there.
           *[other] { $computer } hasn’t confirmed a recent cloud backup. Recent changes may exist only there. Last full upload confirmed: { $last_upload }.
        }
    }
    .short = No recent cloud backup confirmed
    .help = Check the connection, paused uploads and available cloud storage.

# The upload would go over the limit, so this new backup is not in the cloud. Do not let the person mistake a local copy for another copy in the
# cloud.
publish_storage_ceiling_exceeded = The upload would exceed your cloud storage limit. The cloud doesn’t have this new backup.
    .short = Cloud storage limit kept this backup from uploading
    .help = { $computer ->
        [here] Raise the limit or free space in cloud storage. Keep the files on this computer.
        [unnamed] Raise the limit or free space in cloud storage. Keep the files on that computer.
       *[other] Raise the limit or free space in cloud storage. Keep the files on { $computer }.
    }

# The person chose a storage limit for the cloud that is higher than any account can have. $maximum: that highest limit, a size such as “2 TB”.
quota_above_account_limit = { $maximum ->
        [missing] The new storage limit is above what one account can store for now.
       *[other] One account can store at most { $maximum } for now. The new storage limit is above that.
    }
    .help = Choose a lower limit. Write to help@cortexkit.io if you need more.

# The proposed limit is lower than the amount already used. This does not say that the limit was applied or any data was removed.
quota_below_used = The new storage limit is below the amount already in use.

# A warning on the backup page. Each recovery key has a signed entry in the account’s backup, and this computer found one that the person’s own
# key didn’t sign. So somebody else may have put it there from one of the computers. It protects the person: keep it plain, and don’t make it sound
# harmless.
recovery_lock_wrong = The entry for your recovery key in the cloud backup isn’t yours. Somebody may control one of your computers.
    .help = Check the computers in your backup, and remove any that you don’t know.

# A notice on the backup page: the backup itself works. Without the recovery key on this computer, the part of the backup that holds the
# sign-ins and saved keys can’t be opened by anybody later. “Here” is this computer.
recovery_key_none = This computer has no recovery key. If the computer is lost, its sign-ins and saved keys can’t come back from the backup.
    .help = Get your recovery key from another computer, or enter it here.

# The recovery key used did not open this backup. The person should check which backup the key belongs to, not delete the backup or assume
# damage.
recovery_key_wrong = The recovery key didn’t open this backup.
    .help = Check that the key belongs to this backup.

# This warning combines two possibilities: known damage or no usable check. It says neither which occurred nor whether the database was
# restored.
restore_database_check_problem = A database was damaged or couldn’t be checked.
    .help = Keep the original and check the restore result.

# The database was already damaged when it was backed up, and the restore did put that damaged data in place. The optional name is the part
# whose data this is.
restore_database_damaged_as_is = { $module ->
        [missing] A database was restored as it was. It was already damaged when it was backed up.
       *[other] The database for { $module } was restored as it was. It was already damaged when it was backed up.
    }
    .short = Damaged database restored as it was
    .help = Keep any other copies until you’ve checked the restored data.

# The database was not restored because it could not be checked for damage. That says nothing about whether it is damaged. The optional name is
# the part whose data this is.
restore_database_unchecked = { $module ->
        [missing] A database wasn’t restored. It couldn’t be checked for damage.
       *[other] The database for { $module } wasn’t restored. It couldn’t be checked for damage.
    }
    .short = Unchecked database not restored
    .help = Keep the original and check another restore point.

# The database was restored even though nobody could check it for damage. It was not found to be damaged or sound. The optional name is the part
# whose data this is.
restore_database_unchecked_as_is = { $module ->
        [missing] A database was restored but couldn’t be checked for damage.
       *[other] The database for { $module } was restored but couldn’t be checked for damage.
    }
    .short = Unchecked database was restored
    .help = Check the restored data before deleting other copies.

# Some files may already have reached the destination, but this failure does not say which, or if any did. Never say nothing changed or to
# delete old copies.
restore_failed = The restore failed. Some files may already be in place.
    .short = Restore failed; some files may be in place
    .help = Check the destination before trying again. Keep the original files and any recovered copies.

# The source is known to be another computer. This is information about where the backup came from, not a claim that the restore failed.
restore_from_another_machine = This backup was made on another computer.

# Files are already being put in place, so it is too late to cancel. Wait until it finishes; this is not a promise that all files will be
# restored.
restore_installing = The restore is already putting files in place and can’t be cancelled.
    .short = Restore putting files in place; can’t cancel
    .help = Wait for it to finish before checking the files.

# The computer could not record which steps finished. The person must check what is in place and not delete either the old or the new copy.
restore_journal_failed = The computer couldn’t save which restore steps finished.
    .short = Couldn’t record which restore steps finished
    .help = Check the destination and keep both the old and new copies until you know which files are complete.

# The source computer could not be identified. Unlike the preceding case of a known other computer, do not claim where the backup came from.
restore_origin_unknown = The computer that made this backup couldn’t be identified.
    .short = Backup’s source computer is unknown

# None of the selected files match what is in this backup. The person may have the wrong date or selection; do not infer deletion.
restore_paths_unmatched = The selection doesn’t match anything in this backup.
    .help = Check the backup date and select the files again.

# The computer could not keep the backup available throughout this restore. It does not say that the restore point is gone.
restore_pin_failed = The computer couldn’t keep this backup available for the restore.
    .short = Couldn’t keep backup available for the restore
    .help = Check that the restore point still exists and the cloud is reachable.

# The files no longer match the earlier preview. Review the changes again; do not infer any files were deleted.
restore_plan_changed = The files no longer match the restore preview.
    .help = Review the changes again.

# The selected restore point has changed since it was chosen. Say changed, not deleted or damaged.
restore_point_changed = The selected restore point has changed.
    .help = Check the current list before choosing again.

# This restore point really was deleted; it is not merely unreachable. Do not generalize to all other restore points or the original files.
restore_point_deleted = This restore point has been deleted.
    .help = Choose another restore point.

# The restore point protects the last backup for some of the data. The person needs to check which copies this protects before deciding what can
# be deleted.
restore_point_holds_last_copy = This restore point protects the last backup of some data.
    .short = Restore point protects a last backup
    .help = Check which copies it protects before deciding what to delete.

# Another task is using this restore point. It is not a report of damaged or absent data.
restore_point_in_use = This restore point is in use.
    .help = Wait for the other task to finish.

# The newest restore point is protected against deletion. Do not imply that another restore point is safe to remove.
restore_point_is_newest = The newest restore point is protected from deletion.

# Files set aside for the restore changed before they were put in place. The person checks the destination before starting another restore.
restore_prepared_content_changed = The files set aside for the restore changed before the step that puts them in place.
    .short = Files changed before being put in place
    .help = Check the destination before starting a new restore.

# The information needed to check the files set aside for this restore is missing. This is not a check that found damage.
restore_prepared_expectation_missing = The computer doesn’t have the information it needs to check the files set aside for this restore.
    .short = Missing information to check files for the restore
    .help = Keep the originals and choose the restore point again.

# The computer cannot safely finish or undo an earlier restore. Do not assume the restore is fully in place or that the old files are still
# there.
restore_recovery_pending = The computer can’t safely finish or undo an earlier restore.
    .short = Can’t safely finish or undo an earlier restore
    .help = Keep all the copies. Check the files from the earlier restore before replacing anything.

# The chosen destination is unsafe for this restore. This does not say that the destination's existing files are damaged.
restore_target_unsafe = The selected destination isn’t safe to restore into.
    .help = Choose a different folder.

# Despite the name of the code, the database was not restored. The damage was already there when the backup was made. The optional name is the
# part whose data this is.
restored_database_damaged = { $module ->
        [missing] A database wasn’t restored. It was already damaged when it was backed up.
       *[other] The database for { $module } wasn’t restored. It was already damaged when it was backed up.
    }
    .short = Damaged database not restored
    .help = Keep the original and try another restore point.

# The local database in which the computer notes what was backed up. The cloud copies are another thing and not affected. A button to repair it can stand beside this.
store_damaged = The database of Backup and Restore is damaged, so new backups stop or may fail. Backups that are already in the cloud are safe.
    .short = The backup database is damaged
    .help = It can be repaired.

# Another program is using the location chosen for the restore. The person can close that program or choose a different folder.
target_in_use = Another program is using the restore destination.
    .help = Close the program or choose another folder.

# The destination includes a link the restore cannot safely follow. Choose a folder without links; never advise deleting the link or the files
# it points to.
target_unsupported_reparse_point = The restore destination includes a link that can’t be used safely.
    .short = Restore destination has a link it can’t use
    .help = Choose a folder without links.

# The computer has no record of the task. This does not establish whether the task ever ran or what happened to any files.
unknown_job = The computer has no record of this task.

# The current version cannot continue. The step opens updates. No update repairs backup data or guarantees that a later restore succeeds.
update_required = An update is needed to continue.
    .help = Check for updates.

# The upload stopped because backups were paused. The person can resume backups or wait until the pause ends; do not say who paused them.
upload_paused_by_person = The upload stopped because backups were paused.
    .help = Resume backups or wait for the pause to end.

# The upload stopped for now; this does not delete existing cloud backups. Resuming depends on the hold ending, so do not promise an
# unconditional restart.
upload_stepped_aside = The upload stopped temporarily. This doesn’t delete the existing cloud backups.
    .short = Upload stopped for now
    .help = Check whether uploads are paused or the network may charge by data use. The upload can continue when the hold ends.

# The upload let another request finish first and will resume on its own. Unlike a backup paused by the person, the upload does not need to be
# resumed manually.
upload_yielded = The upload paused to let another request finish.
    .help = It will continue automatically.

# An earlier backup is still on the computer waiting to upload. A new project backup must wait for that upload; do not say the earlier backup
# failed or was deleted.
waiting_backup_not_uploaded = { $computer ->
        [here] An earlier backup is waiting on this computer. The project backup can’t go ahead until it uploads.
        [unnamed] An earlier backup is waiting on that computer. The project backup can’t go ahead until it uploads.
       *[other] An earlier backup is waiting on { $computer }. The project backup can’t go ahead until it uploads.
    }
    .short = An earlier backup must upload first
    .help = Check what’s holding up the earlier upload.
