plan_used_up = { $window ->
        [missing] { $provider ->
                [missing] Das Limit deines Abos ist aufgebraucht.
               *[other] Das Limit deines Abos für { $provider } ist vorerst aufgebraucht.
            }
        [five_hour] { $provider ->
                [missing] Dein Fünf-Stunden-Limit ist aufgebraucht.
               *[other] Dein Fünf-Stunden-Limit für { $provider } ist aufgebraucht.
            }
        [seven_day] { $provider ->
                [missing] Dein Wochenlimit ist aufgebraucht.
               *[other] Dein Wochenlimit für { $provider } ist aufgebraucht.
            }
        [monthly] { $provider ->
                [missing] Dein Monatslimit ist aufgebraucht.
               *[other] Dein Monatslimit für { $provider } ist aufgebraucht.
            }
       *[other] { $provider ->
                [missing] Das Limit deines Abos ist aufgebraucht.
               *[other] Das Limit deines Abos für { $provider } ist vorerst aufgebraucht.
            }
    }
    .help = { $until ->
        [missing] Warte, bis das Limit zurückgesetzt wird, oder wähle ein Modell aus einem anderen Abo.
       *[other] Ab { $until } kannst du es wieder nutzen. Bis dahin kannst du ein Modell aus einem anderen Abo wählen.
    }
waits_for_plan = { $provider ->
        [missing] Das Limit deines Abos ist aufgebraucht. Das geht von selbst weiter, sobald das Limit zurückgesetzt ist.
       *[other] Das Limit deines Abos für { $provider } ist aufgebraucht. Das geht von selbst weiter, sobald das Limit zurückgesetzt ist.
    }
    .help = { $until ->
        [missing] Du kannst auch ein Modell aus einem anderen Abo wählen.
       *[other] Das Limit wird zu diesem Zeitpunkt zurückgesetzt: { $until }. Du kannst auch ein Modell aus einem anderen Abo wählen.
    }
sign_in_ended = { $provider ->
        [missing] Die Anmeldung für dieses Modell gilt nicht mehr.
       *[other] Deine Anmeldung für { $provider } gilt nicht mehr.
    }
    .help = Melde dich neu an.
waits_for_sign_in = { $provider ->
        [missing] Die Anmeldung für dieses Modell gilt nicht mehr. Das geht von selbst weiter, sobald du dich neu angemeldet hast.
       *[other] Deine Anmeldung für { $provider } gilt nicht mehr. Das geht von selbst weiter, sobald du dich neu angemeldet hast.
    }
key_refused = { $company ->
        [missing] Der Schlüssel für dieses Modell wird nicht akzeptiert.
       *[other] { $company } akzeptiert deinen Schlüssel nicht.
    }
    .help = Speichere einen neuen Schlüssel.
no_sign_in = Für { $provider } gibt es weder eine Anmeldung noch einen Schlüssel.
    .help = Füge eins davon hinzu oder wähle ein Modell, für das du schon angemeldet bist.
credit_used_up = { $company ->
        [missing] Das Guthaben dieses Schlüssels ist aufgebraucht.
       *[other] Dein Guthaben bei { $company } ist aufgebraucht.
    }
    .help = { $company ->
        [missing] Lade es auf oder wähle ein anderes Modell.
       *[other] Lade es dort auf oder wähle ein anderes Modell.
    }
access_ended = { $company ->
        [missing] Dieses Konto darf das Modell nicht mehr verwenden.
       *[other] { $company } hat diesem Konto den Zugang entzogen.
    }
    .help = { $company ->
        [missing] Das kann nur der Anbieter dieses Modells ändern. Wähle so lange ein anderes Modell.
       *[other] Das kann nur { $company } ändern. Wähle so lange ein anderes Modell.
    }
places_taken = Von diesem Modell laufen gerade zu viele Antworten gleichzeitig, deshalb konnte diese nicht starten.
    .help = Versuch es noch einmal, wenn eine davon fertig ist.
waits_for_place = Von diesem Modell laufen gerade zu viele Antworten gleichzeitig. Das geht von selbst weiter, sobald ein Platz frei ist.
no_account_yet = Für diese Antwort wurde nicht rechtzeitig ein Konto gefunden.
    .help = Versuch es gleich noch einmal.
waits_for_account = Noch ist kein Konto frei. Das geht von selbst weiter, sobald es eines gibt.
no_account_fits = { $provider ->
        [missing] Keines deiner Konten kann dieses Modell verwenden.
       *[other] Keines deiner Konten für { $provider } kann dieses Modell verwenden.
    }
    .help = Wähle ein anderes Modell oder füge ein Konto hinzu, das dieses Modell hat.
spending_limit = Dein Ausgabenlimit ist erreicht.
    .help = { $until ->
        [missing] Erhöhe das Limit oder warte, bis es zurückgesetzt wird.
       *[other] Erhöhe das Limit oder warte, bis es zurückgesetzt wird: { $until }.
    }
spending_approval_pending = Die Anfrage wartet auf deine Antwort zum Ausgabenlimit.
spending_placement_changed = Nach der Prüfung des Ausgabenlimits hat sich der Preis oder der Schlüssel geändert, deshalb wurde nichts gesendet.
    .help = Sende deine Nachricht noch einmal. Das Limit wird dann neu geprüft.
spending_check_away = Das kostet Geld, und „{ -spending-tracker }“ antwortet nicht, deshalb wurde noch nichts gesendet. Es wird automatisch noch einmal versucht.

model_missing = { $computer ->
        [here] { $model } ist hier nicht verfügbar.
        [unnamed] { $model } ist auf dem Computer nicht verfügbar.
       *[other] { $model } ist auf { $computer } nicht verfügbar.
    }
    .help = Wähle ein anderes Modell.
model_retired = { $company ->
        [missing] { $model } wird nicht mehr angeboten.
       *[other] { $company } bietet { $model } nicht mehr an.
    }
    .help = Wähle ein anderes Modell.
model_list_waits = Die Liste der Modelle kann gerade nicht geprüft werden, deshalb startet nichts Neues. Das geht von selbst weiter.
model_list_changed = Die Liste der Modelle wurde ersetzt, während diese Antwort entstand. Deshalb wurde die Antwort beendet.
    .help = Frag noch einmal.
spending_unsettled = „{ -spending-tracker }“ rechnet deine bisherigen Ausgaben noch zusammen. Deshalb können deine Limits noch nicht geprüft werden.
    .help = Versuche es in einer Minute erneut.
replaced_send_unproven = Es ist unklar, ob die erste Nachricht das Modell erreicht hat. Sie wird nicht automatisch erneut gesendet.
    .help = Sieh im Chat nach. Wenn dort keine Antwort steht, sende die Nachricht erneut.
selection_changed = Das Modell wurde vor dem Senden erneut gewechselt. Die Nachricht wurde nicht gesendet.
    .help = Sende die Nachricht erneut, um das jetzt ausgewählte Modell zu verwenden.
speed_not_available = { $model ->
        [missing] Dieses Modell gibt es nicht mit der gewählten Geschwindigkeit.
       *[other] { $model } gibt es nicht mit der gewählten Geschwindigkeit.
    }
    .help = Wähle eine andere Geschwindigkeit.
effort_not_available = { $model ->
        [missing] Dieses Modell gibt es nicht mit dem gewählten Denkaufwand.
       *[other] { $model } gibt es nicht mit dem gewählten Denkaufwand.
    }
    .help = Wähle einen anderen Denkaufwand.
provider_busy = { $company ->
        [missing] Der Anbieter dieses Modells hat im Moment zu viele Anfragen.
       *[other] { $company } hat im Moment zu viele Anfragen.
    }
    .help = Versuch es in ein paar Minuten noch einmal oder wähle ein anderes Modell.
provider_has_a_fault = { $company ->
        [missing] Der Anbieter dieses Modells hat ein Problem.
       *[other] { $company } hat ein Problem.
    }
    .help = Versuch es später noch einmal oder wähle ein anderes Modell.
provider_silent = { $company ->
        [missing] Das Modell hat zu lange für eine Antwort gebraucht.
       *[other] { $company } hat zu lange für eine Antwort gebraucht.
    }
    .help = Versuch es noch einmal oder wähle ein anderes Modell.
provider_unreachable = { $company ->
        [missing] Der Anbieter dieses Modells ist nicht erreichbar.
       *[other] { $company } ist nicht erreichbar.
    }
    .help = { $computer ->
        [here] Prüfe die Internetverbindung dieses Computers.
        [unnamed] Prüfe die Internetverbindung des Computers.
       *[other] Prüfe die Internetverbindung von { $computer }.
    }
no_network = { $computer ->
        [here] Dieser Computer hat keine Internetverbindung. Das geht von selbst weiter, sobald sie wieder da ist.
        [unnamed] Der Computer hat keine Internetverbindung. Das geht von selbst weiter, sobald sie wieder da ist.
       *[other] { $computer } hat keine Internetverbindung. Das geht von selbst weiter, sobald sie wieder da ist.
    }
provider_refused = { $company ->
        [missing] Der Anbieter dieses Modells hat die Anfrage abgelehnt.
       *[other] { $company } hat die Anfrage abgelehnt.
    }
    .help = Versuch es noch einmal oder wähle ein anderes Modell.
content_refused = { $about ->
        [missing] { $company ->
                [missing] Die Regeln für dieses Modell haben die Antwort gestoppt.
               *[other] Die Regeln von { $company } haben die Antwort gestoppt.
            }
        [security] { $company ->
                [missing] Die Regeln für dieses Modell zur Computersicherheit haben die Antwort gestoppt.
               *[other] Die Regeln von { $company } zur Computersicherheit haben die Antwort gestoppt.
            }
        [biology] { $company ->
                [missing] Die Regeln für dieses Modell zur Biologie haben die Antwort gestoppt.
               *[other] Die Regeln von { $company } zur Biologie haben die Antwort gestoppt.
            }
       *[other] { $company ->
                [missing] Die Regeln für dieses Modell haben die Antwort gestoppt.
               *[other] Die Regeln von { $company } haben die Antwort gestoppt.
            }
    }
    .help = Formuliere es anders oder wähle ein anderes Modell.

chat_too_long = { $model ->
        [missing] Dieser Chat ist zu lang für das Modell.
       *[other] Dieser Chat ist zu lang für { $model }.
    }
    .help = Wähle ein Modell, das mehr lesen kann, oder beginne einen neuen Chat.
chat_at_its_ceiling = Dieser Chat hat die Länge erreicht, die für ihn festgelegt ist.
    .help = Beginne einen neuen Chat.
answer_too_long = Die Antwort hat ihre größte erlaubte Länge erreicht und bricht deshalb ab.
    .help = Bitte um die Fortsetzung.
too_much_attached = { $limit ->
        [missing] Für eine einzige Anfrage sind das zu viele Bilder oder Dateien.
        [one] Das Modell nimmt nur ein Bild oder eine Datei auf einmal an.
       *[other] Für eine einzige Anfrage sind das zu viele Bilder oder Dateien. Das Modell nimmt höchstens { $limit } auf einmal an.
    }
    .help = Sende weniger oder beginne einen neuen Chat.
file_kind_not_read = { $kind ->
        [missing] Dieses Modell kann diese Art von Datei nicht lesen.
        [picture] Dieses Modell kann keine Bilder lesen.
        [pdf] Dieses Modell kann keine PDFs lesen.
        [sound] Dieses Modell kann keine Aufnahmen anhören.
        [video] Dieses Modell kann keine Videos ansehen.
       *[other] Dieses Modell kann diese Art von Datei nicht lesen.
    }
    .help = Wähle ein anderes Modell oder sende die Nachricht ohne die Datei.
file_too_large = { $limit ->
        [missing] { $size ->
                [missing] Diese Datei ist zu groß.
               *[other] Diese Datei ist zu groß. Sie ist { $size } groß.
            }
       *[other] { $size ->
                [missing] Diese Datei ist zu groß. Du kannst höchstens { $limit } senden.
               *[other] Diese Datei ist { $size } groß. Du kannst höchstens { $limit } senden.
            }
    }
    .help = Sende eine kleinere.
file_unreadable = Eine Datei in diesem Chat kann nicht mehr gelesen werden.
    .help = Sende die Datei noch einmal.
message_too_long = { $limit ->
        [missing] Diese Nachricht ist zu lang.
       *[other] Diese Nachricht ist zu lang. Du kannst höchstens { $limit } senden.
    }
    .help = Sende eine kürzere oder schreib den Text in eine Datei.

chat_moving = Dieser Chat wird gerade verschoben.
    .help = Sende deine Nachricht noch einmal, sobald der Chat verschoben ist.
chat_elsewhere = { $place ->
        [missing] Dieser Chat läuft jetzt auf einem anderen deiner Computer.
        [unnamed] Dieser Chat läuft jetzt auf einem anderen deiner Computer.
       *[other] Dieser Chat läuft jetzt auf { $place }.
    }
chat_switched = { $program ->
        [missing] Dieser Chat läuft jetzt in einem anderen Programm.
       *[other] Dieser Chat läuft jetzt in { $program }.
    }
    .help = Öffne ihn noch einmal, um die neuesten Nachrichten zu sehen.
chat_deleted = Dieser Chat wird nicht mehr aufbewahrt.
message_expired = Diese Nachricht hat länger gewartet als erlaubt, deshalb wurde sie nicht gesendet.
chat_on_hold = Dieser Chat ist angehalten. Deine Nachricht wartet, bis er wieder läuft.
chat_at_work = In diesem Chat wird gerade gearbeitet. Was du möchtest, ist erst möglich, wenn er ruht.
    .help = Warte auf die Antwort oder stoppe sie.
chat_without_fonso = { $computer ->
        [here] Auf diesem Computer kümmert sich niemand um diesen Chat.
        [unnamed] Auf dem Computer kümmert sich niemand um diesen Chat.
       *[other] Auf { $computer } kümmert sich niemand um diesen Chat.
    }
    .help = Übergib ihn zuerst einem Fonso.
folder_missing = Der Ordner des Projekts ist nicht da: { $folder }.
    .help = Leg ihn zurück, schließ das Laufwerk an, auf dem er liegt, oder wähle einen anderen Ordner.
message_withdrawn = Diese Nachricht wurde zurückgenommen, bevor sie gelesen wurde.
message_already_started = Diese Nachricht lässt sich nicht mehr ändern. Sie wurde schon beantwortet oder ist unterwegs.
message_not_delivered = { $program ->
        [missing] Diese Nachricht hat das Modell nicht erreicht.
       *[other] Diese Nachricht hat { $program } nicht erreicht.
    }
    .help = Sende sie noch einmal.
message_uncertain = Es ist nicht sicher, ob diese Nachricht angekommen ist. Sie wird nicht automatisch noch einmal gesendet.
    .help = Sieh im Chat nach, bevor du sie noch einmal sendest.

program_not_there = { $computer ->
        [here] Das Programm für diesen Chat, { $program }, ist auf diesem Computer nicht installiert.
        [unnamed] Das Programm für diesen Chat, { $program }, ist auf dem Computer nicht installiert.
       *[other] Das Programm für diesen Chat, { $program }, ist auf { $computer } nicht installiert.
    }
    .help = Installiere es und sende deine Nachricht dann noch einmal.
program_off = Das Programm für diesen Chat, { $program }, ist ausgeschaltet.
    .help = Schalte es ein und sende deine Nachricht dann noch einmal.
program_not_allowed = Nach den Regeln deiner Firma darf { $program } für diesen Chat nicht laufen.
    .help = Frag die Person, die den Computer verwaltet, oder beginne einen Chat in einem anderen Programm.
program_broken = Das Programm für diesen Chat, { $program }, startet nicht.
    .help = Lass { -cortexkit } sich selbst prüfen. Es sagt dir, was nicht stimmt.
program_starting = { $program ->
        [missing] Das Programm, in dem dieser Chat läuft, startet gerade. Das geht von selbst weiter.
       *[other] { $program } startet gerade. Das geht von selbst weiter.
    }
program_ended = { $program ->
        [missing] Das Programm, in dem dieser Chat läuft, wurde mitten in der Antwort beendet.
       *[other] { $program } wurde mitten in der Antwort beendet.
    }
    .help = Sieh dir an, was schon da ist, und bitte dann um die Fortsetzung.
part_not_answering = „{ $part }“ antwortet nicht, wird für diesen Chat aber gebraucht.
    .help = Versuch es gleich noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
part_refused = „{ $part }“ hat etwas abgelehnt, das dieser Chat braucht.
    .help = Versuch es gleich noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
memory_unavailable = Die früheren Nachrichten dieses Chats konnten nicht für die Antwort vorbereitet werden, deshalb wurde sie beendet.
    .help = Versuch es gleich noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
restarting = { -cortexkit } startet gerade neu. Das geht von selbst weiter, sobald der Neustart fertig ist.
cut_by_restart = Ein Neustart hat diese Antwort unterbrochen, und sie konnte nicht fortgesetzt werden.
    .help = Sieh dir an, was schon da ist, und bitte dann um die Fortsetzung.
repeats_itself = { $tool ->
        [missing] Das Modell hat immer wieder denselben Schritt gemacht, deshalb wurde die Antwort gestoppt.
       *[other] Das Modell hat { $tool } immer wieder auf dieselbe Weise verwendet, deshalb wurde die Antwort gestoppt.
    }
    .help = Sag mit anderen Worten, was du möchtest.
steps_used_up = { $limit ->
        [missing] Die Antwort hat die Zahl der Schritte erreicht, die für sie festgelegt ist.
        [one] Für die Antwort ist nur ein Schritt festgelegt, und der ist gemacht.
       *[other] Die Antwort hat die { $limit } Schritte erreicht, die für sie festgelegt sind.
    }
    .help = Bitte um die Fortsetzung.
time_used_up = Die Antwort hat die Zeit aufgebraucht, die für sie festgelegt ist.
    .help = Bitte um die Fortsetzung.
stop_not_finished = { $chats ->
        [missing] Noch konnte nicht alles gestoppt werden.
        [one] Ein Chat konnte noch nicht gestoppt werden.
       *[other] { $chats } Chats konnten noch nicht gestoppt werden.
    }
    .help = Drück noch einmal auf „Stoppen“.
stop_too_old = Seit du auf „Stoppen“ gedrückt hast, hat etwas Neueres begonnen. Das läuft weiter.
    .help = Drück noch einmal auf „Stoppen“, um auch das zu beenden.
work_ended = Die Arbeit, zu der das gehörte, ist beendet. Deshalb wurde auch das beendet.
tool_not_run = { $tool ->
        [missing] Das Werkzeug wurde nicht verwendet.
       *[other] { $tool } wurde nicht verwendet.
    }
tool_uncertain = { $tool ->
        [missing] Es ist nicht sicher, ob das Werkzeug seine Arbeit getan hat.
       *[other] Es ist nicht sicher, ob das Werkzeug { $tool } die Aufgabe erledigt hat.
    }
    .help = Sieh dir das Ergebnis an, bevor das noch einmal gemacht wird.
newer_part_needed = { $part ->
        [missing] Ein Teil von { -cortexkit } ist dafür zu alt.
       *[other] „{ $part }“ ist dafür zu alt.
    }
    .help = Installiere die Updates.
runner_fault = In { -cortexkit } ist etwas schiefgegangen.
    .help = Versuch es noch einmal. Falls es wieder passiert, lass { -cortexkit } sich selbst prüfen.
