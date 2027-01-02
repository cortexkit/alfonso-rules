agent_archived = Der Fonso, dem diese Automatisierung gehört, ist archiviert.
    .help = Hol den Fonso zurück, bevor du seine Automatisierungen änderst.
agent_moved = Der Fonso wurde auf einen anderen Computer verschoben.
    .help = Verwalte diese Automatisierung dort.
agent_moving = Der Fonso wird gerade auf einen anderen Computer verschoben.
    .help = Bis er dort ist, beginnen keine neuen Durchläufe. Danach brauchen manche Automatisierungen vielleicht eine Genehmigung.
agent_rests = { $computer ->
        [here] Dieser Computer wurde aus deinem Konto entfernt. Deshalb arbeitet dieser Fonso hier vorerst nicht.
        [unnamed] Der Computer wurde aus deinem Konto entfernt. Deshalb arbeitet dieser Fonso dort vorerst nicht.
       *[other] { $computer } wurde aus deinem Konto entfernt. Deshalb arbeitet dieser Fonso dort vorerst nicht.
    }
    .help = Seine Automationen laufen von selbst weiter, sobald du ihn dort wieder arbeiten lässt.
agent_rests_other = { $computer ->
        [here] Dieser Fonso arbeitet auf diesem Computer vorerst nicht.
        [unnamed] Dieser Fonso arbeitet auf dem Computer vorerst nicht.
       *[other] Dieser Fonso arbeitet auf { $computer } vorerst nicht.
    }
agent_retired = Diese Automatisierung braucht einen Fonso, der im Ruhestand ist.
    .help = Bitte einen Fonso, sie so einzurichten, dass sie ohne den Fonso im Ruhestand auskommt.
approval_declined = Du hast die Anfrage abgelehnt, diese Automatisierung ausführen zu lassen.
    .help = Wenn du sie jetzt doch willst, bitte den Fonso, eine neue Version zu installieren.
approval_expired = Die Genehmigungsanfrage ist ohne Antwort zu Ende gegangen.
    .help = Bitte den Fonso, die Automatisierung noch einmal zu installieren. Dann bekommst du eine neue Anfrage.
bus_unreachable = { $duration ->
        [missing] „{ -automations }“ kann keine Ereignisse empfangen.
       *[other] „{ -automations }“ kann schon { $duration } lang keine Ereignisse empfangen.
    }
    .help = Es wird weiter versucht. Manche Ereignisse kommen vielleicht verspätet an oder sind dann zu alt.
computer_replaced = Diese Automatisierung wurde angehalten, weil dieser Computer ersetzt wurde.
event_reader_retrying = „{ -automations }“ versucht wieder, Ereignisse zu empfangen. Einige Automatisierungen starten vielleicht verspätet.
    .help = Manche Ereignisse sind vielleicht zu alt, wenn sie ankommen.
flow_change_unknown = „{ -automations }“ konnte nicht feststellen, ob die Änderung wirksam wurde.
    .help = Sieh dir die Automatisierung an, bevor du es noch einmal versuchst.
flow_needs_reconcile = Es ist unklar, ob ein Schritt dieser Automatisierung fertig geworden ist.
    .help = Sieh nach, was der Schritt getan hat, bevor du ihn wiederholst.
flow_not_found = Diese Automatisierung wurde nicht gefunden.
    .help = Aktualisiere die Liste.
flow_read_failed = „{ -automations }“ konnte die angeforderten Informationen nicht lesen.
    .help = Versuch es gleich noch einmal.
flow_removed = Diese Automatisierung wurde entfernt.
key_not_granted = Diese Automatisierung darf einen Schlüssel nicht verwenden, den sie braucht.
    .help = Füge den Schlüssel hinzu und bitte den Fonso, eine neue Version der Automatisierung zu installieren.
managed_copy = Du kannst diese Automatisierung nicht aus der Liste der Automatisierungen entfernen.
    .help = Ändere sie dort, wo sie eingerichtet wurde.
module_not_running = { $computer ->
        [here] „{ $module }“ läuft auf diesem Computer nicht.
        [unnamed] „{ $module }“ läuft auf dem Computer nicht.
       *[other] „{ $module }“ läuft auf { $computer } nicht.
    }
    .help = { $computer ->
        [here] Sieh nach, ob es hier installiert ist.
        [unnamed] Sieh nach, ob es dort installiert ist.
       *[other] Sieh nach, ob es auf { $computer } installiert ist.
    }
move_check_pending = Die Prüfung dieser Automatisierung auf dem neuen Computer konnte nicht abgeschlossen werden.
    .help = „{ -automations }“ versucht es noch einmal.
move_install_failed = Diese Automatisierung konnte auf dem neuen Computer nicht installiert werden.
    .help = „{ -automations }“ versucht es innerhalb einer Stunde noch einmal.
move_not_checked = Diese Automatisierung wurde auf dem neuen Computer noch nicht geprüft.
move_package_missing = { $computer ->
        [here] Auf diesem Computer gibt es keine genehmigte Version des Pakets, das diese Automatisierung braucht.
        [unnamed] Auf dem Computer gibt es keine genehmigte Version des Pakets, das diese Automatisierung braucht.
       *[other] Auf { $computer } gibt es keine genehmigte Version des Pakets, das diese Automatisierung braucht.
    }
    .help = { $computer ->
        [here] Installiere das Paket auf diesem Computer.
        [unnamed] Installiere das Paket dort.
       *[other] Installiere das Paket auf { $computer }.
    }
move_reason_unknown = Es ist unklar, warum diese Automatisierung nach dem Verschieben noch wartet.
    .help = Versuch es gleich noch einmal.
move_settings_invalid = Die Einstellungen dieser Automatisierung funktionieren auf dem neuen Computer nicht.
    .help = Bitte den Fonso, sie mit anderen Einstellungen zu starten.
move_version_mismatch = { $computer ->
        [here] Dieselbe Version des Pakets enthält auf diesem Computer andere Anweisungen.
        [unnamed] Dieselbe Version des Pakets enthält auf dem Computer andere Anweisungen.
       *[other] Dieselbe Version des Pakets enthält auf { $computer } andere Anweisungen.
    }
    .help = Aktualisiere das Paket.
permission_lost = Diese Automatisierung hat eine Berechtigung verloren, die sie braucht.
    .help = Prüfe ihre Berechtigungen. Wenn du sie wieder erteilt hast und die Automatisierung angehalten bleibt, wähle „Fortsetzen“.
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] Dieser Computer hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
            [one] Dieser Computer hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
           *[other] Dieser Computer hat { $count } Anfragen nach Berechtigungen für Automatisierungen abgelehnt.
        }
        [unnamed] { $count ->
            [missing] Ein Computer hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
            [one] Ein Computer hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
           *[other] Ein Computer hat { $count } Anfragen nach Berechtigungen für Automatisierungen abgelehnt.
        }
       *[other] { $count ->
            [missing] { $computer } hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
            [one] { $computer } hat eine Anfrage nach Berechtigungen für Automatisierungen abgelehnt.
           *[other] { $computer } hat { $count } Anfragen nach Berechtigungen für Automatisierungen abgelehnt.
        }
    }
    .help = Automatisierungen, die diese Berechtigungen brauchen, laufen vielleicht nicht.
persona_off = Die Persona, zu der diese Automatisierung gehört, ist ausgeschaltet.
    .help = Schalte die Persona wieder ein.
persona_unknown = In diesem Paket gibt es für diese Persona keine Automatisierung.
    .help = Aktualisiere die Liste.
rate_paused = Diese Automatisierung wurde angehalten, weil sie ihr Limit wiederholt erreicht hat.
    .help = Sie bleibt angehalten, bis du sie wieder einschaltest.
restarting_after_error = „{ -automations }“ wurde nach einem Fehler beendet und muss neu starten.
    .help = CortexKit versucht, es noch einmal zu starten. Falls das nicht klappt, lass CortexKit sich selbst prüfen.
restore_automations_paused = { $count ->
        [one] Nach einer Wiederherstellung ist eine Automatisierung angehalten, damit du sie dir zuerst ansehen kannst.
       *[other] Nach einer Wiederherstellung sind { $count } Automatisierungen angehalten, damit du sie dir zuerst ansehen kannst.
    }
    .help = { $count ->
        [one] Sie bleibt angehalten, bis du sie wieder einschaltest.
       *[other] Sie bleiben angehalten, bis du sie wieder einschaltest.
    }
restore_reminders_due = { $count ->
        [one] Eine Erinnerung war vor der Wiederherstellung fällig und ist vielleicht nie bei dir angekommen.
       *[other] { $count } Erinnerungen waren vor der Wiederherstellung fällig und sind vielleicht nie bei dir angekommen.
    }
    .help = { $count ->
        [one] Sieh nach, ob du sie bekommen hast, bevor du noch einmal um sie bittest.
       *[other] Sieh nach, welche du bekommen hast, bevor du noch einmal um eine bittest.
    }
restore_reminders_unfinished = { $count ->
        [one] Laut der Sicherung wurde eine Erinnerung gestartet, aber es steht nicht darin, ob sie fertig wurde. Vielleicht ist sie nie bei dir angekommen.
       *[other] Laut der Sicherung wurden { $count } Erinnerungen gestartet, aber es steht nicht darin, ob sie fertig wurden. Vielleicht sind sie nie bei dir angekommen.
    }
    .help = { $count ->
        [one] Sieh nach, ob du sie bekommen hast, bevor du noch einmal um sie bittest.
       *[other] Sieh nach, welche du bekommen hast, bevor du noch einmal um eine bittest.
    }
restore_changed = Seit deiner letzten Prüfung hat sich etwas geändert. Prüfe es noch einmal.
restore_folder_needed = Wähle den Projektordner auf dem wiederhergestellten Computer erneut aus.
restore_not_verified = Der wiederhergestellte Computer konnte diese Automatisierung nicht überprüfen.
restore_package_unconfirmed = Der wiederhergestellte Computer konnte nicht bestätigen, dass er dasselbe Paket hat.
restore_permission_needed = Diese Automatisierung braucht eine Berechtigung auf dem wiederhergestellten Computer.
restore_reminder_missed = Diese Erinnerung steht auf der Liste zum Prüfen. Sie wird nicht erneut ausgeführt.
restore_time_ended = Das Enddatum dieser Automatisierung ist überschritten.
restore_undo_pending = Die Wiederherstellung ist noch nicht vollständig rückgängig gemacht.
    .help = Mach dieselbe Wiederherstellung noch einmal rückgängig.
restore_home_unconfirmed = „{ -automations }“ kann nicht bestätigen, dass dieser Fonso auf diesem Computer zu Hause ist. Deshalb bleibt diese Automatisierung aus.
restore_kind_stays_off = Automatisierungen dieser Art bleiben nach einer Wiederherstellung auf einem anderen Computer aus.
    .help = Setz sie fort, wenn sie hier laufen soll.
restore_schedule_unreadable = Der gespeicherte Zeitplan dieser Automatisierung lässt sich nicht lesen. Deshalb bleibt sie aus.
    .help = Entferne sie und richte sie neu ein.
restore_waits_for_package = { $computer ->
        [here] Diese Automatisierung läuft von selbst weiter, sobald ihr Paket auf diesem Computer installiert und genehmigt ist.
        [unnamed] Diese Automatisierung läuft von selbst weiter, sobald ihr Paket auf dem Computer installiert und genehmigt ist.
       *[other] Diese Automatisierung läuft von selbst weiter, sobald ihr Paket auf { $computer } installiert und genehmigt ist.
    }
restore_package_approval_required = Diese Version des Pakets braucht auf diesem Computer eine neue Genehmigung, bevor du die Automatisierung fortsetzen kannst.
restore_review_not_ready = Die Liste der Automatisierungen zum Prüfen ist noch nicht fertig.
    .help = Versuch es gleich noch einmal.
returned_without_data = Dieser Fonso war auf einem anderen Computer und kam ohne die neueren Daten zurück. Diese Automatisierung ist dort vielleicht schon gelaufen.
    .help = Setz sie fort, wenn sie hier laufen soll.
restore_stage_failed = Die Kopie aus der Sicherung konnte nicht vorbereitet werden. An dem, was vorher da war, hat sich nichts geändert.
    .help = Prüf, ob der Datenträger funktioniert und noch Platz hat, und versuch es dann noch einmal.
restore_swap_failed = „{ -automations }“ konnte das Verschieben der wiederhergestellten Daten nicht abschließen.
    .help = Mach die Wiederherstellung rückgängig. Bei Bedarf kannst du das Rückgängigmachen wiederholen.
run_cancelled = Der Durchlauf wurde abgebrochen. Einige Schritte sind vielleicht schon erledigt.
run_engine_mismatch = Dieser Durchlauf kann nicht weitergehen, weil sich das Programm dafür geändert hat.
run_failed = Der Durchlauf ist fehlgeschlagen. Einige Schritte sind vielleicht schon erledigt.
run_log_damaged = „{ -automations }“ kann nicht starten, weil die Aufzeichnung der unvollendeten Durchläufe beschädigt ist.
    .help = Lass CortexKit sich selbst prüfen. Es sagt dir, wie du das wiederherstellen kannst.
start_failed = „{ -automations }“ konnte nicht starten.
    .help = CortexKit versucht, es noch einmal zu starten. Falls das nicht klappt, lass CortexKit sich selbst prüfen.
starting = „{ -automations }“ startet gerade.
stopping = „{ -automations }“ wird gerade beendet.
template_copies_allowed = Fonsos können jetzt selbst Kopien dieser Automatisierung starten.
template_copies_in_all = { $after ->
        [one] Insgesamt kann bis zu { $after } Kopie laufen. Die bisherige Obergrenze lag bei { $before }.
       *[other] Insgesamt können bis zu { $after } Kopien laufen. Die bisherige Obergrenze lag bei { $before }.
    }
template_copies_no_total_limit = { $before ->
        [one] Die Gesamtzahl der Kopien ist nicht mehr begrenzt. Die Obergrenze lag bisher bei { $before } Kopie.
       *[other] Die Gesamtzahl der Kopien ist nicht mehr begrenzt. Die Obergrenze lag bisher bei { $before } Kopien.
    }
template_copies_per_fonso = { $after ->
        [one] Ein Fonso kann bis zu { $after } Kopie dieser Automatisierung haben. Die bisherige Obergrenze lag bei { $before }.
       *[other] Ein Fonso kann bis zu { $after } Kopien dieser Automatisierung haben. Die bisherige Obergrenze lag bei { $before }.
    }
template_due_date_not_shown = Einträge im Board, die auf diese Automatisierung warten, zeigen deren Zeitpunkt nicht mehr als Fälligkeit an.
template_due_date_shown = Einträge im Board, die auf diese Automatisierung warten, zeigen deren Zeitpunkt jetzt als Fälligkeit an.
template_no_longer_copied = Diese Automatisierung läuft nicht mehr in Kopien, die Fonsos selbst starten.
template_rule_changed = Eine Regel der Vorlage hat sich geändert und erlaubt möglicherweise mehr als bisher.
template_setting_wider = Die Einstellung „{ $setting }“ erlaubt mehr als bisher.
waiting_for_card = Diese Automatisierung braucht deine Genehmigung.
    .help = Sieh dir die Anfrage an.
waiting_for_key = Ein Schlüssel, den diese Automatisierung braucht, ist noch nicht bestätigt.
    .help = Sieh nach, ob du den Schlüssel hinzufügen musst.
worker_missing = Das Programm, das deine Automatisierungen ausführt, fehlt.
    .help = Installiere es noch einmal.
worker_needs_native_program = „{ -automations }“ kann nicht laufen, weil die x64-Version von CortexKit auf einem Computer mit Arm-Prozessor installiert ist.
    .help = Installiere dort die Arm64-Version von CortexKit.
worker_start_failed = Das Programm, das deine Automatisierungen ausführt, konnte nicht gestartet werden.
    .help = CortexKit versucht, es noch einmal zu starten. Falls das nicht klappt, lass CortexKit sich selbst prüfen.
automation_skipped_by_undo = Diese Automatisierung wurde fällig, während die wiederhergestellten Daten verwendet wurden. Vielleicht ist sie schon gelaufen, deshalb wurde sie nicht noch einmal ausgeführt.
reminder_skipped_by_undo = Diese Erinnerung wurde fällig, während die wiederhergestellten Daten verwendet wurden. Vielleicht wurde sie schon gesendet, deshalb wurde sie nicht noch einmal gesendet.
reminder_missed_by_restore = Diese Erinnerung wurde fällig, bevor die wiederhergestellten Automatisierungen starten konnten. Vielleicht wurde sie schon gesendet, deshalb wurde sie nicht noch einmal gesendet.
