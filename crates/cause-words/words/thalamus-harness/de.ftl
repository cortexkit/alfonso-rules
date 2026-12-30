setting_unusable = { $effect ->
        [not_started] { $setting ->
                [missing] Eine Einstellung von „{ -third-party-harnesses }“ kann nicht verwendet werden, deshalb startet in den Agentenprogrammen kein Chat.
               *[other] Die Einstellung { $setting } kann nicht verwendet werden, deshalb startet in den Agentenprogrammen kein Chat.
            }
        [part_left_out] { $setting ->
                [missing] Eine Einstellung von „{ -third-party-harnesses }“ kann nicht verwendet werden, deshalb wird dieser Teil weggelassen.
               *[other] Die Einstellung { $setting } kann nicht verwendet werden, deshalb wird dieser Teil weggelassen.
            }
        [defaults] { $setting ->
                [missing] Eine Einstellung von „{ -third-party-harnesses }“ kann nicht verwendet werden, deshalb gilt der Standard.
               *[other] Die Einstellung { $setting } kann nicht verwendet werden, deshalb gilt der Standard.
            }
       *[other] { $setting ->
                [missing] Eine Einstellung von „{ -third-party-harnesses }“ kann nicht verwendet werden.
               *[other] Die Einstellung { $setting } kann nicht verwendet werden.
            }
    }
    .help = Korrigiere sie in den Einstellungen.
settings_not_approved = Die Einstellungen von „{ -third-party-harnesses }“ warten auf deine Genehmigung. Bis dahin gelten die Standardwerte.
    .help = Sieh sie dir an und genehmige sie.
vault_not_answering = „{ -third-party-harnesses }“ wartet auf „{ -credential-vault }“, deshalb startet in den Agentenprogrammen noch kein Chat.
    .help = Falls der Tresor gesperrt ist, entsperre ihn.
data_from_much_older = Diese Chats stammen aus einer Version, die für die laufende Version zu alt ist.
    .help = Installiere zuerst eine Version dazwischen und dann wieder die Version, die jetzt läuft. Deine Chats bleiben erhalten.
older_programs_running = Agentenprogramme, die eine frühere Version gestartet hat, arbeiten noch. Neue Chats starten automatisch, wenn diese Programme fertig sind.
folder_closed = Der Ordner mit deinen Chats lässt sich mit deinem Benutzerkonto nicht öffnen: { $folder }.
    .help = Gib deinem Benutzerkonto die Berechtigung, dort zu lesen und zu schreiben.
restore_unfinished = Das Wiederherstellen der Chats aus der Sicherung ist auf halbem Weg stehen geblieben. Kein Chat ist verloren.
    .help = Starte dieselbe Wiederherstellung noch einmal.
data_not_open = Die Chats sind noch nicht geöffnet. Nach einem Update kann das einen Moment dauern.
start_unclear = „{ -third-party-harnesses }“ startet nicht, und der Grund ist nicht zu finden.
    .help = Lass { -cortexkit } sich selbst prüfen.
start_failed = „{ -third-party-harnesses }“ konnte nicht starten. Es wird automatisch noch einmal versucht.
    .help = Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
service_not_connected = „{ -third-party-harnesses }“ hat die Verbindung zu { -cortexkit } verloren. Sie wird automatisch wiederhergestellt.
service_too_old = { -cortexkit } ist zu alt für die laufende Version von „{ -third-party-harnesses }“.
    .help = Installiere die Updates.
bus_not_reachable = „{ -message-bus }“ ist nicht erreichbar. Die Chats laufen weiter, aber Neuigkeiten über sie kommen vielleicht verspätet an.
program_not_ready = { $program ->
        [missing] Eines der Agentenprogramme läuft noch nicht. Es wird automatisch noch einmal versucht.
       *[other] { $program } läuft noch nicht. Es wird automatisch noch einmal versucht.
    }
program_silent = { $program ->
        [missing] { $chats ->
                [one] In einem Chat hat ein Agentenprogramm schon lange nichts mehr von sich hören lassen.
               *[other] In { $chats } Chats hat ein Agentenprogramm schon lange nichts mehr von sich hören lassen.
            }
       *[other] { $chats ->
                [one] In einem Chat hat { $program } schon lange nichts mehr von sich hören lassen.
               *[other] In { $chats } Chats hat { $program } schon lange nichts mehr von sich hören lassen.
            }
    }
    .help = Warte oder stoppe, was nicht vorankommt.
effort_unavailable = { $program } konnte { $effort } mit { $model } bei { $provider } nicht verwenden.
    .help = Wähle einen anderen Denkaufwand.
events_not_kept = Einige Neuigkeiten über Chats konnten nicht aufgezeichnet werden. Eine Liste zeigt vielleicht etwas Veraltetes.
    .help = Öffne den Chat, um zu sehen, wie es wirklich steht.
cleanup_waits = { $program ->
        [missing] Die Kopien gelöschter Chats in einem Agentenprogramm sind noch nicht entfernt. Es wird automatisch noch einmal versucht.
       *[other] Die Kopien gelöschter Chats in { $program } sind noch nicht entfernt. Es wird automatisch noch einmal versucht.
    }
usage_records_closed = Was die Antworten der Agentenprogramme kosten, kann gerade nicht aufgezeichnet werden. „{ -spending-tracker }“ zeigt vielleicht zu wenig.
    .help = Prüfe, ob auf dem Datenträger noch Platz ist.
usage_reports_wait = Berichte über deine Konten warten auf „{ -ai-model-routing }“. Sie werden später automatisch gesendet.
restored_chats_unread = { $chats ->
        [missing] Einige Chats aus der Sicherung lassen sich nicht lesen, deshalb kannst du dort nichts schreiben.
        [one] Ein Chat aus der Sicherung lässt sich nicht lesen, deshalb kannst du dort nichts schreiben.
       *[other] { $chats } Chats aus der Sicherung lassen sich nicht lesen, deshalb kannst du dort nichts schreiben.
    }
    .help = Hol sie noch einmal aus der Sicherung zurück.
moved_chats_differ = { $chats ->
        [missing] Einige verschobene Chats sind anders angekommen, als sie gesendet wurden. Deshalb bleiben sie geschlossen.
        [one] Ein verschobener Chat ist anders angekommen, als er gesendet wurde. Deshalb bleibt er geschlossen.
       *[other] { $chats } verschobene Chats sind anders angekommen, als sie gesendet wurden. Deshalb bleiben sie geschlossen.
    }
    .help = Am alten Ort sind die Chats noch vollständig. Verschiebe die betroffenen Chats noch einmal.
backup_waits = { $since ->
        [missing] { $chats ->
                [missing] Einige Chats wurden seit mehr als einer Stunde nicht gesichert. Es wird automatisch noch einmal versucht.
                [one] Ein Chat wurde seit mehr als einer Stunde nicht gesichert. Es wird automatisch noch einmal versucht.
               *[other] { $chats } Chats wurden seit mehr als einer Stunde nicht gesichert. Es wird automatisch noch einmal versucht.
            }
       *[other] { $chats ->
                [missing] Einige Chats wurden seit { $since } nicht gesichert. Es wird automatisch noch einmal versucht.
                [one] Ein Chat wurde seit { $since } nicht gesichert. Es wird automatisch noch einmal versucht.
               *[other] { $chats } Chats wurden seit { $since } nicht gesichert. Es wird automatisch noch einmal versucht.
            }
    }
login_part_failed = { $company ->
        [missing] { $program } konnte sich nicht anmelden.
       *[other] { $program } konnte sich bei { $company } nicht anmelden.
    }
    .help = Prüfe deine Anmeldung und versuch es dann noch einmal.
extension_not_loaded = { $program ->
        [missing] Ein Teil von { -cortexkit } konnte nicht in ein Agentenprogramm geladen werden.
       *[other] Ein Teil von { -cortexkit } konnte nicht in { $program } geladen werden.
    }
    .help = Installiere die Updates. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
steps_refused = { $chats ->
        [missing] Einige Chats sind mehrmals hintereinander nicht vorangekommen.
        [one] Ein Chat ist mehrmals hintereinander nicht vorangekommen.
       *[other] { $chats } Chats sind mehrmals hintereinander nicht vorangekommen.
    }
    .help = Öffne jeden betroffenen Chat. Dort steht, warum er nicht weiterlief.

program_missing = { $program } ist nicht installiert.
    .help = Installiere es, um damit zu chatten.
program_missing_for_plan = { $provider ->
        [missing] Dein Abo funktioniert nur mit { $program }, und das ist nicht installiert.
       *[other] Dein Abo für { $provider } funktioniert nur mit { $program }, und das ist nicht installiert.
    }
    .help = Installiere { $program }.
program_missing_for_chats = Du hast Chats in { $program }, aber es ist nicht installiert, deshalb können sie nicht fortgesetzt werden.
    .help = Installiere { $program }.
pi_from_npm_needed = Pi musst du selbst installieren. { -cortexkit } kann das nicht für dich tun.
    .help = Installiere Pi und versuch es dann noch einmal.
program_too_old = { $needed ->
        [missing] { $program } ist zu alt für { -cortexkit }.
       *[other] { $program } ist zu alt für { -cortexkit }. Du brauchst Version { $needed } oder eine neuere.
    }
    .help = Aktualisiere { $program }.
program_has_fault = Version { $version } von { $program } hat einen bekannten Fehler und wird deshalb nicht verwendet.
    .help = Installiere eine andere Version von { $program }.
program_does_not_start = { $program } ist installiert, startet aber nicht.
    .help = Installiere es noch einmal.
program_incomplete = Dateien von { $program } fehlen oder wurden verändert.
    .help = Installiere es noch einmal.
program_switched_off = { $program } ist ausgeschaltet.
    .help = Schalte es ein, um damit zu chatten.
program_not_for_system = { $program } gibt es für diese Art von Computer nicht.
program_not_offered = { -cortexkit } hat keine geprüfte Version von { $program }, die es installieren könnte.
    .help = Versuch es später noch einmal oder installiere { $program } selbst.
company_forbids = Die Regeln deiner Firma erlauben nicht, was { -cortexkit } braucht, um { $program } zu starten.
    .help = Frag die Person, die den Computer verwaltet.
machine_settings_in_way = { $program } wird nicht gestartet, weil Einstellungen für den ganzen Computer sein Verhalten ändern würden: { $file }.
    .help = Leg diese Datei an einen anderen Ort oder frag die Person, die den Computer verwaltet.
download_failed = { $program } konnte nicht heruntergeladen werden.
    .help = { $computer ->
        [here] Prüfe die Internetverbindung dieses Computers und starte dann den Download noch einmal.
        [unnamed] Prüfe die Internetverbindung des Computers und starte dann den Download noch einmal.
       *[other] Prüfe die Internetverbindung von { $computer } und starte dann den Download noch einmal.
    }
download_damaged = Was für { $program } heruntergeladen wurde, ist nicht die geprüfte Datei. Deshalb wurde es nicht verwendet.
    .help = Versuch es noch einmal. In einem Firmennetzwerk ändert vielleicht etwas unterwegs die Dateien.
install_took_too_long = Das Installieren von { $program } hat zu lange gedauert und wurde gestoppt.
    .help = Schließ andere Programme und versuch es dann noch einmal.
install_already_running = { $program } wird schon installiert oder entfernt.
    .help = Warte, bis das fertig ist.
install_folder_unsafe = Andere Personen dürfen in den Ordner für installierte Programme schreiben, deshalb verwendet { -cortexkit } ihn nicht: { $folder }.
    .help = Entzieh allen außer dir die Berechtigung, dort zu schreiben.
install_records_damaged = Die Aufzeichnungen über die installierten Agentenprogramme sind beschädigt.
    .help = Installiere die Programme noch einmal. Deine Chats bleiben erhalten.
program_in_use = { $program } kann noch nicht entfernt werden, weil Chats es verwenden.
    .help = Warte, bis sie fertig sind, oder stoppe sie.
version_list_old = Die Liste der geprüften Agentenprogramme ist am { DAY($since) } abgelaufen, und es konnte keine neuere geladen werden.
    .help = Prüfe die Internetverbindung und versuch es dann noch einmal.
version_list_missing = Die Liste der geprüften Agentenprogramme konnte noch nicht geladen werden.
    .help = Prüfe die Internetverbindung und versuch es dann noch einmal.
version_list_damaged = Der Liste der geprüften Agentenprogramme ist nicht zu trauen, deshalb wird nichts daraus installiert.
    .help = Versuch es später noch einmal.
clock_wrong = { $computer ->
        [here] Die Uhr dieses Computers geht anscheinend falsch. Sie zeigt { $shown }.
        [unnamed] Die Uhr auf dem betroffenen Computer geht anscheinend falsch. Sie zeigt { $shown }.
       *[other] Die Uhr von { $computer } geht anscheinend falsch. Sie zeigt { $shown }.
    }
    .help = Stell Datum und Uhrzeit richtig ein.
newer_cortexkit_needed = { $program ->
        [missing] Dafür ist eine neuere Version von { -cortexkit } nötig.
       *[other] { $program } braucht eine neuere Version von { -cortexkit }.
    }
    .help = Installiere die Updates.
installation_damaged = Ein Teil von „{ -third-party-harnesses }“ fehlt oder wurde verändert.
    .help = Installiere „{ -third-party-harnesses }“ noch einmal. Deine Chats bleiben erhalten.
others_can_read = { $computer ->
        [here] Andere Personen, die diesen Computer verwenden, können deine Chats lesen: { $folder }.
        [unnamed] Andere Personen, die den Computer verwenden, können deine Chats lesen: { $folder }.
       *[other] Andere Personen, die { $computer } verwenden, können deine Chats lesen: { $folder }.
    }
    .help = Entzieh allen außer dir die Berechtigung, diesen Ordner zu lesen.
