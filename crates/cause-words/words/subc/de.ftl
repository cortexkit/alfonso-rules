part_busy = „{ $module }“ ist gerade mit etwas anderem beschäftigt.
    .help = Versuch es gleich noch einmal.
part_coming_back = Die Daten von „{ $module }“ werden gerade aus einer Sicherung wiederhergestellt. Das kann Stunden dauern.
    .help = Danach startet „{ $module }“ wieder. Versuch es dann noch einmal.
part_needs_update = „{ $module }“ braucht einen anderen Teil von { -cortexkit }, der fehlt oder zu alt ist.
    .help = Sieh nach, ob es Updates gibt und ob alles installiert ist.
part_not_installed = { $computer ->
        [here] „{ $module }“ ist auf diesem Computer nicht installiert.
        [unnamed] „{ $module }“ ist auf dem Computer nicht installiert.
       *[other] „{ $module }“ ist auf { $computer } nicht installiert.
    }
    .help = Installiere es, wenn du es verwenden willst.
part_settings_unreadable = { -cortexkit } kann deine genehmigten Einstellungen nicht lesen, deshalb kann „{ $module }“ nicht starten.
    .help = Genehmige die Einstellungen noch einmal oder lass { -cortexkit } sich selbst prüfen.
part_starting = „{ $module }“ startet noch.
    .help = Versuch es gleich noch einmal.
part_stopped = „{ $module }“ läuft nicht.
    .help = Starte es noch einmal. Falls es danach wieder nicht läuft, lass { -cortexkit } sich selbst prüfen.
part_switched_off = „{ $module }“ ist ausgeschaltet.
    .help = Schalte es ein, wenn du es verwenden willst.
part_waits_for_settings = „{ $module }“ kann erst starten, wenn eine Änderung an den Einstellungen oder am Programm genehmigt ist.
    .help = Sieh dir die Änderungen an, die auf deine Genehmigung warten.
update_cut_off = Das letzte Update ist zu Ende gegangen, ohne ein Ergebnis zu melden.
    .help = Starte das Update noch einmal. Es bringt zu Ende, was noch offen ist, oder macht es rückgängig.
verify_another_open = Ein früheres „Bestätige, dass du es bist“ ist noch nicht beantwortet.
    .help = Beantworte oder schließ diese Frage und versuch es dann noch einmal.
verify_declined = Bei „Bestätige, dass du es bist“ wurde mit Nein geantwortet.
verify_failed = { -cortexkit } konnte nicht prüfen, ob du es bist.
    .help = Versuch es noch einmal. Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
verify_needs_setup = { $computer ->
        [here] Dieser Computer ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
        [unnamed] Der Computer ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
       *[other] { $computer } ist noch nicht für „Bestätige, dass du es bist“ eingerichtet.
    }
    .help = Führ die Einrichtung noch einmal aus. Sie ergänzt, was fehlt.
verify_no_password = { $computer ->
        [here] Dein Benutzerkonto auf diesem Computer hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
        [unnamed] Dein Benutzerkonto auf dem Computer hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
       *[other] Dein Benutzerkonto auf { $computer } hat kein Passwort, deshalb kann { -cortexkit } nicht prüfen, ob du es bist.
    }
    .help = Leg für das Benutzerkonto ein Passwort fest und versuch es dann noch einmal.
verify_nobody_here = { $computer ->
        [here] An diesem Computer ist niemand angemeldet, deshalb konnte „Bestätige, dass du es bist“ nicht angezeigt werden.
        [unnamed] An dem Computer ist niemand angemeldet, deshalb konnte „Bestätige, dass du es bist“ nicht angezeigt werden.
       *[other] An { $computer } ist niemand angemeldet, deshalb konnte „Bestätige, dass du es bist“ nicht angezeigt werden.
    }
    .help = Melde dich direkt am Computer an und versuch es dann noch einmal.
verify_not_for_root = { $computer ->
        [here] { -cortexkit } läuft auf diesem Computer mit dem Benutzerkonto „root“, und dafür funktioniert „Bestätige, dass du es bist“ nicht.
        [unnamed] { -cortexkit } läuft auf dem Computer mit dem Benutzerkonto „root“, und dafür funktioniert „Bestätige, dass du es bist“ nicht.
       *[other] { -cortexkit } läuft auf { $computer } mit dem Benutzerkonto „root“, und dafür funktioniert „Bestätige, dass du es bist“ nicht.
    }
    .help = Installiere und verwende { -cortexkit } mit deinem eigenen Benutzerkonto.
verify_not_possible = { $computer ->
        [here] „Bestätige, dass du es bist“ funktioniert auf diesem Computer nicht.
        [unnamed] „Bestätige, dass du es bist“ funktioniert auf dem Computer nicht.
       *[other] „Bestätige, dass du es bist“ funktioniert auf { $computer } nicht.
    }
verify_only_in_app = In einem Terminal lässt sich das nicht bestätigen.
    .help = Mach es in Alfonso.
verify_timed_out = Auf „Bestätige, dass du es bist“ hat niemand rechtzeitig geantwortet.
    .help = Versuch es noch einmal und beantworte dann die Frage.
verify_wait_a_moment = Bei „Bestätige, dass du es bist“ wurde mehrmals mit Nein geantwortet, deshalb muss die nächste Frage warten.
    .help = Versuch es in { LEFT($until) } noch einmal.
verify_withdrawn = „Bestätige, dass du es bist“ wurde geschlossen, bevor eine Antwort zählte.
    .help = Versuch es noch einmal, falls du es noch willst.
verify_wrong_password = Das Passwort wurde nicht bestätigt.
    .help = Versuch es noch einmal mit dem Passwort, mit dem du dich am Computer anmeldest.
