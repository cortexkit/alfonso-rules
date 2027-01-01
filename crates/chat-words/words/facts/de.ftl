module_name = { $module ->
    [prefrontal] { -agent-coordination }
    [broca] { -model-runner }
    [thalamus] { -third-party-harnesses }
    [insula] { -usage-limits }
    [claustrum] { -credential-vault }
    [callosum] { -connected-devices }
    [entorhinal] { -fonsos-and-projects }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [occipital] { -chat-views }
    [colliculus] { -voice-and-media }
    [engram] { -backup-and-restore }
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[core] { -cortexkit }
}
chat_kind = { $chat_kind ->
    [thinking] Nachdenken
    [commentary] Arbeitsnotizen
    [shell] Befehle
    [edits] Änderungen an Dateien
    [reads] Lesen und Suchen
    [workers] Hilfsagenten
    [sent] Nachrichten an andere Fonsos
    [arrivals] Was von anderen ankommt
    [rides] Was mit einem Ergebnis ankommt
    [housekeeping] Aufräumen
   *[other_tools] Andere Werkzeuge
}
chat_short_thinking = Jeweils drei Zeilen
chat_short_commentary = Eine Zeile
chat_short_shell = Ohne Ausgabe
chat_short_messages = Jeweils eine Zeile
chat_short_rides = Ein Zeichen am Werkzeugaufruf
chat_stretches = { $stretches ->
    [hidden] Nicht angezeigt
    [collapsed] Jeweils eine Zeile
    [older] Neuester offen, ältere je eine Zeile
   *[open] Alle offen
}
chat_level = { $level ->
    [conversation] Gespräch
    [activity] Aktivität
    [work] Arbeit
   *[everything] Alles
}
chat_level_conversation = Nur Nachrichten. Während { $agent } arbeitet, steht in einer Zeile, was gerade passiert.
chat_level_activity = Nachrichten und dazwischen eine Zeile für jeden Arbeitsabschnitt. Drück darauf, um ihn zu öffnen.
chat_level_work = Der neueste Arbeitsabschnitt ist offen: jeder Werkzeugaufruf, das Nachdenken und die Markierung für das, was entfernt wird. Ältere Abschnitte stehen in je einer Zeile.
chat_level_work_no_drops = Der neueste Arbeitsabschnitt ist offen: jeder Werkzeugaufruf und das Nachdenken. Ältere Abschnitte stehen in je einer Zeile.
chat_level_everything = Jeder Werkzeugaufruf, auch beim Aufräumen, dazu alles Nachdenken, Zeiten, Tokenkosten und alles, was ankam, in voller Länge.
chat_width = { $width ->
    [focused] Schmal
    [comfortable] Mittel
   *[wide] Breit
}

chat_not_readable = Dieser Chat kann in der App nicht angezeigt werden.
chat_looking = Dieser Chat wird gesucht…
chat_unsupported = Diese App kann Chats auf diesem Server nicht lesen.
chat_not_kept = Dieser Chat wird nicht mehr aufbewahrt.
chat_archived = { $agent } ist archiviert.
chat_unlocking = Dieser Chat wird nach einem Neustart noch entsperrt. Es wird automatisch noch einmal versucht.
chat_not_backed_up = { $computer ->
     [here] Die Nachrichten dieses Chats fehlen auf diesem Computer, und in der Sicherung sind sie nicht enthalten.
     [unnamed] Die Nachrichten dieses Chats fehlen auf dem Computer, und in der Sicherung sind sie nicht enthalten.
    *[other] Die Nachrichten dieses Chats fehlen auf { $computer }, und in der Sicherung sind sie nicht enthalten.
}
chat_restoring = Dieser Chat wird gerade aus der Sicherung wiederhergestellt.
chat_restore_folder = { $computer ->
     [here] { $path ->
            [missing] Der Chat ist wieder da, sobald auf diesem Computer sein Ordner ausgewählt ist.
           *[other] Der Chat ist wieder da, sobald auf diesem Computer sein Ordner ausgewählt ist. Bisher war es { $path }.
        }
     [unnamed] { $path ->
             [missing] Der Chat ist wieder da, sobald auf dem Computer ein Ordner dafür ausgewählt ist.
            *[other] Der Chat ist wieder da, sobald auf dem Computer ein Ordner dafür ausgewählt ist. Bisher war es { $path }.
        }
    *[other] { $path ->
             [missing] Der Chat ist wieder da, sobald auf { $computer } ein Ordner dafür ausgewählt ist.
            *[other] Der Chat ist wieder da, sobald auf { $computer } ein Ordner dafür ausgewählt ist. Bisher war es { $path }.
        }
}
chat_restore_in_use = { $computer ->
     [here] Der Computer, von dem die Sicherung stammt, verwendet diesen Chat noch. Einige Minuten nachdem { -cortexkit } dort nicht mehr läuft, ist der Chat hier wieder da.
     [unnamed] Der Computer, von dem die Sicherung stammt, verwendet diesen Chat noch. Einige Minuten nachdem { -cortexkit } dort nicht mehr läuft, ist der Chat wieder da.
    *[other] Der Computer, von dem die Sicherung stammt, verwendet diesen Chat noch. Einige Minuten nachdem { -cortexkit } dort nicht mehr läuft, ist der Chat auf { $computer } wieder da.
}
chat_restore_retrying = Dieser Chat konnte noch nicht aus der Sicherung wiederhergestellt werden. { -cortexkit } versucht es weiter.
chat_restore_needs_owner = { $computer ->
     [here] Dieser Chat kann hier gelesen werden, aber auf diesem Computer ist noch niemand für sein Konto zuständig.
     [unnamed] Dieser Chat kann hier gelesen werden, aber auf dem Computer ist noch niemand für das Konto dieses Chats zuständig.
    *[other] Dieser Chat kann hier gelesen werden, aber auf { $computer } ist noch niemand für das Konto dieses Chats zuständig.
}

host_note_interrupted = Du hast die vorherige Antwort gestoppt.
host_note_tool_interrupted = Du hast die Antwort während eines Werkzeugaufrufs gestoppt.
host_note_continued_after_interruption = Die Antwort ist abgebrochen. Deshalb wurde der Fonso gebeten, weiterzumachen.
host_note_continued_after_restart = Das Agentenprogramm des Fonsos wurde neu gestartet. Deshalb wurde der Fonso gebeten, weiterzumachen.
host_note_continued_after_output_limit = Die Antwort hat ihr Längenlimit erreicht. Deshalb wurde der Fonso gebeten, weiterzumachen.
host_note_answer_check = Der Fonso hatte dir noch nicht geantwortet. Deshalb wurde er daran erinnert.
explanation_runner = das Agentenprogramm
explanation_plugin = das Plugin für die Anmeldung
explanation_host = das Programm, in dem der Fonso läuft
explanation_provider = der Anbieter des Modells
explanation_other = der Teil „{ $source }“

message_error_retry = Der Anbieter des Modells konnte gerade nicht antworten ({ NUMBER($status) }). Vielleicht klappt es, wenn du noch einmal sendest.
message_error_refused = { $status ->
    [missing] Der Anbieter des Modells hat diese Anfrage abgelehnt.
   *[other] Der Anbieter des Modells hat diese Anfrage abgelehnt ({ NUMBER($status) }).
}
message_error_auth = Beim Anbieter des Modells ist eine erneute Anmeldung nötig.
message_error_length = Die Antwort ist am Längenlimit des Modells abgebrochen.
message_error_unknown = Die Antwort ist fehlgeschlagen.
reply_was_stopped = Die Antwort wurde gestoppt, bevor sie fertig war.

voice_call_title = Anruf · { $duration }
voice_call_opens = { $began ->
    [missing] Ganzes Gespräch lesen
   *[other] { $began } · Ganzes Gespräch lesen
}
voice_call_not_kept = { $began ->
    [missing] Was in diesem Anruf gesagt wurde, ist nicht gespeichert.
   *[other] { $began } · Was in diesem Anruf gesagt wurde, ist nicht gespeichert.
}
voice_call_heading = { $camera ->
    [on] { $began ->
        [missing] { $duration } · Kamera an
       *[other] { $began } · { $duration } · Kamera an
    }
   *[other] { $began ->
        [missing] { $duration }
       *[other] { $began } · { $duration }
    }
}
voice_call_start_missing = Der Anfang dieses Anrufs fehlt hier. Bei langen Anrufen wird nur der letzte Teil gespeichert.

run_spending_unchecked = Abgebrochen: Deine Ausgaben konnten nicht geprüft werden.
run_spending_paused = Pausiert: Ein Ausgabenlimit wurde erreicht.
run_account_limit = { $time ->
    [missing] Pausiert: Das Nutzungslimit des Kontos wurde erreicht.
   *[other] Pausiert: Das Nutzungslimit des Kontos wurde erreicht. Nächster Versuch: { $time }.
}
fonso_paused = { $time ->
    [missing] Pausiert
   *[other] Pausiert, nächster Versuch: { $time }
}
run_sending_again_after = Noch keine Antwort. Du kannst ab { $time } noch einmal senden.
run_wait_approval = Wartet auf deine Genehmigung.
run_wait_answer = Wartet auf deine Antwort.
run_wait_person = Wartet auf dich.
run_wait_until = Wartet bis { $time }.
run_wait_unknown = Wartet.
run_wait_summary = Wartet, während der Kontext zusammengefasst wird.
run_wait_context_room = Wartet auf Platz im Kontext.
run_step_limit = Der Fonso hat sein Schrittlimit erreicht, deshalb endet die Antwort hier.
run_context_full = Der Kontext des Fonsos ist voll, deshalb endet die Antwort hier.
run_runner_crash = Das Agentenprogramm des Fonsos wurde während dieser Antwort neu gestartet, deshalb wurde sie nicht fertig.
run_interrupted = Die Antwort wurde unterbrochen, bevor sie fertig war.
run_no_account_yet = Noch keine Antwort: Kein Konto konnte die Nachricht annehmen.
run_concurrency_full = { $time ->
    [missing] Noch keine Antwort: Das Modellkonto dieses Fonsos ist durch andere Antworten ausgelastet.
   *[other] Noch keine Antwort: Das Modellkonto dieses Fonsos ist durch andere Antworten ausgelastet. Nächste Prüfung: { $time }.
}
run_no_vault = Keine Antwort: Der „{ -credential-vault }“ auf dem Computer des Fonsos war nicht erreichbar.
run_no_account = Keine Antwort: Keins der Konten des Fonsos kann diese Nachricht annehmen.
run_out_of_credit = Keine Antwort: Das Konto des Fonsos hat kein Guthaben mehr.
run_attachment_limit = Die Antwort ist abgebrochen: Ein Anhang überschreitet das Limit dieses Modells.
run_tls_untrusted = Keine Antwort: Die Verbindung zum Anbieter des Modells gilt nicht als vertrauenswürdig. Vielleicht prüft ein Firmennetzwerk oder ein Virenschutzprogramm die Verbindung.
run_tls_expired = Keine Antwort: Das Zertifikat der Verbindung zum Anbieter des Modells ist abgelaufen. Prüfe Datum und Uhrzeit auf dem Computer des Fonsos.
run_tls_wrong_host = Keine Antwort: Statt des Anbieters des Modells hat eine andere Stelle geantwortet. Prüfe am Computer des Fonsos das Netzwerk, etwa ob dort eine Seite zum Anmelden erscheint.
run_proxy_unreachable = Keine Antwort: Der Proxy am Computer des Fonsos antwortet nicht. Prüfe das Netzwerk dieses Computers oder seine Proxy-Einstellungen.
run_proxy_refused = Keine Antwort: Der Proxy lässt den Computer des Fonsos nicht zum Anbieter des Modells durch. Wer dieses Netzwerk betreibt, kann es erlauben.
run_proxy_sign_in = Keine Antwort: Der Proxy am Computer des Fonsos verlangt eine Anmeldung. Trage sie in den Proxy-Einstellungen dieses Computers ein.
run_reasoning_deadline = Die Antwort ist abgebrochen: Das Modell hat sein Zeitlimit erreicht.
run_not_checked = Keine Antwort: Ein Teil von { -cortexkit } konnte deine Nachricht nicht prüfen.
run_scope_ended = Die Antwort ist abgebrochen, weil die Verbindung dieses Chats zu { -cortexkit } nicht mehr besteht. Sende eine Nachricht, um weiterzumachen.
run_output_limit = Die Antwort ist abgebrochen: Das Modell hat dreimal hintereinander sein Längenlimit erreicht.
run_tool_loop = Die Antwort ist abgebrochen: Der Fonso hat dieselbe Aktion mehrfach wiederholt und immer dasselbe Ergebnis bekommen.
run_provider_refused = Der Anbieter des Modells hat die Anfrage abgelehnt.
run_temporary_failure = Die Antwort ist wegen eines vorübergehenden Fehlers abgebrochen.
run_provider_auth = Der Anbieter des Modells verlangt, dass du dich noch einmal anmeldest.
run_provider_unavailable = { $time ->
    [missing] Der Anbieter des Modells ist gerade nicht verfügbar.
   *[other] Der Anbieter des Modells ist bis { $time } nicht verfügbar.
}
run_context_overflow = Die Antwort hat nicht in den Kontext des Fonsos gepasst.
run_compaction_failed = Der Fonso konnte in seinem Kontext keinen Platz schaffen, deshalb hat die Antwort gar nicht begonnen.
run_plain_failure = Die Antwort ist wegen eines Fehlers abgebrochen.

wait_key_refused = Der Anbieter hat den Schlüssel abgelehnt. Prüfe ihn unter „Anmeldungen und Schlüssel“.
wait_sign_in = { $account ->
    [missing] Wartet, bis du dich beim Anbieter des Modells anmeldest.
   *[other] Wartet, bis du dich bei „{ $account }“ anmeldest.
}
wait_account = { $time ->
    [missing] Wartet auf das Konto des Fonsos.
   *[other] Wartet auf das Konto des Fonsos. Nächster Versuch: { $time }.
}
wait_concurrency = { $time ->
    [missing] Wartet, weil das Konto des Fonsos durch andere Antworten ausgelastet ist.
   *[other] Wartet, weil das Konto des Fonsos durch andere Antworten ausgelastet ist. Nächster Versuch: { $time }.
}
wait_retry = { $time ->
    [missing] Wartet auf den nächsten Versuch.
   *[other] Wartet auf den nächsten Versuch: { $time }.
}
wait_restart = Wartet, bis das Agentenprogramm des Fonsos neu gestartet ist.
wait_account_search = Wartet auf eins der Konten des Fonsos…
wait_network = Der Computer des Fonsos hat gerade kein Internet. Das geht von selbst weiter.
wait_vault = Der „{ -credential-vault }“ auf dem Computer des Fonsos ist gerade nicht erreichbar. Das geht von selbst weiter.
wait_compaction = Im Kontext des Fonsos wird Platz geschaffen…
wait_context_room = Wartet auf Platz im Kontext des Fonsos…
wait_automatic = { $time ->
    [missing] Der Fonso wartet. Das geht von selbst weiter.
   *[other] Der Fonso wartet. Das geht von selbst weiter. Zeitpunkt: { $time }.
}
run_sending_again = Vielleicht klappt es, wenn du noch einmal sendest.
run_gives_up = Ab { $time } wird es nicht weiter versucht.

computer_this_start = Dieser Computer
computer_other_start = Der andere Computer
computer_this_within = diesem Computer
computer_other_within = dem anderen Computer
model_list_withdrawn = { -cortexkit } vertraut seiner Liste der KI-Modelle nicht mehr.
model_list_waiting = { $computer } kann die Liste der KI-Modelle gerade nicht prüfen.
model_list_not_sent = { $computer } konnte die Liste der KI-Modelle nicht prüfen.
model_list_changed_before_send = Die Liste der KI-Modelle hat sich geändert, deshalb wurde diese Nachricht nicht gesendet.
model_list_run_stopped = Die Antwort ist abgebrochen: { -cortexkit } vertraut seiner Liste der KI-Modelle nicht mehr.
model_list_run_unchecked = Die Antwort ist abgebrochen. { $computer } konnte die Liste der KI-Modelle nicht prüfen.
model_list_run_replaced = Die Antwort ist abgebrochen, weil sich die Liste der KI-Modelle geändert hat. Sende eine Nachricht, um weiterzumachen.
choose_model = Modell wählen…

model_gone_sign_in_fonso = { $model_gone_form ->
    [part] für das Modell dieses Fonsos gibt es keinen Schlüssel und keine Anmeldung mehr
    [no_answer] Keine Antwort: Für das Modell dieses Fonsos gibt es keinen Schlüssel und keine Anmeldung mehr.
   *[sentence] Für das Modell dieses Fonsos gibt es keinen Schlüssel und keine Anmeldung mehr.
}
model_gone_unknown_fonso = { $model_gone_form ->
    [part] das Modell dieses Fonsos ist nicht mehr verfügbar
    [no_answer] Keine Antwort: Das Modell dieses Fonsos ist nicht mehr verfügbar.
   *[sentence] Das Modell dieses Fonsos ist nicht mehr verfügbar.
}
model_gone_sign_in_session = { $model_gone_form ->
    [part] für das Modell dieses Schnellchats gibt es keinen Schlüssel und keine Anmeldung mehr
    [no_answer] Keine Antwort: Für das Modell dieses Schnellchats gibt es keinen Schlüssel und keine Anmeldung mehr.
   *[sentence] Für das Modell dieses Schnellchats gibt es keinen Schlüssel und keine Anmeldung mehr.
}
model_gone_unknown_session = { $model_gone_form ->
    [part] das Modell dieses Schnellchats ist nicht mehr verfügbar
    [no_answer] Keine Antwort: Das Modell dieses Schnellchats ist nicht mehr verfügbar.
   *[sentence] Das Modell dieses Schnellchats ist nicht mehr verfügbar.
}
model_gone_sign_in_provider = { $model_gone_form ->
    [part] { $computer ->
        [missing] für { $provider } gibt es keinen Schlüssel und keine Anmeldung mehr
       *[other] für { $provider } gibt es auf { $computer } keinen Schlüssel und keine Anmeldung mehr
    }
    [no_answer] { $computer ->
        [missing] Keine Antwort: Für { $provider } gibt es keinen Schlüssel und keine Anmeldung mehr.
       *[other] Keine Antwort: Für { $provider } gibt es auf { $computer } keinen Schlüssel und keine Anmeldung mehr.
    }
   *[sentence] { $computer ->
        [missing] Für { $provider } gibt es keinen Schlüssel und keine Anmeldung mehr.
       *[other] Für { $provider } gibt es auf { $computer } keinen Schlüssel und keine Anmeldung mehr.
    }
}
model_gone_unknown_model = { $model_gone_form ->
    [part] { $computer ->
        [missing] { $model } ist nicht mehr verfügbar
       *[other] { $model } ist auf { $computer } nicht mehr verfügbar
    }
    [no_answer] { $computer ->
        [missing] Keine Antwort: { $model } ist nicht mehr verfügbar.
       *[other] Keine Antwort: { $model } ist auf { $computer } nicht mehr verfügbar.
    }
   *[sentence] { $computer ->
        [missing] { $model } ist nicht mehr verfügbar.
       *[other] { $model } ist auf { $computer } nicht mehr verfügbar.
    }
}

spend_agent_daily_reached = Pausiert: Der Fonso hat sein tägliches Ausgabenlimit von { $limit } erreicht.
spend_agent_daily_short = Pausiert: Der nächste Schritt des Fonsos könnte mehr kosten, als von seinem täglichen Ausgabenlimit von { $limit } übrig ist.
spend_agent_monthly_reached = Pausiert: Der Fonso hat sein monatliches Ausgabenlimit von { $limit } erreicht.
spend_agent_monthly_short = Pausiert: Der nächste Schritt des Fonsos könnte mehr kosten, als von seinem monatlichen Ausgabenlimit von { $limit } übrig ist.
spend_project_daily_reached = Pausiert: Das Projekt hat sein tägliches Ausgabenlimit von { $limit } erreicht.
spend_project_daily_short = Pausiert: Der nächste Schritt könnte mehr kosten, als vom täglichen Ausgabenlimit von { $limit } für das Projekt übrig ist.
spend_project_monthly_reached = Pausiert: Das Projekt hat sein monatliches Ausgabenlimit von { $limit } erreicht.
spend_project_monthly_short = Pausiert: Der nächste Schritt könnte mehr kosten, als vom monatlichen Ausgabenlimit von { $limit } für das Projekt übrig ist.
spend_sign_in_daily_reached = Pausiert: Die Anmeldung des Fonsos hat ihr tägliches Ausgabenlimit von { $limit } erreicht.
spend_sign_in_daily_short = Pausiert: Der nächste Schritt könnte mehr kosten, als vom täglichen Ausgabenlimit von { $limit } für die Anmeldung des Fonsos übrig ist.
spend_sign_in_monthly_reached = Pausiert: Die Anmeldung des Fonsos hat ihr monatliches Ausgabenlimit von { $limit } erreicht.
spend_sign_in_monthly_short = Pausiert: Der nächste Schritt könnte mehr kosten, als vom monatlichen Ausgabenlimit von { $limit } für die Anmeldung des Fonsos übrig ist.
spend_named_sign_in_daily_reached = Pausiert: Die Anmeldung „{ $name }“ hat ihr tägliches Ausgabenlimit von { $limit } erreicht.
spend_named_sign_in_daily_short = Pausiert: Der nächste Schritt könnte mehr kosten, als vom täglichen Ausgabenlimit von { $limit } für die Anmeldung „{ $name }“ übrig ist.
spend_named_sign_in_monthly_reached = Pausiert: Die Anmeldung „{ $name }“ hat ihr monatliches Ausgabenlimit von { $limit } erreicht.
spend_named_sign_in_monthly_short = Pausiert: Der nächste Schritt könnte mehr kosten, als vom monatlichen Ausgabenlimit von { $limit } für die Anmeldung „{ $name }“ übrig ist.
spend_overall_daily_reached = Pausiert: Dein tägliches Ausgabenlimit von { $limit } ist erreicht.
spend_overall_daily_short = Pausiert: Der nächste Schritt könnte mehr kosten, als von deinem täglichen Ausgabenlimit von { $limit } übrig ist.
spend_overall_monthly_reached = Pausiert: Dein monatliches Ausgabenlimit von { $limit } ist erreicht.
spend_overall_monthly_short = Pausiert: Der nächste Schritt könnte mehr kosten, als von deinem monatlichen Ausgabenlimit von { $limit } übrig ist.
spend_counted_today = { $held ->
    [no] Heute { $total } angerechnet.
    [unreported] Heute { $total } ausgegeben oder reserviert.
   *[tiny] Heute { $total } angerechnet, davon weniger als 0,01 $ reserviert.
}
spend_counted_month = { $held ->
    [no] Diesen Monat { $total } angerechnet.
    [unreported] Diesen Monat { $total } ausgegeben oder reserviert.
   *[tiny] Diesen Monat { $total } angerechnet, davon weniger als 0,01 $ reserviert.
}
spend_counted_today_reserved = Heute { $total } angerechnet, davon { $reserved } reserviert.
spend_counted_month_reserved = Diesen Monat { $total } angerechnet, davon { $reserved } reserviert.
spend_reset_today = Das Limit wurde um { $clock } zurückgesetzt.
spend_reset_past = Das Limit wurde am { $reset_day } um { $clock } zurückgesetzt.
spend_reset_soon = Das Limit wird in weniger als einer Minute zurückgesetzt.
spend_reset_minutes = Das Limit wird in { NUMBER($minutes) } min zurückgesetzt.
spend_reset_hours = { $minutes ->
    [0] Das Limit wird in { NUMBER($hours) } h zurückgesetzt, um { $clock }.
   *[other] Das Limit wird in { NUMBER($hours) } h { NUMBER($minutes) } min zurückgesetzt, um { $clock }.
}
spend_reset_days = { $days ->
    [one] Das Limit wird in { $days } Tag zurückgesetzt, am { $reset_day } um { $clock }.
   *[other] Das Limit wird in { $days } Tagen zurückgesetzt, am { $reset_day } um { $clock }.
}
spend_resume_room = Weiter geht es, wenn unter dem Limit wieder Spielraum ist.
spend_resume_card = Weiter geht es, wenn du die Anfrage auf der Karte genehmigst oder unter dem Limit wieder Spielraum ist.
spend_pause_offline = { $card ->
    [shown] Pausiert: { -cortexkit } kann nicht sehen, was deine anderen Computer ausgegeben haben. Du hast festgelegt, dass bezahlte Arbeit dann pausiert. Das geht von selbst weiter, sobald die Computer wieder verbunden sind oder wenn du die Anfrage auf der Karte genehmigst.
   *[other] Pausiert: { -cortexkit } kann nicht sehen, was deine anderen Computer ausgegeben haben. Du hast festgelegt, dass bezahlte Arbeit dann pausiert. Das geht von selbst weiter, sobald die Computer wieder verbunden sind.
}
spend_pause_unknown = { $card ->
    [shown] Pausiert: Ein Ausgabenlimit hält diese Arbeit vorerst an. Das geht von selbst weiter. Du kannst die Arbeit auch fortsetzen, indem du die Anfrage auf der Karte genehmigst.
   *[other] Pausiert: Ein Ausgabenlimit hält diese Arbeit vorerst an. Das geht von selbst weiter.
}
spend_worker = Pausiert: Ausgabenlimit
spend_voice_limit = Nicht in Text umgewandelt: Ein Ausgabenlimit wurde erreicht.
spend_voice_card = Nicht in Text umgewandelt: Ein Ausgabenlimit wurde erreicht. Genehmige die Anfrage auf der Karte und versuch es dann noch einmal.
spend_voice_offline = Nicht in Text umgewandelt: Was deine anderen Computer ausgegeben haben, kann gerade nicht geprüft werden.
spend_voice_unknown = Nicht in Text umgewandelt: Wegen eines Ausgabenlimits ist die Umwandlung gerade nicht möglich.
spend_voice_declined = Nicht in Text umgewandelt: Du hast der Ausgabe dafür nicht zugestimmt.
spend_voice_key = Nicht in Text umgewandelt: Der Schlüssel, über den das bezahlt würde, hat sein Ausgabenlimit erreicht.
spend_dictation_limit = Diktat abgebrochen: Ein Ausgabenlimit wurde erreicht.
spend_dictation_offline = Diktat abgebrochen: Was deine anderen Computer ausgegeben haben, kann gerade nicht geprüft werden.
spend_dictation_unknown = Diktat abgebrochen: Wegen eines Ausgabenlimits ist weiteres Diktieren gerade nicht möglich.
spend_dictation_declined = Diktat abgebrochen: Du hast der Ausgabe dafür nicht zugestimmt.
spend_send_changed = Die Prüfung der Kosten galt für einen anderen Schlüssel oder Betrag. Sende die Nachricht noch einmal, um die aktuellen Kosten zu prüfen.
spend_send_declined = Du hast der Ausgabe für diese Nachricht nicht zugestimmt. Deshalb wurde sie nicht gesendet.
spend_send_limit = Nicht gesendet: Ein Ausgabenlimit wurde erreicht.
spend_send_offline = Nicht gesendet: Was deine anderen Computer ausgegeben haben, kann gerade nicht geprüft werden.
spend_run_changed = Keine Antwort: Die Prüfung der Kosten galt für einen anderen Schlüssel oder Betrag. Sende eine neue Nachricht, um die aktuellen Kosten zu prüfen.
spend_run_declined = Du hast der Ausgabe für den nächsten Schritt nicht zugestimmt. Deshalb hört die Antwort hier auf.
spend_run_limit = Die Antwort wurde gestoppt: Ein Ausgabenlimit wurde erreicht.
spend_run_offline = Die Antwort wurde gestoppt: Was deine anderen Computer ausgegeben haben, kann gerade nicht geprüft werden.

account_limit = { $window ->
    [five_hour] Keine Antwort: Das Konto des Fonsos hat sein 5-Stunden-Limit erreicht.
    [seven_day] Keine Antwort: Das Konto des Fonsos hat sein Wochenlimit erreicht.
    [monthly] Keine Antwort: Das Konto des Fonsos hat sein Monatslimit erreicht.
    [credit] Keine Antwort: Das Konto des Fonsos hat sein Guthaben aufgebraucht.
   *[other] Keine Antwort: Das Konto des Fonsos hat sein Nutzungslimit erreicht.
}
pool_reset_today = Die nächste Rücksetzung eines Kontolimits war um { $clock }.
pool_reset_past = Die nächste Rücksetzung eines Kontolimits war am { $reset_day } um { $clock }.
pool_reset_soon = Nächste Rücksetzung eines Kontolimits in weniger als einer Minute.
pool_reset_minutes = Nächste Rücksetzung eines Kontolimits in { NUMBER($minutes) } min.
pool_reset_hours = { $minutes ->
    [0] Nächste Rücksetzung eines Kontolimits in { NUMBER($hours) } h, um { $clock }.
   *[other] Nächste Rücksetzung eines Kontolimits in { NUMBER($hours) } h { NUMBER($minutes) } min, um { $clock }.
}
pool_reset_days = { $days ->
    [one] Nächste Rücksetzung eines Kontolimits in { $days } Tag, am { $reset_day } um { $clock }.
   *[other] Nächste Rücksetzung eines Kontolimits in { $days } Tagen, am { $reset_day } um { $clock }.
}

account_reset_today = Das Limit wurde um { $clock } zurückgesetzt.
account_reset_past = Das Limit wurde am { $reset_day } um { $clock } zurückgesetzt.
account_reset_soon = Das Limit wird in weniger als einer Minute zurückgesetzt.
account_reset_minutes = Das Limit wird in { NUMBER($minutes) } min zurückgesetzt.
account_reset_hours = { $minutes ->
    [0] Das Limit wird in { NUMBER($hours) } h zurückgesetzt, um { $clock }.
   *[other] Das Limit wird in { NUMBER($hours) } h { NUMBER($minutes) } min zurückgesetzt, um { $clock }.
}
account_reset_days = { $days ->
    [one] Das Limit wird in { $days } Tag zurückgesetzt, am { $reset_day } um { $clock }.
   *[other] Das Limit wird in { $days } Tagen zurückgesetzt, am { $reset_day } um { $clock }.
}
retry_now = Neuer Versuch läuft…
retry_after = { $attempt ->
    [missing] Neuer Versuch in { $span }.
   *[other] Neuer Versuch in { $span }. Das ist Versuch { NUMBER($attempt) }.
}
spend_check_unsent = Deine Ausgaben konnten nicht geprüft werden, deshalb wurde die Nachricht nicht gesendet.
spend_check_wait = { $time ->
    [missing] Wartet: Deine Ausgaben können gerade nicht geprüft werden.
   *[other] Wartet: Deine Ausgaben können gerade nicht geprüft werden. Ab { $time } wird es nicht weiter versucht.
}
spending_unsettled_wait = Wartet: Frühere Ausgaben werden noch zusammengerechnet.
spend_check_attention = Vielleicht stimmt mit „{ -spending-tracker }“ etwas nicht. Wenn dieser Teil ausgeschaltet ist, geht die Arbeit ohne Ausgabenlimits weiter.

send_folder_gone = { $path ->
    [missing] Den Ordner dieses Chats gibt es nicht mehr. Stell ihn wieder her und sende dann noch einmal.
   *[other] Dieser Chat arbeitet im Ordner { $path }, und den gibt es nicht mehr. Stell ihn wieder her und sende dann noch einmal.
}
send_waits_for_wake = Die Nachricht wartet, bis { $agent } aufwacht.
send_waits_for_runner = Das Agentenprogramm startet neu. Deine Nachricht wird bearbeitet, sobald es bereit ist.
send_waits_for_vault = Der „{ -credential-vault }“ auf dem Computer des Fonsos ist gerade nicht erreichbar. Deine Nachricht wird bearbeitet, sobald er wieder da ist.
send_hold_line = { $until ->
    [vault] Wartet auf den „{ -credential-vault }“
    [restore] Wartet, bis dieser Chat wieder da ist
   *[other] Wartet auf die Antwort davor
}
send_hold_vault = { $computer ->
     [here] Er ist auf dem Computer des Fonsos gesperrt oder startet noch. Deine Nachricht wird automatisch gesendet, sobald der Tresor bereit ist.
     [unnamed] Der „{ -credential-vault }“ auf dem Computer ist gesperrt oder startet noch. Deine Nachricht wird gesendet, sobald der Tresor bereit ist.
    *[other] Der „{ -credential-vault }“ auf { $computer } ist gesperrt oder startet noch. Deine Nachricht wird gesendet, sobald der Tresor bereit ist.
}
send_hold_auth = { $hold_form ->
    [part] die letzte Antwort dieses Fonsos ist pausiert, bis die Anmeldung oder der Schlüssel dafür wieder funktioniert
   *[sentence] { $fonso ->
             [missing] Die letzte Antwort dieses Fonsos ist pausiert, bis die Anmeldung oder der Schlüssel dafür wieder funktioniert.
            *[other] Die letzte Antwort von { $fonso } ist pausiert, bis die Anmeldung oder der Schlüssel dafür wieder funktioniert.
        }
}
send_hold_account = { $hold_form ->
    [part] die letzte Antwort dieses Fonsos ist pausiert, bis ein Modellkonto wieder Spielraum hat
   *[sentence] { $fonso ->
             [missing] Die letzte Antwort dieses Fonsos ist pausiert, bis ein Modellkonto wieder Spielraum hat.
            *[other] Die letzte Antwort von { $fonso } ist pausiert, bis ein Modellkonto wieder Spielraum hat.
        }
}
send_hold_spending = { $hold_form ->
    [part] die letzte Antwort dieses Fonsos ist wegen eines Ausgabenlimits pausiert
   *[sentence] { $fonso ->
             [missing] Die letzte Antwort dieses Fonsos ist wegen eines Ausgabenlimits pausiert.
            *[other] Die letzte Antwort von { $fonso } ist wegen eines Ausgabenlimits pausiert.
        }
}
send_hold_spend_check = { $hold_form ->
    [part] die letzte Antwort dieses Fonsos wartet, bis deine Ausgaben geprüft werden können
   *[sentence] Die letzte Antwort dieses Fonsos wartet, bis deine Ausgaben geprüft werden können.
}
send_hold_spending_unsettled = { $hold_form ->
    [part] die letzte Antwort dieses Fonsos wartet, bis frühere Ausgaben zusammengerechnet sind
   *[sentence] Die letzte Antwort dieses Fonsos wartet, bis frühere Ausgaben zusammengerechnet sind.
}
send_hold_tool = { $hold_form ->
    [part] die letzte Antwort dieses Fonsos wartet auf eine Genehmigung
   *[sentence] { $fonso ->
             [missing] Die letzte Antwort dieses Fonsos wartet auf eine Genehmigung.
            *[other] Die letzte Antwort von { $fonso } wartet auf eine Genehmigung.
        }
}
send_hold_restart = { $hold_form ->
    [part] die letzte Antwort dieses Fonsos geht nach einem Neustart weiter
   *[sentence] { $fonso ->
             [missing] Die letzte Antwort dieses Fonsos geht nach einem Neustart weiter.
            *[other] Die letzte Antwort von { $fonso } geht nach einem Neustart weiter.
        }
}
send_hold_unknown = { $hold_form ->
    [part] die letzte Antwort dieses Fonsos ist pausiert
   *[sentence] { $fonso ->
             [missing] Die letzte Antwort dieses Fonsos ist pausiert.
            *[other] Die letzte Antwort von { $fonso } ist pausiert.
        }
}

read_refused_permission = { $item ->
    [missing] Dieser Computer hat dieser App nicht erlaubt, diesen Chat zu lesen.
   *[other] Dieser Computer hat dieser App nicht erlaubt, das zu lesen: { $item }.
}
read_refused_unsupported = { $item ->
    [missing] „{ $service }“ auf diesem Computer kann diesen Chat noch nicht liefern.
   *[other] „{ $service }“ auf diesem Computer kann das noch nicht liefern: { $item }.
}
read_refused_gone = { $item ->
    [missing] In „{ $service }“ gibt es diesen Chat nicht mehr.
   *[other] In „{ $service }“ gibt es das nicht mehr: { $item }.
}
read_refused_busy = „{ $service }“ ist gerade beschäftigt. Die App versucht es noch einmal.
read_refused_other = { $item ->
    [missing] „{ $service }“ konnte diesen Chat nicht liefern.
   *[other] „{ $service }“ konnte das nicht liefern: { $item }.
}

ask_recipient_asked = { $recipient ->
    [missing] Hat einen anderen Fonso gefragt
   *[other] Hat { $recipient } gefragt
}
ask_recipient_waits = { $recipient ->
    [missing] Wartet auf die Antwort
   *[other] Wartet auf die Antwort von { $recipient }
}
ask_recipient_answered = { $recipient ->
    [missing] { $option ->
        [missing] Hat geantwortet
       *[other] Hat geantwortet · { $option }
    }
   *[other] { $option ->
        [missing] { $recipient } hat geantwortet
       *[other] { $recipient } hat geantwortet · { $option }
    }
}
ask_person_answered = { $option ->
    [missing] Du hast geantwortet
   *[other] Du hast geantwortet · { $option }
}
ask_not_yours = { $recipient ->
    [missing] { $asker } hat einen anderen Fonso gefragt, nicht dich. Der andere Fonso soll antworten.
   *[other] { $asker } hat { $recipient } gefragt, nicht dich. { $recipient } soll antworten.
}
ask_checking = Wird geprüft…
ask_not_filed = Diese Frage wurde nicht erfasst.
ask_open = Wartet auf deine Antwort
ask_pruned = Geschlossen
ask_dismissed = Ohne Antwort geschlossen
ask_cancelled = Abgebrochen
ask_form_default = Keine Antwort · mit den empfohlenen Antworten weitergemacht
ask_question_default = { $option ->
    [missing] Keine Antwort · weitergemacht
   *[other] Keine Antwort · mit der Standardantwort weitergemacht: { $option }
}

context_unreadable = eine Antwort von „{ -context-and-memory-manager }“, die diese App nicht lesen kann: { $error }
step_no_reply_saved = Keine Antwort gespeichert
step_no_reply_saved_detail = Das Programm, in dem der Fonso läuft, hat für diesen Schritt keine Antwort gespeichert. Deshalb hat das Agentenprogramm diesen leeren Eintrag geschrieben.
step_written_by_runner = Vom Agentenprogramm geschrieben
step_written_by_runner_detail = Das Agentenprogramm hat diesen leeren Eintrag geschrieben. Grund: { $code }.
step_failed_no_reply = Fehlgeschlagen, keine Antwort
step_error_retry = Fehlgeschlagen: Der Anbieter des Modells konnte gerade nicht antworten ({ NUMBER($status) }). Vielleicht klappt es, wenn du noch einmal sendest.
step_error_refused = { $status ->
    [missing] Fehlgeschlagen: Der Anbieter des Modells hat diese Anfrage abgelehnt.
   *[other] Fehlgeschlagen: Der Anbieter des Modells hat diese Anfrage abgelehnt ({ NUMBER($status) }).
}
step_error_auth = Fehlgeschlagen: Beim Anbieter des Modells ist eine erneute Anmeldung nötig.
step_error_stopped = Fehlgeschlagen: Die Antwort wurde gestoppt, bevor sie fertig war.
step_error_length = Fehlgeschlagen: Die Antwort ist am Längenlimit des Modells abgebrochen.
step_error_unknown = Fehlgeschlagen. Der Grund ist nicht bekannt.
full_call_unreadable = Der ganze Werkzeugaufruf konnte nicht gelesen werden.
full_call_missing = Das Agentenprogramm hat den ganzen Werkzeugaufruf nicht geliefert.
full_message_missing = Das Agentenprogramm hat diese Nachricht nicht geliefert.
decimal_with_point = Schreib die Zahl mit einem Punkt: { $number }

file_text = Textdatei
file_markdown = Markdown-Datei
file_pdf = PDF
file_image = Bild
file_unknown = Datei
spoken_on = { $action }: { $target }
spoken_about = { $action }: { $target }
open_conversation = { $peer ->
    [missing] Gespräch öffnen
   *[other] Gespräch mit { $peer } öffnen
}
open_room = { $room ->
    [missing] Raum bei Nachricht { NUMBER($sequence) } öffnen
   *[other] #{ $room } bei Nachricht { NUMBER($sequence) } öffnen
}
open_worker = Fenster des Hilfsagenten öffnen
open_command_report = Bericht zum Befehl lesen
open_ask = Frage öffnen
open_approval = Genehmigung öffnen
open_notice = Hinweis lesen

model_fallback_label = Antwort von { $answering } statt von { $requested }
model_fallback_unspecified = Antwort von { $answering } statt von { $requested }.
model_fallback_this = { $cyber ->
    [reported] { $answering } hat geantwortet, nachdem { $requested } diese Anfrage aus Gründen der Cybersicherheit abgelehnt hatte.
   *[other] { $answering } hat geantwortet, nachdem { $requested } diese Anfrage abgelehnt hatte.
}
model_fallback_earlier = { $cyber ->
    [reported] { $answering } hat geantwortet, nachdem { $requested } eine frühere Anfrage aus Gründen der Cybersicherheit abgelehnt hatte.
   *[other] { $answering } hat geantwortet, nachdem { $requested } eine frühere Anfrage abgelehnt hatte.
}
