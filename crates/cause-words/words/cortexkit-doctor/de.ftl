not_checked_elsewhere = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } liegt in einem anderen Ordner, deshalb wurde sie nicht geprüft.
       *[other] Die Datenbank von „{ $module }“ liegt in einem anderen Ordner, deshalb wurde sie nicht geprüft.
    }
    .help = Beende { -cortexkit }, verschieb sie zurück in den eigenen Ordner dieses Teils und starte { -cortexkit } wieder. Bis dahin kann { -cortexkit } sie nicht prüfen, und ein Update, das zuerst eine Kopie davon sichern muss, bricht ab.
not_checked_in_use = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } war gerade in Gebrauch, deshalb wurde sie nicht geprüft.
       *[other] Die Datenbank von „{ $module }“ war gerade in Gebrauch, deshalb wurde sie nicht geprüft.
    }
    .help = Das ist normal, solange der Teil läuft. Um die Datenbank zu prüfen, muss { -cortexkit } diesen Teil eine Zeit lang stoppen. Du wirst vorher gefragt.
not_checked_maybe_in_use = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } ist vielleicht noch in Gebrauch, deshalb wurde sie nicht geprüft.
       *[other] Die Datenbank von „{ $module }“ ist vielleicht noch in Gebrauch, deshalb wurde sie nicht geprüft.
    }
    .help = Um die Datenbank zu prüfen, muss { -cortexkit } diesen Teil eine Zeit lang stoppen. Du wirst vorher gefragt.
not_checked_needs_start = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } lässt sich erst prüfen, wenn dieser Teil noch einmal gestartet wurde.
       *[other] Die Datenbank von „{ $module }“ lässt sich erst prüfen, wenn „{ $module }“ noch einmal gestartet wurde.
    }
    .help = Starte den Teil. Um die Datenbank danach zu prüfen, muss { -cortexkit } ihn eine Zeit lang stoppen. Du wirst vorher gefragt.
not_checked_network_disk = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } liegt auf einem Netzlaufwerk, deshalb lässt sie sich nicht prüfen.
       *[other] Die Datenbank von „{ $module }“ liegt auf einem Netzlaufwerk, deshalb lässt sie sich nicht prüfen.
    }
    .help = { $computer ->
        [here] Der Ordner von { -cortexkit } sollte auf einem eigenen Laufwerk dieses Computers liegen.
        [unnamed] Der Ordner von { -cortexkit } sollte auf einem eigenen Laufwerk des Computers liegen.
       *[other] Der Ordner von { -cortexkit } sollte auf einem eigenen Laufwerk von { $computer } liegen.
    }
not_checked_unreadable = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } konnte nicht geprüft werden. Das heißt nicht, dass damit etwas nicht stimmt.
       *[other] Die Datenbank von „{ $module }“ konnte nicht geprüft werden. Das heißt nicht, dass damit etwas nicht stimmt.
    }
    .help = Lass { -cortexkit } sich noch einmal selbst prüfen. Falls das nicht hilft, schick einen Diagnosebericht, damit sich die Ursache finden lässt.
