cannot_read_data = { -model-catalog } isn’t allowed to open its data, so it offers no models.
    .help = Check that your account may open and change its files. Then restart { -model-catalog }.
catalog_installing = { -model-catalog } is checking and loading its catalog. Until that is done, it offers no models.
    .help = If this lasts for more than 15 minutes, restart { -model-catalog }.
catalog_problem = { -model-catalog } found a problem with its catalog. It keeps checking by itself.
    .help = If this lasts, restart { -model-catalog }.
catalog_rechecking = { -model-catalog } is checking its catalog again. Your models stay available.
    .help = If this lasts for more than 15 minutes, restart { -model-catalog }.
# Grades are what the person thinks of a model, such as "good for code".
catalog_reloaded = { -model-catalog } found a fault in its data and loaded the catalog again.
    .help = Check that your own grades are complete.
    .command = ck models grades
catalog_trust_problem = { -model-catalog } couldn’t check whether its catalog can still be trusted. It keeps trying by itself.
    .help = If this lasts, restart { -model-catalog }.
catalog_update_slow = An update of the catalog takes longer than usual. Your models stay available.
    .help = If this lasts for more than 15 minutes, restart { -model-catalog }.
catalog_update_unusable = { -model-catalog } couldn’t use the newest update of the catalog. It keeps trying by itself.
    .help = If this lasts for more than a day, look for a newer version.
catalog_withdrawn = This catalog was withdrawn for safety, so no models are offered. A corrected one is loaded by itself once it is there.
checking = { -model-catalog } is looking for new models and prices. The ones you have stay available.
checks_stopped = { -model-catalog } has stopped looking for new models and prices. The ones you have stay available.
    .help = Restart { -model-catalog }.
clock_behind = { $computer ->
        [here] The clock of this computer is { $behind } behind, so new prices can start too late here.
        [unnamed] The clock of a computer is { $behind } behind, so new prices can start too late there.
       *[other] The clock of { $computer } is { $behind } behind, so new prices can start too late there.
    }
    .help = Set the clock.
clock_or_certificate_date = { $computer ->
        [here] { -model-catalog } can’t connect, because the date or time of this computer may be wrong.
        [unnamed] { -model-catalog } can’t connect, because the date or time of that computer may be wrong.
       *[other] { -model-catalog } can’t connect, because the date or time of { $computer } may be wrong.
    }
    .help = Set the clock. It then connects by itself.
# "Securely": nobody can say for sure that it's the right server at the other end.
connection_not_secure = { -model-catalog } can’t connect securely.
    .help = If this network has a sign-in page, open it in your browser. On a company network, your IT department can help.
could_not_start = { -model-catalog } couldn’t start, so it offers no models.
    .help = Restart { -model-catalog }.
# The models still work.
data_damaged = The data of { -model-catalog } may be damaged.
    .help = Put a backup in its place, or start with empty data. The catalog loads again by itself. Only your own grades, marks and corrections come from the backup.
# The same, but nothing can be opened, so there are no models.
data_damaged_closed = The data of { -model-catalog } is damaged, so it offers no models.
    .help = Put a backup in its place, or start with empty data. The catalog loads again by itself. Only your own grades, marks and corrections come from the backup.
data_from_newer_version = { -model-catalog } is older than its data, so it offers no models.
    .help = Install the newest version.
data_wont_open = { -model-catalog } can’t open its data at the moment, so it offers no models. It keeps trying by itself.
    .help = If this lasts, check that the disk has free space, or restart the computer.
disk_full = The disk is too full for new models and prices.
    .help = Make some room. It’s then tried again by itself.
disk_full_closed = The disk is full, so { -model-catalog } can’t start and offers no models.
    .help = Make some room. It then starts by itself within a minute.
file_not_saved = { -model-catalog } can’t save one of its files. It keeps trying by itself.
    .help = Check that your account may change the files in its data folder.
first_catalog_loading = { -model-catalog } is loading its first catalog. The models are usually there within a minute.
news_delayed = News about models and prices can reach other parts of CortexKit a little later at the moment.
own_entries_not_backed_up = Your own grades, marks and corrections may not be backed up at the moment.
    .help = Check that the disk has free space and that your account may change the files of { -model-catalog }. Then restart { -model-catalog }.
# On a new computer. Everything that is needed for choosing a model works; only what prices were earlier is missing. Nothing for the person to do.
price_history_delayed = The current models and prices are here, but the price history hasn’t arrived yet. { -model-catalog } keeps trying by itself.
# A proxy is a computer through which a network sends everything to the internet.
proxy_unreachable = { -model-catalog } can’t get through this network’s proxy.
    .help = Check the proxy address in the settings. On a company network, your IT department can help.
restore_needs_update = The data from the backup comes from a newer { -model-catalog }, so this one can’t use it. { -cortexkit } puts your previous data back now.
    .help = Install the newest version, then try the restore again.
restore_not_confirmed = { -model-catalog } has taken over the data from the backup but can’t finish the restore. It keeps trying by itself.
    .help = Check that your account may change the files of { -model-catalog }.
restore_unreadable = { -model-catalog } can’t use the data from the backup. { -cortexkit } puts your previous data back now.
server_answer_unusable = { -model-catalog } gets no usable answer from its server. It keeps trying by itself.
    .help = If this network has a sign-in page, open it in your browser. Otherwise just wait.
server_unreachable = { -model-catalog } can’t reach its server. It keeps trying by itself.
    .help = Check your internet connection. If other websites work, just wait.
starting = { -model-catalog } is starting. Its models are there in a moment.
# The person hasn’t signed in at that computer since it started, or has locked the vault. Nothing is broken, and nothing is lost.
vault_locked = The { -credential-vault } is locked, so { -model-catalog } can’t check its catalog and offers no models.
    .help = { $computer ->
        [here] Sign in at this computer or unlock the vault. The models then come back by themselves.
        [unnamed] Sign in at that computer or unlock the vault. The models then come back by themselves.
       *[other] Sign in at { $computer } or unlock the vault. The models then come back by themselves.
    }
# Only at a start: the vault hasn’t answered yet. A module that runs already goes on without it.
vault_not_answering = { -model-catalog } is waiting for the { -credential-vault }. Until the vault answers, it offers no models.
    .help = If this lasts, restart the { -credential-vault } or the computer.
