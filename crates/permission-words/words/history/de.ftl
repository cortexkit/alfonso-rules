history_a_permission = Eine Berechtigung

history_a_request = Eine Anfrage

history_alfonso_on = Alfonso auf { $computer }

history_all_fonsos = Alle Fonsos

history_allowed = Erlaubt

history_allowed_again = Wieder erlaubt

history_and_others = { $name } und { NUMBER($count) } weitere

history_answer = Antwort

history_answer_unknown = Es ist nicht bekannt, was geantwortet wurde

history_answered_by = Wer hat geantwortet?

history_asked_on = { $name } hat auf { $computer } gefragt

history_by = von { $fonso }

history_by_unknown = es ist nicht bekannt, von wem

history_by_unknown_first = Nicht bekannt

history_checking = Die Antwort von { $computer } ist verloren gegangen. Es wird geprüft, ob der Verlauf gelöscht wurde…

history_day = { DAY($time) }

history_delete_ask = Verlauf auf { $computer } löschen?

history_delete_backups = Die Einträge bleiben in Sicherungen, bis neuere Sicherungen sie ersetzen. In der Liste bleibt eine Zeile, die festhält, dass du den Verlauf gelöscht hast, wann und auf welchem Gerät.

history_delete_on = Verlauf auf { $computer } löschen…

history_delete_permissions = Deine Berechtigungen bleiben, wie sie sind.

history_delete_reason = Den auf { $computer } gespeicherten Verlauf deiner Antworten löschen

history_delete_what = Die auf { $computer } gespeicherte Liste deiner Antworten wird gelöscht.

history_delete_yes = { $check_by ->
    [then_verify] Löschen und danach deine Identität prüfen
   *[other] Mit { WORDS($check_by, -check-method) } löschen
}

history_deleted = Gelöscht

history_deleting = Verlauf auf { $computer } wird gelöscht…

history_device_unknown = ein Gerät, das diese App nicht kennt

history_device_unknown_first = Ein Gerät, das diese App nicht kennt

history_done = Der Verlauf auf { $computer } wurde gelöscht.

history_everybody = Alle

history_for = Für { $fonsos }

history_for_on = Für { $name }, auf { $computer }

history_for_worker_on = Für einen Hilfsagenten von { $fonso }, auf { $computer }

history_from = Gerät

history_incomplete = Diese Version von Alfonso kann nicht alles davon anzeigen.

history_its_answer = Antwort von { $fonso }

history_missing_before = Antworten von dort aus der Zeit vor dem { $date } fehlen hier.

history_needs_update = { $computer } braucht ein Update, um einen Verlauf zu führen.

history_no_check = { WORDS($device, -this-device-first) } kann gerade nicht prüfen, ob du es bist. Es wurde nichts gelöscht.

history_nobody = Es ist nicht bekannt, wer gefragt hat

history_none = Keine Antworten mit diesem Filter.

history_not_allowed = Nicht erlaubt

history_not_known = Es ist nicht bekannt, ob { $computer } den Verlauf gelöscht hat. Sieh nach, wenn der Computer wieder da ist.

history_not_reached = Nicht gelöscht. { $computer } war nicht erreichbar.

history_not_read = Der Verlauf auf { $computer } konnte gerade nicht gelesen werden.

history_not_shown = Die auf { $computer } gespeicherten Antworten können gerade nicht angezeigt werden.

history_not_verified = Nicht gelöscht. Die Identitätsprüfung wurde nicht abgeschlossen.

history_not_whole = Die Liste ist nicht vollständig.

history_nothing = Noch nichts da. Wenn du eine Anfrage beantwortest, erscheint sie hier.

history_older = Ältere Antworten werden gelesen…

history_on_the_page = Auf der Seite „Berechtigungen“

history_page = Beantwortete Anfrage

history_permissions = Berechtigungen von { $fonso }

history_pull = Zieh nach unten, um es noch einmal zu versuchen.

history_reading = Verlauf wird geladen…

history_refused = Nicht gelöscht. { $computer } hat es abgelehnt.

history_removed = Entfernt

history_revoked = Wurde widerrufen

history_shortened = Beim Speichern gekürzt.

history_show_all = Alle anzeigen

history_still_reading = Auf { $computer } gespeicherte Antworten werden noch geladen…

history_still_there = Den Verlauf auf { $computer } gibt es noch.

history_this_device = { WORDS($device, -this-device) }

history_this_device_first = { WORDS($device, -this-device-first) }

history_time = { $time }

history_title = Verlauf

history_unpaired = ein Gerät, das nicht mehr gekoppelt ist

history_unpaired_alfonso_on = Alfonso auf { $computer }, nicht mehr gekoppelt

history_unpaired_first = Ein Gerät, das nicht mehr gekoppelt ist

history_unpaired_named = { $device_name }, nicht mehr gekoppelt

history_unreadable = { $count ->
    [one] { NUMBER($count) } auf { $computer } gespeicherte Antwort kann von dieser Version nicht angezeigt werden.
   *[other] { NUMBER($count) } auf { $computer } gespeicherte Antworten können von dieser Version nicht angezeigt werden.
}

history_verified = Bestätigt

history_verify = Prüfung, ob du es bist

history_was_deleted = Verlauf gelöscht

history_when = Wann

history_worker = Hilfsagent von { $fonso }

history_worker_asked_on = Ein Hilfsagent von { $fonso } hat auf { $computer } gefragt

history_you = Du

history_your_answer = Deine Antwort

history_your_fonsos = Deine Fonsos
