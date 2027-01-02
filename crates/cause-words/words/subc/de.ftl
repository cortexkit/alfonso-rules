answered_elsewhere = Die Frage wurde woanders beantwortet oder war schon geschlossen. Deine Antwort hat nicht gezählt.
approval_key_unknown = Dieses Gerät kann auf dem Computer noch keine Anfragen genehmigen.
    .help = Antworte direkt am Computer oder auf einem anderen Gerät, das dort Anfragen genehmigen darf.
approval_key_waits = Dieses Gerät wartet auf die Erlaubnis, Anfragen auf dem Computer zu genehmigen.
    .help = Beantworte am Computer die Frage zu diesem Gerät. Versuch es dann noch einmal.
approval_proof_invalid = Der Computer konnte deine Genehmigung nicht überprüfen. Es wurde nichts genehmigt.
    .help = Antworte direkt am Computer oder auf einem anderen Gerät, das dort Anfragen genehmigen darf.
computer_needs_sign_in = Melde dich bei deinem Konto an, um { -cortexkit } auf diesem Computer zu starten.
    .help = Melde dich auf diesem Computer an.

ask_approver_device = „{ $device }“ ({ $kind ->
        [phone] Telefon
        [paired_computer] gekoppelter Computer
       *[this_computer] dieser Computer
    }, { $fingerprint }) erlauben, Anfragen auf diesem Computer zu genehmigen. Hast du das nicht erwartet, lehne ab
    .alone = Darf „{ $device }“ ({ $kind ->
        [phone] Telefon
        [paired_computer] gekoppelter Computer
       *[this_computer] dieser Computer
    }, { $fingerprint }) Anfragen auf diesem Computer genehmigen? Hast du das nicht erwartet, lehne ab.
ask_approver_key = „{ $device }“ ({ $kind }, { $fingerprint }) erlauben, Anfragen auf diesem Computer zu genehmigen. Hast du das nicht erwartet, lehne ab
    .alone = Darf „{ $device }“ ({ $kind }, { $fingerprint }) Anfragen auf diesem Computer genehmigen? Hast du das nicht erwartet, lehne ab.
ask_reset_approvers = die Liste der Geräte mit Genehmigungsrecht neu beginnen, weil dieser Computer in deinem Konto eine neue Identität hat
    .alone = Dieser Computer hat in deinem Konto eine neue Identität. Die Liste der Geräte mit Genehmigungsrecht neu beginnen?

helpers_not_ended = { -cortexkit } konnte nicht feststellen, ob die Programme, die ein Teil gestartet hatte, schon beendet waren. Die Daten dieses Teils wurden nicht geändert.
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
    .help = Installiere diesen Teil, wenn du ihn verwenden willst.
part_not_working = „{ $module }“ funktioniert gerade nicht.
part_settings_unreadable = { -cortexkit } kann deine genehmigten Einstellungen nicht lesen, deshalb kann „{ $module }“ nicht starten.
    .help = Genehmige die Einstellungen noch einmal oder lass { -cortexkit } sich selbst prüfen.
part_starting = „{ $module }“ startet noch.
    .help = Versuch es gleich noch einmal.
part_stopped = „{ $module }“ läuft nicht.
    .help = Starte diesen Teil erneut. Falls er wieder stoppt, lass { -cortexkit } sich selbst prüfen.
part_switched_off = „{ $module }“ ist ausgeschaltet.
    .help = Schalte diesen Teil ein, wenn du ihn verwenden willst.
part_waits_for_settings = „{ $module }“ kann erst starten, wenn eine Änderung an den Einstellungen oder am Programm genehmigt ist.
    .help = Sieh dir die Änderungen an, die auf deine Genehmigung warten.
update_cut_off = Das letzte Update ist zu Ende gegangen, ohne ein Ergebnis zu melden.
    .help = Starte das Update noch einmal. Es bringt zu Ende, was noch offen ist, oder macht es rückgängig.
verify_another_open = { -cortexkit } wartet noch auf eine frühere Antwort auf „Bestätige, dass du es bist“.
    .help = Beantworte die Frage oder schließ sie und versuch es dann noch einmal.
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
        [here] Auf diesem Computer ist niemand angemeldet, deshalb konnte „Bestätige, dass du es bist“ nicht angezeigt werden.
        [unnamed] Auf dem Computer ist niemand angemeldet, deshalb konnte „Bestätige, dass du es bist“ nicht angezeigt werden.
       *[other] Auf { $computer } ist niemand angemeldet, deshalb konnte „Bestätige, dass du es bist“ nicht angezeigt werden.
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
verify_withdrawn = „Bestätige, dass du es bist“ wurde geschlossen, bevor eine Antwort wirksam wurde.
    .help = Versuch es noch einmal, falls du es noch willst.
verify_wrong_password = Das Passwort wurde nicht bestätigt.
    .help = Versuch es noch einmal mit dem Passwort, mit dem du dich am Computer anmeldest.

ask_add_parts = { WORDS($parts, -cortexkit-part) } zu { -cortexkit } hinzufügen. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = { WORDS($parts, -cortexkit-part) } zu { -cortexkit } hinzufügen? { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_approve_review = die Anfrage von { $computer } genehmigen. Prüfe zuerst, ob auf { $computer } derselbe Code steht: { $code }
    .alone = Die Anfrage von { $computer } genehmigen? Prüfe zuerst, ob auf { $computer } derselbe Code steht: { $code }
ask_change_level = { $from ->
        [missing] die Sicherheitsstufe auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ setzen
        [open] die Sicherheitsstufe von „Offen“ auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ ändern
        [balanced] die Sicherheitsstufe von „Ausgewogen“ auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ ändern
        [careful] die Sicherheitsstufe von „Vorsichtig“ auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ ändern
       *[locked] die Sicherheitsstufe von „Gesperrt“ auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ ändern
    }. { $count ->
        [0] Sonst ändert sich nichts
        [one] { $count } Einstellung ändert sich
       *[other] { $count } Einstellungen ändern sich
    }. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = { $from ->
        [missing] Die Sicherheitsstufe auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ setzen?
        [open] Sicherheitsstufe von „Offen“ auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ ändern?
        [balanced] Sicherheitsstufe von „Ausgewogen“ auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ ändern?
        [careful] Sicherheitsstufe von „Vorsichtig“ auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ ändern?
       *[locked] Sicherheitsstufe von „Gesperrt“ auf „{ $to ->
                [open] Offen
                [balanced] Ausgewogen
                [careful] Vorsichtig
               *[locked] Gesperrt
            }“ ändern?
    } { $count ->
        [0] Sonst ändert sich nichts
        [one] { $count } Einstellung ändert sich
       *[other] { $count } Einstellungen ändern sich
    }. { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_control_parts = bis zu 30 min erlauben: Teile von { -cortexkit } stoppen, starten, ersetzen und Einstellungen anwenden. { $who ->
        [alfonso] Anfrage von Alfonso
        [unknown] Programm unbekannt!
       *[program] { $program ->
            [missing] Programm unbekannt!
           *[other] Programm: „{ $program }“
        }
    }
    .alone = Bis zu 30 min erlauben: Teile von { -cortexkit } stoppen, starten, ersetzen und Einstellungen anwenden? { $who ->
        [alfonso] Anfrage von Alfonso.
        [unknown] Programm unbekannt!
       *[program] { $program ->
            [missing] Programm unbekannt!
           *[other] Programm: „{ $program }“.
        }
    }
ask_delete_account = dein { -cortexkit }-Konto löschen. Sobald die Löschung beginnt, lässt sie sich nicht mehr rückgängig machen
    .alone = Dein { -cortexkit }-Konto löschen? Sobald die Löschung beginnt, lässt sie sich nicht mehr rückgängig machen.
ask_keep_level = die Sicherheitsstufe auch nach Updates beibehalten. Jetzt ändert sich keine Einstellung. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = Die Sicherheitsstufe auch nach Updates beibehalten? Jetzt ändert sich keine Einstellung. { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_prepare_update = ein Update für den { -cortexkit }-Dienst vorbereiten. Das Update wird vorab geprüft. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = Ein Update für den { -cortexkit }-Dienst vorbereiten? Das Update wird vorab geprüft. { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_protection_off = Schutz der { -cortexkit }-Einstellungen abschalten. Jedes Programm, das du startest, kann sie ändern. { $who ->
        [alfonso] Anfrage von Alfonso
        [unknown] Unbekanntes Programm!
       *[program] { $program ->
            [missing] Unbekanntes Programm!
           *[other] Programm: „{ $program }“
        }
    }
    .alone = Schutz der { -cortexkit }-Einstellungen abschalten? Jedes Programm, das du startest, kann sie ändern. { $who ->
        [alfonso] Anfrage von Alfonso.
        [unknown] Unbekanntes Programm!
       *[program] { $program ->
            [missing] Unbekanntes Programm!
           *[other] Programm: „{ $program }“.
        }
    }
ask_protection_on = den Einstellungsschutz einschalten. Änderungen brauchen deine Genehmigung. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = Den Einstellungsschutz einschalten? Änderungen brauchen deine Genehmigung. { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_release_name = den für „{ $module }“ reservierten Namen für ein anderes Programm freigeben. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = Den für „{ $module }“ reservierten Namen für ein anderes Programm freigeben? { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_reload = „{ $module }“ neu starten, damit dieser Teil seine Einstellungen neu liest. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = „{ $module }“ neu starten, damit dieser Teil seine Einstellungen neu liest? { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_remove_parts = { WORDS($parts, -cortexkit-part) } aus { -cortexkit } entfernen. Die Daten bleiben auf diesem Computer. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = { WORDS($parts, -cortexkit-part) } aus { -cortexkit } entfernen? Die Daten bleiben auf diesem Computer. { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_repair_parts = die Einträge für { WORDS($parts, -cortexkit-part) } in den Einstellungen von { -cortexkit } reparieren. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = Die Einträge für { WORDS($parts, -cortexkit-part) } in den Einstellungen von { -cortexkit } reparieren? { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_rescan = die Einstellungsdatei des { -cortexkit }-Dienstes so anwenden, wie sie beim Bestätigen ist. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = Die Einstellungsdatei des { -cortexkit }-Dienstes so anwenden, wie sie beim Bestätigen ist? { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_restart = „{ $module }“ neu starten. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = „{ $module }“ neu starten? { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_start = „{ $module }“ starten. Dieser Teil war gestoppt. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = „{ $module }“ starten? Dieser Teil war gestoppt. { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_stop = „{ $module }“ stoppen. Dieser Teil läuft erst wieder, wenn ihn jemand startet. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = „{ $module }“ stoppen? Dieser Teil läuft erst wieder, wenn ihn jemand startet. { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_swap = die laufende Kopie von „{ $module }“ ohne Pause durch eine neue ersetzen. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = Die laufende Kopie von „{ $module }“ ohne Pause durch eine neue ersetzen? { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
ask_update_service = den { -cortexkit }-Dienst ohne Neustart aktualisieren. { $who ->
        [alfonso] Angefordert von Alfonso
        [unknown] Achtung: Das will ein unbekanntes Programm
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm
           *[other] Angefordert vom Programm „{ $program }“
        }
    }
    .alone = Den { -cortexkit }-Dienst ohne Neustart aktualisieren? { $who ->
        [alfonso] Angefordert von Alfonso.
        [unknown] Achtung: Das will ein unbekanntes Programm.
       *[program] { $program ->
            [missing] Achtung: Das will ein unbekanntes Programm.
           *[other] Angefordert vom Programm „{ $program }“.
        }
    }
continue_no_progress = Die Wiederherstellung wurde dreimal neu gestartet und kam nicht weiter.
    .help = Setze sie fort oder mach sie rückgängig.
module_not_stopped = Ein Teil von { -cortexkit } ließ sich nicht beenden, deshalb konnten seine Daten noch nicht ersetzt werden.
    .help = Setze die Wiederherstellung fort, um es noch einmal zu versuchen.
copied_computer = { $computer ->
        [here] { -cortexkit } wurde von einem anderen Computer auf diesen kopiert und läuft hier deshalb noch nicht.
        [unnamed] { -cortexkit } wurde von einem anderen Computer auf den Computer kopiert und läuft dort deshalb noch nicht.
       *[other] { -cortexkit } wurde von einem anderen Computer auf { $computer } kopiert und läuft dort deshalb noch nicht.
    }
    .help = Wähle, mit welchem der beiden Computer du weitermachst.
replaced_computer = { $computer ->
        [here] Ein anderer Computer hat diesen ersetzt, deshalb läuft { -cortexkit } hier nicht.
        [unnamed] Ein anderer Computer hat den Computer ersetzt, deshalb läuft { -cortexkit } dort nicht.
       *[other] Ein anderer Computer hat { $computer } ersetzt, deshalb läuft { -cortexkit } dort nicht.
    }
    .help = { $computer ->
            [here] Mach mit dem anderen Computer weiter. Wenn du diesen wieder verwendest, können seine Fonsos und ihre Chats endgültig gelöscht werden.
            [unnamed] Mach mit dem anderen Computer weiter. Wenn du den alten wieder verwendest, können seine Fonsos und ihre Chats endgültig gelöscht werden.
           *[other] Mach mit dem anderen Computer weiter. Wenn du { $computer } wieder verwendest, können die Fonsos dort und ihre Chats endgültig gelöscht werden.
        }
note_approvers_start_anew = Deine Geräte können hier nichts genehmigen, bis du es ihnen wieder erlaubst.
note_approvers_place_adder = Wer den Computer mit diesem Code hinzufügt, kann dort auch Anfragen genehmigen oder ablehnen.
