account_not_confirmed = Das Konto, das dafür nötig ist, konnte nicht rechtzeitig bestätigt werden.
    .help = Versuch es noch einmal.
app_request_unusable = Die App wollte etwas, das diese Version von „{ -voice-and-media }“ nicht kann.
    .help = Aktualisiere { -cortexkit } und die App.
bus_unreachable = „{ -voice-and-media }“ kann den „{ -message-bus }“ nicht erreichen.
    .help = Alles funktioniert weiter, nur Ausgaben erscheinen vielleicht später.
call_dropped = { $company ->
        [missing] Die Verbindung ist während des Anrufs abgebrochen.
       *[other] Die Verbindung zu { $company } ist während des Anrufs abgebrochen.
    }
    .help = Ruf noch einmal an.
call_model_needs_app_update = Diese Version der App kann das gewählte Modell für Anrufe nicht verwenden.
    .help = Aktualisiere die App oder wähle ein anderes Modell für Anrufe.
call_model_needs_update = Anrufe sind ausgeschaltet, weil diese Version von { -cortexkit } das gewählte Modell für Anrufe nicht verwenden kann.
    .help = Aktualisiere { -cortexkit } oder wähle das Standardmodell für Anrufe.
call_model_not_ready = Das gewählte Modell für Anrufe ist noch nicht bereit.
    .help = Das dauert meist weniger als eine Minute.
call_over = Dieser Anruf ist schon beendet.
calls_full = Es laufen zu viele Anrufe und Diktate gleichzeitig.
    .help = Beende eines davon und versuch es noch einmal.
certificate_untrusted = { $company ->
        [missing] Zu diesem Anbieter gibt es keine sichere Verbindung, weil sein Zertifikat nicht als vertrauenswürdig erkannt wird.
       *[other] Zu { $company } gibt es keine sichere Verbindung, weil das Zertifikat nicht als vertrauenswürdig erkannt wird.
    }
    .help = Prüfe Datum und Uhrzeit des Computers. Falls dein Netzwerk oder ein Virenschutzprogramm den Inhalt von Verbindungen prüft, muss dessen Zertifikat auf dem Computer als vertrauenswürdig hinterlegt sein.
engine_switched_off = { $model ->
        [missing] Ein Modell ist für höchstens einen Tag ausgeschaltet, weil seine Antworten nicht gelesen werden konnten.
       *[other] { $model } ist für höchstens einen Tag ausgeschaltet, weil die Antworten nicht gelesen werden konnten.
    }
    .help = Wähle so lange ein anderes Modell.
file_kind_unusable = Dieses Modell kann diese Art von Datei nicht verwenden.
    .help = Wähle ein anderes Modell oder speichere die Datei in einem anderen Format.
fonso_cannot_take_calls = { $fonso ->
        [missing] Dieser Fonso kann noch keine Anrufe annehmen.
       *[other] { $fonso } kann noch keine Anrufe annehmen.
    }
fonso_has_no_chat = { $fonso ->
        [missing] { $computer ->
            [here] Dieser Fonso hat hier keinen Chat, in dem ein Anruf möglich wäre.
            [unnamed] Dieser Fonso hat auf dem Computer keinen Chat, in dem ein Anruf möglich wäre.
           *[other] Dieser Fonso hat auf { $computer } keinen Chat, in dem ein Anruf möglich wäre.
        }
       *[other] { $computer ->
            [here] { $fonso } hat hier keinen Chat, in dem ein Anruf möglich wäre.
            [unnamed] { $fonso } hat auf dem Computer keinen Chat, in dem ein Anruf möglich wäre.
           *[other] { $fonso } hat auf { $computer } keinen Chat, in dem ein Anruf möglich wäre.
        }
    }
fonso_not_ready_for_call = { $fonso ->
        [missing] Dieser Fonso kann gerade keine Anrufe annehmen.
       *[other] { $fonso } kann gerade keine Anrufe annehmen.
    }
    .help = Versuch es gleich noch einmal.
internal_fault = Das hat wegen eines Fehlers in „{ -voice-and-media }“ nicht geklappt.
    .help = Falls es noch einmal passiert, lass { -cortexkit } sich selbst prüfen.
key_not_for_this = { $provider ->
        [missing] Der gespeicherte Schlüssel kann dafür nicht verwendet werden.
       *[other] Der für { $provider } gespeicherte Schlüssel kann dafür nicht verwendet werden.
    }
    .help = Speichere einen neuen Schlüssel oder wähle ein Modell eines anderen Anbieters.
key_refused = { $company ->
        [missing] Der Anbieter akzeptiert den gespeicherten Schlüssel nicht.
       *[other] { $company } akzeptiert den gespeicherten Schlüssel nicht.
    }
    .help = Speichere einen neuen Schlüssel.
key_spending_limit_reached = Das Ausgabenlimit für diesen Schlüssel ist erreicht.
    .help = { $resets_at ->
        [missing] Erhöhe das Limit, warte auf den nächsten Zeitraum oder wähle ein Modell eines anderen Anbieters.
       *[other] Erhöhe das Limit, wähle ein Modell eines anderen Anbieters oder warte bis { $resets_at }. Dann beginnt der nächste Zeitraum.
    }
keys_unreadable = Die gespeicherten Schlüssel können im Moment nicht gelesen werden.
    .help = Falls der Tresor gesperrt ist, entsperre ihn.
language_unknown_to_model = Dieses Modell kann die Sprache nicht.
    .help = Wähle ein anderes Modell.
local_engine_busy = „{ -local-ai-engine }“ ist im Moment zu beschäftigt dafür.
    .help = Versuch es in ein paar Minuten noch einmal.
local_engine_unavailable = „{ -local-ai-engine }“ kann das im Moment nicht in Text umwandeln.
    .help = Sieh nach, ob „{ -local-ai-engine }“ läuft, oder verwende für Sprachnachrichten einen Online-Dienst.
model_list_unchecked = Im Moment lässt sich nicht prüfen, ob die Liste der Modelle noch gültig ist, deshalb wird sie nicht verwendet.
    .help = Versuch es in ein paar Minuten noch einmal.
model_list_withdrawn = Die Liste der Modelle wurde zu deinem Schutz zurückgezogen und wird nicht mehr verwendet.
    .help = Aktualisiere „{ -model-catalog }“.
no_model_available = Im Moment kann kein Modell das übernehmen.
    .help = Versuch es später noch einmal oder wähle ein anderes Modell.
no_words_found = In der Aufnahme ist nichts Gesprochenes zu finden.
    .help = Sprich näher am Mikrofon und versuch es noch einmal.
not_allowed_here = Diese App darf das nicht.
out_of_time = Das hat länger gedauert als erlaubt.
part_unavailable = Ein anderer Teil von { -cortexkit } antwortet im Moment nicht.
    .help = Versuch es gleich noch einmal.
provider_answer_unusable = { $company ->
        [missing] Der Anbieter hat kein brauchbares Ergebnis geschickt.
       *[other] { $company } hat kein brauchbares Ergebnis geschickt.
    }
    .help = Vielleicht hat das etwas gekostet. Du kannst ein anderes Modell wählen.
provider_credit_used_up = { $company ->
        [missing] Das Konto beim Anbieter hat kein Guthaben mehr, oder eine Zahlung ist fehlgeschlagen.
       *[other] Das Konto bei { $company } hat kein Guthaben mehr, oder eine Zahlung ist fehlgeschlagen.
    }
    .help = Lade dort Guthaben auf oder wähle ein Modell eines anderen Anbieters.
provider_limit_reached = { $company ->
        [missing] Der Anbieter nimmt von diesem Konto vorerst keine Anfragen mehr an.
       *[other] { $company } nimmt von diesem Konto vorerst keine Anfragen mehr an.
    }
    .help = Versuch es in ein paar Minuten noch einmal.
provider_refused = { $company ->
        [missing] Der Anbieter hat das abgelehnt.
       *[other] { $company } hat das abgelehnt.
    }
    .help = Ändere deine Anfrage oder wähle ein anderes Modell.
provider_too_slow = { $company ->
        [missing] Der Anbieter hat zu lange gebraucht, deshalb wurde das gestoppt.
       *[other] { $company } hat zu lange gebraucht, deshalb wurde das gestoppt.
    }
    .help = Vielleicht hat das etwas gekostet.
provider_unavailable = { $company ->
        [missing] Der Anbieter ist nicht erreichbar oder hat im Moment ein Problem.
       *[other] { $company } ist nicht erreichbar oder hat im Moment ein Problem.
    }
    .help = Versuch es in ein paar Minuten noch einmal oder wähle ein Modell eines anderen Anbieters.
proxy_refused = { $company ->
        [missing] Der Proxy deines Netzwerks lässt diese Verbindung nicht durch.
       *[other] Der Proxy deines Netzwerks lässt keine Verbindungen zu { $company } durch.
    }
    .help = Bitte die Person, die dein Netzwerk verwaltet, das zu erlauben.
proxy_sign_in = { $company ->
        [missing] Der Proxy deines Netzwerks verlangt eine Anmeldung, deshalb gibt es keine Verbindung.
       *[other] Der Proxy deines Netzwerks verlangt eine Anmeldung, deshalb ist { $company } nicht erreichbar.
    }
    .help = Bitte die Person, die dein Netzwerk verwaltet, { -cortexkit } ohne Anmeldung durchzulassen.
proxy_unreachable = { $company ->
        [missing] Der Proxy deines Netzwerks antwortet nicht, deshalb gibt es keine Verbindung.
       *[other] Der Proxy deines Netzwerks antwortet nicht, deshalb ist { $company } nicht erreichbar.
    }
    .help = Prüfe seine Adresse in den Netzwerkeinstellungen des Computers oder frag die Person, die dein Netzwerk verwaltet.
restarted = „{ -voice-and-media }“ wurde beendet oder neu gestartet, bevor das fertig war.
result_gone = Dieses Ergebnis wird nicht mehr aufbewahrt.
    .help = Ergebnisse werden einen Tag lang aufbewahrt.
routing_unavailable = „{ -ai-model-routing }“ antwortet nicht, deshalb konnte kein Modell gewählt werden.
    .help = Versuch es gleich noch einmal.
speech_model_missing = { $model ->
        [missing] Das Modell, das Sprachnachrichten in Text umwandelt, ist nicht mehr installiert.
       *[other] { $model }, das Modell, das Sprachnachrichten in Text umwandelt, ist nicht mehr installiert.
    }
    .help = Lade es noch einmal herunter oder wähle ein anderes.
spending_approval_open = Das geht über eines deiner Ausgabenlimits hinaus und wartet auf deine Genehmigung.
    .help = Beantworte zuerst die Frage und stell die ursprüngliche Anfrage dann noch einmal.
spending_limit_reached = Eines deiner Ausgabenlimits ist erreicht.
    .help = { $resets_at ->
        [missing] Erhöhe das Limit oder warte auf den nächsten Zeitraum.
       *[other] Erhöhe das Limit oder warte bis { $resets_at }. Dann beginnt der nächste Zeitraum.
    }
spending_not_checked = Deine Ausgabenlimits konnten nicht geprüft werden.
    .help = Versuch es gleich noch einmal.
spending_refused = „{ -spending-tracker }“ hat das nicht erlaubt.
    .help = Prüfe deine Ausgabenlimits.
spending_total_unknown = Im Moment ist nicht bekannt, wie viel deine anderen Computer ausgegeben haben, deshalb kann dein Limit nicht geprüft werden.
    .help = Versuch es noch einmal, wenn deine anderen Computer verbunden sind.
spending_unsettled = „{ -spending-tracker }“ rechnet deine bisherigen Ausgaben noch zusammen. Deshalb können deine Limits noch nicht geprüft werden.
    .help = Versuch es gleich noch einmal.
starting = „{ -voice-and-media }“ startet gerade.
    .help = Versuch es gleich noch einmal.
stays_on_devices = { $kind ->
        [missing] Nach deinen Einstellungen zum Datenschutz bleibt das auf deinen eigenen Geräten.
        [voice_message] Nach deinen Einstellungen zum Datenschutz bleiben Sprachnachrichten auf deinen eigenen Geräten.
        [dictation] Nach deinen Einstellungen zum Datenschutz bleiben Diktate auf deinen eigenen Geräten.
        [speech] Nach deinen Einstellungen zum Datenschutz bleiben Texte zum Vorlesen auf deinen eigenen Geräten.
        [image] Nach deinen Einstellungen zum Datenschutz bleiben deine Anfragen für Bilder auf deinen eigenen Geräten.
        [video] Nach deinen Einstellungen zum Datenschutz bleiben deine Anfragen für Videos auf deinen eigenen Geräten.
       *[other] Nach deinen Einstellungen zum Datenschutz bleibt das auf deinen eigenen Geräten.
    }
    .help = Wenn du dafür einen Online-Dienst verwenden willst, ändere diese Einstellung.
too_large_for_model = Das ist für dieses Modell zu groß oder zu lang.
    .help = Wähle ein anderes Modell oder teil es auf.
too_many_waiting = Es warten zu viele Anfragen.
    .help = Versuch es in ein paar Minuten noch einmal.
upload_incomplete = Die Aufnahme oder die Datei ist nicht vollständig angekommen.
    .help = Schick sie noch einmal.
