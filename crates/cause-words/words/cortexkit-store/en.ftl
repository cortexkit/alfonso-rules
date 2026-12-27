# What the library for databases, which every part of CortexKit shares, says when a part can't use its database.
# $module is the part whose database it is. Mostly this is the second entry, behind a sentence of that part itself.

database_damaged = The database of { $module } is damaged.
    .help = Let { -cortexkit } check itself. It says what to do.
    .command = ck doctor
# The file in the part's folder was made for another part, or by another installation.
database_foreign = The database in the folder of { $module } comes from another part of { -cortexkit } or from another installation.
    .help = If you moved or copied files there, put the right ones back. If not, let { -cortexkit } check itself.
    .command = ck doctor
# Often the version before that is still ending.
database_in_use = Another program is using the database of { $module }.
    .help = Try again in a moment.
database_internal = { $module } can’t open its database. That’s our mistake, not yours.
    .help = Send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
database_newer = A newer version of { $module } has changed its data, and this version can’t read it.
    .help = Check for updates.
database_unavailable = { $module } can’t open its database.
    .help = Check that the disk works and has free space. If that doesn’t help, let { -cortexkit } check itself.
    .command = ck doctor
# The part has a list of what was deleted. Without it, something deleted could be there again, for example after an older backup was put back, so
# the part shows nothing.
deletions_unreadable = { $module } can’t read the list of what you deleted. So that nothing deleted comes back, it shows nothing at all for now.
    .help = Let { -cortexkit } check itself. It says what to do.
    .command = ck doctor
disk_full = The disk is full, so { $module } can’t save anything.
    .help = Free up some space, then try again.
