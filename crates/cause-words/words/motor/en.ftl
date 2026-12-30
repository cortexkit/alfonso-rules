account_not_enabled = { -remote-builds } isn’t available for this account.
    .help = Sign in with an account that has access.
account_permission_missing = { -remote-builds } doesn’t have permission to use your { -cortexkit } account.
    .help = Check the { -remote-builds } installation.
account_unavailable = The account service couldn’t confirm your sign-in for { -remote-builds }.
    .help = Check the network connection. { -remote-builds } will keep trying.
build_service_unavailable = The build service is unavailable, so your account couldn’t be checked. The failed check doesn’t stop builds that are already running.
    .help = Check the network connection. { -remote-builds } will keep trying.
checking_sign_in = { -remote-builds } is checking your sign-in. This check doesn’t stop builds that are already running.
clock_behind = { $computer ->
        [here] New builds can’t start because this computer’s clock is behind.
        [unnamed] New builds can’t start because a computer’s clock is behind.
       *[other] New builds can’t start because the clock of { $computer } is behind.
    }
    .help = Set the correct date and time.
job_records_kept = { -remote-builds } started a new build history because the main file was missing.
    .help = { $folder ->
        [missing] The remaining files are in a separate folder in the data folder of { -remote-builds }. Keep them if you need the earlier records.
       *[other] The remaining files are in the folder { $folder } in the data folder of { -remote-builds }. Keep them if you need the earlier records.
    }
job_store_missing = The main file of the build history is missing.
    .help = When { -remote-builds } next starts, it will save the remaining files in a separate folder and start a new history. The earlier builds won’t be in the new history.
job_store_newer = A newer version of { -remote-builds } wrote the build history. This version can’t open it.
    .help = Update { -remote-builds }.
job_store_not_created = { $computer ->
        [here] There’s no build history to check on this computer yet.
        [unnamed] There’s no build history to check on that computer yet.
       *[other] There’s no build history to check on { $computer } yet.
    }
job_store_unreadable = { -remote-builds } can’t start because it can’t read the build history.
    .help = Keep the files. Prepare a diagnostic report, and read it before you share it.
    .command = ck doctor --issue
low_disk_space = { $computer ->
        [here] Only { $free } is available for build files on this computer. Large uploads may fail.
        [unnamed] Only { $free } is available for build files on a computer. Large uploads may fail.
       *[other] Only { $free } is available for build files on { $computer }. Large uploads may fail.
    }
    .help = Free up space until at least { $minimum } is available.
module_not_ready = { -remote-builds } isn’t ready to start builds.
    .help = Wait a moment. If the problem continues, restart { -remote-builds }.
sign_in_required = You need to sign in to { -cortexkit } to start builds.
    .help = Sign in to start new builds.
sign_in_unconfirmed = { -remote-builds } couldn’t confirm your sign-in.
    .help = Check the network connection and make sure you’re signed in to { -cortexkit }.
update_required = The build servers no longer accept this version of { -remote-builds }.
    .help = Update { -remote-builds }.
vault_locked = New builds can’t start because the vault can’t open the account key.
    .help = { $computer ->
        [here] Check the vault’s status on this computer.
        [unnamed] Check the vault’s status on that computer.
       *[other] Check the vault’s status on { $computer }.
    }
    .command = ck auth status
