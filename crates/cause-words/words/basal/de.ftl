agent_archived = Der Fonso, dem diese Automatisierung gehört, ist archiviert.
    .help = Hol den Fonso zurück, bevor du seine Automatisierungen änderst.
agent_moved = Der Fonso wurde auf einen anderen Computer verschoben.
    .help = Verwalte diese Automatisierung dort.
agent_moving = Der Fonso wird gerade auf einen anderen Computer verschoben.
    .help = Versuch es noch einmal, sobald er dort ist.
agent_retired = Diese Automatisierung braucht einen Fonso, der im Ruhestand ist.
approval_declined = Du hast es abgelehnt, diese Automatisierung auszuführen.
    .help = Wenn du sie jetzt doch willst, bitte den Fonso, eine neue Version zu installieren.
approval_expired = Die Genehmigungsanfrage ist ohne Antwort zu Ende gegangen.
    .help = Bitte den Fonso, die Automatisierung noch einmal zu installieren. Dann bekommst du eine neue Anfrage.
bus_unreachable = { $duration ->
        [missing] „{ -automations }“ kann keine Ereignisse empfangen.
       *[other] „{ -automations }“ kann keine Ereignisse empfangen. Das dauert schon { $duration }.
    }
event_reader_retrying = „{ -automations }“ versucht wieder, Ereignisse zu empfangen. Einige Automatisierungen starten vielleicht verspätet.
flow_change_unknown = „{ -automations }“ konnte nicht feststellen, ob die Änderung angekommen ist.
    .help = Sieh dir die Automatisierung an, bevor du es noch einmal versuchst.
flow_needs_reconcile = Es ist unklar, ob ein Schritt dieser Automatisierung fertig geworden ist.
    .help = Sieh dir die Anfrage an, bevor du den Schritt wiederholst.
flow_not_found = Diese Automatisierung wurde nicht gefunden.
flow_read_failed = „{ -automations }“ konnte die angeforderten Informationen nicht lesen.
flow_removed = Diese Automatisierung wurde entfernt.
key_not_granted = Diese Automatisierung darf einen Schlüssel nicht verwenden, den sie braucht.
    .help = Füge den Schlüssel hinzu und bitte den Fonso, eine neue Version der Automatisierung zu installieren.
managed_copy = Du kannst diese Automatisierung nicht aus der Liste der Automatisierungen entfernen.
module_not_running = { $computer ->
        [here] „{ $module }“ läuft auf diesem Computer nicht.
       *[other] „{ $module }“ läuft auf { $computer } nicht.
    }
    .help = { $computer ->
        [here] Sieh nach, ob es hier installiert ist.
       *[other] Sieh nach, ob es auf { $computer } installiert ist.
    }
move_check_pending = Diese Automatisierung konnte auf dem neuen Computer nicht fertig geprüft werden.
    .help = „{ -automations }“ versucht es noch einmal.
move_install_failed = Diese Automatisierung konnte auf dem neuen Computer nicht installiert werden.
    .help = „{ -automations }“ versucht es innerhalb einer Stunde noch einmal.
move_not_checked = Diese Automatisierung wurde auf dem neuen Computer noch nicht geprüft.
move_package_missing = { $computer ->
        [here] Auf diesem Computer gibt es keine genehmigte Version des Pakets, das diese Automatisierung braucht.
       *[other] Auf { $computer } gibt es keine genehmigte Version des Pakets, das diese Automatisierung braucht.
    }
    .help = { $computer ->
        [here] Installiere das Paket auf diesem Computer.
       *[other] Installiere das Paket auf { $computer }.
    }
move_reason_unknown = Es ist unklar, warum diese Automatisierung nach dem Verschieben noch wartet.
move_settings_invalid = Die Einstellungen dieser Automatisierung funktionieren auf dem neuen Computer nicht.
    .help = Bitte den Fonso, sie mit anderen Einstellungen zu starten.
move_version_mismatch = { $computer ->
        [here] Dieselbe Version des Pakets enthält auf diesem Computer andere Anweisungen.
       *[other] Dieselbe Version des Pakets enthält auf { $computer } andere Anweisungen.
    }
    .help = Aktualisiere das Paket.
permission_lost = Diese Automatisierung hat eine Berechtigung verloren, die sie braucht.
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] Dieser Computer hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
            [one] Dieser Computer hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
           *[other] Dieser Computer hat { $count } Anfragen nach Berechtigungen für Automatisierungen abgelehnt.
        }
       *[other] { $count ->
            [missing] { $computer } hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
            [one] { $computer } hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
           *[other] { $computer } hat { $count } Anfragen nach Berechtigungen für Automatisierungen abgelehnt.
        }
    }
persona_off = Die Persona, zu der diese Automatisierung gehört, ist ausgeschaltet.
persona_unknown = In diesem Paket gibt es für diese Persona keine Automatisierung.
rate_paused = Diese Automatisierung wurde angehalten, weil sie ihr Limit wiederholt erreicht hat.
restarting_after_error = „{ -automations }“ wurde nach einem Fehler beendet und muss neu starten.
run_cancelled = Der Durchlauf wurde abgebrochen. Einige Schritte sind vielleicht schon erledigt.
run_engine_mismatch = Dieser Durchlauf kann nicht weitergehen, weil sich das Programm dafür geändert hat.
run_failed = Der Durchlauf ist fehlgeschlagen. Einige Schritte sind vielleicht schon erledigt.
run_log_damaged = „{ -automations }“ kann nicht starten, weil die Aufzeichnung der unvollendeten Durchläufe beschädigt ist.
start_failed = „{ -automations }“ konnte nicht starten.
starting = „{ -automations }“ startet gerade.
stopping = „{ -automations }“ wird gerade beendet.
waiting_for_card = Diese Automatisierung braucht deine Genehmigung.
    .help = Sieh dir die Anfrage an.
waiting_for_key = Ein Schlüssel, den diese Automatisierung braucht, ist noch nicht bestätigt.
worker_missing = Das Programm, das deine Automatisierungen ausführt, fehlt.
    .help = Installiere es noch einmal.
worker_start_failed = Das Programm, das deine Automatisierungen ausführt, konnte nicht gestartet werden.
