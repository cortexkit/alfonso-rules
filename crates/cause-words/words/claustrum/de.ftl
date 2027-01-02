account_changed = Die neue Anmeldung gehört zu einem anderen Konto, einer anderen Organisation, einem anderen Arbeitsbereich oder einer anderen Person.
    .help = Sieh nach, welche Anmeldung du behalten willst. Es wurde nichts ersetzt.
account_deletion_requested = Jemand hat beantragt, dein Konto zu löschen.
    .help = Wenn du das nicht warst, brich die Anfrage jetzt ab.
account_device_requested = Ein neues Gerät möchte deinem Konto beitreten.
    .help = Wenn du es nicht kennst, stopp die Anfrage.
account_link_requested = Jemand hat beantragt, ein weiteres Konto mit deinem zu verknüpfen.
    .help = Wenn du das nicht warst, stopp die Anfrage.
account_password_missing = { $computer ->
        [here] Dein Benutzerkonto auf diesem Computer hat kein Passwort, deshalb kann der Tresor nicht prüfen, ob du es bist.
        [unnamed] Dein Benutzerkonto auf dem Computer hat kein Passwort, deshalb kann der Tresor nicht prüfen, ob du es bist.
       *[other] Dein Benutzerkonto auf { $computer } hat kein Passwort, deshalb kann der Tresor nicht prüfen, ob du es bist.
    }
    .help = Leg für das Benutzerkonto ein Passwort fest und versuch es dann noch einmal.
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
connected_devices_update_needed = { $computer ->
        [here] Berechtigungen, die auf allen deinen Computern gelten, sind pausiert, weil „{ -connected-devices }“ auf diesem Computer zu alt ist.
        [unnamed] Berechtigungen, die auf allen deinen Computern gelten, sind pausiert, weil „{ -connected-devices }“ auf dem betreffenden Computer zu alt ist.
       *[other] Berechtigungen, die auf allen deinen Computern gelten, sind pausiert, weil „{ -connected-devices }“ auf { $computer } zu alt ist.
    }
    .help = { $computer ->
        [here] Aktualisiere CortexKit auf diesem Computer.
        [unnamed] Aktualisiere CortexKit dort.
       *[other] Aktualisiere CortexKit auf { $computer }.
    }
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
key_name_not_current = Der Eintrag, der dem Tresor hilft, seinen eigenen Schlüssel wiederzufinden, ist nicht auf dem neuesten Stand.
    .help = Starte den „{ -credential-vault }“ neu. Falls das so bleibt, starte den Computer neu.
key_name_unreadable = Der Tresor kann den Eintrag nicht prüfen, der ihm hilft, seinen eigenen Schlüssel wiederzufinden.
    .help = Lösch den Eintrag nicht. Lass CortexKit sich selbst prüfen, dann siehst du, was zu tun ist.
key_source_not_this_computer = { $computer ->
        [here] Der Eintrag darüber, wo der Schlüssel des Tresors aufbewahrt wird, gehört nicht zu diesem Computer.
        [unnamed] Der Eintrag darüber, wo der Schlüssel des Tresors aufbewahrt wird, gehört nicht zu dem Computer.
       *[other] Der Eintrag darüber, wo der Schlüssel des Tresors aufbewahrt wird, gehört nicht zu { $computer }.
    }
    .help = Lösch den Eintrag nicht. Sieh dir den Zustand des Tresorschlüssels an. Dort steht der nächste Schritt.
key_source_unreadable = Der Tresor kann nicht lesen, wo sein Schlüssel aufbewahrt wird.
    .help = Schick einen Diagnosebericht, damit sich das reparieren lässt.
key_store_unavailable = { $computer ->
        [here] Der Passwortspeicher dieses Computers ist gesperrt oder antwortet nicht.
        [unnamed] Der Passwortspeicher eines Computers ist gesperrt oder antwortet nicht.
       *[other] Der Passwortspeicher von { $computer } ist gesperrt oder antwortet nicht.
    }
    .help = Entsperre den Passwortspeicher, damit der Tresor seinen Schlüssel lesen kann.
restore_no_recovery_key = Der Tresor in dieser Sicherung hatte nie einen Wiederherstellungsschlüssel. Deshalb kann niemand die gesicherte Kopie des Tresors öffnen. Deine anderen Daten lassen sich trotzdem wiederherstellen.
    .help = Melde dich auf diesem Computer neu an und speichere deine Schlüssel und Passwörter noch einmal.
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
recovery_key_changed = { $computer ->
        [here] Der Wiederherstellungsschlüssel auf diesem Computer hat sich geändert, während die Anfrage offen war.
        [unnamed] Der Wiederherstellungsschlüssel auf dem Computer hat sich geändert, während die Anfrage offen war.
       *[other] Der Wiederherstellungsschlüssel auf { $computer } hat sich geändert, während die Anfrage offen war.
    }
    .help = Sieh dir den Zustand des Tresors an. Dort steht, welcher Wiederherstellungsschlüssel jetzt aufbewahrt wird.
recovery_key_differs_from_fleet = { $computer ->
        [here] Der Wiederherstellungsschlüssel auf diesem Computer ist ein anderer als auf deinen anderen Computern.
        [unnamed] Der Wiederherstellungsschlüssel auf einem deiner Computer ist ein anderer als auf den übrigen.
       *[other] Der Wiederherstellungsschlüssel auf { $computer } ist ein anderer als auf deinen anderen Computern.
    }
    .help = Verwende auf allen denselben Wiederherstellungsschlüssel. Deine Sicherungen in der Cloud brauchen den ersetzten vielleicht noch.
recovery_key_earlier = Die Anmeldungen und Schlüssel in dieser Sicherung lassen sich nur mit einem früheren Wiederherstellungsschlüssel öffnen.
    .help = { $needs_key_id ->
        [missing] Gib zusätzlich die Wiederherstellungswörter eines früheren Wiederherstellungsschlüssels ein. Ein falscher Schlüssel ändert nichts, und du kannst danach einen anderen eingeben.
       *[other] Gib zusätzlich die Wiederherstellungswörter eines früheren Wiederherstellungsschlüssels ein. Falls du dir Schlüssel-IDs notiert hast, such nach { $needs_key_id }. Ein falscher Schlüssel ändert nichts, und du kannst danach einen anderen eingeben.
    }
recovery_key_elsewhere = Ein anderer Computer hat einen Wiederherstellungsschlüssel, den dieser Tresor noch nicht verwendet.
    .help = { $computer ->
        [here] Verwende hier denselben Wiederherstellungsschlüssel.
        [unnamed] Verwende für diesen Tresor denselben Wiederherstellungsschlüssel.
       *[other] Verwende auf { $computer } denselben Wiederherstellungsschlüssel.
    }
recovery_key_exists = { $computer ->
        [here] Dieser Computer hat schon einen anderen Wiederherstellungsschlüssel.
        [unnamed] Der Computer hat schon einen anderen Wiederherstellungsschlüssel.
       *[other] { $computer } hat schon einen anderen Wiederherstellungsschlüssel.
    }
    .help = Ersetze ihn nur, wenn du das wirklich willst. Deine Sicherungen in der Cloud brauchen ihn vielleicht noch.
recovery_key_unreadable = Der Tresor kann seinen gespeicherten Wiederherstellungsschlüssel nicht lesen.
    .help = Prüfe den Wiederherstellungsschlüssel, bevor du dich auf ihn verlässt.
recovery_key_wrong = Dieser Wiederherstellungsschlüssel öffnet die Sicherung nicht.
    .help = Gib den ein, den du hattest, als diese Sicherung gemacht wurde. Vielleicht ist er älter als der, den du jetzt verwendest.
recovery_lock_mismatch = { $computer ->
        [here] Der Eintrag in deiner Cloud-Sicherung passt nicht zu dem Wiederherstellungsschlüssel, der darin angegeben ist. Deshalb kann dieser Computer den Schlüssel nicht verwenden. Auf diesem Computer ändert sich nichts.
        [unnamed] Der Eintrag in deiner Cloud-Sicherung passt nicht zu dem Wiederherstellungsschlüssel, der darin angegeben ist. Deshalb kann der andere Computer den Schlüssel nicht verwenden. Dort ändert sich nichts.
       *[other] Der Eintrag in deiner Cloud-Sicherung passt nicht zu dem Wiederherstellungsschlüssel, der darin angegeben ist. Deshalb kann { $computer } den Schlüssel nicht verwenden. Dort ändert sich nichts.
    }
    .help = Wenn das Problem bestehen bleibt, prüfe, ob in deiner Sicherung ein Computer steht, den du nicht kennst.
recovery_lock_needs_person = { $computer ->
        [here] Der Wiederherstellungsschlüssel für dein Konto öffnet die Anmeldungen und Schlüssel dieses Computers in der Cloud-Sicherung noch nicht.
        [unnamed] Der Wiederherstellungsschlüssel für dein Konto öffnet die Anmeldungen und Schlüssel des anderen Computers in der Cloud-Sicherung noch nicht.
       *[other] Der Wiederherstellungsschlüssel für dein Konto öffnet die Anmeldungen und Schlüssel von { $computer } in der Cloud-Sicherung noch nicht.
    }
    .help = Wenn dir dieser Wiederherstellungsschlüssel gehört, bitte den Tresor, ihn zuzulassen, und bestätige deine Identität. Deine Wiederherstellungswörter brauchst du dafür nicht.
recovery_lock_wrong_entry = { $own_words ->
        [open] Der Eintrag für deinen Wiederherstellungsschlüssel in der Cloud-Sicherung stammt nicht von dir. Vielleicht hat jemand die Kontrolle über einen deiner Computer. { $computer ->
                [here] Mit deinen 24 Wörtern kannst du die Sicherung dieses Computers weiterhin öffnen.
                [unnamed] Mit deinen 24 Wörtern kannst du die Sicherung des anderen Computers weiterhin öffnen.
               *[other] Mit deinen 24 Wörtern kannst du die Sicherung von { $computer } weiterhin öffnen.
            }
        [missing] Der Eintrag für deinen Wiederherstellungsschlüssel in der Cloud-Sicherung stammt nicht von dir. Vielleicht hat jemand die Kontrolle über einen deiner Computer.
       *[other] Der Eintrag für deinen Wiederherstellungsschlüssel in der Cloud-Sicherung stammt nicht von dir. Vielleicht hat jemand die Kontrolle über einen deiner Computer.
    }
    .help = Prüfe die Computer in deiner Sicherung und entferne jeden, den du nicht kennst.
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
restore_earlier_recovery_key = Die Anmeldungen und Schlüssel in dieser Sicherung wurden nicht wiederhergestellt, weil sie sich nur mit einem früheren Wiederherstellungsschlüssel öffnen lassen.
    .help = { $needs_key_id ->
        [missing] Stell diese Sicherung noch einmal wieder her und gib dabei zusätzlich die Wiederherstellungswörter eines früheren Wiederherstellungsschlüssels ein.
       *[other] Stell diese Sicherung noch einmal wieder her und gib dabei zusätzlich die Wiederherstellungswörter eines früheren Wiederherstellungsschlüssels ein. Falls du dir Schlüssel-IDs notiert hast, such nach { $needs_key_id }.
    }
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
        [unnamed] Aktualisiere CortexKit auf dem Computer mit dem Tresor.
       *[other] Aktualisiere CortexKit auf { $computer }.
    }
transfer_approval_invalid = Der Tresor auf dem anderen Computer konnte die Genehmigung nicht überprüfen.
    .help = Prüfe, ob das Gerät, mit dem du genehmigst, dort noch verbunden ist. Versuch es dann noch einmal.
transfer_approvals_unavailable = Der Tresor auf dem anderen Computer konnte nicht prüfen, ob er dort um eine Genehmigung bitten kann.
    .help = Sieh auf dem anderen Computer in Alfonso nach. Versuch es dann noch einmal.
transfer_binding_changed = Die Verbindung mit dem anderen Computer ließ sich nicht mehr überprüfen.
    .help = Sieh dir den anderen Computer unter „{ -connected-devices }“ an, bevor du es noch einmal versuchst.
transfer_capacity = Der Tresor auf dem anderen Computer kann im Moment keine weitere Anfrage annehmen.
    .help = Versuch es noch einmal, wenn seine offenen Anfragen abgeschlossen sind.
transfer_clock = Die Uhren der beiden Computer zeigen vielleicht nicht dieselbe Zeit.
    .help = Prüfe auf beiden Computern Datum und Uhrzeit. Versuch es dann noch einmal.
transfer_computer_removed = { $computer ->
        [here] Dieser Computer wurde aus deinem Konto entfernt.
        [unnamed] Der Computer wurde aus deinem Konto entfernt.
       *[other] { $computer } wurde aus deinem Konto entfernt.
    }
    .help = Melde den Computer wieder bei deinem Konto an und versuch es dann noch einmal.
transfer_expired = Die Zeit, um die Anfrage zu genehmigen, ist abgelaufen.
    .help = Frag noch einmal an, wenn du den Wiederherstellungsschlüssel noch brauchst.
transfer_key_unavailable = Der andere Computer kann den angefragten Wiederherstellungsschlüssel nicht weitergeben.
    .help = Prüfe den Wiederherstellungsschlüssel auf dem anderen Computer, bevor du es noch einmal versuchst.
transfer_name_unusable = Der Tresor konnte die Computernamen nicht verwenden, die der andere Computer geschickt hat.
    .help = Prüfe die Namen unter „{ -connected-devices }“. Versuch es dann noch einmal.
transfer_no_reader = Im Moment kann das auf dem anderen Computer niemand genehmigen.
    .help = Öffne dort Alfonso und melde dich an, falls es danach fragt, oder verwende ein Telefon, das mit dem Computer gekoppelt ist. Vielleicht muss Alfonso aktualisiert werden.
transfer_process_changed = Der Tresor auf dem anderen Computer ist während der Anfrage neu gestartet.
    .help = Versuch es noch einmal, wenn er läuft.
transfer_receiver_busy = { $computer ->
        [here] Auf dem anderen Computer ist schon eine Anfrage von diesem Computer offen.
        [unnamed] Auf dem anderen Computer ist schon eine Anfrage vom selben Computer offen.
       *[other] Auf dem anderen Computer ist schon eine Anfrage von { $computer } offen.
    }
    .help = Versuch es noch einmal, wenn diese Anfrage abgeschlossen ist, oder lehn sie dort ab.
transfer_reply_invalid = Der Tresor konnte die Antwort des anderen Computers nicht überprüfen.
    .help = Prüfe, ob Alfonso auf beiden Computern auf dem neuesten Stand ist. Versuch es dann noch einmal.
transfer_request_conflict = Der Tresor auf dem anderen Computer hat zu dieser Anfrage andere Angaben.
    .help = Sieh dir den Zustand des Tresors an, bevor du es noch einmal versuchst.
transfer_request_unknown = Der Tresor auf dem anderen Computer konnte die Anfrage nicht finden.
    .help = Sieh dir den Zustand des Tresors an, bevor du es noch einmal versuchst.
transfer_sender_changed = Die Verbindung mit dem anderen Computer hat sich während der Anfrage geändert, zum Beispiel weil er neu gestartet wurde.
    .help = Versuch es noch einmal, wenn der andere Computer wieder verbunden ist. Falls das wieder passiert, sieh ihn dir unter „{ -connected-devices }“ an.
transfer_sender_unavailable = Der Tresor auf dem anderen Computer hat nicht geantwortet.
    .help = Sorg dafür, dass der andere Computer online ist und sein Tresor offen ist. Versuch es dann noch einmal.
transfer_version = Der „{ -credential-vault }“ auf dem anderen Computer unterstützt diese Anfrage nicht.
    .help = Aktualisiere ihn dort.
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
vault_update_needed = Der „{ -credential-vault }“ auf dem anderen Computer unterstützt diese Anfrage nicht.
    .help = Aktualisiere ihn dort.
writer_changed = Ein anderes Programm hat die Daten des Tresors übernommen. Dieser Tresor speichert keine Änderungen mehr.
    .help = Starte den „{ -credential-vault }“ neu.
