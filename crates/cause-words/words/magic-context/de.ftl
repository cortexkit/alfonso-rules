memories_unreadable = Die Gedächtniseinträge lassen sich im Moment nicht lesen.
    .help = Versuch es gleich noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
chats_unreadable = Die Angaben zu diesem Chat lassen sich im Moment nicht lesen.
    .help = Versuch es gleich noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
search_unreadable = Die Nachrichten in diesem Chat lassen sich im Moment nicht durchsuchen.
    .help = Versuch es gleich noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
messages_lost = Einige ältere Nachrichten in diesem Chat lassen sich nicht durchsuchen, weil ihre gespeicherte Kopie nicht lesbar ist.
chat_ready_with_next_message = Das erscheint erst nach der nächsten Nachricht im Chat.
    .help = Schick eine Nachricht im Chat, um das zu sehen.
chat_not_started = Das erscheint erst nach der nächsten Antwort im Chat.
    .help = Schick eine Nachricht im Chat, um das zu sehen.
project_without_chats = { $project ->
        [missing] In diesem Projekt hat noch kein Chat „{ -context-and-memory-manager }“ verwendet.
        [unnamed] In diesem Projekt hat noch kein Chat „{ -context-and-memory-manager }“ verwendet.
       *[other] In { $project } hat noch kein Chat „{ -context-and-memory-manager }“ verwendet.
    }
memory_gone = Diesen Gedächtniseintrag gibt es nicht mehr.
summary_gone = Diese Zusammenfassung gibt es nicht mehr.
chat_unknown = „{ -context-and-memory-manager }“ kennt diesen Chat nicht.
    .help = Der Chat selbst ist davon nicht betroffen.
chat_not_unique = Zwei Chats haben dieselbe ID, deshalb lässt sich keiner von beiden anzeigen. Der Fehler liegt bei uns, und du kannst nichts daran ändern.
    .help = Deine Chats funktionieren wie bisher.
head_changed_meanwhile = Der Kontext dieses Chats hat sich inzwischen geändert.
    .help = Öffne ihn noch einmal, um den aktuellen Stand zu sehen.
answer_too_large = Das ist zu groß, um es anzuzeigen.
chat_being_deleted = Dieser Chat wird gerade gelöscht.
function_unknown = Die laufende Version von „{ -context-and-memory-manager }“ kann das noch nicht.
    .help = Aktualisiere „{ -context-and-memory-manager }“.
store_unreadable = { $computer ->
        [here] „{ -context-and-memory-manager }“ konnte seine Daten in der Sicherung nicht lesen, deshalb bleibt hier alles, wie es vorher war.
        [unnamed] „{ -context-and-memory-manager }“ konnte seine Daten in der Sicherung nicht lesen, deshalb bleibt auf dem Computer alles, wie es vorher war.
       *[other] „{ -context-and-memory-manager }“ konnte seine Daten in der Sicherung nicht lesen, deshalb bleibt auf { $computer } alles, wie es vorher war.
    }
    .help = Versuch es mit einer anderen Sicherung.
kept_not_written = { $computer ->
        [here] „{ -context-and-memory-manager }“ konnte nicht zur Sicherung hinzufügen, was du auf diesem Computer gemacht hast, deshalb bleibt hier alles, wie es vorher war.
        [unnamed] „{ -context-and-memory-manager }“ konnte nicht zur Sicherung hinzufügen, was du auf dem Computer gemacht hast, deshalb bleibt dort alles, wie es vorher war.
       *[other] „{ -context-and-memory-manager }“ konnte nicht zur Sicherung hinzufügen, was du auf { $computer } gemacht hast, deshalb bleibt dort alles, wie es vorher war.
    }
    .help = Versuch es noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
fonso_not_made_here = { $computer ->
        [here] Ein Fonso, der jetzt auf diesem Computer lebt, würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
        [unnamed] Ein Fonso, der jetzt auf dem Computer lebt, würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
       *[other] Ein Fonso, der jetzt auf { $computer } lebt, würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
    }
    .help = Stell die Sicherung auf einem anderen Computer wieder her, oder verschiebe diesen Fonso zuerst auf einen anderen Computer.
summary_without_model = Im Moment kann kein KI-Modell diesen Chat zusammenfassen.
summary_approval_changed = Nach der Prüfung deines Ausgabenlimits hat sich der Preis oder das Konto für die Zusammenfassung dieses Chats geändert.
    .help = Vor der nächsten Zusammenfassung wird das Limit noch einmal geprüft.
summary_totals_missing = Die Zusammenfassungen dieses Chats warten, weil die Ausgaben auf deinen anderen Computern nicht geprüft werden konnten.
    .help = Alle paar Minuten wird es noch einmal versucht.
database_damaged = { $computer ->
        [here] Eine Datenbank der „{ -context-and-memory-manager }“ ist beschädigt. Deshalb lässt sich auf diesem Computer kein Chat fortsetzen.
        [unnamed] Eine Datenbank der „{ -context-and-memory-manager }“ ist beschädigt. Deshalb lässt sich auf dem Computer kein Chat fortsetzen.
       *[other] Eine Datenbank der „{ -context-and-memory-manager }“ ist beschädigt. Deshalb lässt sich auf { $computer } kein Chat fortsetzen.
    }
    .help = Wähle eine Sicherung aus. Falls du keine hast, schick einen Diagnosebericht. Lösch die Datei nicht, denn ihr Inhalt lässt sich vielleicht noch retten.
database_missing = { $computer ->
        [here] Die Datenbank mit deinen Gedächtniseinträgen, Notizen und Zusammenfassungen (mc.db) wurde nicht gefunden. Deshalb lässt sich auf diesem Computer kein Chat fortsetzen.
        [unnamed] Die Datenbank mit deinen Gedächtniseinträgen, Notizen und Zusammenfassungen (mc.db) wurde nicht gefunden. Deshalb lässt sich auf dem Computer kein Chat fortsetzen.
       *[other] Die Datenbank mit deinen Gedächtniseinträgen, Notizen und Zusammenfassungen (mc.db) wurde nicht gefunden. Deshalb lässt sich auf { $computer } kein Chat fortsetzen.
    }
    .help = Falls du die Datei verschoben hast, leg sie wieder am ursprünglichen Speicherort ab. Andernfalls wähle eine Sicherung aus. Falls du keine hast, schick stattdessen einen Diagnosebericht.
