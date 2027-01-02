removal_refused = { $computer ->
        [here] Eine Berechtigung, die du widerrufen hast, gilt auf diesem Computer weiterhin, weil der Widerruf nicht gespeichert werden konnte.
        [unnamed] Eine Berechtigung, die du widerrufen hast, gilt auf dem Computer weiterhin, weil der Widerruf nicht gespeichert werden konnte.
       *[other] Eine Berechtigung, die du widerrufen hast, gilt auf { $computer } weiterhin, weil der Widerruf nicht gespeichert werden konnte.
    }
    .help = { $computer ->
        [here] Schalte „{ -browser-and-computer-use }“ vorerst aus, damit nichts die Berechtigung nutzen kann. Hol dir dann Hilfe auf cortexkit.io/support.
        [unnamed] Schalte „{ -browser-and-computer-use }“ auf dem Computer vorerst aus, damit nichts die Berechtigung nutzen kann. Hol dir dann Hilfe auf cortexkit.io/support.
       *[other] Schalte „{ -browser-and-computer-use }“ auf { $computer } vorerst aus, damit nichts die Berechtigung nutzen kann. Hol dir dann Hilfe auf cortexkit.io/support.
    }
shared_change_not_saved = { $computer ->
        [here] Eine Änderung an den gemeinsamen Berechtigungen deiner Computer konnte nicht gespeichert werden, deshalb gelten auf diesem Computer noch die alten.
        [unnamed] Eine Änderung an den gemeinsamen Berechtigungen deiner Computer konnte nicht gespeichert werden, deshalb gelten auf dem Computer noch die alten.
       *[other] Eine Änderung an den gemeinsamen Berechtigungen deiner Computer konnte nicht gespeichert werden, deshalb gelten auf { $computer } noch die alten.
    }
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist.
    }
removal_unfinished = { $computer ->
        [here] Eine Berechtigung, die du widerrufen hast, gilt auf diesem Computer vielleicht noch, weil der Widerruf nicht abgeschlossen ist. Was du auf Genehmigungskarten erlaubt hast, muss so lange warten.
        [unnamed] Eine Berechtigung, die du widerrufen hast, gilt auf dem Computer vielleicht noch, weil der Widerruf nicht abgeschlossen ist. Was du auf Genehmigungskarten erlaubt hast, muss so lange warten.
       *[other] Eine Berechtigung, die du widerrufen hast, gilt auf { $computer } vielleicht noch, weil der Widerruf nicht abgeschlossen ist. Was du auf Genehmigungskarten erlaubt hast, muss so lange warten.
    }
    .help = { $computer ->
        [here] Schalte „{ -browser-and-computer-use }“ so lange aus. Falls das länger als ein paar Minuten dauert, starte „{ -connected-devices }“ neu.
        [unnamed] Schalte „{ -browser-and-computer-use }“ auf dem Computer so lange aus. Falls das länger als ein paar Minuten dauert, starte „{ -connected-devices }“ neu.
       *[other] Schalte „{ -browser-and-computer-use }“ auf { $computer } so lange aus. Falls das länger als ein paar Minuten dauert, starte „{ -connected-devices }“ neu.
    }
deny_unread = { $computer ->
        [here] Etwas, das du auf mehreren Computern verboten hast, ist auf diesem Computer nicht verboten, weil diese Version von „{ -browser-and-computer-use }“ das Verbot nicht lesen kann.
        [unnamed] Etwas, das du auf mehreren Computern verboten hast, ist auf einem davon nicht verboten, weil diese Version von „{ -browser-and-computer-use }“ das Verbot nicht lesen kann.
       *[other] Etwas, das du auf mehreren Computern verboten hast, ist auf { $computer } nicht verboten, weil diese Version von „{ -browser-and-computer-use }“ das Verbot nicht lesen kann.
    }
    .help = { $computer ->
        [here] Aktualisiere „{ -browser-and-computer-use }“. Schalte es bis dahin aus, falls kein Fonso das tun darf.
        [unnamed] Aktualisiere „{ -browser-and-computer-use }“. Schalte es bis dahin dort aus, falls kein Fonso das tun darf.
       *[other] Aktualisiere „{ -browser-and-computer-use }“. Schalte es bis dahin auf { $computer } aus, falls kein Fonso das tun darf.
    }
deny_of_another_group = { $computer ->
        [here] Etwas, das du auf mehreren Computern verboten hast, ist auf diesem Computer nicht mehr verboten, weil er nicht mehr zu dieser Gruppe von Computern gehört.
        [unnamed] Etwas, das du auf mehreren Computern verboten hast, ist auf einem davon nicht mehr verboten, weil dieser Computer nicht mehr zu dieser Gruppe von Computern gehört.
       *[other] Etwas, das du auf mehreren Computern verboten hast, ist auf { $computer } nicht mehr verboten, weil { $computer } nicht mehr zu dieser Gruppe von Computern gehört.
    }
    .help = { $computer ->
        [here] Falls du das noch willst, schalte auf diesem Computer die Fähigkeit deiner Fonsos aus, E-Mails mit Apple Mail zu schreiben und zu senden.
        [unnamed] Falls du das noch willst, schalte auf dem Computer die Fähigkeit deiner Fonsos aus, E-Mails mit Apple Mail zu schreiben und zu senden.
       *[other] Falls du das noch willst, schalte auf { $computer } die Fähigkeit deiner Fonsos aus, E-Mails mit Apple Mail zu schreiben und zu senden.
    }
deny_without_effect = { $computer ->
        [here] Etwas, das du auf mehreren Computern verboten hast, ist auf diesem Computer nicht oder nur teilweise verboten.
        [unnamed] Etwas, das du auf mehreren Computern verboten hast, ist auf einem davon nicht oder nur teilweise verboten.
       *[other] Etwas, das du auf mehreren Computern verboten hast, ist auf { $computer } nicht oder nur teilweise verboten.
    }
    .help = { $computer ->
        [here] Auf mehreren Computern zugleich kannst du nur das Senden von E-Mails mit Apple Mail verbieten, und das nur für alle E-Mail-Konten zusammen. Bei allem anderen widerrufe auf diesem Computer die Berechtigung oder schalte die Fähigkeit aus.
        [unnamed] Auf mehreren Computern zugleich kannst du nur das Senden von E-Mails mit Apple Mail verbieten, und das nur für alle E-Mail-Konten zusammen. Bei allem anderen widerrufe auf dem Computer die Berechtigung oder schalte die Fähigkeit aus.
       *[other] Auf mehreren Computern zugleich kannst du nur das Senden von E-Mails mit Apple Mail verbieten, und das nur für alle E-Mail-Konten zusammen. Bei allem anderen widerrufe auf { $computer } die Berechtigung oder schalte die Fähigkeit aus.
    }
permissions_were_open = { $computer ->
        [here] Andere Benutzerkonten auf diesem Computer konnten deine gespeicherten Berechtigungen ändern. Das geht jetzt nicht mehr.
        [unnamed] Andere Benutzerkonten auf dem Computer konnten deine gespeicherten Berechtigungen ändern. Das geht jetzt nicht mehr.
       *[other] Andere Benutzerkonten auf { $computer } konnten deine gespeicherten Berechtigungen ändern. Das geht jetzt nicht mehr.
    }
    .help = Sieh deine Berechtigungen durch, denn ein anderes Benutzerkonto hat sie vielleicht geändert.
signer_unread = { $computer ->
        [here] Wenn du mit einem deiner Telefone oder Computer etwas erlaubst, verbietest oder widerrufst, gilt das auf diesem Computer vielleicht noch nicht, weil diese Version von „{ -browser-and-computer-use }“ es nicht prüfen kann.
        [unnamed] Wenn du mit einem deiner Telefone oder Computer etwas erlaubst, verbietest oder widerrufst, gilt das auf einem deiner Computer vielleicht noch nicht, weil diese Version von „{ -browser-and-computer-use }“ es nicht prüfen kann.
       *[other] Wenn du mit einem deiner Telefone oder Computer etwas erlaubst, verbietest oder widerrufst, gilt das auf { $computer } vielleicht noch nicht, weil diese Version von „{ -browser-and-computer-use }“ es nicht prüfen kann.
    }
    .help = { $computer ->
        [here] Aktualisiere „{ -browser-and-computer-use }“. Erlaube oder widerrufe es bis dahin direkt auf diesem Computer.
        [unnamed] Aktualisiere „{ -browser-and-computer-use }“. Erlaube oder widerrufe es bis dahin direkt auf dem Computer.
       *[other] Aktualisiere „{ -browser-and-computer-use }“. Erlaube oder widerrufe es bis dahin direkt auf { $computer }.
    }
connected_devices_silent = { $computer ->
        [here] „{ -connected-devices }“ antwortet nicht, deshalb erfährt dieser Computer nicht, was du auf deinen anderen Geräten erlaubst, verbietest oder widerrufst.
        [unnamed] „{ -connected-devices }“ antwortet nicht, deshalb erfährt der Computer nicht, was du auf deinen anderen Geräten erlaubst, verbietest oder widerrufst.
       *[other] „{ -connected-devices }“ antwortet nicht, deshalb erfährt { $computer } nicht, was du auf deinen anderen Geräten erlaubst, verbietest oder widerrufst.
    }
    .help = { $computer ->
        [here] Erlaube oder widerrufe etwas so lange direkt auf diesem Computer. Falls das so bleibt, starte „{ -connected-devices }“ neu.
        [unnamed] Erlaube oder widerrufe etwas so lange direkt auf dem Computer. Falls das so bleibt, starte „{ -connected-devices }“ neu.
       *[other] Erlaube oder widerrufe etwas so lange direkt auf { $computer }. Falls das so bleibt, starte „{ -connected-devices }“ neu.
    }
permission_dated_ahead = { $computer ->
        [here] Eine deiner Entscheidungen, etwas zu erlauben, zu verbieten oder zu widerrufen, gilt auf diesem Computer noch nicht, weil ihr Datum in der Zukunft liegt.
        [unnamed] Eine deiner Entscheidungen, etwas zu erlauben, zu verbieten oder zu widerrufen, gilt auf dem Computer noch nicht, weil ihr Datum in der Zukunft liegt.
       *[other] Eine deiner Entscheidungen, etwas zu erlauben, zu verbieten oder zu widerrufen, gilt auf { $computer } noch nicht, weil ihr Datum in der Zukunft liegt.
    }
    .help = Prüfe, ob die Uhren deiner Computer und Telefone richtig gehen.
message_service_unreachable = „{ -browser-and-computer-use }“ erfährt im Moment nichts von den anderen Teilen von { -cortexkit }. Eine Berechtigung, die du widerrufst, gilt deshalb vielleicht noch eine Weile.
    .help = { $computer ->
        [here] Falls das so bleibt, starte diesen Computer neu.
        [unnamed] Falls das so bleibt, starte den Computer neu.
       *[other] Falls das so bleibt, starte { $computer } neu.
    }
permission_files_unsafe = { $computer ->
        [here] Deine gespeicherten Berechtigungen gelten im Moment nicht, weil andere Benutzerkonten auf diesem Computer sie ändern könnten.
        [unnamed] Deine gespeicherten Berechtigungen gelten im Moment nicht, weil andere Benutzerkonten auf dem Computer sie ändern könnten.
       *[other] Deine gespeicherten Berechtigungen gelten im Moment nicht, weil andere Benutzerkonten auf { $computer } sie ändern könnten.
    }
    .help = Lass { -cortexkit } sich selbst prüfen. Es sagt dir, was zu tun ist.
permissions_unreadable = Deine gespeicherten Berechtigungen können nicht gelesen werden, deshalb fragen deine Fonsos noch einmal nach allem, was du schon erlaubt hattest.
    .help = Lass { -cortexkit } sich selbst prüfen. Es sagt dir, was zu tun ist.
removal_newer = { $computer ->
        [here] Was du auf Genehmigungskarten erlaubt hast, gilt auf diesem Computer nicht, weil diese Version von „{ -browser-and-computer-use }“ einen deiner Widerrufe nicht lesen kann.
        [unnamed] Was du auf Genehmigungskarten erlaubt hast, gilt auf dem Computer nicht, weil diese Version von „{ -browser-and-computer-use }“ einen deiner Widerrufe nicht lesen kann.
       *[other] Was du auf Genehmigungskarten erlaubt hast, gilt auf { $computer } nicht, weil diese Version von „{ -browser-and-computer-use }“ einen deiner Widerrufe nicht lesen kann.
    }
    .help = Aktualisiere „{ -browser-and-computer-use }“.
removal_not_saved = Was du auf Genehmigungskarten erlaubt hast, gilt vorerst nicht, weil einer deiner Widerrufe nicht gespeichert werden konnte.
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist.
    }
removals_unreachable = Was du auf Genehmigungskarten erlaubt hast, gilt vorerst nicht, weil „{ -browser-and-computer-use }“ nicht herausfinden kann, was du widerrufen hast.
    .help = { $computer ->
        [here] Falls das so bleibt, starte diesen Computer neu.
        [unnamed] Falls das so bleibt, starte den Computer neu.
       *[other] Falls das so bleibt, starte { $computer } neu.
    }
removals_still_checked = Was du auf Genehmigungskarten erlaubt hast, gilt vorerst nicht, weil „{ -browser-and-computer-use }“ noch prüft, was du widerrufen hast.
    .help = { $computer ->
        [here] Falls das so bleibt, starte diesen Computer neu.
        [unnamed] Falls das so bleibt, starte den Computer neu.
       *[other] Falls das so bleibt, starte { $computer } neu.
    }
permission_change_interrupted = Eine Änderung an deinen Berechtigungen wurde unterbrochen, deshalb kannst du für Websites und Apps vorerst nichts erlauben oder widerrufen.
    .help = Starte „{ -browser-and-computer-use }“ neu, damit die Änderung abgeschlossen wird. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
shared_permissions_unreadable = { $computer ->
        [here] Die gemeinsamen Berechtigungen deiner Computer können nicht gelesen werden, deshalb gilt auf diesem Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
        [unnamed] Die gemeinsamen Berechtigungen deiner Computer können nicht gelesen werden, deshalb gilt auf dem Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
       *[other] Die gemeinsamen Berechtigungen deiner Computer können nicht gelesen werden, deshalb gilt auf { $computer } keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
    }
    .help = Starte „{ -browser-and-computer-use }“ neu. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
shared_permissions_newer = { $computer ->
        [here] Eine neuere Version von „{ -browser-and-computer-use }“ hat die gemeinsamen Berechtigungen deiner Computer gespeichert, deshalb gilt auf diesem Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
        [unnamed] Eine neuere Version von „{ -browser-and-computer-use }“ hat die gemeinsamen Berechtigungen deiner Computer gespeichert, deshalb gilt auf dem Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
       *[other] Eine neuere Version von „{ -browser-and-computer-use }“ hat die gemeinsamen Berechtigungen deiner Computer gespeichert, deshalb gilt auf { $computer } keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
    }
    .help = Aktualisiere „{ -browser-and-computer-use }“.
shared_permissions_not_opened = { $computer ->
        [here] Die gemeinsamen Berechtigungen deiner Computer konnten nicht gespeichert werden, deshalb gilt auf diesem Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
        [unnamed] Die gemeinsamen Berechtigungen deiner Computer konnten nicht gespeichert werden, deshalb gilt auf dem Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
       *[other] Die gemeinsamen Berechtigungen deiner Computer konnten nicht gespeichert werden, deshalb gilt auf { $computer } keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
    }
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist. Es wird automatisch noch einmal versucht.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist. Es wird automatisch noch einmal versucht.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist. Es wird automatisch noch einmal versucht.
    }
shared_permissions_missing = { $computer ->
        [here] Die gemeinsamen Berechtigungen deiner Computer fehlen auf diesem Computer, deshalb gilt hier keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
        [unnamed] Die gemeinsamen Berechtigungen deiner Computer fehlen auf dem Computer, deshalb gilt dort keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
       *[other] Die gemeinsamen Berechtigungen deiner Computer fehlen auf { $computer }, deshalb gilt dort keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden. Was du verboten hast, bleibt verboten.
    }
    .help = Falls das länger als ein paar Minuten dauert, starte „{ -connected-devices }“ neu.
shared_permissions_paused = { $computer ->
        [here] Dieser Computer weiß noch nicht, ob er eine Änderung auf einem deiner anderen Computer verpasst hat. Bis er das geklärt hat, gelten die gemeinsamen Berechtigungen deiner Computer hier nicht und die Fonsos bitten dich erneut um Erlaubnis.
        [unnamed] Der betroffene Computer weiß noch nicht, ob er eine Änderung auf einem deiner anderen Computer verpasst hat. Bis er das geklärt hat, gelten die gemeinsamen Berechtigungen deiner Computer dort nicht und die Fonsos bitten dich erneut um Erlaubnis.
       *[other] Der Computer { $computer } weiß noch nicht, ob er eine Änderung auf einem deiner anderen Computer verpasst hat. Bis er das geklärt hat, gelten die gemeinsamen Berechtigungen deiner Computer dort nicht und die Fonsos bitten dich erneut um Erlaubnis.
    }
    .help = Wenn das länger dauert, steht der Grund in Alfonso auf der Seite „Computer“.
email_still_handed_over = Was du auf Genehmigungskarten erlaubt hast, gilt vorerst nicht, weil Apple Mail noch mit einer E-Mail beschäftigt ist.
    .help = { $computer ->
        [here] Falls das länger als ein paar Minuten dauert, beende Mail auf diesem Computer und öffne es wieder.
        [unnamed] Falls das länger als ein paar Minuten dauert, beende Mail auf dem Computer und öffne es wieder.
       *[other] Falls das länger als ein paar Minuten dauert, beende Mail auf { $computer } und öffne es wieder.
    }
deleted_fonso_browser_left = { $computer ->
        [here] Der Browser eines gelöschten Fonso konnte noch nicht entfernt werden, deshalb sind die Anmeldungen darin vielleicht noch auf diesem Computer.
        [unnamed] Der Browser eines gelöschten Fonso konnte noch nicht entfernt werden, deshalb sind die Anmeldungen darin vielleicht noch auf dem Computer.
       *[other] Der Browser eines gelöschten Fonso konnte noch nicht entfernt werden, deshalb sind die Anmeldungen darin vielleicht noch auf { $computer }.
    }
    .help = { $computer ->
        [here] Starte diesen Computer neu. Dann wird es noch einmal versucht.
        [unnamed] Starte den Computer neu. Dann wird es noch einmal versucht.
       *[other] Starte { $computer } neu. Dann wird es noch einmal versucht.
    }
mail_text_left_no_permission = Der Text einer E-Mail steht vielleicht noch in Mail, und Alfonso darf ihn nicht entfernen.
    .help = { $computer ->
        [here] Lösche in Mail auf diesem Computer die Signatur „Alfonso temporary text“.
        [unnamed] Lösche in Mail auf dem Computer die Signatur „Alfonso temporary text“.
       *[other] Lösche in Mail auf { $computer } die Signatur „Alfonso temporary text“.
    }
mail_text_left = Der Text einer E-Mail steht vielleicht noch in Mail, und zwar als Signatur „Alfonso temporary text“.
    .help = { $computer ->
        [here] Öffne Mail auf diesem Computer. Alfonso entfernt die Signatur dann.
        [unnamed] Öffne Mail auf dem Computer. Alfonso entfernt die Signatur dann.
       *[other] Öffne Mail auf { $computer }. Alfonso entfernt die Signatur dann.
    }
mail_limits_damaged = „{ -browser-and-computer-use }“ kann die Beschränkungen für den Zugriff auf Apple Mail nicht lesen. Fonsos können die Fähigkeiten für Apple Mail nicht verwenden.
    .help = Hol dir Hilfe auf cortexkit.io/support.
mail_limits_newer = Eine neuere Version hat die Beschränkungen für den Zugriff auf Apple Mail gespeichert.
    .help = Aktualisiere „{ -browser-and-computer-use }“.
service_too_old = { -cortexkit } ist zu alt für „{ -browser-and-computer-use }“, deshalb funktioniert einiges nicht.
    .help = Aktualisiere { -cortexkit }.
settings_refused = „{ -browser-and-computer-use }“ kann die eigenen Einstellungen nicht verwenden und lehnt deshalb alles ab, worum deine Fonsos bitten.
    .help = Sieh nach, was daran nicht stimmt.
settings_missing = „{ -browser-and-computer-use }“ hat die eigenen Einstellungen noch nicht bekommen und lehnt bis dahin alles ab, worum deine Fonsos bitten.
    .help = Falls das so bleibt, sieh nach, warum sie fehlen.
still_starting = „{ -browser-and-computer-use }“ braucht lange zum Starten und lehnt bis dahin alles ab, worum deine Fonsos bitten.
    .help = Falls das so bleibt, sieh nach, ob die Einstellungen noch fehlen.
moves_unreadable = „{ -browser-and-computer-use }“ lehnt alles ab, worum deine Fonsos bitten, weil sich nicht feststellen lässt, welche Fonsos auf einen anderen Computer verschoben wurden.
    .help = Falls das so bleibt, hol dir Hilfe auf cortexkit.io/support.
activity_not_saved = Was deine Fonsos in Browsern und Apps tun, kann nicht protokolliert werden. Sie können trotzdem weiterarbeiten.
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist.
    }
calls_not_saved = „{ -browser-and-computer-use }“ lehnt alles ab, worum deine Fonsos bitten, weil sich nichts darüber speichern lässt.
    .help = Falls das so bleibt, schaff etwas Speicherplatz und starte „{ -browser-and-computer-use }“ neu. Falls das nicht hilft, lass { -cortexkit } sich selbst prüfen.
cards_newer = Deine Fonsos können dich um nichts Neues bitten, weil eine neuere Version von „{ -browser-and-computer-use }“ die Liste der offenen Genehmigungskarten gespeichert hat.
    .help = Aktualisiere „{ -browser-and-computer-use }“.
cards_unreadable = Deine Fonsos können dich um nichts Neues bitten, weil die Liste der offenen Genehmigungskarten nicht gelesen werden kann.
    .help = Lass { -cortexkit } sich selbst prüfen. Es sagt dir, was zu tun ist.
chrome_not_listened = { $computer ->
        [here] Deine Fonsos erreichen dein Chrome auf diesem Computer nicht, weil die Verbindung zur Alfonso-Erweiterung nicht hergestellt werden konnte.
        [unnamed] Deine Fonsos erreichen dein Chrome auf dem Computer nicht, weil die Verbindung zur Alfonso-Erweiterung nicht hergestellt werden konnte.
       *[other] Deine Fonsos erreichen dein Chrome auf { $computer } nicht, weil die Verbindung zur Alfonso-Erweiterung nicht hergestellt werden konnte.
    }
    .help = { $computer ->
        [here] Falls das so bleibt, starte diesen Computer neu.
        [unnamed] Falls das so bleibt, starte den Computer neu.
       *[other] Falls das so bleibt, starte { $computer } neu.
    }
private_record_unreadable = „{ -browser-and-computer-use }“ kann nicht lesen, in welchen Chats etwas Privates vorkam, zum Beispiel eine E-Mail. Vorerst gelten alle Chats als privat. Deshalb wirst du vielleicht gefragt, bevor ein Chat an einen KI-Anbieter geht.
    .help = Lass { -cortexkit } sich selbst prüfen. Es sagt dir, was zu tun ist.
computer_id_missing = { $computer ->
        [here] Die ID dieses Computers kann nicht gelesen werden, deshalb lassen sich Berechtigungen nicht dauerhaft speichern oder widerrufen.
        [unnamed] Die ID des Computers kann nicht gelesen werden, deshalb lassen sich Berechtigungen nicht dauerhaft speichern oder widerrufen.
       *[other] Die ID von { $computer } kann nicht gelesen werden, deshalb lassen sich Berechtigungen nicht dauerhaft speichern oder widerrufen.
    }
    .help = { $computer ->
        [here] Starte diesen Computer neu. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
        [unnamed] Starte den Computer neu. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
       *[other] Starte { $computer } neu. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
    }
shared_permissions_nearly_full = Für Änderungen an den gemeinsamen Berechtigungen deiner Computer ist fast kein Platz mehr. Noch funktioniert alles.
    .help = Durch Widerrufen wird kein Platz frei. Hol dir Hilfe auf cortexkit.io/support, bevor alles voll ist.
action_doesnt_end = Eine Aktion in einer App oder einem Browser endet nicht, deshalb müssen die nächsten vielleicht warten.
    .help = Falls das länger als ein paar Minuten dauert, starte „{ -browser-and-computer-use }“ neu.
action_takes_long = Eine Aktion eines Fonsos in einer App oder einem Browser dauert ungewöhnlich lange, deshalb müssen andere vielleicht warten.
    .help = Falls sie nicht endet, starte „{ -browser-and-computer-use }“ neu.
answers_slowly = „{ -browser-and-computer-use }“ antwortet im Moment langsam, deshalb müssen deine Fonsos vielleicht warten.
    .help = Falls das länger als ein paar Minuten dauert, starte „{ -browser-and-computer-use }“ neu.
saves_slowly = „{ -browser-and-computer-use }“ kann nur sehr langsam speichern, deshalb werden manche Aktionen deiner Fonsos abgelehnt.
    .help = { $computer ->
        [here] Falls das so bleibt, prüfe, ob der Speicher voll ist, und starte diesen Computer neu.
        [unnamed] Falls das so bleibt, prüfe, ob der Speicher voll ist, und starte den Computer neu.
       *[other] Falls das so bleibt, prüfe, ob der Speicher voll ist, und starte { $computer } neu.
    }
abilities_being_checked = Die Liste der installierten Fähigkeiten wird gerade geprüft.
    .help = Versuch es gleich noch einmal.
ability_changed = Diese Fähigkeit oder das, was du dafür auswählen kannst, hat sich inzwischen geändert.
    .help = Sieh sie dir noch einmal an, bevor du sie einschaltest.
ability_copy_invalid = Diese Fähigkeit funktioniert nicht, weil ihre Dateien fehlen oder verändert wurden.
    .help = Entferne die Fähigkeit und installiere sie noch einmal.
ability_host_unavailable = Diese Version von „{ -browser-and-computer-use }“ kann nur eingebaute Fähigkeiten verwenden, keine zusätzlich installierten.
    .help = Verwende eine eingebaute Fähigkeit oder aktualisiere „{ -browser-and-computer-use }“.
ability_not_installed = Diese Fähigkeit ist nicht mehr installiert.
    .help = Installiere sie noch einmal, falls du sie noch verwenden willst.
ability_permissions_newer = Eine neuere Version von „{ -browser-and-computer-use }“ hat gespeichert, welche Fähigkeiten eingeschaltet sind. Die derzeit verwendete Version kann das nicht lesen.
    .help = Aktualisiere „{ -browser-and-computer-use }“.
ability_permissions_not_saved = Die Änderung konnte nicht gespeichert werden.
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist. Sieh dann nach, ob die Fähigkeit ein- oder ausgeschaltet ist.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist. Sieh dann nach, ob die Fähigkeit ein- oder ausgeschaltet ist.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist. Sieh dann nach, ob die Fähigkeit ein- oder ausgeschaltet ist.
    }
ability_permissions_unreadable = „{ -browser-and-computer-use }“ kann nicht lesen, welche Fähigkeiten eingeschaltet sind. Deshalb lässt sich keine verwenden, einschalten oder ausschalten.
    .help = Lass { -cortexkit } sich selbst prüfen. Es sagt dir, was zu tun ist.
ability_unknown = { $computer ->
        [here] Diese Fähigkeit gibt es auf diesem Computer nicht.
        [unnamed] Diese Fähigkeit gibt es auf dem Computer nicht.
       *[other] Diese Fähigkeit gibt es auf { $computer } nicht.
    }
    .help = Sieh dir die Liste der Fähigkeiten noch einmal an.
ability_version_revoked = Der Herausgeber hat diese Version der Fähigkeit zurückgezogen.
    .help = Entferne die Fähigkeit oder installiere eine korrigierte Version.
address_invalid = Das ist keine einzelne, vollständige E-Mail-Adresse.
    .help = Gib eine einzige E-Mail-Adresse ein, zum Beispiel billing@example.com.
address_taken = Diese E-Mail-Adresse ist schon einem anderen Fonso zugeordnet.
    .help = Gib eine andere ein oder schalte die Fähigkeit zuerst bei dem anderen Fonso aus.
nothing_to_pick = { $computer ->
        [here] Auf diesem Computer gibt es nichts, was du für diese Fähigkeit auswählen könntest.
        [unnamed] Auf dem Computer gibt es nichts, was du für diese Fähigkeit auswählen könntest.
       *[other] Auf { $computer } gibt es nichts, was du für diese Fähigkeit auswählen könntest.
    }
    .help = Füg zuerst etwas hinzu, zum Beispiel einen Kalender. Versuch es dann noch einmal.
platform_unlisted = { $computer ->
        [here] Der Herausgeber bietet diese Fähigkeit für das System dieses Computers nicht an.
        [unnamed] Der Herausgeber bietet diese Fähigkeit für das System des Computers nicht an.
       *[other] Der Herausgeber bietet diese Fähigkeit für das System von { $computer } nicht an.
    }
    .help = Verwende sie auf einem Computer, den sie unterstützt.
reach_unenforceable = { $computer ->
        [here] „{ -browser-and-computer-use }“ kann auf diesem Computer nicht sicherstellen, dass diese Fähigkeit nur die erlaubten Apps und Websites verwendet. Deshalb bleibt sie ausgeschaltet.
        [unnamed] „{ -browser-and-computer-use }“ kann auf dem Computer nicht sicherstellen, dass diese Fähigkeit nur die erlaubten Apps und Websites verwendet. Deshalb bleibt sie ausgeschaltet.
       *[other] „{ -browser-and-computer-use }“ kann auf { $computer } nicht sicherstellen, dass diese Fähigkeit nur die erlaubten Apps und Websites verwendet. Deshalb bleibt sie ausgeschaltet.
    }
    .help = Verwende diese Fähigkeit auf einem anderen Computer.
mail_may_still_finish = Was du ausgeschaltet oder widerrufen hast, gilt nicht mehr. Höchstens eine E-Mail, die Apple Mail schon hatte, wird noch gesendet oder als Entwurf gespeichert.
records_not_moved = { $computer ->
        [here] Die Aufzeichnung der letzten Aktionen auf diesem Computer kann nicht gelesen oder verschoben werden. Deshalb wird nichts aus einer Sicherung zurückgeholt, und alles bleibt, wie es ist.
        [unnamed] Die Aufzeichnung der letzten Aktionen auf einem deiner Computer kann nicht gelesen oder verschoben werden. Deshalb wird nichts aus einer Sicherung zurückgeholt, und alles bleibt, wie es ist.
       *[other] Die Aufzeichnung der letzten Aktionen auf { $computer } kann nicht gelesen oder verschoben werden. Deshalb wird nichts aus einer Sicherung zurückgeholt, und alles bleibt, wie es ist.
    }
    .help = Sieh nach, ob der Datenträger voll ist, starte „{ -browser-and-computer-use }“ neu und versuche es noch einmal.
store_setup_needed = { $store ->
        [calendar] „{ -browser-and-computer-use }“ darf deine Kalender noch nicht lesen.
        [contacts] „{ -browser-and-computer-use }“ darf deine Kontakte noch nicht lesen.
        [mail] „{ -browser-and-computer-use }“ darf deine E-Mails noch nicht lesen.
        [messages] „{ -browser-and-computer-use }“ darf deine Chats in „Nachrichten“ noch nicht lesen.
        [notes] „{ -browser-and-computer-use }“ darf deine Notizen in „Notizen“ noch nicht lesen.
        [reminders] „{ -browser-and-computer-use }“ darf deine Erinnerungen noch nicht lesen.
       *[other] „{ -browser-and-computer-use }“ darf das noch nicht lesen.
    }
    .help = { $computer ->
        [here] Erlaube es direkt auf diesem Computer und versuch es dann noch einmal.
        [unnamed] Erlaube es direkt auf dem Computer und versuch es dann noch einmal.
       *[other] Erlaube es direkt auf { $computer } und versuch es dann noch einmal.
    }
store_setup_declined = { $store ->
        [calendar] „{ -browser-and-computer-use }“ hat keinen Zugriff auf deine Kalender bekommen.
        [contacts] „{ -browser-and-computer-use }“ hat keinen Zugriff auf deine Kontakte bekommen.
        [mail] „{ -browser-and-computer-use }“ hat keinen Zugriff auf deine E-Mails bekommen.
        [messages] „{ -browser-and-computer-use }“ hat keinen Zugriff auf deine Chats in „Nachrichten“ bekommen.
        [notes] „{ -browser-and-computer-use }“ hat keinen Zugriff auf deine Notizen in „Notizen“ bekommen.
        [reminders] „{ -browser-and-computer-use }“ hat keinen Zugriff auf deine Erinnerungen bekommen.
       *[other] „{ -browser-and-computer-use }“ hat keinen Zugriff darauf bekommen.
    }
    .help = { $computer ->
        [here] Erlaube den Zugriff in den Systemeinstellungen dieses Computers und versuch es dann noch einmal.
        [unnamed] Erlaube den Zugriff in den Systemeinstellungen des Computers und versuch es dann noch einmal.
       *[other] Erlaube den Zugriff in den Systemeinstellungen von { $computer } und versuch es dann noch einmal.
    }
store_slow = { $store ->
        [calendar] Es hat zu lange gedauert, deine Kalender zu lesen.
        [contacts] Es hat zu lange gedauert, deine Kontakte zu lesen.
        [mail] Es hat zu lange gedauert, deine E-Mails zu lesen.
        [messages] Es hat zu lange gedauert, deine Chats in „Nachrichten“ zu lesen.
        [notes] Es hat zu lange gedauert, deine Notizen in „Notizen“ zu lesen.
        [reminders] Es hat zu lange gedauert, deine Erinnerungen zu lesen.
       *[other] Es hat zu lange gedauert, das zu lesen.
    }
    .help = Versuch es gleich noch einmal.
store_unsupported = { $computer ->
        [here] { $store ->
            [calendar] Deine Kalender können mit dem System dieses Computers nicht gelesen werden.
            [contacts] Deine Kontakte können mit dem System dieses Computers nicht gelesen werden.
            [mail] Deine E-Mails können mit dem System dieses Computers nicht gelesen werden.
            [messages] Deine Chats in „Nachrichten“ können mit dem System dieses Computers nicht gelesen werden.
            [notes] Deine Notizen in „Notizen“ können mit dem System dieses Computers nicht gelesen werden.
            [reminders] Deine Erinnerungen können mit dem System dieses Computers nicht gelesen werden.
           *[other] Das kann mit dem System dieses Computers nicht gelesen werden.
        }
        [unnamed] { $store ->
            [calendar] Deine Kalender können mit dem System des Computers nicht gelesen werden.
            [contacts] Deine Kontakte können mit dem System des Computers nicht gelesen werden.
            [mail] Deine E-Mails können mit dem System des Computers nicht gelesen werden.
            [messages] Deine Chats in „Nachrichten“ können mit dem System des Computers nicht gelesen werden.
            [notes] Deine Notizen in „Notizen“ können mit dem System des Computers nicht gelesen werden.
            [reminders] Deine Erinnerungen können mit dem System des Computers nicht gelesen werden.
           *[other] Das kann mit dem System des Computers nicht gelesen werden.
        }
       *[other] { $store ->
            [calendar] Deine Kalender können mit dem System von { $computer } nicht gelesen werden.
            [contacts] Deine Kontakte können mit dem System von { $computer } nicht gelesen werden.
            [mail] Deine E-Mails können mit dem System von { $computer } nicht gelesen werden.
            [messages] Deine Chats in „Nachrichten“ können mit dem System von { $computer } nicht gelesen werden.
            [notes] Deine Notizen in „Notizen“ können mit dem System von { $computer } nicht gelesen werden.
            [reminders] Deine Erinnerungen können mit dem System von { $computer } nicht gelesen werden.
           *[other] Das kann mit dem System von { $computer } nicht gelesen werden.
        }
    }
    .help = Vielleicht hilft ein Update des Systems. Sonst verwende einen anderen Computer.
store_format_unknown = { $store ->
        [calendar] Deine Kalender können nicht gelesen werden, weil diese Version von „{ -browser-and-computer-use }“ nicht weiß, wie sie gespeichert sind.
        [contacts] Deine Kontakte können nicht gelesen werden, weil diese Version von „{ -browser-and-computer-use }“ nicht weiß, wie sie gespeichert sind.
        [mail] Deine E-Mails können nicht gelesen werden, weil diese Version von „{ -browser-and-computer-use }“ nicht weiß, wie sie gespeichert sind.
        [messages] Deine Chats in „Nachrichten“ können nicht gelesen werden, weil diese Version von „{ -browser-and-computer-use }“ nicht weiß, wie sie gespeichert sind.
        [notes] Deine Notizen in „Notizen“ können nicht gelesen werden, weil diese Version von „{ -browser-and-computer-use }“ nicht weiß, wie sie gespeichert sind.
        [reminders] Deine Erinnerungen können nicht gelesen werden, weil diese Version von „{ -browser-and-computer-use }“ nicht weiß, wie sie gespeichert sind.
       *[other] Das kann nicht gelesen werden, weil diese Version von „{ -browser-and-computer-use }“ nicht weiß, wie es gespeichert ist.
    }
    .help = Aktualisiere „{ -browser-and-computer-use }“.
store_failed = { $store ->
        [calendar] Deine Kalender können im Moment nicht gelesen werden.
        [contacts] Deine Kontakte können im Moment nicht gelesen werden.
        [mail] Deine E-Mails können im Moment nicht gelesen werden.
        [messages] Deine Chats in „Nachrichten“ können im Moment nicht gelesen werden.
        [notes] Deine Notizen in „Notizen“ können im Moment nicht gelesen werden.
        [reminders] Deine Erinnerungen können im Moment nicht gelesen werden.
       *[other] Das kann im Moment nicht gelesen werden.
    }
    .help = Versuch es gleich noch einmal. Falls das so bleibt, prüfe, ob die App mit diesen Daten noch funktioniert.
reader_unverified = { $store ->
        [calendar] Deine Kalender können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
        [contacts] Deine Kontakte können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
        [mail] Deine E-Mails können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
        [messages] Deine Chats in „Nachrichten“ können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
        [notes] Deine Notizen in „Notizen“ können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
        [reminders] Deine Erinnerungen können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
       *[other] Das kann nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
    }
    .help = Aktualisiere „{ -browser-and-computer-use }“ oder installiere es noch einmal.
mail_missing = { $computer ->
        [here] In Apple Mail auf diesem Computer gibt es keine E-Mails.
        [unnamed] In Apple Mail auf dem Computer gibt es keine E-Mails.
       *[other] In Apple Mail auf { $computer } gibt es keine E-Mails.
    }
    .help = { $computer ->
        [here] Öffne Mail auf diesem Computer, füg ein E-Mail-Konto hinzu und warte, bis deine E-Mails da sind. Versuch es dann noch einmal.
        [unnamed] Öffne Mail auf dem Computer, füg ein E-Mail-Konto hinzu und warte, bis deine E-Mails da sind. Versuch es dann noch einmal.
       *[other] Öffne Mail auf { $computer }, füg ein E-Mail-Konto hinzu und warte, bis deine E-Mails da sind. Versuch es dann noch einmal.
    }
messages_missing = { $computer ->
        [here] In „Nachrichten“ auf diesem Computer gibt es keine Chats.
        [unnamed] In „Nachrichten“ auf dem Computer gibt es keine Chats.
       *[other] In „Nachrichten“ auf { $computer } gibt es keine Chats.
    }
    .help = { $computer ->
        [here] Öffne „Nachrichten“ auf diesem Computer, melde dich an und warte, bis deine Chats da sind. Versuch es dann noch einmal.
        [unnamed] Öffne „Nachrichten“ auf dem Computer, melde dich an und warte, bis deine Chats da sind. Versuch es dann noch einmal.
       *[other] Öffne „Nachrichten“ auf { $computer }, melde dich an und warte, bis deine Chats da sind. Versuch es dann noch einmal.
    }
calendar_missing = { $computer ->
        [here] Auf diesem Computer gibt es keinen Kalender, der gelesen werden kann.
        [unnamed] Auf dem Computer gibt es keinen Kalender, der gelesen werden kann.
       *[other] Auf { $computer } gibt es keinen Kalender, der gelesen werden kann.
    }
    .help = Installiere GNOME Calendar oder Evolution und füg einen Kalender hinzu. Versuch es dann noch einmal.
reminders_missing = { $computer ->
        [here] Auf diesem Computer gibt es keine Aufgabenliste, die gelesen werden kann.
        [unnamed] Auf dem Computer gibt es keine Aufgabenliste, die gelesen werden kann.
       *[other] Auf { $computer } gibt es keine Aufgabenliste, die gelesen werden kann.
    }
    .help = Installiere Evolution und füg eine Aufgabenliste hinzu. Versuch es dann noch einmal.
contacts_missing = { $computer ->
        [here] Auf diesem Computer gibt es kein Adressbuch, das gelesen werden kann.
        [unnamed] Auf dem Computer gibt es kein Adressbuch, das gelesen werden kann.
       *[other] Auf { $computer } gibt es kein Adressbuch, das gelesen werden kann.
    }
    .help = Installiere GNOME Contacts oder Evolution und füg ein Adressbuch hinzu. Versuch es dann noch einmal.
check_declined = Bei „Bestätige, dass du es bist“ wurde mit Nein geantwortet, oder es hat zu oft nicht geklappt.
    .help = Versuch es noch einmal, falls du die Fähigkeit noch einschalten willst.
check_not_completed = „Bestätige, dass du es bist“ wurde geschlossen, oder niemand hat rechtzeitig geantwortet.
    .help = Versuch es noch einmal und beantworte dann die Frage.
check_unavailable = { $computer ->
        [here] „Bestätige, dass du es bist“ kann auf diesem Computer im Moment nicht angezeigt werden.
        [unnamed] „Bestätige, dass du es bist“ kann auf dem Computer im Moment nicht angezeigt werden.
       *[other] „Bestätige, dass du es bist“ kann auf { $computer } im Moment nicht angezeigt werden.
    }
    .help = { $computer ->
        [here] Falls der Bildschirm dieses Computers gesperrt ist, entsperre ihn. Versuch es dann noch einmal.
        [unnamed] Falls der Bildschirm des Computers gesperrt ist, entsperre ihn. Versuch es dann noch einmal.
       *[other] Falls der Bildschirm von { $computer } gesperrt ist, entsperre ihn. Versuch es dann noch einmal.
    }
check_failed = „Bestätige, dass du es bist“ konnte wegen eines Fehlers von uns nicht angezeigt werden.
    .help = Versuch es noch einmal. Falls das so bleibt, sieh nach, ob es eine neuere Version gibt.
deny_needs_your_device = Du hast das auf mehreren deiner Computer verboten, deshalb lässt sich das Verbot nicht einfach aufheben.
    .help = Wähle dafür „Wieder erlauben“ und bestätige, dass du es bist.
email_permissions_unavailable = Was du für das Senden von E-Mails erlaubt oder verboten hast, kann im Moment weder gelesen noch geändert werden.
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist. Versuch es dann noch einmal.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist. Versuch es dann noch einmal.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist. Versuch es dann noch einmal.
    }
permission_gone = Diese Berechtigung gibt es nicht mehr, oder sie gilt nur auf einem Computer.
    .help = Sieh dir deine Berechtigungen noch einmal an.
permission_not_removed = Der Widerruf konnte nicht gespeichert werden, deshalb gilt diese Berechtigung vielleicht noch.
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist, und versuch es dann noch einmal. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist, und versuch es dann noch einmal. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist, und versuch es dann noch einmal. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
    }
shared_permission_unusable = { $computer ->
        [here] Das ist eine gemeinsame Berechtigung deiner Computer, aber dieser Computer kann sie nicht verwenden.
        [unnamed] Das ist eine gemeinsame Berechtigung deiner Computer, aber einer davon kann sie nicht verwenden.
       *[other] Das ist eine gemeinsame Berechtigung deiner Computer, aber { $computer } kann sie nicht verwenden.
    }
    .help = { $computer ->
        [here] Prüfe, ob dieser Computer noch mit deinen anderen Computern verbunden ist.
        [unnamed] Prüfe, ob der Computer noch mit deinen anderen Computern verbunden ist.
       *[other] Prüfe, ob { $computer } noch mit deinen anderen Computern verbunden ist.
    }
data_newer = { $computer ->
        [here] Eine neuere Version von „{ -browser-and-computer-use }“ hat auf diesem Computer ihre Daten gespeichert. Die derzeit verwendete Version kann sie nicht öffnen.
        [unnamed] Eine neuere Version von „{ -browser-and-computer-use }“ hat auf dem Computer ihre Daten gespeichert. Die derzeit verwendete Version kann sie nicht öffnen.
       *[other] Eine neuere Version von „{ -browser-and-computer-use }“ hat auf { $computer } ihre Daten gespeichert. Die derzeit verwendete Version kann sie nicht öffnen.
    }
    .help = Aktualisiere „{ -browser-and-computer-use }“.
data_unreadable = { $computer ->
        [here] „{ -browser-and-computer-use }“ kann auf diesem Computer einen Teil der eigenen Daten nicht lesen, zum Beispiel Berechtigungen. Deshalb wird manches abgelehnt, worum deine Fonsos bitten. Was du verboten hast, bleibt verboten.
        [unnamed] „{ -browser-and-computer-use }“ kann auf dem Computer einen Teil der eigenen Daten nicht lesen, zum Beispiel Berechtigungen. Deshalb wird manches abgelehnt, worum deine Fonsos bitten. Was du verboten hast, bleibt verboten.
       *[other] „{ -browser-and-computer-use }“ kann auf { $computer } einen Teil der eigenen Daten nicht lesen, zum Beispiel Berechtigungen. Deshalb wird manches abgelehnt, worum deine Fonsos bitten. Was du verboten hast, bleibt verboten.
    }
    .help = Stell „{ -browser-and-computer-use }“ aus einer Sicherung wieder her.
data_folder_open = { $computer ->
        [here] Andere Benutzerkonten auf diesem Computer können lesen, was „{ -browser-and-computer-use }“ gespeichert hat.
        [unnamed] Andere Benutzerkonten auf dem Computer können lesen, was „{ -browser-and-computer-use }“ gespeichert hat.
       *[other] Andere Benutzerkonten auf { $computer } können lesen, was „{ -browser-and-computer-use }“ gespeichert hat.
    }
    .help = Lass { -cortexkit } sich selbst prüfen. Es kann das künftig verhindern.
permission_folder_unsafe = { $computer ->
        [here] Deine gespeicherten Berechtigungen gelten im Moment nicht, weil andere Benutzerkonten auf diesem Computer sie ändern könnten.
        [unnamed] Deine gespeicherten Berechtigungen gelten im Moment nicht, weil andere Benutzerkonten auf dem Computer sie ändern könnten.
       *[other] Deine gespeicherten Berechtigungen gelten im Moment nicht, weil andere Benutzerkonten auf { $computer } sie ändern könnten.
    }
    .help = { $folder ->
        [missing] Sorge dafür, dass nur dein eigenes Benutzerkonto den Ordner ändern kann, in dem sie gespeichert sind. Starte dann „{ -browser-and-computer-use }“ neu.
       *[other] Sorge dafür, dass nur dein eigenes Benutzerkonto { $folder } ändern kann. Starte dann „{ -browser-and-computer-use }“ neu.
    }
fonso_browser_moved = { $computer ->
        [here] Deine Fonsos können ihren Browser auf diesem Computer nicht öffnen, weil sein Ordner verschoben oder aus einer Sicherung zurückgeholt wurde.
        [unnamed] Deine Fonsos können ihren Browser auf dem Computer nicht öffnen, weil sein Ordner verschoben oder aus einer Sicherung zurückgeholt wurde.
       *[other] Deine Fonsos können ihren Browser auf { $computer } nicht öffnen, weil sein Ordner verschoben oder aus einer Sicherung zurückgeholt wurde.
    }
    .help = Bitte einen Fonso, seinen Browser zu verwenden. Du bekommst dann eine Genehmigungskarte und kannst dort angeben, dass der Ordner der richtige ist.
calendar_reader_missing = { $computer ->
        [here] Auf diesem Computer fehlt ein Teil von „{ -browser-and-computer-use }“, deshalb können deine Fonsos deine Kalender, Erinnerungen und Kontakte nicht lesen.
        [unnamed] Auf dem Computer fehlt ein Teil von „{ -browser-and-computer-use }“, deshalb können deine Fonsos deine Kalender, Erinnerungen und Kontakte nicht lesen.
       *[other] Auf { $computer } fehlt ein Teil von „{ -browser-and-computer-use }“, deshalb können deine Fonsos deine Kalender, Erinnerungen und Kontakte nicht lesen.
    }
    .help = Führe die Einrichtung von „{ -browser-and-computer-use }“ noch einmal aus. Damit kommt der fehlende Teil zurück.
mail_reader_missing = { $computer ->
        [here] Auf diesem Computer fehlt ein Teil von „{ -browser-and-computer-use }“, deshalb können deine Fonsos deine E-Mails und deine Chats in „Nachrichten“ nicht lesen.
        [unnamed] Auf dem Computer fehlt ein Teil von „{ -browser-and-computer-use }“, deshalb können deine Fonsos deine E-Mails und deine Chats in „Nachrichten“ nicht lesen.
       *[other] Auf { $computer } fehlt ein Teil von „{ -browser-and-computer-use }“, deshalb können deine Fonsos deine E-Mails und deine Chats in „Nachrichten“ nicht lesen.
    }
    .help = Führe die Einrichtung von „{ -browser-and-computer-use }“ noch einmal aus. Damit kommt der fehlende Teil zurück.
mail_text_may_be_left = { $computer ->
        [here] Der Text einer E-Mail steht vielleicht noch in Mail auf diesem Computer, und zwar als Signatur „Alfonso temporary text“.
        [unnamed] Der Text einer E-Mail steht vielleicht noch in Mail auf dem Computer, und zwar als Signatur „Alfonso temporary text“.
       *[other] Der Text einer E-Mail steht vielleicht noch in Mail auf { $computer }, und zwar als Signatur „Alfonso temporary text“.
    }
    .help = { $computer ->
        [here] Öffne Mail auf diesem Computer. Wenn Alfonso Mail steuern darf, entfernt die App dann die Signatur. Sonst lösche sie in den Einstellungen von Mail.
        [unnamed] Öffne Mail auf dem Computer. Wenn Alfonso Mail steuern darf, entfernt die App dann die Signatur. Sonst lösche sie in den Einstellungen von Mail.
       *[other] Öffne Mail auf { $computer }. Wenn Alfonso Mail steuern darf, entfernt die App dann die Signatur. Sonst lösche sie in den Einstellungen von Mail.
    }
chrome_folder_open = { $computer ->
        [here] Andere Programme auf diesem Computer können die Chrome-Installation deiner Fonsos verändern. Alfonso prüft nur die Hauptdatei von Chrome und würde deshalb nicht jede Änderung bemerken.
        [unnamed] Andere Programme auf dem Computer können die Chrome-Installation deiner Fonsos verändern. Alfonso prüft nur die Hauptdatei von Chrome und würde deshalb nicht jede Änderung bemerken.
       *[other] Andere Programme auf { $computer } können die Chrome-Installation deiner Fonsos verändern. Alfonso prüft nur die Hauptdatei von Chrome und würde deshalb nicht jede Änderung bemerken.
    }
    .help = Installiere Chrome für alle Benutzer des Computers. Dann ist es davor geschützt.
chrome_folder_not_checked = { $computer ->
        [here] Es konnte nicht geprüft werden, ob andere Programme auf diesem Computer die Chrome-Installation deiner Fonsos verändern können. Das heißt nicht, dass etwas nicht stimmt.
        [unnamed] Es konnte nicht geprüft werden, ob andere Programme auf dem Computer die Chrome-Installation deiner Fonsos verändern können. Das heißt nicht, dass etwas nicht stimmt.
       *[other] Es konnte nicht geprüft werden, ob andere Programme auf { $computer } die Chrome-Installation deiner Fonsos verändern können. Das heißt nicht, dass etwas nicht stimmt.
    }
chrome_for_everyone_not_used = { $computer ->
        [here] Auf diesem Computer gibt es eine Chrome-Installation, die vor Änderungen geschützt ist, aber deine Fonsos verwenden eine andere.
        [unnamed] Auf dem Computer gibt es eine Chrome-Installation, die vor Änderungen geschützt ist, aber deine Fonsos verwenden eine andere.
       *[other] Auf { $computer } gibt es eine Chrome-Installation, die vor Änderungen geschützt ist, aber deine Fonsos verwenden eine andere.
    }
    .help = Wähle die Chrome-Installation für alle Benutzer.
fonso_chrome_left_open = { $computer ->
        [here] Ein Chrome-Fenster, das für einen Fonso geöffnet wurde, ist auf diesem Computer vielleicht noch offen.
        [unnamed] Ein Chrome-Fenster, das für einen Fonso geöffnet wurde, ist auf dem Computer vielleicht noch offen.
       *[other] Ein Chrome-Fenster, das für einen Fonso geöffnet wurde, ist auf { $computer } vielleicht noch offen.
    }
    .help = Du erkennst es daran, dass deine Lesezeichen und Anmeldungen darin fehlen. Schließ es oder starte „{ -browser-and-computer-use }“ neu.
fonso_chrome_not_checked = { $computer ->
        [here] Es ließ sich nicht feststellen, ob ein Chrome-Fenster, das auf diesem Computer für einen Fonso geöffnet wurde, noch verwendet wird. Das heißt nicht, dass etwas nicht stimmt.
        [unnamed] Es ließ sich nicht feststellen, ob ein Chrome-Fenster, das auf dem Computer für einen Fonso geöffnet wurde, noch verwendet wird. Das heißt nicht, dass etwas nicht stimmt.
       *[other] Es ließ sich nicht feststellen, ob ein Chrome-Fenster, das auf { $computer } für einen Fonso geöffnet wurde, noch verwendet wird. Das heißt nicht, dass etwas nicht stimmt.
    }
    .help = Falls das so bleibt, starte „{ -browser-and-computer-use }“ neu.

a_browser_on_this_computer = Ein Browser auf diesem Computer.
ability_all_chats = { $ability }: Alle Chats
ability_with_count = { $ability }: { $noun ->
    [noun_app] { $count ->
        [one] { $count } App
       *[other] { $count } Apps
    }
    [noun_calendar] { $count } Kalender
    [noun_chat] { $count ->
        [one] { $count } Chat
       *[other] { $count } Chats
    }
    [noun_command] { $count ->
        [one] { $count } Befehl
       *[other] { $count } Befehle
    }
    [noun_contact_group] { $count ->
        [one] { $count } Kontaktliste
       *[other] { $count } Kontaktlisten
    }
    [noun_mail_command] { $count ->
        [one] { $count } Mail-Befehl
       *[other] { $count } Mail-Befehle
    }
    [noun_mailbox] { $count ->
        [one] { $count } Postfach
       *[other] { $count } Postfächer
    }
    [noun_note_folder] { $count } Notizordner
    [noun_reminder_list] { $count ->
        [one] { $count } Erinnerungsliste
       *[other] { $count } Erinnerungslisten
    }
   *[noun_site] { $count ->
        [one] { $count } Website
       *[other] { $count } Websites
    }
 }
ability_with_two_counts = { $ability }: { $noun ->
    [noun_app] { $count ->
        [one] { $count } App
       *[other] { $count } Apps
    }
    [noun_calendar] { $count } Kalender
    [noun_chat] { $count ->
        [one] { $count } Chat
       *[other] { $count } Chats
    }
    [noun_command] { $count ->
        [one] { $count } Befehl
       *[other] { $count } Befehle
    }
    [noun_contact_group] { $count ->
        [one] { $count } Kontaktliste
       *[other] { $count } Kontaktlisten
    }
    [noun_mail_command] { $count ->
        [one] { $count } Mail-Befehl
       *[other] { $count } Mail-Befehle
    }
    [noun_mailbox] { $count ->
        [one] { $count } Postfach
       *[other] { $count } Postfächer
    }
    [noun_note_folder] { $count } Notizordner
    [noun_reminder_list] { $count ->
        [one] { $count } Erinnerungsliste
       *[other] { $count } Erinnerungslisten
    }
   *[noun_site] { $count ->
        [one] { $count } Website
       *[other] { $count } Websites
    }
 } und { $second_noun ->
    [noun_app] { $second_count ->
        [one] { $second_count } App
       *[other] { $second_count } Apps
    }
    [noun_calendar] { $second_count } Kalender
    [noun_chat] { $second_count ->
        [one] { $second_count } Chat
       *[other] { $second_count } Chats
    }
    [noun_command] { $second_count ->
        [one] { $second_count } Befehl
       *[other] { $second_count } Befehle
    }
    [noun_contact_group] { $second_count ->
        [one] { $second_count } Kontaktliste
       *[other] { $second_count } Kontaktlisten
    }
    [noun_mail_command] { $second_count ->
        [one] { $second_count } Mail-Befehl
       *[other] { $second_count } Mail-Befehle
    }
    [noun_mailbox] { $second_count ->
        [one] { $second_count } Postfach
       *[other] { $second_count } Postfächer
    }
    [noun_note_folder] { $second_count } Notizordner
    [noun_reminder_list] { $second_count ->
        [one] { $second_count } Erinnerungsliste
       *[other] { $second_count } Erinnerungslisten
    }
   *[noun_site] { $second_count ->
        [one] { $second_count } Website
       *[other] { $second_count } Websites
    }
 }
access_on_listed_sites = { $access ->
    [browse] Surfen auf den auf dieser Karte genannten Websites
    [edit] Bearbeiten auf den auf dieser Karte genannten Websites
   *[full] Voller Website-Zugriff auf den auf dieser Karte genannten Websites
 }
access_on_public_sites = { $access ->
    [browse] Surfen auf allen öffentlichen Websites
    [edit] Bearbeiten auf allen öffentlichen Websites
   *[full] Voller Website-Zugriff auf allen öffentlichen Websites
 }
accessibility = Barrierefreiheit
account = Konto
account_without_junk = { $account ->
    [missing] { $number ->
        [missing] { $address ->
            [missing] Weiteres Konto · alle Postfächer außer Junk, Spam und Papierkorb
           *[other] Weiteres Konto ({ $address }) · alle Postfächer außer Junk, Spam und Papierkorb
        }
       *[other] { $address ->
            [missing] Weiteres Konto { $number } · alle Postfächer außer Junk, Spam und Papierkorb
           *[other] Weiteres Konto { $number } ({ $address }) · alle Postfächer außer Junk, Spam und Papierkorb
        }
    }
   *[other] { $address ->
        [missing] { $account } · alle Postfächer außer Junk, Spam und Papierkorb
       *[other] { $account } ({ $address }) · alle Postfächer außer Junk, Spam und Papierkorb
    }
 }
added_as_a_list_item = Wird als Listenpunkt hinzugefügt.
added_as_an_unticked_item = Wird als nicht abgehakter Punkt hinzugefügt.
all_chats = Alle Chats
all_public_websites_in_browser = { $browser ->
    [own] Alle öffentlichen Websites, im eigenen Browser des Fonsos.
   *[yours] Alle öffentlichen Websites, in deinem Chrome.
 }
all_public_websites_permission = Alle öffentlichen Websites: { $access ->
    [browse] Surfen
    [edit] Bearbeiten
    [full] Voller Website-Zugriff
    [read_only] Nur lesen
    [read] Lesen
    [read_and_click] Lesen und gewöhnliche Links und Schaltflächen benutzen
    [read_and_type] Lesen, tippen und Formularfelder ändern
   *[read_and_change] Lesen, Formulare ausfüllen und dauerhafte Änderungen vornehmen
 }
allow = Erlauben
allow_ability = Die Fähigkeit „{ $ability }“ erlauben?
allow_access_in_your_chrome = Zugriff in deinem Chrome erlauben?
allow_app_control = Steuerung einer App erlauben?
allow_browser_access = Zugriff im Fonso-Browser erlauben?
allow_in_app_for_a_while = { $app ->
    [missing] Für { $time } erlauben: deine Maus in einer App ohne lesbaren Namen
   *[other] Für { $time } erlauben: deine Maus in { $app }
 }
allow_mouse_and_keyboard = Steuerung von Maus und Tastatur erlauben?
allow_mouse_in_app = { $app ->
    [missing] Für { $time } Maussteuerung in einer App ohne lesbaren Namen erlauben?
   *[other] Für { $time } Maussteuerung in { $app } erlauben?
 }
allow_on_listed_sites_for_a_while = Für höchstens { $time } erlauben auf den Websites, die unten stehen
allow_on_public_sites_for_a_while = Auf allen öffentlichen Websites für höchstens { $time } erlauben
allow_on_sites_for_a_while = Für höchstens { $time } erlauben nur auf diesen Websites (ohne Subdomains): { $sites }
allow_once = Einmal erlauben
allow_this_call_once = Einmal erlauben, nur für diese eine Aktion
allow_this_takeover_once = Deine Maus und Tastatur einmal erlauben, nur für diese eine Aktion
allow_until_app_closes = Erlauben, bis die App geschlossen wird
always_allow_app = { $app ->
    [missing] Immer erlauben: eine App ohne lesbaren Namen
   *[other] Immer erlauben: { $app }
 }
always_allow_change = { $change ->
    [reminders_complete] Immer erlauben, Erinnerungen in dieser Liste als erledigt zu markieren
    [reminders_reopen] Immer erlauben, Erinnerungen in dieser Liste als nicht erledigt zu markieren
    [reminders_create] Immer erlauben, Erinnerungen in dieser Liste zu erstellen
    [reminders_edit] Immer erlauben, Erinnerungen in dieser Liste zu bearbeiten
    [events_create] Immer erlauben, Ereignisse in diesem Kalender zu erstellen
    [events_edit] Immer erlauben, Ereignisse in diesem Kalender zu bearbeiten
    [contacts_create] Immer erlauben, Kontakte im hier genannten Konto oder in der hier genannten Kontaktliste zu erstellen
    [contacts_edit] Immer erlauben, Kontakte im hier genannten Konto oder in der hier genannten Kontaktliste zu bearbeiten
    [notes_create] Immer erlauben, Notizen in diesem Ordner zu erstellen
    [notes_append] Immer erlauben, Text zu Notizen in diesem Ordner hinzuzufügen
   *[notes_edit] Immer erlauben, Text in Notizen in diesem Ordner zu ersetzen
 }
always_allow_change_note = { $change ->
    [reminders_complete] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Erinnerungen in dieser Liste als erledigt markieren, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
    [reminders_reopen] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Erinnerungen in dieser Liste als nicht erledigt markieren, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
    [reminders_create] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Erinnerungen in dieser Liste erstellen, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
    [reminders_edit] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Erinnerungen in dieser Liste bearbeiten, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
    [events_create] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Ereignisse in diesem Kalender erstellen, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
    [events_edit] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Ereignisse in diesem Kalender bearbeiten, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
    [contacts_create] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Kontakte im hier genannten Konto oder in der hier genannten Kontaktliste erstellen, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
    [contacts_edit] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Kontakte im hier genannten Konto oder in der hier genannten Kontaktliste bearbeiten, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
    [notes_create] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Notizen in diesem Ordner erstellen, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
    [notes_append] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Text zu Notizen in diesem Ordner hinzufügen, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
   *[notes_edit] „Immer erlauben“ genehmigt auch diese Änderung. Ab dann darf dieser Fonso ohne Rückfrage Text in Notizen in diesem Ordner ersetzen, bis du die Berechtigung unter „Berechtigungen“ widerrufst.
 }
always_allow_computer = Den ganzen Computer immer erlauben, außer Terminals
always_allow_emails_to = { $where ->
    [this_computer] { $fonso ->
        [missing] Senden und diesem Fonso immer erlauben, nur auf diesem Computer E-Mails an { $address } zu senden
       *[other] Senden und { $fonso } immer erlauben, nur auf diesem Computer E-Mails an { $address } zu senden
    }
   *[unsaid] { $fonso ->
        [missing] Senden und diesem Fonso immer erlauben, E-Mails an { $address } zu senden
       *[other] Senden und { $fonso } immer erlauben, E-Mails an { $address } zu senden
    }
 }
always_allow_on_listed_sites = { $where ->
    [this_computer] Immer erlauben (nur auf diesem Computer) auf den Websites, die unten stehen
   *[unsaid] Immer erlauben auf den Websites, die unten stehen
 }
always_allow_on_public_sites = { $where ->
    [this_computer] Auf allen öffentlichen Websites immer erlauben (nur auf diesem Computer)
   *[unsaid] Auf allen öffentlichen Websites immer erlauben
 }
always_allow_on_sites = { $where ->
    [this_computer] { $domains ->
        [missing] { $sites ->
            [missing] Immer erlauben (nur auf diesem Computer) auf diesen Websites
           *[other] Immer erlauben (nur auf diesem Computer) nur auf diesen Websites (ohne Subdomains): { $sites }
        }
       *[other] { $sites ->
            [missing] Immer erlauben (nur auf diesem Computer) auf diesen Websites (mit allen Subdomains): { $domains }
           *[other] Immer erlauben (nur auf diesem Computer) auf diesen Websites (mit allen Subdomains): { $domains }; nur auf diesen Websites (ohne Subdomains): { $sites }
        }
    }
   *[unsaid] { $domains ->
        [missing] { $sites ->
            [missing] Immer erlauben auf diesen Websites
           *[other] Immer erlauben nur auf diesen Websites (ohne Subdomains): { $sites }
        }
       *[other] { $sites ->
            [missing] Immer erlauben auf diesen Websites (mit allen Subdomains): { $domains }
           *[other] Immer erlauben auf diesen Websites (mit allen Subdomains): { $domains }; nur auf diesen Websites (ohne Subdomains): { $sites }
        }
    }
 }
an_app_without_a_readable_name = App ohne lesbaren Namen
another_account = { $number ->
    [missing] Weiteres Konto
   *[other] Weiteres Konto { $number }
 }
app = App
app_by_identifier = Die App { $app }
application_changed = Diese App hat sich geändert
apps_it_may_use = Apps, die verwendet werden dürfen
ask_for_app = { $app ->
    [missing] Zugriff auf eine App ohne lesbaren Namen erlauben?
   *[other] Zugriff auf { $app } erlauben?
 }
ask_for_more_website_access = { $browser ->
    [own] Eigener Browser des Fonsos
   *[yours] Dein Chrome
 }: { $access ->
    [edit] { $public ->
        [none] Berechtigung auf „Bearbeiten“ erweitern?
        [browse] Berechtigung für die auf dieser Karte genannten Websites auf „Bearbeiten“ erweitern oder „Surfen“ auf allen öffentlichen Websites erlauben?
       *[edit] Berechtigung für die auf dieser Karte genannten Websites auf „Bearbeiten“ erweitern oder „Bearbeiten“ auf allen öffentlichen Websites erlauben?
     }
   *[full] { $public ->
        [none] Berechtigung auf „Voller Website-Zugriff“ erweitern, auch für Anmelde- und Zahlungsformulare?
        [browse] Berechtigung für die auf dieser Karte genannten Websites auf „Voller Website-Zugriff“ erweitern, auch für Anmelde- und Zahlungsformulare, oder „Surfen“ auf allen öffentlichen Websites erlauben?
       *[edit] Berechtigung für die auf dieser Karte genannten Websites auf „Voller Website-Zugriff“ erweitern, auch für Anmelde- und Zahlungsformulare, oder „Bearbeiten“ auf allen öffentlichen Websites erlauben?
     }
 }
ask_for_mouse_and_keyboard = Die Steuerung deiner Maus und Tastatur erlauben?
ask_for_mouse_in_app = { $app ->
    [missing] Für { $time } erlauben, dass deine Maus in einer App ohne lesbaren Namen verwendet wird?
   *[other] Für { $time } erlauben, dass deine Maus in { $app } verwendet wird?
 }
ask_for_website_access = { $browser ->
    [own] Eigener Browser des Fonsos
   *[yours] Dein Chrome
 }: { $access ->
    [browse] { $public ->
        [none] „Surfen“ erlauben?
        [browse] „Surfen“ auf den auf dieser Karte genannten Websites erlauben oder „Surfen“ auf allen öffentlichen Websites?
       *[edit] „Surfen“ auf den auf dieser Karte genannten Websites erlauben oder „Bearbeiten“ auf allen öffentlichen Websites?
     }
    [edit] { $public ->
        [none] „Bearbeiten“ erlauben?
        [browse] „Bearbeiten“ auf den auf dieser Karte genannten Websites erlauben oder „Surfen“ auf allen öffentlichen Websites?
       *[edit] „Bearbeiten“ auf den auf dieser Karte genannten Websites erlauben oder „Bearbeiten“ auf allen öffentlichen Websites?
     }
   *[full] { $public ->
        [none] „Voller Website-Zugriff“ erlauben, auch für Anmelde- und Zahlungsformulare?
        [browse] „Voller Website-Zugriff“ auf den auf dieser Karte genannten Websites erlauben, auch für Anmelde- und Zahlungsformulare, oder „Surfen“ auf allen öffentlichen Websites?
       *[edit] „Voller Website-Zugriff“ auf den auf dieser Karte genannten Websites erlauben, auch für Anmelde- und Zahlungsformulare, oder „Bearbeiten“ auf allen öffentlichen Websites?
     }
 }
ask_to_change_item = { $change ->
    [reminders_complete] Diese Erinnerung als erledigt markieren?
    [reminders_reopen] Diese Erinnerung als nicht erledigt markieren?
    [reminders_create] Diese Erinnerung erstellen?
    [reminders_edit] Diese Erinnerung bearbeiten?
    [events_create] Dieses Ereignis erstellen?
    [events_edit] Dieses Ereignis bearbeiten?
    [contacts_create] Diesen Kontakt erstellen?
    [contacts_edit] Diesen Kontakt bearbeiten?
    [notes_create] Diese Notiz erstellen?
    [notes_append] Diesen Text zur Notiz hinzufügen?
    [notes_edit] Diesen Text in der Notiz ersetzen?
    [reminders_delete] Diese Erinnerung löschen?
    [events_delete] Dieses Ereignis löschen?
    [contacts_delete] Diesen Kontakt löschen?
   *[notes_delete] Diese Notiz löschen?
 }
ask_to_clear_the_record = Den letzten Fonso-Browser vergessen, damit sich ein neuer öffnen kann?
ask_to_copy_login = Deinen Login für { $site } in den Fonso-Browser kopieren?
ask_to_save_login = Deinen Login für { $site } im „{ -credential-vault }“ speichern?
ask_to_send_this_email = Diese E-Mail mit Apple Mail senden?
ask_to_send_this_reply = Diese Antwort mit Apple Mail senden?
ask_to_use_profiles_here = Die Profile des Fonso-Browsers am neuen Ort verwenden?
before_clearing = Davor
block_email = E-Mail-Versand blockieren
block_email_anywhere = In Apple Mail für jedes Konto den E-Mail-Versand blockieren
block_email_anywhere_to = In Apple Mail für jedes Konto den E-Mail-Versand an { $to } blockieren
block_email_anywhere_to_anyone = In Apple Mail für jedes Konto den E-Mail-Versand an beliebige Empfänger blockieren
block_email_anywhere_to_domain = In Apple Mail für jedes Konto den E-Mail-Versand an beliebige Adressen der Domain { $domain } blockieren
block_email_from_this_account = E-Mail-Versand über dieses Konto blockieren
browser = Browser
browser_checks = { $programs ->
    [none_uses_it] Kein laufendes Programm verwendet das Profil des Fonso-Browsers.
    [one_uses_it] Ein laufendes Programm verwendet das Profil des Fonso-Browsers.
   *[not_all_checked] Es konnten nicht alle laufenden Programme geprüft werden.
 } { $lock ->
    [gone] Die Sperrdatei des Browsers ist weg.
    [closed_program] Die Sperrdatei des Browsers nennt ein Programm, das schon geschlossen ist.
    [other_program] Die Sperrdatei des Browsers nennt ein Programm, das kein Browser ist.
    [running_browser] Die Sperrdatei des Browsers nennt einen Browser, der gerade läuft.
    [other_computer] Die Sperrdatei des Browsers wurde auf einem anderen Computer erstellt.
   *[unreadable] Die Sperrdatei des Browsers konnte nicht gelesen werden.
 }
browser_launched = Browser gestartet
browser_profiles_moved = Browserprofile wurden verschoben
browser_state = { $state ->
    [available] Login vorhanden
    [other_keychain] nicht kopierbar (anderer Schlüsselbund)
    [temporary] nur ein vorübergehender Login gespeichert
    [nothing_saved] nichts gespeichert
    [protected_by_system] Das Betriebssystem schützt die Daten dieses Browsers
    [unreadable] gespeicherte Logins nicht lesbar
    [safari] aus Safari nicht kopierbar
   *[not_copyable] nicht kopierbar
 }
calendars_it_may_read = Kalender, die gelesen werden dürfen
can_read = Kann lesen.
can_read_and_act = Kann lesen, Schaltflächen drücken, Felder ausfüllen und tippen.
change = Änderung
change_cannot_be_undone = { $item ->
    [reminder] Die Erinnerung hat vielleicht Angaben, die hier nicht zu sehen sind. Die Löschung lässt sich in Alfonso nicht rückgängig machen.
    [event] Das Ereignis hat vielleicht Angaben, die hier nicht zu sehen sind. Die Löschung lässt sich in Alfonso nicht rückgängig machen.
    [contact] Der Kontakt hat vielleicht Angaben, die hier nicht zu sehen sind. Die Löschung lässt sich in Alfonso nicht rückgängig machen.
   *[note] Die Notiz hat vielleicht Angaben, die hier nicht zu sehen sind. Die Löschung lässt sich in Alfonso nicht rückgängig machen.
 }
change_item = { $change ->
    [reminders_complete] Erinnerung als erledigt markieren
    [reminders_reopen] Erinnerung als nicht erledigt markieren
    [reminders_create] Erinnerung erstellen
    [reminders_edit] Erinnerung bearbeiten
    [events_create] Ereignis erstellen
    [events_edit] Ereignis bearbeiten
    [contacts_create] Kontakt erstellen
    [contacts_edit] Kontakt bearbeiten
    [notes_create] Notiz erstellen
    [notes_append] Text zu einer Notiz hinzufügen
    [notes_edit] Text in einer Notiz ersetzen
    [reminders_delete] Erinnerung löschen
    [events_delete] Ereignis löschen
    [contacts_delete] Kontakt löschen
   *[notes_delete] Notiz löschen
 }
change_permission = { $change ->
    [reminders_complete] Erinnerungen als erledigt markieren
    [reminders_reopen] Erinnerungen als nicht erledigt markieren
    [reminders_create] Erinnerungen erstellen
    [reminders_edit] Erinnerungen bearbeiten
    [events_create] Ereignisse erstellen
    [events_edit] Ereignisse bearbeiten
    [contacts_create] Kontakte erstellen
    [contacts_edit] Kontakte bearbeiten
    [notes_create] Notizen erstellen
    [notes_append] Text zu Notizen hinzufügen
    [notes_edit] Text in Notizen ersetzen
    [reminders_delete] Erinnerungen löschen
    [events_delete] Ereignisse löschen
   *[contacts_delete] Kontakte löschen
 }
change_permission_place = { $kind ->
    [list] { $place ->
        [missing] { $account ->
            [missing] Die Liste ohne Namen
           *[other] Die Liste ohne Namen ({ $account })
        }
       *[other] { $account ->
            [missing] Die Liste „{ $place }“
           *[other] Die Liste „{ $place }“ ({ $account })
        }
    }
    [calendar] { $place ->
        [missing] { $account ->
            [missing] Der Kalender ohne Namen
           *[other] Der Kalender ohne Namen ({ $account })
        }
       *[other] { $account ->
            [missing] Der Kalender „{ $place }“
           *[other] Der Kalender „{ $place }“ ({ $account })
        }
    }
    [contacts] { $place ->
        [missing] { $account ->
            [missing] Die Kontakte in einem unbenannten Konto oder einer unbenannten Kontaktliste
           *[other] Die Kontakte in einem unbenannten Konto oder einer unbenannten Kontaktliste ({ $account })
        }
       *[other] { $account ->
            [missing] Die Kontakte in „{ $place }“
           *[other] Die Kontakte in „{ $place }“ ({ $account })
        }
    }
   *[folder] { $place ->
        [missing] { $account ->
            [missing] Der Ordner ohne Namen
           *[other] Der Ordner ohne Namen ({ $account })
        }
       *[other] { $account ->
            [missing] Der Ordner „{ $place }“
           *[other] Der Ordner „{ $place }“ ({ $account })
        }
    }
 }
chats_it_may_read = Chats, die gelesen werden dürfen
checked = Was die Prüfung ergeben hat
checks_run_again = All das wird noch einmal geprüft.
choose_people_in_abilities = Wenn du stattdessen bestimmte Personen auswählen willst, schalte „{ $ability }“ unter „Fähigkeiten“ ein.
chosen_mail_accounts_also_allow_writing = Dein Fonso kann dann auch von jedem Konto, das du auswählst, E-Mails in deinem Namen schreiben.
clear_it = Vergessen
commands = Befehle
contact_groups_it_may_read = Kontaktlisten, die gelesen werden dürfen
contact_leaves_every_group = Der Kontakt wird aus seinem Konto und aus allen Kontaktlisten gelöscht, in denen er steht. Das betrifft nicht nur das Konto oder die Liste auf dieser Karte.
copy_a_login = Login kopieren
copy_login_from = Meinen Login aus { $browser } kopieren
covers = Gilt für
covers_every_app = Gilt für jede App, auch für die Übernahme deiner Maus und Tastatur.
covers_every_app_but_terminals = Gilt für jede App außer Terminals, auch für die Übernahme deiner Maus und Tastatur.
create_draft_in_mail = E-Mail-Entwürfe in Mail erstellen
decline = Ablehnen
different_apps_run_in_it = In diesem Programm können verschiedene Apps laufen. Dein Ja gilt für jede davon.
domains_are = Websites mit allen Subdomains: { $domains }
dont_allow = Nicht erlauben
dont_reply = Antwort nicht senden
dont_send = Nicht senden
email = E-Mail
email_already_answered = Diese E-Mail wurde schon beantwortet.
email_looks_automatic = Das sieht nach einer automatischen E-Mail aus. Vielleicht liest niemand die Antwort.
email_not_checked = Alfonso konnte diese E-Mail nicht prüfen. Vielleicht ist sie gefälscht oder schon beantwortet.
email_sender_not_proven = Alfonso kann nicht feststellen, ob diese E-Mail wirklich von dieser Adresse kommt.
ends_early_after_a_restart = Endet früher, falls „{ -browser-and-computer-use }“ neu startet.
export_photoshop_document = Ein geöffnetes Photoshop-Dokument nach Bilder › Alfonso exportieren
fix_the_fonso_browser = Fonso-Browser reparieren
from = Kopiert aus
front_and_pointer_in_any_app = Apps in den Vordergrund holen, darin tippen und deinen echten Mauszeiger bewegen, und zwar in jeder App auf dem Bildschirm.
i_sign_in_myself = Ich melde mich selbst an
in_a_new_empty_window = { $system ->
    [windows] Du meldest dich in einem neuen, leeren Browserfenster an. Dein eigener Browser bleibt, wie er ist. Der Ordner für diese Anmeldung besteht nur ein paar Minuten. In dieser Zeit können ihn unter Windows andere Sicherungsprogramme als das von Windows selbst mitsichern.
   *[any] Du meldest dich in einem neuen, leeren Browserfenster an. Dein eigener Browser bleibt, wie er ist.
 }
in_your_login_store = Im „{ -credential-vault }“ auf diesem Computer.
invitees_may_be_notified = Die eingeladenen Personen werden vielleicht benachrichtigt.
keep_it_locked = Gesperrt lassen
keeps_profiles = { $count ->
    [1] 1 Browserprofil bleibt erhalten.
   *[other] { $count } Browserprofile bleiben erhalten.
 }
last_browser_not_confirmed_closed = Nach einem Neustart konnte CortexKit nicht feststellen, ob der letzte Fonso-Browser geschlossen wurde.
launched_at = { $at }
let_fonso_use_ability = Darf { $fonso } die Fähigkeit „{ $ability }“ verwenden?
limit = Was davon betroffen ist
location = Neuer Speicherort
mail_adds_it_below = Mail fügt sie unter der Antwort an.
mail_drafts_uses_readable_accounts = Dein Fonso kann E-Mails nur von Konten aus schreiben, für die du das Lesen erlaubt hast.
mail_it_may_read = E-Mails, die gelesen werden dürfen
mailboxes_it_may_read = Postfächer, die gelesen werden dürfen
map_place_removed = Zum Ort des Ereignisses ist auch ein Punkt auf der Landkarte gespeichert. Diese Änderung entfernt den Punkt und lässt nur die Ortsangabe als Text stehen, falls es eine gibt.
may_sign_you_out_elsewhere = Manche Websites erlauben nur eine Anmeldung gleichzeitig. Wenn du dich hier anmeldest, wirst du auf dieser Website vielleicht in deinen anderen Browsern abgemeldet.
may_submit_forms = Der Fonso darf folgende Formulare absenden: { WORDS($forms, -cerebellum-forms) }.
mouse_by_identifier = Deine Maus in der App { $app } verwenden
mouse_control_in_app = { $app ->
    [missing] Maussteuerung in einer App ohne lesbaren Namen
   *[other] Maussteuerung in { $app }
 }
mouse_in_app_covers = { $app ->
    [missing] Deine Maus in einer App ohne lesbaren Namen, { $time } lang. Diese App kann in dieser Zeit in den Vordergrund kommen.
   *[other] Deine Maus in { $app }, { $time } lang. Diese App kann in dieser Zeit in den Vordergrund kommen.
 }
named_access_covers = { $access ->
    [browse] Surfen: Seiten lesen und auf gewöhnliche Links und Schaltflächen klicken.
    [edit] Bearbeiten: Seiten lesen, auf gewöhnliche Links und Schaltflächen klicken, tippen und Formularfelder ändern.
   *[full] Voller Website-Zugriff: Lesen, klicken, Formulare ausfüllen und dauerhafte Änderungen vornehmen. Dazu gehören Speichern, Senden und Veröffentlichen sowie das Abschicken von Anmeldeformularen, Zahlungsformularen und Formularen, die der Browser nicht vollständig prüfen kann.
 }
no_alert_for_due_time = Für diese Erinnerung erhältst du zur eingestellten Uhrzeit keine Mitteilung.
no_cookie_is_read = Der Fonso kann diese Website dann in deinem Namen nutzen. Kein Fonso und kein Hilfsagent liest die Cookies selbst.
not_audited = Von CortexKit nicht geprüft.
note = Hinweis
note_folders_it_may_read = Notizordner, die gelesen werden dürfen
notes_keeps_recently_deleted = „Notizen“ behält die Notiz bis zu 30 Tage lang im Ordner „Zuletzt gelöscht“.
nothing_would_be_different = { $item ->
    [reminder] An dieser Erinnerung würde sich nichts ändern.
    [event] An diesem Ereignis würde sich nichts ändern.
   *[contact] An diesem Kontakt würde sich nichts ändern.
 }
noun_app = App
noun_calendar = Kalender
noun_chat = Chat
noun_command = Befehl
noun_contact_group = Kontaktliste
noun_mail_command = Befehl
noun_mailbox = Postfach
noun_note_folder = Notizordner
noun_reminder_list = Erinnerungsliste
noun_site = Website
number_of_profiles = { $count }
only_fonso_profiles = Betrifft nur die Profile des Fonso-Browsers, nicht deine eigenen Browser.
only_over_https = Nur über verschlüsselte Verbindungen (HTTPS) am Standardport 443.
opened_after_sign_in = Nach der Anmeldung geöffnet
organizer_turn_on_read_only = Damit kann der Fonso nur lesen. Für Änderungen gibt es eine eigene Einstellung.
original_email = Ursprüngliche E-Mail
other_browsers = Andere Browser
other_programs_can_change_it = Andere Programme können die Dateien dieser App ändern.
permission_catching_up = Diese Berechtigung ruht, während dieser Computer nach Änderungen sucht.
photoshop_commands = Photoshop-Befehle
photoshop_export_location = Speichert ein geöffnetes Photoshop-Dokument als Bild unter Bilder › Alfonso.
photoshop_permission_prompt = macOS fragt einmal, ob „{ -browser-and-computer-use }“ Photoshop steuern darf.
privacy = Datenschutz
profiles_affected = Betroffene Profile
public_sites_ask_again = Für Aktionen, bei denen der Browser erkennt, dass sie etwas speichern, senden, veröffentlichen oder ein Formular abschicken, braucht der Fonso eine eigene Genehmigung.
publisher = Herausgeber
publisher_and_version = { $publisher } · Version { $version }
reading_and_acting_in_app = Das Lesen und Bedienen dieser App.
reminder_lists_it_may_read = Erinnerungslisten, die gelesen werden dürfen
reply = Antwort senden
reply_to_this_email = Diese E-Mail beantworten?
save_a_login = Login speichern
see_photoshop_documents = Die Namen der in Photoshop geöffneten Dokumente sehen
send = Senden
send_email = E-Mails senden
send_email_from_this_account = E-Mails von diesem Konto senden
send_email_from_to = E-Mails von { $from } an { $to } senden
send_email_from_to_anyone = E-Mails von { $from } an beliebige Empfänger senden
send_email_from_to_domain = E-Mails von { $from } an beliebige Empfänger bei { $domain } senden
send_email_in_mail = E-Mails mit Mail senden
send_email_with_apple_mail = E-Mail mit Apple Mail senden
shows_your_own_network = Diese Seite zeigt auch etwas aus deinem eigenen Netzwerk. Wenn du den Zugriff erlaubst, sieht der Fonso auch das.
sign_in_page = Anmeldeseite
signature_has_changed = Die digitale Signatur dieser App hat sich geändert, seit du die App erlaubt hast. Vielleicht ist es nicht mehr dieselbe App.
site = Website
site_can_save_by_itself = Eine Website kann Änderungen speichern, sobald der Fonso klickt oder tippt. Die Grenzen hier gelten für das, was der Fonso tut, und nicht dafür, wie die Website reagiert.
site_with_subdomains_in_browser = { $browser ->
    [own] { $site } mit allen Subdomains, im eigenen Browser des Fonsos.
   *[yours] { $site } mit allen Subdomains, in deinem Chrome.
 }
site_without_subdomains_in_browser = { $browser ->
    [own] { $site } ohne Subdomains, im eigenen Browser des Fonsos.
   *[yours] { $site } ohne Subdomains, in deinem Chrome.
 }
sites_are = Websites ohne Subdomains: { $sites }
sites_it_may_open = Websites, die geöffnet werden dürfen
storage = Speicherort
subdomains_only_over_https = Für Websites mit Subdomains: nur über verschlüsselte Verbindungen (HTTPS) am Standardport 443.
switches_accessibility_on = Das schaltet auch die Barrierefreiheit deines Desktops ein. Ohne sie können Fonsos deine Apps nicht sehen.
terminal_runs_commands = { $fonso ->
    [missing] In einem Terminal kann dieser Fonso jeden Befehl mit deinen Rechten ausführen.
   *[other] In einem Terminal kann { $fonso } jeden Befehl mit deinen Rechten ausführen.
 }
the_ability = { $ability }
the_fonso_browser_profile = Profil des Fonso-Browsers
the_fonso_browser_profiles = Profile des Fonso-Browsers
these_sites = { $sites }
time_not_recorded = Zeitpunkt nicht gespeichert
to_stop = Zum Stoppen
touch_mouse_or_keyboard = Beweg deine Maus oder drück eine Taste.
unknown = unbekannt
use_app_for_a_while = { $app ->
    [missing] Für { $time } erlauben: eine App ohne lesbaren Namen
   *[other] Für { $time } erlauben: { $app }
 }
use_computer_for_a_while = Den ganzen Computer für { $time } erlauben
use_them_here = Am neuen Ort verwenden
warning = Warnung
website_permission = { $reach ->
    [exact] { $site }
   *[with_subdomains] { $site } mit allen Subdomains
 }: { $access ->
    [browse] Surfen
    [edit] Bearbeiten
    [full] Voller Website-Zugriff
    [read_only] Nur lesen
    [read] Lesen
    [read_and_click] Lesen und gewöhnliche Links und Schaltflächen benutzen
    [read_and_type] Lesen, tippen und Formularfelder ändern
   *[read_and_change] Lesen, Formulare ausfüllen und dauerhafte Änderungen vornehmen
 }
what_access_covers = { $access ->
    [browse] Seiten lesen und auf gewöhnliche Links und Schaltflächen klicken.
    [edit] Seiten lesen, auf gewöhnliche Links und Schaltflächen klicken, tippen und Formularfelder ändern.
   *[full] Lesen, klicken, Formulare ausfüllen und dauerhafte Änderungen vornehmen. Dazu gehören Speichern, Senden und Veröffentlichen sowie das Abschicken von Anmeldeformularen, Zahlungsformularen und Formularen, die der Browser nicht vollständig prüfen kann.
 }
whole_computer = Ganzer Computer
whole_computer_with_mouse = Der ganze Computer, einschließlich deiner Maus und Tastatur
why = Grund
writing_in_apple_mail = Schreiben in Apple Mail
your_chrome = Dein Chrome
your_mouse_and_keyboard = Deine Maus und Tastatur
your_own_chrome = Dein eigenes Chrome, in dem du angemeldet bist
your_own_network = Dein eigenes Netzwerk
card_site_question = { $access ->
    [browse] { $fonso ->
        [missing] Darf dieser Fonso auf { $sites } surfen?
       *[other] Darf { $fonso } auf { $sites } surfen?
     }
    [edit] { $fonso ->
        [missing] Darf dieser Fonso auf { $sites } Text eingeben?
       *[other] Darf { $fonso } auf { $sites } Text eingeben?
     }
   *[full] { $fonso ->
        [missing] Darf dieser Fonso auf { $sites } alles tun?
       *[other] Darf { $fonso } auf { $sites } alles tun?
     }
 }
card_site_question_count = { $access ->
    [browse] { $fonso ->
        [missing] Darf dieser Fonso auf diesen { $count } Websites surfen?
       *[other] Darf { $fonso } auf diesen { $count } Websites surfen?
     }
    [edit] { $fonso ->
        [missing] Darf dieser Fonso auf diesen { $count } Websites Text eingeben?
       *[other] Darf { $fonso } auf diesen { $count } Websites Text eingeben?
     }
   *[full] { $fonso ->
        [missing] Darf dieser Fonso auf diesen { $count } Websites alles tun?
       *[other] Darf { $fonso } auf diesen { $count } Websites alles tun?
     }
 }
card_site_question_this = { $access ->
    [browse] { $fonso ->
        [missing] Darf dieser Fonso auf dieser Website surfen?
       *[other] Darf { $fonso } auf dieser Website surfen?
     }
    [edit] { $fonso ->
        [missing] Darf dieser Fonso auf dieser Website Text eingeben?
       *[other] Darf { $fonso } auf dieser Website Text eingeben?
     }
   *[full] { $fonso ->
        [missing] Darf dieser Fonso auf dieser Website alles tun?
       *[other] Darf { $fonso } auf dieser Website alles tun?
     }
 }
card_sites = Websites
card_site_own_browser = Der Fonso nutzt dafür seinen eigenen Browser.
card_site_chrome = Der Fonso nutzt dafür deinen Chrome-Browser und deine dort aktiven Anmeldungen.
card_site_browse_already = Bisher darf er dort nur surfen.
card_site_browse = Mit deiner Erlaubnis kann er Seiten lesen und gewöhnliche Links und Schaltflächen benutzen.
card_site_browse_can_save = Auf manchen Websites kann schon ein Klick etwas speichern.
card_site_edit = Mit deiner Erlaubnis kann er lesen, klicken und Felder ausfüllen. Vor dem Abschicken eines Formulars fragt er dich noch einmal, aber nur, wenn der Browser das Formular erkennt.
card_site_edit_if_allowed = Mit deiner Erlaubnis kann er lesen, klicken und Felder ausfüllen. Vor dem Abschicken eines Formulars fragt er dich noch einmal, aber nur, wenn der Browser das Formular erkennt.
card_site_local_network = Die Seite zeigt auch etwas aus deinem eigenen Netzwerk. Auch das würde { $fonso ->
    [missing] dieser Fonso
   *[other] { $fonso }
 } sehen.
card_site_edit_can_save = Auf manchen Websites kann schon das Klicken oder Tippen etwas speichern.
card_site_full = Mit deiner Erlaubnis kann er dort alles tun, was du tun kannst. Dazu gehört auch, sich anzumelden, zu bezahlen, etwas abzusenden und zu veröffentlichen.
card_allow_for_minutes = Für { $time } erlauben
card_allow_always = { $where ->
    [this_computer] Immer erlauben (nur auf diesem Computer)
   *[unsaid] Immer erlauben
 }
card_site_subdomains = { $sites ->
    [one] Auch auf allen Subdomains dieser Website.
   *[several] Auch auf allen Subdomains dieser Websites.
 }
card_site_subdomains_some = Auch auf allen Subdomains von { $sites }.
card_site_subdomains_of_domains = Auch auf { $domains } mit allen Subdomains.
card_allow_public_for_minutes = Auf allen öffentlichen Websites für { $time } erlauben
card_allow_public_always = { $where ->
    [this_computer] Auf allen öffentlichen Websites immer erlauben (nur auf diesem Computer)
   *[unsaid] Auf allen öffentlichen Websites immer erlauben
 }
card_site_public_type_not_send = Dort darf der Fonso Text eingeben, aber nichts absenden.
card_site_public_chat_exception = In Slack, Discord und Telegram fragt der Fonso dich weiterhin, bevor er Text eingibt.
card_chat_write_as_you = Der Fonso kann dort in deinem Namen an alle schreiben, auch an deine anderen Fonsos.
card_app_question = { $app ->
    [missing] { $fonso ->
        [missing] Darf dieser Fonso eine App ohne lesbaren Namen verwenden?
       *[other] Darf { $fonso } eine App ohne lesbaren Namen verwenden?
     }
   *[other] { $fonso ->
        [missing] Darf dieser Fonso die App { $app } verwenden?
       *[other] Darf { $fonso } die App { $app } verwenden?
     }
 }
card_app_signature_changed = Die digitale Signatur dieser App hat sich seit deiner Erlaubnis geändert. Es könnte eine andere App sein.
card_app_access = Der Fonso kann sehen, was die App anzeigt, und sie bedienen.
card_app_access_named = { $fonso ->
    [missing] Dieser Fonso
   *[other] { $fonso }
 } kann sehen, was die App anzeigt, und sie bedienen.
card_terminal_access = In einem Terminal kann der Fonso jeden Befehl mit deinen Rechten ausführen.
card_app_files_can_change = Andere Programme können die Dateien dieser App ändern. Deshalb endet deine Erlaubnis, sobald die App geschlossen wird.
card_shared_runtime = { $app ->
    [missing] In dieser App können andere Apps laufen. Deine Erlaubnis gilt für alle.
   *[other] In { $app } können andere Apps laufen. Deine Erlaubnis gilt für alle.
 }
card_allow_once = Einmal erlauben
card_allow_until_closed = Erlauben, bis die App geschlossen wird
card_mouse_keyboard_question = { $fonso ->
    [missing] Darf dieser Fonso deine Maus und Tastatur verwenden?
   *[other] Darf { $fonso } deine Maus und Tastatur verwenden?
 }
card_mouse_keyboard_access = Der Fonso kann jede App in den Vordergrund holen, tippen und deinen Mauszeiger bewegen.
card_mouse_app_question = { $app ->
    [missing] { $fonso ->
        [missing] Darf dieser Fonso { $time } lang deine Maus in einer App ohne lesbaren Namen verwenden?
       *[other] Darf { $fonso } { $time } lang deine Maus in einer App ohne lesbaren Namen verwenden?
     }
   *[other] { $fonso ->
        [missing] Darf dieser Fonso { $time } lang deine Maus in { $app } verwenden?
       *[other] Darf { $fonso } { $time } lang deine Maus in { $app } verwenden?
     }
 }
card_mouse_app_front = { $app ->
    [missing] Diese App kann dabei in den Vordergrund kommen.
   *[other] { $app } kann dabei in den Vordergrund kommen.
 }
card_mouse_stop = Um den Fonso zu stoppen, beweg die Maus oder drück eine Taste.
card_computer_for_minutes = Den ganzen Computer für { $time } erlauben
card_computer_for_minutes_detail = Gilt für jede App sowie für deine Maus und Tastatur.
card_computer_always = Den ganzen Computer immer erlauben, außer Terminals
card_computer_always_detail = Gilt für jede andere App sowie für deine Maus und Tastatur.
card_computer_always_with_exceptions = Zugriff auf den ganzen Computer immer erlauben, mit Ausnahmen
card_computer_always_exceptions_detail = Gilt für jede App sowie für deine Maus und Tastatur. Bevor der Fonso ein Terminal, Slack, Discord oder Telegram nutzt, fragt er dich jedes Mal um Erlaubnis.
card_login_capture_question = Deinen Login für { $site } im „{ -credential-vault }“ speichern?
card_login_new_window = Du meldest dich selbst in einem neuen Browserfenster an.
card_login_may_sign_out = Manche Websites melden dich dann in deinen anderen Browsern ab.
card_login_windows_backup = Unter Windows gibt es für diese Anmeldung einen temporären Ordner, der nur ein paar Minuten bestehen bleibt. Die Windows-Sicherung lässt ihn aus. Andere Sicherungsprogramme können ihn in dieser Zeit mitsamt dem Login kopieren.
card_login_copy_question = Deinen Login für { $site } in den Fonso-Browser kopieren?
card_login_copy_access = { $fonso ->
    [missing] Dieser Fonso
   *[other] { $fonso }
 } kann diese Website dann so nutzen, als wärst du dort angemeldet. Die Cookies selbst kann der Fonso nicht lesen.
card_browser_forget_question = Den letzten Fonso-Browser als geschlossen behandeln, damit sich ein neuer öffnen kann?
card_browser_forget_recheck = Nach einem Neustart konnte CortexKit nicht bestätigen, dass der letzte Browser geschlossen war. Bevor CortexKit ihn als geschlossen behandelt, prüft es das noch einmal.
card_browser_started = Gestartet
card_browser_profiles_question = Die Profile des Fonso-Browsers am neuen Ort verwenden?
card_browser_profiles_kept = { $count ->
    [1] 1 Browserprofil bleibt erhalten.
   *[other] { $count } Browserprofile bleiben erhalten.
 }
