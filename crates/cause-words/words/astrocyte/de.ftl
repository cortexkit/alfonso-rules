approvals_unavailable = „{ -approvals }“ ist nicht verfügbar, deshalb kann keine kostenpflichtige Arbeit starten, die eine Genehmigung braucht.
    .help = Versuch es gleich noch einmal.
breakdown_unavailable = Diese Kategorie gibt es für diesen Bericht nicht.
    .help = Wähle eine andere Kategorie.
breakdowns_incompatible = Diese Kategorien lassen sich in einem Bericht nicht kombinieren.
    .help = Wähle eine andere Kombination.
call_not_found = „{ -spending-tracker }“ hat diese Anfrage nicht gefunden.
combined_read_unavailable = „{ -spending-tracker }“ konnte keine Zahlen für alle deine Computer zusammenstellen.
    .help = Wähle einen einzelnen Computer oder versuch es später noch einmal.
filter_empty = In einem Filter ist nichts ausgewählt.
    .help = Wähle etwas aus oder entferne den Filter.
freshness_unknown = „{ -spending-tracker }“ konnte nicht prüfen, wie aktuell die eigenen Einträge sind.
    .help = Falls das so bleibt, lass CortexKit sich selbst prüfen.
history_not_supported = Diese Version von „{ -spending-tracker }“ kann den Cache-Verlauf dieses Programms nicht zeigen.
hour_offset_unsupported = Zahlen pro Stunde gibt es nur, wenn der Abstand zu UTC im ganzen Zeitraum aus vollen Stunden besteht.
    .help = Wähle Zahlen pro Tag oder verwende UTC.
invalid_date_range = Der Bericht muss vor seinem Enddatum beginnen.
limits_not_updated = „{ -spending-tracker }“ konnte die Summen nicht aktualisieren. Die Ausgaben könnten ein Limit überschreiten.
limits_use_utc = { $computer ->
        [here] Die Zeitzone dieses Computers ist nicht bekannt. Ausgabenlimits pro Tag und pro Monat beginnen hier um Mitternacht UTC neu.
        [unnamed] Die Zeitzone eines Computers ist nicht bekannt. Ausgabenlimits pro Tag und pro Monat beginnen dort um Mitternacht UTC neu.
       *[other] Die Zeitzone von { $computer } ist nicht bekannt. Ausgabenlimits pro Tag und pro Monat beginnen dort um Mitternacht UTC neu.
    }
    .help = { $computer ->
        [here] Prüfe die Zeitzone dieses Computers.
        [unnamed] Prüfe die Zeitzone des Computers.
       *[other] Prüfe die Zeitzone von { $computer }.
    }
period_too_long = Der gewählte Zeitraum ist für diesen Bericht zu lang.
    .help = Wähle einen kürzeren Zeitraum.
recording_failed = { $program ->
        [missing] { $module ->
            [missing] „{ -spending-tracker }“ konnte neue Anfragen nicht richtig erfassen.
           *[other] „{ -spending-tracker }“ konnte neue Anfragen von „{ $module }“ nicht richtig erfassen.
        }
       *[other] { $module ->
            [missing] „{ -spending-tracker }“ konnte neue Anfragen von { $program } nicht richtig erfassen.
           *[other] „{ -spending-tracker }“ konnte neue Anfragen von { $program } in „{ $module }“ nicht richtig erfassen.
        }
    }
    .help = Sieh dir den Zustand von „{ -spending-tracker }“ an. Dort stehen die Einzelheiten.
records_late = { $program ->
        [missing] { $module ->
            [missing] „{ -spending-tracker }“ hat in letzter Zeit nichts Neues bekommen. Es wird weiter versucht.
           *[other] „{ -spending-tracker }“ hat in letzter Zeit nichts Neues von „{ $module }“ bekommen. Es wird weiter versucht.
        }
       *[other] { $module ->
            [missing] „{ -spending-tracker }“ hat in letzter Zeit nichts Neues von { $program } bekommen. Es wird weiter versucht.
           *[other] „{ -spending-tracker }“ hat in letzter Zeit nichts Neues von { $program } in „{ $module }“ bekommen. Es wird weiter versucht.
        }
    }
records_skipped = { $program ->
        [missing] { $module ->
            [missing] „{ -spending-tracker }“ konnte einige neue Einträge nicht lesen. Vielleicht fehlen Ausgaben.
           *[other] „{ -spending-tracker }“ konnte einige neue Einträge von „{ $module }“ nicht lesen. Vielleicht fehlen Ausgaben.
        }
       *[other] { $module ->
            [missing] „{ -spending-tracker }“ konnte einige neue Einträge von { $program } nicht lesen. Vielleicht fehlen Ausgaben.
           *[other] „{ -spending-tracker }“ konnte einige neue Einträge von { $program } in „{ $module }“ nicht lesen. Vielleicht fehlen Ausgaben.
        }
    }
    .help = Sieh nach, ob es ein Update für CortexKit gibt.
reply_too_large = Das Ergebnis ist zu groß für eine einzige Antwort.
    .help = Frag weniger Daten auf einmal ab.
run_not_found = Dieser Durchlauf wurde nicht gefunden.
    .help = Vielleicht steht sein Computer nicht mehr in der Liste.
settings_not_applied = „{ -spending-tracker }“ konnte die neuen Einstellungen nicht übernehmen. Die bisherigen gelten weiter.
    .help = Prüfe deine Einstellungen für Ausgaben.
shared_totals_unavailable = { $computer ->
        [here] Dieser Computer konnte die Summen der Ausgaben nicht mit deinen anderen Computern austauschen. Neue kostenpflichtige Arbeit, für die ein Ausgabenlimit gilt, wird hier nicht zugelassen.
        [unnamed] Ein Computer konnte die Summen der Ausgaben nicht mit deinen anderen Computern austauschen. Neue kostenpflichtige Arbeit, für die ein Ausgabenlimit gilt, wird dort nicht zugelassen.
       *[other] { $computer } konnte die Summen der Ausgaben nicht mit deinen anderen Computern austauschen. Neue kostenpflichtige Arbeit, für die ein Ausgabenlimit gilt, wird dort nicht zugelassen.
    }
    .help = Prüfe die Verbindung zum Hauptcomputer. Kostenpflichtige Arbeit mit einem Limit ist wieder möglich, wenn die Summen der Ausgaben aktuell sind.
shared_totals_unreadable = { $computer ->
        [here] Dieser Computer konnte die Summe der Ausgaben eines anderen Computers nicht lesen. Neue kostenpflichtige Arbeit, für die ein Ausgabenlimit gilt, wird hier nicht zugelassen.
        [unnamed] Ein Computer konnte die Summe der Ausgaben eines anderen nicht lesen. Neue kostenpflichtige Arbeit, für die ein Ausgabenlimit gilt, wird dort nicht zugelassen.
       *[other] { $computer } konnte die Summe der Ausgaben eines anderen Computers nicht lesen. Neue kostenpflichtige Arbeit, für die ein Ausgabenlimit gilt, wird dort nicht zugelassen.
    }
    .help = Sieh auf allen deinen Computern nach, ob es ein Update für CortexKit gibt.
spending_history_here = { $computer ->
        [here] Auf diesem Computer sind schon Ausgaben erfasst. Sie wurden behalten, und die aus der Sicherung wurden nicht hinzugefügt.
        [unnamed] Auf dem Computer sind schon Ausgaben erfasst. Sie wurden behalten, und die aus der Sicherung wurden nicht hinzugefügt.
       *[other] Auf { $computer } sind schon Ausgaben erfasst. Sie wurden behalten, und die aus der Sicherung wurden nicht hinzugefügt.
    }
    .help = Stell die Ausgaben aus der Sicherung auf einem Computer wieder her, auf dem noch keine erfasst sind.
step_position_expired = Die gespeicherte Stelle gibt es im Live-Verlauf nicht mehr.
    .help = Lade die Schritte neu.
unknown_time_zone = „{ -spending-tracker }“ kennt diese Zeitzone nicht.
    .help = Wähle eine andere Zeitzone.
