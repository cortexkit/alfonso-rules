### The page “Bot links” of a Fonso. A Fonso is an AI partner of the person. It can have bots of its own on GitHub, Slack, Discord and Telegram: an account there with the Fonso’s name that other people can write to. $fonso: the Fonso’s name, such as “Clio”. $service: “Slack”, “Discord” or “Telegram”, the same in every language. $computer: the name of one of the person’s computers, such as “studio”. “Alfonso” is the app. Some sentences protect the person: who can write to the Fonso, for which Fonsos somebody is allowed, and what goes and what stays. They have to say exactly what the English says. Words of other companies’ pages, such as “New Application”, stay English and in quotation marks, because those pages may be in English.

## The page.

# The title of the page, and its name in the list of a Fonso’s pages.
title = Bot links
# The heading above the services on which the Fonso has no bot yet.
not_linked = Not linked yet
# The last line of the page. A plugin works with the person’s own account.
below = A bot has a name of its own. With a plugin, { $fonso } works in your name.
# In the place of services that can’t be read. Never say that there is no bot: nobody knows.
silent_chats = Slack, Discord and Telegram can’t be read right now.
# The same for one of them. $place: a service, or “GitHub”.
silent_one = { $place } can’t be read right now.
# Something came that only a newer version of the app can show.
newer = Something here needs a newer Alfonso.

## Under “Not linked yet”, in the row of a service.

# What a bot there would do. No final full stop, except where the English has one.
offer_github = { $fonso } can write there under its own name.
# A key of the person is saved on the computer, and the Fonso writes on GitHub with it.
offer_github_as_you = Writes as you
offer_slack = { $fonso } answers in your workspace when somebody mentions it
offer_discord = { $fonso } answers on a server when somebody mentions it
offer_telegram = { $fonso } answers when you write to its bot
# Below it on a phone, or on a computer on which the Fonso doesn’t live.
set_up_there = { $computer ->
    [unnamed] Set it up in Alfonso on its own computer.
   *[other] Set it up in Alfonso on { $computer }.
}
# The Credential Vault is a part of CortexKit that keeps the tokens.
vault_silent = The { -credential-vault } doesn’t answer right now.

## The row of a bot on GitHub. One sentence each, without a final full stop.

# $login: the bot’s name on GitHub, such as clio-orchard.
writes_as = { $count ->
    [one] Writes as { $login } in { $count } repository
   *[other] Writes as { $login } in { $count } repositories
}
# GitHub’s notices about new comments don’t arrive.
writes_unheard = Writes as { $login }, but doesn’t hear about new comments yet
# The request that allows it to write waits for the person.
waits_for_answer = Its bot waits for your answer
being_set_up = Its bot is being set up
unfinished = Its bot isn’t finished
# None of its repositories is in one of the Fonso’s projects.
nowhere_to_write = { $login } can’t write anywhere yet
switched_off = Its bot is switched off
# The Fonso moves to another computer right now.
moves = Its bot moves along with { $fonso }
# The bot is in a state that this version of the app doesn’t know.
needs_newer = Needs a newer Alfonso to show its state

## The row of a bot in a chat, when it’s connected. Without a final full stop.

# $workspace: the name of a workspace in Slack, such as “Orchard”.
in_workspace = { $fonso } in the { $workspace } workspace
in_your_workspace = { $fonso } in your workspace
on_servers = { $count ->
    [one] On { $count } server
   *[other] On { $count } servers
}
connected = Connected
# $bot: the bot’s name on Telegram, such as @clio_orders_bot. Who can write to it, and nobody else can.
only_you = { $bot } · only you can write to it
# $count: how many others are allowed.
you_and = { $count ->
    [one] { $bot } · you and { $count } person can write to it
   *[other] { $bot } · you and { $count } people can write to it
}
# The bot doesn’t know yet which account is the person’s, so nobody can write to it, not even the person.
nobody = { $bot } · nobody can write to it yet
# The same, but others are allowed already.
others = { $count ->
    [one] { $bot } · { $count } person can write to it
   *[other] { $bot } · { $count } people can write to it
}

## The sentence of a bot that isn’t connected, or that needs the person. Here “it” is the bot.

starting = It’s being connected
reconnecting = The connection to { $service } broke off. It’s being connected again.
service_unreachable = { $service } can’t be reached right now. The bot connects by itself as soon as it can.
bot_vault_silent = The { -credential-vault } doesn’t answer right now. The bot connects by itself as soon as it does.
connected_elsewhere = Another program uses the same token. Once that one ends, the bot connects by itself.
# Only on Discord.
not_in_a_server = It isn’t on a server yet
# Somebody who manages the workspace has to say yes, or the person has to finish it in the browser.
approval_in_slack = Slack still has to install it
# “Message Content Intent” is a switch on Discord’s page, in English.
message_content_off = Discord doesn’t let it read messages yet. Switch on “Message Content Intent” on the page of the bot.
# The connection broke off while Slack made the app, so nobody knows whether it’s there.
create_unknown = Slack may have made the app already. Look for it in Slack and delete it there. Then remove this bot and connect it again.
token_refused = { $service } doesn’t take its token any more. Remove the bot and connect it again.
token_missing = Its token isn’t in your vault any more. Remove the bot and connect it again.
fonso_gone = Its Fonso isn’t here any more.
# The app that carries the bot in Slack. Somebody deleted it there, so the bot can’t come back.
app_deleted = Its app in Slack was deleted. Remove the bot and connect it again.
# The bot isn’t running any more, and nobody knows why. It may come back, for example when its computer starts again.
bot_stopped = It isn’t running any more. If it doesn’t start again by itself, remove the bot and connect it again.
# A short line in the row of a bot, without a final full stop. The bot came back with a backup, and nothing starts it but the person.
off_since_restore = Switched off since the restore
# The same on the page of the bot, above the button “Switch on”. “The old computer” is the one from which the backup was made. It may still run the same bot, and then both computers would answer people. So say exactly that the old computer must not use the bot any more, and that this has to be sure first. “It” is always the bot, never a computer.
came_back = It came back from your backup and is switched off. Before you switch it on, make sure that the old computer doesn’t use it any more.

## At the end of a row, in the color of a warning. Short, without a final full stop.

# The bot doesn’t know yet which account is the person’s.
show_its_you = Show that it’s you
# Somebody has written to the Fonso and isn’t allowed yet.
people_wait = { $count ->
    [one] { $count } person waits for your yes
   *[other] { $count } people wait for your yes
}
answer_waits = Waits for your answer
# At the end of the line that leads to this page from a page about the Fonso, so “its” is the Fonso’s. Bots that came back with a backup are switched off. $count: how many. Only the form for exactly one names the service.
bots_off = { $count ->
    [1] Its { $service } bot is switched off
   *[other] { $count } bots are switched off
}

## The page behind a bot.

# The heading above the people.
who_can_write = Who can write to { $fonso } on { $service }
# In the place of the people, or above those who wait.
nobody_yet = Nobody can write to { $fonso } there yet.
# A setting says so, and then the list of the allowed people doesn’t count.
only_you_ask = Only you can ask { $fonso } right now, whoever is allowed here.
# The person in the list of people. $name: their name in the service, such as “Ada”.
name_you = { $name }, you
# The same when the service gives no name that can be shown.
unnamed_you = You
# Somebody who is allowed and whose name can’t be shown, mostly because it has only signs that nobody can see.
unnamed_person = Somebody without a visible name
# The same inside a sentence.
unnamed_person_within = somebody without a visible name
# Somebody who waits or is ignored and has no name that can be shown. Slack sends the name a moment after the message. A handle can stand before it, as in “@sam_o · Somebody on Slack”.
somebody_on = Somebody on { $service }
# Somebody whom the person doesn’t know yet. The handle stands first, because a name can be anything and only the handle belongs to one account. $handle: such as “@sam_o”. $name: such as “Sam Ortiz”.
handle_and_name = { $handle } · { $name }
# Below the person: a message there starts work, but it’s never a yes to an approval, because others could write in the person’s name.
counts_as_yours = { $fonso } takes what you write there as work from you. Your yes counts only in Alfonso.
# The same when it doesn’t count as that.
sees_its_you = { $fonso } sees that they’re from you.
# Below somebody else. $at: only the day, such as “28 December”.
allowed_since = Allowed since { DAY($at) }
allowed = Allowed
# They can also write to Fonsos that get a bot on this service later.
allowed_all_since = Allowed for all your Fonsos since { DAY($at) }
allowed_all = Allowed for all your Fonsos
wrote_today = Wrote to { $fonso } today and waits
wrote_yesterday = Wrote to { $fonso } yesterday and waits
wrote_on = Wrote to { $fonso } on { DAY($at) } and waits
wrote = Wrote to { $fonso } and waits
ignored = Ignored
# A warning below somebody from outside of the person’s company.
other_workspace = From another company’s Slack
# A warning below somebody who waits and has only a name, which everybody can choose.
name_is_free = Anybody can take this name.
# A line that opens the ignored people.
ignored_people = { $count ->
    [one] { $count } person is ignored
   *[other] { $count } people are ignored
}
# Below the people. The sentence in quotation marks is exactly what the bot answers, always in English. In other languages, say what it means without quotation marks.
everybody_else = { $fonso } answers everybody else: “Only people that my owner allows can ask me.” What needs your approval is never answered on { $service }, only in Alfonso.

## The page behind the bot on GitHub.

# The request isn’t there yet, so there’s no button.
request_comes = The request comes in a moment.
# On a phone, or on a computer on which the Fonso doesn’t live.
go_on_there = { $computer ->
    [unnamed] Go on in Alfonso on its own computer.
   *[other] Go on in Alfonso on { $computer }.
}
choose_there = { $computer ->
    [unnamed] Choose repositories in Alfonso on its own computer.
   *[other] Choose repositories in Alfonso on { $computer }.
}
# A repository that the bot can’t have, and why. $repository: such as example-org/alpha.
refused_declined = { $repository }: You didn’t allow it.
refused_other_fonso = { $repository }: Another Fonso has it.
# The request waited too long.
refused_expired = { $repository }: Nobody answered the request in time.
# It won’t be asked for again.
refused_for_good = { $repository }: It can’t be allowed any more.
refused_now = { $repository }: It can’t be allowed right now.

## Buttons. Three dots mean that something else comes first, such as a question or a page.

connect_open = Connect…
connect = Connect
open_github = Open on GitHub
open_service = Open { $service }
# BotFather is the account in Telegram that makes bots.
open_botfather = Open BotFather
choose_server = Choose a server
go_on_in_slack = Go on in Slack
show_request = Show the request
go_on = Continue…
choose_repositories = Choose repositories…
# Starts a bot that is switched off. The app checks who it is before that.
switch_on = Switch on
# The person shows the bot which account is theirs.
this_is_me = This is me
# This account isn’t the person’s. First it opens the question, and then it’s the yes.
not_me_open = Not me…
not_me = Not me
allow_for = Allow for { $fonso }
allow_for_all = Allow for all my Fonsos on { $service }
ignore = Ignore
remove = Remove
remove_open = Remove…
remove_bot_open = Remove this bot…
stop_open = Stop setting up…
stop = Stop
# Opens the list of the person’s other Fonsos.
give_open = Give it to another Fonso…
# $other: the name of the other Fonso.
give_to = Give it to { $other }
cancel = Cancel
# For a screen reader: the app’s sign for the check on a button.
verify = Verify it’s you

## The page that connects a bot. Each step has a title and mostly a line below it.

connect_title = Connect { $service }
make_telegram = Make a bot in Telegram
# “/newbot” is a command that has to be typed like this.
make_telegram_how = Write “/newbot” to BotFather there and give it a name. It answers with a token.
make_discord = Make a bot at Discord
make_discord_how = Press “New Application” and give it a name. Under “Bot”, switch on “Message Content Intent”, then press “Reset Token”.
make_slack = Make the app in Slack
make_slack_how = Everything is filled in there. Press “Create”, then “Install to Workspace”.
# Below that, only on a phone. It can be done on a phone, too.
easier_on_a_computer = This is easier on a computer.
paste_token = Paste the token
paste_token_how = It’s kept in your vault. No Fonso can read it.
paste_tokens = Paste the three tokens
paste_tokens_how = They’re kept in your vault. No Fonso can read them.
# The names of the three fields for Slack, and below each where the token stands on Slack’s page.
user_token = User token
user_token_where = Under “OAuth & Permissions”, as “User OAuth Token”. It begins with xoxp-.
bot_token = Bot token
bot_token_where = Under “OAuth & Permissions”, as “Bot User OAuth Token”. It begins with xoxb-.
app_token = App token
app_token_where = You make this one yourself: under “Basic Information”, go to “App-Level Tokens”, press “Generate Token and Scopes” and add “connections:write”. It begins with xapp-.
choose_server_how = { $fonso } answers there when somebody mentions it.
# $workspace: the name of the workspace in Slack.
own_bot = Give { $fonso } its own bot in the { $workspace } workspace
own_bot_unnamed = Give { $fonso } its own bot in your workspace
show_me = Show that it’s you
show_me_telegram = Alfonso opens the chat with { $fonso } in Telegram, and you press Start there. From then on { $fonso } knows your messages.
show_me_code = Write this code to { $fonso } on { $service }, in a direct message.
# Below the code. The time counts down.
code_until = It’s good for { COUNTDOWN($until) }.
# Once it’s done. $who: the account, such as @alice, or its name. If it’s somebody else’s, the person has to see that here.
now_you = From now on this is you: { $who }
# Slack doesn’t take the tokens that the person has pasted once for the whole workspace.
workspace_refused = Slack doesn’t take the tokens of your workspace any more. Paste new ones.

## Questions. Each has a title, a text and two buttons.

remove_bot_title = Remove { $fonso }’s bot on { $service }?
remove_from_slack = It leaves Slack, and its token is deleted. People there can’t write to { $fonso } any more.
# On Telegram and Discord.
remove_from_other = Its token is deleted on all your computers. People there can’t write to { $fonso } any more. The bot itself stays at { $service } until you delete it there.
# Nobody knows whether Slack has made the app.
remove_unclear = People there can’t write to { $fonso } any more. If Slack has made the app already, it stays there until you delete it.
# For a bot that came back with a backup and is switched off. The person has restored a backup on a new computer and may still have the old one running. This removes only what the new one has of the bot, and nothing at the service. So never say that nobody can write to the Fonso any more. $computer: the new computer, on which the Fonso lives now, never the old one. “It” is the bot.
remove_restored_slack = { $computer ->
    [here] The bot is removed only from this computer. If the old computer still uses it, the bot goes on answering from there.
    [unnamed] The bot is removed only from the Fonso’s computer. If the old computer still uses it, the bot goes on answering from there.
   *[other] The bot is removed only from { $computer }. If the old computer still uses it, the bot goes on answering from there.
}
# The same on Telegram and Discord. The token stays, because the computers of an account share it. “Sign-ins & keys” is a page of the app. Use its name in this language.
remove_restored_other = { $computer ->
    [here] The bot is removed only from this computer. If the old computer still uses it, the bot goes on answering from there. Its token stays under “Sign-ins & keys”.
    [unnamed] The bot is removed only from the Fonso’s computer. If the old computer still uses it, the bot goes on answering from there. Its token stays under “Sign-ins & keys”.
   *[other] The bot is removed only from { $computer }. If the old computer still uses it, the bot goes on answering from there. Its token stays under “Sign-ins & keys”.
}
stop_title = Stop setting up { $fonso }’s bot on { $service }?
stop_in_slack = It leaves Slack, and its token is deleted.
stop_in_other = Its token is deleted on all your computers. The bot itself stays at { $service } until you delete it there.
not_me_title = Is this { $service } account not yours?
# What has been started isn’t stopped by this. Never say that nothing runs any more.
not_me_text = None of your Fonsos on { $service } will recognize your messages as yours, until you show again that it’s you. What a Fonso has already started goes on.
# $who: somebody’s handle and name, such as “@sam_o · Sam Ortiz”.
allow_all_title = Allow for all your Fonsos on { $service }?
allow_all_text = { $who } can then give work to every Fonso of yours that has a bot on { $service }, also to ones that get a bot later.
# Somebody who is allowed for all Fonsos, now and later, loses this one.
remove_of_all_title = Stop { $who } from writing to { $fonso }?
remove_of_all_text = { $who } can still write to your other Fonsos that have a bot on { $service } now, but not to ones that get a bot later.
give_title = Give { $fonso }’s bot on { $service } to { $other }?
give_text = People who are allowed only for { $fonso } can’t write to { $other } until you allow them again.

## After a press.

# A press that surely never left the phone, for example because there was no connection. The page shows which computer it’s about.
not_sent = That didn’t reach the computer, so nothing has changed.
no_answer = No answer came. This is how it stands now.
# After somebody was taken away. Never say that nothing runs any more.
started_goes_on = What a Fonso has already started goes on.
# In the row of somebody who was taken away. What the service has stored about them couldn’t be deleted yet.
erase_pending = Can’t write to { $fonso } any more. What’s stored about { $who } is deleted as soon as possible.
# The same for the account that was the person’s.
erase_pending_all = Can’t write to your Fonsos on { $service } any more. What’s stored about { $who } is deleted as soon as possible.
# “Sign-ins & keys” is a page of the app. Use its name in this language.
bot_gone_token_left = The bot is gone. Its token is still in Sign-ins & keys.
# The service refused a token, and it couldn’t be taken out of the vault again.
token_stays = The token that wasn’t taken is still in Sign-ins & keys.
token_may_stay = The token that wasn’t taken may still be in Sign-ins & keys.

## On the page “Sign-ins & keys”, above the button that deletes a saved key. The key is the token of a bot, and the person may not think of that. The bot is removed together with it. In bold, but for the last one.

# $bot: the bot’s name there, such as “@clio_orders_bot”.
this_bot_goes = This also removes { $bot } on { $service }.
# The same when that name isn’t known.
bot_of_goes = This also removes { $fonso }’s bot on { $service }.
# The same when the Fonso isn’t known either.
a_bot_goes = This also removes a bot on { $service }.
# Nobody knows which bot it belongs to, or whether any uses it. A bot keeps its token in memory while it runs.
bot_may_stop = A bot on { $service } may be using this key. If so, it keeps working for now, but not after its next start.
# The key is the one of the whole Slack workspace, with which Alfonso makes the bots there. Each of these has a token of its own.
no_new_bots = Your Fonsos’ bots on Slack keep working. New ones can’t be connected until you save a key again.
# Below one of the first three, not in bold. “Bot links” is the page whose title is above; use its name.
bot_then = { $fonso } can’t read or answer there any more. To connect a bot again, open “Bot links” in { $fonso }’s details.
# The bot came back with a restored backup and is switched off on this computer. It isn’t removed here, and only the key is deleted. In bold.
this_bot_uses = { $bot } on { $service } uses this key.
bot_of_uses = { $fonso }’s bot on { $service } uses this key.
a_bot_uses = A bot on { $service } uses this key.
# Below one of these three, not in bold.
off_bot_then = The bot is switched off on your new computer since the restore, but your old one may still be using it. If you delete the key, the bot won’t work there either, the next time it starts.

## Why something wasn’t done.

only_paired = { $computer ->
    [unnamed] This can only be changed from a device that’s paired with that computer.
   *[other] This can only be changed from a device that’s paired with { $computer }.
}
not_verified = You weren’t verified. Nothing changed.
# The app and the computer don’t understand each other.
bad_request = That didn’t work, and nothing changed. Alfonso or CortexKit may need an update.
gone = It isn’t there any more.
fonso_unknown = { $computer ->
    [unnamed] This Fonso isn’t on that computer. Nothing changed.
   *[other] This Fonso isn’t on { $computer }. Nothing changed.
}
connected_already = It’s connected already, or it’s being connected right now.
new_token_refused = { $service } didn’t take this token. Copy it again and paste it.
# Three tokens were pasted together.
new_tokens_refused = { $service } didn’t take these tokens. Copy them again and paste them.
new_token_missing = The token isn’t in your vault any more. Paste it again.
new_tokens_missing = The tokens aren’t in your vault any more. Paste them again.
# The same for a bot that exists already.
press_vault_silent = The { -credential-vault } doesn’t answer right now. Try again in a moment.
press_unreachable = { $service } can’t be reached right now. Try again in a moment.
one_fonso_per_app = On Slack each Fonso has a bot of its own, so this one can’t be given away.
no_workspace = Your workspace isn’t connected yet. Do that first.
bot_is_off = This bot is switched off. Switch it on first.
# In the row of somebody. Strangers choose their names themselves, so the person has to look at the new one.
person_changed = The name changed since you looked. Look again.
# Somebody tried to take the person away from only one Fonso.
owner_is_for_all = This is you, and that counts for all your Fonsos on { $service }. Press “Not me…” if it isn’t.
store_damaged = { $computer ->
    [unnamed] { -chat-bots } can’t read or save its data on that computer. Nothing changed.
   *[other] { -chat-bots } can’t read or save its data on { $computer }. Nothing changed.
}
# A reason that this version of the app doesn’t know.
did_not_work = That didn’t work. This is how it stands now.

## In the window in which a Fonso is moved to another computer. Its bot on GitHub moves along, so never say “its bots” for all of them.

# $services: one or several services, such as “Slack and Telegram”. $count: how many bots. $computer: where the Fonso goes.
stay_behind = { $computer ->
    [unnamed] { $count ->
        [one] { $fonso }’s bot on { $services } doesn’t move along. After the move, connect it again on the other computer.
       *[other] { $fonso }’s bots on { $services } don’t move along. After the move, connect them again on the other computer.
    }
   *[other] { $count ->
        [one] { $fonso }’s bot on { $services } doesn’t move along. After the move, connect it again on { $computer }.
       *[other] { $fonso }’s bots on { $services } don’t move along. After the move, connect them again on { $computer }.
    }
}
