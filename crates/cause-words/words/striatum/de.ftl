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
concurrent_limit = Gerade laufen zu viele Anfragen gleichzeitig, deshalb konnte diese nicht starten.
    .help = { $delay ->
        [missing] Versuch es noch einmal, wenn eine davon fertig ist.
       *[other] Versuch es in { $delay } noch einmal.
    }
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
keys_withheld = { $category ->
        [llm-gateway] „{ -ai-model-routing }“ darf nicht sehen, welche Schlüssel für Dienste wie OpenRouter gespeichert sind, die Anfragen an viele KI-Anbieter weitergeben.
        [media-provider] „{ -ai-model-routing }“ darf nicht sehen, welche Schlüssel für Bilder, Videos und Sprache gespeichert sind.
       *[other] „{ -ai-model-routing }“ darf nicht sehen, welche Schlüssel für KI-Anbieter wie Anthropic gespeichert sind.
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
logins_loading = „{ -ai-model-routing }“ lädt noch die Anmeldungen und Schlüssel.
    .help = Versuch es gleich noch einmal.
logins_missing = „{ -ai-model-routing }“ hat keine brauchbare Anmeldung und keinen brauchbaren Schlüssel gefunden.
    .help = Melde dich bei einem KI-Anbieter an oder speichere einen Schlüssel.
logins_stale = „{ -ai-model-routing }“ kann die eigene Liste der Anmeldungen und Schlüssel nicht verwenden, weil sie veraltet ist.
    .help = { $computer ->
        [here] Versuch es gleich noch einmal. Falls das so bleibt, prüfe, ob der { -credential-vault } auf diesem Computer läuft und entsperrt ist.
        [unnamed] Versuch es gleich noch einmal. Falls das so bleibt, prüfe, ob der { -credential-vault } auf dem Computer läuft und entsperrt ist.
       *[other] Versuch es gleich noch einmal. Falls das so bleibt, prüfe, ob der { -credential-vault } auf { $computer } läuft und entsperrt ist.
    }
model_choice_invalid = { $field ->
        [missing] Das Modell, das dafür gewählt wurde, kann nicht verwendet werden.
        [pin] Es gibt kein Modell mit dem Namen, der dafür gewählt wurde.
        [pin_slot] Die gespeicherte Modellauswahl dafür ist nicht zu finden.
       *[other] Das Modell, das dafür gewählt wurde, kann nicht verwendet werden.
    }
    .help = { $field ->
        [missing] Wähle ein anderes Modell.
        [pin] Wähle ein anderes Modell.
        [pin_slot] Wähle in den Einstellungen von „{ -ai-model-routing }“ noch einmal ein Modell.
       *[other] Wähle ein anderes Modell.
    }
model_missing = { $provider ->
        [missing] Das gewählte Modell steht nicht in der Liste der Modelle.
       *[other] Das gewählte Modell von { $provider } steht nicht in der Liste der Modelle.
    }
    .help = Wähle ein anderes Modell.
model_paused = { $provider ->
        [missing] Das Modell, das dafür vorgesehen ist, hatte Fehler und pausiert deshalb eine Weile.
       *[other] Das Modell von { $provider }, das dafür vorgesehen ist, hatte Fehler und pausiert deshalb eine Weile.
    }
    .help = { $delay ->
        [missing] Versuch es später noch einmal oder wähle ein anderes Modell.
       *[other] Versuch es in { $delay } noch einmal oder wähle ein anderes Modell.
    }
model_retired = { $company ->
        [missing] Das gewählte Modell wird nicht mehr angeboten.
       *[other] { $company } bietet das gewählte Modell nicht mehr an.
    }
    .help = Wähle ein anderes Modell.
no_suitable_model = Keines der Modelle, die das könnten, lässt sich gerade verwenden.
    .help = Erlaube in den Einstellungen von „{ -ai-model-routing }“ mehr Modelle oder melde dich bei einem weiteren Konto an.
paid_use_not_allowed = { $provider ->
        [missing] Ein Modell, das dafür geeignet ist, braucht einen Schlüssel, bei dem jede Nutzung Geld kostet. Du hast nicht erlaubt, dass er automatisch verwendet wird, deshalb wurde nichts ausgegeben.
       *[other] Ein Modell, das dafür geeignet ist, braucht deinen Schlüssel für { $provider }, bei dem jede Nutzung Geld kostet. Du hast nicht erlaubt, dass er automatisch verwendet wird, deshalb wurde nichts ausgegeben.
    }
    .help = Wenn du das möchtest, erlaube es in den Einstellungen von „{ -ai-model-routing }“.
prices_pending = Die Preise der Modelle sind noch nicht geladen, deshalb kann nichts Neues starten.
    .help = Versuch es gleich noch einmal.
prompt_too_large = Das ist zu lang für alle Modelle, die gerade verwendet werden können.
    .help = Kürze es oder wähle ein Modell, das mehr lesen kann.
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
        [missing] Das Limit deines Abos ist aufgebraucht.
       *[other] Dein Abo für { $provider } ist vorerst aufgebraucht.
    }
    .help = { $when ->
        [missing] Warte, bis das Limit zurückgesetzt wird, oder wähle ein Modell aus einem anderen Abo.
       *[other] Ab { $when } kannst du es wieder nutzen. Bis dahin kannst du ein Modell aus einem anderen Abo wählen.
    }
quota_reserved = { $provider ->
        [missing] Was von deinem Abo übrig ist, wird für andere Arbeit freigehalten und deshalb hierfür nicht verwendet. Das hast du so eingestellt.
       *[other] Was von deinem Abo für { $provider } übrig ist, wird für andere Arbeit freigehalten und deshalb hierfür nicht verwendet. Das hast du so eingestellt.
    }
    .help = Warte, bis das Limit zurückgesetzt wird, wähle ein anderes Modell oder halte in den Einstellungen von „{ -ai-model-routing }“ weniger frei.
required_feature_missing = Keines der Modelle, die gerade verwendet werden können, kann alles, was dafür nötig ist.
    .help = Erlaube in den Einstellungen von „{ -ai-model-routing }“ mehr Modelle oder melde dich bei einem weiteren Konto an.
reset_in_progress = { $provider ->
        [missing] Dein Abo ist aufgebraucht, deshalb wird gerade ein gespeicherter Reset verwendet.
       *[other] Dein Abo für { $provider } ist aufgebraucht, deshalb wird gerade ein gespeicherter Reset verwendet.
    }
    .help = Damit beginnen die Limits neu. Versuch es gleich noch einmal.
runner_unavailable = { $computer ->
        [here] Keines der erlaubten Programme auf diesem Computer kann das übernehmen.
        [unnamed] Keines der erlaubten Programme auf dem Computer kann das übernehmen.
       *[other] Keines der erlaubten Programme auf { $computer } kann das übernehmen.
    }
    .help = Prüfe, ob die „{ -model-runner }“ läuft, und sieh in den Einstellungen von „{ -ai-model-routing }“ nach, welche Programme erlaubt sind.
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
spending_approval_pending = Diese Anfrage wartet auf die Erlaubnis, mehr auszugeben.
    .help = Sieh dir die offene Genehmigungsanfrage an.
spending_check_refused = Die Prüfung der Ausgaben hat diese Anfrage nicht zugelassen.
    .help = Prüfe die Einstellungen für Ausgaben.
spending_limit = { $until ->
        [missing] Ein Ausgabenlimit verhindert diese Anfrage.
       *[other] Ein Ausgabenlimit verhindert diese Anfrage. Beginn des nächsten Zeitraums: { $until }.
    }
    .help = Prüfe das Limit oder warte, bis der nächste Zeitraum beginnt.
spending_totals_unavailable = Die Ausgaben auf anderen Computern konnten nicht geprüft werden.
    .help = Prüfe die Verbindung dieser Computer.
task_missing = „{ -ai-model-routing }“ weiß nicht, wofür das ist, und hat deshalb kein Modell gewählt. Der Fehler liegt bei uns, nicht bei dir.
    .help = Versuch es gleich noch einmal. Falls das so bleibt, schick einen Diagnosebericht, damit sich die Ursache finden lässt.
task_not_allowed = Ein Teil von { -cortexkit } wollte ein Modell für etwas, das nicht zu ihm gehört, und hat deshalb keines bekommen. Der Fehler liegt bei uns, nicht bei dir.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
