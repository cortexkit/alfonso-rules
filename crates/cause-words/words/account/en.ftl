account_deleted = This CortexKit account no longer exists.
account_deletion_pending = This account is waiting to be deleted.
    .help = Check the deletion request before continuing.
# The account signs with a key of its own, and that never changes. So there's no harmless reason for this, and it can be an attack. The help is the
# same as that of `account_key_changed` in the list of Connected Devices.
account_key_mismatch = { $computer ->
        [here] This computer doesn’t recognize the account’s signing key.
        [unnamed] A computer doesn’t recognize the account’s signing key.
       *[other] { $computer } doesn’t recognize the account’s signing key.
    }
    .help = { $computer ->
        [here] This never happens by itself. Don’t sign in on this computer, and ask for help at cortexkit.io/support.
        [unnamed] This never happens by itself. Don’t sign in on that computer, and ask for help at cortexkit.io/support.
       *[other] This never happens by itself. Don’t sign in on { $computer }, and ask for help at cortexkit.io/support.
    }
    .link = https://cortexkit.io/support
# The check whether an answer really came from CortexKit failed, for example because a company network changes answers on their way. Unlike
# `account_key_mismatch`, it alone doesn't point to an attack, and another try can help.
account_key_unproven = { $computer ->
        [here] This computer couldn’t check whether an answer really came from CortexKit.
        [unnamed] That computer couldn’t check whether an answer really came from CortexKit.
       *[other] { $computer } couldn’t check whether an answer really came from CortexKit.
    }
    .help = Try again. Company networks can cause this. If it happens again, use another network.
account_mismatch = The sign-in doesn’t match the expected account.
    .help = Check the account and sign in again.
# The email address that the person has typed.
address_has_account = This address already has a CortexKit account.
    .help = Use the method you used to sign in before.
already_waiting = { $computer ->
        [here] Another request from this computer is still open.
        [unnamed] Another request from that computer is still open.
       *[other] Another request from { $computer } is still open.
    }
    .help = Check that request before starting another one.
binding_pending = The GitHub connection is still being confirmed.
    .help = Try again later.
# Connected Devices said no when this computer was to be added to the account. The sign-in in a terminal says the reason.
connected_devices_refused = { $computer ->
        [here] { -connected-devices } refused to add this computer.
        [unnamed] { -connected-devices } refused to add that computer.
       *[other] { -connected-devices } refused to add { $computer }.
    }
    .help = { $computer ->
        [here] To see why, sign in again in a terminal.
        [unnamed] To see why, sign in again in a terminal on that computer.
       *[other] To see why, sign in again in a terminal on { $computer }.
    }
    .command = ck account login --pair
connected_devices_unavailable = { -connected-devices } isn’t ready or didn’t answer.
    .help = Wait a moment and check the connection again. If this continues, let CortexKit check itself.
    .command = ck doctor
credential_limit = This account has reached its limit for GitHub connections.
    .help = Check which connections you still use.
enroll_limit = There’s no room for another connected computer or phone.
    .help = Remove a computer or a phone you no longer use, then sign in again.
# Somebody cancelled or declined the request, or its time ran out. The cause doesn’t say which, so the sentence mustn’t either.
enrollment_cancelled = { $computer ->
        [here] The request to add this computer ended without approval.
        [unnamed] The request to add a computer ended without approval.
       *[other] The request to add { $computer } ended without approval.
    }
    .help = Sign in again to start a new request.
# The same, but the computer can only ask again 24 hours after the request ended.
enrollment_cancelled_wait = { $computer ->
        [here] The request to add this computer ended without approval.
        [unnamed] The request to add a computer ended without approval.
       *[other] The request to add { $computer } ended without approval.
    }
    .help = Sign in again once 24 hours have passed since the request ended.
enrollment_cooldown = An earlier request was cancelled or declined.
    .help = Wait before requesting to join again.
enrollment_missing = { $computer ->
        [here] The account no longer has this computer’s request.
        [unnamed] The account no longer has that computer’s request.
       *[other] The account no longer has the request of { $computer }.
    }
    .help = Sign in again to start a new request.
github_not_linked = Your CortexKit account isn’t linked to GitHub.
    .help = Link GitHub to your account first.
github_unavailable = GitHub isn’t available right now.
    .help = Try again later.
installation_not_authorized = Your GitHub account can’t manage this organization.
    .help = Ask an owner of the organization to connect it.
invalid_machine_name = { $computer ->
        [here] This computer’s name can’t be used for your account.
        [unnamed] That computer’s name can’t be used for your account.
       *[other] The name of { $computer } can’t be used for your account.
    }
    .help = Rename the computer in system settings, then sign in again.
key_limit = There’s no room for another computer in your CortexKit account.
    .help = Remove a computer you no longer use from your account, then sign in again.
key_retired = { $computer ->
        [here] The account no longer accepts this computer’s old key.
        [unnamed] The account no longer accepts that computer’s old key.
       *[other] The account no longer accepts the old key of { $computer }.
    }
    .help = The computer may have been removed from the account, or the account may have been reset. Sign in again to get a new key.
# The app itself may still know a name for the other computer.
missing_machine_name = { $computer ->
        [here] This computer has no name.
        [unnamed] A computer has no name.
       *[other] { $computer } has no name in its system settings.
    }
    .help = Give the computer a name in system settings, then sign in again.
nothing_to_resume = There’s no saved request to continue.
    .help = Start a new sign-in.
pair_reply_unconfirmed = { $computer ->
        [here] The request to add this computer may have gone through.
        [unnamed] The request to add a computer may have gone through.
       *[other] The request to add { $computer } may have gone through.
    }
    .help = Continue the saved request to check what happened.
pair_request_held = { $computer ->
        [here] Your request to add this computer is saved but can’t be finished yet.
        [unnamed] Your request to add a computer is saved but can’t be finished yet.
       *[other] Your request to add { $computer } is saved but can’t be finished yet.
    }
    .help = Check the request before you continue it. It may have been carried out already.
rate_limited = The account service is getting too many requests.
    .help = Wait a little before continuing.
# The computer was in another account before. Somebody was asked whether it keeps its chats, projects, saved keys and permissions, and said no
# (`keep_work_in_new_account` in the list of Connected Devices). So it wasn't connected. All of that is still on the computer.
shared_permissions_declined = { $computer ->
        [here] This computer wasn’t connected to your account, because nobody confirmed keeping its chats, projects, saved keys and permissions.
        [unnamed] That computer wasn’t connected to your account, because nobody confirmed keeping its chats, projects, saved keys and permissions.
       *[other] { $computer } wasn’t connected to your account, because nobody confirmed keeping its chats, projects, saved keys and permissions.
    }
    .help = Nothing was deleted. To connect the computer, start a new sign-in.
signin_context_required = This sign-in is too old or can’t add a computer.
    .help = Sign in again.
too_many_waiting = Too many devices are waiting to join your account.
    .help = Approve or cancel a waiting request from one of your other computers.
# The person signed in in a way that isn’t enough to add a computer, for example with a code that came by email.
unsupported_method = { $computer ->
        [here] This sign-in method can’t add this computer.
        [unnamed] This sign-in method can’t add a computer.
       *[other] This sign-in method can’t add { $computer }.
    }
    .help = Try another sign-in method linked to your account.
vault_key_gone = { $computer ->
        [here] The vault no longer has this computer’s account key.
        [unnamed] The vault no longer has that computer’s account key.
       *[other] The vault no longer has the account key of { $computer }.
    }
    .help = Sign in again.
