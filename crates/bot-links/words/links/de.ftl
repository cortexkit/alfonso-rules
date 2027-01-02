title = Bot-Verknüpfungen
not_linked = Noch nicht verbunden
below = Ein Bot hat einen eigenen Namen. Mit einem Plugin arbeitet { $fonso } in deinem Namen.
silent_chats = Slack, Discord und Telegram können gerade nicht gelesen werden.
silent_one = { $place } kann gerade nicht gelesen werden.
newer = Um hier alles zu sehen, brauchst du eine neuere Version von Alfonso.

offer_github = { $fonso } kann dort unter eigenem Namen schreiben.
offer_github_as_you = Schreibt über dein Konto
offer_slack = { $fonso } antwortet in deinem Workspace, wenn jemand den Bot erwähnt
offer_discord = { $fonso } antwortet auf einem Server, wenn jemand den Bot erwähnt
offer_telegram = { $fonso } antwortet, wenn du dem Bot schreibst
set_up_there = { $computer ->
    [unnamed] Richte den Bot in Alfonso auf dem Computer des Fonsos ein.
   *[other] Richte den Bot in Alfonso auf { $computer } ein.
}
vault_silent = „{ -credential-vault }“ antwortet gerade nicht.

writes_as = { $count ->
    [one] Schreibt als { $login } in { $count } Repository
   *[other] Schreibt als { $login } in { $count } Repositorys
}
writes_unheard = Schreibt als { $login }, erfährt aber noch nichts von neuen Kommentaren
waits_for_answer = Der Bot wartet auf deine Antwort
being_set_up = Der Bot wird gerade eingerichtet
unfinished = Der Bot ist noch nicht fertig
nowhere_to_write = { $login } kann noch nirgends schreiben
switched_off = Der Bot ist ausgeschaltet
moves = Der Bot zieht zusammen mit { $fonso } um
needs_newer = Um den Status zu sehen, brauchst du eine neuere Version von Alfonso

in_workspace = { $fonso } im Workspace „{ $workspace }“
in_your_workspace = { $fonso } in deinem Workspace
on_servers = { $count ->
    [one] Auf { $count } Server
   *[other] Auf { $count } Servern
}
connected = Verbunden
only_you = { $bot } · nur du kannst dem Bot schreiben
you_and = { $count ->
    [one] { $bot } · du und { $count } Person könnt dem Bot schreiben
   *[other] { $bot } · du und { $count } Personen könnt dem Bot schreiben
}
nobody = { $bot } · noch niemand kann dem Bot schreiben
others = { $count ->
    [one] { $bot } · { $count } Person kann dem Bot schreiben
   *[other] { $bot } · { $count } Personen können dem Bot schreiben
}

starting = Der Bot wird gerade verbunden
reconnecting = Die Verbindung zu { $service } ist abgebrochen. Sie wird gerade wiederhergestellt.
service_unreachable = { $service } ist gerade nicht erreichbar. Der Bot verbindet sich von selbst, sobald es geht.
bot_vault_silent = „{ -credential-vault }“ antwortet gerade nicht. Der Bot verbindet sich von selbst, sobald der Tresor wieder antwortet.
connected_elsewhere = Ein anderes Programm verwendet dasselbe Token. Sobald es beendet ist, verbindet sich der Bot von selbst.
not_in_a_server = Der Bot ist noch auf keinem Server
approval_in_slack = Slack muss den Bot noch installieren
message_content_off = Discord lässt den Bot noch keine Nachrichten lesen. Schalte auf der Seite des Bots „Message Content Intent“ ein.
create_unknown = Vielleicht hat Slack die App schon erstellt. Suche sie in Slack und lösche sie dort. Entferne dann diesen Bot und verbinde ihn neu.
token_refused = { $service } nimmt das Token des Bots nicht mehr an. Entferne den Bot und verbinde ihn neu.
token_missing = Das Token des Bots ist nicht mehr in deinem Tresor. Entferne den Bot und verbinde ihn neu.
fonso_gone = Der Fonso dieses Bots ist nicht mehr hier.
app_deleted = Die App des Bots wurde in Slack gelöscht. Entferne den Bot und verbinde ihn neu.
bot_stopped = Der Bot läuft nicht mehr. Falls er nicht von selbst wieder läuft, entferne ihn und verbinde ihn neu.
off_since_restore = Seit der Wiederherstellung ausgeschaltet
came_back = Der Bot wurde aus deiner Sicherung wiederhergestellt und ist ausgeschaltet. Bevor du den Bot einschaltest, stelle sicher, dass der alte Computer ihn nicht mehr verwendet.

show_its_you = Zeig, dass du es bist
people_wait = { $count ->
    [one] { $count } Person wartet auf dein Ja
   *[other] { $count } Personen warten auf dein Ja
}
answer_waits = Wartet auf deine Antwort
bots_off = { $count ->
    [1] Sein Bot auf { $service } ist ausgeschaltet
   *[other] { $count } Bots sind ausgeschaltet
}

who_can_write = Wer { $fonso } auf { $service } schreiben kann
nobody_yet = Noch kann niemand { $fonso } dort schreiben.
only_you_ask = Im Moment kannst nur du { $fonso } um etwas bitten, egal wer hier zugelassen ist.
name_you = { $name }, du
unnamed_you = Du
unnamed_person = Jemand ohne sichtbaren Namen
unnamed_person_within = jemand ohne sichtbaren Namen
somebody_on = Jemand auf { $service }
handle_and_name = { $handle } · { $name }
counts_as_yours = Was du dort schreibst, versteht { $fonso } als Auftrag von dir. Deine Zustimmung zählt nur in Alfonso.
sees_its_you = { $fonso } sieht, dass die Nachrichten von dir sind.
allowed_since = Zugelassen seit dem { DAY($at) }
allowed = Zugelassen
allowed_all_since = Für alle deine Fonsos zugelassen seit dem { DAY($at) }
allowed_all = Für alle deine Fonsos zugelassen
wrote_today = Hat { $fonso } heute geschrieben und wartet auf Freigabe
wrote_yesterday = Hat { $fonso } gestern geschrieben und wartet auf Freigabe
wrote_on = Hat { $fonso } am { DAY($at) } geschrieben und wartet auf Freigabe
wrote = Hat { $fonso } geschrieben und wartet auf Freigabe
ignored = Ignoriert
other_workspace = Aus dem Slack-Workspace einer anderen Firma
name_is_free = Diesen Namen kann sich jeder geben.
ignored_people = { $count ->
    [one] { $count } Person wird ignoriert
   *[other] { $count } Personen werden ignoriert
}
everybody_else = { $fonso } antwortet allen anderen auf Englisch, dass nur die Personen Anfragen schicken können, die du zugelassen hast. Was deine Zustimmung braucht, beantwortest du nie auf { $service }, sondern nur in Alfonso.

request_comes = Die Anfrage kommt gleich.
go_on_there = { $computer ->
    [unnamed] Mach in Alfonso auf dem Computer des Fonsos weiter.
   *[other] Mach in Alfonso auf { $computer } weiter.
}
choose_there = { $computer ->
    [unnamed] Wähle die Repositorys in Alfonso auf dem Computer des Fonsos aus.
   *[other] Wähle die Repositorys in Alfonso auf { $computer } aus.
}
refused_declined = { $repository }: Du hast es nicht erlaubt.
refused_other_fonso = { $repository }: Ein anderer Fonso hat es.
refused_expired = { $repository }: Niemand hat die Anfrage rechtzeitig beantwortet.
refused_for_good = { $repository }: Es kann nicht mehr erlaubt werden.
refused_now = { $repository }: Es kann gerade nicht erlaubt werden.

connect_open = Verbinden…
connect = Verbinden
open_github = Auf GitHub öffnen
open_service = { $service } öffnen
open_botfather = BotFather öffnen
choose_server = Server auswählen
go_on_in_slack = In Slack weitermachen
show_request = Anfrage ansehen
go_on = Weiter…
choose_repositories = Repositorys auswählen…
switch_on = Einschalten
this_is_me = Das bin ich
not_me_open = Nicht mein Konto…
not_me = Nicht mein Konto
allow_for = Für { $fonso } zulassen
allow_for_all = Für alle meine Fonsos auf { $service } zulassen
ignore = Ignorieren
remove = Entfernen
remove_open = Entfernen…
remove_bot_open = Diesen Bot entfernen…
stop_open = Einrichtung abbrechen…
stop = Einrichtung abbrechen
give_open = Einem anderen Fonso geben…
give_to = An { $other } geben
cancel = Abbrechen
verify = Bestätige, dass du es bist

connect_title = { $service } verbinden
make_telegram = Erstelle einen Bot in Telegram
make_telegram_how = Schreib dort „/newbot“ an BotFather und gib dem Bot einen Namen. Die Antwort enthält ein Token.
make_discord = Erstelle einen Bot bei Discord
make_discord_how = Klicke auf „New Application“ und gib der App einen Namen. Schalte unter „Bot“ die Option „Message Content Intent“ ein und klicke dann auf „Reset Token“.
make_slack = Erstelle die App in Slack
make_slack_how = Dort ist schon alles ausgefüllt. Klicke auf „Create“ und dann auf „Install to Workspace“.
easier_on_a_computer = Am Computer geht das einfacher.
paste_token = Füge das Token ein
paste_token_how = Es wird in deinem Tresor aufbewahrt. Kein Fonso kann es lesen.
paste_tokens = Füge die drei Tokens ein
paste_tokens_how = Sie werden in deinem Tresor aufbewahrt. Kein Fonso kann sie lesen.
user_token = User-Token
user_token_where = Unter „OAuth & Permissions“ als „User OAuth Token“. Es beginnt mit xoxp-.
bot_token = Bot-Token
bot_token_where = Unter „OAuth & Permissions“ als „Bot User OAuth Token“. Es beginnt mit xoxb-.
app_token = App-Token
app_token_where = Dieses erstellst du selbst: Geh unter „Basic Information“ zu „App-Level Tokens“, klicke auf „Generate Token and Scopes“ und füge „connections:write“ hinzu. Es beginnt mit xapp-.
choose_server_how = { $fonso } antwortet dort, wenn jemand den Bot erwähnt.
own_bot = Gib { $fonso } einen eigenen Bot im Workspace „{ $workspace }“
own_bot_unnamed = Gib { $fonso } einen eigenen Bot in deinem Workspace
show_me = Zeig, dass du es bist
show_me_telegram = Alfonso öffnet den Chat mit { $fonso } in Telegram, und du drückst dort auf „Start“. Von da an erkennt { $fonso } deine Nachrichten.
show_me_code = Schreib diesen Code an { $fonso } auf { $service }, in einer Direktnachricht.
code_until = Noch gültig: { COUNTDOWN($until) }
now_you = Dieses Konto gilt ab jetzt als deins: { $who }
workspace_refused = Slack nimmt die Tokens deines Workspace nicht mehr an. Füge neue ein.

remove_bot_title = Bot von { $fonso } auf { $service } entfernen?
remove_from_slack = Der Bot wird aus Slack entfernt und sein Token wird gelöscht. Dort kann dann niemand mehr { $fonso } schreiben.
remove_from_other = Das Token des Bots wird auf allen deinen Computern gelöscht. Dort kann dann niemand mehr { $fonso } schreiben. Der Bot selbst bleibt bei { $service }, bis du ihn dort löschst.
remove_unclear = Dort kann dann niemand mehr { $fonso } schreiben. Falls Slack die App schon erstellt hat, bleibt sie dort, bis du sie löschst.
remove_restored_slack = { $computer ->
    [here] Der Bot wird nur von diesem Computer entfernt. Falls der alte Computer ihn noch verwendet, antwortet der Bot von dort aus weiter.
    [unnamed] Der Bot wird nur vom Computer des Fonsos entfernt. Falls der alte Computer ihn noch verwendet, antwortet der Bot von dort aus weiter.
   *[other] Der Bot wird nur von { $computer } entfernt. Falls der alte Computer ihn noch verwendet, antwortet der Bot von dort aus weiter.
}
remove_restored_other = { $computer ->
    [here] Der Bot wird nur von diesem Computer entfernt. Falls der alte Computer ihn noch verwendet, antwortet der Bot von dort aus weiter. Sein Token bleibt unter „Anmeldungen und Schlüssel“.
    [unnamed] Der Bot wird nur vom Computer des Fonsos entfernt. Falls der alte Computer ihn noch verwendet, antwortet der Bot von dort aus weiter. Sein Token bleibt unter „Anmeldungen und Schlüssel“.
   *[other] Der Bot wird nur von { $computer } entfernt. Falls der alte Computer ihn noch verwendet, antwortet der Bot von dort aus weiter. Sein Token bleibt unter „Anmeldungen und Schlüssel“.
}
stop_title = Einrichtung des Bots von { $fonso } auf { $service } abbrechen?
stop_in_slack = Der Bot wird aus Slack entfernt und sein Token wird gelöscht.
stop_in_other = Das Token des Bots wird auf allen deinen Computern gelöscht. Der Bot selbst bleibt bei { $service }, bis du ihn dort löschst.
not_me_title = Gehört dieses Konto bei { $service } nicht dir?
not_me_text = Auf { $service } erkennt dann keiner deiner Fonsos mehr, dass die Nachrichten von dir kommen, bis du dein Konto erneut bestätigst. Was ein Fonso schon begonnen hat, läuft weiter.
allow_all_title = Für alle deine Fonsos auf { $service } zulassen?
allow_all_text = { $who } kann dann allen deinen Fonsos mit einem Bot auf { $service } Aufgaben geben, auch denen, die dort erst später einen Bot bekommen.
remove_of_all_title = { $who ->
    [unnamed] Jemandem ohne sichtbaren Namen die Erlaubnis für { $fonso } entziehen?
   *[other] { $who } die Erlaubnis für { $fonso } entziehen?
}
remove_of_all_text = { $who } kann deinen anderen Fonsos, die schon einen Bot auf { $service } haben, weiterhin schreiben. Das gilt nicht für Fonsos, die dort erst später einen Bot bekommen.
give_title = Bot von { $fonso } auf { $service } an { $other } geben?
give_text = Wer nur für { $fonso } zugelassen ist, kann { $other } erst schreiben, wenn du die Person erneut zulässt.

not_sent = Das kam nicht beim Computer an. Deshalb hat sich nichts geändert.
no_answer = Es kam keine Antwort. So sieht es jetzt aus.
started_goes_on = Was ein Fonso schon begonnen hat, läuft weiter.
erase_pending = Kann { $fonso } nicht mehr schreiben. Was über { $who } gespeichert ist, wird so bald wie möglich gelöscht.
erase_pending_all = Kann deinen Fonsos auf { $service } nicht mehr schreiben. Was über { $who } gespeichert ist, wird so bald wie möglich gelöscht.
bot_gone_token_left = Der Bot ist weg. Sein Token ist noch unter „Anmeldungen und Schlüssel“.
token_stays = Das nicht angenommene Token ist noch unter „Anmeldungen und Schlüssel“.
token_may_stay = Das nicht angenommene Token ist vielleicht noch unter „Anmeldungen und Schlüssel“.

this_bot_goes = Damit wird auch der Bot { $bot } auf { $service } entfernt.
bot_of_goes = Damit wird auch der Bot von { $fonso } auf { $service } entfernt.
a_bot_goes = Damit wird auch ein Bot auf { $service } entfernt.
bot_may_stop = Vielleicht verwendet ein Bot auf { $service } diesen Schlüssel. Falls ja, läuft er vorerst weiter, funktioniert aber beim nächsten Start nicht mehr.
no_new_bots = Die Bots deiner Fonsos auf Slack funktionieren weiter. Neue Bots kannst du erst verbinden, wenn du wieder einen Schlüssel speicherst.
bot_then = { $fonso } kann dort dann keine Nachrichten mehr lesen oder beantworten. Um wieder einen Bot zu verbinden, öffne in den Details von { $fonso } „Bot-Verknüpfungen“.
this_bot_uses = { $bot } auf { $service } verwendet diesen Schlüssel.
bot_of_uses = Der Bot von { $fonso } auf { $service } verwendet diesen Schlüssel.
a_bot_uses = Ein Bot auf { $service } verwendet diesen Schlüssel.
off_bot_then = Der Bot ist seit der Wiederherstellung auf deinem neuen Computer ausgeschaltet, aber dein alter Computer verwendet ihn vielleicht noch. Wenn du den Schlüssel löschst, funktioniert der Bot auch dort ab seinem nächsten Start nicht mehr.

only_paired = { $computer ->
    [unnamed] Das lässt sich nur mit einem Gerät ändern, das mit dem betreffenden Computer gekoppelt ist.
   *[other] Das lässt sich nur mit einem Gerät ändern, das mit { $computer } gekoppelt ist.
}
not_verified = Es wurde nicht bestätigt, dass du es bist. Es hat sich nichts geändert.
bad_request = Das hat nicht geklappt, und es hat sich nichts geändert. Vielleicht braucht Alfonso oder CortexKit ein Update.
gone = Das gibt es nicht mehr.
fonso_unknown = { $computer ->
    [unnamed] Dieser Fonso ist nicht auf dem betreffenden Computer. Es hat sich nichts geändert.
   *[other] Dieser Fonso ist nicht auf { $computer }. Es hat sich nichts geändert.
}
connected_already = Der Bot ist schon verbunden oder wird gerade verbunden.
new_token_refused = { $service } hat dieses Token nicht angenommen. Kopiere es noch einmal und füge es ein.
new_tokens_refused = { $service } hat diese Tokens nicht angenommen. Kopiere sie noch einmal und füge sie ein.
new_token_missing = Das Token ist nicht mehr in deinem Tresor. Füge es noch einmal ein.
new_tokens_missing = Die Tokens sind nicht mehr in deinem Tresor. Füge sie noch einmal ein.
press_vault_silent = „{ -credential-vault }“ antwortet gerade nicht. Versuch es gleich noch einmal.
press_unreachable = { $service } ist gerade nicht erreichbar. Versuch es gleich noch einmal.
one_fonso_per_app = Auf Slack hat jeder Fonso einen eigenen Bot, deshalb kann dieser nicht weitergegeben werden.
no_workspace = Dein Workspace ist noch nicht verbunden. Mach das zuerst.
bot_is_off = Dieser Bot ist ausgeschaltet. Schalte ihn zuerst ein.
person_changed = Der Name hat sich geändert, seit du hingesehen hast. Sieh noch einmal hin.
owner_is_for_all = Dieses Konto gilt für alle deine Fonsos auf { $service } als deins. Wenn es dir nicht gehört, drücke „Nicht mein Konto…“.
store_damaged = { $computer ->
    [unnamed] „{ -chat-bots }“ kann auf dem betreffenden Computer keine Daten lesen oder speichern. Es hat sich nichts geändert.
   *[other] „{ -chat-bots }“ kann auf { $computer } keine Daten lesen oder speichern. Es hat sich nichts geändert.
}
did_not_work = Das hat nicht geklappt. So sieht es jetzt aus.

stay_behind = { $computer ->
    [unnamed] { $count ->
        [one] Der Bot von { $fonso } auf { $services } zieht nicht mit um. Verbinde ihn nach dem Umzug auf dem anderen Computer neu.
       *[other] Die Bots von { $fonso } auf { $services } ziehen nicht mit um. Verbinde sie nach dem Umzug auf dem anderen Computer neu.
    }
   *[other] { $count ->
        [one] Der Bot von { $fonso } auf { $services } zieht nicht mit um. Verbinde ihn nach dem Umzug auf { $computer } neu.
       *[other] Die Bots von { $fonso } auf { $services } ziehen nicht mit um. Verbinde sie nach dem Umzug auf { $computer } neu.
    }
}
