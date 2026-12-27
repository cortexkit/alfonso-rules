folder_unreadable = Die Daten dieses Teils wurden aus der Sicherung geholt, aber diese Kopie lässt sich nicht lesen. Deshalb wurden seine Daten auf dem Computer nicht ersetzt.
    .help = Starte die Wiederherstellung deiner Daten noch einmal. Dann werden sie neu aus der Sicherung geholt.
here_unreadable = { $computer ->
        [here] Auf diesem Computer sind schon Daten dieses Teils, aber sie lassen sich nicht lesen. Deshalb wurden sie nicht ersetzt.
        [unnamed] Auf dem Computer sind schon Daten dieses Teils, aber sie lassen sich nicht lesen. Deshalb wurden sie nicht ersetzt.
       *[other] Auf { $computer } sind schon Daten dieses Teils, aber sie lassen sich nicht lesen. Deshalb wurden sie nicht ersetzt.
    }
    .help = Lass { -cortexkit } sich selbst prüfen, um herauszufinden, woran es liegt.
in_use = Die Daten dieses Teils sind noch in Gebrauch, deshalb wurden sie nicht ersetzt.
    .help = Versuch es gleich noch einmal.
no_destination = { -cortexkit } weiß nicht, wohin die Daten dieses Teils aus der Sicherung gehören, deshalb wurde von diesem Teil nichts ersetzt. Der Fehler liegt bei uns, nicht bei dir.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
no_room = Für die Daten dieses Teils aus der Sicherung ist nicht genug Speicherplatz frei.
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
        [here] Auf diesem Computer hat sich etwas geändert, seit du bestätigt hast, was gelöscht wird. Deshalb wurden die Daten dieses Teils nicht gelöscht.
        [unnamed] Auf dem Computer hat sich etwas geändert, seit du bestätigt hast, was gelöscht wird. Deshalb wurden die Daten dieses Teils nicht gelöscht.
       *[other] Auf { $computer } hat sich etwas geändert, seit du bestätigt hast, was gelöscht wird. Deshalb wurden die Daten dieses Teils nicht gelöscht.
    }
    .help = Sieh dir an, was jetzt gelöscht würde, und bestätige es noch einmal, wenn du nichts davon brauchst.
run_unknown = { -cortexkit } findet die Wiederherstellung nicht, zu der dieser Schritt gehört, deshalb wurde von diesem Teil nichts ersetzt. Der Fehler liegt bei uns, nicht bei dir.
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
undelivered = { $computer ->
        [here] { $module ->
            [missing] { $to_computer ->
                [missing] Auf diesem Computer wartet noch etwas, das zu einem anderen Teil von { -cortexkit } oder auf einen anderen Computer soll. Damit es nicht verloren geht, wurde nichts ersetzt.
                [unnamed] Auf diesem Computer wartet noch etwas, das auf einen anderen Computer soll. Damit es nicht verloren geht, wurde nichts ersetzt.
               *[other] Auf diesem Computer wartet noch etwas, das auf { $to_computer } soll. Damit es nicht verloren geht, wurde nichts ersetzt.
            }
           *[other] Auf diesem Computer wartet noch etwas, das zu „{ $module }“ soll. Damit es nicht verloren geht, wurde nichts ersetzt.
        }
        [unnamed] { $module ->
            [missing] { $to_computer ->
                [missing] Auf dem Computer wartet noch etwas, das zu einem anderen Teil von { -cortexkit } oder auf einen anderen Computer soll. Damit es nicht verloren geht, wurde nichts ersetzt.
                [unnamed] Auf dem Computer wartet noch etwas, das auf einen anderen Computer soll. Damit es nicht verloren geht, wurde nichts ersetzt.
               *[other] Auf dem Computer wartet noch etwas, das auf { $to_computer } soll. Damit es nicht verloren geht, wurde nichts ersetzt.
            }
           *[other] Auf dem Computer wartet noch etwas, das zu „{ $module }“ soll. Damit es nicht verloren geht, wurde nichts ersetzt.
        }
       *[other] { $module ->
            [missing] { $to_computer ->
                [missing] Auf { $computer } wartet noch etwas, das zu einem anderen Teil von { -cortexkit } oder auf einen anderen Computer soll. Damit es nicht verloren geht, wurde nichts ersetzt.
                [unnamed] Auf { $computer } wartet noch etwas, das auf einen anderen Computer soll. Damit es nicht verloren geht, wurde nichts ersetzt.
               *[other] Auf { $computer } wartet noch etwas, das auf { $to_computer } soll. Damit es nicht verloren geht, wurde nichts ersetzt.
            }
           *[other] Auf { $computer } wartet noch etwas, das zu „{ $module }“ soll. Damit es nicht verloren geht, wurde nichts ersetzt.
        }
    }
    .help = Du verlierst nichts, wenn du wartest. Versuch es noch einmal, sobald es dort angekommen ist.
update_required = { $computer ->
        [here] Die Sicherung stammt von einer neueren Version von { -cortexkit } als der auf diesem Computer, deshalb lassen sich diese Daten noch nicht wiederherstellen.
        [unnamed] Die Sicherung stammt von einer neueren Version von { -cortexkit } als der auf dem Computer, deshalb lassen sich diese Daten noch nicht wiederherstellen.
       *[other] Die Sicherung stammt von einer neueren Version von { -cortexkit } als der auf { $computer }, deshalb lassen sich diese Daten noch nicht wiederherstellen.
    }
    .help = Sieh nach, ob es Updates gibt.
would_delete = { $computer ->
        [here] Auf diesem Computer sind Daten dieses Teils, die gelöscht würden, und du hast das noch nicht bestätigt. Deshalb wurden sie nicht gelöscht.
        [unnamed] Auf dem Computer sind Daten dieses Teils, die gelöscht würden, und du hast das noch nicht bestätigt. Deshalb wurden sie nicht gelöscht.
       *[other] Auf { $computer } sind Daten dieses Teils, die gelöscht würden, und du hast das noch nicht bestätigt. Deshalb wurden sie nicht gelöscht.
    }
    .help = Sieh dir an, was gelöscht würde, und bestätige es, wenn du nichts mehr davon brauchst.
