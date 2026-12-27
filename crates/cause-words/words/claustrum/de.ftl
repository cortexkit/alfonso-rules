account_changed = Die neue Anmeldung gehört zu einem anderen Konto, einer anderen Organisation, einem anderen Arbeitsbereich oder einer anderen Person.
    .help = Sieh nach, welche Anmeldung du behalten willst. Es wurde nichts ersetzt.
account_deletion_requested = Jemand hat beantragt, dein Konto zu löschen.
    .help = Wenn du das nicht warst, brich die Anfrage jetzt ab.
account_device_requested = Ein neues Gerät möchte deinem Konto beitreten.
    .help = Wenn du es nicht kennst, stopp die Anfrage.
account_link_requested = Jemand hat beantragt, ein weiteres Konto mit deinem zu verknüpfen.
    .help = Wenn du das nicht warst, stopp die Anfrage.
account_removal_requested = Jemand hat beantragt, ein Gerät aus deinem Konto zu entfernen.
    .help = Wenn du das nicht warst, stopp die Anfrage.
approval_declined = Du hast die Bestätigung abgelehnt.
approval_unavailable = Der Tresor hat keine Bestätigung bekommen.
    .help = Sieh nach, ob die Änderung wirksam wurde, bevor du es noch einmal versuchst.
bus_unreachable = Deine Computer können im Moment keine Änderungen austauschen.
    .help = Änderungen kommen auf deinen anderen Computern vielleicht später an.
claude_ended = Eine Anmeldung für Claude gilt nicht mehr.
    .help = Melde dich neu an, um sie weiter zu verwenden.
claude_ending = Eine Anmeldung für Claude läuft bald ab.
    .help = Melde dich neu an, um sie weiter zu verwenden.
earlier_recovery_key = Ein früherer Wiederherstellungsschlüssel ist wieder in Gebrauch.
    .help = Prüfe, welcher Wiederherstellungsschlüssel diesen Tresor öffnet. Ein neuerer funktioniert vielleicht nicht mehr.
empty_vault_key_missing = Der Schlüssel dieses Tresors fehlt.
    .help = Du hast in diesem Tresor noch nichts gespeichert. Fang mit einem neuen Tresor von vorn an.
grant_revocations_pending = Der „{ -credential-vault }“ prüft Berechtigungen, die widerrufen wurden, während er aus war.
    .help = Einige Berechtigungen, die schon erteilt sind, müssen so lange warten. Falls das so bleibt, lass CortexKit sich selbst prüfen.
key_file_missing = Die Schlüsseldatei des Tresors fehlt oder öffnet diesen Tresor nicht.
    .help = Leg die ursprüngliche Schlüsseldatei wieder an ihren Platz.
key_file_recoverable = Die Schlüsseldatei des Tresors fehlt oder öffnet diesen Tresor nicht.
    .help = Leg die ursprüngliche Schlüsseldatei wieder an ihren Platz oder verwende deinen Wiederherstellungsschlüssel.
key_missing_recoverable = { $computer ->
        [here] Dieser Computer findet keinen Schlüssel, der den Tresor öffnet.
        [unnamed] Ein Computer findet keinen Schlüssel, der den Tresor öffnet.
       *[other] { $computer } findet keinen Schlüssel, der den Tresor öffnet.
    }
    .help = Öffne den Tresor mit deinem Wiederherstellungsschlüssel.
key_missing_without_recovery = { $computer ->
        [here] Dieser Computer kann den Tresor nicht öffnen, und es gibt keinen Wiederherstellungsschlüssel.
        [unnamed] Ein Computer kann den Tresor nicht öffnen, und es gibt keinen Wiederherstellungsschlüssel.
       *[other] { $computer } kann den Tresor nicht öffnen, und es gibt keinen Wiederherstellungsschlüssel.
    }
    .help = Ohne den ursprünglichen Schlüssel lässt sich nichts öffnen, was darin gespeichert ist.
key_source_unreadable = Der Tresor kann nicht lesen, wo sein Schlüssel aufbewahrt wird.
    .help = Schick einen Diagnosebericht, damit sich das reparieren lässt.
key_store_unavailable = { $computer ->
        [here] Der Passwortspeicher dieses Computers ist gesperrt oder antwortet nicht.
        [unnamed] Der Passwortspeicher eines Computers ist gesperrt oder antwortet nicht.
       *[other] Der Passwortspeicher von { $computer } ist gesperrt oder antwortet nicht.
    }
    .help = Entsperre den Passwortspeicher, damit der Tresor seinen Schlüssel lesen kann.
needs_recovery_key = Der Tresor braucht den Wiederherstellungsschlüssel für diese Sicherung.
    .help = Gib den Wiederherstellungsschlüssel ein, den du hattest, als die Sicherung gemacht wurde.
needs_sign_in = Um einen gespeicherten Schlüssel oder eine Anmeldung musst du dich kümmern.
    .help = Sieh nach, welchen Schlüssel du ersetzen oder bei welchem Konto du dich neu anmelden musst.
password_needed = Für den Tresor ist ein Passwort nötig.
    .help = Gib das Passwort des Tresors ein, nicht das einer Wiederherstellungsdatei.
recovery_busy = Der Tresor ist gerade mit einer anderen Wiederherstellung beschäftigt.
    .help = Warte, bis sie fertig ist.
recovery_change_unfinished = Der Wechsel des Wiederherstellungsschlüssels wurde nicht abgeschlossen.
    .help = Prüfe den Wiederherstellungsschlüssel, bevor du dich auf ihn verlässt.
recovery_file_invalid = Der Tresor kann diese Wiederherstellungsdatei nicht lesen.
    .help = Wähle die ursprüngliche Wiederherstellungsdatei.
recovery_input_invalid = Der Tresor konnte die Wiederherstellungsdaten nicht öffnen.
    .help = Prüfe deine Wiederherstellungswörter, das Passwort der Datei oder den Passkey. Vielleicht wurde auch die Datei verändert.
recovery_key_absent = Dieser Tresor hat keinen Wiederherstellungsschlüssel.
    .help = Erstell einen, bevor du den Tresor einmal wiederherstellen musst.
recovery_key_elsewhere = Ein anderer Computer hat einen Wiederherstellungsschlüssel, den dieser Tresor noch nicht verwendet.
    .help = { $computer ->
        [here] Verwende hier denselben Wiederherstellungsschlüssel.
        [unnamed] Verwende für diesen Tresor denselben Wiederherstellungsschlüssel.
       *[other] Verwende auf { $computer } denselben Wiederherstellungsschlüssel.
    }
recovery_key_unreadable = Der Tresor kann seinen gespeicherten Wiederherstellungsschlüssel nicht lesen.
    .help = Prüfe den Wiederherstellungsschlüssel, bevor du dich auf ihn verlässt.
recovery_key_wrong = Dieser Wiederherstellungsschlüssel öffnet die Sicherung nicht.
    .help = Gib den ein, den du hattest, als diese Sicherung gemacht wurde. Vielleicht ist er älter als der, den du jetzt verwendest.
recovery_write_failed = Der Tresor konnte seine Wiederherstellungsdaten nicht fertig prüfen oder speichern.
    .help = Prüfe den freien Speicherplatz und die Zugriffsrechte des Ordners. Starte dann den „{ -credential-vault }“ neu.
renewal_delayed = Das Erneuern einer Anmeldung dauert zu lange.
    .help = Starte den „{ -credential-vault }“ neu. Danach siehst du, ob du dich neu anmelden musst.
renewal_failing = Der Tresor kann eine Anmeldung seit mehr als einem Tag nicht erneuern.
    .help = Falls die Anmeldung nicht mehr funktioniert, melde dich neu an.
renewal_interrupted = Der „{ -credential-vault }“ wurde beendet, während er eine Anmeldung erneuerte.
    .help = Melde dich neu an. Vielleicht hat der Dienst die alte Anmeldung schon ersetzt.
restore_chat_key_conflict = { $count ->
        [one] Einige ältere Chats lassen sich vielleicht nicht öffnen, weil einer ihrer Schlüssel nicht aus der Sicherung übernommen werden konnte.
       *[other] Einige ältere Chats lassen sich vielleicht nicht öffnen, weil { $count } ihrer Schlüssel nicht aus der Sicherung übernommen werden konnten.
    }
    .help = Behalte die Sicherung. Was fehlt, gibt es vielleicht nirgendwo sonst.
restore_not_accepted = { $count ->
        [one] Der Tresor konnte einen gespeicherten Eintrag aus der Sicherung nicht übernehmen.
       *[other] Der Tresor konnte { $count } gespeicherte Einträge aus der Sicherung nicht übernehmen.
    }
    .help = Behalte die Sicherung. Wenn ein Dienst nicht mehr funktioniert, prüf seine Einstellungen oder hol dir Hilfe auf cortexkit.io/support.
restore_sign_in_again = { $count ->
        [one] Eine Anmeldung aus der Sicherung wurde sicherheitshalber nicht übernommen, weil sie vielleicht nicht mehr gilt oder sich seit der Sicherung geändert hat.
       *[other] { $count } Anmeldungen aus der Sicherung wurden sicherheitshalber nicht übernommen, weil sie vielleicht nicht mehr gelten oder sich seit der Sicherung geändert haben.
    }
    .help = Sieh bei deinen Anmeldungen und Schlüsseln nach, welche Dienste fehlen, und melde dich dort neu an.
restore_unreadable = { $count ->
        [one] Der Tresor konnte einen gespeicherten Eintrag in der Sicherung nicht lesen. Er hat ihn ausgelassen und mit den anderen weitergemacht.
       *[other] Der Tresor konnte { $count } gespeicherte Einträge in der Sicherung nicht lesen. Er hat sie ausgelassen und mit den anderen weitergemacht.
    }
    .help = Behalte die Sicherung. Wenn etwas fehlt, das du brauchst, hol dir Hilfe auf cortexkit.io/support.
saved_account_unknown = Der Tresor erkennt nicht, zu welchem Konto die gespeicherte Anmeldung gehört.
    .help = Sieh nach, bevor du sie ersetzt. Bisher wurde nichts ersetzt.
saved_item_unreadable = Der Tresor kann einen gespeicherten Eintrag nicht lesen.
    .help = Sieh nach, welcher Eintrag ersetzt werden muss.
secret_key_placeholder = Das sieht eher nach einem Beispieltext aus als nach einem Schlüssel.
    .help = Füge den Schlüssel ein, den du vom Dienst hast.
secret_key_too_short = Dieser Schlüssel ist zu kurz.
    .help = Füge den ganzen Schlüssel ein, den du vom Dienst hast.
secret_key_unsendable = Der Schlüssel enthält ein Zeichen, das nicht an den Dienst gesendet werden kann.
    .help = Kopiere den Schlüssel noch einmal und achte auf überflüssige Zeichen.
shared_login_update_needed = { $computer ->
        [here] Einige geteilte Anmeldungen fehlen hier oder sind veraltet.
        [unnamed] Einige geteilte Anmeldungen fehlen auf einem Computer oder sind dort veraltet.
       *[other] Einige geteilte Anmeldungen fehlen auf { $computer } oder sind veraltet.
    }
    .help = { $computer ->
        [here] Aktualisiere CortexKit auf diesem Computer.
        [unnamed] Aktualisiere CortexKit dort.
       *[other] Aktualisiere CortexKit auf { $computer }.
    }
store_damaged = Die Daten des Tresors sind beschädigt.
    .help = Schick einen Diagnosebericht, bevor du etwas änderst. Ein Wiederherstellungsschlüssel kann beschädigte Daten nicht reparieren.
store_newer = Diese Daten hat eine neuere Version des Programms „{ -credential-vault }“ gespeichert.
    .help = Aktualisiere CortexKit, um sie zu öffnen.
store_not_private = { $computer ->
        [here] Andere Benutzerkonten auf diesem Computer haben Zugriff auf einige Dateien des Tresors.
        [unnamed] Andere Benutzerkonten auf dem Computer haben Zugriff auf einige Dateien des Tresors.
       *[other] Andere Benutzerkonten auf { $computer } haben Zugriff auf einige Dateien des Tresors.
    }
    .help = Sorg dafür, dass nur dein eigenes Benutzerkonto den Ordner des Tresors und seine Dateien öffnen kann.
store_unreadable = Der Tresor kann seine Daten nicht lesen.
    .help = Prüfe, ob noch Speicherplatz frei ist. Starte dann den „{ -credential-vault }“ neu.
sync_failed = Gespeicherte Schlüssel werden nicht mit einem anderen Computer synchronisiert.
    .help = Sieh dir den Stand der Synchronisierung an. Dort steht der Grund.
sync_item_unreadable = { $computer ->
        [here] Ein gespeicherter Schlüssel lässt sich hier nicht öffnen, deshalb sendet dieser Computer keine Änderungen.
        [unnamed] Ein gespeicherter Schlüssel lässt sich auf einem Computer nicht öffnen, deshalb werden von dort keine Änderungen gesendet.
       *[other] Ein gespeicherter Schlüssel lässt sich auf { $computer } nicht öffnen, deshalb werden von dort keine Änderungen gesendet.
    }
    .help = Sieh dir den Stand der Synchronisierung an, um das Problem zu finden.
sync_key_unverified = Der Tresor kann den Schlüssel für die Synchronisierung mit einem anderen Computer nicht überprüfen.
    .help = Aktualisiere CortexKit auf beiden Computern.
sync_too_many_keys = { $computer ->
        [here] Auf diesem Computer sind zu viele Schlüssel gespeichert, um sie zu synchronisieren.
        [unnamed] Auf einem Computer sind zu viele Schlüssel gespeichert, um sie zu synchronisieren.
       *[other] Auf { $computer } sind zu viele Schlüssel gespeichert, um sie zu synchronisieren.
    }
    .help = Sieh nach, welche Schlüssel du nicht mehr brauchst.
sync_update_needed = Dieser Tresor kann eine Änderung von einem anderen Computer nicht lesen.
    .help = { $computer ->
        [here] Aktualisiere CortexKit auf diesem Computer.
        [unnamed] Aktualisiere CortexKit auf dem Computer mit diesem Tresor.
       *[other] Aktualisiere CortexKit auf { $computer }.
    }
vault_folder_moved = Der Schlüssel des Tresors funktioniert nur, wenn der Ordner an seinem ursprünglichen Ort liegt.
    .help = Leg den Ordner wieder an seinen ursprünglichen Ort. Eine Verknüpfung reicht nicht.
vault_folder_moved_recoverable = Der Schlüssel des Tresors funktioniert nur, wenn der Ordner an seinem ursprünglichen Ort liegt.
    .help = Leg den Ordner wieder an seinen ursprünglichen Ort oder verwende deinen Wiederherstellungsschlüssel.
vault_in_roaming_folder = Der Tresor liegt noch im Windows-Ordner „Roaming“.
    .help = Verschieb ihn in den Ordner „Local“, bevor du den „{ -credential-vault }“ startest.
vault_locked = Der Tresor ist gesperrt.
    .help = { $computer ->
        [here] Sieh dir auf diesem Computer den Zustand des Tresors an.
        [unnamed] Sieh dir auf dem Computer den Zustand des Tresors an.
       *[other] Sieh dir auf { $computer } den Zustand des Tresors an.
    }
vault_stalled = Der „{ -credential-vault }“ prüft seinen eigenen Zustand nicht mehr.
    .help = Starte den „{ -credential-vault }“ neu.
writer_changed = Ein anderes Programm hat die Daten des Tresors übernommen. Dieser Tresor speichert keine Änderungen mehr.
    .help = Starte den „{ -credential-vault }“ neu.
