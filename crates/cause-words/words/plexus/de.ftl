certificate_expired = { $services ->
        [missing] Das Zertifikat dieses Dienstes ist abgelaufen oder noch nicht gültig.
        [one] { $services } ist nicht erreichbar, weil ein Zertifikat abgelaufen oder noch nicht gültig ist.
       *[other] { $services } sind nicht erreichbar, weil ein Zertifikat abgelaufen oder noch nicht gültig ist.
    }
    .help = { $computer ->
        [here] Prüfe, ob Datum und Uhrzeit dieses Computers stimmen.
        [unnamed] Prüfe, ob Datum und Uhrzeit des Computers stimmen.
       *[other] Prüfe, ob Datum und Uhrzeit von { $computer } stimmen.
    }
certificate_untrusted = { $services ->
        [missing] Zu diesem Dienst gibt es keine Verbindung, weil der Computer seinem Zertifikat nicht vertraut.
        [one] { $services } ist nicht erreichbar, weil der Computer einem Zertifikat nicht vertraut.
       *[other] { $services } sind nicht erreichbar, weil der Computer einem Zertifikat nicht vertraut.
    }
    .help = { $computer ->
        [here] Falls dein Netzwerk oder ein Virenschutzprogramm Verbindungen überprüft, muss dieser Computer auch dem Zertifikat des Netzwerks oder des Virenschutzprogramms vertrauen.
        [unnamed] Falls dein Netzwerk oder ein Virenschutzprogramm Verbindungen überprüft, muss der Computer auch dem Zertifikat des Netzwerks oder des Virenschutzprogramms vertrauen.
       *[other] Falls dein Netzwerk oder ein Virenschutzprogramm Verbindungen überprüft, muss { $computer } auch dem Zertifikat des Netzwerks oder des Virenschutzprogramms vertrauen.
    }
certificate_wrong_host = { $services ->
        [missing] Statt dieses Dienstes hat ein anderer Server geantwortet.
        [one] { $services } ist nicht erreichbar, weil ein anderer Server geantwortet hat.
       *[other] { $services } sind nicht erreichbar, weil ein anderer Server geantwortet hat.
    }
    .help = Prüfe die Adresse oder frag die Person, die dein Netzwerk verwaltet.
proxy_refused = { $services ->
        [missing] Der Proxy deines Netzwerks lässt diese Verbindung nicht durch.
       *[other] Der Proxy deines Netzwerks lässt keine Verbindungen zu { $services } durch.
    }
    .help = Bitte die Person, die dein Netzwerk verwaltet, das zu erlauben.
proxy_sign_in = { $services ->
        [missing] Der Proxy deines Netzwerks verlangt eine Anmeldung, deshalb gibt es keine Verbindung.
        [one] Der Proxy deines Netzwerks verlangt eine Anmeldung, deshalb ist { $services } nicht erreichbar.
       *[other] Der Proxy deines Netzwerks verlangt eine Anmeldung, deshalb sind { $services } nicht erreichbar.
    }
    .help = Bitte die Person, die dein Netzwerk verwaltet, { -cortexkit } ohne Anmeldung durchzulassen.
proxy_unreachable = { $services ->
        [missing] Der Proxy deines Netzwerks antwortet nicht, deshalb gibt es keine Verbindung.
        [one] Der Proxy deines Netzwerks antwortet nicht, deshalb ist { $services } nicht erreichbar.
       *[other] Der Proxy deines Netzwerks antwortet nicht, deshalb sind { $services } nicht erreichbar.
    }
    .help = { $computer ->
        [here] Prüfe seine Adresse in den Netzwerkeinstellungen dieses Computers oder frag die Person, die dein Netzwerk verwaltet.
        [unnamed] Prüfe seine Adresse in den Netzwerkeinstellungen des Computers oder frag die Person, die dein Netzwerk verwaltet.
       *[other] Prüfe seine Adresse in den Netzwerkeinstellungen von { $computer } oder frag die Person, die dein Netzwerk verwaltet.
    }
sign_in_elsewhere = { $services ->
        [missing] Diese Anmeldung liegt auf einem anderen deiner Computer, der gerade nicht erreichbar ist.
        [one] Die Anmeldung für { $services } liegt auf einem anderen deiner Computer, der gerade nicht erreichbar ist.
       *[other] Die Anmeldungen für { $services } liegen auf einem anderen deiner Computer, der gerade nicht erreichbar ist.
    }
    .help = Sobald der andere Computer an ist, funktioniert es wieder.

asks_each_time = { $tool ->
        [missing] Dieses Werkzeug kann etwas zerstören, deshalb wirst du jedes Mal gefragt.
       *[other] { $tool } kann etwas zerstören, deshalb wirst du jedes Mal gefragt.
    }
busy = „{ -service-connections }“ hat im Moment zu viel zu tun.
    .help = Versuch es gleich noch einmal.
catching_up = { $computer ->
        [here] Dieser Computer bekommt gerade noch die Berechtigungen deiner anderen Computer.
        [unnamed] Der Computer bekommt gerade noch die Berechtigungen deiner anderen Computer.
       *[other] { $computer } bekommt gerade noch die Berechtigungen deiner anderen Computer.
    }
    .help = Versuch es in ein paar Minuten noch einmal.
changed_meanwhile = Das hat sich inzwischen geändert, deshalb wurde nichts ausgeführt.
    .help = Sieh es dir noch einmal an und entscheide neu.
check_not_completed = Es wurde nichts geändert, weil nicht bestätigt wurde, dass du es bist.
connection_gone = Diese Verbindung gibt es nicht mehr.
destination_unusable = { $kind ->
        [email] Das ist keine E-Mail-Adresse oder Domain, die hier verwendet werden kann.
        [web_host] Das ist keine Website-Adresse, die hier verwendet werden kann.
       *[other] Das kann hier nicht verwendet werden.
    }
device_unknown = { $computer ->
        [here] Dieser Computer kennt dein Gerät noch nicht.
        [unnamed] Der Computer kennt dein Gerät noch nicht.
       *[other] { $computer } kennt dein Gerät noch nicht.
    }
    .help = Versuch es in ein paar Minuten noch einmal. Beide müssen online sein.
email_allowed_on_card = Das Senden von E-Mails lässt sich hier nicht erlauben.
    .help = Erlaube es auf der Genehmigungskarte einer E-Mail oder verbiete es hier.
fonso_gone = { $fonso ->
        [missing] Diesen Fonso gibt es nicht mehr.
        [unnamed] Diesen Fonso gibt es nicht mehr.
       *[other] { $fonso } gibt es nicht mehr.
    }
fonsos_unavailable = „{ -fonsos-and-projects }“ antwortet nicht, deshalb können deine Fonsos nicht angezeigt werden.
    .help = Versuch es gleich noch einmal.
forbidden_everywhere = { $target ->
        [missing] Du hast das auf allen deinen Computern verboten.
       *[other] Du hast { $target } auf allen deinen Computern verboten.
    }
    .help = Heb das Verbot zuerst auf.
forbidden_here = { $target ->
        [missing] Du hast das verboten.
       *[other] Du hast { $target } verboten.
    }
    .help = Heb das Verbot zuerst auf.
keys_not_allowed = „{ -service-connections }“ darf deine Schlüssel im Tresor nicht sehen.
    .help = Sieh dir die Berechtigungen von „{ -service-connections }“ an.
key_gone = Den Schlüssel, den du gewählt hast, gibt es nicht mehr.
    .help = Wähle einen anderen oder speichere ihn noch einmal.
keys_unavailable = „{ -credential-vault }“ antwortet nicht, deshalb können deine Schlüssel nicht gelesen werden.
    .help = Versuch es gleich noch einmal.
local_program_changed = Die Einstellungen dieses Programms haben sich geändert, seit du sie dir angesehen hast.
    .help = Sieh sie dir noch einmal an, bevor du das Programm erlaubst.
limited_to_assigned_mail = Dieser Fonso darf nur die E-Mails lesen, die du ihm zugewiesen hast.
local_program_gone = Dieses Programm steht nicht mehr in den Einstellungen.
local_programs_failed = { $computer ->
        [here] Wegen eines Fehlers in { -cortexkit } lassen sich die Programme nicht anzeigen, die auf diesem Computer Werkzeuge anbieten.
        [unnamed] Wegen eines Fehlers in { -cortexkit } lassen sich die Programme nicht anzeigen, die auf dem Computer Werkzeuge anbieten.
       *[other] Wegen eines Fehlers in { -cortexkit } lassen sich die Programme nicht anzeigen, die auf { $computer } Werkzeuge anbieten.
    }
    .help = Sieh nach, ob es eine neuere Version gibt.
local_programs_unavailable = { $computer ->
        [here] { -cortexkit } erreicht den Teil nicht, der auf diesem Computer die Programme mit Werkzeugen startet.
        [unnamed] { -cortexkit } erreicht den Teil nicht, der auf dem Computer die Programme mit Werkzeugen startet.
       *[other] { -cortexkit } erreicht den Teil nicht, der auf { $computer } die Programme mit Werkzeugen startet.
    }
    .help = Versuch es gleich noch einmal.
only_on_this_computer = { $computer ->
        [here] Das geht nur direkt auf diesem Computer in der Alfonso-App.
        [unnamed] Das geht nur direkt auf dem Computer in der Alfonso-App.
       *[other] Das geht nur direkt auf { $computer } in der Alfonso-App.
    }
permission_outdated = Was du bestätigt hast, ist nicht mehr aktuell, deshalb wurde nichts erlaubt.
    .help = Öffne es neu und bestätige es noch einmal.
plugin_gone = { $plugin ->
        [missing] Dieses Plugin ist nicht mehr installiert.
       *[other] { $plugin } ist nicht mehr installiert.
    }
public_mail_domain = Bei { $domain } kann jeder eine Adresse haben, deshalb lässt sich die Domain nicht als Ganzes erlauben.
    .help = Erlaube stattdessen einzelne Adressen.
server_already_added = Diesen Server hast du schon hinzugefügt.
server_name_taken = Ein anderer Server, den du hinzugefügt hast, heißt schon so.
    .help = Wähle einen anderen Namen.
shared_permissions_wait = Berechtigungen, die du für mehrere Computer erteilt hast, gelten auf diesem Computer zurzeit nicht, weil „{ -connected-devices }“ seit dem letzten Start nicht geantwortet hat.
shared_permissions_full = Für eine weitere Berechtigung, die auf allen deinen Computern gilt, ist kein Platz mehr.
    .help = Widerrufe einige, die du nicht mehr brauchst.
too_many_rules = Für diesen Dienst gibt es mehr Regeln, als angezeigt werden können.
    .help = Entferne einige, die du nicht mehr brauchst.
tool_changed = Der Dienst hat { $tool } inzwischen geändert.
    .help = Sieh dir das Werkzeug noch einmal an, bevor du seine Nutzung erlaubst.
tool_gone = Der Dienst bietet { $tool } nicht mehr an.
tool_off = { $tool ->
        [missing] Dieses Werkzeug ist ausgeschaltet, deshalb gibt es nichts zu erlauben.
       *[other] { $tool } ist ausgeschaltet, deshalb gibt es nichts zu erlauben.
    }
    .help = Schalte das Werkzeug zuerst ein.
tool_returns_secrets = { $tool } gibt Passwörter oder Schlüssel heraus und kann deshalb nicht erlaubt werden.

plugin_conflicts = { $other ->
        [missing] { $name ->
                [missing] Ein Name, den dieses Plugin verwendet, ist schon vergeben.
               *[other] Dieses Plugin verwendet den Namen { $name }, und der ist schon vergeben.
            }
       *[other] { $name ->
                [missing] { $other } verwendet schon denselben Namen für ein Werkzeug.
               *[other] { $other } verwendet schon den Namen { $name }.
            }
    }
    .help = { $other ->
        [missing] Nur der Herausgeber des Plugins kann den Namen ändern.
       *[other] Entferne zuerst { $other }.
    }
plugin_damaged = Die Dateien dieses Plugins sind nicht die, die der Herausgeber signiert hat. Deshalb wird es nicht installiert.
    .help = Versuch es später noch einmal.
plugin_invalid = Dieses Plugin hat einen Fehler, den nur der Herausgeber beheben kann.
plugin_review_slow = Das Prüfen dieses Plugins hat zu lange gedauert.
    .help = Versuch es noch einmal.
plugin_unreadable = Die Dateien dieses Plugins konnten nicht gelesen werden.
    .help = Versuch es gleich noch einmal.
sign_in_only_cortexkit = Vorerst können nur Plugins von { -cortexkit } diese Art von Anmeldung verwenden.
too_many_fonsos = Du hast mehr Fonsos, als in eine einzige Frage passen.
    .help = Schick Fonsos in den Ruhestand, die du nicht mehr brauchst.
too_many_plugins = Das sind zu viele Plugins auf einmal.
    .help = Wähle weniger aus.

answer_not_passed_on = { $computer ->
        [here] Deine anderen Computer sehen nicht, welche Berechtigungen auf diesem Computer gelten, weil „{ -connected-devices }“ das seit mehr als einer Stunde nicht weitergegeben hat.
        [unnamed] Deine anderen Computer sehen nicht, welche Berechtigungen auf dem Computer gelten, weil „{ -connected-devices }“ das seit mehr als einer Stunde nicht weitergegeben hat.
       *[other] Deine anderen Computer sehen nicht, welche Berechtigungen auf { $computer } gelten, weil „{ -connected-devices }“ das seit mehr als einer Stunde nicht weitergegeben hat.
    }
    .help = Prüfe, ob „{ -connected-devices }“ läuft.
bot_app_inactive = Der GitHub-Bot { $bot } kann noch nicht verwendet werden, weil seine Anmeldung nicht aktiv ist.
    .help = Falls seine App bei GitHub gelöscht wurde, gib dem Fonso einen neuen Bot.
bot_has_several_apps = { $fonso ->
        [unnamed] Der GitHub-Bot { $bot } kann noch nicht verwendet werden: Sein Fonso hat mehrere neue Bots, aber ein Fonso kann nur einen haben.
       *[other] Der GitHub-Bot { $bot } kann noch nicht verwendet werden: { $fonso } hat mehrere neue Bots, aber ein Fonso kann nur einen haben.
    }
    .help = Lösche die, die du nicht willst.
bot_has_several_owners = { $fonso ->
        [unnamed] Der GitHub-Bot eines Fonsos hat Berechtigungen für Repositorys mehrerer Inhaber ({ $owners }), deshalb ändert sich bei ihm nichts.
       *[other] Der GitHub-Bot von { $fonso } hat Berechtigungen für Repositorys mehrerer Inhaber ({ $owners }), deshalb ändert sich bei ihm nichts.
    }
    .help = Widerrufe die, die nicht mehr stimmen. Bis dahin behält der Bot die Berechtigungen, die er hat.
bot_home_unknown = { $computer ->
        [here] Mindestens ein GitHub-Bot kann von diesem Computer aus nichts schreiben, weil { -cortexkit } nicht weiß, auf welchem Computer sein Fonso ist. Das dauert schon { $for }.
        [unnamed] Mindestens ein GitHub-Bot kann von dem Computer aus nichts schreiben, weil { -cortexkit } nicht weiß, auf welchem Computer sein Fonso ist. Das dauert schon { $for }.
       *[other] Mindestens ein GitHub-Bot kann von { $computer } aus nichts schreiben, weil { -cortexkit } nicht weiß, auf welchem Computer sein Fonso ist. Das dauert schon { $for }.
    }
    .help = Das endet meist von selbst. Falls nicht, starte { -cortexkit } neu.
bot_identity_taken = { $computer ->
        [here] Der GitHub-Bot { $bot } kann nicht verwendet werden, weil es auf diesem Computer schon einen Bot mit derselben Identität gibt.
        [unnamed] Der GitHub-Bot { $bot } kann nicht verwendet werden, weil es auf dem Computer schon einen Bot mit derselben Identität gibt.
       *[other] Der GitHub-Bot { $bot } kann nicht verwendet werden, weil es auf { $computer } schon einen Bot mit derselben Identität gibt.
    }
    .help = Lösche den, den du nicht willst.
bot_is_second = { $fonso ->
        [unnamed] Der GitHub-Bot { $bot } kann nicht verwendet werden: Sein Fonso hat schon { $other }, und ein Fonso kann nur einen haben.
       *[other] Der GitHub-Bot { $bot } kann nicht verwendet werden: { $fonso } hat schon { $other }, und ein Fonso kann nur einen haben.
    }
    .help = Lösche den, den du nicht willst.
bot_permissions_waiting = { $computer ->
        [here] Neue Berechtigungen für GitHub-Bots gelten auf diesem Computer noch nicht.
        [unnamed] Neue Berechtigungen für GitHub-Bots gelten auf dem Computer noch nicht.
       *[other] Neue Berechtigungen für GitHub-Bots gelten auf { $computer } noch nicht.
    }
    .help = Falls das so bleibt, lass { -cortexkit } sich selbst prüfen. Was du vorher erlaubt hast, gilt weiterhin.
bus_unreachable = „{ -service-connections }“ kann „{ -message-bus }“ nicht erreichen. Das dauert schon { $for }. Deine Fonsos bekommen ihre Hinweise später.
    .help = Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
denial_not_passed_on = Etwas, das du verboten hast, ist auf deinen anderen Computern vielleicht noch nicht verboten, weil „{ -connected-devices }“ es nicht weitergegeben hat.
    .help = Prüfe, ob „{ -connected-devices }“ läuft. Solange das nicht weitergegeben ist, verbiete es direkt auf den anderen Computern.
fault_recovered = „{ -service-connections }“ hatte einen Fehler und hat ihn selbst behoben.
github_app_sign_in = Von GitHub kommen keine Hinweise, weil die GitHub-App von { -cortexkit } nicht mehr verbunden ist.
    .help = Verbinde GitHub noch einmal.
github_key_sign_in = { $repositories ->
        [missing] GitHub akzeptiert den gespeicherten Schlüssel nicht mehr, deshalb können Fonsos das Protokoll eines fehlgeschlagenen Builds nicht lesen.
       *[other] GitHub akzeptiert den gespeicherten Schlüssel nicht mehr, deshalb kommen von { $repositories } keine Hinweise mehr.
    }
    .help = Speichere einen neuen Schlüssel.
hub_unreachable = { $computer ->
        [here] Hinweise von GitHub erreichen diesen Computer nicht. Das dauert schon { $for }. Sie kommen später an.
        [unnamed] Hinweise von GitHub erreichen den Computer nicht. Das dauert schon { $for }. Sie kommen später an.
       *[other] Hinweise von GitHub erreichen { $computer } nicht. Das dauert schon { $for }. Sie kommen später an.
    }
    .help = Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
newer_version_for_denial = { $computer ->
        [here] Etwas, das du auf einem anderen Computer verboten hast, lässt sich auf diesem nicht lesen und ist deshalb hier nicht verboten.
        [unnamed] Etwas, das du verboten hast, lässt sich auf dem betroffenen Computer nicht lesen und ist deshalb dort nicht verboten.
       *[other] Etwas, das du auf einem anderen Computer verboten hast, lässt sich auf { $computer } nicht lesen und ist deshalb dort nicht verboten.
    }
    .help = Aktualisiere „{ -service-connections }“.
newer_version_for_device = { $computer ->
        [here] Eines deiner Geräte oder einer deiner Computer lässt sich auf diesem Computer nicht überprüfen.
        [unnamed] Eines deiner Geräte oder einer deiner Computer lässt sich auf dem Computer nicht überprüfen.
       *[other] Eines deiner Geräte oder einer deiner Computer lässt sich auf { $computer } nicht überprüfen.
    }
    .help = { $computer ->
        [here] Aktualisiere „{ -service-connections }“. Neue Berechtigungen, die du mit dem betroffenen Gerät bestätigst, gelten bis dahin hier nicht. Frühere gelten weiterhin.
        [unnamed] Aktualisiere „{ -service-connections }“. Neue Berechtigungen, die du mit dem betroffenen Gerät bestätigst, gelten bis dahin dort nicht. Frühere gelten weiterhin.
       *[other] Aktualisiere „{ -service-connections }“. Neue Berechtigungen, die du mit dem betroffenen Gerät bestätigst, gelten bis dahin dort nicht. Frühere gelten weiterhin.
    }
not_watching = Keiner deiner Computer beobachtet GitHub, deshalb kommen von dort keine Hinweise.
    .help = Falls das länger als eine Minute so bleibt, wähle den Computer, der GitHub beobachten soll, und führe den Befehl auf genau diesem Computer aus.
notices_failing = Im Moment können keine Hinweise an deine Fonsos weitergegeben werden. Es wird automatisch noch einmal versucht.
notices_skipped = { $count ->
        [one] Ein Hinweis konnte nicht weitergegeben werden und wurde ausgelassen.
       *[other] { $count } Hinweise konnten nicht weitergegeben werden und wurden ausgelassen.
    }
notices_stopped = Es werden keine Hinweise mehr an deine Fonsos weitergegeben.
    .help = Starte „{ -service-connections }“ neu.
reading_fails = { $subject ->
        [builds] Die Builds von { $repositories } lassen sich bei GitHub nicht lesen, deshalb gibt es dazu keine Hinweise.
        [issues] Die Issues von { $repositories } lassen sich bei GitHub nicht lesen, deshalb gibt es dazu keine Hinweise.
        [pull_requests] Die Pull Requests von { $repositories } lassen sich bei GitHub nicht lesen, deshalb gibt es dazu keine Hinweise.
        [releases] Die Releases von { $repositories } lassen sich bei GitHub nicht lesen, deshalb gibt es dazu keine Hinweise.
       *[other] Etwas von { $repositories } lässt sich bei GitHub nicht lesen, deshalb gibt es dazu keine Hinweise.
    }
    .help = Es wird jede Stunde noch einmal versucht. Falls das so bleibt, fehlt dem gespeicherten Schlüssel vielleicht eine Berechtigung bei GitHub.
relay_not_for_account = Dein Konto bekommt über { -cortexkit } keine Hinweise von GitHub.
    .help = Verbinde GitHub noch einmal.
relay_replaced = Ein anderer deiner Computer hat die Hinweise von GitHub übernommen.
relay_sign_in = { -cortexkit } akzeptiert die Anmeldung für Hinweise von GitHub nicht mehr.
    .help = Verbinde GitHub noch einmal.
relay_silent = Hinweise von GitHub kommen im Moment nicht sofort an. Stattdessen wird alle paar Minuten nachgesehen.
relay_unreachable = Im Moment kommen keine Hinweise von GitHub an.
    .help = Es wird automatisch noch einmal versucht. Hinweise bleiben bis zu 7 Tage in der Warteschlange. Danach gehen sie verloren.
removal_not_passed_on = Eine Berechtigung, die du widerrufen hast, gilt auf deinen anderen Computern vielleicht noch, weil „{ -connected-devices }“ das seit mehr als einer Stunde nicht weitergegeben hat.
    .help = Prüfe, ob „{ -connected-devices }“ läuft. Solange das nicht weitergegeben ist, widerrufe die Berechtigung direkt auf den anderen Computern.
repositories_unknown = { $repositories ->
        [one] { $repositories } kann nicht beobachtet werden, weil die Verbindung „GitHub Actions“ entfernt wurde.
       *[other] { $repositories } können nicht beobachtet werden, weil die Verbindung „GitHub Actions“ entfernt wurde.
    }
    .help = Entferne den gespeicherten GitHub-Schlüssel und speichere ihn noch einmal.
repositories_unreadable = Der gespeicherte GitHub-Schlüssel kann { $repositories } nicht lesen, deshalb kommen von dort keine Hinweise.
    .help = Gib dem Schlüssel bei GitHub Zugriff oder speichere einen anderen.
service_changed_tools = { $affects ->
        [notices] { $service } hat etwas geändert, das „{ -service-connections }“ braucht. Deshalb kommen manche Hinweise von dort nicht an.
        [code_search] { $service } hat etwas geändert, das „{ -service-connections }“ braucht. Deshalb funktioniert die Suche in öffentlichem Code nicht.
       *[other] { $service } hat etwas geändert, das „{ -service-connections }“ braucht. Deshalb funktioniert die Websuche damit nicht.
    }
    .help = Aktualisiere „{ -service-connections }“.
service_lost_tools = { $affects ->
        [notices] { $service } bietet im Moment etwas nicht an, das „{ -service-connections }“ braucht. Deshalb kommen manche Hinweise von dort nicht an.
        [code_search] { $service } bietet im Moment etwas nicht an, das „{ -service-connections }“ braucht. Deshalb funktioniert die Suche in öffentlichem Code nicht.
       *[other] { $service } bietet im Moment etwas nicht an, das „{ -service-connections }“ braucht. Deshalb funktioniert die Websuche damit nicht.
    }
sign_in_broken = { $services ->
        [one] Die Anmeldung oder der Schlüssel für { $services } funktioniert nicht mehr.
       *[other] Die Anmeldungen oder Schlüssel für { $services } funktionieren nicht mehr.
    }
    .help = Melde dich neu an oder speichere den Schlüssel noch einmal.
starting = „{ -service-connections }“ startet gerade.
vault_too_old = GitHub-Bots funktionieren nicht, weil „{ -credential-vault }“ für die laufende Version von „{ -service-connections }“ zu alt ist.
    .help = Aktualisiere „{ -credential-vault }“.
watched_elsewhere = { $watcher ->
        [missing] Ein anderer deiner Computer beobachtet GitHub.
        [unnamed] Ein anderer deiner Computer beobachtet GitHub.
       *[other] { $watcher } beobachtet GitHub für alle deine Computer.
    }
watching_not_allowed = GitHub wird noch nicht beobachtet, weil „{ -fonsos-and-projects }“ es nicht erlaubt hat.
    .help = Das dauert meist weniger als eine Minute.
watching_stalled = Bei GitHub und anderen Diensten wird gerade nicht nachgesehen. Das dauert schon { $for }.
    .help = Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
watching_stopped = GitHub und andere Dienste werden nicht mehr beobachtet.
    .help = Starte „{ -service-connections }“ neu.
watching_through_app = { $watched ->
        [missing] GitHub wird über die App von { -cortexkit } beobachtet.
        [one] { $repositories ->
                [missing] GitHub wird über die App von { -cortexkit } beobachtet.
               *[other] { $repositories ->
                        [one] { $watched } von { $repositories } Repository wird über die GitHub-App von { -cortexkit } beobachtet.
                       *[other] { $watched } von { $repositories } Repositorys wird über die GitHub-App von { -cortexkit } beobachtet.
                    }
            }
       *[other] { $repositories ->
                [missing] GitHub wird über die App von { -cortexkit } beobachtet.
               *[other] { $repositories ->
                        [one] { $watched } von { $repositories } Repository wird über die GitHub-App von { -cortexkit } beobachtet.
                       *[other] { $watched } von { $repositories } Repositorys werden über die GitHub-App von { -cortexkit } beobachtet.
                    }
            }
    }

add_local_servers = { $servers ->
        [one] { $computer ->
                [here] { $servers } lief auf deinem alten Computer und kann hier noch nicht starten.
                [unnamed] { $servers } lief auf deinem alten Computer und kann dort noch nicht starten.
               *[other] { $servers } lief auf deinem alten Computer und kann auf { $computer } noch nicht starten.
            }
       *[other] { $computer ->
                [here] { $servers } liefen auf deinem alten Computer und können hier noch nicht starten.
                [unnamed] { $servers } liefen auf deinem alten Computer und können dort noch nicht starten.
               *[other] { $servers } liefen auf deinem alten Computer und können auf { $computer } noch nicht starten.
            }
    }
    .help = { $servers ->
        [one] Füge das Programm unter demselben Namen als MCP-Server neu hinzu.
       *[other] Füge die Programme unter denselben Namen als MCP-Server neu hinzu.
    }

catalog_unreadable = „{ -service-connections }“ kann nicht starten, weil die Dateien mit den Diensten nicht gelesen werden können.
    .help = Lass { -cortexkit } diese Dateien neu anlegen.
list_damaged = „{ -service-connections }“ kann nicht starten, weil die Liste der widerrufenen Berechtigungen beschädigt ist ({ $files }).
    .help = { $files ->
        [one] Verschiebe die beschädigte Datei aus dem Ordner { $folder } an einen anderen Ort und starte „{ -service-connections }“ neu. Falls du eine ältere Datenbank wiederhergestellt hast, sieh gleich danach deine Berechtigungen durch: Einige, die du widerrufen hast, gelten vielleicht wieder.
       *[other] Verschiebe die beschädigten Dateien aus dem Ordner { $folder } an einen anderen Ort und starte „{ -service-connections }“ neu. Falls du eine ältere Datenbank wiederhergestellt hast, sieh gleich danach deine Berechtigungen durch: Einige, die du widerrufen hast, gelten vielleicht wieder.
    }

damaged_backup = Eine Datei dieser Sicherung ist beschädigt, deshalb hat „{ -service-connections }“ nichts wiederhergestellt.
    .help = Hier hat sich nichts geändert. Wähle eine andere Sicherung.
tool_on_plugin = { $tool } in { $plugin }
allow_tool_once = Erlauben, dass { $tool } mit den gezeigten Angaben einmal in { $plugin } ausgeführt wird?
allow_tool_once_cut = Erlauben, dass { $tool } einmal in { $plugin } ausgeführt wird? Hier ist nicht alles zu sehen, was gesendet wird, weil es zu lang ist.
secret_is_hidden = Etwas, das wie ein Passwort oder ein Schlüssel aussieht, wird mitgesendet, auch wenn es hier nicht zu sehen ist.
reads_only = Das Werkzeug liest nur Daten aus { $plugin } und ändert nichts.
changes_data = Das Werkzeug ändert Daten in { $plugin }.
can_delete_data = Das Werkzeug kann Daten in { $plugin } löschen oder überschreiben. Das lässt sich nicht immer rückgängig machen.
may_change_data = { $plugin } gibt nicht an, ob das Werkzeug Daten ändert.
service_asks_too = { $plugin } verlangt deine Bestätigung, bevor eine Antwort kommt.
action = Aktion
use_plugin_for = „{ $plugin }“ für { $tool } verwenden
effect = Auswirkung
effect_reads = Liest nur
effect_changes = Ändert Daten
effect_deletes = Kann Daten löschen
effect_unknown = Nicht bekannt
allow_once = Einmal erlauben
do_not_allow = Nicht erlauben
always_allow_this = { $where ->
        [missing] { $fonso } immer erlauben, dieses Werkzeug zu verwenden
       *[this_computer] { $fonso } immer erlauben, dieses Werkzeug auf diesem Computer zu verwenden
    }
always_allow_this_fonso = { $where ->
        [missing] Diesem Fonso immer erlauben, dieses Werkzeug zu verwenden
       *[this_computer] Diesem Fonso immer erlauben, dieses Werkzeug auf diesem Computer zu verwenden
    }
always_allow_this_fonsos_emails = { $where ->
        [missing] Diesem Fonso immer erlauben, E-Mails an { $address } zu senden
       *[this_computer] Diesem Fonso immer erlauben, auf diesem Computer E-Mails an { $address } zu senden
    }
will_send = Wird gesendet
what_it_sends = Was gesendet wird
tool_in_plugin = { $tool } in { $plugin }
preview_is_cut = Hier ist nicht alles zu sehen, nur die ersten { $shown } von { $total }. Gesendet wird alles.
unseen_characters = Zeichen, die man nicht sehen kann, stehen hier als Codes, zum Beispiel \u202e.
sends_nothing = (es wird nichts gesendet)

send_email_with = E-Mail mit { $plugin } senden
send_this_email_with = Diese E-Mail mit { $plugin } senden?
send = Senden
do_not_send = Nicht senden
always_allow_emails = { $where ->
        [missing] { $fonso } immer erlauben, E-Mails an { $address } zu senden
       *[this_computer] { $fonso } immer erlauben, auf diesem Computer E-Mails an { $address } zu senden
    }
signature = Signatur
none_added = Keine hinzugefügt
email = E-Mail

needs_more_access = { $plugin } braucht mehr Zugriff
needs_permission_at = { $plugin } braucht eine Berechtigung bei { $service }
needs_another_permission = { $plugin } braucht noch eine Berechtigung
wants_to_use_tool = { $fonso } möchte „{ $tool }“ in { $plugin } verwenden.
a_fonso_wants_tool = Ein Fonso möchte „{ $tool }“ in { $plugin } verwenden.
a_fonso_wants_plugin = Ein Fonso möchte { $plugin } verwenden.
sign_in_lacks_it = Die Anmeldung erlaubt das noch nicht.
your_sign_in_lacks_it = Deine Anmeldung bei { $service } erlaubt das noch nicht.
signed_in_without = Du hast dich bei { $service } angemeldet, aber Folgendes ist dort noch nicht angekreuzt: { $missing }.
signed_in_without_permissions = { $how ->
        [tick] Du hast dich bei { $service } angemeldet, aber Folgendes ist dort noch nicht angekreuzt: { WORDS($permissions, -plexus-permission) }.
       *[allow] Du hast dich bei { $service } angemeldet, aber das ist dort noch nicht erlaubt: { WORDS($permissions, -plexus-permission) }.
    }
you_decide_there = Du entscheidest auf der Seite von { $service } selbst, und nur dort kommt eine Berechtigung hinzu.
missing = Was fehlt
missing_permissions = { WORDS($permissions, -plexus-permission) }
and_more = und noch { $count }
counts_for = Gilt für
every_fonso_with = Alle Fonsos, die { $plugin } verwenden dürfen
on_that_page = Auf der Seite dort
tick_each_box = Setz bei jeder Berechtigung das Häkchen; { $service } macht das vielleicht nicht für dich
choose_allow = Bestätige es dort
tick_the_missing = { $count ->
        [1] Setz bei der fehlenden Berechtigung das Häkchen; { $service } macht das vielleicht nicht für dich
       *[other] Setz bei den { $count } fehlenden Berechtigungen jeweils ein Häkchen; { $service } macht das vielleicht nicht für dich
    }
tick_again = Setz das Häkchen bei „{ $missing }“ und noch einmal bei allem, was du vorher erlaubt hast. Die Seite hat es sich vielleicht nicht gemerkt.
tick_all_again = Setz das Häkchen bei allem, was fehlt, und noch einmal bei allem, was du vorher erlaubt hast. Die Seite hat es sich vielleicht nicht gemerkt.
also_waiting = Ebenfalls wartend
waiting_fonsos = { $fonsos }
waiting_count = { $count ->
        [one] { $count } Fonso
       *[other] { $count } Fonsos
    }
add_permission = Berechtigung hinzufügen…
add_access = Zugriff hinzufügen…
not_now = Nicht jetzt
do_not_ask_again = Nicht mehr fragen
after_do_not_ask = „Nicht mehr fragen“ gilt für jeden Fonso. Werkzeuge, die diese Berechtigung brauchen, verschwinden aus den Werkzeuglisten der Fonsos, bis du das Fragen auf der Seite des Plugins wieder einschaltest.

calls_service = Verbindet sich mit { $host }
sign_in_with = { $how ->
       *[oauth] Du meldest dich auf der eigenen Seite des Dienstes an
        [api_key] Braucht einen API-Schlüssel von dir
        [none] Braucht keine Anmeldung
    }
server_tools_ask_first = Die Werkzeuge werden aufgelistet, sobald du verbunden bist. Jedes fragt dich zuerst, außer der Dienst gibt an, dass es nur liest.
server_tools_with_exceptions = Sobald du verbunden bist, siehst du die Werkzeugliste. Die Werkzeuge fragen dich, bevor sie Daten ändern. Eine Ausnahme gilt für diese Werkzeuge, wenn der Dienst angibt, dass sie dabei nichts löschen oder überschreiben: { $tools }.
sign_in_access = Berechtigungen der Anmeldung: { WORDS($permissions, -plexus-permission) }
sign_in_access_names = Berechtigungen der Anmeldung: { $names }
already_installed = { $plugin }: schon installiert, bleibt unverändert.
no_service_connection = Fügt keine Verbindung zu einem Dienst hinzu.
skill_has_scripts = Der Skill „{ $skill }“ enthält Skriptdateien. Sie werden nicht von selbst ausgeführt, aber ein Fonso kann sie ausführen.
skills_have_scripts = Diese Skills enthalten Skriptdateien: { $skills }. Sie werden nicht von selbst ausgeführt, aber ein Fonso kann sie ausführen.
which_fonsos_may_use = Welche Fonsos dürfen { $plugins } verwenden?
which_fonsos_after_update = Welche Fonsos dürfen { $plugins } nach diesem Update verwenden? Fonsos, die du nicht auswählst, verlieren den Zugriff.
more_fonsos_may_use = Weiteren Fonsos Zugriff auf { $plugin } geben?
keep_their_access = Fonsos, die schon Zugriff darauf haben, behalten ihn.

# --- Rows on the page of the permissions

row_can_use_plugin = Darf { $plugin } verwenden.
row_tool = { $plugin }: { $tool }
row_all_tools = { $plugin }: Alle Werkzeuge
row_may_use_tool = { $who } darf ohne Rückfrage „{ $tool }“ in { $plugin } verwenden
row_may_use_tool_for = { $place ->
        [subdomains] { $who } darf ohne Rückfrage „{ $tool }“ in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] { $who } darf ohne Rückfrage „{ $tool }“ in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] { $who } darf ohne Rückfrage „{ $tool }“ in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_use_all = { $who } darf ohne Rückfrage alle Werkzeuge in { $plugin } verwenden
row_may_use_all_for = { $place ->
        [subdomains] { $who } darf ohne Rückfrage alle Werkzeuge in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] { $who } darf ohne Rückfrage alle Werkzeuge in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] { $who } darf ohne Rückfrage alle Werkzeuge in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_do = { $address ->
        [missing] { $who } darf ohne Rückfrage Folgendes tun: „{ $what }“
       *[other] { $place ->
                [missing] { $who } darf ohne Rückfrage Folgendes tun: „{ $what }“
                [subdomains] { $who } darf ohne Rückfrage Folgendes tun, wenn das Ziel { $address } oder irgendeine Subdomain davon ist: „{ $what }“
                [everyone_at] { $who } darf ohne Rückfrage Folgendes tun, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist: „{ $what }“
               *[exact] { $who } darf ohne Rückfrage Folgendes tun, wenn das Ziel { $address } ist: „{ $what }“
            }
    }
row_may_not_use_tool = { $who } darf „{ $tool }“ in { $plugin } nicht verwenden
row_may_not_use_tool_for = { $place ->
        [subdomains] { $who } darf „{ $tool }“ in { $plugin } nicht verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] { $who } darf „{ $tool }“ in { $plugin } nicht verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] { $who } darf „{ $tool }“ in { $plugin } nicht verwenden, wenn das Ziel { $address } ist
    }
row_may_not_use_all = { $who } darf kein Werkzeug in { $plugin } verwenden
row_may_not_use_all_for = { $place ->
        [subdomains] { $who } darf kein Werkzeug in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] { $who } darf kein Werkzeug in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] { $who } darf kein Werkzeug in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_not_do = { $address ->
        [missing] { $who } darf Folgendes nicht tun: „{ $what }“
       *[other] { $place ->
                [missing] { $who } darf Folgendes nicht tun: „{ $what }“
                [subdomains] { $who } darf Folgendes nicht tun, wenn das Ziel { $address } oder irgendeine Subdomain davon ist: „{ $what }“
                [everyone_at] { $who } darf Folgendes nicht tun, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist: „{ $what }“
               *[exact] { $who } darf Folgendes nicht tun, wenn das Ziel { $address } ist: „{ $what }“
            }
    }
row_may_use_tool_any = Jeder Fonso darf ohne Rückfrage „{ $tool }“ in { $plugin } verwenden
row_may_use_tool_for_any = { $place ->
        [subdomains] Jeder Fonso darf ohne Rückfrage „{ $tool }“ in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] Jeder Fonso darf ohne Rückfrage „{ $tool }“ in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] Jeder Fonso darf ohne Rückfrage „{ $tool }“ in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_use_all_any = Jeder Fonso darf ohne Rückfrage alle Werkzeuge in { $plugin } verwenden
row_may_use_all_for_any = { $place ->
        [subdomains] Jeder Fonso darf ohne Rückfrage alle Werkzeuge in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] Jeder Fonso darf ohne Rückfrage alle Werkzeuge in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] Jeder Fonso darf ohne Rückfrage alle Werkzeuge in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_do_any = { $address ->
        [missing] Jeder Fonso darf ohne Rückfrage Folgendes tun: „{ $what }“
       *[other] { $place ->
                [missing] Jeder Fonso darf ohne Rückfrage Folgendes tun: „{ $what }“
                [subdomains] Jeder Fonso darf ohne Rückfrage Folgendes tun, wenn das Ziel { $address } oder irgendeine Subdomain davon ist: „{ $what }“
                [everyone_at] Jeder Fonso darf ohne Rückfrage Folgendes tun, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist: „{ $what }“
               *[exact] Jeder Fonso darf ohne Rückfrage Folgendes tun, wenn das Ziel { $address } ist: „{ $what }“
            }
    }
row_may_not_use_tool_any = Kein Fonso darf „{ $tool }“ in { $plugin } verwenden
row_may_not_use_tool_for_any = { $place ->
        [subdomains] Kein Fonso darf „{ $tool }“ in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] Kein Fonso darf „{ $tool }“ in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] Kein Fonso darf „{ $tool }“ in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_not_use_all_any = Kein Fonso darf irgendein Werkzeug in { $plugin } verwenden
row_may_not_use_all_for_any = { $place ->
        [subdomains] Kein Fonso darf irgendein Werkzeug in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] Kein Fonso darf irgendein Werkzeug in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] Kein Fonso darf irgendein Werkzeug in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_not_do_any = { $address ->
        [missing] Kein Fonso darf Folgendes tun: „{ $what }“
       *[other] { $place ->
                [missing] Kein Fonso darf Folgendes tun: „{ $what }“
                [subdomains] Kein Fonso darf Folgendes tun, wenn das Ziel { $address } oder irgendeine Subdomain davon ist: „{ $what }“
                [everyone_at] Kein Fonso darf Folgendes tun, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist: „{ $what }“
               *[exact] Kein Fonso darf Folgendes tun, wenn das Ziel { $address } ist: „{ $what }“
            }
    }
row_may_use_tool_no_fonso = Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage „{ $tool }“ in { $plugin } verwenden
row_may_use_tool_for_no_fonso = { $place ->
        [subdomains] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage „{ $tool }“ in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage „{ $tool }“ in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage „{ $tool }“ in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_use_all_no_fonso = Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage alle Werkzeuge in { $plugin } verwenden
row_may_use_all_for_no_fonso = { $place ->
        [subdomains] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage alle Werkzeuge in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage alle Werkzeuge in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage alle Werkzeuge in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_do_no_fonso = { $address ->
        [missing] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage Folgendes tun: „{ $what }“
       *[other] { $place ->
                [missing] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage Folgendes tun: „{ $what }“
                [subdomains] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage Folgendes tun, wenn das Ziel { $address } oder irgendeine Subdomain davon ist: „{ $what }“
                [everyone_at] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage Folgendes tun, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist: „{ $what }“
               *[exact] Werkzeugaufrufe ohne Fonso dürfen ohne Rückfrage Folgendes tun, wenn das Ziel { $address } ist: „{ $what }“
            }
    }
row_may_not_use_tool_no_fonso = Werkzeugaufrufe ohne Fonso dürfen „{ $tool }“ in { $plugin } nicht verwenden
row_may_not_use_tool_for_no_fonso = { $place ->
        [subdomains] Werkzeugaufrufe ohne Fonso dürfen „{ $tool }“ in { $plugin } nicht verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] Werkzeugaufrufe ohne Fonso dürfen „{ $tool }“ in { $plugin } nicht verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] Werkzeugaufrufe ohne Fonso dürfen „{ $tool }“ in { $plugin } nicht verwenden, wenn das Ziel { $address } ist
    }
row_may_not_use_all_no_fonso = Werkzeugaufrufe ohne Fonso dürfen kein Werkzeug in { $plugin } verwenden
row_may_not_use_all_for_no_fonso = { $place ->
        [subdomains] Werkzeugaufrufe ohne Fonso dürfen kein Werkzeug in { $plugin } verwenden, wenn das Ziel { $address } oder irgendeine Subdomain davon ist
        [everyone_at] Werkzeugaufrufe ohne Fonso dürfen kein Werkzeug in { $plugin } verwenden, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist
       *[exact] Werkzeugaufrufe ohne Fonso dürfen kein Werkzeug in { $plugin } verwenden, wenn das Ziel { $address } ist
    }
row_may_not_do_no_fonso = { $address ->
        [missing] Werkzeugaufrufe ohne Fonso dürfen Folgendes nicht tun: „{ $what }“
       *[other] { $place ->
                [missing] Werkzeugaufrufe ohne Fonso dürfen Folgendes nicht tun: „{ $what }“
                [subdomains] Werkzeugaufrufe ohne Fonso dürfen Folgendes nicht tun, wenn das Ziel { $address } oder irgendeine Subdomain davon ist: „{ $what }“
                [everyone_at] Werkzeugaufrufe ohne Fonso dürfen Folgendes nicht tun, wenn das Ziel eine beliebige E-Mail-Adresse bei { $address } ist: „{ $what }“
               *[exact] Werkzeugaufrufe ohne Fonso dürfen Folgendes nicht tun, wenn das Ziel { $address } ist: „{ $what }“
            }
    }
row_may_email = { $place ->
        [exact] { $address ->
                [missing] { $who } darf ohne Rückfrage E-Mails von { $from } an eine Adresse senden, die hier nicht angegeben ist
               *[other] { $who } darf ohne Rückfrage E-Mails von { $from } an { $address } senden
            }
        [everyone_at] { $address ->
                [missing] { $who } darf ohne Rückfrage E-Mails von { $from } an jede Adresse bei einer Domain senden, die hier nicht angegeben ist
               *[other] { $who } darf ohne Rückfrage E-Mails von { $from } an jede Adresse bei { $address } senden
            }
       *[anyone] { $who } darf ohne Rückfrage E-Mails von { $from } senden, egal an wen
    }
row_may_not_email = { $place ->
        [exact] { $address ->
                [missing] { $who } darf keine E-Mails von { $from } an eine Adresse senden, die hier nicht angegeben ist
               *[other] { $who } darf keine E-Mails von { $from } an { $address } senden
            }
        [everyone_at] { $address ->
                [missing] { $who } darf keine E-Mails von { $from } an Adressen bei einer Domain senden, die hier nicht angegeben ist
               *[other] { $who } darf keine E-Mails von { $from } an Adressen bei { $address } senden
            }
       *[anyone] { $who } darf keine E-Mails von { $from } senden, egal an wen
    }
row_connections = Verbindungen „{ $label }“
row_label_use = { $actions ->
        [one] { $connections ->
                [one] Darf { $actions } Aktion bei { $connections } Verbindung verwenden.
               *[other] Darf { $actions } Aktion bei { $connections } Verbindungen verwenden.
            }
       *[other] { $connections ->
                [one] Darf { $actions } Aktionen bei { $connections } Verbindung verwenden.
               *[other] Darf { $actions } Aktionen bei { $connections } Verbindungen verwenden.
            }
    }
row_label_check = { $connections ->
        [one] Darf { $connections } Verbindung auf Änderungen prüfen.
       *[other] Darf { $connections } Verbindungen auf Änderungen prüfen.
    }
row_label_events = { $connections ->
        [one] Darf lesen, was bei { $connections } Verbindung passiert ist.
       *[other] Darf lesen, was bei { $connections } Verbindungen passiert ist.
    }
row_web_search = Websuche
row_code_search = Codesuche auf GitHub
row_can_search_web = Darf im Web suchen.
row_can_search_code = Darf öffentlichen Code auf GitHub durchsuchen.
row_paired_search_web = Darf im Web suchen
row_paired_search_code = Darf öffentlichen Code durchsuchen
row_paired_read = Darf Daten aus { $plugin } lesen
row_paired_change = Darf Änderungen in { $plugin } vornehmen
row_paired_never_search_web = Darf nie im Web suchen
row_paired_never_search_code = Darf nie öffentlichen Code durchsuchen
row_paired_never_read = Darf nie Daten aus { $plugin } lesen
row_paired_never_change = Darf nie Änderungen in { $plugin } vornehmen
row_bot_speak_heading = Als { $bot } schreiben
row_bot_speak = { $bot } darf Issues und Pull Requests kommentieren, prüfen, mit Reaktionen versehen, bearbeiten, schließen und wieder öffnen. Im Moment hat dieser Bot kein Repository.
row_bot_speak_on_heading = Als { $bot } in { $repositories } schreiben
row_bot_speak_on = { $bot } darf in { $repositories } Issues und Pull Requests kommentieren, prüfen, mit Reaktionen versehen, bearbeiten, schließen und wieder öffnen.
row_bot_issues_heading = Als { $bot } Issues erstellen
row_bot_issues = { $bot } darf neue Issues eröffnen. Im Moment hat dieser Bot kein Repository.
row_bot_issues_on = { $bot } darf in { $repositories } neue Issues eröffnen.
row_bot_pull_requests_heading = Als { $bot } Pull Requests erstellen
row_bot_pull_requests = { $bot } darf neue Pull Requests eröffnen. Im Moment hat dieser Bot kein Repository.
row_bot_pull_requests_on = { $bot } darf in { $repositories } neue Pull Requests eröffnen.
row_bot_default = Darf als { $bot } Issues und Kommentare lesen und Reaktionen hinzufügen
row_catching_up = { $computer ->
        [here] Gilt noch nicht: Dieser Computer bekommt gerade noch die Berechtigungen deiner anderen Computer. Bis dahin wirst du gefragt.
        [unnamed] Gilt noch nicht: Der Computer bekommt gerade noch die Berechtigungen deiner anderen Computer. Bis dahin wirst du gefragt.
       *[other] Gilt noch nicht: { $computer } bekommt gerade noch die Berechtigungen deiner anderen Computer. Bis dahin wirst du gefragt.
    }
fonso_not_made_here = { $computer ->
        [here] Ein Fonso, der jetzt auf diesem Computer lebt, würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
        [unnamed] Ein Fonso, der jetzt auf dem Computer lebt, würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
       *[other] Ein Fonso, der jetzt auf { $computer } lebt, würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
    }
    .help = Stell die Sicherung auf einem anderen Computer wieder her, oder verschiebe diesen Fonso zuerst auf einen anderen Computer.
mail_limits_unknown = „{ -service-connections }“ wurde gerade erst gestartet und weiß noch nicht, welche E-Mails dieser Fonso verwenden darf.
    .help = Versuch es gleich noch einmal.

ask_let_use_plugin = { $fonso } erlauben, { $plugin } zu verwenden
    .alone = { $fonso } erlauben, { $plugin } zu verwenden?
ask_stop_plugin = { $fonso } nicht mehr erlauben, { $plugin } zu verwenden
    .alone = { $fonso } nicht mehr erlauben, { $plugin } zu verwenden?
ask_let_use_tool = { $fonso } erlauben, das Werkzeug „{ $tool }“ in { $plugin } ohne Rückfrage zu verwenden
    .alone = { $fonso } erlauben, das Werkzeug „{ $tool }“ in { $plugin } ohne Rückfrage zu verwenden?
ask_let_email = { $fonso } erlauben, mit { $plugin } ohne Rückfrage E-Mails an { $address } zu senden
    .alone = { $fonso } erlauben, mit { $plugin } ohne Rückfrage E-Mails an { $address } zu senden?
ask_let_all_use_tool = jedem Fonso, der { $plugin } verwendet, erlauben, „{ $tool }“ ohne Rückfrage auszuführen
    .alone = Jedem Fonso, der { $plugin } verwendet, erlauben, „{ $tool }“ ohne Rückfrage auszuführen?
ask_let_all_read = allen Fonsos, die { $plugin } nutzen, erlauben, damit ohne Rückfrage zu lesen. Vor Änderungen fragen sie dich weiterhin
    .alone = Allen Fonsos, die { $plugin } nutzen, erlauben, damit ohne Rückfrage zu lesen? Vor Änderungen fragen sie dich weiterhin.
ask_unblock_tool = „{ $tool }“ in { $plugin } nicht mehr blockieren. Das Werkzeug fragt dich vorab, außer bei „Immer erlauben“
    .alone = „{ $tool }“ in { $plugin } nicht mehr blockieren? Das Werkzeug fragt dich vorab, außer bei „Immer erlauben“.
ask_add_server = den MCP-Server „{ $plugin }“ ({ $place }) hinzufügen. Noch darf ihn kein Fonso verwenden
    .alone = Den MCP-Server „{ $plugin }“ ({ $place }) hinzufügen? Noch darf ihn kein Fonso verwenden.
ask_add_server_for = den MCP-Server „{ $plugin }“ ({ $place }) für { $fonsos } hinzufügen
    .alone = Den MCP-Server „{ $plugin }“ ({ $place }) für { $fonsos } hinzufügen?
ask_let_use_program = { $fonsos } erlauben, das lokale Programm „{ $plugin }“ ({ $command }) zu verwenden
    .alone = { $fonsos } erlauben, das lokale Programm „{ $plugin }“ ({ $command }) zu verwenden?
ask_accept_program = das geänderte lokale Programm „{ $plugin }“ ({ $command }) akzeptieren
    .alone = Das geänderte lokale Programm „{ $plugin }“ ({ $command }) akzeptieren?
ask_accept_program_for = das geänderte lokale Programm „{ $plugin }“ ({ $command }) für { $fonsos } akzeptieren
    .alone = Das geänderte lokale Programm „{ $plugin }“ ({ $command }) für { $fonsos } akzeptieren?
ask_accept_program_and_tools = das geänderte lokale Programm „{ $plugin }“ ({ $command }) akzeptieren und { $count ->
        [one] { $count } Werkzeug
       *[other] { $count } Werkzeuge
    } genehmigen
    .alone = Das geänderte lokale Programm „{ $plugin }“ ({ $command }) akzeptieren und { $count ->
        [one] { $count } Werkzeug
       *[other] { $count } Werkzeuge
    } genehmigen?
ask_approve_tools = { $tools ->
        [one] das Werkzeug „{ $tools }“
       *[other] die Werkzeuge { $tools }
    } in „{ $plugin }“ genehmigen
    .alone = { $tools ->
        [one] Das Werkzeug „{ $tools }“
       *[other] Die Werkzeuge { $tools }
    } in „{ $plugin }“ genehmigen?
ask_turn_on_tool = das Werkzeug „{ $tool }“ in { $plugin } wieder einschalten
    .alone = Das Werkzeug „{ $tool }“ in { $plugin } wieder einschalten?
ask_mark_read = „{ $tool }“ in { $plugin } als nur lesend markieren. Das Werkzeug fragt dich dann nicht vorab
    .alone = „{ $tool }“ in { $plugin } als nur lesend markieren? Das Werkzeug fragt dich dann nicht vorab.
ask_turn_on_and_mark_read = das Werkzeug „{ $tool }“ in { $plugin } wieder einschalten und als nur lesend markieren
    .alone = Das Werkzeug „{ $tool }“ in { $plugin } wieder einschalten und als nur lesend markieren?
ask_remove_server = den MCP-Server „{ $plugin }“ samt allen Berechtigungen dafür entfernen
    .alone = Den MCP-Server „{ $plugin }“ samt allen Berechtigungen dafür entfernen?
ask_take_back_tool = die Berechtigung für { $fonso } widerrufen, das Werkzeug „{ $tool }“ in { $plugin } ohne Rückfrage zu verwenden
    .alone = Die Berechtigung für { $fonso } widerrufen, das Werkzeug „{ $tool }“ in { $plugin } ohne Rückfrage zu verwenden?
ask_take_back_email = die Berechtigung für { $fonso } widerrufen, ohne Rückfrage E-Mails an { $address } zu senden
    .alone = Die Berechtigung für { $fonso } widerrufen, ohne Rückfrage E-Mails an { $address } zu senden?
ask_lift_deny = { $fonso } wieder erlauben, das Werkzeug „{ $tool }“ in { $plugin } zu verwenden. Du hattest es verboten
    .alone = { $fonso } wieder erlauben, das Werkzeug „{ $tool }“ in { $plugin } zu verwenden? Du hattest es verboten.
ask_lift_deny_email = { $fonso } wieder erlauben, E-Mails an { $address } zu senden. Du hattest es verboten
    .alone = { $fonso } wieder erlauben, E-Mails an { $address } zu senden? Du hattest es verboten.
ask_remove_unreadable = eine Berechtigung entfernen, die „{ -service-connections }“ nicht lesen konnte
    .alone = Eine Berechtigung entfernen, die „{ -service-connections }“ nicht lesen konnte?
