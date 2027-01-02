account_deleted = { $computer ->
        [here] Dieser Computer ist abgemeldet, weil sein CortexKit-Konto gelöscht wurde. Seine Kopplungen bleiben bestehen.
        [unnamed] Der Computer ist abgemeldet, weil sein CortexKit-Konto gelöscht wurde. Seine Kopplungen bleiben bestehen.
       *[other] Auf { $computer } ist die Anmeldung beendet, weil das CortexKit-Konto des Computers gelöscht wurde. Die Kopplungen bleiben bestehen.
    }
account_key_changed = { $computer ->
        [here] Dein Konto weist sich mit einem anderen Signaturschlüssel aus als mit dem, den dieser Computer kennt. Deshalb verbindet sich der Computer nicht mit dem Konto.
        [unnamed] Dein Konto weist sich mit einem anderen Signaturschlüssel aus als mit dem, den der Computer kennt. Deshalb verbindet sich der Computer nicht mit dem Konto.
       *[other] Dein Konto weist sich mit einem anderen Signaturschlüssel aus als mit dem, den { $computer } kennt. Deshalb verbindet sich der Computer nicht mit dem Konto.
    }
    .help = { $computer ->
        [here] Das passiert nie von allein. Melde dich auf diesem Computer nicht an und hol dir Hilfe auf cortexkit.io/support.
        [unnamed] Das passiert nie von allein. Melde dich auf dem Computer nicht an und hol dir Hilfe auf cortexkit.io/support.
       *[other] Das passiert nie von allein. Melde dich auf { $computer } nicht an und hol dir Hilfe auf cortexkit.io/support.
    }
account_refused_computer = { $computer ->
        [here] Dein CortexKit-Konto hat die Verbindung dieses Computers abgelehnt. Direkte Verbindungen funktionieren weiterhin.
        [unnamed] Dein CortexKit-Konto hat die Verbindung des Computers abgelehnt. Direkte Verbindungen funktionieren weiterhin.
       *[other] Dein CortexKit-Konto hat die Verbindung von { $computer } abgelehnt. Direkte Verbindungen funktionieren weiterhin.
    }
    .help = Prüfe, ob der Computer noch zu deinen Geräten gehört.
account_unreachable = { $computer ->
        [here] { $since ->
                [missing] Dein CortexKit-Konto ist im Moment nicht erreichbar. Im selben Netzwerk verbinden sich deine Geräte weiterhin.
               *[other] Dein CortexKit-Konto ist seit { $since } nicht erreichbar. Im selben Netzwerk verbinden sich deine Geräte weiterhin.
            }
        [unnamed] { $since ->
                [missing] Der Computer kann dein CortexKit-Konto im Moment nicht erreichen. Im selben Netzwerk verbinden sich deine Geräte weiterhin.
               *[other] Der Computer kann dein CortexKit-Konto seit { $since } nicht erreichen. Im selben Netzwerk verbinden sich deine Geräte weiterhin.
            }
       *[other] { $since ->
                [missing] { $computer } kann dein CortexKit-Konto im Moment nicht erreichen. Im selben Netzwerk verbinden sich deine Geräte weiterhin.
               *[other] { $computer } kann dein CortexKit-Konto seit { $since } nicht erreichen. Im selben Netzwerk verbinden sich deine Geräte weiterhin.
            }
    }
    .help = Prüfe, ob eine Firewall oder ein Proxy rdv.cortexkit.io blockiert.
add_computer_already_connected = { $computer ->
        [here] Dieser Computer ist schon in deinem Konto und arbeitet mit deinen anderen Computern zusammen.
        [unnamed] Der Computer ist schon in deinem Konto und arbeitet mit deinen anderen Computern zusammen.
       *[other] { $computer } ist schon in deinem Konto und arbeitet mit deinen anderen Computern zusammen.
    }
add_computer_in_other_account = { $computer ->
        [here] Dieser Computer ist schon in einem Konto.
        [unnamed] Der Computer ist schon in einem Konto.
       *[other] { $computer } ist schon in einem Konto.
    }
    .help = Entferne den Computer zuerst aus seinem aktuellen Konto, wenn du ihn in einem anderen verwenden willst.
add_computer_not_confirmed = { $computer ->
        [here] Auf diesem Computer hat niemand bestätigt, deshalb zeigt er keinen Code an.
        [unnamed] Auf dem Computer hat niemand bestätigt, deshalb zeigt er keinen Code an.
       *[other] Auf { $computer } hat niemand bestätigt, deshalb zeigt der Computer keinen Code an.
    }
add_computer_over = Dieser Code gilt nicht mehr.
    .help = Lass dir einen neuen anzeigen.
add_computer_too_many_codes = { $computer ->
        [here] Zu viele Codes wurden verbraucht, ohne dass dieser Computer hinzugefügt wurde.
        [unnamed] Zu viele Codes wurden verbraucht, ohne dass der Computer hinzugefügt wurde.
       *[other] Zu viele Codes wurden verbraucht, ohne dass { $computer } hinzugefügt wurde.
    }
    .help = Warte eine Weile und lass dir dann einen neuen anzeigen.
add_computer_waiting = { $computer ->
        [here] Das Hinzufügen dieses Computers ist schon erlaubt, aber noch nicht abgeschlossen.
        [unnamed] Das Hinzufügen des Computers ist schon erlaubt, aber noch nicht abgeschlossen.
       *[other] Das Hinzufügen von { $computer } ist schon erlaubt, aber noch nicht abgeschlossen.
    }
    .help = Schließe das Hinzufügen zuerst ab. Wenn du es rückgängig machen willst, führe den Befehl aus.
address_unusable = { $why ->
        [in_use] Ein anderes Programm verwendet { $address }, deshalb verbinden sich Geräte über dein Konto und nicht direkt.
        [not_here] { $computer ->
                [here] Dieser Computer hat die Adresse { $address } nicht, deshalb verbinden sich Geräte über dein Konto und nicht direkt.
                [unnamed] Der Computer hat die Adresse { $address } nicht, deshalb verbinden sich Geräte über dein Konto und nicht direkt.
               *[other] { $computer } hat die Adresse { $address } nicht, deshalb verbinden sich Geräte über dein Konto und nicht direkt.
            }
        [not_allowed] { $computer ->
                [here] Dieser Computer lässt { $address } nicht zu, deshalb verbinden sich Geräte über dein Konto und nicht direkt.
                [unnamed] Der Computer lässt { $address } nicht zu, deshalb verbinden sich Geräte über dein Konto und nicht direkt.
               *[other] { $computer } lässt { $address } nicht zu, deshalb verbinden sich Geräte über dein Konto und nicht direkt.
            }
       *[other] { $address } kann nicht verwendet werden, deshalb verbinden sich Geräte über dein Konto und nicht direkt.
    }
    .help = Gib den Port frei oder ändere die Adresse. Starte dann „{ -connected-devices }“ neu.
app_proof_missing = Das Telefon konnte nicht nachweisen, dass darauf eine veröffentlichte Version von Alfonso läuft.
    .help = Installiere Alfonso aus dem App-Store des Telefons und fang dann neu an.
backup_list_old = Die Liste, was von „{ -connected-devices }“ gesichert werden soll, fehlt oder ist veraltet. In Sicherungen, die seitdem gemacht wurden, fehlen vielleicht deine gekoppelten Geräte.
    .help = Starte „{ -connected-devices }“ neu.
bus_unreachable = „{ -connected-devices }“ kann „{ -message-bus }“ nicht erreichen. Das dauert schon { $for }. Solange das so bleibt, erfahren andere Teile von CortexKit nicht, welche Geräte du entfernt hast.
    .help = Prüfe, ob „{ -message-bus }“ läuft.
changes_full = { $computer ->
        [here] Ein gekoppeltes Gerät kann auf diesem Computer nichts ändern, weil zu viele seiner früheren Änderungen noch unbestätigt sind.
        [unnamed] Ein gekoppeltes Gerät kann auf dem Computer nichts ändern, weil zu viele seiner früheren Änderungen noch unbestätigt sind.
       *[other] Ein gekoppeltes Gerät kann auf { $computer } nichts ändern, weil zu viele seiner früheren Änderungen noch unbestätigt sind.
    }
    .help = Öffne Alfonso auf dem Gerät und lass es eine Minute lang offen.
check_failed = „{ -connected-devices }“ konnte sich nicht selbst prüfen.
    .help = Falls das so bleibt, starte „{ -connected-devices }“ neu.
check_unfinished = Die Daten von „{ -connected-devices }“ konnten diesmal nicht geprüft werden. Das heißt nicht, dass damit etwas nicht stimmt.
    .help = Lass CortexKit sich noch einmal selbst prüfen.
code_expired = Dieser Code gilt nicht mehr.
    .help = Lass dir auf dem Computer einen neuen anzeigen.
code_not_from_account = Der Computer, der diesen Code zeigt, ist nicht in deinem Konto.
    .help = Prüfe, ob beide Geräte mit demselben Konto angemeldet sind.
code_too_new = Dieser Code kommt aus einer neueren Version von CortexKit.
    .help = Aktualisiere Alfonso.
code_unknown = Das ist kein Kopplungscode.
    .help = Scanne den Code, den der Computer zeigt.
codes_differ = Die Codes auf den beiden Geräten stimmen nicht überein, deshalb wurde nichts gekoppelt. Vielleicht hat sich jemand dazwischengeschaltet.
    .help = Versuch es noch einmal in einem Netzwerk, dem du vertraust.
companion_not_accepted = { $computer ->
        [here] Dieser Computer ist noch nicht vollständig hinzugefügt.
        [unnamed] Der Computer ist noch nicht vollständig hinzugefügt.
       *[other] { $computer } ist noch nicht vollständig hinzugefügt.
    }
    .help = Drücke zuerst „Weiter“.
companion_not_added_by_code = { $computer ->
        [here] Dieser Computer wurde nicht mit einem Code hinzugefügt. Deshalb kann Alfonso nicht automatisch mit hinzugefügt werden.
        [unnamed] Der Computer wurde nicht mit einem Code hinzugefügt. Deshalb kann Alfonso nicht automatisch mit hinzugefügt werden.
       *[other] { $computer } wurde nicht mit einem Code hinzugefügt. Deshalb kann Alfonso nicht automatisch mit hinzugefügt werden.
    }
    .help = { $computer ->
        [here] Melde dich bei Alfonso an.
        [unnamed] Melde dich dort bei Alfonso an.
       *[other] Melde dich dort bei Alfonso an.
    }
companion_not_allowed = { $computer ->
        [here] Alfonso auf diesem Computer konnte deinem Konto nicht automatisch hinzugefügt werden.
        [unnamed] Alfonso auf dem Computer konnte deinem Konto nicht automatisch hinzugefügt werden.
       *[other] Alfonso auf { $computer } konnte deinem Konto nicht automatisch hinzugefügt werden.
    }
    .help = { $computer ->
        [here] Melde dich bei Alfonso an.
        [unnamed] Melde dich dort bei Alfonso an.
       *[other] Melde dich dort bei Alfonso an.
    }
computer_add_unfinished = { $reason ->
        [code_unreadable] Das ist kein Code zum Hinzufügen eines Computers. Gib die 12 Ziffern ein, die der neue Computer anzeigt, oder scanne seinen Code.
        [wrong_code] Der Code hat nicht gepasst. Der neue Computer zeigt jetzt einen anderen an. Verwende diesen.
        [too_many_codes] Zu viele Codes haben nicht gepasst. Warte eine Weile, bevor du es noch einmal versuchst.
        [no_answer] Der neue Computer hat nicht rechtzeitig geantwortet. Prüfe, ob er eingeschaltet ist und noch einen Code anzeigt.
        [update_here] { $computer ->
                [here] „{ -connected-devices }“ ist auf diesem Computer zu alt dafür. Installiere das Update auf diesem Computer und versuch es dann noch einmal.
                [unnamed] „{ -connected-devices }“ ist auf dem Computer, der den neuen hinzufügen soll, zu alt dafür. Installiere dort das Update und versuch es dann noch einmal.
               *[other] „{ -connected-devices }“ ist auf { $computer } zu alt dafür. Installiere dort das Update und versuch es dann noch einmal.
            }
        [update_there] „{ -connected-devices }“ ist auf dem neuen Computer zu alt dafür. Installiere das Update auf dem neuen Computer und versuch es dann noch einmal.
        [in_other_account] Der neue Computer ist schon in einem anderen Konto. Entferne ihn zuerst aus dem anderen Konto.
        [this_computer] { $computer ->
                [here] Das ist der Code dieses Computers. Gib ihn auf einem Gerät ein, das schon in deinem Konto ist.
                [unnamed] Das ist der Code des Computers, auf dem du ihn eingegeben hast. Gib ihn auf einem Gerät ein, das schon in deinem Konto ist.
               *[other] Das ist der Code von { $computer } selbst. Gib ihn auf einem Gerät ein, das schon in deinem Konto ist.
            }
        [not_enrolled] { $computer ->
                [here] Dieser Computer ist nicht in deinem CortexKit-Konto, deshalb kann er keinen anderen hinzufügen.
                [unnamed] Der Computer, der den neuen hinzufügen soll, ist nicht in deinem CortexKit-Konto. Deshalb kann er keinen anderen hinzufügen.
               *[other] { $computer } ist nicht in deinem CortexKit-Konto, deshalb kann der Computer keinen anderen hinzufügen.
            }
        [not_offered] Deinem Konto können Computer noch nicht mit einem Code hinzugefügt werden.
        [not_connected] Dein Konto ist im Moment nicht erreichbar. Prüfe die Internetverbindung.
        [busy] { $computer ->
                [here] Dieser Computer fügt schon einen anderen hinzu. Schließe das zuerst ab.
                [unnamed] Der Computer fügt schon einen anderen hinzu. Schließe das zuerst ab.
               *[other] { $computer } fügt schon einen anderen hinzu. Schließe das zuerst ab.
            }
        [changed] Am neuen Computer hat sich inzwischen etwas geändert. Sieh ihn dir noch einmal an, bevor du das Hinzufügen erlaubst.
        [over] Diese Anfrage wurde schon beantwortet oder ist abgelaufen.
        [already_joined] Der neue Computer ist schon in deinem Konto. Um das rückgängig zu machen, entferne ihn aus deinem Konto.
        [declined] Du hast das Hinzufügen nicht erlaubt. Deshalb wurde der neue Computer nicht hinzugefügt.
        [not_stored] Der neue Computer konnte deine Antwort nicht speichern, deshalb wurde er nicht hinzugefügt. Versuch es mit einem neuen Code noch einmal.
        [interrupted] { $computer ->
                [here] Dieser Computer wurde zu früh neu gestartet, deshalb wurde der neue nicht hinzugefügt. Versuch es mit einem neuen Code noch einmal.
                [unnamed] Der Computer, der den neuen hinzufügen sollte, wurde zu früh neu gestartet. Deshalb wurde der neue nicht hinzugefügt. Versuch es mit einem neuen Code noch einmal.
               *[other] { $computer } wurde zu früh neu gestartet, deshalb wurde der neue Computer nicht hinzugefügt. Versuch es mit einem neuen Code noch einmal.
            }
        [ended] Der neue Computer ist deinem Konto nicht rechtzeitig beigetreten, deshalb wurde er nicht hinzugefügt. Versuch es mit einem neuen Code noch einmal.
        [add_not_found] Kein Computer wartet mehr mit diesem Code. Lass dir auf dem neuen Computer einen neuen Code anzeigen.
        [enroll_limit] Dein Konto hat die Höchstzahl an Geräten erreicht. Entferne zuerst eins.
        [key_limit] Dein Konto hat die Höchstzahl an Geräten erreicht. Entferne zuerst eins.
        [account_deletion_pending] Dein Konto wird bald gelöscht, deshalb kann kein Computer hinzugefügt werden.
        [approval_unavailable] Dein Konto nimmt im Moment keine Genehmigungen an. Versuch es später noch einmal.
        [add_limit] Warte, bevor du deinem Konto einen weiteren Computer hinzufügst. Dein Konto verlangt diese Pause.
        [rate_limited] Warte, bevor du es noch einmal versuchst. Dein Konto verlangt diese Pause.
        [challenge_limit] Warte, bevor du es noch einmal versuchst. Dein Konto verlangt diese Pause.
        [enrolled_elsewhere] Der neue Computer ist schon in einem anderen Konto. Entferne ihn zuerst aus dem anderen Konto.
        [enroll_conflict] Der neue Computer ist schon in deinem Konto.
        [key_retired] Der neue Computer braucht einen neuen Schlüssel für dein Konto. Fang auf dem neuen Computer noch einmal an.
       *[other] Der neue Computer konnte nicht hinzugefügt werden. Versuch es mit einem neuen Code noch einmal.
    }
computer_away = { $target ->
        [unnamed] { $since ->
                [missing] Der Computer ist nicht erreichbar. Vielleicht ist er ausgeschaltet, im Ruhezustand oder offline.
               *[other] Der Computer ist seit { $since } nicht erreichbar. Vielleicht ist er ausgeschaltet, im Ruhezustand oder offline.
            }
       *[other] { $since ->
                [missing] { $target } ist nicht erreichbar. Vielleicht ist der Computer ausgeschaltet, im Ruhezustand oder offline.
               *[other] { $target } ist seit { $since } nicht erreichbar. Vielleicht ist der Computer ausgeschaltet, im Ruhezustand oder offline.
            }
    }
computer_hung_up = { $target ->
        [unnamed] Die Verbindung zum Computer wurde ohne Angabe von Gründen beendet.
       *[other] Die Verbindung zu { $target } wurde ohne Angabe von Gründen beendet.
    }
computer_lists_failed = Ein gekoppelter Computer konnte nicht mitteilen, was er anbietet. Vielleicht fehlt deshalb etwas von ihm.
    .help = Aktualisiere CortexKit auf beiden Computern.
computer_needs_permission = { $computer ->
        [here] { $target ->
                [unnamed] Ein anderer Computer erlaubt diesem Computer nicht, Geräte hinzuzufügen.
               *[other] { $target } erlaubt diesem Computer nicht, Geräte hinzuzufügen.
            }
        [unnamed] { $target ->
                [unnamed] Ein anderer Computer erlaubt dem Computer nicht, Geräte hinzuzufügen.
               *[other] { $target } erlaubt dem Computer nicht, Geräte hinzuzufügen.
            }
       *[other] { $target ->
                [unnamed] Ein anderer Computer erlaubt { $computer } nicht, Geräte hinzuzufügen.
               *[other] { $target } erlaubt { $computer } nicht, Geräte hinzuzufügen.
            }
    }
    .help = { $target ->
        [unnamed] Erlaube es dort.
       *[other] Erlaube es auf { $target }.
    }
computer_needs_update = { $target ->
        [unnamed] CortexKit ist auf dem Computer zu alt dafür.
       *[other] CortexKit ist auf { $target } zu alt dafür.
    }
    .help = Aktualisiere es dort.
computer_removed = { $computer ->
        [here] Dieser Computer wurde aus deinem Konto entfernt.
        [unnamed] Der Computer wurde aus deinem Konto entfernt.
       *[other] { $computer } wurde aus deinem Konto entfernt.
    }
    .help = { $computer ->
        [here] Um ihn wieder hinzuzufügen, melde dich hier an und kopple ihn dann.
        [unnamed] Um ihn wieder hinzuzufügen, melde dich dort an und kopple ihn dann.
       *[other] Melde dich auf { $computer } an, um den Computer wieder hinzuzufügen. Kopple ihn anschließend.
    }
computer_replaced = { $computer ->
        [here] Dieser Computer wurde am { DAY($at) } durch einen anderen deiner Computer ersetzt. Die Fonsos von diesem Computer arbeiten jetzt auf dem Ersatzcomputer.
        [unnamed] Der Computer wurde am { DAY($at) } durch einen anderen deiner Computer ersetzt. Die Fonsos des ersetzten Computers arbeiten jetzt auf dem Ersatzcomputer.
       *[other] { $computer } wurde am { DAY($at) } durch einen anderen deiner Computer ersetzt. Die Fonsos des ersetzten Computers arbeiten jetzt auf dem Ersatzcomputer.
    }
    .help = { $computer ->
        [here] Du kannst diesen Computer auch als neuen Computer behalten. Die Fonsos bleiben auf dem Ersatzcomputer.
        [unnamed] Du kannst den ersetzten Computer auch als neuen Computer behalten. Die Fonsos bleiben auf dem Ersatzcomputer.
       *[other] Du kannst { $computer } auch als neuen Computer behalten. Die Fonsos bleiben auf dem Ersatzcomputer.
    }
computer_restarting = { $target ->
        [unnamed] CortexKit startet auf dem Computer gerade neu.
       *[other] CortexKit startet auf { $target } gerade neu.
    }
    .help = Versuch es in einer Minute noch einmal.
computer_waiting_for_continue = { $target ->
        [unnamed] Der Computer wartet darauf, dass dort jemand „Weiter“ drückt.
       *[other] { $target } wartet darauf, dass dort jemand „Weiter“ drückt.
    }
connection_lost = { $target ->
        [unnamed] Die Verbindung zum Computer ist abgebrochen, bevor die Antwort da war.
       *[other] Die Verbindung zu { $target } ist abgebrochen, bevor die Antwort da war.
    }
device_changed = Während der Kopplung hat sich etwas an dem Gerät geändert, deshalb wurde es nicht gekoppelt.
    .help = Fang neu an.
device_gone = Das Gerät ist nicht mehr in deinem Konto, deshalb wurde es nicht gekoppelt.
    .help = Prüfe, ob es mit deinem Konto angemeldet ist.
device_key_unusable = Dieses Gerät konnte seinen eigenen Schlüssel nicht verwenden.
    .help = Starte die App neu. Falls das so bleibt, kopple das Gerät neu.
device_link_failed = Die Verbindung zu einem gekoppelten Gerät wurde durch einen Fehler beendet.
    .help = Falls das so bleibt, aktualisiere CortexKit auf beiden Geräten.
device_list_missing = Die Liste deiner Geräte ist noch nicht angekommen.
    .help = Prüfe die Internetverbindung und warte einen Moment.
device_needs_update = Die laufende Version von Alfonso ist zu alt dafür.
    .help = Aktualisiere Alfonso.
device_not_pairable = Das Gerät, das du gewählt hast, kann im Moment nicht gekoppelt werden.
    .help = Sieh dir die Liste noch einmal an und wähle es dann neu.
device_settings_unread = Die gespeicherten Einstellungen deiner gekoppelten Geräte konnten nicht gelesen werden.
    .help = Starte „{ -connected-devices }“ neu. Falls das so bleibt, lass CortexKit sich selbst prüfen.
devices_cannot_connect = Keines deiner gekoppelten Geräte ist verbunden, und mindestens eines kann sich nicht verbinden.
    .help = Sieh dir die Geräte an. Dort steht, warum.
devices_held = Eine ältere Geräteliste wurde wieder eingespielt, und es ist nicht bekannt, welche Geräte du seitdem entkoppelt hast. Deshalb darf sich kein Gerät verbinden.
    .help = Kopple die Geräte neu, die du verwenden möchtest.
history_broken = { $computer ->
        [here] Die Aufzeichnung darüber, was Geräte auf diesem Computer getan haben, ist beschädigt. Etwas darin wurde verändert oder fehlt.
        [unnamed] Die Aufzeichnung darüber, was Geräte auf dem Computer getan haben, ist beschädigt. Etwas darin wurde verändert oder fehlt.
       *[other] Die Aufzeichnung darüber, was Geräte auf { $computer } getan haben, ist beschädigt. Etwas darin wurde verändert oder fehlt.
    }
    .help = Schick einen Diagnosebericht, damit sich die Ursache finden lässt.
history_not_kept = { $computer ->
        [here] Was Geräte auf diesem Computer tun, wird im Moment nicht aufgezeichnet.
        [unnamed] Was Geräte auf dem Computer tun, wird im Moment nicht aufgezeichnet.
       *[other] Was Geräte auf { $computer } tun, wird im Moment nicht aufgezeichnet.
    }
    .help = Lass CortexKit sich selbst prüfen.
identity_in_two_places = { $computer ->
        [here] Ein anderer Computer verwendet dieselbe CortexKit-Identität wie dieser. Das passiert zum Beispiel, wenn ein Benutzerordner kopiert wurde. Solange das so ist, erreichen deine Geräte mal den einen, mal den anderen.
        [unnamed] Ein anderer Computer verwendet dieselbe CortexKit-Identität wie der Computer. Das passiert zum Beispiel, wenn ein Benutzerordner kopiert wurde. Solange das so ist, erreichen deine Geräte mal den einen, mal den anderen.
       *[other] Ein anderer Computer verwendet dieselbe CortexKit-Identität wie { $computer }. Das passiert zum Beispiel, wenn ein Benutzerordner kopiert wurde. Solange das so ist, erreichen deine Geräte mal den einen, mal den anderen.
    }
    .help = Entferne CortexKit von dem Computer, auf dem du es nicht behalten möchtest. Die Einstellungen und Daten dort bleiben erhalten.
identity_missing = { $computer ->
        [here] Die Identität dieses Computers ist nicht mehr im Tresor, deshalb kann sich kein Gerät mit dem Computer verbinden.
        [unnamed] Die Identität des Computers ist nicht mehr im Tresor, deshalb kann sich kein Gerät mit dem Computer verbinden.
       *[other] Die Identität von { $computer } ist nicht mehr im Tresor, deshalb kann sich kein Gerät mit dem Computer verbinden.
    }
    .help = { $computer ->
        [here] Stell die früheren Daten des Tresors wieder her. Wenn du sie nicht hast, kann dieser Computer als neuer Computer von vorn anfangen. Dann musst du deine Geräte neu koppeln.
        [unnamed] Stell die früheren Daten des Tresors wieder her. Wenn du sie nicht hast, kann der Computer als neuer Computer von vorn anfangen. Dann musst du deine Geräte neu mit ihm koppeln.
       *[other] Stell die früheren Daten des Tresors wieder her. Wenn du sie nicht hast, kann { $computer } als neuer Computer von vorn anfangen. Dann musst du deine Geräte neu mit ihm koppeln.
    }
identity_of_another_computer = { $computer ->
        [here] Im Tresor auf diesem Computer liegt die Identität eines anderen Computers, deshalb kann sich kein Gerät verbinden.
        [unnamed] Im Tresor auf dem Computer liegt die Identität eines anderen Computers, deshalb kann sich kein Gerät verbinden.
       *[other] Im Tresor auf { $computer } liegt die Identität eines anderen Computers, deshalb kann sich kein Gerät verbinden.
    }
    .help = { $computer ->
        [here] Stell die eigenen Tresordaten dieses Computers wieder her. Wenn du sie nicht hast, kann dieser Computer als neuer Computer von vorn anfangen. Dann musst du deine Geräte neu koppeln.
        [unnamed] Stell die eigenen Tresordaten des Computers wieder her. Wenn du sie nicht hast, kann der Computer als neuer Computer von vorn anfangen. Dann musst du deine Geräte neu mit ihm koppeln.
       *[other] Stell die eigenen Tresordaten von { $computer } wieder her. Wenn du sie nicht hast, kann { $computer } als neuer Computer von vorn anfangen. Dann musst du deine Geräte neu mit ihm koppeln.
    }
identity_put_aside = { $computer ->
        [here] Die eigene Identität dieses Computers wurde im Tresor beiseitegelegt, deshalb kann sich kein Gerät mit dem Computer verbinden.
        [unnamed] Die eigene Identität des Computers wurde im Tresor beiseitegelegt, deshalb kann sich kein Gerät mit dem Computer verbinden.
       *[other] Die Identität von { $computer } wurde im Tresor beiseitegelegt, deshalb kann sich kein Gerät mit dem Computer verbinden.
    }
    .help = { $computer ->
        [here] Führe den Befehl aus, um die Identität wiederherzustellen. Starte „{ -connected-devices }“ danach mit diesem Befehl neu: ck module restart callosum
        [unnamed] Führe den Befehl auf dem Computer aus, um die Identität wiederherzustellen. Starte „{ -connected-devices }“ dort danach mit diesem Befehl neu: ck module restart callosum
       *[other] Führe den Befehl auf { $computer } aus, um die Identität wiederherzustellen. Starte „{ -connected-devices }“ dort danach mit diesem Befehl neu: ck module restart callosum
    }
identity_waiting = „{ -connected-devices }“ wartet auf „{ -credential-vault }“. Bis der Tresor antwortet, kann sich kein Gerät verbinden.
internal_fault = In „{ -connected-devices }“ ist ein Fehler aufgetreten.
    .help = Falls es noch einmal passiert, schick einen Diagnosebericht.
no_answer_in_time = { $target ->
        [unnamed] Der Computer hat nicht rechtzeitig geantwortet.
       *[other] { $target } hat nicht rechtzeitig geantwortet.
    }
no_network = Dieses Gerät ist mit keinem Netzwerk verbunden.
no_network_address = { $computer ->
        [here] Die Netzwerkadressen dieses Computers konnten nicht gelesen werden. Vielleicht finden Geräte ihn deshalb nicht direkt.
        [unnamed] Die Netzwerkadressen des Computers konnten nicht gelesen werden. Vielleicht finden Geräte ihn deshalb nicht direkt.
       *[other] Die Netzwerkadressen von { $computer } konnten nicht gelesen werden. Vielleicht finden Geräte den Computer deshalb nicht direkt.
    }
    .help = Prüfe die Netzwerkverbindung des Computers.
no_way_to_computer = Es ließ sich keine Verbindung zum Computer herstellen.
    .help = Prüfe die Internetverbindung beider Geräte.
nobody_can_connect = { $computer ->
        [here] Ein Telefon kann diesen Computer im Moment nicht erreichen.
        [unnamed] Ein Telefon kann den Computer im Moment nicht erreichen.
       *[other] Ein Telefon kann { $computer } im Moment nicht erreichen.
    }
    .help = Prüfe die Internetverbindung des Computers.
not_allowed_there = { $device ->
        [missing] { $target ->
                [unnamed] Der Computer erlaubt diesem Gerät das nicht.
               *[other] { $target } erlaubt diesem Gerät das nicht.
            }
        [unnamed] { $target ->
                [unnamed] Der Computer darf das auf dem anderen nicht tun.
               *[other] Der Computer darf das auf { $target } nicht tun.
            }
       *[other] { $target ->
                [unnamed] { $device } darf das auf dem anderen Computer nicht tun.
               *[other] { $device } darf das auf { $target } nicht tun.
            }
    }
    .help = { $device ->
        [missing] { $target ->
                [unnamed] Erlaube es diesem Gerät dort.
               *[other] Erlaube es diesem Gerät auf { $target }.
            }
        [unnamed] { $target ->
                [unnamed] Erlaube es auf dem anderen Computer.
               *[other] Erlaube es dem Computer auf { $target }.
            }
       *[other] { $target ->
                [unnamed] Erlaube es { $device } auf dem anderen Computer.
               *[other] Erlaube es { $device } auf { $target }.
            }
    }
not_from_this_program = Dieses Programm darf das nicht anfordern.
not_in_account = { $computer ->
        [here] Dieser Computer ist noch nicht in deinem CortexKit-Konto.
        [unnamed] Der Computer ist noch nicht in deinem CortexKit-Konto.
       *[other] { $computer } ist noch nicht in deinem CortexKit-Konto.
    }
    .help = { $computer ->
        [here] Melde dich zuerst hier an.
        [unnamed] Melde dich zuerst dort an.
       *[other] Melde dich zuerst dort an.
    }
not_paired = { $target ->
        [unnamed] Dieses Gerät ist nicht mit dem Computer gekoppelt.
       *[other] Dieses Gerät ist nicht mit { $target } gekoppelt.
    }
    .help = Kopple die beiden.
not_sent = { $target ->
        [unnamed] Die Verbindung zum Computer ist abgebrochen, bevor das gesendet wurde.
       *[other] Die Verbindung zu { $target } ist abgebrochen, bevor das gesendet wurde.
    }
older_data_here = { $computer ->
        [here] Ein gekoppeltes Gerät kennt neuere Schlüssel dieses Computers als der Computer selbst. Vielleicht wurde eine ältere Sicherung wieder eingespielt. Mitteilungen und Nachrichten von diesem Gerät kommen vorerst vielleicht nicht auf dem Computer an.
        [unnamed] Ein gekoppeltes Gerät kennt neuere Schlüssel des Computers als der Computer selbst. Vielleicht wurde eine ältere Sicherung wieder eingespielt. Mitteilungen und Nachrichten von diesem Gerät kommen vorerst vielleicht nicht auf dem Computer an.
       *[other] Ein gekoppeltes Gerät kennt neuere Schlüssel von { $computer } als der Computer selbst. Vielleicht wurde eine ältere Sicherung wieder eingespielt. Mitteilungen und Nachrichten von diesem Gerät kommen vorerst vielleicht nicht auf dem Computer an.
    }
    .help = { $device ->
        [missing] Entkopple die beiden und kopple sie dann neu.
        [unnamed] Entkopple die beiden und kopple sie dann neu.
       *[other] Entkopple { $device } und kopple dieses Gerät dann neu.
    }
outcome_forgotten = { $target ->
        [unnamed] Der Computer weiß nicht mehr, wie das ausgegangen ist.
       *[other] { $target } weiß nicht mehr, wie das ausgegangen ist.
    }
    .help = Sieh dort nach, wie es steht.
paired_otherwise = Das Gerät ist schon auf eine andere Art gekoppelt.
    .help = Entkopple es zuerst.
pairing_busy = { $for ->
        [missing] Eine andere Kopplung läuft noch.
       *[other] Eine andere Kopplung läuft noch. Versuch es in { $for } noch einmal.
    }
pairing_changed_meanwhile = { $target ->
        [unnamed] An der Kopplung mit dem Computer hat sich inzwischen etwas geändert, deshalb wurde nichts unternommen.
       *[other] An der Kopplung mit { $target } hat sich inzwischen etwas geändert, deshalb wurde nichts unternommen.
    }
    .help = Sieh dir das Gerät noch einmal an und wiederhole dann deine ursprüngliche Anfrage.
pairing_declined = { $where ->
        [here] Du hast die Kopplung abgelehnt.
        [there] Die Kopplung wurde auf dem anderen Gerät abgelehnt.
       *[other] Die Kopplung wurde abgelehnt.
    }
pairing_expired = Niemand hat rechtzeitig geantwortet, deshalb wurde nichts gekoppelt.
    .help = Fang auf beiden Geräten neu an.
pairing_failed = Die Kopplung hat nicht geklappt.
    .help = Fang auf beiden Geräten neu an.
pairing_failed_there = { $target ->
        [unnamed] Die Kopplung mit dem Computer konnte nicht abgeschlossen werden.
       *[other] Die Kopplung mit { $target } konnte nicht abgeschlossen werden.
    }
    .help = Sieh dort nach, woran es lag.
pairing_interrupted = Die Kopplung wurde unterbrochen.
    .help = Falls das andere Gerät dieses hier als gekoppelt anzeigt, entkopple es dort. Fang dann neu an.
pairing_not_confirmed = Du hast die Wörter nicht bestätigt, deshalb wurde hier nichts gekoppelt.
    .help = Falls der Computer dieses Gerät als gekoppelt anzeigt, entkopple es dort.
pairing_over = Dieser Kopplungsversuch ist beendet.
    .help = Starte einen neuen.
pairing_refused = Der Computer hat diesen Kopplungsversuch beendet.
    .help = Sieh am Computer nach, woran es lag, und fang dann mit einem neuen Code an.
pairing_unanswered = Das andere Gerät hat die Kopplung nicht abgeschlossen.
    .help = Fang noch einmal mit einem neuen Code an.
part_not_answering = { $target ->
        [unnamed] „{ $part }“ antwortet auf dem Computer nicht.
       *[other] „{ $part }“ antwortet auf { $target } nicht.
    }
part_not_offered = { $target ->
        [unnamed] Der Computer bietet „{ $part }“ nicht an.
       *[other] { $target } bietet „{ $part }“ nicht an.
    }
part_restoring = { $target ->
        [unnamed] Die Daten von „{ $part }“ werden auf dem Computer gerade aus einer Sicherung wiederhergestellt. Das kann Stunden dauern.
       *[other] Die Daten von „{ $part }“ werden auf { $target } gerade aus einer Sicherung wiederhergestellt. Das kann Stunden dauern.
    }
part_starting = { $target ->
        [unnamed] „{ $part }“ startet gerade auf dem Computer.
       *[other] „{ $part }“ startet gerade auf { $target }.
    }
permissions_paused = { $computer ->
        [here] Berechtigungen, die du für alle deine Computer erteilt hast, gelten auf diesem Computer vorerst nicht. Der Computer war eine Zeit lang nicht in deinem Konto und muss erst einen anderen deiner Computer fragen, ob du seitdem welche widerrufen hast.
        [unnamed] Berechtigungen, die du für alle deine Computer erteilt hast, gelten auf dem Computer vorerst nicht. Der Computer war eine Zeit lang nicht in deinem Konto und muss erst einen anderen deiner Computer fragen, ob du seitdem welche widerrufen hast.
       *[other] Berechtigungen, die du für alle deine Computer erteilt hast, gelten auf { $computer } vorerst nicht. Der Computer war eine Zeit lang nicht in deinem Konto und muss erst einen anderen deiner Computer fragen, ob du seitdem welche widerrufen hast.
    }
    .help = Schalte einen anderen deiner Computer ein.
permissions_unread = { $computer ->
        [here] Eine Berechtigung, die du auf einem anderen Computer widerrufen hast, gilt auf diesem Computer vielleicht noch, weil Änderungen von deinen anderen Computern hier seit { $since } nicht mehr gelesen werden können.
        [unnamed] Eine Berechtigung, die du anderswo widerrufen hast, gilt auf dem Computer vielleicht noch, weil Änderungen von deinen anderen Computern dort seit { $since } nicht mehr gelesen werden können.
       *[other] Eine Berechtigung, die du auf einem anderen Computer widerrufen hast, gilt auf { $computer } vielleicht noch, weil Änderungen von deinen anderen Computern dort seit { $since } nicht mehr gelesen werden können.
    }
    .help = Prüfe, ob dein Hauptcomputer eingeschaltet ist. Falls ja, schick einen Diagnosebericht.
permissions_wait_for_main = { $computer ->
        [here] { $target ->
                [unnamed] Berechtigungen, die du für alle deine Computer erteilt hast, gelten auf diesem Computer für einige Teile von { -cortexkit } vorerst nicht, weil dein Hauptcomputer nicht erreichbar ist.
               *[other] Berechtigungen, die du für alle deine Computer erteilt hast, gelten auf diesem Computer für einige Teile von { -cortexkit } vorerst nicht, weil dein Hauptcomputer { $target } nicht erreichbar ist.
            }
        [unnamed] { $target ->
                [unnamed] Berechtigungen, die du für alle deine Computer erteilt hast, gelten auf dem Computer für einige Teile von { -cortexkit } vorerst nicht, weil dein Hauptcomputer nicht erreichbar ist.
               *[other] Berechtigungen, die du für alle deine Computer erteilt hast, gelten auf dem Computer für einige Teile von { -cortexkit } vorerst nicht, weil dein Hauptcomputer { $target } nicht erreichbar ist.
            }
       *[other] { $target ->
                [unnamed] Berechtigungen, die du für alle deine Computer erteilt hast, gelten auf { $computer } für einige Teile von { -cortexkit } vorerst nicht, weil dein Hauptcomputer nicht erreichbar ist.
               *[other] Berechtigungen, die du für alle deine Computer erteilt hast, gelten auf { $computer } für einige Teile von { -cortexkit } vorerst nicht, weil dein Hauptcomputer { $target } nicht erreichbar ist.
            }
    }
    .help = { $target ->
        [unnamed] Schalte deinen Hauptcomputer ein und prüfe seine Verbindung.
       *[other] Schalte { $target } ein und prüfe die Verbindung.
    }
phone_not_verified = { $computer ->
        [here] Das Telefon gilt auf diesem Computer nicht mehr als gekoppelt und überprüft.
        [unnamed] Das Telefon gilt auf dem Computer nicht mehr als gekoppelt und überprüft.
       *[other] Das Telefon gilt auf { $computer } nicht mehr als gekoppelt und überprüft.
    }
    .help = Kopple es neu.
port_moved = Port { $taken } war belegt, deshalb verwendet „{ -connected-devices }“ den Port { $used }.
    .help = Du musst nichts tun, außer wenn du für den alten Port eine Firewall-Regel angelegt hast. Ändere sie dann.
remote_tools_off = { $computer ->
        [here] Werkzeuge auf anderen Computern sind für diesen Computer ausgeschaltet.
        [unnamed] Werkzeuge auf anderen Computern sind für den Computer ausgeschaltet.
       *[other] Werkzeuge auf anderen Computern sind für { $computer } ausgeschaltet.
    }
    .help = Du kannst sie in den Einstellungen von „{ -connected-devices }“ einschalten.
removal_too_new = { $computer ->
        [here] Dieser Computer kann nicht lesen, welche Berechtigung du widerrufen hast, weil das auf einem Computer mit einer neueren Version von CortexKit geschehen ist.
        [unnamed] Der Computer kann nicht lesen, welche Berechtigung du widerrufen hast, weil das auf einem Computer mit einer neueren Version von CortexKit geschehen ist.
       *[other] { $computer } kann nicht lesen, welche Berechtigung du widerrufen hast, weil das auf einem Computer mit einer neueren Version von CortexKit geschehen ist.
    }
    .help = { $computer ->
        [here] Aktualisiere CortexKit auf diesem Computer. Bis dahin gilt die Berechtigung hier vielleicht noch.
        [unnamed] Aktualisiere CortexKit auf dem Computer mit der älteren Version. Bis dahin gilt die Berechtigung dort vielleicht noch.
       *[other] Aktualisiere CortexKit auf { $computer }. Bis dahin gilt die Berechtigung dort vielleicht noch.
    }
removed_by_computer = { $target ->
        [unnamed] Der Computer akzeptiert dieses Gerät nicht mehr.
       *[other] { $target } akzeptiert dieses Gerät nicht mehr.
    }
    .help = Kopple die beiden neu.
router_port_lost = Der Router lässt deine Geräte von außen nicht mehr direkt herein, deshalb verbinden sie sich von dort über dein Konto.
    .help = Prüfe die UPnP-Einstellung deines Routers.
same_computer_id = { $target ->
        [unnamed] Der Computer hat dieselbe ID wie ein anderer deiner Computer. Wahrscheinlich ist einer von ihnen eine Kopie des anderen.
       *[other] { $target } hat dieselbe ID wie ein anderer deiner Computer. Wahrscheinlich ist einer von ihnen eine Kopie des anderen.
    }
    .help = Richte CortexKit auf der Kopie ganz neu ein.
saved_request_unreadable = { $computer ->
        [here] Die gespeicherte Anfrage dieses Computers, deinem Konto beizutreten, kann nicht gelesen werden.
        [unnamed] Die gespeicherte Anfrage des Computers, deinem Konto beizutreten, kann nicht gelesen werden.
       *[other] Die gespeicherte Anfrage von { $computer }, deinem Konto beizutreten, kann nicht gelesen werden.
    }
    .help = { $computer ->
        [here] Entferne die Anfrage und melde dich dann neu an.
        [unnamed] Entferne die Anfrage dort und melde dich dann neu an.
       *[other] Entferne die Anfrage dort und melde dich dann neu an.
    }
settings_not_approved = „{ -connected-devices }“ verwendet die Standardeinstellungen, bis du deine eigenen genehmigst.
    .help = Sieh dir deine Einstellungen an und genehmige sie.
settings_refused = Die Einstellungen von „{ -connected-devices }“ enthalten einen Fehler und werden deshalb nicht verwendet.
    .help = Korrigiere sie.
sharing_switch_gone = Diesen Schalter gibt es für das Gerät nicht mehr.
    .help = Sieh dir das Gerät noch einmal an.
sign_in_ending = { $computer ->
        [here] Die Anmeldung bei deinem CortexKit-Konto konnte nicht erneuert werden. Sie endet am { DAY($at) }.
        [unnamed] Die Anmeldung des Computers bei deinem CortexKit-Konto konnte nicht erneuert werden. Sie endet am { DAY($at) }.
       *[other] Die Anmeldung von { $computer } bei deinem CortexKit-Konto konnte nicht erneuert werden. Sie endet am { DAY($at) }.
    }
    .help = { $computer ->
        [here] Es wird automatisch noch einmal versucht. Falls die Anmeldung nicht mehr gilt, melde dich neu an.
        [unnamed] Es wird automatisch noch einmal versucht. Falls die Anmeldung nicht mehr gilt, melde dich dort neu an.
       *[other] Es wird automatisch noch einmal versucht. Falls die Anmeldung nicht mehr gilt, melde dich dort neu an.
    }
sign_in_needed = { $computer ->
        [here] Dieser Computer muss sich neu bei deinem CortexKit-Konto anmelden.
        [unnamed] Der Computer muss sich neu bei deinem CortexKit-Konto anmelden.
       *[other] { $computer } muss sich neu bei deinem CortexKit-Konto anmelden.
    }
    .help = { $computer ->
        [here] Melde dich neu an.
        [unnamed] Melde dich dort neu an.
       *[other] Melde dich dort neu an.
    }
some_devices_cannot_connect = { $count ->
        [one] { $total ->
                [1] Das gekoppelte Gerät kann sich nicht verbinden.
               *[other] Eines von { $total } gekoppelten Geräten kann sich nicht verbinden.
            }
       *[other] { $count } von { $total } gekoppelten Geräten können sich nicht verbinden.
    }
    .help = Sieh dir die Geräte an. Dort steht jeweils, warum.
still_starting = { $target ->
        [unnamed] CortexKit startet auf dem Computer noch.
       *[other] CortexKit startet auf { $target } noch.
    }
store_damaged = { $computer ->
        [here] Auf diesem Computer sind die Daten zu deinen gekoppelten Geräten beschädigt oder nicht lesbar.
        [unnamed] Auf dem Computer sind die Daten zu deinen gekoppelten Geräten beschädigt oder nicht lesbar.
       *[other] Auf { $computer } sind die Daten zu deinen gekoppelten Geräten beschädigt oder nicht lesbar.
    }
    .help = Repariere die Daten mit dem unten stehenden Befehl. Deine Geräte bleiben dabei in der Regel gekoppelt. Falls sich die Daten nicht reparieren lassen, steht auf der verlinkten Seite, was du tun kannst.
store_log_large = Die Datenbank von „{ -connected-devices }“ belegt viel mehr Speicherplatz als nötig.
    .help = Starte „{ -connected-devices }“ neu.
target_left_account = { $target ->
        [unnamed] Der Computer ist nicht mehr in deinem Konto.
       *[other] { $target } ist nicht mehr in deinem Konto.
    }
too_large = { $most ->
        [missing] Das ist zu groß für die Verbindung.
       *[other] Das ist zu groß für die Verbindung. Höchstens { $most } sind möglich.
    }
too_many_unconfirmed = { $device ->
        [missing] { $target ->
                [unnamed] Der Computer nimmt von diesem Gerät keine Änderungen mehr an, weil zu viele frühere noch unbestätigt sind.
               *[other] { $target } nimmt von diesem Gerät keine Änderungen mehr an, weil zu viele frühere noch unbestätigt sind.
            }
        [unnamed] { $target ->
                [unnamed] Der Computer kann keine Änderungen mehr an den anderen senden, weil zu viele frühere noch unbestätigt sind.
               *[other] { $target } nimmt vom Computer keine Änderungen mehr an, weil zu viele frühere noch unbestätigt sind.
            }
       *[other] { $target ->
                [unnamed] Der andere Computer nimmt von { $device } keine Änderungen mehr an, weil zu viele frühere noch unbestätigt sind.
               *[other] { $target } nimmt von { $device } keine Änderungen mehr an, weil zu viele frühere noch unbestätigt sind.
            }
    }
    .help = { $device ->
        [missing] Lass die App eine Minute lang offen, damit sie bestätigt werden.
        [unnamed] Lass den Computer eine Minute lang an, damit sie bestätigt werden.
       *[other] Lass { $device } eine Minute lang an, damit sie bestätigt werden.
    }
too_much_at_once = { $target ->
        [unnamed] Mit dem Computer läuft gerade zu viel gleichzeitig.
       *[other] Mit { $target } läuft gerade zu viel gleichzeitig.
    }
    .help = Warte einen Moment.
unpaired_again = { $count ->
        [one] Eine ältere Geräteliste wurde wieder eingespielt. Ein Gerät, das du entkoppelt hattest, wurde deshalb noch einmal entkoppelt.
       *[other] Eine ältere Geräteliste wurde wieder eingespielt. { $count } Geräte, die du entkoppelt hattest, wurden deshalb noch einmal entkoppelt.
    }
    .help = { $count ->
        [one] Wenn du es verwenden möchtest, kopple es neu.
       *[other] Wenn du eines davon verwenden möchtest, kopple es neu.
    }
unpaired_device_fault = Ein Gerät, das noch nicht gekoppelt ist, kann sich nicht verbinden.
    .help = Sieh dir das Gerät an. Dort steht, warum.
unpaired_record_damaged = Die Aufzeichnung der Geräte, die du entkoppelt hast, ist beschädigt oder nicht lesbar. Bis sie repariert ist, lassen sich gekoppelte Geräte nicht aus einer Sicherung zurückholen. Alles andere funktioniert.
    .help = Schick einen Diagnosebericht, damit sie repariert werden kann.
vault_too_old = „{ -connected-devices }“ kann nicht starten, weil „{ -credential-vault }“ zu alt ist.
    .help = Aktualisiere „{ -credential-vault }“.
words_wrong = Die eingegebenen Wörter stimmen nicht mit denen auf dem Telefon überein.
    .help = Fang noch einmal mit einem neuen Code an.
work_not_confirmed = { $computer ->
        [here] Dieser Computer ist jetzt in einem anderen Konto als vorher. Bis du es erlaubst, können die Fonsos auf diesem Computer weder gespeicherte Schlüssel noch die Berechtigungen nutzen, die du ihnen gegeben hast.
        [unnamed] Der Computer ist jetzt in einem anderen Konto als vorher. Bis du es dort erlaubst, können die Fonsos auf dem Computer weder gespeicherte Schlüssel noch die Berechtigungen nutzen, die du ihnen gegeben hast.
       *[other] { $computer } ist jetzt in einem anderen Konto als vorher. Bis du es dort erlaubst, können die Fonsos auf dem Computer weder gespeicherte Schlüssel noch die Berechtigungen nutzen, die du ihnen gegeben hast.
    }
    .help = { $computer ->
        [here] Es wurde nichts gelöscht. Wenn du es erlaubt hast, geht die Arbeit auf diesem Computer weiter. Kopple danach die Geräte aus dem früheren Konto neu.
        [unnamed] Es wurde nichts gelöscht. Wenn du es dort erlaubt hast, geht die Arbeit auf dem Computer weiter. Kopple danach die Geräte aus dem früheren Konto neu mit dem Computer.
       *[other] Es wurde nichts gelöscht. Wenn du es auf { $computer } erlaubt hast, geht die Arbeit dort weiter. Kopple danach die Geräte aus dem früheren Konto neu mit dem Computer.
    }
wrong_kind_of_device = Das Gerät gehört nicht zur ausgewählten Geräteart.
    .help = Wähle die richtige Art und fang neu an.

### Phrases: the texts of the card that a computer files after its return into the account

ask_until_then = Fonsos auf { $target } fragen dich bis dahin jedes Mal
back_in_account = { $target }, seit dem { DAY($since) } wieder in deinem Konto
could_not_reach = Nicht erreichbar
go_on_asking = Fonsos auf { $target } fragen dich weiter jedes Mal, bis ein anderer deiner Computer eingeschaltet ist.
removed_allowed_again = Berechtigungen, die du inzwischen auf einem anderen Computer widerrufen hast, würden auf { $target } wieder gelten, bis der andere Computer eingeschaltet ist
stop_asking = Fonsos auf { $target } fragen nicht mehr um Erlaubnis für das, was du für alle deine Computer erlaubt hast
this_computer = Dieser Computer
unreached_computers = { $computers }
use_permissions_again = Die Berechtigungen für alle deine Computer wieder nutzen?
use_permissions_here = Dürfen Fonsos auf { $target } die Berechtigungen nutzen, die du für alle deine Computer erteilt hast?
use_them_now = Jetzt nutzen
wait_for_others = Auf die anderen warten
what_can_happen = Was passieren kann

### Phrases: the questions of "Verify it's you"

accept_new_account_key = { $computer ->
        [here] Den neuen Signaturschlüssel deines CortexKit-Kontos auf diesem Computer akzeptieren? Bestätige nur, wenn der CortexKit-Support dich darum gebeten hat. Sonst gibt sich vielleicht jemand als der Kontodienst aus.
        [unnamed] Den neuen Signaturschlüssel deines CortexKit-Kontos auf einem deiner Computer akzeptieren? Bestätige nur, wenn der CortexKit-Support dich darum gebeten hat. Sonst gibt sich vielleicht jemand als der Kontodienst aus.
       *[other] Den neuen Signaturschlüssel deines CortexKit-Kontos auf { $computer } akzeptieren? Bestätige nur, wenn der CortexKit-Support dich darum gebeten hat. Sonst gibt sich vielleicht jemand als der Kontodienst aus.
    }
add_computer_that_may_add = { $network ->
        [other] { $replacement ->
                [yes] „{ $name }“ hinzufügen? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem und anderen Computern, darf später neue hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden und anderen Computern, darf später neue hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } und anderen Computern, darf später neue hinzufügen.
                                    }
                                [1] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem und noch 1 Computer, darf später neue hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden und noch 1 Computer, darf später neue hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } und noch 1 Computer, darf später neue hinzufügen.
                                    }
                               *[other] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem und { $others } Computern, darf später neue hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden und { $others } anderen Computern, darf später neue hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } und { $others } anderen Computern, darf später neue hinzufügen.
                                    }
                            } Anderes Netz: wartet 10 Min. { $replaces ->
                                [missing] Ersetzt einen früheren Eintrag.
                               *[other] Ersetzt „{ $replaces }“.
                            }
                       *[this_only] { $computer ->
                                [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer, darf später neue hinzufügen.
                                [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden Computer, darf später neue hinzufügen.
                               *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer }, darf später neue Computer hinzufügen.
                            } Anderes Netz: Er wartet 10 Min. { $replaces ->
                                [missing] Er ersetzt einen früheren Eintrag.
                               *[other] Er ersetzt „{ $replaces }“.
                            }
                    }
               *[no] „{ $name }“ hinzufügen? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer und anderen und darf später weitere hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden Computer und anderen und darf später weitere hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } und anderen Computern und darf später weitere hinzufügen.
                                    }
                                [1] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer und noch einem und darf später weitere hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden Computer und noch einem und darf später weitere hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } und noch einem Computer und darf später weitere hinzufügen.
                                    }
                               *[other] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer und { $others } anderen und darf später weitere hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden Computer und { $others } anderen und darf später weitere hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } und { $others } anderen Computern und darf später weitere hinzufügen.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer zusammen und darf später weitere Computer hinzufügen.
                                [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden Computer zusammen und darf später weitere Computer hinzufügen.
                               *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } zusammen und darf später weitere Computer hinzufügen.
                            }
                    } Anderes Netz: Er wartet 10 Minuten.
            }
       *[same] { $replacement ->
                [yes] „{ $name }“ hinzufügen? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer und anderen zusammen und darf später weitere hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden Computer und anderen zusammen und darf später weitere hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } und anderen Computern zusammen und darf später weitere hinzufügen.
                                    }
                                [1] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer und noch einem zusammen und darf später weitere hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden Computer und noch einem zusammen und darf später weitere hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } und noch einem Computer zusammen und darf später weitere hinzufügen.
                                    }
                               *[other] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer und { $others } anderen zusammen und darf später weitere hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit dem anfragenden Computer und { $others } anderen zusammen und darf später weitere hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit { $computer } und { $others } anderen Computern zusammen und darf später weitere hinzufügen.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer zusammen. Er darf später weitere Computer hinzufügen.
                                [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer zusammen. Er darf später weitere Computer hinzufügen.
                               *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } zusammen. Er darf später weitere Computer hinzufügen.
                            }
                    } { $replaces ->
                        [missing] Er ersetzt einen früheren Eintrag.
                       *[other] Er ersetzt „{ $replaces }“.
                    }
               *[no] „{ $name }“ hinzufügen? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und anderen zusammen. Er darf später weitere Computer hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und anderen zusammen. Er darf später weitere Computer hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und anderen zusammen. Er darf später weitere Computer hinzufügen.
                                    }
                                [1] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und einem anderen zusammen. Er darf später weitere Computer hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und einem anderen zusammen. Er darf später weitere Computer hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und einem anderen zusammen. Er darf später weitere Computer hinzufügen.
                                    }
                               *[other] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und { $others } anderen zusammen. Er darf später weitere Computer hinzufügen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und { $others } anderen zusammen. Er darf später weitere Computer hinzufügen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und { $others } anderen zusammen. Er darf später weitere Computer hinzufügen.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer zusammen. Er darf später weitere Computer hinzufügen.
                                [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer zusammen. Er darf später weitere Computer hinzufügen.
                               *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } zusammen. Er darf später weitere Computer hinzufügen.
                            }
                    }
            }
    }
add_computer_to_account = { $network ->
        [other] { $replacement ->
                [yes] „{ $name }“ hinzufügen? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem und anderen Computern zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden und anderen Computern zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und anderen Computern zusammen.
                                    }
                                [1] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem und noch einem zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden und noch einem Computer zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und noch einem zusammen.
                                    }
                               *[other] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem und { $others } weiteren zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden und { $others } weiteren Computern zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und { $others } weiteren zusammen.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer zusammen.
                                [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer zusammen.
                               *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } zusammen.
                            }
                    } Nicht in deinem Netz: Er wartet 10 Min. { $replaces ->
                        [missing] Er ersetzt einen früheren Eintrag.
                       *[other] Er ersetzt „{ $replaces }“.
                    }
               *[no] „{ $name }“ hinzufügen? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und anderen zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und anderen zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und anderen zusammen.
                                    }
                                [1] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und einem anderen zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und einem anderen zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und einem anderen zusammen.
                                    }
                               *[other] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und { $others } anderen zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und { $others } anderen zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und { $others } anderen zusammen.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer zusammen.
                                [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer zusammen.
                               *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } zusammen.
                            }
                    } Er ist nicht in deinem Netz und muss 10 Minuten warten.
            }
       *[same] { $replacement ->
                [yes] „{ $name }“ hinzufügen? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und anderen zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und anderen zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und anderen zusammen.
                                    }
                                [1] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und einem anderen zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und einem anderen zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und einem anderen zusammen.
                                    }
                               *[other] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und { $others } anderen zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und { $others } anderen zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und { $others } anderen zusammen.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer zusammen.
                                [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer zusammen.
                               *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } zusammen.
                            }
                    } { $replaces ->
                        [missing] Er ersetzt einen früheren Eintrag.
                       *[other] Er ersetzt den früheren Eintrag „{ $replaces }“.
                    }
               *[no] „{ $name }“ hinzufügen? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und anderen zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und anderen zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und anderen zusammen.
                                    }
                                [1] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und einem anderen zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und einem anderen zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und einem anderen zusammen.
                                    }
                               *[other] { $computer ->
                                        [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und { $others } anderen zusammen.
                                        [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer und { $others } anderen zusammen.
                                       *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } und { $others } anderen zusammen.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer zusammen.
                                [unnamed] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit dem anfragenden Computer zusammen.
                               *[other] Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit { $computer } zusammen.
                            }
                    }
            }
    }
allow_alfonso_to_answer_approvals = { $computer ->
        [here] Darf Alfonso auf diesem Computer Genehmigungsanfragen von „{ $target }“ beantworten?
        [unnamed] Darf Alfonso auf einem deiner Computer Genehmigungsanfragen von „{ $target }“ beantworten?
       *[other] Darf Alfonso auf { $computer } Genehmigungsanfragen von „{ $target }“ beantworten?
    }
allow_device_actions = { $availability ->
        [future_unlisted] { $computer ->
                [here] Darf „{ $device }“ diese Aktionen auf diesem Computer ausführen, sobald sie verfügbar sind?
                [unnamed] Darf „{ $device }“ diese Aktionen auf einem deiner Computer ausführen, sobald sie verfügbar sind?
               *[other] Darf „{ $device }“ diese Aktionen auf { $computer } ausführen, sobald sie verfügbar sind?
            }
        [future_listed] { $actions ->
                [missing] { $computer ->
                        [here] Darf „{ $device }“ diese Aktionen auf diesem Computer ausführen, sobald sie verfügbar sind?
                        [unnamed] Darf „{ $device }“ diese Aktionen auf einem deiner Computer ausführen, sobald sie verfügbar sind?
                       *[other] Darf „{ $device }“ diese Aktionen auf { $computer } ausführen, sobald sie verfügbar sind?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] Darf „{ $device }“ diese Aktionen auf diesem Computer ausführen, sobald sie verfügbar sind: { $actions }?
                                [unnamed] Darf „{ $device }“ diese Aktionen auf einem deiner Computer ausführen, sobald sie verfügbar sind: { $actions }?
                               *[other] Darf „{ $device }“ diese Aktionen auf { $computer } ausführen, sobald sie verfügbar sind: { $actions }?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] Darf „{ $device }“ diese Aktionen auf diesem Computer ausführen, sobald sie verfügbar sind: { $actions } und weitere?
                                        [unnamed] Darf „{ $device }“ diese Aktionen auf einem deiner Computer ausführen, sobald sie verfügbar sind: { $actions } und weitere?
                                       *[other] Darf „{ $device }“ diese Aktionen auf { $computer } ausführen, sobald sie verfügbar sind: { $actions } und weitere?
                                    }
                               *[other] { $computer ->
                                        [here] Darf „{ $device }“ diese Aktionen auf diesem Computer ausführen, sobald sie verfügbar sind: { $actions } und { $more } weitere?
                                        [unnamed] Darf „{ $device }“ diese Aktionen auf einem deiner Computer ausführen, sobald sie verfügbar sind: { $actions } und { $more } weitere?
                                       *[other] Darf „{ $device }“ diese Aktionen auf { $computer } ausführen, sobald sie verfügbar sind: { $actions } und { $more } weitere?
                                    }
                            }
                       *[no] { $computer ->
                                [here] Darf „{ $device }“ diese Aktionen auf diesem Computer ausführen, sobald sie verfügbar sind: { $actions }?
                                [unnamed] Darf „{ $device }“ diese Aktionen auf einem deiner Computer ausführen, sobald sie verfügbar sind: { $actions }?
                               *[other] Darf „{ $device }“ diese Aktionen auf { $computer } ausführen, sobald sie verfügbar sind: { $actions }?
                            }
                    }
            }
       *[available] { $actions ->
                [missing] { $computer ->
                        [here] Darf „{ $device }“ das auf diesem Computer wieder tun?
                        [unnamed] Darf „{ $device }“ das auf einem deiner Computer wieder tun?
                       *[other] Darf „{ $device }“ das auf { $computer } wieder tun?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] Darf „{ $device }“ das auf diesem Computer wieder tun: { $actions }?
                                [unnamed] Darf „{ $device }“ das auf einem deiner Computer wieder tun: { $actions }?
                               *[other] Darf „{ $device }“ das auf { $computer } wieder tun: { $actions }?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] Darf „{ $device }“ das auf diesem Computer wieder tun: { $actions } und weitere?
                                        [unnamed] Darf „{ $device }“ das auf einem deiner Computer wieder tun: { $actions } und weitere?
                                       *[other] Darf „{ $device }“ das auf { $computer } wieder tun: { $actions } und weitere?
                                    }
                               *[other] { $computer ->
                                        [here] Darf „{ $device }“ das auf diesem Computer wieder tun: { $actions } und { $more } weitere?
                                        [unnamed] Darf „{ $device }“ das auf einem deiner Computer wieder tun: { $actions } und { $more } weitere?
                                       *[other] Darf „{ $device }“ das auf { $computer } wieder tun: { $actions } und { $more } weitere?
                                    }
                            }
                       *[no] { $computer ->
                                [here] Darf „{ $device }“ das auf diesem Computer wieder tun: { $actions }?
                                [unnamed] Darf „{ $device }“ das auf einem deiner Computer wieder tun: { $actions }?
                               *[other] Darf „{ $device }“ das auf { $computer } wieder tun: { $actions }?
                            }
                    }
            }
    }
allow_device_sign_ins_and_keys = { $identity ->
        [named] { $device ->
                [missing] { $computer ->
                        [here] Darf das Gerät mit dem Schlüssel { $key } auf diesem Computer Anmeldungen und Schlüssel verwenden?
                        [unnamed] Darf das Gerät mit dem Schlüssel { $key } auf einem deiner Computer Anmeldungen und Schlüssel verwenden?
                       *[other] Darf das Gerät mit dem Schlüssel { $key } auf { $computer } Anmeldungen und Schlüssel verwenden?
                    }
               *[other] { $computer ->
                        [here] Darf „{ $device }“ (Schlüssel { $key }) auf diesem Computer Anmeldungen und Schlüssel verwenden?
                        [unnamed] Darf „{ $device }“ (Schlüssel { $key }) auf einem deiner Computer Anmeldungen und Schlüssel verwenden?
                       *[other] Darf „{ $device }“ (Schlüssel { $key }) auf { $computer } Anmeldungen und Schlüssel verwenden?
                    }
            }
       *[key_only] { $computer ->
                [here] Darf das Gerät mit dem Schlüssel { $key } auf diesem Computer Anmeldungen und Schlüssel verwenden?
                [unnamed] Darf das Gerät mit dem Schlüssel { $key } auf einem deiner Computer Anmeldungen und Schlüssel verwenden?
               *[other] Darf das Gerät mit dem Schlüssel { $key } auf { $computer } Anmeldungen und Schlüssel verwenden?
            }
    }
allow_named_computer_to_add_devices = { $kinds ->
        [all] { $computer ->
                [here] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone, Desktop-Apps und Computer zu diesem Computer hinzufügen? Die Telefone und Desktop-Apps können dann hier Bestätigungen geben. Die Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
                [unnamed] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone, Desktop-Apps und Computer zu einem deiner Computer hinzufügen? Die Telefone und Desktop-Apps können dann auf diesem Computer Bestätigungen geben. Die Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
               *[other] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone, Desktop-Apps und Computer zu { $computer } hinzufügen? Die Telefone und Desktop-Apps können dann auf { $computer } Bestätigungen geben. Die Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
            }
        [phones_and_desktops] { $computer ->
                [here] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone und Desktop-Apps zu diesem Computer hinzufügen? Diese Telefone und Desktop-Apps können dann hier Bestätigungen geben.
                [unnamed] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone und Desktop-Apps zu einem deiner Computer hinzufügen? Diese Telefone und Desktop-Apps können dann auf diesem Computer Bestätigungen geben.
               *[other] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone und Desktop-Apps zu { $computer } hinzufügen? Diese Telefone und Desktop-Apps können dann auf { $computer } Bestätigungen geben.
            }
        [phones_and_computers] { $computer ->
                [here] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone und Computer zu diesem Computer hinzufügen? Die Telefone können dann hier Bestätigungen geben. Die Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
                [unnamed] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone und Computer zu einem deiner Computer hinzufügen? Die Telefone können dann auf diesem Computer Bestätigungen geben. Die Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
               *[other] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone und Computer zu { $computer } hinzufügen? Die Telefone können dann auf { $computer } Bestätigungen geben. Die Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
            }
        [desktops_and_computers] { $computer ->
                [here] Darf „{ $target }“ (Schlüssel { $key }) neue Desktop-Apps und Computer zu diesem Computer hinzufügen? Die Desktop-Apps können dann hier Bestätigungen geben. Die Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
                [unnamed] Darf „{ $target }“ (Schlüssel { $key }) neue Desktop-Apps und Computer zu einem deiner Computer hinzufügen? Die Desktop-Apps können dann auf diesem Computer Bestätigungen geben. Die Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
               *[other] Darf „{ $target }“ (Schlüssel { $key }) neue Desktop-Apps und Computer zu { $computer } hinzufügen? Die Desktop-Apps können dann auf { $computer } Bestätigungen geben. Die Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
            }
        [phones] { $computer ->
                [here] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone zu diesem Computer hinzufügen? Diese Telefone können dann hier Bestätigungen geben.
                [unnamed] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone zu einem deiner Computer hinzufügen? Diese Telefone können dann auf diesem Computer Bestätigungen geben.
               *[other] Darf „{ $target }“ (Schlüssel { $key }) neue Telefone zu { $computer } hinzufügen? Diese Telefone können dann auf { $computer } Bestätigungen geben.
            }
        [desktops] { $computer ->
                [here] Darf „{ $target }“ (Schlüssel { $key }) neue Desktop-Apps zu diesem Computer hinzufügen? Diese Desktop-Apps können dann hier Bestätigungen geben.
                [unnamed] Darf „{ $target }“ (Schlüssel { $key }) neue Desktop-Apps zu einem deiner Computer hinzufügen? Diese Desktop-Apps können dann auf diesem Computer Bestätigungen geben.
               *[other] Darf „{ $target }“ (Schlüssel { $key }) neue Desktop-Apps zu { $computer } hinzufügen? Diese Desktop-Apps können dann auf { $computer } Bestätigungen geben.
            }
       *[computers] { $computer ->
                [here] Darf „{ $target }“ (Schlüssel { $key }) neue Computer zu diesem Computer hinzufügen? Sie teilen dann genauso viel wie Computer, die du von Hand koppelst.
                [unnamed] Darf „{ $target }“ (Schlüssel { $key }) neue Computer zu einem deiner Computer hinzufügen? Sie teilen dann genauso viel wie Computer, die du von Hand koppelst.
               *[other] Darf „{ $target }“ (Schlüssel { $key }) neue Computer zu { $computer } hinzufügen? Sie teilen dann genauso viel wie Computer, die du von Hand koppelst.
            }
    }
allow_sharing_switch = { $count ->
        [one] { $computer ->
                [here] Für „{ $target }“ (Schlüssel { $key }) auf diesem Computer erlauben: { $switch } ({ $count } Aktion)?
                [unnamed] Für „{ $target }“ (Schlüssel { $key }) auf einem deiner Computer erlauben: { $switch } ({ $count } Aktion)?
               *[other] Für „{ $target }“ (Schlüssel { $key }) auf { $computer } erlauben: { $switch } ({ $count } Aktion)?
            }
       *[other] { $computer ->
                [here] Für „{ $target }“ (Schlüssel { $key }) auf diesem Computer erlauben: { $switch } ({ $count } Aktionen)?
                [unnamed] Für „{ $target }“ (Schlüssel { $key }) auf einem deiner Computer erlauben: { $switch } ({ $count } Aktionen)?
               *[other] Für „{ $target }“ (Schlüssel { $key }) auf { $computer } erlauben: { $switch } ({ $count } Aktionen)?
            }
    }
allow_unnamed_computer_to_add_devices = { $devices ->
        [none] { $computers ->
                [yes] { $computer ->
                        [here] Darf der Computer mit dem Schlüssel { $key } hier andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
                        [unnamed] Darf der Computer mit dem Schlüssel { $key } auf einem deiner Computer andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
                       *[other] Darf der Computer mit dem Schlüssel { $key } auf { $computer } andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
                    }
               *[no] { $computer ->
                        [here] Darf der Computer mit dem Schlüssel { $key } hier andere Computer hinzufügen?
                        [unnamed] Darf der Computer mit dem Schlüssel { $key } auf einem deiner Computer andere Computer hinzufügen?
                       *[other] Darf der Computer mit dem Schlüssel { $key } auf { $computer } andere Computer hinzufügen?
                    }
            }
        [phones] { $computers ->
                [yes] { $computer ->
                        [here] Darf der Computer mit dem Schlüssel { $key } neue Telefone für diesen Computer bestätigen? Diese Telefone können dann hier Bestätigungen geben. Und darf er auch andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst. Ein Ja erlaubt beides.
                        [unnamed] Darf der Computer mit dem Schlüssel { $key } neue Telefone für einen deiner Computer bestätigen? Diese Telefone können dann auf diesem Computer Bestätigungen geben. Und darf er auch andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst. Ein Ja erlaubt beides.
                       *[other] Darf der Computer mit dem Schlüssel { $key } neue Telefone für { $computer } bestätigen? Diese Telefone können dann auf { $computer } Bestätigungen geben. Und darf er auch andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst. Ein Ja erlaubt beides.
                    }
               *[no] { $computer ->
                        [here] Darf der Computer mit dem Schlüssel { $key } neue Telefone für diesen Computer bestätigen? Diese Telefone können dann hier Bestätigungen geben.
                        [unnamed] Darf der Computer mit dem Schlüssel { $key } neue Telefone für einen deiner Computer bestätigen? Diese Telefone können dann auf diesem Computer Bestätigungen geben.
                       *[other] Darf der Computer mit dem Schlüssel { $key } neue Telefone für { $computer } bestätigen? Diese Telefone können dann auf { $computer } Bestätigungen geben.
                    }
            }
        [desktops] { $computers ->
                [yes] { $computer ->
                        [here] Darf der Computer mit dem Schlüssel { $key } neue Desktop-Apps für diesen Computer bestätigen? Diese Desktop-Apps können dann hier Bestätigungen geben. Und darf er auch andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst. Ein Ja erlaubt beides.
                        [unnamed] Darf der Computer mit dem Schlüssel { $key } neue Desktop-Apps für einen deiner Computer bestätigen? Diese Desktop-Apps können dann auf diesem Computer Bestätigungen geben. Und darf er auch andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst. Ein Ja erlaubt beides.
                       *[other] Darf der Computer mit dem Schlüssel { $key } neue Desktop-Apps für { $computer } bestätigen? Diese Desktop-Apps können dann auf { $computer } Bestätigungen geben. Und darf er auch andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst. Ein Ja erlaubt beides.
                    }
               *[no] { $computer ->
                        [here] Darf der Computer mit dem Schlüssel { $key } neue Desktop-Apps für diesen Computer bestätigen? Diese Desktop-Apps können dann hier Bestätigungen geben.
                        [unnamed] Darf der Computer mit dem Schlüssel { $key } neue Desktop-Apps für einen deiner Computer bestätigen? Diese Desktop-Apps können dann auf diesem Computer Bestätigungen geben.
                       *[other] Darf der Computer mit dem Schlüssel { $key } neue Desktop-Apps für { $computer } bestätigen? Diese Desktop-Apps können dann auf { $computer } Bestätigungen geben.
                    }
            }
       *[phones_and_desktops] { $computers ->
                [yes] { $computer ->
                        [here] Darf der Computer mit dem Schlüssel { $key } neue Telefone und Desktop-Apps für diesen Computer bestätigen? Diese Telefone und Desktop-Apps können dann hier Bestätigungen geben. Und darf er auch andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst. Ein Ja erlaubt beides.
                        [unnamed] Darf der Computer mit dem Schlüssel { $key } neue Telefone und Desktop-Apps für einen deiner Computer bestätigen? Diese Telefone und Desktop-Apps können dann auf diesem Computer Bestätigungen geben. Und darf er auch andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst. Ein Ja erlaubt beides.
                       *[other] Darf der Computer mit dem Schlüssel { $key } neue Telefone und Desktop-Apps für { $computer } bestätigen? Diese Telefone und Desktop-Apps können dann auf { $computer } Bestätigungen geben. Und darf er auch andere Computer hinzufügen? Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst. Ein Ja erlaubt beides.
                    }
               *[no] { $computer ->
                        [here] Darf der Computer mit dem Schlüssel { $key } neue Telefone und Desktop-Apps für diesen Computer bestätigen? Diese Telefone und Desktop-Apps können dann hier Bestätigungen geben.
                        [unnamed] Darf der Computer mit dem Schlüssel { $key } neue Telefone und Desktop-Apps für einen deiner Computer bestätigen? Diese Telefone und Desktop-Apps können dann auf diesem Computer Bestätigungen geben.
                       *[other] Darf der Computer mit dem Schlüssel { $key } neue Telefone und Desktop-Apps für { $computer } bestätigen? Diese Telefone und Desktop-Apps können dann auf { $computer } Bestätigungen geben.
                    }
            }
    }
choose_computer_hub = { $choice ->
        [set] { $target ->
                [missing] Einen Computer zum Hauptcomputer für alle deine Computer machen?
               *[other] „{ $target }“ zum Hauptcomputer für alle deine Computer machen?
            }
        [rejoin] { $target ->
                [missing] { $computer ->
                        [here] Diesen Computer ab jetzt mit dem anderen Computer synchron halten? Deine anderen Computer ändern sich nicht.
                        [unnamed] Den Computer, der um Zustimmung bittet, ab jetzt mit dem anderen Computer synchron halten? Deine anderen Computer ändern sich nicht.
                       *[other] { $computer } ab jetzt mit dem anderen Computer synchron halten? Deine anderen Computer ändern sich nicht.
                    }
               *[other] { $computer ->
                        [here] Diesen Computer ab jetzt mit „{ $target }“ synchron halten? Nur dieser Computer ändert sich.
                        [unnamed] Den Computer, der um Zustimmung bittet, ab jetzt mit „{ $target }“ synchron halten? Deine anderen Computer ändern sich nicht.
                       *[other] { $computer } ab jetzt mit „{ $target }“ synchron halten? Deine anderen Computer ändern sich nicht.
                    }
            }
        [rejoin_unnamed] { $computer ->
                [here] Diesen Computer ab jetzt mit dem anderen Computer synchron halten? Deine anderen Computer ändern sich nicht.
                [unnamed] Den Computer, der um Zustimmung bittet, ab jetzt mit dem anderen Computer synchron halten? Deine anderen Computer ändern sich nicht.
               *[other] { $computer } ab jetzt mit dem anderen Computer synchron halten? Deine anderen Computer ändern sich nicht.
            }
        [leave] { $target ->
                [missing] { $computer ->
                        [here] Darauf verzichten, diesen Computer mit dem anderen Computer zu synchronisieren? Er kehrt zu seinem früheren Stand zurück. Deine anderen Computer ändern sich nicht.
                        [unnamed] Darauf verzichten, den Computer, der um Zustimmung bittet, mit dem anderen Computer zu synchronisieren? Er kehrt zu seinem früheren Stand zurück. Deine anderen Computer ändern sich nicht.
                       *[other] Darauf verzichten, den Computer { $computer } mit dem anderen Computer zu synchronisieren? Er kehrt zu seinem früheren Stand zurück. Deine anderen Computer ändern sich nicht.
                    }
               *[other] { $computer ->
                        [here] Aufs Synchronisieren dieses Computers mit „{ $target }“ verzichten? Nur hier ändert sich etwas: Der alte Stand gilt wieder.
                        [unnamed] Darauf verzichten, den Computer, der um Zustimmung bittet, mit „{ $target }“ zu synchronisieren? Er kehrt zu seinem früheren Stand zurück. Deine anderen Computer ändern sich nicht.
                       *[other] Darauf verzichten, den Computer { $computer } mit „{ $target }“ zu synchronisieren? Er kehrt zu seinem früheren Stand zurück. Deine anderen Computer ändern sich nicht.
                    }
            }
        [leave_unnamed] { $computer ->
                [here] Darauf verzichten, diesen Computer mit dem anderen Computer zu synchronisieren? Er kehrt zu seinem früheren Stand zurück. Deine anderen Computer ändern sich nicht.
                [unnamed] Darauf verzichten, den Computer, der um Zustimmung bittet, mit dem anderen Computer zu synchronisieren? Er kehrt zu seinem früheren Stand zurück. Deine anderen Computer ändern sich nicht.
               *[other] Darauf verzichten, den Computer { $computer } mit dem anderen Computer zu synchronisieren? Er kehrt zu seinem früheren Stand zurück. Deine anderen Computer ändern sich nicht.
            }
       *[clear] Ohne Hauptcomputer weitermachen? Deine Computer bleiben dann nicht synchron.
    }
confirm_pairing_with_other_computer = „{ $device }“ ({ $platform ->
        [ios] iOS
        [android] Android
        [macos] macOS
        [windows] Windows
        [linux] Linux
       *[unknown] unbekanntes System
    }, Schlüssel { $key }) mit „{ $target }“ koppeln? Bestätige nur, wenn auf „{ $device }“ der Code { $digits } steht. { $class ->
        [phone] Das Gerät bekommt auf „{ $target }“ den Standardzugriff für Telefone. Um Anmeldungen und Schlüssel zu verwenden, braucht es dort eine Bestätigung.
       *[app] Das Gerät bekommt auf „{ $target }“ den Standardzugriff für Desktop-Apps. Um Anmeldungen und Schlüssel zu verwenden, braucht es dort vielleicht eine Bestätigung.
    }
give_device_more_operations = { $count ->
        [one] „{ $device }“ Zugriff auf { $count } weitere Aktion geben?
       *[other] „{ $device }“ Zugriff auf { $count } weitere Aktionen geben?
    }
give_future_devices_more_operations = { $class ->
        [phone] { $count ->
                [one] Telefonen, die ein anderer Computer hinzufügt, über die Gruppe „{ $group }“ Zugriff auf { $count } weitere Aktion geben?
               *[other] Telefonen, die ein anderer Computer hinzufügt, über die Gruppe „{ $group }“ Zugriff auf { $count } weitere Aktionen geben?
            }
       *[app] { $count ->
                [one] Desktop-Apps, die ein anderer Computer hinzufügt, über die Gruppe „{ $group }“ Zugriff auf { $count } weitere Aktion geben?
               *[other] Desktop-Apps, die ein anderer Computer hinzufügt, über die Gruppe „{ $group }“ Zugriff auf { $count } weitere Aktionen geben?
            }
    }
give_group_operation = { $grant ->
        [share_sheet] Der Gruppe „{ $group }“ 1 weitere Aktion im Teilen-Menü geben: { $operation }?
       *[operation] Der Gruppe „{ $group }“ 1 weitere Aktion geben: { $operation }?
    } { $used_by ->
        [future] Die Gruppe gilt für Geräte, die ein anderer Computer hinzufügt.
        [current_and_future] { $devices ->
                [missing] Die Gruppe gilt für einige deiner Geräte sowie für Geräte, die ein anderer Computer hinzufügt.
               *[other] { $has_more ->
                        [missing] Die Gruppe gilt für { $devices } sowie für Geräte, die ein anderer Computer hinzufügt.
                        [yes] { $more ->
                                [missing] Die Gruppe gilt für { $devices } und weitere Geräte sowie für Geräte, die ein anderer Computer hinzufügt.
                                [one] Die Gruppe gilt für { $devices } und { $more } weiteres Gerät sowie für Geräte, die ein anderer Computer hinzufügt.
                               *[other] Die Gruppe gilt für { $devices } und { $more } weitere Geräte sowie für Geräte, die ein anderer Computer hinzufügt.
                            }
                       *[no] Die Gruppe gilt für { $devices } sowie für Geräte, die ein anderer Computer hinzufügt.
                    }
            }
       *[current] { $devices ->
                [missing] Die Gruppe gilt für einige deiner Geräte.
               *[other] { $has_more ->
                        [missing] Die Gruppe gilt für { $devices }.
                        [yes] { $more ->
                                [missing] Die Gruppe gilt für { $devices } und weitere Geräte.
                                [one] Die Gruppe gilt für { $devices } und { $more } weiteres Gerät.
                               *[other] Die Gruppe gilt für { $devices } und { $more } weitere Geräte.
                            }
                       *[no] Die Gruppe gilt für { $devices }.
                    }
            }
    }
introduce_two_computers = { $computer ->
        [here] „{ $left }“ und „{ $right }“ miteinander koppeln? Dieser Computer bürgt dann für beide. Sie teilen dann genauso viel wie Computer, die du von Hand koppelst.
        [unnamed] „{ $left }“ und „{ $right }“ miteinander koppeln? Ein anderer deiner Computer bürgt dann für beide. Sie teilen dann genauso viel wie Computer, die du von Hand koppelst.
       *[other] „{ $left }“ und „{ $right }“ miteinander koppeln? { $computer } bürgt dann für beide. Sie teilen dann genauso viel wie Computer, die du von Hand koppelst.
    }
join_computer_to_account = Darf der Computer „{ $device }“ ({ $platform }) deinem Konto beitreten und sich mit deinen anderen Geräten verbinden?
join_device_to_account = Darf „{ $device }“ ({ $platform }) deinem Konto beitreten?
keep_account_device = { $request ->
        [sign_in] Die Anmeldung von „{ $device }“ ({ $platform }) so lassen, wie sie ist? Jemand hat beantragt, sie zu ersetzen.
       *[membership] „{ $device }“ ({ $platform }) in deinem Konto behalten? Jemand hat beantragt, das Gerät zu entfernen.
    }
keep_replaced_computer = { $identity ->
        [named] { $target ->
                [missing] { $computer ->
                        [here] Diesen Computer als neuen Computer behalten? Die Fonsos und Anmeldungen, die dein anderer Computer übernommen hat, bleiben dort.
                        [unnamed] Einen deiner Computer als neuen Computer behalten? Die Fonsos und Anmeldungen, die dein anderer Computer übernommen hat, bleiben dort.
                       *[other] { $computer } als neuen Computer behalten? Die Fonsos und Anmeldungen, die dein anderer Computer übernommen hat, bleiben dort.
                    }
               *[other] { $computer ->
                        [here] Diesen Computer als neuen Computer behalten? Die Fonsos und Anmeldungen, die { $target } übernommen hat, bleiben dort.
                        [unnamed] Einen deiner Computer als neuen Computer behalten? Die Fonsos und Anmeldungen, die { $target } übernommen hat, bleiben dort.
                       *[other] { $computer } als neuen Computer behalten? Die Fonsos und Anmeldungen, die { $target } übernommen hat, bleiben dort.
                    }
            }
       *[unnamed] { $computer ->
                [here] Diesen Computer als neuen Computer behalten? Die Fonsos und Anmeldungen, die dein anderer Computer übernommen hat, bleiben dort.
                [unnamed] Einen deiner Computer als neuen Computer behalten? Die Fonsos und Anmeldungen, die dein anderer Computer übernommen hat, bleiben dort.
               *[other] { $computer } als neuen Computer behalten? Die Fonsos und Anmeldungen, die dein anderer Computer übernommen hat, bleiben dort.
            }
    }
keep_work_in_new_account = { $computer ->
        [here] Dieser Computer war vorher in einem anderen CortexKit-Konto. Die Chats, Projekte, gespeicherten Schlüssel und Berechtigungen auf dem Computer behalten und hier mit dem neuen Konto weitermachen?
        [unnamed] Der anfragende Computer war vorher in einem anderen CortexKit-Konto. Die Chats, Projekte, gespeicherten Schlüssel und Berechtigungen auf dem Computer behalten und dort mit dem neuen Konto weitermachen?
       *[other] { $computer } war vorher in einem anderen CortexKit-Konto. Die Chats, Projekte, gespeicherten Schlüssel und Berechtigungen auf dem Computer behalten und dort mit dem neuen Konto weitermachen?
    }
leave_account_keeps_keys = { $main ->
        [yes] { $last_approver ->
                [yes] „{ $target }“ aus deinem Konto entfernen? Kopplungen und geteilte Anmeldungen enden. Gespeicherte Schlüssel bleiben. Er ist der Hauptcomputer der anderen. Kein Gerät kann weitere Geräte zulassen.
               *[no] „{ $target }“ aus deinem Konto entfernen? Kopplungen und geteilte Anmeldungen enden. Gespeicherte Schlüssel bleiben. Er ist der Hauptcomputer der anderen.
            }
       *[no] { $last_approver ->
                [yes] „{ $target }“ aus deinem Konto entfernen? Kopplungen und geteilte Anmeldungen enden. Gespeicherte Schlüssel bleiben. Kein Gerät kann weitere Geräte zulassen.
               *[no] „{ $target }“ aus deinem Konto entfernen? Kopplungen und geteilte Anmeldungen enden. Gespeicherte Schlüssel bleiben.
            }
    }
leave_account_on_this_computer = { $main ->
        [yes] { $last_approver ->
                [yes] „{ $target }“ aus deinem Konto entfernen? Er verliert geteilte Anmeldungen und Schlüssel. Seine Kopplungen enden. Er ist der Hauptcomputer der anderen. Kein Gerät kann mehr neue Geräte zulassen.
               *[no] „{ $target }“ aus deinem Konto entfernen? Er verliert geteilte Anmeldungen und Schlüssel. Seine Kopplungen enden. Er ist der Hauptcomputer der anderen.
            }
       *[no] { $last_approver ->
                [yes] „{ $target }“ aus deinem Konto entfernen? Er verliert geteilte Anmeldungen und Schlüssel. Seine Kopplungen enden. Kein Gerät kann mehr neue Geräte zulassen.
               *[no] „{ $target }“ aus deinem Konto entfernen? Er verliert geteilte Anmeldungen und Schlüssel. Seine Kopplungen enden.
            }
    }
pair_approved_computer = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] „{ $target }“ (Schlüssel { $key }) mit diesem Computer koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ gab ihn frei.
                        [unnamed] „{ $target }“ (Schlüssel { $key }) mit einem deiner Computer koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ gab ihn frei.
                       *[other] „{ $target }“ (Schlüssel { $key }) mit { $computer } koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ gab ihn frei.
                    }
               *[other] „{ $target }“ (Schlüssel { $key }) mit „{ $local_computer }“ koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ gab ihn frei.
            }
       *[this_computer] { $computer ->
                [here] „{ $target }“ (Schlüssel { $key }) mit diesem Computer koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ gab ihn frei.
                [unnamed] „{ $target }“ (Schlüssel { $key }) mit einem deiner Computer koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ gab ihn frei.
               *[other] „{ $target }“ (Schlüssel { $key }) mit { $computer } koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ gab ihn frei.
            }
    }
pair_computer = { $access ->
        [add_devices] { $computer ->
                [here] Diesen Computer mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf dann deine Telefone und Alfonso hinzufügen. Die Telefone und Alfonso können dann hier Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                [unnamed] Einen deiner Computer mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf dann deine Telefone und Alfonso hinzufügen. Die Telefone und Alfonso können dann auf dem anfragenden Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
               *[other] { $computer } mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf dann deine Telefone und Alfonso hinzufügen. Die Telefone und Alfonso können dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
            }
        [add_devices_and_computers] { $computer ->
                [here] Diesen Computer mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf dann andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst. Auch Telefone und Alfonso darf „{ $target }“ hinzufügen. Die Telefone und Alfonso können dann hier Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                [unnamed] Einen deiner Computer mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf dann andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst. Auch Telefone und Alfonso darf „{ $target }“ hinzufügen. Die Telefone und Alfonso können dann auf dem anfragenden Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
               *[other] { $computer } mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf dann andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst. Auch Telefone und Alfonso darf „{ $target }“ hinzufügen. Die Telefone und Alfonso können dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
            }
        [add_computers] { $computer ->
                [here] Diesen Computer mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf dann hier andere Computer hinzufügen. Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
                [unnamed] Einen deiner Computer mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf dann auf dem anfragenden Computer andere Computer hinzufügen. Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
               *[other] { $computer } mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf dann auf { $computer } andere Computer hinzufügen. Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
            }
        [alfonso_and_add_computers] { $answers ->
                [missing] { $computer ->
                        [here] Diesen Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden. „{ $target }“ darf hier andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
                        [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden. „{ $target }“ darf auf dem anfragenden Computer andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
                       *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden. „{ $target }“ darf auf { $computer } andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
                    }
                [yes] { $computer ->
                        [here] Diesen Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten. „{ $target }“ darf hier andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
                        [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten. „{ $target }“ darf auf dem anfragenden Computer andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
                       *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten. „{ $target }“ darf auf { $computer } andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
                    }
               *[no] { $computer ->
                        [here] Diesen Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden. „{ $target }“ darf hier andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
                        [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden. „{ $target }“ darf auf dem anfragenden Computer andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
                       *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden. „{ $target }“ darf auf { $computer } andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
                    }
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] Diesen Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden.
                        [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden.
                       *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden.
                    }
                [yes] { $computer ->
                        [here] Diesen Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten.
                        [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten.
                       *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten.
                    }
               *[no] { $computer ->
                        [here] Diesen Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden.
                        [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden.
                       *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln? Alfonso kann „{ $target }“ dann verwenden.
                    }
            }
       *[pair_only] { $computer ->
                [here] Diesen Computer mit „{ $target }“ (Schlüssel { $key }) koppeln?
                [unnamed] Einen deiner Computer mit „{ $target }“ (Schlüssel { $key }) koppeln?
               *[other] { $computer } mit „{ $target }“ (Schlüssel { $key }) koppeln?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] „{ $target }“ ist dann auch mit deinen anderen Computern gekoppelt. Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
                [1] „{ $target }“ ist dann auch mit deinem anderen Computer gekoppelt. Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
               *[other] „{ $target }“ ist dann auch mit deinen { $others } anderen Computern gekoppelt. Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
            }
       *[none] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
    }
pair_computer_replacing = { $access ->
        [add_devices] { $computer ->
                [here] Statt „{ $old }“ „{ $target }“ (Schlüssel { $key }) koppeln? Dieser darf deine Telefone und Alfonso hinzufügen, die hier bestätigen und Anmeldungen und Schlüssel nutzen.
                [unnamed] Einen deiner Computer mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? „{ $target }“ darf dann deine Telefone und Alfonso hinzufügen. Die Telefone und Alfonso können dann auf dem anfragenden Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
               *[other] { $computer } mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? „{ $target }“ darf dann deine Telefone und Alfonso hinzufügen. Die Telefone und Alfonso können dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
            }
        [add_computers] { $computer ->
                [here] Von „{ $old }“ entkoppeln und mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $target }“ darf hier Computer hinzufügen, die genauso viel teilen wie von Hand gekoppelte.
                [unnamed] Einen deiner Computer mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? „{ $target }“ darf dann auf dem anfragenden Computer andere Computer hinzufügen. Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
               *[other] { $computer } mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? „{ $target }“ darf dann auf { $computer } andere Computer hinzufügen. Diese Computer teilen dann genauso viel wie Computer, die du von Hand koppelst.
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] Diesen Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) statt „{ $old }“ koppeln? Alfonso kann „{ $target }“ dann verwenden.
                        [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden.
                       *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden.
                    }
                [yes] { $computer ->
                        [here] Diesen Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) statt „{ $old }“ koppeln? Alfonso kann „{ $target }“ nutzen und Bestätigungsanfragen von dort beantworten.
                        [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten.
                       *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten.
                    }
               *[no] { $computer ->
                        [here] Diesen Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) statt „{ $old }“ koppeln? Alfonso kann „{ $target }“ dann verwenden.
                        [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden.
                       *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden.
                    }
            }
       *[pair_only] { $computer ->
                [here] Diesen Computer mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden?
                [unnamed] Einen deiner Computer mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden?
               *[other] { $computer } mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] „{ $target }“ wird auch mit deinen anderen Computern gekoppelt.
                [1] „{ $target }“ wird auch mit deinem anderen Computer gekoppelt.
               *[other] „{ $target }“ wird auch mit deinen { $others } anderen Computern gekoppelt.
            } { $computer ->
                [here] Nur wenn beide { $digits } zeigen.
                [unnamed] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
               *[other] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
            }
       *[none] { $computer ->
                [here] { $access ->
                        [add_devices] Nur wenn beide { $digits } zeigen.
                        [add_computers] Nur wenn beide { $digits } zeigen.
                        [alfonso] { $answers ->
                                [missing] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
                                [yes] Nur wenn beide { $digits } zeigen.
                               *[no] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
                            }
                       *[pair_only] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
                    }
                [unnamed] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
               *[other] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
            }
    }
pair_computer_replacing_and_add_devices_and_computers = { $computer ->
        [here] Statt „{ $old }“ „{ $target }“ (Schlüssel { $key }) koppeln? Der darf hier Geräte koppeln: Computer teilen wie er, Telefone und Alfonso nutzen Zugangsdaten und bestätigen. Beide müssen { $digits } zeigen.
        [unnamed] Einen deiner Computer mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? „{ $target }“ darf dann andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst. Auch Telefone und Alfonso darf „{ $target }“ hinzufügen. Die Telefone und Alfonso können dann auf dem anfragenden Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben. Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
       *[other] { $computer } mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? „{ $target }“ darf dann andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst. Auch Telefone und Alfonso darf „{ $target }“ hinzufügen. Die Telefone und Alfonso können dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben. Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
    }
pair_computer_replacing_with_alfonso_and_add_computers = { $answers ->
        [yes] { $computer ->
                [here] Statt „{ $old }“ „{ $target }“ (Schlüssel { $key }) koppeln? Der darf hier Computer hinzufügen, die teilen wie er. Alfonso kann ihn nutzen und dort Anfragen beantworten.
                [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten. „{ $target }“ darf auf dem anfragenden Computer andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
               *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden und Bestätigungsanfragen von dort beantworten. „{ $target }“ darf auf { $computer } andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
            }
       *[no] { $computer ->
                [here] Mit „{ $target }“ (Schlüssel { $key }) statt „{ $old }“ koppeln? Alfonso kann „{ $target }“ verwenden. „{ $target }“ darf hier Computer hinzufügen, die so viel teilen wie er.
                [unnamed] Einen deiner Computer und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden. „{ $target }“ darf auf dem anfragenden Computer andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
               *[other] { $computer } und Alfonso mit „{ $target }“ (Schlüssel { $key }) koppeln und die Kopplung mit „{ $old }“ beenden? Alfonso kann „{ $target }“ dann verwenden. „{ $target }“ darf auf { $computer } andere Computer hinzufügen, die genauso viel teilen wie „{ $target }“ selbst.
            }
    } { $introduces ->
        [some] { $others ->
                [missing] „{ $target }“ wird auch mit deinen anderen Computern gekoppelt.
                [1] „{ $target }“ wird auch mit deinem anderen Computer gekoppelt.
               *[other] „{ $target }“ wird auch mit deinen { $others } anderen Computern gekoppelt.
            } { $computer ->
                [here] Nur wenn beide { $digits } zeigen.
                [unnamed] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
               *[other] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
            }
       *[none] { $computer ->
                [here] Nur wenn beide { $digits } zeigen.
                [unnamed] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
               *[other] Bestätige nur, wenn beide Computer den Code { $digits } anzeigen.
            }
    }
pair_device_with_computers = { $class ->
        [phone] { $targets ->
                [none] Dem Telefon „{ $device }“ (Schlüssel { $key }) den Standardzugriff geben? Das gilt für keinen Computer, weil im Moment keiner verfügbar ist.
               *[listed] { $computers ->
                        [missing] Dem Telefon „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf deine Computer geben? Für Anmeldungen und Schlüssel ist auf jedem Computer noch eine Bestätigung nötig.
                       *[other] Dem Telefon „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf diese Computer geben: { $computers }? Für Anmeldungen und Schlüssel ist auf jedem Computer noch eine Bestätigung nötig.
                    }
            }
       *[app] { $targets ->
                [none] Der Desktop-App „{ $device }“ (Schlüssel { $key }) den Standardzugriff geben? Das gilt für keinen Computer, weil im Moment keiner verfügbar ist.
               *[listed] { $computers ->
                        [missing] Der Desktop-App „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf deine Computer geben? Für Anmeldungen und Schlüssel ist auf jedem Computer vielleicht noch eine Bestätigung nötig.
                       *[other] Der Desktop-App „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf diese Computer geben: { $computers }? Für Anmeldungen und Schlüssel ist auf jedem Computer vielleicht noch eine Bestätigung nötig.
                    }
            }
    }
# Asked before pairing a phone or desktop app to one or more computers. Yes gives the named device standard access to them.
# $class: phone or desktop app. $key: its short fingerprint. $computers: every name in straight quotes; if two computers have the same name,
# each has its short key in brackets after it.
pair_device_with_listed_computers = { $class ->
        [phone] { $computers ->
                [one] Dem Telefon „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf den Computer { $computers } geben? Für Anmeldungen und Schlüssel ist dort noch eine Bestätigung nötig.
               *[other] Dem Telefon „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf diese Computer geben: { $computers }? Für Anmeldungen und Schlüssel ist auf jedem Computer noch eine Bestätigung nötig.
            }
       *[app] { $computers ->
                [one] Der Desktop-App „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf den Computer { $computers } geben? Für Anmeldungen und Schlüssel ist dort vielleicht noch eine Bestätigung nötig.
               *[other] Der Desktop-App „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf diese Computer geben: { $computers }? Für Anmeldungen und Schlüssel ist auf jedem Computer vielleicht noch eine Bestätigung nötig.
            }
    }

pair_introduced_computer = { $here ->
        [named] { $local_computer ->
                [missing] Diesen Computer mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $introducer }“ bürgt für „{ $target }“. „{ $target }“ teilt dann genauso viel wie ein Computer, den du von Hand koppelst.
               *[other] „{ $local_computer }“ mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $introducer }“ bürgt für „{ $target }“. „{ $target }“ teilt dann genauso viel wie ein Computer, den du von Hand koppelst.
            }
       *[this_computer] Diesen Computer mit „{ $target }“ (Schlüssel { $key }) koppeln? „{ $introducer }“ bürgt für „{ $target }“. „{ $target }“ teilt dann genauso viel wie ein Computer, den du von Hand koppelst.
    }
pair_introduced_computer_with_alfonso = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] „{ $target }“ (Schlüssel { $key }) mit diesem Computer koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ bürgt für ihn.
                        [unnamed] „{ $target }“ (Schlüssel { $key }) mit einem deiner Computer koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ bürgt für ihn.
                       *[other] „{ $target }“ (Schlüssel { $key }) mit { $computer } koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ bürgt für ihn.
                    }
               *[other] „{ $target }“ (Schlüssel { $key }) mit „{ $local_computer }“ koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ bürgt für ihn.
            }
       *[this_computer] { $computer ->
                [here] „{ $target }“ (Schlüssel { $key }) mit diesem Computer koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ bürgt für ihn.
                [unnamed] „{ $target }“ (Schlüssel { $key }) mit einem deiner Computer koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ bürgt für ihn.
               *[other] „{ $target }“ (Schlüssel { $key }) mit { $computer } koppeln? Der neue Computer teilt wie bei manueller Kopplung und darf seine Alfonso-App mitbringen. „{ $introducer }“ bürgt für ihn.
            }
    }
pair_qr_device = { $proof ->
        [verified] { $class ->
                [app] „{ $device }“ (Schlüssel { $key }) als App koppeln?
                [sim] „{ $device }“ (Schlüssel { $key }) als simuliertes Telefon koppeln?
               *[phone] „{ $device }“ (Schlüssel { $key }) als Telefon koppeln?
            } Die veröffentlichte Version der App ist überprüft.
        [waiting] { $class ->
                [app] „{ $device }“ (Schlüssel { $key }) als App koppeln?
                [sim] „{ $device }“ (Schlüssel { $key }) als simuliertes Telefon koppeln?
               *[phone] „{ $device }“ (Schlüssel { $key }) als Telefon koppeln?
            } Das Gerät kann nichts genehmigen, bis Googles Schlüsselliste geladen ist.
        [unlocked] { $class ->
                [app] „{ $device }“ (Schlüssel { $key }) als App koppeln?
                [sim] „{ $device }“ (Schlüssel { $key }) als simuliertes Telefon koppeln?
               *[phone] „{ $device }“ (Schlüssel { $key }) als Telefon koppeln?
            } Der Bootloader ist entsperrt, deshalb kann das Gerät nichts genehmigen.
        [no_hardware] { $class ->
                [app] „{ $device }“ (Schlüssel { $key }) als App koppeln?
                [sim] „{ $device }“ (Schlüssel { $key }) als simuliertes Telefon koppeln?
               *[phone] „{ $device }“ (Schlüssel { $key }) als Telefon koppeln?
            } Es gibt keine sichere Hardware, deshalb kann das Gerät nichts genehmigen.
        [other_app] { $class ->
                [app] „{ $device }“ (Schlüssel { $key }) als App koppeln?
                [sim] „{ $device }“ (Schlüssel { $key }) als simuliertes Telefon koppeln?
               *[phone] „{ $device }“ (Schlüssel { $key }) als Telefon koppeln?
            } Das ist nicht unsere App, deshalb kann das Gerät nichts genehmigen.
        [withdrawn] { $class ->
                [app] „{ $device }“ (Schlüssel { $key }) als App koppeln?
                [sim] „{ $device }“ (Schlüssel { $key }) als simuliertes Telefon koppeln?
               *[phone] „{ $device }“ (Schlüssel { $key }) als Telefon koppeln?
            } Der Schlüssel des Geräts wurde widerrufen, deshalb kann das Gerät nichts genehmigen.
        [not_proven] { $class ->
                [app] „{ $device }“ (Schlüssel { $key }) als App koppeln?
                [sim] „{ $device }“ (Schlüssel { $key }) als simuliertes Telefon koppeln?
               *[phone] „{ $device }“ (Schlüssel { $key }) als Telefon koppeln?
            } Es ist nicht nachgewiesen, dass die App echt ist, deshalb kann das Gerät nichts genehmigen.
       *[none] { $class ->
                [app] „{ $device }“ (Schlüssel { $key }) als App koppeln?
                [sim] „{ $device }“ (Schlüssel { $key }) als simuliertes Telefon koppeln?
               *[phone] „{ $device }“ (Schlüssel { $key }) als Telefon koppeln?
            }
    } { $access ->
        [group] { $group ->
                [missing] { $approves ->
                        [yes] { $computer ->
                                [here] Das Gerät bekommt den Zugriff einer Gruppe. Es kann dann hier Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                                [unnamed] Das Gerät bekommt den Zugriff einer Gruppe. Es kann dann auf einem deiner Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                               *[other] Das Gerät bekommt den Zugriff einer Gruppe. Es kann dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                            }
                       *[no] Das Gerät bekommt den Zugriff einer Gruppe.
                    }
               *[other] { $approves ->
                        [yes] { $computer ->
                                [here] Das Gerät bekommt den Zugriff der Gruppe „{ $group }“. Es kann dann hier Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                                [unnamed] Das Gerät bekommt den Zugriff der Gruppe „{ $group }“. Es kann dann auf einem deiner Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                               *[other] Das Gerät bekommt den Zugriff der Gruppe „{ $group }“. Es kann dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                            }
                       *[no] Das Gerät bekommt den Zugriff der Gruppe „{ $group }“.
                    }
            }
        [none] { $approves ->
                [yes] { $computer ->
                        [here] Für das Gerät werden keine Aktionen freigegeben. Es kann dann hier Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                        [unnamed] Für das Gerät werden keine Aktionen freigegeben. Es kann dann auf einem deiner Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                       *[other] Für das Gerät werden keine Aktionen freigegeben. Es kann dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                    }
               *[no] Für das Gerät werden keine Aktionen freigegeben.
            }
       *[declared] { $approves ->
                [yes] { $computer ->
                        [here] Das Gerät bekommt den Standardzugriff. Es kann dann hier Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                        [unnamed] Das Gerät bekommt den Standardzugriff. Es kann dann auf einem deiner Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                       *[other] Das Gerät bekommt den Standardzugriff. Es kann dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                    }
               *[no] Das Gerät bekommt den Standardzugriff.
            }
    }
record_phone_release_build = { $verification ->
        [waiting] { $computer ->
                [here] Soll „{ $phone }“ (Schlüssel { $key }) als Telefon mit einer veröffentlichten Version von Alfonso gelten? Das Telefon kann erst dann hier Anmeldungen und Schlüssel verwenden und Bestätigungen geben, wenn Googles Liste der widerrufenen Schlüssel geladen ist.
                [unnamed] Soll „{ $phone }“ (Schlüssel { $key }) als Telefon mit einer veröffentlichten Version von Alfonso gelten? Das Telefon kann erst dann auf einem deiner Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben, wenn Googles Liste der widerrufenen Schlüssel geladen ist.
               *[other] Soll „{ $phone }“ (Schlüssel { $key }) als Telefon mit einer veröffentlichten Version von Alfonso gelten? Das Telefon kann erst dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben, wenn Googles Liste der widerrufenen Schlüssel geladen ist.
            }
       *[verified] { $computer ->
                [here] Soll „{ $phone }“ (Schlüssel { $key }) als Telefon mit einer überprüften veröffentlichten Version von Alfonso gelten? Das Telefon kann dann hier Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
                [unnamed] Soll „{ $phone }“ (Schlüssel { $key }) als Telefon mit einer überprüften veröffentlichten Version von Alfonso gelten? Das Telefon kann dann auf einem deiner Computer Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
               *[other] Soll „{ $phone }“ (Schlüssel { $key }) als Telefon mit einer überprüften veröffentlichten Version von Alfonso gelten? Das Telefon kann dann auf { $computer } Anmeldungen und Schlüssel verwenden und Bestätigungen geben.
            }
    }
remove_account_device = „{ $device }“ ({ $platform }) aus deinem Konto entfernen?
restore_device_access = { $shows_count ->
        [yes] { $count ->
                [missing] { $computer ->
                        [here] „{ $device }“ alles zurückgeben, was hier ausgeschaltet wurde?
                        [unnamed] „{ $device }“ alles zurückgeben, was auf einem deiner Computer ausgeschaltet wurde?
                       *[other] „{ $device }“ alles zurückgeben, was auf { $computer } ausgeschaltet wurde?
                    }
                [one] { $computer ->
                        [here] „{ $device }“ alles zurückgeben, was hier ausgeschaltet wurde ({ $count } Aktion)?
                        [unnamed] „{ $device }“ alles zurückgeben, was auf einem deiner Computer ausgeschaltet wurde ({ $count } Aktion)?
                       *[other] „{ $device }“ alles zurückgeben, was auf { $computer } ausgeschaltet wurde ({ $count } Aktion)?
                    }
               *[other] { $computer ->
                        [here] „{ $device }“ alles zurückgeben, was hier ausgeschaltet wurde ({ $count } Aktionen)?
                        [unnamed] „{ $device }“ alles zurückgeben, was auf einem deiner Computer ausgeschaltet wurde ({ $count } Aktionen)?
                       *[other] „{ $device }“ alles zurückgeben, was auf { $computer } ausgeschaltet wurde ({ $count } Aktionen)?
                    }
            }
       *[no] { $computer ->
                [here] „{ $device }“ alles zurückgeben, was hier ausgeschaltet wurde?
                [unnamed] „{ $device }“ alles zurückgeben, was auf einem deiner Computer ausgeschaltet wurde?
               *[other] „{ $device }“ alles zurückgeben, was auf { $computer } ausgeschaltet wurde?
            }
    }
review_pair_device_with_computers = { $class ->
        [phone] Dem Telefon „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf { $count } Computer geben? Für Anmeldungen und Schlüssel ist auf jedem Computer noch eine Bestätigung nötig.
       *[app] Der Desktop-App „{ $device }“ (Schlüssel { $key }) den Standardzugriff auf { $count } Computer geben? Für Anmeldungen und Schlüssel ist auf jedem Computer vielleicht noch eine Bestätigung nötig.
    }
set_device_class = { $class ->
        [phone] „{ $device }“ als Telefon festlegen?
        [sim] „{ $device }“ als simuliertes Telefon festlegen?
        [app] „{ $device }“ als App festlegen?
       *[computer] „{ $device }“ als Computer festlegen?
    }
set_local_approval_key = { $change ->
        [replace] { $computer ->
                [here] Den Genehmigungsschlüssel ersetzen, mit dem Alfonso Anfragen von diesem Computer genehmigt?
                [unnamed] Den Genehmigungsschlüssel ersetzen, mit dem Alfonso Anfragen von einem deiner Computer genehmigt?
               *[other] Den Genehmigungsschlüssel ersetzen, mit dem Alfonso Anfragen von { $computer } genehmigt?
            }
       *[register] { $computer ->
                [here] Darf Alfonso mit einem neuen Genehmigungsschlüssel Anfragen von diesem Computer genehmigen?
                [unnamed] Darf Alfonso mit einem neuen Genehmigungsschlüssel Anfragen von einem deiner Computer genehmigen?
               *[other] Darf Alfonso mit einem neuen Genehmigungsschlüssel Anfragen von { $computer } genehmigen?
            }
    }
set_local_approval_key_on_computers = { $computer ->
        [here] Darf Alfonso einen neuen Genehmigungsschlüssel nutzen? Was du damit erlaubst, kann auch auf deinen anderen Computern gelten. Du kannst das auf jedem von ihnen ausschalten.
        [unnamed] Darf Alfonso auf einem deiner Computer einen neuen Genehmigungsschlüssel nutzen? Was du damit erlaubst, kann auch auf deinen anderen Computern gelten. Du kannst das auf jedem von ihnen ausschalten.
       *[other] Darf Alfonso auf { $computer } einen neuen Genehmigungsschlüssel nutzen? Was du damit erlaubst, kann auch auf deinen anderen Computern gelten. Du kannst das auf jedem von ihnen ausschalten.
    }
show_add_computer_code = { $computer ->
        [here] Soll der Code angezeigt werden, mit dem man diesen Computer zu einem Konto hinzufügen kann?
        [unnamed] Soll der Code angezeigt werden, mit dem man den anfragenden Computer zu einem Konto hinzufügen kann?
       *[other] Soll der Code angezeigt werden, mit dem man { $computer } zu einem Konto hinzufügen kann?
    }
start_as_new_computer = { $computer ->
        [here] Diesem Computer in „{ -connected-devices }“ eine neue Identität geben? Alle seine Kopplungen enden damit.
        [unnamed] Einem deiner Computer in „{ -connected-devices }“ eine neue Identität geben? Alle seine Kopplungen enden damit.
       *[other] { $computer } in „{ -connected-devices }“ eine neue Identität geben? Alle Kopplungen dieses Computers enden damit.
    }
use_shared_permissions_before_sync = { $computer ->
        [here] Die Berechtigungen für alle deine Computer hier wieder nutzen? Berechtigungen, die du inzwischen auf einem anderen Computer widerrufen hast, würden hier wieder gelten, bis der andere Computer eingeschaltet ist.
        [unnamed] Die Berechtigungen für alle deine Computer auf einem deiner Computer wieder nutzen? Berechtigungen, die du inzwischen auf einem anderen Computer widerrufen hast, würden auf dem anfragenden Computer wieder gelten, bis der Computer, auf dem du sie widerrufen hast, eingeschaltet ist.
       *[other] Die Berechtigungen für alle deine Computer auf { $computer } wieder nutzen? Berechtigungen, die du inzwischen auf einem anderen Computer widerrufen hast, würden auf { $computer } wieder gelten, bis der Computer, auf dem du sie widerrufen hast, eingeschaltet ist.
    }
