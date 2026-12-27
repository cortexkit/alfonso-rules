# When CortexKit checked itself, it left out the database of one part. That alone doesn't mean that something is wrong.
# $module is the part whose database it is.
# Nobody has to stop a part to have it checked. The full check asks, stops the part, checks the database and starts the part again. That can take half an hour,
# and Fonsos that need the part wait so long. So never say “for a moment”. It does that only for a database that is in use.

# In the part's folder there's only a link to the database. It's safe to move the database only while nothing uses it.
not_checked_elsewhere = { $module ->
        [missing] The database of a part of { -cortexkit } is in a different folder, so it wasn’t checked.
       *[other] The database of { $module } is in a different folder, so it wasn’t checked.
    }
    .help = Move it back into the part’s own folder. Until then { -cortexkit } can’t check it, and an update that has to save a copy of it first will stop.
    .link = https://docs.cortexkit.io/troubleshooting/doctor-findings#move-a-database-back-into-its-parts-folder
not_checked_in_use = { $module ->
        [missing] The database of a part of { -cortexkit } was in use, so it wasn’t checked.
       *[other] The database of { $module } was in use, so it wasn’t checked.
    }
    .help = That’s normal while the part is running. To check it, { -cortexkit } has to stop this part for a while. It asks you first.
    .command = ck doctor --full
not_checked_maybe_in_use = { $module ->
        [missing] The database of a part of { -cortexkit } may be in use, so it wasn’t checked.
       *[other] The database of { $module } may be in use, so it wasn’t checked.
    }
    .help = To check it, { -cortexkit } has to stop this part for a while. It asks you first.
    .command = ck doctor --full
not_checked_needs_start = { $module ->
        [missing] The database of a part of { -cortexkit } can only be checked after that part has started once more.
       *[other] The database of { $module } can only be checked after { $module } has started once more.
    }
    .help = Start the part. To check it then, { -cortexkit } has to stop it for a while. It asks you first.
    .command = ck doctor --full
not_checked_network_disk = { $module ->
        [missing] The database of a part of { -cortexkit } is on a network disk, so it can’t be checked.
       *[other] The database of { $module } is on a network disk, so it can’t be checked.
    }
    .help = { $computer ->
        [here] The folder of { -cortexkit } should be on a disk of this computer itself.
        [unnamed] The folder of { -cortexkit } should be on a disk of that computer itself.
       *[other] The folder of { -cortexkit } should be on a disk of { $computer } itself.
    }
not_checked_unreadable = { $module ->
        [missing] The database of a part of { -cortexkit } couldn’t be checked. That doesn’t mean that something is wrong with it.
       *[other] The database of { $module } couldn’t be checked. That doesn’t mean that something is wrong with it.
    }
    .help = Let { -cortexkit } check itself again. If that doesn’t help, send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
