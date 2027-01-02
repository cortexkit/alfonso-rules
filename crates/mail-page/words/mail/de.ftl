a_computer = einem anderen Computer
a_computer_first = Ein anderer Computer
a_fonso = ein anderer Fonso
a_fonso_first = Ein anderer Fonso

mail = E-Mail
addresses = { $count ->
    [one] { $count } Adresse
   *[other] { $count } Adressen
}
none_assigned = Keine Adressen zugewiesen
only_assigned = Nur die Adressen auf der Seite „E-Mail“

told = { $fonso } erfährt von neuen E-Mails an diese Adressen und kann sie lesen.
assign_address = Adresse zuweisen…
assign_address_title = Adresse zuweisen
reading = Adressen werden gelesen…
read_failed = Die Adressen konnten gerade nicht gelesen werden.
try_again = Erneut versuchen
not_checked_since = Seit { $at } nicht geprüft
at_most_addresses = { $count ->
    [one] Höchstens { $count } Adresse.
   *[other] Höchstens { $count } Adressen.
}

rule_all = Alle neuen E-Mails
rule_from = Von { $from }
rule_subject = „{ $subject }“ im Betreff
rule_both = Von { $from }, „{ $subject }“ im Betreff
last_checked = Zuletzt geprüft: { $at }
less_often = Wenn in diesem Posteingang viele E-Mails ankommen, prüft Alfonso seltener.

unknown = Diese Adresse kann gerade nicht geprüft werden.
starting = Die Prüfung hat noch nicht begonnen.
mail_closed = Die App „Mail“ ist auf { $computer } geschlossen. Öffne sie dort, damit sie neue E-Mails abrufen kann.
sign_in_again = Google möchte, dass du dich auf { $computer } neu anmeldest.
mail_lost_account = Mail auf { $computer } stellt diese Adresse nicht mehr bereit. Prüfe das Konto in Mail.
gmail_gone = Gmail ist nicht mehr verbunden.
limit_reached = Das Tageslimit von Google ist erreicht.
limit_reached_today = Das Tageslimit von Google ist erreicht. Alfonso prüft heute um { $time } wieder.
limit_reached_tomorrow = Das Tageslimit von Google ist erreicht. Alfonso prüft morgen um { $time } wieder.
limit_reached_later = Das Tageslimit von Google ist erreicht. Alfonso prüft erst wieder am { $at }.
cant_reach = Alfonso kann auf { $computer } keine E-Mails prüfen, weil die Verbindung fehlt.
not_answering = { $computer } antwortet nicht. Alfonso braucht diesen Computer, um die E-Mails an diese Adresse zu prüfen.
missed = Vielleicht hat Alfonso E-Mails übersehen.
missed_between = Vielleicht hat Alfonso in dieser Zeit E-Mails übersehen: { $from } – { $to }.
elsewhere_now_gmail = { $fonso } arbeitet jetzt auf { $works }. Diese E-Mails gibt es nur in Gmail auf { $computer }.
elsewhere_now_apple = { $fonso } arbeitet jetzt auf { $works }. Diese E-Mails gibt es nur in Mail auf { $computer }.
not_allowed = macOS erlaubt auf { $computer } noch keinen Zugriff auf die E-Mails. Erlaube ihn dort in Alfonso.
not_allowed_here = macOS hat das Lesen der E-Mails auf diesem Computer noch nicht erlaubt.
denied_here = macOS erlaubt es nicht. Schalte unter „Systemeinstellungen“ → „Datenschutz & Sicherheit“ → „Automation“ bei „{ -browser-and-computer-use }“ den Eintrag „Mail“ ein.
too_old = Aktualisiere CortexKit auf { $computer }, damit Alfonso E-Mails an diese Adresse prüfen kann.
clock_wrong = Die Uhr auf { $computer } geht falsch. Stell sie richtig, damit Alfonso diese E-Mails prüfen kann.

pending = Die Bestätigung steht noch aus.
pending_off = { $computers ->
    [unnamed] Die Bestätigung von { $computers } steht noch aus. Schalte zum Abschluss den oder die betroffenen Computer ein.
   *[other] Steht noch aus. Schalte { $computers } ein, um das abzuschließen.
}
pending_update = Steht noch aus. Aktualisiere CortexKit auf { $computers }, um das abzuschließen.
pending_confirmation = { $count ->
    [one] Steht noch aus. { $computers } bestätigt es gleich.
   *[other] { $computers ->
        [unnamed] Steht noch aus. { $count } Computer bestätigen es gleich.
       *[other] Steht noch aus. { $computers } bestätigen es gleich.
    }
}

limit_unreachable = { $count ->
    [one] Alfonso hat keine Verbindung zu { $computers }. Bis dieser Computer die Beschränkung bestätigt, könnte { $fonso } dort noch ganze Postfächer lesen.
   *[other] Alfonso hat keine Verbindung zu { $computers }. Bis diese Computer die Beschränkung bestätigen, könnte { $fonso } dort noch ganze Postfächer lesen.
}
limit_update = { $count ->
    [one] CortexKit auf { $computers } braucht ein Update. Bis dieser Computer die Beschränkung bestätigt, könnte { $fonso } dort noch ganze Postfächer lesen.
   *[other] CortexKit auf { $computers } braucht ein Update. Bis diese Computer die Beschränkung bestätigen, könnte { $fonso } dort noch ganze Postfächer lesen.
}
limit_confirmation = { $count ->
    [one] { $computers } hat die Beschränkung noch nicht bestätigt. Bis dahin könnte { $fonso } dort noch ganze Postfächer lesen.
   *[other] { $computers ->
        [unnamed] { $count } Computer haben die Beschränkung noch nicht bestätigt. Bis dahin könnte { $fonso } dort noch ganze Postfächer lesen.
       *[other] { $computers } haben die Beschränkung noch nicht bestätigt. Bis dahin könnte { $fonso } dort noch ganze Postfächer lesen.
    }
}

sign_in = Anmelden…
connect_gmail_again = Gmail neu verbinden…
open_gmail = Gmail öffnen
checked = Ich habe nachgesehen
open_mail = Mail öffnen
turn_on = Einschalten…
open_system_settings = Systemeinstellungen öffnen…

search = Adressen suchen
no_match = Keine Adresse gefunden
reading_addresses = Adressen werden gelesen…
has_it = { $fonso } hat sie schon
gets_it_now = { $fonso } erfährt zurzeit von neuen E-Mails
use_gmail = Nimm die aus Gmail
use_home = Nimm die auf { $computer }
twice = Zwei Konten in Mail auf { $computer }
elsewhere_gmail = { $fonso } arbeitet auf { $works }. Diese E-Mails gibt es nur in Gmail auf { $computer }.
elsewhere_apple = { $fonso } arbeitet auf { $works }. Diese E-Mails gibt es nur in Mail auf { $computer }.
pick_mail_closed = Mail ist auf { $computer } geschlossen
pick_not_readable = Diese Adresse lässt sich nicht lesen
pick_unreachable = Keine Verbindung zu { $computer }
pick_too_old = Aktualisiere CortexKit auf { $computer }
pick_not_yet = Kommt mit einer späteren Version
pick_unknown = Diese Adresse lässt sich nicht prüfen
account_on = { $computer ->
    [unnamed] { $account } · Anderer Computer
   *[other] { $account } · { $computer }
}

pick_not_answering = { $count ->
    [one] { $computers } antwortet nicht. Die Adressen von dort fehlen deshalb in der Liste.
   *[other] { $computers ->
        [unnamed] { $count } Computer antworten nicht. Die Adressen von dort fehlen deshalb in der Liste.
       *[other] { $computers } antworten nicht. Die Adressen von dort fehlen deshalb in der Liste.
    }
}
pick_closed_there = Mail ist auf { $computers } geschlossen. Die Adressen von dort fehlen deshalb in der Liste. Öffne es dort.
pick_not_allowed_there = macOS erlaubt auf { $computers } noch keinen Zugriff auf die E-Mails. Erlaube ihn dort in Alfonso.
pick_incomplete = Alfonso konnte die Adressen auf { $computers } nicht prüfen.
twice_two = Mail auf { $computer } hat zwei Konten namens „{ $name }“ mit dieser Adresse. Gib einem davon in Mail einen anderen Namen und wähle es dann hier aus.
twice_many = { $count ->
    [one] Mail auf { $computer } hat { $count } Konto namens „{ $name }“ mit dieser Adresse. Gib einem davon in Mail einen anderen Namen und wähle es dann hier aus.
   *[other] Mail auf { $computer } hat { $count } Konten namens „{ $name }“ mit dieser Adresse. Gib einem davon in Mail einen anderen Namen und wähle es dann hier aus.
}
twice_other = Mail auf { $computer } hat mehr als ein Konto mit dieser Adresse. Gib einem davon in Mail einen anderen Namen und wähle es dann hier aus.
home_unknown = Alfonso weiß nicht, auf welchem Computer { $fonso } arbeitet. Deshalb kann gerade keine Adresse zugewiesen werden.
connect_account = E-Mail-Konto verbinden…
add_there = Für Apple Mail fügst du das Konto in Mail auf { $computer } hinzu.

assign_to = { $fonso ->
    [unnamed] Einem anderen Fonso zuweisen
   *[other] Zuweisen an { $fonso }
}
receiving = Eingehende E-Mails
what_counts = Welche E-Mails zählen?
from = Von
subject = Betreff enthält
add_address = Adresse hinzufügen
add_rule = Regel hinzufügen
remove_rule = Diese Regel entfernen, { $field }
remove_address = { $address } entfernen
invalid_from = Gib eine einzige E-Mail-Adresse ein, höchstens 100 Zeichen.
at_most_characters = Höchstens { $count } Zeichen.
refused_from = „Von“ enthält eine Adresse, die nicht angenommen wurde.

means_all = Wenn Alfonso neue E-Mails an diese Adresse findet, erfährt { $fonso } davon und kann sie lesen. Anhänge sind nicht dabei.
means_subject = Wenn Alfonso neue E-Mails mit „{ $subject }“ im Betreff an diese Adresse findet, erfährt { $fonso } davon und kann sie lesen. Andere E-Mails an diese Adresse werden mit dieser Regel weder gemeldet noch zum Lesen freigegeben. Anhänge sind nicht dabei.
means_from = Wenn Alfonso neue E-Mails von { $from } an diese Adresse findet, erfährt { $fonso } davon und kann sie lesen. Andere E-Mails an diese Adresse werden mit dieser Regel weder gemeldet noch zum Lesen freigegeben. Anhänge sind nicht dabei.
means_both = Wenn Alfonso neue E-Mails von { $from } mit „{ $subject }“ im Betreff an diese Adresse findet, erfährt { $fonso } davon und kann sie lesen. Andere E-Mails an diese Adresse werden mit dieser Regel weder gemeldet noch zum Lesen freigegeben. Anhänge sind nicht dabei.
only_while_open = Alfonso prüft nur, solange Mail auf { $computer } geöffnet ist, und kann deshalb E-Mails übersehen.

moves_from = { $owner ->
    [unnamed] Zurzeit erfährt ein anderer Fonso von diesen E-Mails. Weist du die Adresse neu zu, erfährt dieser Fonso nichts mehr davon und kann sie nicht mehr öffnen. Was schon in seinen Chats steht, bleibt dort.
   *[other] Zurzeit erfährt { $owner } von diesen E-Mails. Weist du die Adresse neu zu, erfährt { $owner } nichts mehr davon und kann sie nicht mehr öffnen. Was schon in den Chats steht, bleibt dort.
}
limits_gmail = Damit kann { $fonso } mit den Gmail-Werkzeugen in allen Konten nur noch auf zugewiesene E-Mails zugreifen.
limits_apple = Damit kann { $fonso } mit den Apple-Mail-Werkzeugen in allen Konten nur noch auf zugewiesene E-Mails zugreifen.
limits_both = Damit kann { $fonso } mit den Gmail- und Apple-Mail-Werkzeugen in allen Konten nur noch auf zugewiesene E-Mails zugreifen.
limits_not = { $fonso ->
    [unnamed] Browser, Dateien, Befehle und von dir selbst hinzugefügte Server bleiben davon unberührt. E-Mails, die schon in den Chats des Fonsos stehen, bleiben dort.
   *[other] Browser, Dateien, Befehle und von dir selbst hinzugefügte Server bleiben davon unberührt. E-Mails, die schon in den Chats von { $fonso } stehen, bleiben dort.
}
limit_starts_today = Die Beschränkung beginnt heute um { $time }.
limit_starts_tomorrow = Die Beschränkung beginnt morgen um { $time }.
limit_starts_later = Die Beschränkung beginnt am { $at }.
also_on = Auch auf { $computers } ändert sich dadurch der Zugriff.
wider = Die weiter gefasste Regel gilt für E-Mails, die nach dem Speichern ankommen.

assign = Zuweisen
limit_and_assign = Zugriff beschränken und zuweisen
move_to = { $fonso ->
    [unnamed] Einem anderen Fonso zuweisen
   *[other] Neu zuweisen: { $fonso }
}
save = Speichern
scroll_to_assign = Zum Zuweisen nach unten scrollen
scroll_to_move = Zum Neuzuweisen nach unten scrollen
scroll_to_save = Zum Speichern nach unten scrollen
verify = Bestätige, dass du es bist
unassign_ask = Zuweisung aufheben…

unassign_title = Zuweisung von { $address } aufheben?
unassign_text = { $fonso ->
    [unnamed] Ein anderer Fonso erfährt dann nichts mehr von E-Mails an diese Adresse und kann sie nicht mehr öffnen. Was schon in den Chats dieses Fonsos steht, bleibt. Der Fonso bekommt den Zugriff auf das ganze Postfach nicht automatisch zurück.
   *[other] { $fonso } erfährt dann nichts mehr von E-Mails an diese Adresse und kann sie nicht mehr öffnen. Was schon in den Chats von { $fonso } steht, bleibt. Der Fonso bekommt den Zugriff auf das ganze Postfach nicht automatisch zurück.
}
hears_later = { $computer } erfährt davon, sobald der Computer wieder verbunden ist.
unassign = Zuweisung aufheben
cancel = Abbrechen

changing = Die Änderung läuft noch…
uncertain = Vielleicht wurde diese Änderung nicht vorgenommen. Alfonso prüft das gerade.
result_unknown = Alfonso weiß nicht, ob diese Änderung vorgenommen wurde.
check_again = Erneut prüfen
taken = { $fonso } hat diese Adresse jetzt.
changed = Etwas hat sich geändert. Sieh es dir an, bevor du es noch einmal versuchst.
review_ended = Das hat zu lange gedauert, deshalb wurde nichts geändert. Sieh es dir noch einmal an und versuche es erneut.
not_verified = Es wurde nicht bestätigt, dass du es bist. Es hat sich nichts geändert.
refused_unreachable = Alfonso hat keine Verbindung zu { $computer }.
cant_reach_others = { $computer } erreicht deine anderen Computer gerade nicht. Deshalb wurde nichts geändert. Versuch es später noch einmal.
refused_too_old = Aktualisiere CortexKit auf { $computer }, um diese Änderung vorzunehmen. Wenn du den Computer nicht mehr hast, entferne ihn unter „Computer“.
refused = Die Änderung konnte nicht vorgenommen werden.
address_changed = Diese Adresse hat sich geändert, während du sie bearbeitet hast.
assignment_changed = Diese Zuweisung hat sich geändert, während du sie bearbeitet hast.
assignment_ended = Diese Zuweisung wurde aufgehoben, während du sie bearbeitet hast.

help_recipient = Diese Adresse muss unter „An“ oder „Cc“ stehen.
help_from = Die Angabe unter „Von“ stammt aus der E-Mail selbst. Sie beweist nicht, wer die E-Mail geschrieben hat.
help_subject = Die Regel „Betreff enthält“ prüft nicht den Text der E-Mail.
help_quotes = Eine E-Mail kann ältere zitieren. { $fonso } sieht auch diese Zitate.
help_moved = Wird eine E-Mail in den Posteingang verschoben, kann sie als neu zählen. Wird sie daraus verschoben, bevor Alfonso prüft, kann sie übersehen werden.
help_google = Google stellt nicht jede E-Mail bereit.
help_tools = Diese Regeln gelten für Alfonsos eigene E-Mail-Werkzeuge, nicht für Browser, Dateien, Befehle oder von dir selbst hinzugefügte Server.
