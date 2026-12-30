# --- Reaching a service. { $services } are names such as Linear or Notion. It’s missing on the page of a single service.

certificate_expired = { $services ->
        [missing] The certificate of this service has expired or isn’t valid yet.
       *[other] { $services } can’t be reached, because a certificate has expired or isn’t valid yet.
    }
    .help = { $computer ->
        [here] Check that the date and the time of this computer are right.
        [unnamed] Check that the date and the time of that computer are right.
       *[other] Check that the date and the time of { $computer } are right.
    }
# Company networks and some antivirus programs look into connections and use a certificate of their own for it.
certificate_untrusted = { $services ->
        [missing] The certificate of this service isn’t trusted, so there’s no connection.
       *[other] { $services } can’t be reached, because a certificate isn’t trusted.
    }
    .help = { $computer ->
        [here] If your network or an antivirus program looks into connections, this computer has to trust its certificate, too.
        [unnamed] If your network or an antivirus program looks into connections, that computer has to trust its certificate, too.
       *[other] If your network or an antivirus program looks into connections, { $computer } has to trust its certificate, too.
    }
certificate_wrong_host = { $services ->
        [missing] Another server answered in the place of this service.
       *[other] { $services } can’t be reached, because another server answered.
    }
    .help = Check the address, or ask whoever runs your network.
# The network of a company often lets programs reach the internet only through a proxy.
proxy_refused = { $services ->
        [missing] Your network’s proxy doesn’t let this connection through.
       *[other] Your network’s proxy doesn’t let connections to { $services } through.
    }
    .help = Ask whoever runs your network to allow it.
proxy_sign_in = { $services ->
        [missing] Your network’s proxy wants a sign-in, so there’s no connection.
       *[other] Your network’s proxy wants a sign-in, so { $services } can’t be reached.
    }
    .help = Ask whoever runs your network to let { -cortexkit } through without one.
proxy_unreachable = { $services ->
        [missing] Your network’s proxy doesn’t answer, so there’s no connection.
       *[other] Your network’s proxy doesn’t answer, so { $services } can’t be reached.
    }
    .help = { $computer ->
        [here] Check its address in the network settings of this computer, or ask whoever runs your network.
        [unnamed] Check its address in the network settings of that computer, or ask whoever runs your network.
       *[other] Check its address in the network settings of { $computer }, or ask whoever runs your network.
    }
# A sign-in can be kept on one computer only, and the others ask that one.
sign_in_elsewhere = { $services ->
        [missing] This sign-in is kept on another of your computers, which can’t be reached now.
        [one] The sign-in for { $services } is kept on another of your computers, which can’t be reached now.
       *[other] The sign-ins for { $services } are kept on another of your computers, which can’t be reached now.
    }
    .help = It works again when that computer is on.

# --- Something that the person wanted to change or allow. In all of these nothing was changed.

# A tool that can destroy something, for example delete a project.
asks_each_time = { $tool ->
        [missing] This tool can destroy something, so it asks you each time.
       *[other] { $tool } can destroy something, so it asks you each time.
    }
busy = { -service-connections } has too much to do at the moment.
    .help = Try again in a moment.
# Permissions that count on all of the person’s computers. This computer was off or is new.
catching_up = { $computer ->
        [here] This computer is still getting the permissions of your other computers.
        [unnamed] That computer is still getting the permissions of your other computers.
       *[other] { $computer } is still getting the permissions of your other computers.
    }
    .help = Try again in a few minutes.
changed_meanwhile = This has changed in the meantime, so nothing was done.
    .help = Look at it again and decide anew.
# “Verify it’s you”: a fingerprint, a face or a password. The person may also have stopped it.
check_not_completed = Nothing was changed, because verifying it’s you didn’t complete.
connection_gone = This connection isn’t there any more.
# { $kind } is what somebody typed for a rule such as “Always allow emails to …”.
destination_unusable = { $kind ->
        [email] This isn’t an email address or a domain that can be used here.
        [web_host] This isn’t the address of a website that can be used here.
       *[other] This can’t be used here.
    }
# The device with which the person has just signed a permission.
device_unknown = { $computer ->
        [here] This computer doesn’t know your device yet.
        [unnamed] That computer doesn’t know your device yet.
       *[other] { $computer } doesn’t know your device yet.
    }
    .help = Try again in a few minutes. Both have to be online.
# Emails are allowed on the card of an email, where the person sees who gets it.
email_allowed_on_card = Sending email can’t be allowed here.
    .help = Allow it on the approval card of an email, or forbid it here.
fonso_gone = { $fonso ->
        [missing] This Fonso isn’t there any more.
        [unnamed] This Fonso isn’t there any more.
       *[other] { $fonso } isn’t there any more.
    }
fonsos_unavailable = { -fonsos-and-projects } doesn’t answer, so your Fonsos can’t be shown.
    .help = Try again in a moment.
# “Forbidden” is what the button “Don’t allow” does.
forbidden_everywhere = { $target ->
        [missing] You have forbidden this on all of your computers.
       *[other] You have forbidden { $target } on all of your computers.
    }
    .help = Take that back first.
forbidden_here = { $target ->
        [missing] You have forbidden this.
       *[other] You have forbidden { $target }.
    }
    .help = Take that back first.
keys_not_allowed = { -service-connections } isn’t allowed to see your keys in the vault.
    .help = Look at the permissions of { -service-connections }.
key_gone = The key that you chose isn’t there any more.
    .help = Choose another one, or save it again.
keys_unavailable = The { -credential-vault } doesn’t answer, so your keys can’t be read.
    .help = Try again in a moment.
# A program on the computer that offers tools to Fonsos (an MCP server).
local_program_changed = The settings of this program have changed since you looked at it.
    .help = Look at it again before you allow it.
# A Fonso with assigned mail called an ordinary mail tool, which reads everything.
limited_to_assigned_mail = This Fonso may only read the mail that you assigned to it.
local_program_gone = This program isn’t in the settings any more.
local_programs_failed = { $computer ->
        [here] The programs that offer tools on this computer can’t be shown, because of a fault in { -cortexkit }.
        [unnamed] The programs that offer tools on that computer can’t be shown, because of a fault in { -cortexkit }.
       *[other] The programs that offer tools on { $computer } can’t be shown, because of a fault in { -cortexkit }.
    }
    .help = Look for a newer version.
local_programs_unavailable = { $computer ->
        [here] { -cortexkit } can’t reach the part that starts the programs with tools on this computer.
        [unnamed] { -cortexkit } can’t reach the part that starts the programs with tools on that computer.
       *[other] { -cortexkit } can’t reach the part that starts the programs with tools on { $computer }.
    }
    .help = Try again in a moment.
only_on_this_computer = { $computer ->
        [here] This works only in the Alfonso app on this computer itself.
        [unnamed] This works only in the Alfonso app on that computer itself.
       *[other] This works only in the Alfonso app on { $computer } itself.
    }
# The person signed a permission, and what it was for looks different now.
permission_outdated = What you confirmed isn’t up to date any more, so nothing was allowed.
    .help = Open it again and confirm it once more.
plugin_gone = { $plugin ->
        [missing] This plugin isn’t installed any more.
       *[other] { $plugin } isn’t installed any more.
    }
# Everybody can get an address at gmail.com, so all of them together can’t be allowed.
public_mail_domain = Anybody can have an address at { $domain }, so it can’t be allowed as a whole.
    .help = Allow single addresses instead.
server_already_added = You have added this server already.
server_name_taken = Another server that you added has this name.
    .help = Choose another name.
shared_permissions_wait = Permissions that you gave for several computers don’t count on this computer at the moment, because { -connected-devices } hasn’t answered since the last start.
shared_permissions_full = There’s no room for another permission that counts on all of your computers.
    .help = Revoke some that you don’t need any more.
too_many_rules = This service has more rules than can be shown.
    .help = Remove some that you don’t need any more.
tool_changed = The service has changed { $tool } in the meantime.
    .help = Look at it again before you allow it.
tool_gone = The service doesn’t offer { $tool } any more.
tool_off = { $tool ->
        [missing] This tool is switched off, so there’s nothing to allow.
       *[other] { $tool } is switched off, so there’s nothing to allow.
    }
    .help = Switch it on first.
# Its answer would be a password or a key.
tool_returns_secrets = { $tool } gives out passwords or keys, so it can’t be allowed.

# --- Installing or updating a plugin

plugin_conflicts = { $other ->
        [missing] { $name ->
                [missing] A name that this plugin uses is already taken.
               *[other] This plugin uses the name { $name }, which is already taken.
            }
       *[other] { $name ->
                [missing] { $other } already uses the same name for a tool.
               *[other] { $other } already uses the name { $name }.
            }
    }
    .help = { $other ->
        [missing] Only the plugin’s publisher can change the name.
       *[other] Remove { $other } first.
    }
# The signature proves what the publisher wrote.
plugin_damaged = The files of this plugin aren’t the ones that its publisher signed, so it isn’t installed.
    .help = Try again later.
plugin_invalid = This plugin has a fault that only its publisher can repair.
plugin_review_slow = It took too long to check this plugin.
    .help = Try again.
plugin_unreadable = The files of this plugin couldn’t be read.
    .help = Try again in a moment.
# A plugin of another publisher that wants to use a sign-in stored in CortexKit.
sign_in_only_cortexkit = For now, only plugins from { -cortexkit } can use this kind of sign-in.
too_many_fonsos = You have more Fonsos than one question can list.
    .help = Retire Fonsos that you don’t need any more.
too_many_plugins = These are too many plugins at once.
    .help = Choose fewer.

# --- How Service Connections is doing. These stand on the page of the part.

answer_not_passed_on = { $computer ->
        [here] Your other computers can’t see which permissions count on this computer, because { -connected-devices } hasn’t passed that on for over an hour.
        [unnamed] Your other computers can’t see which permissions count on that computer, because { -connected-devices } hasn’t passed that on for over an hour.
       *[other] Your other computers can’t see which permissions count on { $computer }, because { -connected-devices } hasn’t passed that on for over an hour.
    }
    .help = Check that { -connected-devices } is running.
# GitHub calls an account of a program an App. A Fonso’s bot is one.
bot_app_inactive = The GitHub bot { $bot } can’t be used yet, because its sign-in isn’t active.
    .help = If its app was deleted at GitHub, give the Fonso a new bot.
bot_has_several_apps = { $fonso ->
        [unnamed] The GitHub bot { $bot } can’t be used yet: its Fonso has several new bots, and a Fonso can have only one.
       *[other] The GitHub bot { $bot } can’t be used yet: { $fonso } has several new bots, and a Fonso can have only one.
    }
    .help = Delete the ones that you don’t want.
bot_has_several_owners = The GitHub bot of { $fonso } has permissions for repositories of several owners ({ $owners }), so nothing changes for it.
    .help = Revoke the ones that aren’t right any more. Until then, the bot keeps the permissions that it has.
bot_home_unknown = { $computer ->
        [here] At least one GitHub bot can’t write from this computer, because { -cortexkit } doesn’t know on which computer its Fonso is. This has lasted for { $for }.
        [unnamed] At least one GitHub bot can’t write from that computer, because { -cortexkit } doesn’t know on which computer its Fonso is. This has lasted for { $for }.
       *[other] At least one GitHub bot can’t write from { $computer }, because { -cortexkit } doesn’t know on which computer its Fonso is. This has lasted for { $for }.
    }
    .help = This usually ends by itself. If it doesn’t, restart { -cortexkit }.
bot_identity_taken = { $computer ->
        [here] The GitHub bot { $bot } can’t be used, because this computer already has a bot with the same identity.
        [unnamed] The GitHub bot { $bot } can’t be used, because that computer already has a bot with the same identity.
       *[other] The GitHub bot { $bot } can’t be used, because { $computer } already has a bot with the same identity.
    }
    .help = Delete the one that you don’t want.
bot_is_second = { $fonso ->
        [unnamed] The GitHub bot { $bot } can’t be used: its Fonso already has { $other }, and a Fonso can have only one.
       *[other] The GitHub bot { $bot } can’t be used: { $fonso } already has { $other }, and a Fonso can have only one.
    }
    .help = Delete the one that you don’t want.
bot_permissions_waiting = { $computer ->
        [here] New permissions for GitHub bots don’t count on this computer yet.
        [unnamed] New permissions for GitHub bots don’t count on that computer yet.
       *[other] New permissions for GitHub bots don’t count on { $computer } yet.
    }
    .help = If this continues, let { -cortexkit } check itself. What you allowed before still counts.
    .command = ck doctor
# A notice tells a Fonso that something has happened at GitHub, for example that a build has failed.
bus_unreachable = { -service-connections } hasn’t reached the { -message-bus } for { $for }. Your Fonsos get their notices later.
    .help = If this continues, let { -cortexkit } check itself.
    .command = ck doctor
denial_not_passed_on = Something that you have forbidden may not be forbidden on your other computers yet, because { -connected-devices } hasn’t passed it on.
    .help = Check that { -connected-devices } is running. Until it has passed this on, forbid it on the other computers themselves.
fault_recovered = { -service-connections } had a fault and has repaired it by itself.
github_app_sign_in = Notices from GitHub don’t come, because the GitHub app of { -cortexkit } isn’t connected any more.
    .help = Connect GitHub again.
    .command = ck account relay connect github
# Fonsos then can’t read the log of a failed build. Other notices still come through the app.
github_key_sign_in = { $repositories ->
        [missing] GitHub doesn’t accept the saved key any more, so Fonsos can’t read the log of a failed build.
       *[other] GitHub doesn’t accept the saved key any more, so no notices come from { $repositories } any more.
    }
    .help = Save a new key.
# One computer watches GitHub and passes the notices on to the others.
hub_unreachable = { $computer ->
        [here] Notices from GitHub haven’t been able to reach this computer for { $for }. They come later.
        [unnamed] Notices from GitHub haven’t been able to reach that computer for { $for }. They come later.
       *[other] Notices from GitHub haven’t been able to reach { $computer } for { $for }. They come later.
    }
    .help = If this continues, let { -cortexkit } check itself.
    .command = ck doctor
newer_version_for_denial = { $computer ->
        [here] Something that you have forbidden on another computer can’t be read on this one, so it isn’t forbidden here.
        [unnamed] Something that you have forbidden can’t be read on a computer, so it isn’t forbidden there.
       *[other] Something that you have forbidden on another computer can’t be read on { $computer }, so it isn’t forbidden there.
    }
    .help = Update { -service-connections }.
newer_version_for_device = { $computer ->
        [here] One of your devices or computers can’t be checked on this computer.
        [unnamed] One of your devices or computers can’t be checked on that computer.
       *[other] One of your devices or computers can’t be checked on { $computer }.
    }
    .help = { $computer ->
        [here] Update { -service-connections }. Until then, new permissions that you confirm with that device don’t count here. Earlier ones still count.
        [unnamed] Update { -service-connections }. Until then, new permissions that you confirm with that device don’t count there. Earlier ones still count.
       *[other] Update { -service-connections }. Until then, new permissions that you confirm with that device don’t count there. Earlier ones still count.
    }
# The computer on which the command runs becomes the one that watches. The person may be reading this on another one or on a phone.
not_watching = None of your computers watches GitHub, so no notices come from there.
    .help = If it stays like this for more than a minute, choose the computer that should watch, and run the command on that computer itself.
    .command = ck roles take watch.github --reason "this computer should watch"
notices_failing = Notices can’t be passed on to your Fonsos at the moment. It’s tried again by itself.
notices_skipped = { $count ->
        [one] One notice couldn’t be passed on and was left out.
       *[other] { $count } notices couldn’t be passed on and were left out.
    }
notices_stopped = Notices aren’t passed on to your Fonsos any more.
    .help = Restart { -service-connections }.
reading_fails = { $subject ->
        [builds] The builds of { $repositories } can’t be read at GitHub, so there are no notices about them.
        [issues] The issues of { $repositories } can’t be read at GitHub, so there are no notices about them.
        [pull_requests] The pull requests of { $repositories } can’t be read at GitHub, so there are no notices about them.
        [releases] The releases of { $repositories } can’t be read at GitHub, so there are no notices about them.
       *[other] Something of { $repositories } can’t be read at GitHub, so there are no notices about it.
    }
    .help = It’s tried again every hour. If it stays like this, the saved key may lack a permission at GitHub.
relay_not_for_account = Your account doesn’t get notices from GitHub through { -cortexkit }.
    .help = Connect GitHub again.
    .command = ck account relay connect github
relay_replaced = Another of your computers has taken over the notices from GitHub.
relay_sign_in = { -cortexkit } doesn’t accept the sign-in for notices from GitHub any more.
    .help = Connect GitHub again.
    .command = ck account relay connect github
relay_silent = Notices from GitHub don’t arrive at once at the moment. They’re looked up every few minutes instead.
relay_unreachable = Notices from GitHub can’t come in at the moment.
    .help = It’s tried again by itself. Notices wait for up to 7 days. After that, they’re lost.
removal_not_passed_on = A permission that you revoked may still count on your other computers, because { -connected-devices } hasn’t passed that on for over an hour.
    .help = Check that { -connected-devices } is running. Until it has passed this on, revoke the permission on the other computers themselves.
# The number that GitHub gives each repository. Only one of our connections can read it, and somebody removed that one.
repositories_unknown = { $repositories } can’t be watched, because the connection “GitHub Actions” was removed.
    .help = Remove the saved GitHub key and save it again.
repositories_unreadable = The saved GitHub key can’t read { $repositories }, so no notices come from there.
    .help = Give the key access at GitHub, or save another one.
# { $tools } are names that GitHub or a search service gives its functions.
service_changed_tools = { $affects ->
        [notices] { $service } has changed something that { -service-connections } needs, so some notices from there don’t arrive.
        [code_search] { $service } has changed something that { -service-connections } needs, so searching in public code doesn’t work.
       *[other] { $service } has changed something that { -service-connections } needs, so web search with it doesn’t work.
    }
    .help = Update { -service-connections }.
service_lost_tools = { $affects ->
        [notices] { $service } doesn’t offer something at the moment that { -service-connections } needs, so some notices from there don’t arrive.
        [code_search] { $service } doesn’t offer something at the moment that { -service-connections } needs, so searching in public code doesn’t work.
       *[other] { $service } doesn’t offer something at the moment that { -service-connections } needs, so web search with it doesn’t work.
    }
# A sign-in in the browser or a saved key.
sign_in_broken = { $services ->
        [one] The sign-in or the key for { $services } doesn’t work any more.
       *[other] The sign-ins or keys for { $services } don’t work any more.
    }
    .help = Sign in again, or save the key again.
starting = { -service-connections } is starting.
vault_too_old = GitHub bots don’t work, because the { -credential-vault } is too old for this version of { -service-connections }.
    .help = Update the { -credential-vault }.
# Information, no trouble: only one of the person’s computers watches GitHub for all of them.
watched_elsewhere = { $watcher ->
        [missing] Another of your computers watches GitHub.
        [unnamed] Another of your computers watches GitHub.
       *[other] { $watcher } watches GitHub for all of your computers.
    }
watching_not_allowed = GitHub isn’t watched yet, because { -fonsos-and-projects } hasn’t allowed it.
    .help = This usually takes less than a minute.
watching_stalled = GitHub and other services haven’t been looked at for { $for }.
    .help = If this continues, let { -cortexkit } check itself.
    .command = ck doctor
watching_stopped = GitHub and other services aren’t watched any more.
    .help = Restart { -service-connections }.
# Information, no trouble. { $watched } is a part of { $repositories }, or all of them.
watching_through_app = { $watched ->
        [missing] GitHub is watched through the app of { -cortexkit }.
        [one] { $repositories ->
                [missing] GitHub is watched through the app of { -cortexkit }.
               *[other] { $repositories ->
                        [one] { $watched } of { $repositories } repository is watched through the GitHub app of { -cortexkit }.
                       *[other] { $watched } of { $repositories } repositories is watched through the GitHub app of { -cortexkit }.
                    }
            }
       *[other] { $repositories ->
                [missing] GitHub is watched through the app of { -cortexkit }.
               *[other] { $repositories ->
                        [one] { $watched } of { $repositories } repository is watched through the GitHub app of { -cortexkit }.
                       *[other] { $watched } of { $repositories } repositories are watched through the GitHub app of { -cortexkit }.
                    }
            }
    }

# --- What is left to do after everything was brought back onto another computer

# { $servers } are the names of programs that the person had added as MCP servers. Their connection came back, but the command that starts them didn’t.
add_local_servers = { $computer ->
        [here] { $servers } ran on your old computer and can’t start on this computer yet.
        [unnamed] { $servers } ran on your old computer and can’t start on that computer yet.
       *[other] { $servers } ran on your old computer and can’t start on { $computer } yet.
    }
    .help = { $servers ->
        [one] Add it again under the same name, as an MCP server.
       *[other] Add them again under the same names, as MCP servers.
    }

# --- What “ck doctor” finds

catalog_unreadable = { -service-connections } can’t start, because the files with its services can’t be read.
    .help = Let { -cortexkit } put these files back.
    .command = ck setup plexus
# The list keeps an older backup from bringing back permissions that the person has revoked. Without it nobody knows which ones those are, so after an older
# database was restored the person has to look.
list_damaged = { -service-connections } can’t start, because its list of revoked permissions is damaged ({ $files }).
    .help = { $files ->
        [one] Move the damaged file out of { $folder }, then start { -service-connections } again. If you restored an older database, look through your permissions right after that: some that you revoked may count again.
       *[other] Move the damaged files out of { $folder }, then start { -service-connections } again. If you restored an older database, look through your permissions right after that: some that you revoked may count again.
    }

# The answer when somebody brings a backup back. It could be put together, but one of its files is broken.
damaged_backup = A file of this backup is damaged, so { -service-connections } brought nothing back.
    .help = Nothing here has changed. Choose another backup.
# --- Approval cards

# { $tool } is a tool’s name as the service has it, such as “Create issue”. { $plugin } is the plugin, such as Linear.
tool_on_plugin = { $tool } on { $plugin }
allow_tool_once = Allow { $tool } to run once on { $plugin } with what is shown here?
allow_tool_once_cut = Allow { $tool } to run once on { $plugin }? Not everything that will be sent is shown here, because it’s too long.
secret_is_hidden = Something that looks like a password or key will be sent. It’s only hidden here.
reads_only = This tool reads data from { $plugin } and changes nothing.
changes_data = This tool changes data in { $plugin }.
can_delete_data = This tool can delete or overwrite data in { $plugin }. That can’t always be undone.
# The service doesn’t mark this tool, so nobody knows whether it changes anything. It may only read.
may_change_data = { $plugin } doesn’t say whether this tool changes data.
# The service stopped the call and wants to know from the person whether it should go on.
service_asks_too = { $plugin } asks for your confirmation before it answers this.
action = Action
use_plugin_for = use “{ $plugin }” for { $tool }
effect = Effect
effect_reads = Reads only
effect_changes = Changes data
effect_deletes = Can delete data
# Beside “Effect”, for the same tool as may_change_data.
effect_unknown = Not known
allow_once = Allow once
do_not_allow = Don’t allow
# “This” is the tool of the card, with whatever it sends later, and not only what the card shows. The other languages say “use this tool”, so that nobody
# believes that they allow only what they see. That’s on purpose: the English stays as it is, because the recorded cards have to prove it.
# With { $where } it counts on this computer only. Without it the card says nothing about where.
always_allow_this = { $where ->
        [missing] Always allow { $fonso } to use this tool
       *[this_computer] Always allow { $fonso } to use this tool on this computer
    }
always_allow_this_fonso = { $where ->
        [missing] Always allow this Fonso to use this tool
       *[this_computer] Always allow this Fonso to use this tool on this computer
    }
# The same when the Fonso has no name, or when name and address together are too long. The question beside the button says which Fonso.
always_allow_this_fonsos_emails = { $where ->
        [missing] Always allow this Fonso to email { $address }
       *[this_computer] Always allow this Fonso to email { $address } on this computer
    }
# Above the values that go to the service.
will_send = Will send
what_it_sends = What it sends
tool_in_plugin = { $tool } in { $plugin }
# These three stand above what will be sent.
preview_is_cut = Not everything is shown here, only the first { $shown } of { $total }. All of it is sent.
unseen_characters = Characters that can’t be seen are shown as codes, such as \u202e.
sends_nothing = (nothing is sent)

# --- Approval card for an email

send_email_with = Send email with { $plugin }
send_this_email_with = Send this email with { $plugin }?
send = Send
do_not_send = Don’t send
always_allow_emails = { $where ->
        [missing] Always allow { $fonso } to email { $address }
       *[this_computer] Always allow { $fonso } to email { $address } on this computer
    }
# The signature below an email.
signature = Signature
none_added = None added
email = Email

# --- Card for more access at a service. It has a button to the service’s own page, and nothing on it allows anything.

needs_more_access = { $plugin } needs more access
needs_permission_at = { $plugin } needs permission at { $service }
needs_another_permission = { $plugin } needs another permission
wants_to_use_tool = { $fonso } wants to use “{ $tool }” in { $plugin }.
a_fonso_wants_tool = A Fonso wants to use “{ $tool }” in { $plugin }.
a_fonso_wants_plugin = A Fonso wants to use { $plugin }.
sign_in_lacks_it = The sign-in doesn’t allow that yet.
your_sign_in_lacks_it = Your { $service } sign-in doesn’t allow that yet.
# { $missing } are names of permissions as the service writes them on its page.
signed_in_without = You signed in at { $service }, but this isn’t ticked there yet: { $missing }.
signed_in_without_permissions = { $how ->
        [tick] You signed in at { $service }, but this isn’t ticked there yet: { WORDS($permissions, -plexus-permission) }.
       *[allow] You signed in at { $service }, but this isn’t allowed there yet: { WORDS($permissions, -plexus-permission) }.
    }
you_decide_there = You decide on { $service }’s own page, and only there a permission is added.
missing = Missing
missing_permissions = { WORDS($permissions, -plexus-permission) }
and_more = and { $count } more
counts_for = Counts for
every_fonso_with = Every Fonso that may use { $plugin }
on_that_page = On that page
tick_each_box = Tick the box for each permission; { $service } might not do it for you
choose_allow = Confirm it there
tick_the_missing = { $count ->
        [1] Tick the missing permission; { $service } might not do it for you
       *[other] Tick the { $count } missing permissions; { $service } might not do it for you
    }
tick_again = Tick “{ $missing }”, and again what you allowed before. The page may not remember it.
tick_all_again = Tick what is missing, and again what you allowed before. The page may not remember it.
also_waiting = Also waiting
waiting_fonsos = { $fonsos }
waiting_count = { $count ->
        [one] { $count } Fonso
       *[other] { $count } Fonsos
    }
add_permission = Add permission…
add_access = Add access…
not_now = Not now
do_not_ask_again = Don’t ask again
after_do_not_ask = “Don’t ask again” counts for every Fonso. No Fonso sees the tools that need this then, until you turn asking on again on the plugin’s page.

# --- Card for installing a plugin

# { $host } is a computer’s name on the internet, such as mcp.linear.app.
calls_service = Connects to { $host }
# { $profile } is a technical name, such as mcp.
sign_in_with = { $how ->
       *[oauth] You sign in on the service’s own page
        [api_key] Needs an API key of yours
        [none] Needs no sign-in
    }
server_tools_ask_first = Its tools are listed after you connect. Each one asks you first, unless the service says that it only reads.
server_tools_with_exceptions = Its tools are listed after you connect. Tools that change data ask you first. If the service says that they don’t delete or overwrite anything, these don’t ask: { $tools }.
sign_in_access = Sign-in access: { WORDS($permissions, -plexus-permission) }
sign_in_access_names = Sign-in access: { $names }
already_installed = { $plugin }: already installed, unchanged.
no_service_connection = Adds no service connection.
skill_has_scripts = The skill “{ $skill }” includes script files. They don’t run by themselves, but a Fonso can run them.
skills_have_scripts = These skills include script files: { $skills }. They don’t run by themselves, but a Fonso can run them.
which_fonsos_may_use = Which Fonsos may use { $plugins }?
which_fonsos_after_update = Which Fonsos may use { $plugins } after this update? Access ends for anyone not picked.
more_fonsos_may_use = Give more Fonsos access to { $plugin }?
keep_their_access = Fonsos that already use it keep their access.

# --- Rows on the page of the permissions

# A row has a heading and a line below it, and room for about two lines on a phone. Most rows say what a Fonso may do without asking the person, or what it
# may never do. “Without asking” has to stay: without it a row would only say that the Fonso has the plugin.
# { $plugin } is a plugin’s name, such as Mail. { $tool } is a tool’s name as the service has it, such as “Save note”. { $who } is the name of one Fonso.
# { $address } is where something goes, and { $place } says how far that reaches: “exact” is this address or website alone, “subdomains” is a website with
# everything below it, and “everyone_at” is each mailbox at a domain, so anyone who has an address there. No form may sound smaller than it is.
# The address is always where a tool call goes, never somebody on whose behalf it’s done. So the rows about tools name the destination, in every language.
# One tool call has one destination: with “subdomains” it’s the address or one of its subdomains, not all of them together.

# The line below the name of a plugin that this Fonso may use at all. Its tools can still ask.
row_can_use_plugin = Can use { $plugin }.
# A heading: the plugin, and the one tool that the row is about, as in “Mail: Save note”.
row_tool = { $plugin }: { $tool }
# The same heading when the row is about every tool of the plugin. It says “all tools”, as the line below it does.
row_all_tools = { $plugin }: All tools
# One Fonso may use this one tool without asking, wherever it goes.
row_may_use_tool = { $who } may use “{ $tool }” in { $plugin } without asking
# One Fonso may use this one tool without asking when it goes to this place, and only then.
row_may_use_tool_for = { $place ->
        [subdomains] { $who } may use “{ $tool }” in { $plugin } without asking when the destination is { $address } or one of its subdomains
        [everyone_at] { $who } may use “{ $tool }” in { $plugin } without asking when the destination is anyone at { $address }
       *[exact] { $who } may use “{ $tool }” in { $plugin } without asking when the destination is { $address }
    }
# One Fonso may use every tool of the plugin without asking, wherever it goes.
row_may_use_all = { $who } may use all tools in { $plugin } without asking
# One Fonso may use every tool of the plugin without asking when it goes to this place.
row_may_use_all_for = { $place ->
        [subdomains] { $who } may use all tools in { $plugin } without asking when the destination is { $address } or one of its subdomains
        [everyone_at] { $who } may use all tools in { $plugin } without asking when the destination is anyone at { $address }
       *[exact] { $who } may use all tools in { $plugin } without asking when the destination is { $address }
    }
# What one Fonso may do without asking. { $what } is an English verb out of the plugin’s own description, such as “send mail to” with the address behind it, or
# “save a draft” without one. It’s English in every language, so the others say “this” and set it apart. The address and its place come together or not at all.
# If one comes without the other, the row stays in the English that was sent, because then nobody knows how far it reaches. That’s why the choice by the address
# stands outside.
row_may_do = { $address ->
        [missing] { $who } may { $what } without asking
       *[other] { $place ->
                [missing] { $who } may { $what } without asking
                [subdomains] { $who } may { $what } { $address } and its subdomains without asking
                [everyone_at] { $who } may { $what } anyone at { $address } without asking
               *[exact] { $who } may { $what } { $address } without asking
            }
    }
# One Fonso may not use this one tool, wherever it goes.
row_may_not_use_tool = { $who } may not use “{ $tool }” in { $plugin }
# One Fonso may not use this one tool when it goes to this place, and only then.
row_may_not_use_tool_for = { $place ->
        [subdomains] { $who } may not use “{ $tool }” in { $plugin } when the destination is { $address } or one of its subdomains
        [everyone_at] { $who } may not use “{ $tool }” in { $plugin } when the destination is anyone at { $address }
       *[exact] { $who } may not use “{ $tool }” in { $plugin } when the destination is { $address }
    }
# One Fonso may not use any tool of the plugin, wherever it goes.
row_may_not_use_all = { $who } may not use any tool in { $plugin }
# One Fonso may not use any tool of the plugin when it goes to this place.
row_may_not_use_all_for = { $place ->
        [subdomains] { $who } may not use any tool in { $plugin } when the destination is { $address } or one of its subdomains
        [everyone_at] { $who } may not use any tool in { $plugin } when the destination is anyone at { $address }
       *[exact] { $who } may not use any tool in { $plugin } when the destination is { $address }
    }
# The same as row_may_do for what one Fonso may not do.
row_may_not_do = { $address ->
        [missing] { $who } may not { $what }
       *[other] { $place ->
                [missing] { $who } may not { $what }
                [subdomains] { $who } may not { $what } { $address } and its subdomains
                [everyone_at] { $who } may not { $what } anyone at { $address }
               *[exact] { $who } may not { $what } { $address }
            }
    }
# Every Fonso may use this one tool without asking, wherever it goes.
row_may_use_tool_any = Any Fonso may use “{ $tool }” in { $plugin } without asking
# Every Fonso may use this one tool without asking when it goes to this place, and only then.
row_may_use_tool_for_any = { $place ->
        [subdomains] Any Fonso may use “{ $tool }” in { $plugin } without asking when the destination is { $address } or one of its subdomains
        [everyone_at] Any Fonso may use “{ $tool }” in { $plugin } without asking when the destination is anyone at { $address }
       *[exact] Any Fonso may use “{ $tool }” in { $plugin } without asking when the destination is { $address }
    }
# Every Fonso may use every tool of the plugin without asking, wherever it goes.
row_may_use_all_any = Any Fonso may use all tools in { $plugin } without asking
# Every Fonso may use every tool of the plugin without asking when it goes to this place.
row_may_use_all_for_any = { $place ->
        [subdomains] Any Fonso may use all tools in { $plugin } without asking when the destination is { $address } or one of its subdomains
        [everyone_at] Any Fonso may use all tools in { $plugin } without asking when the destination is anyone at { $address }
       *[exact] Any Fonso may use all tools in { $plugin } without asking when the destination is { $address }
    }
# The same as row_may_do for every Fonso.
row_may_do_any = { $address ->
        [missing] Any Fonso may { $what } without asking
       *[other] { $place ->
                [missing] Any Fonso may { $what } without asking
                [subdomains] Any Fonso may { $what } { $address } and its subdomains without asking
                [everyone_at] Any Fonso may { $what } anyone at { $address } without asking
               *[exact] Any Fonso may { $what } { $address } without asking
            }
    }
# No Fonso at all may use this one tool.
row_may_not_use_tool_any = No Fonso may use “{ $tool }” in { $plugin }
# No Fonso at all may use this one tool when it goes to this place, and only then.
row_may_not_use_tool_for_any = { $place ->
        [subdomains] No Fonso may use “{ $tool }” in { $plugin } when the destination is { $address } or one of its subdomains
        [everyone_at] No Fonso may use “{ $tool }” in { $plugin } when the destination is anyone at { $address }
       *[exact] No Fonso may use “{ $tool }” in { $plugin } when the destination is { $address }
    }
# No Fonso at all may use any tool of the plugin.
row_may_not_use_all_any = No Fonso may use any tool in { $plugin }
# No Fonso at all may use any tool of the plugin when it goes to this place.
row_may_not_use_all_for_any = { $place ->
        [subdomains] No Fonso may use any tool in { $plugin } when the destination is { $address } or one of its subdomains
        [everyone_at] No Fonso may use any tool in { $plugin } when the destination is anyone at { $address }
       *[exact] No Fonso may use any tool in { $plugin } when the destination is { $address }
    }
# The same as row_may_do for what no Fonso at all may do.
row_may_not_do_any = { $address ->
        [missing] No Fonso may { $what }
       *[other] { $place ->
                [missing] No Fonso may { $what }
                [subdomains] No Fonso may { $what } { $address } and its subdomains
                [everyone_at] No Fonso may { $what } anyone at { $address }
               *[exact] No Fonso may { $what } { $address }
            }
    }
# Tool calls that don’t come from a Fonso may use this one tool without asking, wherever it goes.
# It’s always “tool calls”, because “calls” alone could be phone calls.
row_may_use_tool_no_fonso = Tool calls without a Fonso may use “{ $tool }” in { $plugin } without asking
# Tool calls that don’t come from a Fonso may use this one tool without asking when it goes to this place, and only then.
row_may_use_tool_for_no_fonso = { $place ->
        [subdomains] Tool calls without a Fonso may use “{ $tool }” in { $plugin } without asking when the destination is { $address } or one of its subdomains
        [everyone_at] Tool calls without a Fonso may use “{ $tool }” in { $plugin } without asking when the destination is anyone at { $address }
       *[exact] Tool calls without a Fonso may use “{ $tool }” in { $plugin } without asking when the destination is { $address }
    }
# Tool calls that don’t come from a Fonso may use every tool of the plugin without asking, wherever it goes.
row_may_use_all_no_fonso = Tool calls without a Fonso may use all tools in { $plugin } without asking
# Tool calls that don’t come from a Fonso may use every tool of the plugin without asking when it goes to this place.
row_may_use_all_for_no_fonso = { $place ->
        [subdomains] Tool calls without a Fonso may use all tools in { $plugin } without asking when the destination is { $address } or one of its subdomains
        [everyone_at] Tool calls without a Fonso may use all tools in { $plugin } without asking when the destination is anyone at { $address }
       *[exact] Tool calls without a Fonso may use all tools in { $plugin } without asking when the destination is { $address }
    }
# The same as row_may_do for tool calls that don’t come from a Fonso.
row_may_do_no_fonso = { $address ->
        [missing] Tool calls without a Fonso may { $what } without asking
       *[other] { $place ->
                [missing] Tool calls without a Fonso may { $what } without asking
                [subdomains] Tool calls without a Fonso may { $what } { $address } and its subdomains without asking
                [everyone_at] Tool calls without a Fonso may { $what } anyone at { $address } without asking
               *[exact] Tool calls without a Fonso may { $what } { $address } without asking
            }
    }
# Tool calls that don’t come from a Fonso may not use this one tool, wherever it goes.
row_may_not_use_tool_no_fonso = Tool calls without a Fonso may not use “{ $tool }” in { $plugin }
# Tool calls that don’t come from a Fonso may not use this one tool when it goes to this place, and only then.
row_may_not_use_tool_for_no_fonso = { $place ->
        [subdomains] Tool calls without a Fonso may not use “{ $tool }” in { $plugin } when the destination is { $address } or one of its subdomains
        [everyone_at] Tool calls without a Fonso may not use “{ $tool }” in { $plugin } when the destination is anyone at { $address }
       *[exact] Tool calls without a Fonso may not use “{ $tool }” in { $plugin } when the destination is { $address }
    }
# Tool calls that don’t come from a Fonso may not use any tool of the plugin, wherever it goes.
row_may_not_use_all_no_fonso = Tool calls without a Fonso may not use any tool in { $plugin }
# Tool calls that don’t come from a Fonso may not use any tool of the plugin when it goes to this place.
row_may_not_use_all_for_no_fonso = { $place ->
        [subdomains] Tool calls without a Fonso may not use any tool in { $plugin } when the destination is { $address } or one of its subdomains
        [everyone_at] Tool calls without a Fonso may not use any tool in { $plugin } when the destination is anyone at { $address }
       *[exact] Tool calls without a Fonso may not use any tool in { $plugin } when the destination is { $address }
    }
# The same as row_may_do for what tool calls that don’t come from a Fonso may not do.
row_may_not_do_no_fonso = { $address ->
        [missing] Tool calls without a Fonso may not { $what }
       *[other] { $place ->
                [missing] Tool calls without a Fonso may not { $what }
                [subdomains] Tool calls without a Fonso may not { $what } { $address } and its subdomains
                [everyone_at] Tool calls without a Fonso may not { $what } anyone at { $address }
               *[exact] Tool calls without a Fonso may not { $what } { $address }
            }
    }
# The line below a mail plugin. { $from } is the person’s own address, from which the email goes. { $place } says who gets it: “exact” is one address,
# “everyone_at” is anyone with an address at this domain, and “anyone” is everybody. Only “anyone” comes without an address. If the address is missing
# otherwise, the sentence says so.
row_may_email = { $place ->
        [exact] { $address ->
                [missing] { $who } may send email from { $from } to one address that isn’t shown here, without asking
               *[other] { $who } may send email from { $from } to { $address } without asking
            }
        [everyone_at] { $address ->
                [missing] { $who } may send email from { $from } to anyone at one domain that isn’t shown here, without asking
               *[other] { $who } may send email from { $from } to anyone at { $address } without asking
            }
       *[anyone] { $who } may send email from { $from } to anyone without asking
    }
# The same for what the Fonso may not do. “Anyone” means that no email at all goes out from this address.
row_may_not_email = { $place ->
        [exact] { $address ->
                [missing] { $who } may not send email from { $from } to one address that isn’t shown here
               *[other] { $who } may not send email from { $from } to { $address }
            }
        [everyone_at] { $address ->
                [missing] { $who } may not send email from { $from } to anyone at one domain that isn’t shown here
               *[other] { $who } may not send email from { $from } to anyone at { $address }
            }
       *[anyone] { $who } may not send email from { $from } to anyone
    }
# A heading for all connections that have the same label, a short word such as “github”. The label is no name of one connection.
row_connections = { $label } connections
# The line below that heading. { $actions } counts the different actions that may be used, not how often.
row_label_use = { $actions ->
        [one] { $connections ->
                [one] Can use { $actions } action on { $connections } connection.
               *[other] Can use { $actions } action on { $connections } connections.
            }
       *[other] { $connections ->
                [one] Can use { $actions } actions on { $connections } connection.
               *[other] Can use { $actions } actions on { $connections } connections.
            }
    }
# The same for looking whether something is new at these connections.
row_label_check = { $connections ->
        [one] Can check { $connections } connection for changes.
       *[other] Can check { $connections } connections for changes.
    }
# The same for reading what has happened at these connections.
row_label_events = { $connections ->
        [one] Can read what happened on { $connections } connection.
       *[other] Can read what happened on { $connections } connections.
    }
# A heading: searching the web is a permission of its own.
row_web_search = Web search
# A heading: searching the public code on GitHub.
row_code_search = GitHub code search
# The line below “Web search”.
row_can_search_web = Can search the web.
# The line below “GitHub code search”.
row_can_search_code = Can search public code on GitHub.
# This one and the next seven stand alone under the name of a search or a plugin. They say what a Fonso on another of the person’s computers may do, or never
# may. They are abilities and no orders. So what is never allowed begins with “May never”, and the other languages say “may” for what is allowed, too.
# This one: it may search the web.
row_paired_search_web = search the web
# It may search the public code on GitHub.
row_paired_search_code = search public code
# It may read with the plugin.
row_paired_read = read from { $plugin }
# It may change something with the plugin. The words leave open what, so none of them says only “edit”.
row_paired_change = make changes in { $plugin }
# It may never search the web.
row_paired_never_search_web = May never search the web
# It may never search the public code on GitHub.
row_paired_never_search_code = May never search public code
# It may never read with the plugin.
row_paired_never_read = May never read from { $plugin }
# It may never change something with the plugin.
row_paired_never_change = May never make changes in { $plugin }
# A heading. { $bot } is the name of a GitHub bot as GitHub shows it, such as “robin[bot]”. The Fonso writes there under this name.
row_bot_speak_heading = Speak as { $bot }
# The line below it when the bot has no repository at the moment. Nothing is broken.
row_bot_speak = { $bot } can comment, review, react, edit, close and reopen issues and pull requests. It has no repository at the moment.
# The same heading with the repositories where it counts, such as example/shop.
row_bot_speak_on_heading = Speak as { $bot } on { $repositories }
# The same line with the repositories where it counts.
row_bot_speak_on = { $bot } can comment, review, react, edit, close and reopen issues and pull requests on { $repositories }.
# A heading: it says “create”, because “open issues” could also be the issues that aren’t closed yet.
row_bot_issues_heading = Create issues as { $bot }
# The line below it when the bot has no repository at the moment.
row_bot_issues = { $bot } can open new issues. It has no repository at the moment.
# The same line with the repositories where it counts.
row_bot_issues_on = { $bot } can open new issues on { $repositories }.
# A heading: here, too, “create” and not “open”.
row_bot_pull_requests_heading = Create pull requests as { $bot }
# The line below it when the bot has no repository at the moment.
row_bot_pull_requests = { $bot } can open new pull requests. It has no repository at the moment.
# The same line with the repositories where it counts.
row_bot_pull_requests_on = { $bot } can open new pull requests on { $repositories }.
# The line below the name of the bot that reads and reacts at GitHub for the automations. It says what is allowed and is no order.
row_bot_default = Can read issues and comments, and add reactions, as { $bot }
# Beside a permission that counts on all of the person’s computers, while one of them is still getting the newest list from the others. Nothing is wrong: the
# permission doesn’t count there yet, and until then the person is asked.
row_catching_up = { $computer ->
        [here] Doesn’t count yet: this computer is still catching up with your other computers. Until then, you’re asked.
        [unnamed] Doesn’t count yet: that computer is still catching up with your other computers. Until then, you’re asked.
       *[other] Doesn’t count yet: { $computer } is still catching up with your other computers. Until then, you’re asked.
    }
# A backup would take the place of data that a Fonso living here now has made since. Bringing it back was refused, and nothing changed.
fonso_not_made_here = { $computer ->
        [here] A Fonso that lives on this computer now would lose newer data with this backup, so nothing was changed.
        [unnamed] A Fonso that lives on that computer now would lose newer data with this backup, so nothing was changed.
       *[other] A Fonso that lives on { $computer } now would lose newer data with this backup, so nothing was changed.
    }
    .help = Bring the backup back on another computer, or move this Fonso to another computer first.
# Only in the first seconds after a start.
mail_limits_unknown = { -service-connections } has just started and doesn’t know yet which mail this Fonso may use.
    .help = Try again in a moment.

# --- The questions of “Verify it’s you”

# The first form continues “CortexKit is trying to …”, and an app shows it on a phone. `.alone` is the question for Windows and Linux.
# The service sends the first form in English, and it’s compared letter for letter. Changing a word here makes the question stay in English.

ask_let_use_plugin = let { $fonso } use { $plugin }
    .alone = Let { $fonso } use { $plugin }?

ask_stop_plugin = stop { $fonso } using { $plugin }
    .alone = Stop { $fonso } using { $plugin }?

ask_let_use_tool = let { $fonso } use the tool { $tool } in { $plugin } without asking
    .alone = Let { $fonso } use the tool { $tool } in { $plugin } without asking?

ask_let_email = let { $fonso } email { $address } with { $plugin } without asking
    .alone = Let { $fonso } email { $address } with { $plugin } without asking?

ask_let_all_use_tool = let every Fonso that uses { $plugin } run { $tool } without asking
    .alone = Let every Fonso that uses { $plugin } run { $tool } without asking?

ask_let_all_read = let every Fonso that uses { $plugin } read with it without asking. Changes still ask you first
    .alone = Let every Fonso that uses { $plugin } read with it without asking? Changes still ask you first.

ask_unblock_tool = stop blocking { $tool } in { $plugin }. It asks you first then, unless you always allowed it
    .alone = Stop blocking { $tool } in { $plugin }? It asks you first then, unless you always allowed it.

# { $plugin } is the name that the person gave it, { $place } its web address.
ask_add_server = add the MCP server “{ $plugin }” ({ $place }). No Fonso may use it yet
    .alone = Add the MCP server “{ $plugin }” ({ $place })? No Fonso may use it yet.

ask_add_server_for = add the MCP server “{ $plugin }” ({ $place }) for { $fonsos }
    .alone = Add the MCP server “{ $plugin }” ({ $place }) for { $fonsos }?

# { $command } is its command line, as it runs.
ask_let_use_program = let { $fonsos } use the local program “{ $plugin }” ({ $command })
    .alone = Let { $fonsos } use the local program “{ $plugin }” ({ $command })?

ask_accept_program = accept the changed local program “{ $plugin }” ({ $command })
    .alone = Accept the changed local program “{ $plugin }” ({ $command })?

ask_accept_program_for = accept the changed local program “{ $plugin }” ({ $command }) for { $fonsos }
    .alone = Accept the changed local program “{ $plugin }” ({ $command }) for { $fonsos }?

ask_accept_program_and_tools = accept the changed local program “{ $plugin }” ({ $command }) and approve { $count ->
        [one] { $count } tool
       *[other] { $count } tools
    }
    .alone = Accept the changed local program “{ $plugin }” ({ $command }) and approve { $count ->
        [one] { $count } tool
       *[other] { $count } tools
    }?

# “tool” or “tools” by how many names { $tools } has.
ask_approve_tools = approve { $tools ->
        [one] the tool { $tools }
       *[other] the tools { $tools }
    } in “{ $plugin }”
    .alone = Approve { $tools ->
        [one] the tool { $tools }
       *[other] the tools { $tools }
    } in “{ $plugin }”?

ask_turn_on_tool = turn the tool { $tool } in { $plugin } on again
    .alone = Turn the tool { $tool } in { $plugin } on again?

ask_mark_read = mark the tool { $tool } in { $plugin } as one that only reads. It doesn’t ask first then
    .alone = Mark the tool { $tool } in { $plugin } as one that only reads? It doesn’t ask first then.

ask_turn_on_and_mark_read = turn the tool { $tool } in { $plugin } on again and mark it as one that only reads
    .alone = Turn the tool { $tool } in { $plugin } on again and mark it as one that only reads?

ask_remove_server = remove the MCP server “{ $plugin }” and everything that was permitted for it
    .alone = Remove the MCP server “{ $plugin }” and everything that was permitted for it?

# An “Always allow” ends. The Fonso asks first again.
ask_take_back_tool = take back that { $fonso } may use the tool { $tool } in { $plugin } without asking
    .alone = Take back that { $fonso } may use the tool { $tool } in { $plugin } without asking?

ask_take_back_email = take back that { $fonso } may email { $address } without asking
    .alone = Take back that { $fonso } may email { $address } without asking?

# A “Don’t allow” ends. Don’t say whether the Fonso asks first then: that depends on other settings.
ask_lift_deny = let { $fonso } use the tool { $tool } in { $plugin } again. You had forbidden it
    .alone = Let { $fonso } use the tool { $tool } in { $plugin } again? You had forbidden it.

ask_lift_deny_email = let { $fonso } email { $address } again. You had forbidden it
    .alone = Let { $fonso } email { $address } again? You had forbidden it.

ask_remove_unreadable = remove a permission that { -service-connections } couldn’t read
    .alone = Remove a permission that { -service-connections } couldn’t read?
