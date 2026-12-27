app_too_old = Dafür ist eine neuere Version von Alfonso nötig.
    .help = Aktualisiere Alfonso und versuch es noch einmal.
approvals_unavailable = { $computer ->
        [here] Im Moment kann nichts genehmigt werden. Deine Berechtigungen bleiben, wie sie sind.
        [unnamed] Auf einem Computer kann im Moment nichts genehmigt werden. Deine Berechtigungen bleiben, wie sie sind.
       *[other] Auf { $computer } kann im Moment nichts genehmigt werden. Deine Berechtigungen bleiben, wie sie sind.
    }
database_open_to_others = { $folder ->
        [missing] Andere Personen mit einem Benutzerkonto auf dem Computer können die Daten von „{ -approvals }“ lesen.
       *[other] Andere Personen mit einem Benutzerkonto auf dem Computer können die Daten von „{ -approvals }“ in { $folder } lesen.
    }
    .help = Ändere die Zugriffsrechte des Ordners mit diesen Daten so, dass nur du ihn öffnen kannst.
modules_unknown = „{ -approvals }“ konnte nicht herausfinden, welche Teile von CortexKit es gibt.
    .help = Versuch es gleich noch einmal.
never_started = „{ -approvals }“ ist noch nie gestartet, deshalb gibt es nichts zu prüfen.
not_verified = Es wurde nichts geändert, weil nicht bestätigt wurde, dass du es bist.
    .help = Versuch es noch einmal.
permission_too_large = Diese Berechtigung lässt sich nicht bestätigen. Sie ist zu lang oder hat zu viele frühere ersetzt.
    .help = Widerrufe sie und erlaube es noch einmal, wenn möglich mit weniger darin.
permissions_expired = { $count ->
        [one] Eine Berechtigung für deine anderen Computer ist abgelaufen, bevor sie gesendet werden konnte.
       *[other] { $count } Berechtigungen für deine anderen Computer sind abgelaufen, bevor sie gesendet werden konnten.
    }
    .help = Sorg dafür, dass diese Computer online sind, und erlaube es noch einmal, wenn du gefragt wirst.
removals_waiting = { $count ->
        [one] Du hast vor mehr als sechs Tagen eine Berechtigung widerrufen, aber „{ $module }“ hat das noch nicht bestätigt. Bis dahin wird die Berechtigung dort vielleicht noch verwendet.
       *[other] Du hast vor mehr als sechs Tagen { $count } Berechtigungen widerrufen, aber „{ $module }“ hat das noch nicht bestätigt. Bis dahin werden sie dort vielleicht noch verwendet.
    }
    .help = Starte „{ $module }“. Falls es schon läuft, starte es neu. Falls du es deinstalliert hast, musst du nichts tun.
settings_unreadable = „{ -approvals }“ kann die eigenen Einstellungen nicht lesen. Solange das so ist, musst du auch bei alltäglichen Genehmigungen bestätigen, dass du es bist.
    .help = Prüfe die Einstellungen von „{ -approvals }“.
too_many_permissions = Das sind zu viele Berechtigungen, um sie auf einmal zu bestätigen.
    .help = Wähle weniger aus.
