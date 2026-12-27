not_checked_elsewhere = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } liegt in einem anderen Ordner, deshalb wurde sie nicht geprüft.
       *[other] Die Datenbank von „{ $module }“ liegt in einem anderen Ordner, deshalb wurde sie nicht geprüft.
    }
    .help = Falls sie geprüft werden soll, stopp den Teil und verschieb die Datenbank zurück in seinen eigenen Ordner.
not_checked_in_use = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } war gerade in Gebrauch, deshalb wurde sie nicht geprüft.
       *[other] Die Datenbank von „{ $module }“ war gerade in Gebrauch, deshalb wurde sie nicht geprüft.
    }
    .help = Das ist normal, solange der Teil läuft. Falls die Datenbank geprüft werden soll, stopp den Teil und lass { -cortexkit } sich noch einmal selbst prüfen.
not_checked_maybe_in_use = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } war vielleicht gerade in Gebrauch, deshalb wurde sie nicht geprüft.
       *[other] Die Datenbank von „{ $module }“ war vielleicht gerade in Gebrauch, deshalb wurde sie nicht geprüft.
    }
    .help = Falls sie geprüft werden soll, stopp den Teil und lass { -cortexkit } sich noch einmal selbst prüfen.
not_checked_needs_start = { $module ->
        [missing] Die Datenbank eines Teils von { -cortexkit } lässt sich erst prüfen, wenn dieser Teil noch einmal gestartet wurde.
       *[other] Die Datenbank von „{ $module }“ lässt sich erst prüfen, wenn „{ $module }“ noch einmal gestartet wurde.
    }
    .help = Starte den Teil und stopp ihn wieder. Lass { -cortexkit } sich danach noch einmal selbst prüfen.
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
    .help = Stopp den Teil und lass { -cortexkit } sich noch einmal selbst prüfen. Falls das nicht hilft, schick einen Diagnosebericht, damit sich die Ursache finden lässt.
