account_check_pending = „{ -ai-model-routing }“ hat deine Konten noch nicht fertig geprüft.
    .help = { $delay ->
        [missing] Versuch es gleich noch einmal.
       *[other] Versuch es in { $delay } noch einmal.
    }
account_choice_changed = Die Kontoauswahl für diesen Chat gilt nicht mehr.
    .help = Das Programm, das angefragt hat, muss noch einmal ein Konto wählen.
account_lists_differ = Es gibt kein Konto, das sowohl in den Einstellungen von „{ -ai-model-routing }“ als auch für das zuständige Programm erlaubt ist.
    .help = Erlaube an beiden Stellen dasselbe Konto.
account_paused = Das Konto, das dafür vorgesehen ist, ist kurzzeitig pausiert.
    .help = { $delay ->
        [missing] Stell die Anfrage später noch einmal.
       *[other] Stell die Anfrage in { $delay } noch einmal.
    }
account_unavailable = Keines deiner Konten lässt sich dafür mit dem gewählten Modell verwenden.
    .help = Wähle ein anderes Modell oder füge ein Konto hinzu, das dieses Modell hat.
admission_conflict = Beim Auswählen eines Kontos ist etwas schiefgegangen. Der Fehler liegt bei uns, nicht bei dir.
    .help = Falls das wieder passiert, schick einen Diagnosebericht, damit sich die Ursache finden lässt.
caller_not_allowed = Keines deiner Konten darf dafür verwendet werden.
    .help = Eine neue Anmeldung ändert daran nichts. Wähle ein anderes Modell. Falls das wieder passiert, schick einen Diagnosebericht, damit sich die Ursache finden lässt.
catalog_not_confirmed = Die erste Liste der Modelle ist noch nicht da, deshalb gibt es noch keine Modelle.
    .help = { $computer ->
        [here] Prüfe die Internetverbindung dieses Computers. Die Liste wird dann automatisch geladen.
        [unnamed] Prüfe die Internetverbindung des Computers. Die Liste wird dann automatisch geladen.
       *[other] Prüfe die Internetverbindung von { $computer }. Die Liste wird dann automatisch geladen.
    }
catalog_reloading = „{ -ai-model-routing }“ lädt gerade eine neue Liste der Modelle.
    .help = Versuch es gleich noch einmal.
catalog_unreachable = „{ -model-catalog }“ antwortet nicht, deshalb kann „{ -ai-model-routing }“ die Liste der Modelle nicht prüfen.
    .help = { $computer ->
        [here] Versuch es gleich noch einmal. Falls das so bleibt, starte „{ -model-catalog }“ auf diesem Computer neu.
        [unnamed] Versuch es gleich noch einmal. Falls das so bleibt, starte „{ -model-catalog }“ auf dem Computer neu.
       *[other] Versuch es gleich noch einmal. Falls das so bleibt, starte „{ -model-catalog }“ auf { $computer } neu.
    }
catalog_unreadable = Im Moment lässt sich nicht prüfen, ob die Liste der Modelle noch gültig ist, deshalb wird sie nicht verwendet.
    .help = { $computer ->
        [here] Versuch es in einer Minute noch einmal. Falls das so bleibt, sieh dir auf diesem Computer den Zustand von „{ -model-catalog }“ an.
        [unnamed] Versuch es in einer Minute noch einmal. Falls das so bleibt, sieh dir auf dem Computer den Zustand von „{ -model-catalog }“ an.
       *[other] Versuch es in einer Minute noch einmal. Falls das so bleibt, sieh dir auf { $computer } den Zustand von „{ -model-catalog }“ an.
    }
catalog_withdrawn = Die Liste der Modelle wurde aus Sicherheitsgründen zurückgezogen, deshalb gibt es keine Modelle. Sobald eine korrigierte da ist, wird sie automatisch geladen.
    .help = Falls das so bleibt, sieh nach, ob es Updates gibt.
concurrent_limit = Gerade laufen zu viele Anfragen gleichzeitig, deshalb konnte diese nicht starten.
    .help = { $delay ->
        [missing] Versuch es noch einmal, wenn eine davon fertig ist.
       *[other] Versuch es in { $delay } noch einmal.
    }
credit_exhausted = { $company ->
        [missing] Das Guthaben reicht dafür nicht aus.
       *[other] Dein Guthaben bei { $company } reicht dafür nicht aus.
    }
    .help = { $company ->
        [missing] Lade es auf oder wähle ein anderes Modell.
       *[other] Lade es dort auf oder wähle ein anderes Modell.
    }
current_speed_unavailable = Das kann nicht mit derselben Geschwindigkeit weitergehen, weil keines deiner Konten sie noch anbietet.
    .help = Versuch es noch einmal oder wähle eine andere Geschwindigkeit.
effort_unavailable = { $provider ->
        [missing] Das gewählte Modell gibt es nicht mit dem Denkaufwand, der dafür eingestellt ist.
       *[other] Das gewählte Modell von { $provider } gibt es nicht mit dem Denkaufwand, der dafür eingestellt ist.
    }
    .help = Wähle einen anderen Denkaufwand oder ein anderes Modell.
engine_unavailable = { $kind ->
        [missing] Keines deiner Modelle für Bilder, Videos und Sprache kann das im Moment übernehmen.
        [transcribe] Keines deiner Modelle kann im Moment eine Aufnahme in Text umwandeln.
        [stream_transcribe] Keines deiner Modelle kann im Moment Gesprochenes sofort in Text umwandeln.
        [synthesize] Keines deiner Modelle kann im Moment Text vorlesen.
        [image] Keines deiner Modelle kann im Moment Bilder erzeugen.
        [video] Keines deiner Modelle kann im Moment Videos erzeugen.
        [realtime] Keines deiner Modelle kann im Moment einen Sprachanruf führen.
       *[other] Keines deiner Modelle für Bilder, Videos und Sprache kann das im Moment übernehmen.
    }
history_access = „{ -ai-model-routing }“ kann nicht starten, weil die Verlaufsdatei nicht gelesen werden konnte.
    .help = Prüfe, ob sich die Datei und ihr Ordner öffnen lassen.
history_check_due = „{ -ai-model-routing }“ prüft beim nächsten Start die Verlaufsdatei.
history_copy_found = Eine zweite Verlaufsdatei von „{ -ai-model-routing }“ wurde gefunden.
    .help = Das heißt nicht, dass schon ein neuer Verlauf verwendet wird.
history_repair_pending = „{ -ai-model-routing }“ beginnt beim nächsten Start mit einem leeren Verlauf.
    .help = Du musst nichts reparieren.
keys_withheld = { $category ->
        [llm-gateway] „{ -ai-model-routing }“ darf nicht nachsehen, ob Schlüssel für Dienste wie OpenRouter gespeichert sind. Solche Dienste leiten Anfragen an viele KI-Anbieter weiter.
        [media-provider] „{ -ai-model-routing }“ darf nicht nachsehen, ob Schlüssel für Bilder, Videos und Sprache gespeichert sind.
       *[other] „{ -ai-model-routing }“ darf nicht nachsehen, ob Schlüssel für KI-Anbieter wie Anthropic gespeichert sind.
    }
    .help = { $computer ->
        [here] Erlaube es auf diesem Computer in den Einstellungen von „{ -ai-model-routing }“.
        [unnamed] Erlaube es auf dem Computer in den Einstellungen von „{ -ai-model-routing }“.
       *[other] Erlaube es auf { $computer } in den Einstellungen von „{ -ai-model-routing }“.
    }
loading_data = „{ -ai-model-routing }“ startet noch und lädt die eigenen Daten.
    .help = Versuch es gleich noch einmal.
loading_settings = „{ -ai-model-routing }“ startet noch und lädt die eigenen Einstellungen.
    .help = Versuch es gleich noch einmal.
login_check_failed = In „{ -ai-model-routing }“ ist ein Fehler aufgetreten, deshalb können die Anmeldungen und Schlüssel nicht gelesen werden.
    .help = Starte „{ -ai-model-routing }“ neu.
login_needed = Für das gewählte Modell gibt es keine brauchbare Anmeldung und keinen brauchbaren Schlüssel.
    .help = Füge eins davon hinzu oder wähle ein Modell, für das du schon angemeldet bist.
login_without_provider = Bei einer deiner Anmeldungen oder einem deiner Schlüssel ist der Anbieter nicht bekannt. Deshalb werden über diesen Eintrag keine Modelle angeboten.
logins_loading = „{ -ai-model-routing }“ lädt noch die Anmeldungen und Schlüssel.
    .help = Versuch es gleich noch einmal.
logins_missing = „{ -ai-model-routing }“ hat keine brauchbare Anmeldung und keinen brauchbaren Schlüssel gefunden.
    .help = Melde dich bei einem KI-Anbieter an oder speichere einen Schlüssel.
logins_refresh_delayed = „{ -ai-model-routing }“ wartet auf neue Angaben zu deinen Anmeldungen und Schlüsseln und verwendet so lange eine ältere Liste.
    .help = Es wird automatisch noch einmal versucht.
logins_stale = „{ -ai-model-routing }“ kann die eigene Liste der Anmeldungen und Schlüssel nicht verwenden, weil sie veraltet ist.
    .help = { $computer ->
        [here] Stell die Anfrage gleich noch einmal. Falls das so bleibt, prüfe, ob „{ -credential-vault }“ auf diesem Computer läuft und entsperrt ist.
        [unnamed] Stell die Anfrage gleich noch einmal. Falls das so bleibt, prüfe, ob „{ -credential-vault }“ auf dem Computer läuft und entsperrt ist.
       *[other] Stell die Anfrage gleich noch einmal. Falls das so bleibt, prüfe, ob „{ -credential-vault }“ auf { $computer } läuft und entsperrt ist.
    }
logins_unreadable = „{ -ai-model-routing }“ konnte nicht alle Einträge im „{ -credential-vault }“ lesen.
    .help = Was gelesen werden konnte, lässt sich weiter verwenden.
model_choice_disabled = Deine Einstellungen lassen kein Modell zur Auswahl übrig.
    .help = Sieh in den Einstellungen von „{ -ai-model-routing }“ nach, welche Modelle erlaubt sind.
model_choice_invalid = { $field ->
        [missing] Das Modell, das dafür gewählt wurde, kann nicht verwendet werden.
        [pin] Es gibt kein Modell mit dem Namen, der dafür gewählt wurde.
        [pin_slot] Die Modellauswahl dafür ist nicht verfügbar.
       *[other] Das Modell, das dafür gewählt wurde, kann nicht verwendet werden.
    }
    .help = { $field ->
        [missing] Wähle ein anderes Modell.
        [pin] Wähle ein anderes Modell.
        [pin_slot] Wähle in den Einstellungen von „{ -ai-model-routing }“ noch einmal ein Modell.
       *[other] Wähle ein anderes Modell.
    }
model_list_pending = { $module ->
        [missing] Die Modellliste ist noch nicht fertig.
       *[other] „{ $module }“ stellt die Modellliste noch zusammen.
    }
    .help = Versuch es in ein, zwei Minuten noch einmal.
model_missing = { $provider ->
        [missing] Das gewählte Modell steht nicht in der Liste der Modelle.
       *[other] Das gewählte Modell von { $provider } steht nicht in der Liste der Modelle.
    }
    .help = Wähle ein anderes Modell.
model_not_in_plan = { $provider ->
        [missing] Dein Konto kann das gewählte Modell nicht verwenden.
       *[other] Dein Konto für { $provider } kann das gewählte Modell nicht verwenden.
    }
    .help = Wähle ein anderes Modell oder füge ein Konto hinzu, das dieses Modell hat.
model_paused = { $provider ->
        [missing] Beim vorgesehenen Modell sind Fehler aufgetreten. Es wird deshalb eine Weile nicht eingesetzt.
       *[other] Beim vorgesehenen Modell von { $provider } sind Fehler aufgetreten. Es wird deshalb eine Weile nicht eingesetzt.
    }
    .help = { $delay ->
        [missing] Stell die Anfrage später noch einmal oder wähle ein anderes Modell.
       *[other] Stell die Anfrage in { $delay } noch einmal oder wähle ein anderes Modell.
    }
model_retired = { $company ->
        [missing] Das gewählte Modell wird nicht mehr angeboten.
       *[other] { $company } bietet das gewählte Modell nicht mehr an.
    }
    .help = Wähle ein anderes Modell.
no_matching_login = { $provider ->
        [missing] Mit dem gewählten Programm funktioniert keine deiner Anmeldungen und auch keiner deiner Schlüssel.
       *[other] Mit dem gewählten Programm kannst du für { $provider } weder eine deiner Anmeldungen noch einen deiner Schlüssel verwenden.
    }
    .help = Füge eine andere Anmeldung oder einen anderen Schlüssel hinzu oder wähle ein anderes Programm.
no_suitable_model = Keines der Modelle, die das könnten, lässt sich gerade verwenden.
    .help = Erlaube in den Einstellungen von „{ -ai-model-routing }“ mehr Modelle oder melde dich bei einem weiteren Konto an.
paid_use_not_allowed = { $provider ->
        [missing] Ein Modell, das dafür geeignet ist, braucht einen Schlüssel, bei dem jede Nutzung Geld kostet. Du hast nicht erlaubt, dass er automatisch verwendet wird, deshalb wurde nichts ausgegeben.
       *[other] Ein Modell, das dafür geeignet ist, braucht deinen Schlüssel für { $provider }. Jede Nutzung dieses Schlüssels kostet Geld. Du hast nicht erlaubt, dass er automatisch verwendet wird, deshalb wurde nichts ausgegeben.
    }
    .help = Wenn du das möchtest, erlaube es in den Einstellungen von „{ -ai-model-routing }“.
prices_pending = Die Preise der Modelle sind noch nicht geladen, deshalb kann nichts Neues starten.
    .help = Versuch es gleich noch einmal.
program_disabled = { $computer ->
        [here] Das Programm dafür ist auf diesem Computer ausgeschaltet.
        [unnamed] Das Programm dafür ist auf dem Computer ausgeschaltet.
       *[other] Das Programm dafür ist auf { $computer } ausgeschaltet.
    }
    .help = { $module ->
        [missing] Schalte es ein oder wähle ein anderes Programm.
       *[other] Schalte es in den Einstellungen von „{ $module }“ ein oder wähle ein anderes Programm.
    }
program_missing = { $computer ->
        [here] Das Programm dafür ist auf diesem Computer nicht installiert.
        [unnamed] Das Programm dafür ist auf dem Computer nicht installiert.
       *[other] Das Programm dafür ist auf { $computer } nicht installiert.
    }
    .help = Installiere es oder wähle ein anderes Programm.
project_provider_not_allowed = { $provider ->
        [missing] Die Einstellungen dieses Projekts erlauben diese Modellauswahl für diese Aufgabe nicht.
       *[other] Dieses Projekt erlaubt nicht, dass diese Aufgabe { $provider } verwendet.
    }
    .help = Sieh nach, welche Anbieter die Einstellungen des Projekts erlauben.
project_provider_rule_unusable = „{ -ai-model-routing }“ kann die Liste der erlaubten Anbieter dieses Projekts nicht verwenden.
    .help = Sieh dir die Liste in den Einstellungen des Projekts an und korrigiere sie.
prompt_too_large = Die Modelle, die gerade verwendet werden können, haben nicht genug Platz für diese Anfrage.
    .help = Wähle ein Modell, das mehr lesen kann. Wenn deine Nachricht lang ist, kann es auch helfen, sie zu kürzen.
provider_verification_required = { $company ->
        [missing] Der Anbieter dieses Modells verlangt, dass du zuerst dein Konto bestätigst.
       *[other] { $company } verlangt, dass du zuerst dein Konto bestätigst.
    }
    .help = { $company ->
        [missing] Öffne das Konto bei deinen Anmeldungen und Schlüsseln und folge den Anweisungen des Anbieters. Versuch es dann noch einmal.
       *[other] Öffne dein Konto bei { $company } in deinen Anmeldungen und Schlüsseln und folge den Anweisungen dort. Versuch es dann noch einmal.
    }
quality_unavailable = Keines der Modelle, die gerade verwendet werden können, ist gut genug dafür.
    .help = Erlaube in den Einstellungen von „{ -ai-model-routing }“ mehr Modelle oder melde dich bei einem weiteren Konto an.
quota_exhausted = { $provider ->
        [missing] Ein Konto hat sein Nutzungslimit erreicht.
       *[other] Ein Konto bei { $provider } hat sein Nutzungslimit erreicht.
    }
    .help = { $when ->
        [missing] Warte, bis das Limit zurückgesetzt wird, oder wähle ein anderes Modell.
       *[other] Das nächste bekannte Zurücksetzen: { $when }. Bis dahin kannst du ein anderes Modell wählen.
    }
quota_reserved = { $provider ->
        [missing] Was von deinem Abo übrig ist, wird für andere Arbeit freigehalten und deshalb hierfür nicht verwendet. Das hast du so eingestellt.
       *[other] Was von deinem Abo für { $provider } übrig ist, wird für andere Arbeit freigehalten und deshalb hierfür nicht verwendet. Das hast du so eingestellt.
    }
    .help = Warte, bis das Limit zurückgesetzt wird, wähle ein anderes Modell oder halte in den Einstellungen von „{ -ai-model-routing }“ weniger frei.
quota_unknown = Es ist nicht bekannt, wie viel von deinem Abo noch übrig ist, deshalb wird es gerade nicht verwendet.
    .help = Versuch es in ein paar Minuten noch einmal. Falls das so bleibt, sieh dir das Abo unter „{ -usage-limits }“ an.
requested_speed_unavailable = Keines deiner Konten kann das gewählte Modell mit der gewählten Geschwindigkeit verwenden.
    .help = Wähle eine andere Geschwindigkeit.
required_feature_missing = Keines der Modelle, die gerade verwendet werden können, kann alles, was dafür nötig ist.
    .help = Erlaube in den Einstellungen von „{ -ai-model-routing }“ mehr Modelle oder melde dich bei einem weiteren Konto an.
reset_in_progress = { $provider ->
        [missing] Das Limit für dieses Modell ist aufgebraucht, deshalb wird gerade ein gespeicherter Reset verwendet.
       *[other] Das Limit für dieses Modell in deinem Abo für { $provider } ist aufgebraucht, deshalb wird gerade ein gespeicherter Reset verwendet.
    }
    .help = Damit werden die Limits zurückgesetzt. Stell die Anfrage gleich noch einmal.
runner_unavailable = { $computer ->
        [here] Keines der erlaubten Programme auf diesem Computer kann das übernehmen.
        [unnamed] Keines der erlaubten Programme auf dem Computer kann das übernehmen.
       *[other] Keines der erlaubten Programme auf { $computer } kann das übernehmen.
    }
    .help = Prüfe, ob die „{ -model-runner }“ läuft, und sieh in den Einstellungen von „{ -ai-model-routing }“ nach, welche Programme erlaubt sind.
runner_update_needed = Das Programm, das dieses Modell ausführt, ist zu alt für die Prüfung der Ausgaben, deshalb wurde nichts gesendet.
    .help = Sieh nach, ob es Updates gibt.
settings_check_failed = Eine der Einstellungen von „{ -ai-model-routing }“ ist ungültig.
    .help = Dieser Befehl zeigt dir, welche es ist.
settings_invalid = { $previous ->
        [kept] Die letzte Änderung an den Einstellungen von „{ -ai-model-routing }“ enthält einen Fehler und gilt deshalb nicht. Alles läuft wie bisher, mit den vorherigen Einstellungen.
       *[other] „{ -ai-model-routing }“ kann nicht starten, weil die Einstellungen einen Fehler enthalten.
    }
    .help = Sieh nach, was nicht stimmt, und korrigiere es.
settings_not_delivered = { $previous ->
        [kept] Die letzte Änderung an den Einstellungen von „{ -ai-model-routing }“ ist noch nicht angekommen und gilt deshalb noch nicht. Alles läuft wie bisher, mit den vorherigen Einstellungen.
       *[other] „{ -ai-model-routing }“ hat die eigenen Einstellungen noch nicht bekommen und kann deshalb nicht starten.
    }
    .help = { $previous ->
        [kept] Falls das so bleibt, sieh nach, warum die Einstellungen nicht angekommen sind.
       *[other] Versuch es gleich noch einmal. Falls das so bleibt, sieh nach, warum die Einstellungen nicht angekommen sind.
    }
settings_unreadable = „{ -ai-model-routing }“ konnte die eigene Einstellungsdatei nicht lesen.
    .help = Prüfe, ob die Datei an ihrem Platz ist und sich öffnen lässt. Falls „{ -ai-model-routing }“ schon läuft, gelten dort die letzten gültigen Einstellungen weiter.
spending_approval_pending = Für diese Anfrage war die Berechtigung nötig, mehr auszugeben.
    .help = Sieh nach, ob die Genehmigung noch auf deine Antwort wartet.
spending_check_refused = Die Prüfung der Ausgaben hat diese Anfrage nicht zugelassen.
    .help = Prüfe die Einstellungen für Ausgaben.
spending_declined = Du hast der Ausgabe für diese Anfrage nicht zugestimmt.
spending_limit = { $until ->
        [missing] Ein Ausgabenlimit verhindert diese Anfrage.
       *[other] Ein Ausgabenlimit verhindert diese Anfrage. Beginn des nächsten Zeitraums: { $until }.
    }
    .help = Prüfe das Limit oder warte, bis der nächste Zeitraum beginnt.
spending_placement_changed = Nach der Prüfung des Ausgabenlimits hat sich der Preis oder der Schlüssel geändert, deshalb wurde nichts gesendet.
    .help = Sende deine Nachricht noch einmal. Das Limit wird dann neu geprüft.
spending_totals_unavailable = Die Ausgaben auf anderen Computern konnten nicht geprüft werden.
    .help = Prüfe die Verbindung dieser Computer.
spending_tracker_update_needed = „{ -spending-tracker }“ ist zu alt, um diese Anfrage zu prüfen, deshalb wurde nichts gesendet.
    .help = Sieh nach, ob es Updates gibt.
task_missing = „{ -ai-model-routing }“ weiß nicht, wofür das ist, und hat deshalb kein Modell gewählt. Der Fehler liegt bei uns, nicht bei dir.
    .help = Versuch es gleich noch einmal. Falls das so bleibt, schick einen Diagnosebericht, damit sich die Ursache finden lässt.
task_not_allowed = Ein Teil von { -cortexkit } wollte ein Modell für etwas, das nicht zu ihm gehört, und hat deshalb keines bekommen. Der Fehler liegt bei uns, nicht bei dir.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
unrelated_journal = { $file ->
        [history] Der Verlauf von „{ -ai-model-routing }“ konnte nicht geprüft werden, weil eine übrig gebliebene Datei einer anderen Datenbank im Weg ist.
        [store] Die Datenbank von „{ -ai-model-routing }“ konnte nicht geprüft werden, weil eine übrig gebliebene Datei einer anderen Datenbank im Weg ist.
       *[other] Eine Datenbank von „{ -ai-model-routing }“ konnte nicht geprüft werden, weil eine übrig gebliebene Datei einer anderen Datenbank im Weg ist.
    }
    .help = „{ -ai-model-routing }“ legt diese Datei beim nächsten Start von selbst beiseite.
usage_check_failed = In „{ -ai-model-routing }“ ist ein Fehler aufgetreten, deshalb können die Nutzungslimits nicht gelesen werden.
    .help = Starte „{ -ai-model-routing }“ neu.
usage_stale = „{ -ai-model-routing }“ hat seit mehr als 15 Minuten keine neuen Zahlen von „{ -usage-limits }“ bekommen.
    .help = Modelle werden weiter ausgewählt, aber vielleicht ist nicht bekannt, wie viel von einem Limit noch übrig ist.
usage_unreachable = „{ -ai-model-routing }“ konnte die neuesten Zahlen von „{ -usage-limits }“ nicht abrufen.
    .help = Es wird automatisch noch einmal versucht.
