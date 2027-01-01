question = { $name } aus deinem Konto entfernen?
for_whom = Für einen Computer, den du verloren, verkauft oder weggegeben hast.
added_on = Dieser Computer wurde deinem Konto hinzugefügt, nachdem jemand das auf „{ $by }“ erlaubt hat.
added_elsewhere = Dieser Computer wurde deinem Konto hinzugefügt, nachdem jemand das auf einem anderen Gerät erlaubt hat.

loses = Was wegfällt
loses_place = Der Platz in deinem Konto
loses_connection = Die Verbindung zu deinen anderen Computern und Telefonen

stays = Was darauf bleibt
stays_files = Die Dateien sowie die Schlüssel und Passwörter, die damit synchronisiert wurden. Ändere die Schlüssel und Passwörter danach.
stays_backup = Wenn er deine Cloud-Sicherung verwendet hat, kann er deine Sicherungen vielleicht weiterhin lesen.

fonsos_one = { $first }. Dieser Fonso arbeitet auf dem Computer und wird in dieser App nicht mehr angezeigt.
fonsos_two = { $first } und { $second }. Sie arbeiten auf dem Computer und werden in dieser App nicht mehr angezeigt.
fonsos_three = { $first }, { $second } und { $third }. Sie arbeiten auf dem Computer und werden in dieser App nicht mehr angezeigt.
fonsos_more = { $first }, { $second } und { NUMBER($count) } weitere. Sie arbeiten auf dem Computer und werden in dieser App nicht mehr angezeigt.

lost = Das geht verloren, wenn du ihn entfernst

last_approver = Danach kann keins deiner Geräte mehr ein neues genehmigen.
unreached = Dein Konto hat nicht geantwortet. Deshalb kann gerade nichts entfernt werden.
changed = In deinem Konto hat sich etwas geändert. Lies die Angaben noch einmal.
too_late = Das hat zu lange gedauert. Deshalb wurde nichts entfernt. Du kannst es immer noch tun.
no_passcode = Dieses Telefon hat keinen Code und kann deshalb nicht prüfen, ob du es bist. Richte zuerst in den Einstellungen einen ein.
no_screen_lock = Dieses Telefon hat keine Bildschirmsperre und kann deshalb nicht prüfen, ob du es bist. Richte zuerst in den Einstellungen eine ein.
remove = Entfernen
keep = Behalten
try_again = Erneut versuchen
close = Schließen
done = Fertig

removed_title = { $name } wurde aus deinem Konto entfernt
removed_text = Die Verbindung zu deinen anderen Geräten ist getrennt.
removed_text_later = Die Verbindung zu deinen anderen Geräten ist getrennt. Ausgeschaltete Geräte erfahren es, wenn sie sich wieder verbinden.

entry_title = Die Verbindung von { $name } wurde entfernt
entry_text = Der andere Eintrag kann noch in deinem Konto sein. Sieh auf einem Computer mit „ck account“ nach.
gone_title = { $name } ist nicht mehr in dieser Liste

unknown_title = Es ist nicht bekannt, ob { $name } entfernt wurde
unknown_text = Dein Konto hat nicht geantwortet. Versuch es noch einmal: Zweimal entfernen geht nicht.

refused_title = { $name } wurde nicht entfernt
refused = Dein Konto hat das abgelehnt.
not_allowed_title = Dieses Telefon kann das nicht entfernen
not_allowed_text = Ein Telefon entfernst du auf einem deiner Computer.
too_many = Es gab zu viele Versuche. Versuch es später noch einmal.
no_key = Dieses Telefon kann für dein Konto noch nichts genehmigen.
phone_removed = Dieses Telefon wurde aus deinem Konto entfernt.

others = Andere Verbindungen
others_text = Alfonso auf einem Computer oder eine ältere Version von CortexKit kann in deinem Konto eine eigene Verbindung haben. Entferne eine nur, wenn sie zu { $name } gehörte.
others_remove = Entfernen…

keys = Ändere die Schlüssel und Passwörter, die darauf waren
keys_text = Wer den Computer hat, kann sie vielleicht verwenden. Ändere sie jeweils bei der Firma, von der sie stammen, und speichere die neuen dann unter „Anmeldungen und Schlüssel“.
keys_open = Anmeldungen und Schlüssel öffnen

keys_more = { NUMBER($count) } weitere
keys_incomplete = Diese Liste ist vielleicht nicht vollständig. Sieh auch auf deinen anderen Computern nach.
list_open = Liste öffnen
list_title = Schlüssel und Passwörter, die du ändern solltest
list_text = Diese waren auf { $name }. Wer den Computer hat, kann sie vielleicht verwenden. Ändere sie jeweils bei der Firma, von der sie stammen, und speichere die neuen dann unter „Anmeldungen und Schlüssel“.
list_delete = Diese Liste löschen

row_changed = Geändert
row_open = Noch nicht geändert

left = { $count ->
    [one] Noch { $count } Schlüssel oder Passwort zu ändern
   *[other] Noch { $count } Schlüssel und Passwörter zu ändern
}
left_from = { $count ->
   *[other] Gespeichert auf { $name }.
}

kind_api_key = API-Schlüssel
kind_sign_in = Anmeldung
kind_fonso_key = API-Schlüssel für Fonsos
kind_login = Website-Anmeldung
kind_password_on = Passwort auf { $name }
kind_password = Passwort auf einem Computer

offer = Hast du ihn verloren, verkauft oder weggegeben? Dann entferne ihn auch aus deinem Konto. Das trennt die Verbindung zu deinen anderen Geräten.
offer_button = Aus deinem Konto entfernen…
offer_unpaired = Hast du diesen Computer nicht mehr?
offer_unpaired_link = Aus deinem Konto entfernen…
