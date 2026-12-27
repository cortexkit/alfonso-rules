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
    .help = Stell die früheren Daten des Tresors wieder her.
identity_of_another_computer = { $computer ->
        [here] Im Tresor auf diesem Computer liegt die Identität eines anderen Computers, deshalb kann sich kein Gerät verbinden.
        [unnamed] Im Tresor auf dem Computer liegt die Identität eines anderen Computers, deshalb kann sich kein Gerät verbinden.
       *[other] Im Tresor auf { $computer } liegt die Identität eines anderen Computers, deshalb kann sich kein Gerät verbinden.
    }
    .help = { $computer ->
        [here] Stell die eigenen Tresordaten dieses Computers wieder her.
        [unnamed] Stell die eigenen Tresordaten des Computers wieder her.
       *[other] Stell die eigenen Tresordaten von { $computer } wieder her.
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
        [one] Eines von { $total } gekoppelten Geräten kann sich nicht verbinden.
       *[other] { $count } von { $total } gekoppelten Geräten können sich nicht verbinden.
    }
    .help = Sieh dir die Geräte an. Dort steht jeweils, warum.
still_starting = { $target ->
        [unnamed] CortexKit startet auf dem Computer noch.
       *[other] CortexKit startet auf { $target } noch.
    }
store_damaged = { $computer ->
        [here] Die Daten über deine gekoppelten Geräte auf diesem Computer sind beschädigt oder nicht lesbar. Auch die Berechtigungen der einzelnen Geräte lassen sich nicht mehr lesen.
        [unnamed] Die Daten über deine gekoppelten Geräte auf dem Computer sind beschädigt oder nicht lesbar. Auch die Berechtigungen der einzelnen Geräte lassen sich nicht mehr lesen.
       *[other] Die Daten über deine gekoppelten Geräte auf { $computer } sind beschädigt oder nicht lesbar. Auch die Berechtigungen der einzelnen Geräte lassen sich nicht mehr lesen.
    }
    .help = Eine Sicherung kann sie nicht zurückbringen. Fang mit einer leeren Datenbank an und kopple deine Geräte dann neu. Wie das geht, steht Schritt für Schritt auf der Seite.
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
wrong_kind_of_device = Das Gerät gehört nicht zur ausgewählten Geräteart.
    .help = Wähle die richtige Art und fang neu an.

### Phrases: the texts of the card that a computer files after its return into the account

ask_until_then = Fonsos auf { $target } fragen dich bis dahin jedes Mal
back_in_account = { $target }, seit dem { DAY($since) } wieder in deinem Konto
could_not_reach = Nicht erreichbar
go_on_asking = Fonsos auf { $target } fragen dich weiter jedes Mal, bis ein anderer deiner Computer eingeschaltet ist.
removed_allowed_again = Berechtigungen, die du inzwischen auf einem anderen Computer widerrufen hast, würden auf { $target } wieder gelten, bis der andere Computer eingeschaltet ist
stop_asking = Fonsos auf { $target } fragen nicht mehr um Erlaubnis für das, was du auf allen Computern erlaubt hast
this_computer = Dieser Computer
unreached_computers = { $computers }
use_permissions_again = Die Berechtigungen für alle deine Computer wieder nutzen?
use_permissions_here = Dürfen Fonsos auf { $target } die Berechtigungen nutzen, die du auf allen Computern erteilt hast?
use_them_now = Jetzt nutzen
wait_for_others = Auf die anderen warten
what_can_happen = Was passieren kann
