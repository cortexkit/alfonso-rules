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
            [missing] „{ -spending-tracker }“ konnte einige neue Einträge nicht lesen. Vielleicht fehlen Ausgaben in der Übersicht.
           *[other] „{ -spending-tracker }“ konnte einige neue Einträge von „{ $module }“ nicht lesen. Vielleicht fehlen Ausgaben in der Übersicht.
        }
       *[other] { $module ->
            [missing] „{ -spending-tracker }“ konnte einige neue Einträge von { $program } nicht lesen. Vielleicht fehlen Ausgaben in der Übersicht.
           *[other] „{ -spending-tracker }“ konnte einige neue Einträge von { $program } in „{ $module }“ nicht lesen. Vielleicht fehlen Ausgaben in der Übersicht.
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
store_damaged = { $computer ->
        [here] Die Aufzeichnungen über die Ausgaben auf diesem Computer sind beschädigt.
        [unnamed] Die Aufzeichnungen über die Ausgaben auf dem Computer sind beschädigt.
       *[other] Die Aufzeichnungen über die Ausgaben auf { $computer } sind beschädigt.
    }
    .help = Beende „{ -spending-tracker }“, verschiebe den Ordner „{ $folder }“ an eine andere Stelle und starte die Wiederherstellung noch einmal. Der alte Ordner bleibt, wie er ist.
unknown_time_zone = „{ -spending-tracker }“ kennt diese Zeitzone nicht.
    .help = Wähle eine andere Zeitzone.

### Phrases: the texts of the cards that ask whether money may be spent

add_with_reservation = Mit der früheren Reservierung kämen dadurch { $amount } zur Gesamtsumme hinzu.
allow_from_total = Bis zu { $extra } über den bisherigen { $total } erlauben
allow_once = Einmal erlauben
allow_over_limit = Bis zu { $extra } über dem Limit erlauben
allow_run = Bis zu { $extra } extra erlauben
allow_search = „Einmal erlauben“ startet diese Suche.
already_counted = { $period ->
        [day] Heute liegt die Gesamtsumme einschließlich Reservierungen schon bei { $total }.
       *[month] Diesen Monat liegt die Gesamtsumme einschließlich Reservierungen schon bei { $total }.
    }
amount = { $amount }
approval_ceiling = { $period ->
        [day] Höchste Gesamtsumme heute mit dieser Genehmigung
       *[month] Höchste Gesamtsumme diesen Monat mit dieser Genehmigung
    }
ask_once = Einmal erlauben?
blocked_at = Die Ausgabe bleibt gesperrt, solange das Limit erreicht ist.
blocked_media = Ohne Genehmigung bleibt die Medienanfrage gesperrt.
blocked_over = Die Ausgabe bleibt gesperrt, solange sie das Limit überschreitet.
blocked_request = Ohne Genehmigung bleibt die Anfrage gesperrt.
blocked_step = Ohne Genehmigung bleibt der Schritt gesperrt.
cost = Kosten
daily_limit = Tageslimit
deny = Nicht erlauben
estimated_request = Geschätzte Kosten der Anfrage
estimated_step = Geschätzte Kosten des Schritts
exceeds_allowance = Damit würde ein Medienbudget überschritten.
exceeds_limit = Damit würde ein Ausgabenlimit überschritten.
extra_run = Extra nur für diesen Durchlauf
extra_step = Extra nur für diesen Schritt
images = { $count ->
        [one] { $count } Bild
       *[other] { $count } Bilder
    }
limit_amount = { $period ->
        [day] { $scope ->
            [overall] Dein Tageslimit beträgt { $limit }.
            [sign_in] Das Tageslimit für diese Anmeldung beträgt { $limit }.
            [project] Das Tageslimit für dieses Projekt beträgt { $limit }.
           *[alfonso] Das Tageslimit für diesen Fonso beträgt { $limit }.
        }
       *[month] { $scope ->
            [overall] Dein Monatslimit beträgt { $limit }.
            [sign_in] Das Monatslimit für diese Anmeldung beträgt { $limit }.
            [project] Das Monatslimit für dieses Projekt beträgt { $limit }.
           *[alfonso] Das Monatslimit für diesen Fonso beträgt { $limit }.
        }
    }
limit_balance = Limit { $limit }; angerechnet { $counted }; übrig { $left }
limit_remaining = { $period ->
        [day] { $scope ->
            [overall] Von deinem Tageslimit von { $limit } sind nach Abzug der Reservierungen noch { $left } übrig.
            [sign_in] Vom Tageslimit von { $limit } für diese Anmeldung sind nach Abzug der Reservierungen noch { $left } übrig.
            [project] Vom Tageslimit von { $limit } für dieses Projekt sind nach Abzug der Reservierungen noch { $left } übrig.
           *[alfonso] Vom Tageslimit von { $limit } für diesen Fonso sind nach Abzug der Reservierungen noch { $left } übrig.
        }
       *[month] { $scope ->
            [overall] Von deinem Monatslimit von { $limit } sind nach Abzug der Reservierungen noch { $left } übrig.
            [sign_in] Vom Monatslimit von { $limit } für diese Anmeldung sind nach Abzug der Reservierungen noch { $left } übrig.
            [project] Vom Monatslimit von { $limit } für dieses Projekt sind nach Abzug der Reservierungen noch { $left } übrig.
           *[alfonso] Vom Monatslimit von { $limit } für diesen Fonso sind nach Abzug der Reservierungen noch { $left } übrig.
        }
    }
limit_used = { $period ->
        [day] { $scope ->
            [overall] Dein Tageslimit von { $limit } ist aufgebraucht.
            [sign_in] Das Tageslimit von { $limit } für diese Anmeldung ist aufgebraucht.
            [project] Das Tageslimit von { $limit } für dieses Projekt ist aufgebraucht.
           *[alfonso] Das Tageslimit von { $limit } für diesen Fonso ist aufgebraucht.
        }
       *[month] { $scope ->
            [overall] Dein Monatslimit von { $limit } ist aufgebraucht.
            [sign_in] Das Monatslimit von { $limit } für diese Anmeldung ist aufgebraucht.
            [project] Das Monatslimit von { $limit } für dieses Projekt ist aufgebraucht.
           *[alfonso] Das Monatslimit von { $limit } für diesen Fonso ist aufgebraucht.
        }
    }
make_for = „{ $output }“ für { $amount } erstellen?
make_images = { $count ->
        [one] { $count } Bild erstellen?
       *[other] { $count } Bilder erstellen?
    }
make_music = { $count ->
        [one] { $count } Musikstück erstellen?
       *[other] { $count } Musikstücke erstellen?
    }
make_output = „{ $output }“ erstellen?
make_speech = Den Text in Sprache umwandeln?
make_transcript = Aufschreiben, was in der Aufnahme gesagt wird?
make_videos = { $count ->
        [one] { $count } Video erstellen?
       *[other] { $count } Videos erstellen?
    }
media_allowance = { $kind ->
        [media] { $media_scope ->
            [overall] Medienbudget insgesamt
            [project] Medienbudget des Projekts
            [alfonso] Medienbudget des Fonsos
           *[workspace] Medienbudget des Arbeitsbereichs
        }
        [image] { $media_scope ->
            [overall] Bilderbudget insgesamt
            [project] Bilderbudget des Projekts
            [alfonso] Bilderbudget des Fonsos
           *[workspace] Bilderbudget des Arbeitsbereichs
        }
        [video] { $media_scope ->
            [overall] Videobudget insgesamt
            [project] Videobudget des Projekts
            [alfonso] Videobudget des Fonsos
           *[workspace] Videobudget des Arbeitsbereichs
        }
        [speech] { $media_scope ->
            [overall] Sprachausgabe-Budget insgesamt
            [project] Sprachausgabe-Budget des Projekts
            [alfonso] Sprachausgabe-Budget des Fonsos
           *[workspace] Sprachausgabe-Budget des Arbeitsbereichs
        }
        [transcription] { $media_scope ->
            [overall] Transkriptionsbudget insgesamt
            [project] Transkriptionsbudget des Projekts
            [alfonso] Transkriptionsbudget des Fonsos
           *[workspace] Transkriptionsbudget des Arbeitsbereichs
        }
       *[music] { $media_scope ->
            [overall] Musikbudget insgesamt
            [project] Musikbudget des Projekts
            [alfonso] Musikbudget des Fonsos
           *[workspace] Musikbudget des Arbeitsbereichs
        }
    }
media_balance = Limit { $limit }; übrig { $left }
media_cost = Geschätzt { $estimate }; vorgesehene Reservierung: { $reserve }
media_length = { $duration }
media_limit = { $period ->
        [day] { $scope ->
            [overall] Tageslimit insgesamt
            [sign_in] Tageslimit der Anmeldung
            [project] Tageslimit des Projekts
           *[alfonso] Tageslimit des Fonsos
        }
       *[month] { $scope ->
            [overall] Monatslimit insgesamt
            [sign_in] Monatslimit der Anmeldung
            [project] Monatslimit des Projekts
           *[alfonso] Monatslimit des Fonsos
        }
    }
media_reservation = Geschätzte Kosten: { $estimate }. Dafür sollen { $reserve } reserviert werden.
media_size = { $width } × { $height }
media_title = Ausgaben für Medien erlauben?
model = Modell
monthly_limit = Monatslimit
music_pieces = { $count ->
        [one] { $count } Musikstück
       *[other] { $count } Musikstücke
    }
need_approval = Warum eine Genehmigung nötig ist
no_allowance = Es ist kein Medienbudget festgelegt.
not_known = Nicht bekannt
other_limit = { $period ->
        [day] { $scope ->
            [overall] Tageslimit insgesamt
            [sign_in] Tageslimit der Anmeldung
            [project] Tageslimit des Projekts
           *[alfonso] Tageslimit des Fonsos
        }
       *[month] { $scope ->
            [overall] Monatslimit insgesamt
            [sign_in] Monatslimit der Anmeldung
            [project] Monatslimit des Projekts
           *[alfonso] Monatslimit des Fonsos
        }
    }
output = Ergebnis
paid_month = Diesen Monat bezahlt
paid_today = Heute bezahlt
pending_price = Geschätzt, Preis steht noch aus
price = Preis
price_unknown = Der Preis dieser Anfrage ist nicht bekannt.
provider = Anbieter
request_cost = Diese Anfrage könnte { $amount } kosten.
request_title = Darf diese Anfrage ein Ausgabenlimit überschreiten?
reserved = Reserviert
restored_reservation = Zusammen mit der früheren Reservierung für diese Arbeit würde die Gesamtsumme um { $amount } steigen.
resume_search = Falls der Fonso nicht mehr darauf wartet, läuft die Suche erst, wenn er sie wieder aufnimmt.
rule_asks = Eine Medienregel verlangt eine Genehmigung.
run_above_limit = { $period ->
        [day] Darf dieser Durchlauf das Limit heute um bis zu { $extra } überschreiten?
       *[month] Darf dieser Durchlauf das Limit diesen Monat um bis zu { $extra } überschreiten?
    }
run_above_total = { $period ->
        [day] Darf dieser Durchlauf die aktuelle Gesamtsumme von { $total } heute um bis zu { $extra } erhöhen?
       *[month] Darf dieser Durchlauf die aktuelle Gesamtsumme von { $total } diesen Monat um bis zu { $extra } erhöhen?
    }
run_from_total = Darf dieser Durchlauf bis zu { $extra } über die bisherigen { $total } gehen?
run_over_limit = Darf dieser Durchlauf bis zu { $extra } über das Limit gehen?
run_title = Bis zu { $extra } extra für diesen Durchlauf erlauben?
search_resume = Andernfalls muss dieses Programm dieselbe Suche wieder aufnehmen.
search_waiting = „Einmal erlauben“ startet diese Suche, falls das Programm, das sie angefordert hat, noch darauf wartet.
speech_clips = { $count ->
        [one] { $count } Sprachclip
       *[other] { $count } Sprachclips
    }
spending_limit = Ausgabenlimit
spoken_characters = { $count } Zeichen
step_above_limit = { $period ->
        [day] Nur diesen Schritt erlauben, auch wenn er das Limit heute um { $extra } überschreitet?
       *[month] Nur diesen Schritt erlauben, auch wenn er das Limit diesen Monat um { $extra } überschreitet?
    }
step_above_total = { $period ->
        [day] Nur diesen Schritt erlauben, auch wenn er die aktuelle Gesamtsumme von { $total } heute um { $extra } erhöht?
       *[month] Nur diesen Schritt erlauben, auch wenn er die aktuelle Gesamtsumme von { $total } diesen Monat um { $extra } erhöht?
    }
step_cost = Der nächste Schritt könnte { $amount } kosten.
step_from_total = Darf dieser Schritt bis zu { $extra } über die bisherigen { $total } gehen?
step_over_limit = Darf dieser Schritt bis zu { $extra } über das Limit gehen?
step_title = { $extra } extra für diesen Schritt erlauben?
tracker = { -spending-tracker }
transcripts = { $count ->
        [one] { $count } Transkript
       *[other] { $count } Transkripte
    }
videos = { $count ->
        [one] { $count } Video
       *[other] { $count } Videos
    }
