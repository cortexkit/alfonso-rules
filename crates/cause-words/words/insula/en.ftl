account_gone = This account isn’t there any more.
address_not_allowed = The address for { $provider } in the settings can’t be used.
    .help = Correct it. { $computer ->
        [here] An address outside this computer has to begin with https://
        [unnamed] An address outside that computer has to begin with https://
       *[other] An address outside { $computer } has to begin with https://
    }
answer_not_understood = { $company } answered in a way that this version of { -usage-limits } can’t read.
    .help = Update { -usage-limits }.
failed_inside = Something in { -usage-limits } failed, so its figures may be wrong.
    .help = { -cortexkit } restarts it by itself.
# A fault of ours. Nothing to do.
internal_fault = { -usage-limits } couldn’t read this account. It’s tried again by itself.
key_lacks_right = This key for { $provider } isn’t allowed to read limits.
    .help = Give it that right at { $provider }, or save another key.
key_refused = { $company } doesn’t accept this key.
    .help = Save a new key.
# What stands there isn’t a key at all.
key_unreadable = The key saved for { $provider } can’t be used. Maybe something else was pasted.
    .help = Save the key again.
# A saved reset is one that the provider lets the person keep and use later. It makes the used-up limits start anew.
kind_needed = This account has several kinds of saved resets.
    .help = Choose which one to use.
local_file_unreadable = The sign-in file of { $program } can’t be read.
    .help = { $computer ->
        [here] Sign in again in { $program } on this computer.
        [unnamed] Sign in again in { $program } on that computer.
       *[other] Sign in again in { $program } on { $computer }.
    }
local_login_ended = The sign-in of { $program } for { $provider } has ended.
    .help = { $computer ->
        [here] Sign in again in { $program } on this computer.
        [unnamed] Sign in again in { $program } on that computer.
       *[other] Sign in again in { $program } on { $computer }.
    }
# The account belongs to a member of an organization.
needs_owner = This account isn’t allowed to see the billing of { $provider }.
    .help = Ask an owner of the organization.
no_limits = { $company } states no limits for this account.
# The figures come from a program that writes them down only while it is used.
no_recent_reading = There are no recent figures from { $program }.
    .help = { $computer ->
        [here] Open { $program } on this computer.
        [unnamed] Open { $program } on that computer.
       *[other] Open { $program } on { $computer }.
    }
no_reset_left = This { $provider } account has no saved reset left.
# Somebody asked for a reset outside of the app, for example with a command.
not_from_here = Saved resets can be used only in Alfonso.
not_set_up = No sign-in or key for { $provider } is saved.
old_settings_file = A settings file from an old version is still there. It isn’t used any more.
    .help = You can delete it.
payment_method_missing = { $company } asks for a payment method first.
    .help = Add one at { $company }.
person_needed = Several people share this workspace.
    .help = Choose whose reset to use.
# The limits come from a program such as Claude Code.
program_not_running = { $program } isn’t running, so its limits can’t be read.
    .help = { $computer ->
        [here] Start { $program } on this computer.
        [unnamed] Start { $program } on that computer.
       *[other] Start { $program } on { $computer }.
    }
# Usage Limits has asked too often.
provider_asks_to_wait = { $until ->
        [missing] { $company } doesn’t answer more questions for a while.
       *[other] { $company } answers again at { $until }.
    }
provider_has_a_fault = { $provider } has a problem at the moment.
provider_unreachable = { $provider } can’t be reached at the moment.
readings_stopped = No limits have been read since { $since }.
    .help = Restart { -usage-limits }.
refused = { $company } refused to show the limits of this account.
# No answer, or one that says nothing usable. The app says below it that the reset may have been used all the same.
reset_answer_missing = No clear answer came from { $company }.
# No other try helps, so there’s no button for it.
reset_not_on_plan = { $company } doesn’t allow a saved reset with this account’s plan. Nothing was used.
# The reset is gone for sure. Only the note about it is missing, so nothing warns before the next one.
reset_not_recorded = The reset for { $provider } was used, but { -usage-limits } couldn’t write that down.
    .help = Look at the account before you use another one.
# The provider’s own words stand below it as a quote.
reset_refused = { $company } refused to use the reset.
reset_used_recently = A saved reset was used for this account a short time ago. { $until ->
        [missing] Wait a little before the next one.
       *[other] The next one is possible at { $until }.
    }
resets_held_back = No saved reset is used by itself, because a setting can’t be read.
    .help = Correct the settings of { -usage-limits }.
settings_incomplete = { $setting ->
        [missing] A setting for { $provider } is missing.
       *[other] The setting { $setting } for { $provider } is missing.
    }
    .help = Add it.
sign_in_ended = The sign-in for { $provider } has ended.
    .help = Sign in again.
# After a restart the person has to unlock the saved keys.
vault_locked = The { -credential-vault } is locked, so limits are missing or old.
    .help = Unlock it.
vault_no_access = The { -credential-vault } doesn’t let { -usage-limits } read any sign-in.
    .help = Look at the permissions of { -usage-limits }.
# Asking again won’t change it.
vault_refused = The { -credential-vault } doesn’t hand out what is saved for { $provider }.
    .help = Sign in again, or save the key again.
vault_silent = The { -credential-vault } doesn’t answer, so limits are missing or old.
# A sign-in in the browser that the person has saved as cookies.
web_login_ended = The web sign-in for { $provider } has ended.
    .help = Sign in on its website and save the sign-in again.
workspace_closed = This { $provider } workspace is closed.
    .help = Remove its sign-in.
