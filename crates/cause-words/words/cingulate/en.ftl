# The app on the person's device is older than the approval or the permission that it wants to answer.
app_too_old = This needs a newer version of Alfonso.
    .help = Update Alfonso and try again.
# Approvals can't open or write its database. The reason comes as a second entry, from the shared list for databases. The permissions are kept by the other parts, so they stay.
approvals_unavailable = { $computer ->
        [here] Nothing can be approved at the moment. Your permissions stay as they are.
        [unnamed] Nothing can be approved on that computer at the moment. Your permissions stay as they are.
       *[other] Nothing can be approved on { $computer } at the moment. Your permissions stay as they are.
    }
# Other accounts of the same computer have the right to read the folder. $folder is a path.
database_open_to_others = { $folder ->
        [missing] Other people with an account on the computer can read the data of { -approvals }.
       *[other] Other people with an account on the computer can read the data of { -approvals } in { $folder }.
    }
    .help = Change the rights of the folder with this data so that only you can open it.
# The CortexKit service didn't say in time which parts are there, so the list of permissions can't be shown.
modules_unknown = { -approvals } couldn’t find out which parts of CortexKit are there.
    .help = Try again in a moment.
# No fault: it's said when somebody has the installation checked before Approvals has run for the first time.
never_started = { -approvals } hasn’t started yet, so there’s nothing to check.
# The person had to verify who they are, for example by fingerprint, and stopped it or it took too long.
not_verified = Nothing was changed, because verifying it’s you didn’t complete.
    .help = Try again.
# A permission has to be confirmed again, but it doesn't fit into the form in which it's signed.
permission_too_large = This permission can’t be confirmed. It’s too long, or it took the place of too many earlier ones.
    .help = Revoke it and allow it again, with less in it if you can.
# The person allowed something for other computers, but none of them could be reached before the permission's time was over.
permissions_expired = { $count ->
        [one] A permission for your other computers expired before it could be sent.
       *[other] { $count } permissions for your other computers expired before they could be sent.
    }
    .help = Make sure that those computers are online, and allow it again when you’re asked.
# The person took a permission back, but the part that keeps it hasn't confirmed that. Mostly it's switched off, but it can also run. $module is the name of that part.
removals_waiting = { $count ->
        [one] You revoked a permission more than six days ago, but { $module } hasn’t confirmed it. Until it does, it may still use that permission.
       *[other] You revoked { $count } permissions more than six days ago, but { $module } hasn’t confirmed it. Until it does, it may still use them.
    }
    .help = Start { $module }, or restart it if it’s running. If you uninstalled it, there’s nothing to do.
# The setting says whether everyday approvals need a tap or "Verify it's you". Without it, the careful way applies.
settings_unreadable = { -approvals } can’t read its settings. Until it can, everyday approvals ask you to verify it’s you, too.
    .help = Check the settings of { -approvals }.
# Several permissions were chosen to be confirmed together.
too_many_permissions = These are too many permissions to confirm at once.
    .help = Choose fewer.
