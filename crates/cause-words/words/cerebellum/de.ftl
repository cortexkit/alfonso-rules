removal_refused = { $computer ->
        [here] Eine Berechtigung, die du widerrufen hast, gilt auf diesem Computer weiterhin, weil der Widerruf nicht gespeichert werden konnte.
        [unnamed] Eine Berechtigung, die du widerrufen hast, gilt auf dem Computer weiterhin, weil der Widerruf nicht gespeichert werden konnte.
       *[other] Eine Berechtigung, die du widerrufen hast, gilt auf { $computer } weiterhin, weil der Widerruf nicht gespeichert werden konnte.
    }
    .help = Ein neuer Versuch hilft nicht. Hol dir Hilfe auf cortexkit.io/support.
shared_change_not_saved = { $computer ->
        [here] Eine Änderung an den gemeinsamen Berechtigungen deiner Computer konnte nicht gespeichert werden, deshalb gelten auf diesem Computer noch die alten.
        [unnamed] Eine Änderung an den gemeinsamen Berechtigungen deiner Computer konnte nicht gespeichert werden, deshalb gelten auf einem der Computer noch die alten.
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
    .help = Falls das länger als ein paar Minuten dauert, starte „{ -connected-devices }“ neu.
deny_unread = { $computer ->
        [here] Etwas, das du auf mehreren Computern verboten hast, ist auf diesem Computer nicht verboten, weil diese Version von „{ -browser-and-computer-use }“ das Verbot nicht lesen kann.
        [unnamed] Etwas, das du auf mehreren Computern verboten hast, ist auf einem davon nicht verboten, weil diese Version von „{ -browser-and-computer-use }“ das Verbot nicht lesen kann.
       *[other] Etwas, das du auf mehreren Computern verboten hast, ist auf { $computer } nicht verboten, weil diese Version von „{ -browser-and-computer-use }“ das Verbot nicht lesen kann.
    }
    .help = Aktualisiere „{ -browser-and-computer-use }“.
deny_of_another_group = { $computer ->
        [here] Etwas, das du auf mehreren Computern verboten hast, ist auf diesem Computer nicht mehr verboten, weil er nicht mehr zu dieser Gruppe von Computern gehört.
        [unnamed] Etwas, das du auf mehreren Computern verboten hast, ist auf einem davon nicht mehr verboten, weil dieser Computer nicht mehr zu dieser Gruppe von Computern gehört.
       *[other] Etwas, das du auf mehreren Computern verboten hast, ist auf { $computer } nicht mehr verboten, weil { $computer } nicht mehr zu dieser Gruppe von Computern gehört.
    }
    .help = Verbiete es noch einmal, falls du das noch willst.
deny_without_effect = { $computer ->
        [here] Etwas, das du auf mehreren Computern verboten hast, ist auf diesem Computer nicht oder nur teilweise verboten.
        [unnamed] Etwas, das du auf mehreren Computern verboten hast, ist auf einem davon nicht oder nur teilweise verboten.
       *[other] Etwas, das du auf mehreren Computern verboten hast, ist auf { $computer } nicht oder nur teilweise verboten.
    }
    .help = Auf mehreren Computern zugleich kannst du nur das Senden von E-Mails mit Apple Mail verbieten, und das nur für alle E-Mail-Konten zusammen.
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
    .help = Aktualisiere „{ -browser-and-computer-use }“.
connected_devices_silent = { $computer ->
        [here] „{ -connected-devices }“ antwortet nicht, deshalb erfährt dieser Computer nicht, was du auf deinen anderen Geräten erlaubst, verbietest oder widerrufst.
        [unnamed] „{ -connected-devices }“ antwortet nicht, deshalb erfährt der Computer nicht, was du auf deinen anderen Geräten erlaubst, verbietest oder widerrufst.
       *[other] „{ -connected-devices }“ antwortet nicht, deshalb erfährt { $computer } nicht, was du auf deinen anderen Geräten erlaubst, verbietest oder widerrufst.
    }
    .help = Falls das so bleibt, starte „{ -connected-devices }“ neu.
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
        [here] Was du auf Genehmigungskarten erlaubt hast, gilt auf diesem Computer nicht, weil diese Version von „{ -browser-and-computer-use }“ etwas nicht lesen kann, das du widerrufen hast.
        [unnamed] Was du auf Genehmigungskarten erlaubt hast, gilt auf dem Computer nicht, weil diese Version von „{ -browser-and-computer-use }“ etwas nicht lesen kann, das du widerrufen hast.
       *[other] Was du auf Genehmigungskarten erlaubt hast, gilt auf { $computer } nicht, weil diese Version von „{ -browser-and-computer-use }“ etwas nicht lesen kann, das du widerrufen hast.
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
    .help = Starte „{ -browser-and-computer-use }“ neu. Damit wird die Änderung abgeschlossen.
shared_permissions_unreadable = { $computer ->
        [here] Die gemeinsamen Berechtigungen deiner Computer können nicht gelesen werden, deshalb gilt auf diesem Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden.
        [unnamed] Die gemeinsamen Berechtigungen deiner Computer können nicht gelesen werden, deshalb gilt auf einem der Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden.
       *[other] Die gemeinsamen Berechtigungen deiner Computer können nicht gelesen werden, deshalb gilt auf { $computer } keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden.
    }
    .help = Starte „{ -browser-and-computer-use }“ neu. Falls das nicht hilft, hol dir Hilfe auf cortexkit.io/support.
shared_permissions_newer = { $computer ->
        [here] Eine neuere Version von „{ -browser-and-computer-use }“ hat die gemeinsamen Berechtigungen deiner Computer gespeichert, deshalb gilt auf diesem Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden.
        [unnamed] Eine neuere Version von „{ -browser-and-computer-use }“ hat die gemeinsamen Berechtigungen deiner Computer gespeichert, deshalb gilt auf einem der Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden.
       *[other] Eine neuere Version von „{ -browser-and-computer-use }“ hat die gemeinsamen Berechtigungen deiner Computer gespeichert, deshalb gilt auf { $computer } keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden.
    }
    .help = Aktualisiere „{ -browser-and-computer-use }“.
shared_permissions_not_opened = { $computer ->
        [here] Die gemeinsamen Berechtigungen deiner Computer konnten nicht gespeichert werden, deshalb gilt auf diesem Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden.
        [unnamed] Die gemeinsamen Berechtigungen deiner Computer konnten nicht gespeichert werden, deshalb gilt auf einem der Computer keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden.
       *[other] Die gemeinsamen Berechtigungen deiner Computer konnten nicht gespeichert werden, deshalb gilt auf { $computer } keine davon. Ist es ein Mac, kann damit auch kein Fonso E-Mails senden.
    }
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist.
    }
shared_permissions_missing = { $computer ->
        [here] Die gemeinsamen Berechtigungen deiner Computer fehlen auf diesem Computer, deshalb gilt hier keine davon.
        [unnamed] Die gemeinsamen Berechtigungen deiner Computer fehlen auf einem der Computer, deshalb gilt dort keine davon.
       *[other] Die gemeinsamen Berechtigungen deiner Computer fehlen auf { $computer }, deshalb gilt dort keine davon.
    }
    .help = Falls das länger als ein paar Minuten dauert, starte „{ -connected-devices }“ neu.
shared_permissions_paused = { $computer ->
        [here] Die gemeinsamen Berechtigungen deiner Computer gelten auf diesem Computer erst wieder, wenn hier alles angekommen ist, was du widerrufen hast. Bis dahin fragen deine Fonsos noch einmal.
        [unnamed] Die gemeinsamen Berechtigungen deiner Computer gelten auf einem der Computer erst wieder, wenn dort alles angekommen ist, was du widerrufen hast. Bis dahin fragen deine Fonsos noch einmal.
       *[other] Die gemeinsamen Berechtigungen deiner Computer gelten auf { $computer } erst wieder, wenn dort alles angekommen ist, was du widerrufen hast. Bis dahin fragen deine Fonsos noch einmal.
    }
    .help = { $computer ->
        [here] Falls das so bleibt, prüfe, ob dieser Computer online ist.
        [unnamed] Falls das so bleibt, prüfe, ob der Computer online ist.
       *[other] Falls das so bleibt, prüfe, ob { $computer } online ist.
    }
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
        [here] Öffne Mail auf diesem Computer. Alfonso entfernt ihn dann.
        [unnamed] Öffne Mail auf dem Computer. Alfonso entfernt ihn dann.
       *[other] Öffne Mail auf { $computer }. Alfonso entfernt ihn dann.
    }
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
    .help = Falls das so bleibt, schaff etwas Speicherplatz und starte „{ -browser-and-computer-use }“ neu.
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
private_record_unreadable = „{ -browser-and-computer-use }“ kann nicht lesen, in welchen Chats etwas Privates vorkam, zum Beispiel eine E-Mail. Deshalb gelten vorerst alle Chats als privat.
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
shared_permissions_nearly_full = Für Änderungen an den gemeinsamen Berechtigungen deiner Computer ist fast kein Platz mehr.
    .help = Durch Widerrufen wird kein Platz frei. Hol dir Hilfe auf cortexkit.io/support, bevor alles voll ist.
action_doesnt_end = Eine Aktion in einer App oder einem Browser endet nicht, deshalb müssen die nächsten vielleicht warten.
    .help = Falls das länger als ein paar Minuten dauert, starte „{ -browser-and-computer-use }“ neu.
action_takes_long = Eine Aktion eines Fonso in einer App oder einem Browser dauert ungewöhnlich lange, deshalb müssen andere vielleicht warten.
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
ability_permissions_newer = Eine neuere Version von „{ -browser-and-computer-use }“ hat gespeichert, welche Fähigkeiten eingeschaltet sind. Diese Version kann das nicht lesen.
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
address_taken = Diese Adresse hat schon ein anderer Fonso.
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
mail_may_still_finish = Der Zugriff ist ausgeschaltet. Apple Mail bringt höchstens noch eine E-Mail oder einen Entwurf zu Ende, die es schon vorher bekommen hat.
store_setup_needed = { $store ->
        [calendar] „{ -browser-and-computer-use }“ darf deine Kalender noch nicht lesen.
        [contacts] „{ -browser-and-computer-use }“ darf deine Kontakte noch nicht lesen.
        [mail] „{ -browser-and-computer-use }“ darf deine E-Mails noch nicht lesen.
        [messages] „{ -browser-and-computer-use }“ darf deine Chats in „Nachrichten“ noch nicht lesen.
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
            [reminders] Deine Erinnerungen können mit dem System dieses Computers nicht gelesen werden.
           *[other] Das kann mit dem System dieses Computers nicht gelesen werden.
        }
        [unnamed] { $store ->
            [calendar] Deine Kalender können mit dem System des Computers nicht gelesen werden.
            [contacts] Deine Kontakte können mit dem System des Computers nicht gelesen werden.
            [mail] Deine E-Mails können mit dem System des Computers nicht gelesen werden.
            [messages] Deine Chats in „Nachrichten“ können mit dem System des Computers nicht gelesen werden.
            [reminders] Deine Erinnerungen können mit dem System des Computers nicht gelesen werden.
           *[other] Das kann mit dem System des Computers nicht gelesen werden.
        }
       *[other] { $store ->
            [calendar] Deine Kalender können mit dem System von { $computer } nicht gelesen werden.
            [contacts] Deine Kontakte können mit dem System von { $computer } nicht gelesen werden.
            [mail] Deine E-Mails können mit dem System von { $computer } nicht gelesen werden.
            [messages] Deine Chats in „Nachrichten“ können mit dem System von { $computer } nicht gelesen werden.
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
        [reminders] Deine Erinnerungen können nicht gelesen werden, weil diese Version von „{ -browser-and-computer-use }“ nicht weiß, wie sie gespeichert sind.
       *[other] Das kann nicht gelesen werden, weil diese Version von „{ -browser-and-computer-use }“ nicht weiß, wie es gespeichert ist.
    }
    .help = Aktualisiere „{ -browser-and-computer-use }“.
store_failed = { $store ->
        [calendar] Deine Kalender können im Moment nicht gelesen werden.
        [contacts] Deine Kontakte können im Moment nicht gelesen werden.
        [mail] Deine E-Mails können im Moment nicht gelesen werden.
        [messages] Deine Chats in „Nachrichten“ können im Moment nicht gelesen werden.
        [reminders] Deine Erinnerungen können im Moment nicht gelesen werden.
       *[other] Das kann im Moment nicht gelesen werden.
    }
    .help = Versuch es gleich noch einmal. Falls das so bleibt, prüfe, ob die App mit diesen Daten noch funktioniert.
reader_unverified = { $store ->
        [calendar] Deine Kalender können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
        [contacts] Deine Kontakte können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
        [mail] Deine E-Mails können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
        [messages] Deine Chats in „Nachrichten“ können nicht gelesen werden, weil ein Teil von „{ -browser-and-computer-use }“ nicht zu dieser Version gehört.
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
check_failed = „Bestätige, dass du es bist“ konnte wegen eines Fehlers in { -cortexkit } nicht angezeigt werden.
    .help = Versuch es noch einmal. Falls das so bleibt, sieh nach, ob es eine neuere Version gibt.
deny_needs_your_device = Du hast das auf mehreren deiner Computer verboten, deshalb lässt sich das Verbot nicht einfach aufheben.
    .help = Wähle dafür „Wieder erlauben“ und bestätige, dass du es bist.
email_permissions_unavailable = Was du für das Senden von E-Mails erlaubt oder verboten hast, kann im Moment weder gelesen noch geändert werden.
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist. Versuch es dann noch einmal.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist. Versuch es dann noch einmal.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist. Versuch es dann noch einmal.
    }
permission_gone = Diese Berechtigung gibt es nicht mehr, oder sie gilt nicht auf mehreren Computern.
    .help = Sieh dir deine Berechtigungen noch einmal an.
permission_not_removed = Der Widerruf konnte nicht gespeichert werden, deshalb gilt diese Berechtigung vielleicht noch.
    .help = { $computer ->
        [here] Prüfe, ob der Speicher dieses Computers voll ist. Versuch es dann noch einmal.
        [unnamed] Prüfe, ob der Speicher des Computers voll ist. Versuch es dann noch einmal.
       *[other] Prüfe, ob der Speicher von { $computer } voll ist. Versuch es dann noch einmal.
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
