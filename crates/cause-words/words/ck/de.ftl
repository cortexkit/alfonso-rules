network_clock_wrong = { $at ->
        [missing] Die Uhr dieses Computers geht möglicherweise falsch.
       *[other] Die Uhr dieses Computers geht möglicherweise falsch. Sie zeigt { $at } an.
    }
    .help = Stell die Uhr richtig und versuch es dann noch einmal.

account_deletion_pending = { $at ->
        [missing] Dein { -cortexkit }-Konto ist zum Löschen vorgemerkt.
       *[other] Dein { -cortexkit }-Konto ist zum Löschen vorgemerkt. Es wird frühestens am { DAY($at) } gelöscht.
    }
    .help = Stopp die Löschung, wenn du dein Konto behalten willst.
account_has_no_password = { $computer ->
        [here] Dein Benutzerkonto auf diesem Computer hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
        [unnamed] Dein Benutzerkonto auf dem Computer hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
       *[other] Dein Benutzerkonto auf { $computer } hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
    }
    .help = Leg für das Benutzerkonto ein Passwort fest und versuch es dann noch einmal.
administrator_needed = { $computer ->
        [here] Dein Benutzerkonto auf diesem Computer darf diese Änderung nicht vornehmen.
        [unnamed] Dein Benutzerkonto auf dem Computer darf diese Änderung nicht vornehmen.
       *[other] Dein Benutzerkonto auf { $computer } darf diese Änderung nicht vornehmen.
    }
    .help = Wer auf dem Computer ein Administratorkonto hat, kann die Einrichtung abschließen.
agent_bad_command = Der Diagnoseassistent kann das gerade nicht ausführen.
agent_busy = Der Diagnoseassistent antwortet noch.
    .help = Warte auf die Antwort oder stopp sie.
agent_failed = Der Diagnoseassistent konnte nicht weitermachen.
    .help = Wenn du noch Hilfe brauchst, fang ein neues Gespräch mit ihm an.
agent_provider_failed = Der KI-Anbieter hat deine Frage an den Diagnoseassistenten nicht beantwortet.
    .help = Versuch es später noch einmal.
agent_setup_failed = Der Diagnoseassistent konnte nicht installiert werden.
    .help = Prüfe die Internetverbindung und versuch es dann noch einmal.
agent_sign_in_failed = Der Diagnoseassistent konnte die neue Anmeldung nicht verwenden.
    .help = Prüfe, ob das Konto oder der Schlüssel stimmt, und versuch es dann noch einmal.
agent_sign_in_needed = Der Diagnoseassistent braucht eine eigene Anmeldung.
    .help = Melde dich für ihn an oder gib ihm einen API-Schlüssel.
already_opened = Die Einrichtung hat die App schon einmal geöffnet und kann sie kein zweites Mal prüfen.
    .help = Öffne die App selbst.
app_being_placed = Die neue Version der App wird gerade installiert.
app_changed = { $app ->
        [missing] Eine App wurde nach der Installation verändert.
       *[other] { $app } wurde nach der Installation verändert.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie bringt die richtige App zurück.
app_did_not_open = Die App hat die Prüfung bestanden, ließ sich aber nicht öffnen.
    .help = Versuch noch einmal, sie zu öffnen.
app_files_differ = Die Dateien der App sind nicht die, die heruntergeladen und geprüft wurden. Deshalb wurde die App nicht geöffnet.
    .help = Führ die Einrichtung noch einmal aus, bevor du die App öffnest. Sie bringt die richtige zurück.
app_is_open = Die App oder ein Teil davon läuft noch, deshalb ist die neue Version noch nicht installiert.
    .help = Beende die App. Danach kann die neue Version installiert werden.
app_link_changed = { $app ->
        [missing] Eine App öffnet jetzt ein anderes Programm als das, das installiert wurde.
       *[other] { $app } öffnet jetzt ein anderes Programm als das, das installiert wurde.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie bringt die richtige App zurück.
app_missing = { $app ->
        [missing] Eine App, die installiert war, fehlt jetzt.
       *[other] { $app } war installiert, fehlt jetzt aber.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie bringt die richtige App zurück.
app_not_placed = Die neue Version der App wurde heruntergeladen, konnte aber nicht installiert werden.
    .help = Starte das Update noch einmal.
app_only = Die Sicherheitsstufe erlaubt es nicht, deine Computer auf diesem Weg zusammenzuführen.
    .help = Mach es in Alfonso.
app_state_unknown = Es war nicht klar, ob die App offen war. Deshalb hat das Update sie nicht angerührt.
    .help = Die neue Version der App kommt mit dem nächsten Update.
approval_timed_out = Auf „Bestätige, dass du es bist“ hat niemand rechtzeitig geantwortet.
    .help = Versuch es noch einmal und beantworte dann die Frage.
approved_settings_unreadable = { -cortexkit } kann deine genehmigten Einstellungen nicht lesen.
    .help = Genehmige die Einstellungen noch einmal.
asked_too_often = Bei „Bestätige, dass du es bist“ wurde gerade eben mit Nein geantwortet, deshalb muss die nächste Frage warten.
    .help = { $wait ->
        [missing] Versuch es gleich noch einmal.
       *[other] Versuch es in { $wait } noch einmal.
    }
backup_not_possible = { -cortexkit } konnte vor dem Update keine Sicherung machen, deshalb wurde nichts aktualisiert.
    .help = Prüfe, ob der Speicher voll ist, bevor du dich für ein Update ohne Sicherung entscheidest.
bad_args = Diese Version von { -cortexkit } versteht die Anfrage nicht und kann deine Computer deshalb nicht zusammenführen.
    .help = Aktualisiere { -cortexkit }.
bootstrap_release_mismatch = Dieses Installationsprogramm passt nicht zu der Version von { -cortexkit }, die es installieren soll.
    .help = Lade das neueste Installationsprogramm herunter und starte dieses.
cancel_hub_has_other_members = { $computer ->
        [here] Dieser Computer kann nicht wieder sein eigener Hauptcomputer werden.
        [unnamed] Der Computer kann nicht wieder sein eigener Hauptcomputer werden.
       *[other] { $computer } kann nicht wieder sein eigener Hauptcomputer werden.
    }
    .help = Sieh nach, welche Computer ihn als Hauptcomputer verwenden und ob er noch mit anderen Computern zusammengeführt ist.
cancel_hub_move_held = Der Wechsel des Hauptcomputers ist noch nicht abgeschlossen.
    .help = Warte, bis er abgeschlossen ist, und versuch es dann noch einmal.
cancel_hub_unavailable = Das Zusammenführen lässt sich noch nicht abbrechen, weil es keine Verbindung zu deinem Hauptcomputer gibt.
    .help = Versuch es gleich noch einmal.
cancel_join_changed = Während die Frage zur Bestätigung offen war, hat sich beim Zusammenführen deiner Computer etwas geändert.
    .help = Versuch noch einmal, das Zusammenführen abzubrechen.
cancel_pending = { $computer ->
        [here] Dieser Computer wird gerade wieder sein eigener Hauptcomputer.
        [unnamed] Der Computer wird gerade wieder sein eigener Hauptcomputer.
       *[other] { $computer } wird gerade wieder sein eigener Hauptcomputer.
    }
    .help = Wiederhole den Befehl zum Abbrechen, um das Ergebnis zu sehen.
cancel_unavailable = { $computer ->
        [here] Diese Version von { -cortexkit } kann diesen Computer nicht wieder zu seinem eigenen Hauptcomputer machen.
        [unnamed] Diese Version von { -cortexkit } kann den Computer nicht wieder zu seinem eigenen Hauptcomputer machen.
       *[other] Diese Version von { -cortexkit } kann { $computer } nicht wieder zu seinem eigenen Hauptcomputer machen.
    }
    .help = Aktualisiere { -cortexkit }.
cancel_unconfirmed = Es ist nicht klar, ob das Zusammenführen abgebrochen wurde.
    .help = Sieh nach, welchen Hauptcomputer du verwendest, bevor du es noch einmal versuchst.
cancel_verify_declined = Das Zusammenführen wurde nicht abgebrochen, weil nicht bestätigt wurde, dass du es bist.
    .help = Wenn du es abbrechen willst, versuch es noch einmal und beantworte die Frage.
cancel_verify_unavailable = { $computer ->
        [here] Das Zusammenführen wurde nicht abgebrochen, weil „Bestätige, dass du es bist“ auf diesem Computer nicht angezeigt werden konnte.
        [unnamed] Das Zusammenführen wurde nicht abgebrochen, weil „Bestätige, dass du es bist“ auf dem Computer nicht angezeigt werden konnte.
       *[other] Das Zusammenführen wurde nicht abgebrochen, weil „Bestätige, dass du es bist“ auf { $computer } nicht angezeigt werden konnte.
    }
    .help = Versuch es noch einmal, wenn du an dem Computer bist.
cannot_verify = { $computer ->
        [here] „Bestätige, dass du es bist“ konnte auf diesem Computer nicht angezeigt werden, deshalb wurde nichts genehmigt.
        [unnamed] „Bestätige, dass du es bist“ konnte auf dem Computer nicht angezeigt werden, deshalb wurde nichts genehmigt.
       *[other] „Bestätige, dass du es bist“ konnte auf { $computer } nicht angezeigt werden, deshalb wurde nichts genehmigt.
    }
    .help = Versuch es noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
check_diagnostic = { $module ->
        [missing] Die Prüfung hat Einzelheiten notiert, die helfen können, wenn du Unterstützung brauchst.
       *[other] Die Prüfung hat zu „{ $module }“ Einzelheiten notiert, die helfen können, wenn du Unterstützung brauchst.
    }
check_failed = { $module ->
        [missing] Ein Teil der Prüfung konnte nicht abgeschlossen werden.
       *[other] Die Prüfung von „{ $module }“ konnte nicht abgeschlossen werden.
    }
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
check_skipped = { $module ->
        [missing] Ein Teil der Prüfung lief nicht vollständig.
       *[other] Die Prüfung von „{ $module }“ lief nicht vollständig.
    }
check_timed_out = { $module ->
        [missing] Ein Teil der Prüfung hat zu lange gedauert.
       *[other] Die Prüfung von „{ $module }“ hat zu lange gedauert.
    }
    .help = Lass { -cortexkit } sich gleich noch einmal selbst prüfen.
ckni = Beim Zusammenführen deiner Computer musst du Fragen beantworten, und dieses Programm kann keine stellen.
    .help = Mach es in Alfonso.
computer_not_supported = Für diese Art von Computer gibt es { -cortexkit } nicht.
computer_unavailable = { $computer ->
        [missing] Der Computer ist nicht erreichbar. Vielleicht ist er ausgeschaltet, im Ruhezustand oder offline.
        [unnamed] Der Computer ist nicht erreichbar. Vielleicht ist er ausgeschaltet, im Ruhezustand oder offline.
       *[other] { $computer } ist nicht erreichbar. Vielleicht ist er ausgeschaltet, im Ruhezustand oder offline.
    }
    .help = Prüfe, ob er eingeschaltet und verbunden ist, und versuch es dann noch einmal.
contents_unread = { $computer ->
        [here] { -cortexkit } konnte nicht herausfinden, welche Fonsos und Projekte es auf diesem Computer gibt.
        [unnamed] { -cortexkit } konnte nicht herausfinden, welche Fonsos und Projekte es auf dem Computer gibt.
       *[other] { -cortexkit } konnte nicht herausfinden, welche Fonsos und Projekte es auf { $computer } gibt.
    }
    .help = Versuch es gleich noch einmal.
core_update_incomplete = { $updated ->
        [missing] { $not_updated ->
                [missing] Der { -cortexkit }-Dienst ist aktualisiert, aber das Programm „ck“ hat noch seine alte Version.
               *[other] Der { -cortexkit }-Dienst ist aktualisiert, aber das Programm „ck“ hat noch seine alte Version. Noch nicht aktualisiert: { $not_updated }.
            }
       *[other] { $not_updated ->
                [missing] Der { -cortexkit }-Dienst ist aktualisiert, aber das Programm „ck“ hat noch seine alte Version. Schon aktualisiert: { $updated }.
               *[other] Der { -cortexkit }-Dienst ist aktualisiert, aber das Programm „ck“ hat noch seine alte Version. Schon aktualisiert: { $updated }. Noch nicht aktualisiert: { $not_updated }.
            }
    }
    .help = Starte das Update noch einmal, um es abzuschließen.
daemon_busy = Der { -cortexkit }-Dienst läuft, hat aber nicht rechtzeitig geantwortet.
    .help = Lass { -cortexkit } sich gleich noch einmal selbst prüfen.
daemon_connection_lost = Die Verbindung zum { -cortexkit }-Dienst ist während der Prüfung abgebrochen.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen.
daemon_cpu_high = Der { -cortexkit }-Dienst lastet den Prozessor stärker aus als sonst. Du musst nichts tun.
daemon_not_answering = Der { -cortexkit }-Dienst antwortet nicht.
    .help = Starte den Dienst noch einmal. Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
daemon_override_not_answering = Der { -cortexkit }-Dienst, der für diese Prüfung gewählt wurde, antwortet nicht.
    .help = Prüfe, ob der richtige gewählt wurde.
declined = Deine Computer wurden nicht zusammengeführt, weil nicht bestätigt wurde, dass du es bist.
    .help = Versuch es noch einmal und beantworte dann die Frage.
devices_unavailable = Deine gekoppelten Computer lassen sich noch nicht anzeigen, weil „{ -connected-devices }“ nicht geantwortet hat.
    .help = Versuch es gleich noch einmal.
disk_low_space = { $free ->
        [missing] Der Speicher, den { -cortexkit } verwendet, ist fast voll.
       *[other] Der Speicher, den { -cortexkit } verwendet, ist fast voll. Nur noch { $free } sind frei.
    }
    .help = Schaff etwas Platz.
disk_too_full = { $needed ->
        [missing] Es ist nicht genug Speicherplatz frei.
       *[other] Es ist nicht genug Speicherplatz frei. Nötig sind { $needed }.
    }
    .help = Schaff etwas Platz und versuch es dann noch einmal.
doctor_context_refused = Die Prüfung konnte die zusätzlichen Angaben nicht verwenden, die sie bekommen hat.
    .help = Lass { -cortexkit } sich selbst prüfen, aber ohne diese Angaben.
doctor_nested_fix_refused = Der Diagnoseassistent kann diese Reparatur nicht selbst starten.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen und wähle die Reparatur dort.
doctor_usage = Beim Start der Prüfung haben Optionen gefehlt oder die gewählten Optionen passen nicht zusammen.
    .help = Sieh nach, welche Optionen es gibt.
download_damaged = Die heruntergeladene Datei ist beschädigt oder nicht die richtige.
    .help = Lade sie noch einmal herunter.
download_failed = Der Download wurde nicht fertig.
    .help = Prüfe die Internetverbindung und versuch es dann noch einmal.
download_missing = Die Einrichtung kann die App nicht prüfen, weil die heruntergeladene Datei nicht mehr da ist.
    .help = Öffne die App selbst.
drain_press_r = Drücke R, um den Teil sofort neu zu starten.
drain_restarting_now = „{ $module }“ startet jetzt neu. Nur was gerade geschrieben wird, wird noch einmal geschrieben.
drain_time = { $unit ->
        [second] { $count ->
                [one] 1 Sekunde
               *[other] { $count } Sekunden
            }
       *[other] { $count ->
                [one] 1 Minute
               *[other] { $count } Minuten
            }
    }
drain_wait_general = „{ $module }“ schließt vor dem Neustart noch laufende Arbeit ab. Das dauert höchstens noch { $left }.
drain_wait_legacy = „{ $module }“ schließt vor dem Neustart noch laufende Arbeit ab. Das dauert höchstens { $limit }.
drain_wait_named = { $phase ->
        [answer] „{ $module }“ wartet vor dem Neustart bei jeder dieser Arbeiten nur auf das Ende des laufenden Schritts: { $work }. Die Arbeit an der ältesten Antwort läuft schon { $age }. Bis zum Neustart sind es höchstens noch { $left }.
        [tool] „{ $module }“ wartet vor dem Neustart bei jeder dieser Arbeiten nur auf das Ende des laufenden Schritts: { $work }. Der älteste Werkzeugaufruf läuft schon { $age }. Bis zum Neustart sind es höchstens noch { $left }.
       *[other] „{ $module }“ wartet vor dem Neustart bei jeder dieser Arbeiten nur auf das Ende des laufenden Schritts: { $work }. Die Arbeit läuft schon { $age }. Bis zum Neustart sind es höchstens noch { $left }.
    }
drain_work_count = { $kind ->
        [chat] { $count ->
                [0] einige Antworten
                [one] eine Antwort
               *[other] { $count } Antworten
            }
        [worker] { $count ->
                [0] einige Aufgaben von Hilfsagenten
                [one] eine Aufgabe eines Hilfsagenten
               *[other] { $count } Aufgaben von Hilfsagenten
            }
        [consultation] { $count ->
                [0] einige Beratungen
                [one] eine Beratung
               *[other] { $count } Beratungen
            }
        [side_question] { $count ->
                [0] einige Zwischenfragen
                [one] eine Zwischenfrage
               *[other] { $count } Zwischenfragen
            }
        [automation] { $count ->
                [0] einige Automatisierungen
                [one] eine Automatisierung
               *[other] { $count } Automatisierungen
            }
        [summary] { $count ->
                [0] einige Zusammenfassungen
                [one] eine Zusammenfassung
               *[other] { $count } Zusammenfassungen
            }
       *[other] { $count ->
                [0] einige andere Aufgaben
                [one] eine andere Aufgabe
               *[other] { $count } andere Aufgaben
            }
    }
drain_work_more = { $count ->
        [0] einige weitere Aufgaben
        [one] eine weitere Aufgabe
       *[other] { $count } weitere Aufgaben
    }
files_not_saved = Die Einrichtung konnte eine Datei nicht speichern, die sie braucht.
    .help = Prüfe, ob der Speicher voll ist und ob dein Benutzerkonto dort Dateien speichern darf. Versuch es dann noch einmal.
fix_applied = Der Teil meldet, dass die Reparatur ausgeführt ist.
fix_failed = Der Teil konnte die Reparatur nicht ausführen.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen.
fix_finding_gone = Das Problem, für das diese Reparatur gedacht war, besteht nicht mehr.
fix_no_result = Es ist nicht klar, ob die Reparatur geklappt hat, weil der Teil nichts gemeldet hat.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen, bevor du die Reparatur wiederholst.
fix_not_available = Für dieses Problem gibt es keine Reparatur zur Auswahl.
    .help = Lies, was die Prüfung dazu rät.
fix_not_safe_to_run = Die Reparatur wurde nicht ausgeführt, weil das nicht gefahrlos möglich war.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen, bevor du die Reparatur wiederholst.
fix_not_verified = Der Teil konnte für die Reparatur nicht gestoppt werden, weil nicht bestätigt wurde, dass du es bist.
    .help = Versuch es noch einmal und beantworte dann die Frage.
fix_plan_changed = Die Reparatur würde jetzt etwas anderes tun als das, was du dir angesehen hast.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen und sieh dir die neue Reparatur an.
fix_program_changed = Das Programm des Teils hat sich inzwischen geändert, deshalb wurde die Reparatur nicht gestartet.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen, bevor du die Reparatur wiederholst.
fix_refused = Der Teil hat die Reparatur abgelehnt.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen, bevor du die Reparatur wiederholst.
fix_restart_failed = Nach der Reparatur ließ sich der Teil nicht in den Zustand von vorher zurückbringen: laufend oder gestoppt.
    .help = Sieh nach, ob er läuft, und starte ihn, wenn du ihn brauchst.
fix_risky_not_allowed = Diese Reparatur ist riskant, deshalb läuft sie nur, wenn du sie erlaubst.
    .help = Lies, was sie tut, bevor du sie erlaubst.
fix_stop_failed = Der Teil ließ sich für die Reparatur nicht stoppen.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen, bevor du die Reparatur wiederholst.
folder_has_unknown_files = { $folder ->
        [missing] Der Ordner für { -cortexkit } ist nicht leer, und die Einrichtung kennt den Inhalt nicht.
       *[other] Der Ordner { $folder } für { -cortexkit } ist nicht leer, und die Einrichtung kennt den Inhalt nicht.
    }
folder_permissions = { $computer ->
        [here] Andere Benutzerkonten auf diesem Computer haben vielleicht Zugriff auf Dateien von { -cortexkit }.
        [unnamed] Andere Benutzerkonten auf dem Computer haben vielleicht Zugriff auf Dateien von { -cortexkit }.
       *[other] Andere Benutzerkonten auf { $computer } haben vielleicht Zugriff auf Dateien von { -cortexkit }.
    }
    .help = Sorg dafür, dass nur dein eigenes Benutzerkonto die Dateien und Ordner von { -cortexkit } öffnen kann.
fonso_stays_behind = { $fonso ->
        [missing] { $name ->
                [missing] Ein Fonso kommt nicht mit.
               *[other] { $name } kommt nicht mit.
            }
        [unnamed] Ein Fonso kommt nicht mit.
       *[other] { $fonso } kommt nicht mit.
    }
    .help = { $computer ->
        [missing] { $computer_name ->
                [missing] Dieser Fonso läuft auf einem anderen Computer.
               *[other] Dieser Fonso läuft auf { $computer_name }.
            }
        [unnamed] Dieser Fonso läuft auf einem anderen Computer.
       *[other] Dieser Fonso läuft auf { $computer }.
    }
hub_change_refused = „{ -connected-devices }“ hat den Wechsel zum anderen Hauptcomputer abgelehnt.
    .help = Sieh nach, ob es auf allen deinen Computern Updates gibt, und versuch es dann noch einmal.
hub_change_unconfirmed = Es ist nicht klar, welchen Hauptcomputer du jetzt verwendest.
    .help = Sieh nach, bevor du es noch einmal versuchst.
hub_changed = { $computer ->
        [missing] Der andere Computer hat zu einem anderen Hauptcomputer gewechselt, während du die beiden zusammengeführt hast.
        [unnamed] Der andere Computer hat zu einem anderen Hauptcomputer gewechselt, während du die beiden zusammengeführt hast.
       *[other] { $computer } hat zu einem anderen Hauptcomputer gewechselt, während du die beiden zusammengeführt hast.
    }
    .help = Versuch es noch einmal und sieh dir dabei neu an, was mitkommt.
hub_not_named = { $computer ->
        [missing] Der andere Computer hat noch nicht mitgeteilt, welchen Hauptcomputer er verwendet.
        [unnamed] Der andere Computer hat noch nicht mitgeteilt, welchen Hauptcomputer er verwendet.
       *[other] { $computer } hat noch nicht mitgeteilt, welchen Hauptcomputer er verwendet.
    }
    .help = Prüfe, ob er eingeschaltet und verbunden ist, und versuch es dann noch einmal.
hub_peer_away = { $computer ->
        [here] { $main_computer ->
                [missing] Dieser Computer hat keine Verbindung zu deinem Hauptcomputer. Bis sie wieder da ist, ändert sich auf diesem Computer in geteilten Projekten nichts.
                [unnamed] Dieser Computer hat keine Verbindung zu deinem Hauptcomputer. Bis sie wieder da ist, ändert sich auf diesem Computer in geteilten Projekten nichts.
               *[other] Dieser Computer hat keine Verbindung zu deinem Hauptcomputer { $main_computer }. Bis sie wieder da ist, ändert sich auf diesem Computer in geteilten Projekten nichts.
            }
        [unnamed] { $main_computer ->
                [missing] Der Computer hat keine Verbindung zu deinem Hauptcomputer. Bis sie wieder da ist, ändert sich auf dem Computer in geteilten Projekten nichts.
                [unnamed] Der Computer hat keine Verbindung zu deinem Hauptcomputer. Bis sie wieder da ist, ändert sich auf dem Computer in geteilten Projekten nichts.
               *[other] Der Computer hat keine Verbindung zu deinem Hauptcomputer { $main_computer }. Bis sie wieder da ist, ändert sich auf dem Computer in geteilten Projekten nichts.
            }
       *[other] { $main_computer ->
                [missing] { $computer } hat keine Verbindung zu deinem Hauptcomputer. Bis sie wieder da ist, ändert sich auf { $computer } in geteilten Projekten nichts.
                [unnamed] { $computer } hat keine Verbindung zu deinem Hauptcomputer. Bis sie wieder da ist, ändert sich auf { $computer } in geteilten Projekten nichts.
               *[other] { $computer } hat keine Verbindung zu deinem Hauptcomputer { $main_computer }. Bis sie wieder da ist, ändert sich auf { $computer } in geteilten Projekten nichts.
            }
    }
    .help = Prüfe, ob dein Hauptcomputer eingeschaltet und verbunden ist.
hub_signed_out = { $computer ->
        [here] { $main_computer ->
                [missing] Die Anmeldung dieses Computers bei deinem { -cortexkit }-Konto gilt nicht mehr. Deshalb gibt es keine Verbindung zu deinem Hauptcomputer.
                [unnamed] Die Anmeldung dieses Computers bei deinem { -cortexkit }-Konto gilt nicht mehr. Deshalb gibt es keine Verbindung zu deinem Hauptcomputer.
               *[other] Die Anmeldung dieses Computers bei deinem { -cortexkit }-Konto gilt nicht mehr. Deshalb gibt es keine Verbindung zu deinem Hauptcomputer { $main_computer }.
            }
        [unnamed] { $main_computer ->
                [missing] Die Anmeldung des Computers bei deinem { -cortexkit }-Konto gilt nicht mehr. Deshalb gibt es keine Verbindung zu deinem Hauptcomputer.
                [unnamed] Die Anmeldung des Computers bei deinem { -cortexkit }-Konto gilt nicht mehr. Deshalb gibt es keine Verbindung zu deinem Hauptcomputer.
               *[other] Die Anmeldung des Computers bei deinem { -cortexkit }-Konto gilt nicht mehr. Deshalb gibt es keine Verbindung zu deinem Hauptcomputer { $main_computer }.
            }
       *[other] { $main_computer ->
                [missing] Die Anmeldung von { $computer } bei deinem { -cortexkit }-Konto gilt nicht mehr. Deshalb gibt es keine Verbindung zu deinem Hauptcomputer.
                [unnamed] Die Anmeldung von { $computer } bei deinem { -cortexkit }-Konto gilt nicht mehr. Deshalb gibt es keine Verbindung zu deinem Hauptcomputer.
               *[other] Die Anmeldung von { $computer } bei deinem { -cortexkit }-Konto gilt nicht mehr. Deshalb gibt es keine Verbindung zu deinem Hauptcomputer { $main_computer }.
            }
    }
    .help = { $computer ->
        [here] Melde dich auf diesem Computer neu an.
        [unnamed] Melde dich auf dem Computer neu an.
       *[other] Melde dich auf { $computer } neu an.
    }
guards_pending = Deine Computer können noch nicht synchronisiert werden, weil ein Teil von { -cortexkit } auf diesem Computer die Berechtigungen, die auf allen deinen Computern gelten, noch nicht ausgesetzt hat.
    .help = Aktualisiere { -cortexkit } auf diesem Computer und versuch es dann noch einmal.
hub_unavailable = { $computer ->
        [missing] Dein Hauptcomputer hat nicht geantwortet.
        [unnamed] Dein Hauptcomputer hat nicht geantwortet.
       *[other] Dein Hauptcomputer { $computer } hat nicht geantwortet.
    }
    .help = Prüfe, ob er eingeschaltet und verbunden ist, und versuch es dann noch einmal.
hub_unknown = { $computer ->
        [missing] Es ist nicht klar, welchen Hauptcomputer der andere Computer verwendet.
        [unnamed] Es ist nicht klar, welchen Hauptcomputer der andere Computer verwendet.
       *[other] Es ist nicht klar, welchen Hauptcomputer { $computer } verwendet.
    }
    .help = Sieh nach, ob es auf allen deinen Computern Updates gibt, und versuch es dann noch einmal.
hub_verify_busy = { -cortexkit } wartet noch auf eine Antwort im vorherigen Fenster „Bestätige, dass du es bist“.
    .help = Beantworte oder schließ diese Frage und versuch es dann noch einmal.
hub_verify_needs_password = { $computer ->
        [here] Dein Benutzerkonto auf diesem Computer hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
        [unnamed] Dein Benutzerkonto auf dem Computer hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
       *[other] Dein Benutzerkonto auf { $computer } hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
    }
    .help = Leg für das Benutzerkonto ein Passwort fest und versuch es dann noch einmal.
hub_verify_needs_service = { $computer ->
        [here] „Bestätige, dass du es bist“ funktioniert auf diesem Computer nicht, weil der Teil von Linux fehlt, der nach Passwörtern fragt.
        [unnamed] „Bestätige, dass du es bist“ funktioniert auf dem Computer nicht, weil der Teil von Linux fehlt, der nach Passwörtern fragt.
       *[other] „Bestätige, dass du es bist“ funktioniert auf { $computer } nicht, weil der Teil von Linux fehlt, der nach Passwörtern fragt.
    }
    .help = Wer auf dem Computer ein Administratorkonto hat, kann ihn installieren. Das Paket heißt unter Ubuntu und Debian „polkitd“ und unter Fedora und Red Hat „polkit“. Der Desktop braucht außerdem ein eigenes Fenster für Passwörter, zum Beispiel „polkit-kde-agent-1“. Versuch es dann noch einmal.
hub_verify_needs_setup = { $computer ->
        [here] Dieser Computer ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
        [unnamed] Der Computer ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
       *[other] { $computer } ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie ergänzt, was fehlt.
hub_verify_no_presence = { $computer ->
        [here] „Bestätige, dass du es bist“ konnte auf diesem Computer nicht angezeigt werden.
        [unnamed] „Bestätige, dass du es bist“ konnte auf dem Computer nicht angezeigt werden.
       *[other] „Bestätige, dass du es bist“ konnte auf { $computer } nicht angezeigt werden.
    }
    .help = Entsperre dort den Bildschirm und versuch es dann direkt am Computer noch einmal.
hub_verify_root_user = { $computer ->
        [here] { -cortexkit } läuft auf diesem Computer mit dem Benutzerkonto „root“, und dafür funktioniert „Bestätige, dass du es bist“ nicht.
        [unnamed] { -cortexkit } läuft auf dem Computer mit dem Benutzerkonto „root“, und dafür funktioniert „Bestätige, dass du es bist“ nicht.
       *[other] { -cortexkit } läuft auf { $computer } mit dem Benutzerkonto „root“, und dafür funktioniert „Bestätige, dass du es bist“ nicht.
    }
    .help = Installiere und verwende { -cortexkit } mit deinem eigenen Benutzerkonto.
hub_verify_timed_out = Auf „Bestätige, dass du es bist“ hat niemand rechtzeitig geantwortet.
    .help = Versuch es noch einmal und beantworte dann die Frage.
install_layout_old = Das Programm „ck“ liegt noch an seinem alten Ort auf dem Computer.
    .help = Führ die Einrichtung noch einmal aus. Sie legt das Programm an seinen neuen Ort.
install_records_unreadable = { -cortexkit } kann nicht aktualisiert werden, weil sich nicht lesen lässt, was installiert ist.
    .help = Lass { -cortexkit } sich selbst prüfen und versuch es dann noch einmal.
installation_needs_repair = { $computer ->
        [here] Auf diesem Computer stimmt etwas mit { -cortexkit } nicht, deshalb kann die Einrichtung noch nichts daran ändern.
        [unnamed] Auf dem Computer stimmt etwas mit { -cortexkit } nicht, deshalb kann die Einrichtung noch nichts daran ändern.
       *[other] Auf { $computer } stimmt etwas mit { -cortexkit } nicht, deshalb kann die Einrichtung noch nichts daran ändern.
    }
    .help = Lass { -cortexkit } sich selbst prüfen und führ die Reparaturen aus, die es anbietet. Versuch es dann noch einmal.
installer_too_new = Die Version, die sich im Moment herunterladen lässt, ist für dieses Installationsprogramm zu alt.
    .help = Versuch es später noch einmal.
intel_local_ai_unavailable = { $computer ->
        [here] „{ -local-ai-engine }“ braucht einen Mac mit Apple-Chip. Auf diesem Computer findet die Suche genau die eingegebenen Wörter. Ein Anbieter im Internet übernimmt die Sprachverarbeitung.
        [unnamed] „{ -local-ai-engine }“ braucht einen Mac mit Apple-Chip. Auf dem Computer findet die Suche genau die eingegebenen Wörter. Ein Anbieter im Internet übernimmt die Sprachverarbeitung.
       *[other] „{ -local-ai-engine }“ braucht einen Mac mit Apple-Chip. Auf { $computer } findet die Suche genau die eingegebenen Wörter. Ein Anbieter im Internet übernimmt die Sprachverarbeitung.
    }
intel_packages_pending = { -cortexkit } für Macs mit Intel-Chip kommt noch. Noch nicht zum Herunterladen bereit: { $parts }.
issue_no_targets = Es gibt keinen Bericht, der sich auf GitHub veröffentlichen lässt.
issue_not_confirmed = Es ist nicht klar, ob der Bericht auf GitHub veröffentlicht wurde.
    .help = Sieh auf GitHub nach, ob er dort ist, bevor du es noch einmal versuchst.
issue_preview_changed = Der Bericht hat sich seit der Vorschau geändert, oder er würde jetzt woandershin gehen.
    .help = Sieh dir eine neue Vorschau an.
issue_sign_in_unavailable = Der Bericht konnte nicht veröffentlicht werden, weil du bei GitHub CLI nicht angemeldet bist.
    .help = Melde dich bei GitHub CLI an und versuch es dann noch einmal.
join_agent_archived_in_fleet = Ein Fonso, der mitkommen soll, ist auf einem anderen deiner Computer archiviert.
    .help = Hol ihn dort zurück und versuch es dann noch einmal.
join_agent_conflict = Ein Fonso, der mitkommen soll, hat auf deinen anderen Computern eine andere Aufgabe oder berichtet dort an einen anderen Fonso.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
join_agent_held_in_fleet = Ein Fonso, der mitkommen soll, läuft schon auf einem anderen deiner Computer.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
join_agent_name_unavailable = { $computer ->
        [here] Für einen der Fonsos auf diesem Computer wurde kein freier Name gefunden.
        [unnamed] Für einen der Fonsos auf dem Computer wurde kein freier Name gefunden.
       *[other] Für einen der Fonsos auf { $computer } wurde kein freier Name gefunden.
    }
    .help = Gib ihm einen anderen Namen und versuch es dann noch einmal.
join_agent_retired_in_fleet = { $computer ->
        [here] Ein Fonso, der auf diesem Computer arbeitet, ist auf deinen anderen Computern im Ruhestand.
        [unnamed] Ein Fonso, der auf dem Computer arbeitet, ist auf deinen anderen Computern im Ruhestand.
       *[other] Ein Fonso, der auf { $computer } arbeitet, ist auf deinen anderen Computern im Ruhestand.
    }
    .help = { $computer ->
        [here] Schick ihn auch auf diesem Computer in den Ruhestand und versuch es dann noch einmal.
        [unnamed] Schick ihn auch auf dem Computer in den Ruhestand und versuch es dann noch einmal.
       *[other] Schick ihn auch auf { $computer } in den Ruhestand und versuch es dann noch einmal.
    }
join_archived_agents_present = { $computer ->
        [here] Ein Fonso auf diesem Computer ist archiviert und kann deshalb nicht mitkommen.
        [unnamed] Ein Fonso auf dem Computer ist archiviert und kann deshalb nicht mitkommen.
       *[other] Ein Fonso auf { $computer } ist archiviert und kann deshalb nicht mitkommen.
    }
    .help = Hol ihn zuerst zurück und versuch es dann noch einmal.
join_hub_replaced = Du verwendest jetzt einen anderen Hauptcomputer als zu Beginn des Zusammenführens.
    .help = Wähle wieder den früheren Hauptcomputer und versuch es dann noch einmal.
join_member_removed = { $computer ->
        [here] Dieser Computer wurde vor einiger Zeit aus dem Verbund deiner Computer entfernt.
        [unnamed] Der Computer wurde vor einiger Zeit aus dem Verbund deiner Computer entfernt.
       *[other] { $computer } wurde vor einiger Zeit aus dem Verbund deiner Computer entfernt.
    }
    .help = Erlaube den Beitritt auf einem deiner anderen Computer wieder und versuch es dann noch einmal.
join_not_cancellable = Das Zusammenführen deiner Computer hat schon begonnen und lässt sich nicht mehr abbrechen.
join_record_refused = Deine anderen Computer haben etwas nicht angenommen, das mitkommen soll.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
join_residence_unknown = { $computer ->
        [here] { -cortexkit } weiß noch nicht sicher, welche Fonsos auf diesem Computer laufen.
        [unnamed] { -cortexkit } weiß noch nicht sicher, welche Fonsos auf dem Computer laufen.
       *[other] { -cortexkit } weiß noch nicht sicher, welche Fonsos auf { $computer } laufen.
    }
    .help = Versuch es gleich noch einmal.
join_unconfirmed = Es ist nicht klar, ob das Zusammenführen deiner Computer begonnen hat.
    .help = Sieh nach, welchen Hauptcomputer du verwendest, bevor du es noch einmal versuchst.
list_not_usable = Die Liste der neuen Versionen war nicht verwendbar.
    .help = Versuch es später noch einmal.
lists_parted = { $computer ->
        [missing] Deine Computer sind nicht mehr synchron: Jeder hat deine Fonsos und Projekte separat geändert. Es ist nichts verloren.
        [unnamed] Deine Computer sind nicht mehr synchron: Jeder hat deine Fonsos und Projekte separat geändert. Es ist nichts verloren.
       *[other] { $computer } ist nicht mehr mit deinen anderen Computern synchron: Jeder hat deine Fonsos und Projekte separat geändert. Es ist nichts verloren.
    }
    .help = Aktualisiere „{ -fonsos-and-projects }“ und versuch es dann noch einmal.
permission_recovery_unavailable = Um die Berechtigungen zurückzuholen, ist eine neuere Version von „{ -connected-devices }“ nötig.
    .help = Aktualisiere „{ -connected-devices }“ und versuch es dann noch einmal.
split_blocked = Deine Computer wurden nicht wieder synchronisiert.
    .help = Versuch es noch einmal. Wenn es weiterhin nicht klappt, sende einen Diagnosebericht.
split_report_changed = Deine Fonsos oder Projekte haben sich noch einmal geändert, während du dir die Unterschiede angesehen hast.
    .help = Sieh dir die neuen Unterschiede an, bevor du wieder synchronisierst.
message_hub_missing = Räume, Ordner und Gedächtniseinträge lassen sich noch nicht teilen, weil keiner deiner Computer der Hauptcomputer ist.
    .help = Wähle deinen Hauptcomputer.
message_hub_not_chosen = Noch ist keiner deiner gekoppelten Computer der Hauptcomputer.
    .help = Wähle einen davon.
module_admission_refused = { $module ->
        [missing] Der { -cortexkit }-Dienst hat es abgelehnt, einen Teil zu starten.
       *[other] Der { -cortexkit }-Dienst hat es abgelehnt, „{ $module }“ zu starten.
    }
    .help = Sieh nach, ob es Updates gibt. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
module_checks_local_only = Die Teile von { -cortexkit } wurden nicht geprüft, weil das nur auf dem Computer geht, auf dem sie installiert sind.
    .help = Lass { -cortexkit } sich dort selbst prüfen.
module_crash_loop = { $module ->
        [missing] Ein Teil von { -cortexkit } ist in zehn Minuten mindestens dreimal abgestürzt.
       *[other] „{ $module }“ ist in zehn Minuten mindestens dreimal abgestürzt.
    }
    .help = Sieh nach, ob es Updates gibt. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
module_degraded = { $module ->
        [missing] In einem Teil von { -cortexkit } funktioniert im Moment nicht alles.
       *[other] In „{ $module }“ funktioniert im Moment nicht alles.
    }
    .help = Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
module_draining = { $module ->
        [missing] Ein Teil von { -cortexkit } schließt noch seine Arbeit ab, bevor er beendet wird.
       *[other] „{ $module }“ schließt noch laufende Arbeit ab und wird dann beendet.
    }
module_failed = { $module ->
        [missing] Ein Teil von { -cortexkit } konnte nicht starten oder wurde wieder beendet.
       *[other] „{ $module }“ konnte nicht starten oder wurde wieder beendet.
    }
    .help = Starte den Teil noch einmal. Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
module_needs_approval = { $module ->
        [missing] Ein Teil von { -cortexkit } kann erst starten, wenn eine Änderung an den Einstellungen oder am Programm genehmigt ist.
       *[other] „{ $module }“ kann erst starten, wenn eine Änderung an den Einstellungen oder am Programm genehmigt ist.
    }
    .help = Sieh dir die Änderungen an, die auf deine Genehmigung warten.
module_needs_service_update = „{ $module }“ braucht eine neuere Version des { -cortexkit }-Dienstes.
    .help = Aktualisiere zuerst { -cortexkit }.
module_not_serving = { $module ->
        [missing] Ein Teil von { -cortexkit } ist nicht einsatzbereit.
       *[other] „{ $module }“ ist nicht einsatzbereit.
    }
    .help = Starte den Teil noch einmal. Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
module_observed_unhealthy = { $module ->
        [missing] Der { -cortexkit }-Dienst hat bemerkt, dass ein Teil Anfragen nicht erfüllt.
       *[other] Der { -cortexkit }-Dienst hat bemerkt, dass „{ $module }“ Anfragen nicht erfüllt.
    }
    .help = Starte den Teil neu. Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
module_refused = { $module ->
        [missing] Ein Teil von { -cortexkit } kann mit den jetzigen Einstellungen oder der jetzigen Version nicht starten.
       *[other] „{ $module }“ kann mit den jetzigen Einstellungen oder der jetzigen Version nicht starten.
    }
    .help = Prüfe die Einstellungen und sieh nach, ob es ein Update gibt.
module_registration_unsupported = { $module ->
        [missing] Ein Teil von { -cortexkit } kann nicht starten, weil diese Version den Schutz der Einstellungen nicht unterstützt.
       *[other] „{ $module }“ kann nicht starten, weil diese Version den Schutz der Einstellungen nicht unterstützt.
    }
    .help = Aktualisiere den Teil.
module_release_list_missing = { $module ->
        [missing] Der { -cortexkit }-Dienst kann einen Teil nicht prüfen, weil die Liste der Versionen nicht aktuell ist.
       *[other] Der { -cortexkit }-Dienst kann „{ $module }“ nicht prüfen, weil die Liste der Versionen nicht aktuell ist.
    }
    .help = Sieh nach, ob es Updates gibt.
module_release_refused = { $module ->
        [missing] Der { -cortexkit }-Dienst startet diese Version eines Teils nicht, weil sie zu alt ist oder zurückgezogen wurde.
       *[other] Der { -cortexkit }-Dienst startet diese Version von „{ $module }“ nicht, weil sie zu alt ist oder zurückgezogen wurde.
    }
    .help = Installiere die Updates.
module_release_withdrawn = Der { -cortexkit }-Dienst startet die neue Version von „{ $module }“ nicht, weil sie zurückgezogen wurde.
    .help = Aktualisiere, wenn es eine neuere Version gibt.
module_restarting = { $module ->
        [missing] Ein Teil von { -cortexkit } startet gerade neu.
       *[other] „{ $module }“ startet gerade neu.
    }
module_setting_invalid = { $setting ->
        [missing] { $module ->
                [missing] Eine der gespeicherten Einstellungen hat einen Wert, den diese Version nicht akzeptiert.
               *[other] Eine der gespeicherten Einstellungen von „{ $module }“ hat einen Wert, den diese Version nicht akzeptiert.
            }
       *[other] { $module ->
                [missing] Die gespeicherte Einstellung „{ $setting }“ hat einen Wert, den diese Version nicht akzeptiert.
               *[other] Die gespeicherte Einstellung „{ $setting }“ von „{ $module }“ hat einen Wert, den diese Version nicht akzeptiert.
            }
    }
    .help = Korrigiere den Wert oder entferne die Einstellung.
module_setting_unknown = { $setting ->
        [missing] { $module ->
                [missing] Diese Version kennt eine der gespeicherten Einstellungen nicht.
               *[other] Diese Version von „{ $module }“ kennt eine der gespeicherten Einstellungen nicht.
            }
       *[other] { $module ->
                [missing] Diese Version kennt die gespeicherte Einstellung „{ $setting }“ nicht.
               *[other] Diese Version von „{ $module }“ kennt die gespeicherte Einstellung „{ $setting }“ nicht.
            }
    }
    .help = Korrigiere ihren Namen oder entferne die Einstellung.
module_settings_problems_partial = Es gibt mehr Probleme mit Einstellungen, als sich auf einmal anzeigen lassen.
    .help = Behebe die angezeigten. Lass { -cortexkit } sich dann noch einmal selbst prüfen.
module_settings_refused = { $module ->
        [missing] Die gespeicherten Einstellungen eines Teils passen nicht zu seiner Version.
       *[other] Die gespeicherten Einstellungen passen nicht zu dieser Version von „{ $module }“.
    }
    .help = Prüfe die Einstellungen.
module_starting = { $module ->
        [missing] Ein Teil von { -cortexkit } startet noch.
       *[other] „{ $module }“ startet noch.
    }
module_stopped_by_operator = { $module ->
        [missing] Ein Teil von { -cortexkit } wurde absichtlich gestoppt.
       *[other] „{ $module }“ wurde absichtlich gestoppt.
    }
    .help = Starte den Teil wieder, wenn du ihn brauchst.
module_unhealthy = { $module ->
        [missing] Ein Teil von { -cortexkit } meldet, dass er nicht funktioniert.
       *[other] „{ $module }“ meldet, dass es nicht funktioniert.
    }
    .help = Starte den Teil neu. Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
module_unknown_state = { $module ->
        [missing] Die Prüfung konnte nicht erkennen, wie es um einen Teil von { -cortexkit } steht.
       *[other] Die Prüfung konnte nicht erkennen, wie es um „{ $module }“ steht.
    }
    .help = Sieh nach, ob es Updates gibt.
module_unrecognized = { $module ->
        [missing] Es ist ein Teil installiert, den diese Installation von { -cortexkit } nicht kennt.
       *[other] „{ $module }“ ist installiert, aber dieser Installation von { -cortexkit } nicht bekannt.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie bringt den richtigen Teil zurück.
module_unresponsive = { $module ->
        [missing] Ein Teil von { -cortexkit } antwortet nicht.
       *[other] „{ $module }“ antwortet nicht.
    }
    .help = Falls das so bleibt, starte den Teil neu.
module_waits_for_approval = Die neue Version von „{ $module }“ kann erst starten, wenn du sie genehmigst.
    .help = Sieh dir die Änderungen an, die auf deine Genehmigung warten.
modules_unavailable = Die Teile von { -cortexkit } konnten nicht geprüft werden, weil der Dienst nicht antwortet.
    .help = Starte den Dienst neu; deine Fonsos pausieren dabei eine Minute lang. Lass { -cortexkit } sich dann noch einmal selbst prüfen.
move_wait_expired = Der Wechsel des Hauptcomputers dauert länger als erwartet. Er ist nicht abgebrochen.
    .help = Sieh etwas später nach, welchen Hauptcomputer du verwendest.
move_waits_for_join = Der Wechsel des Hauptcomputers lässt sich nicht abschließen, weil der neue noch nicht weiß, dass deine Computer zusammengehören.
    .help = { $computer ->
        [missing] Du kannst den früheren wieder zu deinem Hauptcomputer machen.
        [unnamed] Du kannst den früheren wieder zu deinem Hauptcomputer machen.
       *[other] Du kannst { $computer } wieder zu deinem Hauptcomputer machen.
    }
needs_pairing_again = { $computer ->
        [missing] Der Computer war eine Zeit lang nicht in deinem Konto und muss deshalb neu gekoppelt werden.
        [unnamed] Der Computer war eine Zeit lang nicht in deinem Konto und muss deshalb neu gekoppelt werden.
       *[other] { $computer } war eine Zeit lang nicht in deinem Konto und muss deshalb neu gekoppelt werden.
    }
    .help = Kopple die beiden Computer.
network_inspected = Etwas in deinem Netzwerk prüft den Inhalt verschlüsselter Verbindungen. { -cortexkit } kann sich trotzdem verbinden.
network_inspection_blocks = { -cortexkit } kann sich nicht verbinden, weil etwas in deinem Netzwerk den Inhalt verschlüsselter Verbindungen prüft und sein Zertifikat nicht als vertrauenswürdig erkannt wird.
    .help = { $computer ->
        [here] Dieser Computer muss diesem Zertifikat vertrauen. Frag die Person, die dein Netzwerk verwaltet.
        [unnamed] Der Computer muss diesem Zertifikat vertrauen. Frag die Person, die dein Netzwerk verwaltet.
       *[other] { $computer } muss diesem Zertifikat vertrauen. Frag die Person, die dein Netzwerk verwaltet.
    }
new_version_not_proved = Es ist nicht sicher, ob die neue Version von „{ $module }“ funktioniert.
    .help = Starte das Update noch einmal. Dabei wird das noch einmal geprüft.
new_version_not_running = { $data_updated ->
        [yes] Die neue Version von „{ $module }“ läuft noch nicht, und die alte kann die aktualisierten Daten nicht lesen.
       *[other] Die neue Version von „{ $module }“ ist installiert, funktioniert aber noch nicht richtig.
    }
    .help = Lass { -cortexkit } sich selbst prüfen, um herauszufinden, woran es liegt.
new_version_put_back = Die neue Version von „{ $module }“ hat nicht funktioniert, deshalb ist die alte wieder da.
    .help = Aktualisiere wieder, wenn es eine neuere Version gibt.
no_join_pending = Es wartet keine Anfrage zum Zusammenführen von Computern mehr auf deine Antwort.
    .help = Wenn du sie immer noch zusammenführen willst, fang von vorn an.
no_module_checks = { $module ->
        [missing] Für diesen Teil gibt es noch keine Prüfungen.
       *[other] Für „{ $module }“ gibt es noch keine Prüfungen.
    }
not_approved = Diese Änderung ist noch nicht genehmigt.
    .help = Sieh sie dir an und genehmige sie, wenn du sie willst.
not_installed = { $computer ->
        [here] { -cortexkit } ist auf diesem Computer noch nicht eingerichtet.
        [unnamed] { -cortexkit } ist auf dem Computer noch nicht eingerichtet.
       *[other] { -cortexkit } ist auf { $computer } noch nicht eingerichtet.
    }
    .help = Richte es ein und versuch es dann noch einmal.
not_paired = { $computer ->
        [here] Der Computer, den du gewählt hast, ist nicht mit diesem Computer gekoppelt.
        [unnamed] Der Computer, den du gewählt hast, ist nicht mit dem Computer gekoppelt.
       *[other] Der Computer, den du gewählt hast, ist nicht mit { $computer } gekoppelt.
    }
    .help = Kopple zuerst die beiden und versuch es dann noch einmal.
nothing_to_cancel = Kein Computer wartet darauf, zusammengeführt zu werden. Es gibt also nichts abzubrechen.
old_hub_unknown = { -cortexkit } konnte nicht herausfinden, welchen Hauptcomputer du jetzt verwendest.
    .help = Versuch es gleich noch einmal.
old_version_kept = Das Update ist stehen geblieben, deshalb hat dieser Teil noch seine alte Version.
operator_install_timed_out = Die Installation eines Programms, das { -cortexkit } braucht, hat zu lange gedauert. Deshalb hat die Einrichtung aufgehört.
    .help = Warte ein wenig und führ die Einrichtung dann noch einmal aus. Sie macht dort weiter, wo sie aufgehört hat.
operator_setup_left_for_later = Du hast den letzten Schritt der Einrichtung auf später verschoben.
    .help = Führ die Einrichtung noch einmal aus, wenn du sie abschließen willst. Sie macht dort weiter, wo sie aufgehört hat.
operator_setup_not_finished = Der letzte Schritt der Einrichtung konnte nicht abgeschlossen werden.
    .help = Führ die Einrichtung noch einmal aus. Sie ergänzt, was fehlt.
other_app_in_the_way = Dort, wo die Einrichtung die App installieren will, liegt schon eine andere.
    .help = Verschieb die andere App an einen anderen Ort und versuch es dann noch einmal.
other_ck_in_the_way = Es gibt schon ein Programm „ck“, das nicht von der Einrichtung stammt.
    .help = Verschieb es an einen anderen Ort und versuch es dann noch einmal.
other_copy_is_open = Eine andere Kopie der App aus einem anderen Ordner ist offen.
    .help = Beende diese Kopie und versuch es dann noch einmal.
other_installation = Die Einrichtung hat eine andere Installation von { -cortexkit } gefunden als die, die sie gerade eingerichtet hat. Deshalb hat sie die App nicht geöffnet.
    .help = Öffne die App selbst.
other_installer_running = { $computer ->
        [here] Eine andere Einrichtung ändert gerade { -cortexkit } auf diesem Computer.
        [unnamed] Eine andere Einrichtung ändert gerade { -cortexkit } auf dem Computer.
       *[other] Eine andere Einrichtung ändert gerade { -cortexkit } auf { $computer }.
    }
    .help = Warte, bis sie fertig ist, und versuch es dann noch einmal.
pair_with_hub = { $computer ->
        [here] { $main_computer ->
                [missing] Dieser Computer ist nicht mit deinem Hauptcomputer gekoppelt.
                [unnamed] Dieser Computer ist nicht mit deinem Hauptcomputer gekoppelt.
               *[other] Dieser Computer ist nicht mit { $main_computer } gekoppelt, dem Hauptcomputer deiner anderen Computer.
            }
        [unnamed] { $main_computer ->
                [missing] Der Computer ist nicht mit deinem Hauptcomputer gekoppelt.
                [unnamed] Der Computer ist nicht mit deinem Hauptcomputer gekoppelt.
               *[other] Der Computer ist nicht mit { $main_computer } gekoppelt, dem Hauptcomputer deiner anderen Computer.
            }
       *[other] { $main_computer ->
                [missing] { $computer } ist nicht mit deinem Hauptcomputer gekoppelt.
                [unnamed] { $computer } ist nicht mit deinem Hauptcomputer gekoppelt.
               *[other] { $computer } ist nicht mit { $main_computer } gekoppelt, dem Hauptcomputer deiner anderen Computer.
            }
    }
    .help = Kopple zuerst die beiden und versuch es dann noch einmal.
part_cannot_be_used = Ein aktualisierter Teil lässt sich noch nicht verwenden, weil ein anderer Teil nicht verfügbar ist, den er braucht.
    .help = Lass { -cortexkit } sich selbst prüfen, um herauszufinden, welcher es ist.
part_not_running = „{ $module }“ funktioniert nach dem Update noch immer nicht.
    .help = Lass { -cortexkit } sich selbst prüfen, um herauszufinden, woran es liegt.
parts_are_needed = { -cortexkit } braucht auch: { $parts }.
    .help = Wähle aus, was fehlt.
parts_cannot_be_chosen = Diese Einrichtung bietet das nicht an: { $parts }.
    .help = Lass das weg.
pending_writes = { $count ->
        [missing] Einige Änderungen sind noch nicht bei deinem früheren Hauptcomputer angekommen.
        [one] Eine Änderung ist noch nicht bei deinem früheren Hauptcomputer angekommen.
       *[other] { $count } Änderungen sind noch nicht bei deinem früheren Hauptcomputer angekommen.
    }
    .help = { $computer ->
        [missing] Wähle wieder den früheren Hauptcomputer und warte einen Moment. Führ deine Computer dann noch einmal zusammen.
        [unnamed] Wähle wieder den früheren Hauptcomputer und warte einen Moment. Führ deine Computer dann noch einmal zusammen.
       *[other] Wähle wieder { $computer } als Hauptcomputer und warte einen Moment. Führ deine Computer dann noch einmal zusammen.
    }
permissions_not_checked = Unter Windows prüft { -cortexkit } noch nicht, wer Zugriff auf seine Ordner hat.
permissions_went_back = Das Update hat eine frühere Kopie deiner Berechtigungen zurückgeholt. Einige, die du widerrufen hattest, gelten vielleicht wieder.
    .help = Sieh deine Berechtigungen durch und widerrufe die, die du nicht willst.
plan_changed = { $earlier_update ->
        [missing] Der Plan für das Update hat sich geändert, seit du ihn angesehen hast.
        [finished] Das frühere Update ist jetzt abgeschlossen, deshalb hat sich der Plan geändert.
        [put_back] Der Teil, bei dem das frühere Update stehen geblieben ist, hat wieder seine alte Version. Deshalb hat sich der Plan geändert.
       *[other] Der Plan für das Update hat sich geändert, seit du ihn angesehen hast.
    }
    .help = Sieh dir den neuen Plan an, bevor du es noch einmal versuchst.
program_changed = { $program ->
        [missing] Ein Programm von { -cortexkit } wurde nach der Installation verändert.
       *[other] { $program } wurde nach der Installation verändert.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie bringt das richtige Programm zurück.
program_missing = { $program ->
        [missing] Ein Programm von { -cortexkit } war installiert, fehlt jetzt aber.
       *[other] { $program } war installiert, fehlt jetzt aber.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie bringt das richtige Programm zurück.
program_signature_invalid = { $program ->
        [missing] Es ließ sich nicht bestätigen, dass ein Programm von { -cortexkit } wirklich von seinem Herausgeber stammt.
       *[other] Es ließ sich nicht bestätigen, dass { $program } wirklich von seinem Herausgeber stammt.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie bringt das richtige Programm zurück.
programs_emulated = { $computer ->
        [here] { -cortexkit } auf diesem Computer ist für eine andere Art von Prozessor gemacht, deshalb funktionieren einige Teile nicht.
        [unnamed] { -cortexkit } auf dem Computer ist für eine andere Art von Prozessor gemacht, deshalb funktionieren einige Teile nicht.
       *[other] { -cortexkit } auf { $computer } ist für eine andere Art von Prozessor gemacht, deshalb funktionieren einige Teile nicht.
    }
    .help = Entferne { -cortexkit } vom Computer und installiere es dann neu. Deine Einstellungen und Daten bleiben erhalten.
programs_unprotected = { $computer ->
        [here] Andere Programme auf diesem Computer können in laufende Programme hineinsehen, deshalb gibt der Tresor keine gespeicherten Schlüssel heraus.
        [unnamed] Andere Programme auf dem Computer können in laufende Programme hineinsehen, deshalb gibt der Tresor keine gespeicherten Schlüssel heraus.
       *[other] Andere Programme auf { $computer } können in laufende Programme hineinsehen, deshalb gibt der Tresor keine gespeicherten Schlüssel heraus.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie schaltet den Schutz ein, der dafür fehlt.
project_limit_unused = { $project ->
        [missing] { $computer ->
                [here] Ein Limit aus den Einstellungen eines Projekts gilt auf diesem Computer nicht.
                [unnamed] Ein Limit aus den Einstellungen eines Projekts gilt auf dem Computer nicht.
               *[other] Ein Limit aus den Einstellungen eines Projekts gilt auf { $computer } nicht.
            }
        [unnamed] { $computer ->
                [here] Ein Limit aus den Einstellungen eines Projekts gilt auf diesem Computer nicht.
                [unnamed] Ein Limit aus den Einstellungen eines Projekts gilt auf dem Computer nicht.
               *[other] Ein Limit aus den Einstellungen eines Projekts gilt auf { $computer } nicht.
            }
       *[other] { $computer ->
                [here] Ein Limit aus den Einstellungen von { $project } gilt auf diesem Computer nicht.
                [unnamed] Ein Limit aus den Einstellungen von { $project } gilt auf dem Computer nicht.
               *[other] Ein Limit aus den Einstellungen von { $project } gilt auf { $computer } nicht.
            }
    }
    .help = Verlass dich nicht auf dieses Limit. Prüfe die Einstellungen des Projekts.
project_setting_unused = { $project ->
        [missing] { $computer ->
                [here] Etwas in den Einstellungen eines Projekts hat auf diesem Computer keine Wirkung.
                [unnamed] Etwas in den Einstellungen eines Projekts hat auf dem Computer keine Wirkung.
               *[other] Etwas in den Einstellungen eines Projekts hat auf { $computer } keine Wirkung.
            }
        [unnamed] { $computer ->
                [here] Etwas in den Einstellungen eines Projekts hat auf diesem Computer keine Wirkung.
                [unnamed] Etwas in den Einstellungen eines Projekts hat auf dem Computer keine Wirkung.
               *[other] Etwas in den Einstellungen eines Projekts hat auf { $computer } keine Wirkung.
            }
       *[other] { $computer ->
                [here] Etwas in den Einstellungen von { $project } hat auf diesem Computer keine Wirkung.
                [unnamed] Etwas in den Einstellungen von { $project } hat auf dem Computer keine Wirkung.
               *[other] Etwas in den Einstellungen von { $project } hat auf { $computer } keine Wirkung.
            }
    }
    .help = Prüfe die Einstellungen des Projekts.
project_settings_scan_incomplete = Die Einstellungen einiger Projekte konnten nicht geprüft werden.
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen, wenn die Ordner der Projekte verfügbar sind.
project_settings_unused_partial = { $count ->
        [missing] { $computer ->
                [here] Es gibt noch mehr Projekteinstellungen, die auf diesem Computer keine Wirkung haben, als sich auf einmal anzeigen lassen.
                [unnamed] Es gibt noch mehr Projekteinstellungen, die auf dem Computer keine Wirkung haben, als sich auf einmal anzeigen lassen.
               *[other] Es gibt noch mehr Projekteinstellungen, die auf { $computer } keine Wirkung haben, als sich auf einmal anzeigen lassen.
            }
        [one] { $computer ->
                [here] Noch eine Projekteinstellung hat auf diesem Computer keine Wirkung.
                [unnamed] Noch eine Projekteinstellung hat auf dem Computer keine Wirkung.
               *[other] Noch eine Projekteinstellung hat auf { $computer } keine Wirkung.
            }
       *[other] { $computer ->
                [here] Noch { $count } Projekteinstellungen haben auf diesem Computer keine Wirkung.
                [unnamed] Noch { $count } Projekteinstellungen haben auf dem Computer keine Wirkung.
               *[other] Noch { $count } Projekteinstellungen haben auf { $computer } keine Wirkung.
            }
    }
    .help = Prüfe die Einstellungen deiner Projekte.
protection_cannot_confirm = { $computer ->
        [here] Der Schutz der Einstellungen ist aus, weil dieser Computer noch nicht für „Bestätige, dass du es bist“ eingerichtet ist.
        [unnamed] Der Schutz der Einstellungen ist aus, weil der Computer noch nicht für „Bestätige, dass du es bist“ eingerichtet ist.
       *[other] Der Schutz der Einstellungen ist aus, weil { $computer } noch nicht für „Bestätige, dass du es bist“ eingerichtet ist.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie ergänzt, was fehlt.
protection_needs_review = { $computer ->
        [here] Der Schutz der Einstellungen ist aus, weil { -cortexkit } auf diesem Computer zuerst geprüft werden muss.
        [unnamed] Der Schutz der Einstellungen ist aus, weil { -cortexkit } auf dem Computer zuerst geprüft werden muss.
       *[other] Der Schutz der Einstellungen ist aus, weil { -cortexkit } auf { $computer } zuerst geprüft werden muss.
    }
    .help = Lass { -cortexkit } sich selbst prüfen.
protection_not_enabled = Der Schutz der Einstellungen ließ sich nicht einschalten.
    .help = Versuch es noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
protection_turned_off = { $computer ->
        [here] Der Schutz der Einstellungen wurde auf diesem Computer ausgeschaltet.
        [unnamed] Der Schutz der Einstellungen wurde auf dem Computer ausgeschaltet.
       *[other] Der Schutz der Einstellungen wurde auf { $computer } ausgeschaltet.
    }
    .help = Schalte ihn ein, wenn Änderungen an den Einstellungen auf deine Genehmigung warten sollen.
proxy_failed = { -cortexkit } konnte sich nicht über den Proxy deines Netzwerks verbinden.
    .help = { $setting ->
        [missing] Prüfe die Proxy-Einstellungen oder frag die Person, die dein Netzwerk verwaltet.
       *[other] Prüfe die Einstellung { $setting } oder frag die Person, die dein Netzwerk verwaltet.
    }
proxy_not_answering = Der Proxy deines Netzwerks antwortet nicht, deshalb gibt es keine Verbindung.
    .help = { $setting ->
        [missing] Prüfe seine Adresse in den Proxy-Einstellungen oder frag die Person, die dein Netzwerk verwaltet.
       *[other] Prüfe seine Adresse in der Einstellung { $setting } oder frag die Person, die dein Netzwerk verwaltet.
    }
proxy_refused = Der Proxy deines Netzwerks lässt diese Verbindung nicht durch.
    .help = { $setting ->
        [missing] Bitte die Person, die dein Netzwerk verwaltet, das zu erlauben.
       *[other] Bitte die Person, die dein Netzwerk verwaltet, das zu erlauben. Der Proxy stammt aus der Einstellung { $setting }.
    }
proxy_script_unsupported = Dein Netzwerk wählt seinen Proxy mit einem Skript. Damit kann { -cortexkit } nicht umgehen, und ohne Proxy kam keine Verbindung zustande.
    .help = Gib die Adresse des Proxys selbst ein. Die Person, die dein Netzwerk verwaltet, kennt sie.
proxy_setting_invalid = { $setting ->
        [missing] { -cortexkit } kann die gespeicherte Proxy-Einstellung nicht verwenden.
       *[other] { -cortexkit } kann die gespeicherte Proxy-Einstellung „{ $setting }“ nicht verwenden.
    }
    .help = Korrigiere die Proxy-Einstellung.
proxy_sign_in = Der Proxy deines Netzwerks verlangt eine Anmeldung, deshalb gibt es keine Verbindung.
    .help = { $setting ->
        [missing] Prüfe den Benutzernamen und das Passwort in den Proxy-Einstellungen.
       *[other] Prüfe den Benutzernamen und das Passwort in der Einstellung { $setting }.
    }
proxy_sign_in_unsupported = Der Proxy deines Netzwerks verlangt eine Art der Anmeldung, die { -cortexkit } nicht beherrscht. Deshalb gibt es keine Verbindung.
    .help = { $setting ->
        [missing] Bitte die Person, die dein Netzwerk verwaltet, { -cortexkit } ohne Anmeldung durchzulassen.
       *[other] Bitte die Person, die dein Netzwerk verwaltet, { -cortexkit } ohne Anmeldung durchzulassen. Der Proxy stammt aus der Einstellung { $setting }.
    }
proxy_terminal_only = { $setting ->
        [missing] Nur dieses Terminal verwendet einen Proxy. Die Teile von { -cortexkit } verbinden sich ohne ihn.
       *[other] Nur dieses Terminal verwendet den Proxy aus der Einstellung { $setting }. Die Teile von { -cortexkit } verbinden sich ohne ihn.
    }
    .help = Führ die Einrichtung noch einmal aus, wenn auch sie ihn verwenden sollen.
release_list_too_old = Die Liste der neuen Versionen ist veraltet, deshalb lässt sich im Moment nichts aktualisieren.
    .help = Versuch es später noch einmal.
release_not_published = Für dieses System ist noch nicht das ganze Update verfügbar.
    .help = Versuch es später noch einmal.
release_withdrawn = Die neue Version, die auf die Installation gewartet hat, wird nicht mehr angeboten.
    .help = Das nächste Update bringt die neueste Version, die angeboten wird.
chat_bots_detail = Damit können deine Fonsos in Slack, Discord und Telegram antworten.
remote_builds_detail = Erstellt Programme und führt Tests aus, beides auf den Build-Servern von { -cortexkit }. Dein Konto braucht Zugang dazu.
report_changed = Was mitkommt, hat sich inzwischen geändert.
    .help = Versuch es noch einmal und sieh dir dabei die neue Liste an.
report_of_another_hub = Die Liste mit allem, was beim Zusammenführen mitkommt, gehört zu einem anderen Hauptcomputer als dem, den du verwendest.
    .help = Sieh nach, welchen Hauptcomputer du verwendest, bevor du es noch einmal versuchst.
report_timeout = { $computer ->
        [here] { $main_computer ->
                [missing] Dieser Computer verwendet jetzt deinen neuen Hauptcomputer, aber noch keiner deiner anderen Computer hat diesen Computer aufgenommen.
                [unnamed] Dieser Computer verwendet jetzt deinen neuen Hauptcomputer, aber noch keiner deiner anderen Computer hat diesen Computer aufgenommen.
               *[other] Dieser Computer verwendet jetzt { $main_computer } als Hauptcomputer, aber noch keiner deiner anderen Computer hat diesen Computer aufgenommen.
            }
        [unnamed] { $main_computer ->
                [missing] Der Computer verwendet jetzt deinen neuen Hauptcomputer, aber noch keiner deiner anderen Computer hat den Computer aufgenommen.
                [unnamed] Der Computer verwendet jetzt deinen neuen Hauptcomputer, aber noch keiner deiner anderen Computer hat den Computer aufgenommen.
               *[other] Der Computer verwendet jetzt { $main_computer } als Hauptcomputer, aber noch keiner deiner anderen Computer hat den Computer aufgenommen.
            }
       *[other] { $main_computer ->
                [missing] { $computer } verwendet jetzt deinen neuen Hauptcomputer, aber noch keiner deiner anderen Computer hat { $computer } aufgenommen.
                [unnamed] { $computer } verwendet jetzt deinen neuen Hauptcomputer, aber noch keiner deiner anderen Computer hat { $computer } aufgenommen.
               *[other] { $computer } verwendet jetzt { $main_computer } als Hauptcomputer, aber noch keiner deiner anderen Computer hat { $computer } aufgenommen.
            }
    }
    .help = Prüfe, ob dein Hauptcomputer eingeschaltet und verbunden ist, und versuch es dann noch einmal.
report_unreadable = Die Liste mit allem, was beim Zusammenführen mitkommt, ließ sich nicht lesen.
    .help = Versuch es gleich noch einmal.
safety_level_failed = Die Sicherheitsstufe, die du gewählt hast, konnte nicht gespeichert werden.
    .help = Versuch es noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
safety_level_not_set = { $computer ->
        [here] Auf diesem Computer ist noch keine Sicherheitsstufe gewählt.
        [unnamed] Auf dem Computer ist noch keine Sicherheitsstufe gewählt.
       *[other] Auf { $computer } ist noch keine Sicherheitsstufe gewählt.
    }
    .help = Wähle eine.
safety_level_refused = { -cortexkit } kann nicht erkennen, ob du mit deinem Benutzerkonto Einstellungen ändern darfst. Deshalb lässt sich keine Sicherheitsstufe festlegen.
    .help = Hol dir Hilfe auf cortexkit.io/support.
safety_level_unavailable = Auf diesem Weg lässt sich die Sicherheitsstufe nicht ändern, weil du die Änderung bestätigen musst.
    .help = Ändere sie in Alfonso.
service_not_installed_by_setup = Der { -cortexkit }-Dienst wurde nicht über die Einrichtung installiert, deshalb kann das Programm „ck“ ihn nicht aktualisieren. Das Update noch einmal zu starten hilft nicht.
service_not_loaded = { $computer ->
        [here] Der { -cortexkit }-Dienst ist auf diesem Computer nicht richtig eingerichtet und kann deshalb nicht starten.
        [unnamed] Der { -cortexkit }-Dienst ist auf dem Computer nicht richtig eingerichtet und kann deshalb nicht starten.
       *[other] Der { -cortexkit }-Dienst ist auf { $computer } nicht richtig eingerichtet und kann deshalb nicht starten.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie bringt das in Ordnung.
service_not_running = { $computer ->
        [here] Der { -cortexkit }-Dienst läuft auf diesem Computer nicht.
        [unnamed] Der { -cortexkit }-Dienst läuft auf dem Computer nicht.
       *[other] Der { -cortexkit }-Dienst läuft auf { $computer } nicht.
    }
    .help = Starte ihn und versuch es dann noch einmal.
service_port_in_use = { $program ->
        [missing] Ein anderes Programm verwendet Port { $port }, den der { -cortexkit }-Dienst braucht.
       *[other] Das Programm { $program } verwendet Port { $port }, den der { -cortexkit }-Dienst braucht.
    }
    .help = Gib den Port frei oder wähle in den Einstellungen einen anderen.
service_start_blocked = Der { -cortexkit }-Dienst kann nicht starten, weil ein Update noch nicht vollständig rückgängig gemacht wurde.
    .help = Bring das zuerst zu Ende.
service_state_unknown = Die Prüfung konnte nicht herausfinden, ob der { -cortexkit }-Dienst läuft.
service_stop_marker_stale = Der { -cortexkit }-Dienst läuft, obwohl er noch als gestoppt vermerkt ist. Du musst nichts tun.
service_stopped = Der { -cortexkit }-Dienst wurde absichtlich gestoppt.
    .help = Starte ihn wieder, wenn du ihn brauchst.
settings_change_refused = { -cortexkit } lässt mit diesem Benutzerkonto keine Änderungen an den eigenen Einstellungen zu.
    .help = Verwende das Benutzerkonto, mit dem { -cortexkit } läuft.
settings_protection_off = Der Schutz der Einstellungen ist aus.
    .help = Schalte ihn ein, wenn Änderungen an den Einstellungen auf deine Genehmigung warten sollen.
settings_waiting = { $count ->
        [missing] Änderungen an den Einstellungen warten auf deine Genehmigung.
        [one] Eine Änderung an den Einstellungen wartet auf deine Genehmigung.
       *[other] { $count } Änderungen an den Einstellungen warten auf deine Genehmigung.
    }
    .help = Sieh dir an, was sich ändert, bevor du es genehmigst.
setup_did_not_start = { $computer ->
        [here] Die Einrichtung konnte auf diesem Computer nicht starten.
        [unnamed] Die Einrichtung konnte auf dem Computer nicht starten.
       *[other] Die Einrichtung konnte auf { $computer } nicht starten.
    }
    .help = Versuch es noch einmal. Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
setup_part_failed = Die Einrichtung konnte diesen Teil nicht abschließen.
    .help = Woran es lag, steht im Protokoll der Einrichtung.
setup_part_limited = Dieser Teil ist eingerichtet, aber noch funktioniert nicht alles darin.
setup_part_skipped = Die Einrichtung hat diesen Teil gelassen, wie er war.
    .help = Lass { -cortexkit } sich selbst prüfen und versuch es dann noch einmal.
several_computers = Mehrere deiner gekoppelten Computer heißen so.
    .help = Gib einem davon einen anderen Namen und versuch es dann noch einmal.
signature_not_accepted = Es ließ sich nicht bestätigen, dass die App wirklich von { -cortexkit } stammt. Deshalb wurde sie nicht geöffnet.
    .help = Führ die Einrichtung noch einmal aus, bevor du die App öffnest. Sie bringt die richtige zurück.
stack_container_unproven = { $program ->
        [missing] Ein Programm wurde nicht gestoppt, weil nicht sicher ist, ob es zu dieser Installation gehört.
       *[other] { $program } wurde nicht gestoppt, weil nicht sicher ist, ob es zu dieser Installation gehört.
    }
stack_executable_changed = { $program ->
        [missing] Ein Programm wurde nicht gestoppt, weil es nicht mehr das ist, das { -cortexkit } gestartet hat.
       *[other] { $program } wurde nicht gestoppt, weil es nicht mehr das Programm ist, das { -cortexkit } gestartet hat.
    }
stack_identity_unreadable = { $program ->
        [missing] Ein Programm wurde nicht gestoppt, weil { -cortexkit } nicht erkennen konnte, welches es ist.
       *[other] { $program } wurde nicht gestoppt, weil { -cortexkit } nicht erkennen konnte, welches Programm es ist.
    }
stack_manager_error = Es ist nicht sicher, ob das System getan hat, worum { -cortexkit } es gebeten hat.
    .help = Lass { -cortexkit } sich selbst prüfen, bevor du es noch einmal versuchst.
stack_presence_declined = { -cortexkit } wurde weder gestartet noch gestoppt, weil nicht bestätigt wurde, dass du es bist.
    .help = Versuch es noch einmal und beantworte dann die Frage.
stack_presence_unavailable = { -cortexkit } wurde weder gestartet noch gestoppt, weil „Bestätige, dass du es bist“ nicht funktioniert hat.
    .help = Versuch es direkt am Bildschirm des Computers noch einmal.
stack_roster_malformed = Die Aufzeichnung der Programme, die { -cortexkit } gestartet hat, ist beschädigt.
    .help = Lass { -cortexkit } sich selbst prüfen.
stack_roster_unknown_version = Diese Version von { -cortexkit } kann die Aufzeichnung der Programme nicht lesen, die es gestartet hat.
    .help = Sieh nach, ob es Updates gibt.
stack_roster_unreadable = Die Aufzeichnung der Programme, die { -cortexkit } gestartet hat, lässt sich nicht lesen.
    .help = Lass { -cortexkit } sich selbst prüfen.
status_unread = { -cortexkit } konnte nicht herausfinden, ob ein Computer darauf wartet, zusammengeführt zu werden.
    .help = Versuch es gleich noch einmal.
still_connecting = { $computer ->
        [here] { $main_computer ->
                [missing] Die Verbindung von diesem Computer zu deinem Hauptcomputer steht noch nicht.
                [unnamed] Die Verbindung von diesem Computer zu deinem Hauptcomputer steht noch nicht.
               *[other] Die Verbindung von diesem Computer zu deinem Hauptcomputer { $main_computer } steht noch nicht.
            }
        [unnamed] { $main_computer ->
                [missing] Die Verbindung von dem Computer zu deinem Hauptcomputer steht noch nicht.
                [unnamed] Die Verbindung von dem Computer zu deinem Hauptcomputer steht noch nicht.
               *[other] Die Verbindung von dem Computer zu deinem Hauptcomputer { $main_computer } steht noch nicht.
            }
       *[other] { $main_computer ->
                [missing] Die Verbindung von { $computer } zu deinem Hauptcomputer steht noch nicht.
                [unnamed] Die Verbindung von { $computer } zu deinem Hauptcomputer steht noch nicht.
               *[other] Die Verbindung von { $computer } zu deinem Hauptcomputer { $main_computer } steht noch nicht.
            }
    }
    .help = Prüfe, ob dein Hauptcomputer eingeschaltet und verbunden ist, und versuch es dann noch einmal.
system_too_old = { $system ->
        [macos] { $needs ->
                [missing] Das installierte macOS ist zu alt für { -cortexkit }.
               *[other] { $has ->
                        [missing] Das installierte macOS ist zu alt. { -cortexkit } braucht macOS { $needs }.
                       *[other] Das installierte macOS { $has } ist zu alt. { -cortexkit } braucht macOS { $needs }.
                    }
            }
       *[other] { $needs ->
                [missing] Das installierte Linux ist zu alt für die App.
               *[other] { $has ->
                        [missing] Das installierte Linux ist zu alt für die App. Nötig ist { $needs }.
                       *[other] Das installierte Linux ist zu alt für die App. Nötig ist { $needs }, installiert ist { $has }.
                    }
            }
    }
    .help = Aktualisiere das System oder verwende einen anderen Computer.
took_too_long = Die Prüfung der App hat zu lange gedauert, deshalb wurde die App nicht geöffnet.
    .help = Versuch es noch einmal.
unfinished_app_protection = Die App kann sich nicht verbinden, und die Befehle deiner Fonsos können keine gespeicherten Schlüssel verwenden.
    .help = Führ die Einrichtung noch einmal aus. Sie schaltet den Schutz ein, der dafür fehlt.
unfinished_command_limits = Die Befehle deiner Fonsos können deine SSH-Schlüssel verwenden und Dateien von { -cortexkit } ändern, selbst wenn sie nur Bestimmtes tun dürfen.
    .help = Führ die Einrichtung noch einmal aus. Sie installiert den Schutz, der fehlt.
unfinished_computer_added = { $computer ->
        [here] Dieser Computer ist jetzt in deinem Konto, wird aber noch nicht verwendet.
        [unnamed] Der Computer ist jetzt in deinem Konto, wird aber noch nicht verwendet.
       *[other] { $computer } ist jetzt in deinem Konto, wird aber noch nicht verwendet.
    }
    .help = Drück auf dem Computer selbst „Weiter“. Danach arbeitet er mit deinen anderen Computern zusammen.
unfinished_confirm_needs_password = { $computer ->
        [here] Dein Benutzerkonto auf diesem Computer hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
        [unnamed] Dein Benutzerkonto auf dem Computer hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
       *[other] Dein Benutzerkonto auf { $computer } hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
    }
    .help = Leg für das Benutzerkonto ein Passwort fest.
unfinished_confirm_needs_service = { $computer ->
        [here] „Bestätige, dass du es bist“ funktioniert auf diesem Computer nicht, weil der Teil von Linux fehlt, der nach Passwörtern fragt.
        [unnamed] „Bestätige, dass du es bist“ funktioniert auf dem Computer nicht, weil der Teil von Linux fehlt, der nach Passwörtern fragt.
       *[other] „Bestätige, dass du es bist“ funktioniert auf { $computer } nicht, weil der Teil von Linux fehlt, der nach Passwörtern fragt.
    }
    .help = Wer auf dem Computer ein Administratorkonto hat, kann ihn installieren. Das Paket heißt unter Ubuntu und Debian „polkitd“ und unter Fedora und Red Hat „polkit“. Der Desktop braucht außerdem ein eigenes Fenster für Passwörter, zum Beispiel „polkit-kde-agent-1“.
unfinished_confirm_not_set_up = { $computer ->
        [here] Dieser Computer ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
        [unnamed] Der Computer ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
       *[other] { $computer } ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie ergänzt, was fehlt.
unfinished_confirm_outdated = { $computer ->
        [here] „Bestätige, dass du es bist“ lässt sich nur direkt an diesem Computer beantworten, nicht von anderswo.
        [unnamed] „Bestätige, dass du es bist“ lässt sich nur direkt an dem Computer beantworten, nicht von anderswo.
       *[other] „Bestätige, dass du es bist“ lässt sich nur direkt an { $computer } beantworten, nicht von anderswo.
    }
    .help = Führ die Einrichtung noch einmal aus, wenn du die Frage auch auf einem anderen Gerät beantworten willst.
unfinished_powershell = { $computer ->
        [here] Auf diesem Computer kann { -cortexkit } die Grenzen nicht durchsetzen, die du für die Befehle deiner Fonsos festgelegt hast. Die Befehle werden trotzdem ausgeführt.
        [unnamed] Auf dem Computer kann { -cortexkit } die Grenzen nicht durchsetzen, die du für die Befehle deiner Fonsos festgelegt hast. Die Befehle werden trotzdem ausgeführt.
       *[other] Auf { $computer } kann { -cortexkit } die Grenzen nicht durchsetzen, die du für die Befehle deiner Fonsos festgelegt hast. Die Befehle werden trotzdem ausgeführt.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie installiert PowerShell 7, damit { -cortexkit } diese Grenzen durchsetzen kann.
unfinished_ranking_model = Die Suche nach Bedeutung funktioniert, kann die besten Ergebnisse aber noch nicht nach oben stellen.
    .help = Führ die Einrichtung noch einmal aus. Sie lädt das Modell dafür herunter.
unfinished_recovery_key_change = Der Wechsel deines Wiederherstellungsschlüssels ist noch nicht abgeschlossen.
    .help = Prüfe den Wiederherstellungsschlüssel, bevor du dich auf ihn verlässt.
unfinished_recovery_key_conflict = Deine Computer haben verschiedene Wiederherstellungsschlüssel.
    .help = Sieh nach, welcher Computer welchen Wiederherstellungsschlüssel hat.
unfinished_recovery_key_elsewhere = { $computer ->
        [here] Dieser Computer hat keinen Wiederherstellungsschlüssel, aber ein anderer deiner Computer hat einen.
        [unnamed] Der Computer hat keinen Wiederherstellungsschlüssel, aber ein anderer deiner Computer hat einen.
       *[other] { $computer } hat keinen Wiederherstellungsschlüssel, aber ein anderer deiner Computer hat einen.
    }
    .help = { $computer ->
        [here] Verwende auf diesem Computer denselben Wiederherstellungsschlüssel.
        [unnamed] Verwende auf dem Computer denselben Wiederherstellungsschlüssel.
       *[other] Verwende auf { $computer } denselben Wiederherstellungsschlüssel.
    }
unfinished_recovery_key_missing = Keiner deiner Computer hat einen Wiederherstellungsschlüssel. Falls der eigene Schlüssel des Tresors verloren geht, kann niemand den Tresor öffnen.
    .help = Erstell einen Wiederherstellungsschlüssel, bevor du ihn brauchst.
unfinished_recovery_key_unheard = { $computer ->
        [here] Dieser Computer hat keinen Wiederherstellungsschlüssel, und ein anderer deiner Computer hat noch nicht mitgeteilt, ob er einen hat.
        [unnamed] Der Computer hat keinen Wiederherstellungsschlüssel, und ein anderer deiner Computer hat noch nicht mitgeteilt, ob er einen hat.
       *[other] { $computer } hat keinen Wiederherstellungsschlüssel, und ein anderer deiner Computer hat noch nicht mitgeteilt, ob er einen hat.
    }
    .help = Sieh auf deinen anderen Computern nach, bevor du einen neuen erstellst.
unfinished_safety_level = Es ist noch keine Sicherheitsstufe gewählt. Was deine Fonsos tun dürfen, begrenzen deshalb nur die Einstellungen der einzelnen Teile.
    .help = Führ die Einrichtung noch einmal aus, um eine Sicherheitsstufe zu wählen.
unfinished_search_models = Die Suche findet nur genau die eingegebenen Wörter, weil die Modelle für die Suche nach Bedeutung noch nicht heruntergeladen sind.
    .help = Führ die Einrichtung noch einmal aus. Sie lädt die Modelle herunter.
unfinished_settings_protection = Der Schutz der Einstellungen ist noch nicht eingeschaltet. Deshalb warten Änderungen an den Einstellungen nicht auf deine Genehmigung.
    .help = Führ die Einrichtung noch einmal aus. Sie schaltet diesen Schutz ein.
unfinished_setup_cut_off = Die Einrichtung ist zu Ende gegangen, bevor sie fertig war. Deshalb fehlen vielleicht Teile von { -cortexkit }.
    .help = Führ die Einrichtung noch einmal aus. Sie ergänzt, was fehlt.
unfinished_vault_closed = Deine gespeicherten Schlüssel sind nicht verfügbar, weil der Tresor geschlossen ist. An einem fehlenden Passwort liegt das nicht.
    .help = { $computer ->
        [here] Sieh dir auf diesem Computer den Zustand des Tresors an.
        [unnamed] Sieh dir auf dem Computer den Zustand des Tresors an.
       *[other] Sieh dir auf { $computer } den Zustand des Tresors an.
    }
unfinished_vault_locked = { $computer ->
        [here] Deine gespeicherten Schlüssel sind nicht verfügbar, weil der Tresor seit dem Start dieses Computers gesperrt ist.
        [unnamed] Deine gespeicherten Schlüssel sind nicht verfügbar, weil der Tresor seit dem Start des Computers gesperrt ist.
       *[other] Deine gespeicherten Schlüssel sind nicht verfügbar, weil der Tresor seit dem Start von { $computer } gesperrt ist.
    }
    .help = Gib das Passwort des Tresors ein.
unfinished_vault_missing = Deine Fonsos können sich nicht anmelden und keine gespeicherten Schlüssel verwenden, weil der Tresor noch nicht eingerichtet ist.
    .help = Führ die Einrichtung noch einmal aus. Sie richtet den Tresor ein.
unfinished_vault_protection = Die Befehle deiner Fonsos können deine gespeicherten Schlüssel nicht verwenden.
    .help = Führ die Einrichtung noch einmal aus. Sie schaltet den Schutz ein, der dafür fehlt.
unknown_module = { $computer ->
        [here] { $module ->
                [missing] Die App wollte einen Teil prüfen, der auf diesem Computer nicht vorhanden ist.
               *[other] Die App wollte „{ $module }“ prüfen, aber dieser Teil ist auf diesem Computer nicht vorhanden.
            }
        [unnamed] { $module ->
                [missing] Die App wollte einen Teil prüfen, der auf dem anderen Computer nicht vorhanden ist.
               *[other] Die App wollte „{ $module }“ prüfen, aber dieser Teil ist auf dem anderen Computer nicht vorhanden.
            }
       *[other] { $module ->
                [missing] Die App wollte einen Teil prüfen, der auf { $computer } nicht vorhanden ist.
               *[other] Die App wollte „{ $module }“ prüfen, aber dieser Teil ist auf { $computer } nicht vorhanden.
            }
    }
update_already_ended = Dieses Update ist schon beendet.
    .help = Sieh nach, wie es ausgegangen ist.
update_cleanup_blocked = { $parts ->
        [missing] Der Speicher ist fast voll, aber die gespeicherten Daten eines Updates lassen sich noch nicht löschen.
       *[other] Der Speicher ist fast voll, aber die gespeicherten Daten eines Updates lassen sich noch nicht löschen. Teile im Update: { $parts }.
    }
    .help = Schaff auf demselben Laufwerk an anderer Stelle etwas Platz.
update_closed_low_space = { $parts ->
        [missing] { $at ->
                [missing] Der Speicher war fast voll, deshalb wurden die gespeicherten Daten eines Updates früher als geplant gelöscht. Dieses Update lässt sich nicht mehr rückgängig machen.
               *[other] Der Speicher war fast voll, deshalb wurden die gespeicherten Daten eines Updates früher als geplant gelöscht. Dieses Update lässt sich nicht mehr rückgängig machen. Zeitpunkt des Updates: { $at }.
            }
       *[other] { $at ->
                [missing] Der Speicher war fast voll, deshalb wurden die gespeicherten Daten eines Updates früher als geplant gelöscht. Dieses Update lässt sich nicht mehr rückgängig machen. Teile im Update: { $parts }.
               *[other] Der Speicher war fast voll, deshalb wurden die gespeicherten Daten eines Updates früher als geplant gelöscht. Dieses Update lässt sich nicht mehr rückgängig machen. Teile im Update: { $parts }. Zeitpunkt des Updates: { $at }.
            }
    }
update_did_not_start = Es ist nicht klar, ob das Update begonnen hat.
    .help = Sieh dir das letzte Update an, bevor du es noch einmal versuchst.
update_failed = Das Update hat nicht geklappt, und jeder Teil hat seine alte Version.
    .help = Versuch es später noch einmal.
update_interrupted = { $parts ->
        [missing] { $step ->
                [missing] Ein Update ist stehen geblieben, bevor es fertig war.
               *[other] { $total ->
                        [missing] Ein Update ist bei Schritt { $step } stehen geblieben, bevor es fertig war.
                       *[other] Ein Update ist bei Schritt { $step } von { $total } stehen geblieben.
                    }
            }
       *[other] { $step ->
                [missing] Ein Update ist stehen geblieben, bevor es fertig war. Teile im Update: { $parts }.
               *[other] { $total ->
                        [missing] Ein Update ist bei Schritt { $step } stehen geblieben, bevor es fertig war. Teile im Update: { $parts }.
                       *[other] Ein Update ist bei Schritt { $step } von { $total } stehen geblieben. Teile im Update: { $parts }.
                    }
            }
    }
    .help = Starte das Update noch einmal, um es abzuschließen.
update_module_unhealthy = { $parts ->
        [missing] { $module ->
                [missing] Ein Teil von { -cortexkit } funktioniert seit einem Update nicht mehr.
               *[other] „{ $module }“ funktioniert seit einem Update nicht mehr.
            }
       *[other] { $module ->
                [missing] Ein Teil von { -cortexkit } funktioniert seit einem Update nicht mehr. Teile im Update: { $parts }.
               *[other] „{ $module }“ funktioniert seit einem Update nicht mehr. Teile im Update: { $parts }.
            }
    }
    .help = Starte den Teil neu. Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
update_not_finished = { $updated ->
        [missing] { $not_updated ->
                [missing] Das Update wurde nicht fertig.
               *[other] Das Update wurde nicht fertig. Noch nicht aktualisiert: { $not_updated }.
            }
       *[other] { $not_updated ->
                [missing] Das Update wurde nicht fertig. Schon aktualisiert: { $updated }.
               *[other] Das Update wurde nicht fertig. Schon aktualisiert: { $updated }. Noch nicht aktualisiert: { $not_updated }.
            }
    }
    .help = Starte das Update noch einmal, um es abzuschließen.
update_plan_not_possible = { -cortexkit } hat keinen sicheren Weg für dieses Update gefunden.
    .help = Lass { -cortexkit } sich selbst prüfen und versuch es dann noch einmal.
update_record_unreadable = Die Aufzeichnung eines Updates lässt sich nicht lesen.
    .help = Hol dir Hilfe auf cortexkit.io/support.
update_recovered = Das frühere Update, das stehen geblieben war, ist erledigt: Es wurde abgeschlossen oder rückgängig gemacht.
    .help = Du kannst mit den anderen Updates weitermachen.
update_recovery_failed = Ein früheres Update ist stehen geblieben und ließ sich weder abschließen noch rückgängig machen.
    .help = Versuch es noch einmal. Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
update_run_not_found = Die Einzelheiten zu diesem Update gibt es nicht mehr.
    .help = Sieh dir stattdessen das letzte Update an.
update_running = { $parts ->
        [missing] Ein Update läuft noch.
       *[other] Ein Update läuft noch. Teile im Update: { $parts }.
    }
update_stop_too_late = Das Update ist schon so weit, dass es sich nicht mehr stoppen lässt.
    .help = Warte, bis das Update beendet ist.
update_undo_interrupted = { $parts ->
        [missing] Das Rückgängigmachen eines Updates wurde unterbrochen.
       *[other] Das Rückgängigmachen eines Updates wurde unterbrochen. Teile im Update: { $parts }.
    }
    .help = Sieh dir das Update an oder setz das Rückgängigmachen fort.
update_undo_running = { $parts ->
        [missing] Ein Update wird gerade rückgängig gemacht.
       *[other] Ein Update wird gerade rückgängig gemacht. Teile im Update: { $parts }.
    }
update_undo_unconfirmed = { $parts ->
        [missing] Es ist nicht klar, ob ein Update noch rückgängig gemacht wird.
       *[other] Es ist nicht klar, ob ein Update noch rückgängig gemacht wird. Teile im Update: { $parts }.
    }
    .help = Sieh dir das Update noch einmal an, bevor du { -cortexkit } startest.
vault_did_not_restart = Der „{ -credential-vault }“ wurde beendet und ist nicht wieder gestartet.
    .help = Starte den { -cortexkit }-Dienst noch einmal. Falls das nicht hilft, lass { -cortexkit } sich selbst prüfen.
vault_key_missing = { $computer ->
        [here] Dieser Computer findet keinen Schlüssel, der den Tresor öffnet.
        [unnamed] Der Computer findet keinen Schlüssel, der den Tresor öffnet.
       *[other] { $computer } findet keinen Schlüssel, der den Tresor öffnet.
    }
    .help = Sieh im Passwortspeicher des Computers nach oder öffne den Tresor auf einem Gerät, das den Schlüssel hat.
vault_key_store_unavailable = { $computer ->
        [here] Der Tresor kommt nicht an seinen Schlüssel, weil der Passwortspeicher dieses Computers gesperrt ist oder nicht antwortet.
        [unnamed] Der Tresor kommt nicht an seinen Schlüssel, weil der Passwortspeicher des Computers gesperrt ist oder nicht antwortet.
       *[other] Der Tresor kommt nicht an seinen Schlüssel, weil der Passwortspeicher von { $computer } gesperrt ist oder nicht antwortet.
    }
    .help = Entsperre den Passwortspeicher, damit der Tresor seinen Schlüssel lesen kann.
vault_locked = Der Tresor kann deine gespeicherten Schlüssel nicht lesen.
    .help = { $computer ->
        [here] Sieh dir auf diesem Computer den Zustand des Tresors an.
        [unnamed] Sieh dir auf dem Computer den Zustand des Tresors an.
       *[other] Sieh dir auf { $computer } den Zustand des Tresors an.
    }
vault_password_needed = Der Tresor kann deine gespeicherten Schlüssel erst lesen, wenn er sein Passwort bekommt.
    .help = Gib das Passwort des Tresors ein.
vault_waits_for_password = Der Tresor wartet auf sein Passwort.
    .help = Entsperre ihn und versuch es dann noch einmal.
verify_cancelled = „Bestätige, dass du es bist“ wurde geschlossen, bevor eine Antwort übernommen wurde.
    .help = Versuch es noch einmal, falls du es noch willst.
verify_declined = Bei „Bestätige, dass du es bist“ wurde mit Nein geantwortet.
verify_setup_needed = { $computer ->
        [here] Dieser Computer ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
        [unnamed] Der Computer ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
       *[other] { $computer } ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie ergänzt, was fehlt.
verify_unavailable = { $computer ->
        [here] „Bestätige, dass du es bist“ hat auf diesem Computer nicht funktioniert.
        [unnamed] „Bestätige, dass du es bist“ hat auf dem Computer nicht funktioniert.
       *[other] „Bestätige, dass du es bist“ hat auf { $computer } nicht funktioniert.
    }
    .help = Versuch es noch einmal oder mach es auf einem anderen gekoppelten Gerät.

account_entry_changed = Der gewählte Computer ließ sich keinem Eintrag in deinem Konto zuordnen.
    .help = Wähle den Eintrag für den Computer noch einmal aus.

account_list_unreadable = { -cortexkit } konnte die Liste der Computer in deinem Konto nicht lesen.
    .help = Versuch es noch einmal.

backup_changed = Diese Sicherung ist nicht mehr verfügbar.
    .help = Wähle erneut eine Sicherung aus.

backup_needed = Es wurde keine Sicherung ausgewählt.
    .help = Lass dir die Sicherungen anzeigen und wähle dann eine anhand ihrer ID aus.

backup_not_ready = Diese Sicherung ist noch nicht für die Wiederherstellung bereit.
    .help = Prüfe deine Verbindung, bevor du weitermachst.

backup_unreadable = { -cortexkit } konnte die Liste oder die Details der Sicherungen nicht lesen.
    .help = Versuch es noch einmal.

data_on_other_disk = { $module } verwendet ein anderes Laufwerk. Seine Daten bleiben unverändert.

delete_last_backup = { $computer ->
        [unnamed] Die letzte Sicherung des verlorenen Computers löschen, sobald du sie nicht mehr brauchst
       *[other] Die letzte Sicherung von { $computer } löschen, sobald du sie nicht mehr brauchst
    }

destination_unreadable = { $computer ->
        [here] { -cortexkit } konnte die Datenordner auf diesem Computer nicht prüfen. Es wurde nichts geändert.
        [unnamed] { -cortexkit } konnte die Datenordner auf dem betreffenden Computer nicht prüfen. Es wurde nichts geändert.
       *[other] { -cortexkit } konnte die Datenordner auf { $computer } nicht prüfen. Es wurde nichts geändert.
    }
    .short = Datenordner nicht geprüft. Nichts geändert.

dismiss_not_allowed = Diese Wiederherstellung lässt sich gerade nicht schließen.

download_models = Die Modelle für Suche und Sprache herunterladen
    .help = Die Modelle werden für die Such- oder Sprachfunktionen gebraucht, die du eingeschaltet hast.

download_timed_out = Der Download kam fünf Minuten lang nicht weiter.
    .help = Prüfe deine Verbindung und setze dann die Wiederherstellung fort.

folder_unreadable = Die Daten aus der Sicherung oder der Ordner, in den sie sollen, lassen sich nicht verwenden.
    .short = Sicherungsdaten oder Zielordner nicht nutzbar

here_unreadable = { $computer ->
        [here] { -cortexkit } konnte nicht prüfen, was auf diesem Computer verloren gehen würde. Es wurde nichts geändert.
        [unnamed] { -cortexkit } konnte nicht prüfen, was auf dem betreffenden Computer verloren gehen würde. Es wurde nichts geändert.
       *[other] { -cortexkit } konnte nicht prüfen, was auf { $computer } verloren gehen würde. Es wurde nichts geändert.
    }
    .short = Mögliche Verluste ungeklärt. Nichts geändert.

installer_busy = Eine Installation, ein Update, eine Deinstallation oder eine Wiederherstellung läuft bereits.
    .help = Warte, bis sie fertig ist, bevor du weitermachst.

interrupted = Die Wiederherstellung wurde unterbrochen, als die Daten eines Teils an ihren Platz kamen.
    .short = Beim Einsetzen der Daten unterbrochen

look_at_permissions = { $computer ->
        [here] Die Berechtigungen auf diesem Computer durchsehen
        [unnamed] Die Berechtigungen auf dem betreffenden Computer durchsehen
       *[other] Die Berechtigungen auf { $computer } durchsehen
    }
    .help = Einige davon musst du erneut erteilen.

loss_changed = { $computer ->
        [here] Seit du den Plan gesehen hast, hat sich geändert, was auf diesem Computer gelöscht würde.
        [unnamed] Seit du den Plan gesehen hast, hat sich geändert, was auf dem betreffenden Computer gelöscht würde.
       *[other] Seit du den Plan gesehen hast, hat sich geändert, was auf { $computer } gelöscht würde.
    }
    .short = Die Liste der zu löschenden Daten hat sich geändert
    .help = Erstelle einen neuen Plan.

machine_bad_args = Diese Version versteht die Anfrage nicht, mit welchem der beiden Computer du weitermachen willst.
    .short = Diese Version versteht die Auswahl nicht
    .help = Schau nach, ob es ein Update gibt.

machine_keep_both_not_yet = Mit dieser Version kannst du noch nicht beide Computer behalten. Auf dem kopierten Computer läuft nichts von { -cortexkit }, bis du dich entschieden hast.
    .short = Der kopierte Computer wartet auf deine Wahl
    .help = Wähle, mit welchem der beiden Computer du weitermachst.

machine_needs_person = Der Tresor braucht deinen Wiederherstellungsschlüssel oder dein Passwort, konnte dich aber nicht danach fragen.
    .short = Wiederherstellungsschlüssel oder Passwort nötig
    .help = Öffne den Tresor in einem Terminal.

machine_not_waiting = { $computer ->
        [here] Dieser Computer wartet nicht darauf, dass du entscheidest, mit welchem Computer du weitermachst.
        [unnamed] Der betreffende Computer wartet nicht darauf, dass du entscheidest, mit welchem Computer du weitermachst.
       *[other] { $computer } wartet nicht darauf, dass du entscheidest, mit welchem Computer du weitermachst.
    }
    .short = Es steht keine Wahl an

machine_service_too_old = Der Dienst von { -cortexkit } ist zu alt, um zu fragen, mit welchem Computer du weitermachst.
    .short = Der Dienst ist zu alt für diese Frage
    .help = Installiere das Update.

machine_service_unreadable = { $computer ->
        [here] Der Dienst hat nicht gemeldet, ob { -cortexkit } auf diesen Computer kopiert wurde.
        [unnamed] Der Dienst hat nicht gemeldet, ob { -cortexkit } auf den betreffenden Computer kopiert wurde.
       *[other] Der Dienst hat nicht gemeldet, ob { -cortexkit } auf { $computer } kopiert wurde.
    }
    .short = Der Dienst hat nicht gemeldet, ob es eine Kopie ist
    .help = Prüfe, ob { -cortexkit } läuft, und versuch es dann noch einmal.

machine_state_changed = { $computer ->
        [here] Seit der Frage, welchen Computer du verwenden willst, hat sich der Zustand dieses Computers geändert.
        [unnamed] Seit der Frage, welchen Computer du verwenden willst, hat sich der Zustand des betreffenden Computers geändert.
       *[other] Seit der Frage, welchen Computer du verwenden willst, hat sich der Zustand von { $computer } geändert.
    }
    .short = Der Zustand des Computers hat sich geändert
    .help = Öffne die Frage noch einmal.

machine_use_again_not_yet = Diese Version kann einen Computer nicht wieder verwenden, nachdem ein anderer ihn ersetzt hat, weil seine Fonsos und ihre Chats gelöscht würden. Es wurde nichts geändert.
    .help = Mach mit dem anderen Computer weiter und such nach Updates.
machine_vault_closed = { $computer ->
        [here] Die gespeicherten Schlüssel lassen sich auf diesem Computer nicht öffnen.
        [unnamed] Die gespeicherten Schlüssel lassen sich auf dem betreffenden Computer nicht öffnen.
       *[other] Die gespeicherten Schlüssel lassen sich auf { $computer } nicht öffnen.
    }
    .help = Öffne den Tresor mit dem Wiederherstellungsschlüssel oder dem Passwort.

machine_vault_not_opened = Von dort, wo du die Anfrage gestellt hast, ließen sich die gespeicherten Schlüssel nicht öffnen.
    .short = Gespeicherte Schlüssel ließen sich nicht öffnen
    .help = { $computer ->
            [here] Öffne den Tresor in einem Terminal auf diesem Computer.
            [unnamed] Öffne den Tresor in einem Terminal auf dem betreffenden Computer.
           *[other] Öffne den Tresor in einem Terminal auf { $computer }.
        }

machine_vault_too_old = { $computer ->
        [here] „{ -credential-vault }“ ist zu alt, um zu prüfen, ob sich die gespeicherten Schlüssel auf diesem Computer öffnen lassen.
        [unnamed] „{ -credential-vault }“ ist zu alt, um zu prüfen, ob sich die gespeicherten Schlüssel auf dem betreffenden Computer öffnen lassen.
       *[other] „{ -credential-vault }“ ist zu alt, um zu prüfen, ob sich die gespeicherten Schlüssel auf { $computer } öffnen lassen.
    }
    .short = Der Tresor ist zu alt, um die Schlüssel zu prüfen
    .help = Installiere das Update.

machine_vault_unsure = { $computer ->
        [here] „{ -credential-vault }“ konnte nicht prüfen, ob sich die gespeicherten Schlüssel auf diesem Computer öffnen lassen.
        [unnamed] „{ -credential-vault }“ konnte nicht prüfen, ob sich die gespeicherten Schlüssel auf dem betreffenden Computer öffnen lassen.
       *[other] „{ -credential-vault }“ konnte nicht prüfen, ob sich die gespeicherten Schlüssel auf { $computer } öffnen lassen.
    }
    .short = Unklar, ob sich die Schlüssel öffnen lassen
    .help = Versuch es noch einmal.

module_restore_failed = Ein Teil von { -cortexkit } hat das Ergebnis der Wiederherstellung nicht vollständig gemeldet.
    .short = Ein Teil hat sein Ergebnis nicht gemeldet

module_start_failed = Ein Teil von { -cortexkit } konnte mit den Daten aus der Sicherung nicht starten.
    .short = Ein Teil konnte mit den gesicherten Daten nicht starten

new_plan_needed = { $computer ->
        [here] Es wurde auf diesem Computer nichts geändert.
        [unnamed] Es wurde auf dem betreffenden Computer nichts geändert.
       *[other] Es wurde auf { $computer } nichts geändert.
    }
    .help = Erstelle einen neuen Wiederherstellungsplan, um zu prüfen, was jetzt verloren gehen würde.

new_recovery_key = Einen neuen Wiederherstellungsschlüssel erstellen
    .help = Damit kannst du den Tresor öffnen, falls er seinen eigenen Schlüssel verliert.

no_device_list = „{ -connected-devices }“ hat die Liste der Computer in deinem Konto noch nicht gelesen.
    .short = Die Liste der Computer ist noch nicht bereit
    .help = Prüfe die Internetverbindung.

no_room = Es ist nicht genug Platz da, um diese Daten wiederherzustellen. Frei: { $free_bytes }. Benötigt: { $needed_bytes }.
    .short = Nicht genug Platz für die Wiederherstellung
    .help = Gib Speicherplatz frei und versuch es noch einmal.

not_in_account = { $computer ->
        [here] Dieser Computer gehört noch nicht zu deinem { -cortexkit }-Konto.
        [unnamed] Der betreffende Computer gehört noch nicht zu deinem { -cortexkit }-Konto.
       *[other] { $computer } gehört noch nicht zu deinem { -cortexkit }-Konto.
    }
    .help = Tritt auf dem betreffenden Computer deinem Konto bei, bevor du die Sicherung wiederherstellst.

operator_declined = Die Anfrage wurde nicht genehmigt. Es wurde nichts geändert.

operator_presence_unavailable = { -cortexkit } konnte dich nicht bitten zu bestätigen, dass du es bist.

output_unavailable = { -cortexkit } konnte die Einzelheiten zur Wiederherstellung nicht ausgeben.

pair_phone = { $computer ->
        [here] Dein Telefon mit diesem Computer koppeln
        [unnamed] Dein Telefon mit dem betreffenden Computer koppeln
       *[other] Dein Telefon mit { $computer } koppeln
    }

plan_invalid = { -cortexkit } konnte für diese Sicherung keinen Wiederherstellungsplan erstellen.
    .help = Schau nach, ob es ein Update gibt.

programs_changed = { $computer ->
        [here] Die Programme auf diesem Computer haben sich seit Beginn der Wiederherstellung geändert.
        [unnamed] Die Programme auf dem betreffenden Computer haben sich seit Beginn der Wiederherstellung geändert.
       *[other] Die Programme auf { $computer } haben sich seit Beginn der Wiederherstellung geändert.
    }
    .short = Programme haben sich bei der Wiederherstellung geändert
    .help = Mach die Wiederherstellung rückgängig und erstelle dann einen neuen Plan.

remove_lost_computer = Entferne den alten Computer aus deinem Konto. Das geht in Alfonso auf einem anderen Computer oder auf deinem Telefon, oder direkt auf account.cortexkit.io.
remove_lost_unavailable = Diese Version von { -cortexkit } kann einen verlorenen Computer während der Wiederherstellung nicht aus deinem Konto entfernen.
    .short = Die Wiederherstellung kann den Computer nicht entfernen
    .help = Entferne den verlorenen Computer zuerst aus deinem Konto und fang dann von vorn an.

restore_interrupted = Es ist unklar, wie weit die Wiederherstellung gekommen ist.
    .help = Prüfe den Stand der Wiederherstellung, bevor du es noch einmal versuchst.

restore_open = Es ist bereits eine Wiederherstellung offen.

restore_record_unreadable = Lass die Datenordner, wo sie sind. { -cortexkit } konnte nicht prüfen oder festhalten, was sich geändert hat.
    .short = Lass die Datenordner, wo sie sind.
    .help = Versuch, die Wiederherstellung fortzusetzen, ohne die Ordner zu verschieben.

restore_running = Diese Wiederherstellung läuft bereits.

resume_not_allowed = Die Wiederherstellung lässt sich von diesem Stand aus nicht fortsetzen.
    .help = Prüfe, wie weit sie ist.

review_too_long = { $computer ->
        [here] Diese Wiederherstellung würde auf diesem Computer mehr Daten löschen, als in einer Frage angezeigt werden können.
        [unnamed] Diese Wiederherstellung würde auf dem betreffenden Computer mehr Daten löschen, als in einer Frage angezeigt werden können.
       *[other] Diese Wiederherstellung würde auf { $computer } mehr Daten löschen, als in einer Frage angezeigt werden können.
    }
    .short = Zu viele Daten würden gelöscht, um sie aufzulisten
    .help = Verschiebe oder lösche zuerst einen Teil dieser Daten.

run_unknown = { -cortexkit } konnte diese Wiederherstellung nicht finden.
    .help = Prüfe die ID der Wiederherstellung.

service_unavailable = { -cortexkit } konnte nicht bestätigen, was mit der Anfrage zur Wiederherstellung passiert ist.
    .short = Unklar, was mit der Anfrage passiert ist
    .help = Prüfe den Stand der Wiederherstellung, bevor du es noch einmal versuchst.

settings_unavailable = Diese Version von { -cortexkit } kann die Einstellungen aus dem Wiederherstellungsplan nicht anwenden.
    .short = Einstellungen aus dem Plan nicht anwendbar
    .help = Erstelle einen neuen Plan, bevor du weitermachst.

space_unknown = { -cortexkit } konnte nicht prüfen, wie viel Platz diese Sicherung braucht. Es wurde nichts geändert.
    .short = Platzbedarf unbekannt. Nichts geändert.

start_timed_out = Dieser Teil hat den Start mit den Daten aus der Sicherung nicht abgeschlossen.
    .short = Ein Teil hat den Start nicht abgeschlossen

still_writing = Ein Programm von einem früheren Versuch arbeitet noch an den Daten dieses Teils. Sonst wurde nichts geändert.
    .short = Daten noch in Arbeit. Sonst nichts geändert.
    .help = Versuch es noch einmal, wenn das Programm fertig ist.

too_many_fonsos = { $computer ->
        [here] Auf diesem Computer würden mehr als 200 Fonsos gelöscht. Das sind zu viele, um sie einzeln zu zeigen.
        [unnamed] Auf dem betreffenden Computer würden mehr als 200 Fonsos gelöscht. Das sind zu viele, um sie einzeln zu zeigen.
       *[other] Auf { $computer } würden mehr als 200 Fonsos gelöscht. Das sind zu viele, um sie einzeln zu zeigen.
    }
    .short = Zu viele Fonsos würden gelöscht, um sie aufzulisten
    .help = Verschiebe oder lösche sie zuerst.

undo_not_allowed = Von dieser Wiederherstellung lässt sich jetzt nichts rückgängig machen.

update_first = { $parts ->
        [missing] { -cortexkit } braucht ein Update, bevor du die Wiederherstellung fortsetzen kannst.
        [one] { $parts } braucht ein Update, bevor du die Wiederherstellung fortsetzen kannst.
       *[other] Diese Teile brauchen ein Update, bevor du die Wiederherstellung fortsetzen kannst: { $parts }.
    }
    .short = Zum Fortsetzen ist ein Update nötig
    .help = Aktualisiere zuerst { -cortexkit }.

update_required = Diese Sicherung braucht eine neuere Version.
    .help = Aktualisiere zuerst { -cortexkit }.

wrong_account = Die Sicherung gehört zu einem anderen Konto.
    .help = Wähle eine Sicherung aus diesem Konto.

needs_recovery_key = Ohne den Wiederherstellungsschlüssel deines Kontos lässt sich die Sicherung nicht öffnen.
    .short = Wiederherstellungsschlüssel nötig
    .help = Gib den Wiederherstellungsschlüssel ein, um die Wiederherstellung fortzusetzen.

needs_sign_in = Um eine Sicherung wiederherzustellen, musst du bei deinem { -cortexkit }-Konto angemeldet sein.
    .short = Anmeldung nötig
    .help = Melde dich an und setz dann die Wiederherstellung fort.

plan_not_confirmed = { -cortexkit } konnte die Sicherung oder die Computer in deinem Konto gerade nicht prüfen.
    .short = Sicherung oder Computer nicht geprüft
    .help = Prüfe die Internetverbindung und versuch es dann noch einmal.

recovery_incomplete = In der Wiederherstellungskopie deines Kontos fehlt ein Schlüssel. Ein anderer Wiederherstellungsschlüssel hilft nicht.
    .short = In der Wiederherstellungskopie deines Kontos fehlt ein Schlüssel

recovery_key_wrong = Dieser Wiederherstellungsschlüssel hat die Sicherung deines Kontos nicht geöffnet.
    .help = Prüfe den Wiederherstellungsschlüssel und gib ihn dann noch einmal ein.

recovery_not_set_up = Diese Sicherung lässt sich nicht mit einem Wiederherstellungsschlüssel öffnen, weil noch keiner eingerichtet war, als sie gemacht wurde.
    .short = Kein Wiederherstellungsschlüssel für diese Sicherung
    .help = Wenn der alte Computer noch läuft, richte dort einen Wiederherstellungsschlüssel ein und mach eine neue Sicherung. Stell dann diese wieder her.

recovery_other_key = Dieser Wiederherstellungsschlüssel ist gültig, gehört aber zu etwas anderem und nicht zu den Sicherungen deines Kontos.
    .short = Bewahre diesen Wiederherstellungsschlüssel auf: Er gehört zu etwas anderem
    .help = Bewahre diesen Wiederherstellungsschlüssel unbedingt auf.

recovery_unavailable = Der Tresor konnte den Wiederherstellungsschlüssel nicht prüfen.
    .help = Versuch es noch einmal.

recovery_unreachable = Dein { -cortexkit }-Konto war nicht erreichbar. Deshalb wurde der Wiederherstellungsschlüssel nicht geprüft.
    .short = Wiederherstellungsschlüssel nicht geprüft
    .help = Prüfe die Internetverbindung und versuch es dann noch einmal.

recovery_uses_old_code = Die Sicherungen deines Kontos lassen sich noch mit dem älteren Wiederherstellungscode öffnen, nicht mit den 24 Wiederherstellungswörtern.
    .short = Älterer Wiederherstellungscode nötig
    .help = Gib den älteren Wiederherstellungscode ein, um die Wiederherstellung fortzusetzen.

restore_data_moved = Seit der Wiederherstellung hat sich die Einstellung für den Datenordner von „{ $module }“ geändert. Deshalb wurde nichts verschoben.
    .short = Die Einstellung für einen Datenordner hat sich geändert
    .help = Mach die Änderung an der Einstellung für den Ordner rückgängig und versuch es dann noch einmal.

restore_name_taken = Dort, wo die Wiederherstellung etwas ablegen muss, gibt es schon etwas: { $path }.
    .short = Ein Name für die Wiederherstellung ist belegt
    .help = Sieh nach, was dort liegt. Wenn du es nicht brauchst, verschieb es an einen anderen Ort und versuch es dann noch einmal.
