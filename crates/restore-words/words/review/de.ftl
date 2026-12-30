brought_back = { $computer ->
     [here] Dieser Computer wurde wiederhergestellt
     [unnamed] Dieser Computer wurde wiederhergestellt
    *[other] { $computer } wurde wiederhergestellt
    }
choose = Die Automatisierungen sind ausgeschaltet. Wähle, ob du sie wieder einschalten möchtest.
off = Die Automatisierungen sind ausgeschaltet.
zero = Es gibt keine Automatisierungen zum Wiedereinschalten.
can_go_on_label = Automatisierungen, die weiterlaufen können
reminders_label = Erinnerungen zum Prüfen
switch_back_on = { NUMBER($count) } wieder einschalten
keep_all_off = Alle ausgeschaltet lassen
done = Fertig
advice = Wenn du sie wieder einschaltest, laufen sie ab jetzt weiter. Verpasste Durchläufe werden nicht nachgeholt. Du kannst einzelne Automatisierungen auch später einschalten.

changed = Seit du zuletzt nachgesehen hast, hat sich etwas geändert. Schau noch einmal nach.
checking = Deine Auswahl wird geprüft.
confirmed_on = Auswahl gespeichert: Wieder einschalten.
confirmed_off = Auswahl gespeichert: Alle ausgeschaltet lassen.
unconfirmed = Es ließ sich nicht bestätigen, welche Auswahl gespeichert wurde.
check_again = Noch einmal prüfen
not_sent = Deine Auswahl wurde nicht gesendet.
refused = Der Computer hat deine Auswahl nicht angenommen.

can_go_on_title = Können weiterlaufen
can_go_on_intro = { $computer ->
     [here] Seit der Wiederherstellung dieses Computers ausgeschaltet. Sie laufen ab jetzt weiter, wenn du sie wieder einschaltest.
     [unnamed] Seit der Wiederherstellung dieses Computers ausgeschaltet. Sie laufen ab jetzt weiter, wenn du sie wieder einschaltest.
    *[other] Seit der Wiederherstellung von { $computer } ausgeschaltet. Sie laufen ab jetzt weiter, wenn du sie wieder einschaltest.
    }
some_not_listed = { $count ->
     [1] Sie lässt sich hier nicht anzeigen. Der Knopf schaltet sie trotzdem wieder ein.
    *[other] Hier lassen sich nur { NUMBER($shown) } von { NUMBER($count) } anzeigen. Der Knopf schaltet alle { NUMBER($count) } wieder ein.
    }
row_off = { $computer ->
     [here] Seit der Wiederherstellung dieses Computers ausgeschaltet
     [unnamed] Seit der Wiederherstellung dieses Computers ausgeschaltet
    *[other] Seit der Wiederherstellung von { $computer } ausgeschaltet
    }

reminders_intro = { $computer ->
     [here] Sie waren vor der Wiederherstellung dieses Computers fällig. Sie kommen nicht von selbst noch einmal.
     [unnamed] Sie waren vor der Wiederherstellung dieses Computers fällig. Sie kommen nicht von selbst noch einmal.
    *[other] Sie waren vor der Wiederherstellung von { $computer } fällig. Sie kommen nicht von selbst noch einmal.
    }
incomplete = Diese Liste ist nicht vollständig.
reminder_named = Erinnerung für { $agent } · { $moment }
reminder = Erinnerung · { $moment }
not_started = Die Sicherung zeigt keinen Start. Der alte Computer hat die Erinnerung vielleicht später gesendet.
started_unknown = Die Ausführung hat begonnen, aber die Sicherung enthält kein Ergebnis. Vielleicht hast du die Erinnerung schon erhalten.
outcome_unknown = Aus der Sicherung geht nicht hervor, was mit dieser Erinnerung passiert ist.
