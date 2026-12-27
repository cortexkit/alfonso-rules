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
prices_pending = Die Preise der Modelle sind noch nicht geladen, deshalb kann nichts Neues starten.
    .help = Versuch es gleich noch einmal.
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
