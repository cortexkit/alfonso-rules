folder_unreadable = Die Daten wurden aus der Sicherung geholt, aber diese Kopie lässt sich nicht lesen. Deshalb wurde nichts ersetzt.
    .help = Starte die Wiederherstellung deiner Daten noch einmal. Dann werden sie neu aus der Sicherung geholt.
here_unreadable = { $computer ->
        [here] Auf diesem Computer sind schon Daten, aber sie lassen sich nicht lesen. Deshalb wurde nichts ersetzt.
        [unnamed] Auf dem Computer sind schon Daten, aber sie lassen sich nicht lesen. Deshalb wurde nichts ersetzt.
       *[other] Auf { $computer } sind schon Daten, aber sie lassen sich nicht lesen. Deshalb wurde nichts ersetzt.
    }
    .help = Lass { -cortexkit } sich selbst prüfen, um herauszufinden, woran es liegt.
in_use = Die Daten sind noch in Gebrauch, deshalb wurde nichts ersetzt.
    .help = Versuch es gleich noch einmal.
no_destination = { -cortexkit } weiß nicht, wohin die Daten aus der Sicherung gehören, deshalb wurde nichts ersetzt. Der Fehler liegt bei uns, nicht bei dir.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
no_room = Für die Daten aus der Sicherung ist nicht genug Speicherplatz frei.
    .help = { $needs_bytes ->
        [missing] Schaff etwas Platz und versuch es dann noch einmal.
       *[other] { $free_bytes ->
            [missing] Nötig sind { $needs_bytes }. Schaff etwas Platz und versuch es dann noch einmal.
           *[other] Nötig sind { $needs_bytes }, frei sind { $free_bytes }. Schaff etwas Platz und versuch es dann noch einmal.
        }
    }
other_module = Was aus der Sicherung kam, gehört zu einem anderen Teil von { -cortexkit }, deshalb wurde es nicht verwendet. Der Fehler liegt bei uns, nicht bei dir.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
plan_changed = { $computer ->
        [here] Auf diesem Computer hat sich etwas geändert, seit du bestätigt hast, was gelöscht wird. Deshalb wurde nichts gelöscht.
        [unnamed] Auf dem Computer hat sich etwas geändert, seit du bestätigt hast, was gelöscht wird. Deshalb wurde nichts gelöscht.
       *[other] Auf { $computer } hat sich etwas geändert, seit du bestätigt hast, was gelöscht wird. Deshalb wurde nichts gelöscht.
    }
    .help = Sieh dir an, was jetzt gelöscht würde, und bestätige es noch einmal, wenn du nichts davon brauchst.
run_unknown = { -cortexkit } findet die Wiederherstellung nicht, zu der dieser Schritt gehört, deshalb wurde nichts ersetzt. Der Fehler liegt bei uns, nicht bei dir.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
undelivered = { $computer ->
        [here] Auf diesem Computer wartet noch etwas, das zu einem anderen Teil von { -cortexkit } oder auf einen anderen Computer soll. Damit es nicht verloren geht, wurde nichts ersetzt.
        [unnamed] Auf dem Computer wartet noch etwas, das zu einem anderen Teil von { -cortexkit } oder auf einen anderen Computer soll. Damit es nicht verloren geht, wurde nichts ersetzt.
       *[other] Auf { $computer } wartet noch etwas, das zu einem anderen Teil von { -cortexkit } oder auf einen anderen Computer soll. Damit es nicht verloren geht, wurde nichts ersetzt.
    }
    .help = Warte, bis es dort angekommen ist, und versuch es dann noch einmal.
update_required = { $computer ->
        [here] Die Sicherung stammt von einer neueren Version von { -cortexkit } als der auf diesem Computer, deshalb lassen sich diese Daten noch nicht wiederherstellen.
        [unnamed] Die Sicherung stammt von einer neueren Version von { -cortexkit } als der auf dem Computer, deshalb lassen sich diese Daten noch nicht wiederherstellen.
       *[other] Die Sicherung stammt von einer neueren Version von { -cortexkit } als der auf { $computer }, deshalb lassen sich diese Daten noch nicht wiederherstellen.
    }
    .help = Sieh nach, ob es Updates gibt.
would_delete = { $computer ->
        [here] Auf diesem Computer sind Daten, die gelöscht würden, und du hast das noch nicht bestätigt. Deshalb wurde nichts gelöscht.
        [unnamed] Auf dem Computer sind Daten, die gelöscht würden, und du hast das noch nicht bestätigt. Deshalb wurde nichts gelöscht.
       *[other] Auf { $computer } sind Daten, die gelöscht würden, und du hast das noch nicht bestätigt. Deshalb wurde nichts gelöscht.
    }
    .help = Sieh dir an, was gelöscht würde, und bestätige es, wenn du nichts mehr davon brauchst.
