account_changed = { $computer ->
        [here] Dieser Computer gehört nicht mehr zu dem Konto, in dem seine Sicherungen liegen. Er erstellt deshalb keine neuen Sicherungen mehr. Die bisherigen bleiben in diesem Konto.
        [unnamed] Der betreffende Computer gehört nicht mehr zu dem Konto, in dem seine Sicherungen liegen. Er erstellt deshalb keine neuen Sicherungen mehr. Die bisherigen bleiben in diesem Konto.
       *[other] { $computer } gehört nicht mehr zum Konto mit den bisherigen Sicherungen und erstellt deshalb keine neuen mehr. Die bisherigen Sicherungen bleiben in diesem Konto.
    }
    .short = Sicherung gestoppt: Konto verlassen
    .help = Schalte die Sicherung in dem Konto ein, zu dem der Computer jetzt gehört. Gehört er zu keinem, füge ihn zuerst einem Konto hinzu.

account_gone = { $computer ->
        [here] Das Sicherungskonto und seine Kopien in der Cloud wurden gelöscht. Dieser Computer erstellt keine Sicherungen mehr.
        [unnamed] Das Sicherungskonto und seine Kopien in der Cloud wurden gelöscht. Der betreffende Computer erstellt keine Sicherungen mehr.
       *[other] Das Sicherungskonto und seine Kopien in der Cloud wurden gelöscht. { $computer } erstellt keine Sicherungen mehr.
    }
    .short = Sicherungskonto und Cloud-Kopien gelöscht
    .help = Lösche deine Originaldateien nicht. Richte die Sicherung neu ein, um neue Änderungen zu schützen.

account_not_confirmed = { $computer ->
        [here] Dieser Computer gehört wieder zu dem Konto, in dem seine Sicherungen liegen, darf aber noch keine neuen Sicherungen erstellen.
        [unnamed] Der betreffende Computer gehört wieder zu dem Konto, in dem seine Sicherungen liegen, darf aber noch keine neuen Sicherungen erstellen.
       *[other] { $computer } gehört wieder zum Konto mit den bisherigen Sicherungen, darf aber noch keine neuen erstellen.
    }
    .short = Sicherung noch nicht erlaubt
    .help = Wartet der Computer auf eine Genehmigung, erteile sie auf einem anderen Computer oder einem Handy im selben Konto.

account_removal_unclear = In dieser Sicherung passen mehrere Einträge zu dem Computer, der aus deinem Konto entfernt wurde.
    .help = Sieh dir deine Computer an und entferne den richtigen aus der Sicherung.

archive_cleanup_pending = Eine Aufgabe mit einem Archiv wurde unterbrochen. Der Computer ist mit dem Aufräumen noch nicht fertig.
    .short = Aufräumen nach Archivaufgabe nicht fertig
    .help = Der Computer versucht es erneut. Lass die Archivdateien an ihrem Platz und lösche sie nicht.

archive_in_use = Das Archiv wird gerade verwendet.
    .help = Warte, bis die andere Aufgabe fertig ist.

archive_not_found = Das Archiv ist nicht verfügbar.
    .help = Prüfe, ob die Archivdatei noch auf dem Computer liegt.

archive_protection_unavailable = Die gewünschte Art, dieses Archiv zu schützen, ist nicht verfügbar.

archive_ticket_unknown = Das Passwort für dieses Archiv muss erneut bestätigt werden.
    .help = Gib das Passwort erneut ein.

archive_unreadable = Das Archiv ließ sich nicht öffnen.
    .help = Lösche die Datei nicht. Prüfe, ob du das richtige Konto oder Passwort verwendest.

backup_cleanup_halted = Das automatische Aufräumen wurde gestoppt, um Sicherungsdaten zu schützen. Der Cloud-Speicher kann voll werden.
    .short = Automatisches Aufräumen gestoppt
    .help = Prüfe den freien Speicherplatz und wende dich an den Support, bevor du etwas löschst.

backup_exclusion_refused = Der Computer konnte eine Regel dafür, was nicht gesichert werden soll, nicht anwenden.
    .short = Eine Sicherungsregel ließ sich nicht anwenden
    .help = Prüfe die Sicherungsregeln für die betroffenen Daten.

backup_files_left_out = { $computer ->
        [here] Einige Dateien wurden nicht gesichert. Ihr neuester Stand könnte nur auf diesem Computer liegen.
        [unnamed] Einige Dateien wurden nicht gesichert. Ihr neuester Stand könnte nur auf dem betreffenden Computer liegen.
       *[other] Einige Dateien wurden nicht gesichert. Ihr neuester Stand könnte nur auf { $computer } liegen.
    }
    .short = Einige Dateien wurden nicht gesichert
    .help = Prüfe die betroffenen Dateien, bevor du die Originale löschst.

backup_journal_large = Die Liste der Dateien und Änderungen in dieser Sicherung nähert sich ihrer Größengrenze.
    .short = Sicherungsliste nähert sich der Größengrenze
    .help = Prüfe, was zur Sicherung ausgewählt ist, bevor du weitere Ordner hinzufügst.

backup_list_rejected = Ein Teil von { -cortexkit } hat eine Sicherungsliste geliefert, die sich nicht verwenden ließ. Neuere Änderungen fehlen möglicherweise.
    .short = Eine Sicherungsliste war nicht verwendbar
    .help = Prüfe den betroffenen Teil und seine Sicherungsliste, bevor du dich auf diese Sicherung verlässt.

backup_list_write_failed = Der Computer konnte seine Sicherungsliste nicht speichern.
    .help = Prüfe, ob auf dem Laufwerk Platz ist und ob du darauf schreiben kannst.

backup_not_ready = Ein Teil der Sicherung war noch nicht bereit.
    .help = Prüfe, welche Daten enthalten sind, bevor du dich auf die Sicherung verlässt.

backup_project_over_limit = Die Sicherung hat die Höchstzahl der Teile erreicht, die sie aufnehmen kann. Einige Projektdateien könnten fehlen oder nicht auf dem neuesten Stand sein.
    .short = Projektsicherung am Limit
    .help = Lösche die Originale nicht. Wähle vor der nächsten Sicherung weniger aus.

backup_project_skipped = Ein Projektordner konnte nicht in diese Sicherung aufgenommen werden.
    .short = Ein Projektordner wurde nicht gesichert
    .help = Prüfe, ob der Ordner verfügbar ist und der Computer dessen Sicherungsliste lesen kann.

backup_retired_cache_kept = „{ -backup-and-restore }“ konnte einen alten Cache nicht entfernen.
    .short = Alter Cache konnte nicht entfernt werden
    .help = Prüfe zuerst in den Details der Warnung, wo der Cache liegt, bevor du etwas verschiebst.

backup_source_missing = { $computer ->
        [here] Daten, die früher gesichert wurden, ließen sich auf diesem Computer nicht finden.
        [unnamed] Daten, die früher gesichert wurden, ließen sich auf dem betreffenden Computer nicht finden.
       *[other] Daten, die früher gesichert wurden, ließen sich auf { $computer } nicht finden.
    }
    .short = Daten für die Sicherung nicht gefunden
    .help = Prüfe, ob die Dateien verschoben wurden oder das Laufwerk getrennt wurde.

backup_verification_failed = Bei der Prüfung der Sicherung in der Cloud wurde ein Problem gefunden. Einige Dateien lassen sich daraus möglicherweise nicht wiederherstellen.
    .short = Cloud-Sicherungsprüfung fand ein Problem
    .help = Lösche weder die Originale noch ältere Sicherungen. Prüfe einen anderen Wiederherstellungspunkt, bevor du dich auf diesen verlässt.

backup_verification_inconclusive = Bei der letzten Prüfung ließ sich nicht feststellen, ob die Sicherungsdaten unbeschädigt sind.
    .short = Sicherungsprüfung ohne eindeutiges Ergebnis
    .help = Lösche deine anderen Kopien nicht. Prüfe die Sicherung noch einmal, wenn die Cloud erreichbar ist.

backup_verification_unknown = Das Ergebnis der letzten Sicherungsprüfung ließ sich nicht lesen.
    .short = Ergebnis der Sicherungsprüfung nicht lesbar
    .help = Lösche die Originale nicht. Prüfe die Sicherung noch einmal.

busy = Der Computer kann diese Sicherungsanfrage gerade nicht bearbeiten.
    .help = Prüfe, ob eine andere Aufgabe läuft. Wenn das Problem bleibt, prüfe den Dienst.

caller_forbidden = Diese App darf das nicht tun.

capture_halted = { $computer ->
        [here] Dieser Computer erstellt keine neuen Sicherungen mehr.
        [unnamed] Der betreffende Computer erstellt keine neuen Sicherungen mehr.
       *[other] { $computer } erstellt keine neuen Sicherungen mehr.
    }
    .help = Prüfe, ob Uploads warten oder Sicherungen fehlgeschlagen sind. Behebe das Problem, bevor du eine weitere Sicherung startest.

capture_repeated_failures = { $failures ->
        [missing] { $first_failure ->
            [missing] Automatische Sicherungen wurden nach mehreren fehlgeschlagenen Versuchen hintereinander gestoppt.
           *[other] Automatische Sicherungen wurden nach mehreren fehlgeschlagenen Versuchen hintereinander gestoppt. Erster fehlgeschlagener Versuch: { $first_failure }.
        }
        [0] { $first_failure ->
            [missing] Automatische Sicherungen wurden nach mehreren fehlgeschlagenen Versuchen hintereinander gestoppt.
           *[other] Automatische Sicherungen wurden nach mehreren fehlgeschlagenen Versuchen hintereinander gestoppt. Erster fehlgeschlagener Versuch: { $first_failure }.
        }
        [1] { $first_failure ->
            [missing] Automatische Sicherungen wurden nach einem fehlgeschlagenen Versuch gestoppt.
           *[other] Automatische Sicherungen wurden nach einem fehlgeschlagenen Versuch gestoppt. Erster fehlgeschlagener Versuch: { $first_failure }.
        }
       *[other] { $first_failure ->
            [missing] Automatische Sicherungen wurden nach { $failures } fehlgeschlagenen Versuchen hintereinander gestoppt.
           *[other] Automatische Sicherungen wurden nach { $failures } fehlgeschlagenen Versuchen hintereinander gestoppt. Erster fehlgeschlagener Versuch: { $first_failure }.
        }
    }
    .short = Automatische Sicherungen nach Fehlern gestoppt
    .help = Prüfe den letzten Sicherungsfehler. Behebe das Problem und starte eine Sicherung, um das zu überprüfen.

capture_waiting_for_uploads = { $computer ->
        [here] { $waiting ->
            [missing] Dieser Computer erstellt keine neuen Sicherungen, weil ältere Sicherungen auf den Upload warten.
            [0] Dieser Computer erstellt keine neuen Sicherungen, weil ältere Sicherungen auf den Upload warten.
            [1] Dieser Computer erstellt keine neuen Sicherungen, weil eine ältere Sicherung auf den Upload wartet.
           *[other] Dieser Computer erstellt keine neuen Sicherungen, weil { $waiting } ältere Sicherungen auf den Upload warten.
        }
        [unnamed] { $waiting ->
            [missing] Der betreffende Computer erstellt keine neuen Sicherungen, weil ältere Sicherungen auf den Upload warten.
            [0] Der betreffende Computer erstellt keine neuen Sicherungen, weil ältere Sicherungen auf den Upload warten.
            [1] Der betreffende Computer erstellt keine neuen Sicherungen, weil eine ältere Sicherung auf den Upload wartet.
           *[other] Der betreffende Computer erstellt keine neuen Sicherungen, weil { $waiting } ältere Sicherungen auf den Upload warten.
        }
       *[other] { $waiting ->
            [missing] { $computer } erstellt keine neuen Sicherungen, weil ältere Sicherungen auf den Upload warten.
            [0] { $computer } erstellt keine neuen Sicherungen, weil ältere Sicherungen auf den Upload warten.
            [1] { $computer } erstellt keine neuen Sicherungen, weil eine ältere Sicherung auf den Upload wartet.
           *[other] { $computer } erstellt keine neuen Sicherungen, weil { $waiting } ältere Sicherungen auf den Upload warten.
        }
    }
    .short = Wartende Uploads blockieren neue Sicherungen
    .help = Prüfe die Verbindung und das Speicherlimit. Wenn in der Warteschlange wieder Platz ist, können automatische Sicherungen weiterlaufen.

clock_wrong = Die Uhr des Computers geht falsch. Deshalb kann er keine Sicherung in der Cloud nutzen.
    .short = Falsche Uhrzeit blockiert Cloud-Sicherung
    .help = Schalte die automatische Einstellung von Datum und Uhrzeit ein.

cloud_purged = { $computer ->
        [here] Diese Sicherungen in der Cloud wurden gelöscht. Die Dateien, die auf diesem Computer noch liegen, bilden keine vollständige Sicherung.
        [unnamed] Diese Sicherungen in der Cloud wurden gelöscht. Die Dateien, die auf dem betreffenden Computer noch liegen, bilden keine vollständige Sicherung.
       *[other] Diese Sicherungen in der Cloud wurden gelöscht. Die Dateien, die auf { $computer } noch liegen, bilden keine vollständige Sicherung.
    }
    .short = Cloud-Sicherungen gelöscht, keine vollständige Sicherung auf dem Computer
    .help = Lösche weder deine Originaldateien noch exportierte Kopien.

cloud_read_error = Der Computer konnte einen Teil der Sicherung in der Cloud nicht lesen. Das allein bedeutet nicht, dass die Sicherung beschädigt ist.
    .short = Teil der Cloud-Sicherung ließ sich nicht lesen
    .help = Prüfe die Verbindung und den Zugriff auf die Sicherung.

cloud_unavailable = Der Sicherungsdienst war nicht erreichbar oder konnte nicht antworten.

cloud_unreachable = Der Computer konnte den Sicherungsdienst nicht erreichen.

control_chain_full = Diesem Konto lässt sich kein weiterer Computer hinzufügen, weil die Liste der Kontoänderungen voll ist. Deine Sicherung ist davon nicht betroffen.
    .help = Schreib von der E-Mail-Adresse deines Kontos an help@cortexkit.io und bitte um mehr Platz in der Liste.

export_cloud_not_configured = { $computer ->
        [here] Dieser Computer ist nicht dafür eingerichtet, Sicherungen aus der Cloud zu exportieren.
        [unnamed] Der betreffende Computer ist nicht dafür eingerichtet, Sicherungen aus der Cloud zu exportieren.
       *[other] { $computer } ist nicht dafür eingerichtet, Sicherungen aus der Cloud zu exportieren.
    }

export_failed = Der Export ist fehlgeschlagen. Dateien am Ziel können unvollständig sein.
    .short = Export fehlgeschlagen, Dateien möglicherweise unvollständig
    .help = Lösche die ursprüngliche Sicherung nicht. Prüfe das Ziel, bevor du erneut exportierst.

export_incomplete = In der exportierten Sicherung fehlen Dateien.
    .help = Verlass dich nicht auf diese Kopie. Lösche die ursprüngliche Sicherung nicht.

internal_error = Bei „{ -backup-and-restore }“ ist ein Fehler aufgetreten.

interrupted_by_restart = Ein Neustart hat die Aufgabe unterbrochen.
    .help = Prüfe vor einem neuen Versuch, was bereits am Ziel liegt.

invalid_request = Die Sicherungsanfrage ließ sich nicht verwenden.

job_cancelled = Die Aufgabe wurde abgebrochen.

key_change_needs_person = Bis die Schlüssel geändert sind, könnte der entfernte Computer neue Sicherungen noch lesen, wenn er an sie gelangt.
    .short = Schlüsselwechsel braucht deine Mithilfe
    .help = { $computer_name ->
        [missing] Entferne den schon entfernten Computer noch einmal aus der Sicherung, um den Schlüsselwechsel abzuschließen.
       *[other] Entferne { $computer_name } erneut aus der Sicherung, um den Schlüsselwechsel abzuschließen.
    }

key_change_owed = Bis die Schlüssel geändert sind, könnte der entfernte Computer neue Sicherungen noch lesen, wenn er an sie gelangt.
    .short = Schlüsselwechsel für Sicherungen steht noch aus
    .help = Die verbleibenden Computer versuchen von selbst, den Schlüsselwechsel abzuschließen.

keys_missing = { $computer ->
        [here] Der Tresor konnte die Sicherungsschlüssel für diesen Computer nicht finden. Das bedeutet nicht, dass die Kopien in der Cloud gelöscht wurden.
        [unnamed] Der Tresor konnte die Sicherungsschlüssel für den betreffenden Computer nicht finden. Das bedeutet nicht, dass die Kopien in der Cloud gelöscht wurden.
       *[other] Der Tresor konnte die Sicherungsschlüssel für { $computer } nicht finden. Das bedeutet nicht, dass die Kopien in der Cloud gelöscht wurden.
    }
    .short = Sicherungsschlüssel nicht gefunden
    .help = Wenn die Schlüssel nicht zu finden sind, nutze einen anderen Computer aus der Sicherung oder deinen Wiederherstellungsschlüssel. Lösche die Sicherung nicht.

keys_out_of_date = { $computer ->
        [here] Dieser Computer braucht aktuelle Schlüssel für neue Sicherungen. Sicherungen, für die ihm Schlüssel fehlen, kann er nicht öffnen.
        [unnamed] Der betreffende Computer braucht aktuelle Schlüssel für neue Sicherungen. Sicherungen, für die ihm Schlüssel fehlen, kann er nicht öffnen.
       *[other] { $computer } braucht aktuelle Schlüssel für neue Sicherungen. Sicherungen, für die ihm Schlüssel fehlen, kann er nicht öffnen.
    }
    .short = Neue Sicherungen brauchen aktuelle Schlüssel
    .help = Bringe einen anderen gekoppelten Computer mit aktuellen Schlüsseln online. Die Computer fordern die Schlüssel automatisch an.

keys_unavailable = Der Computer konnte die Sicherungsschlüssel nicht aus dem Tresor holen. Aufgaben, die diese Schlüssel brauchen, müssen warten.
    .short = Sicherungsschlüssel aus dem Tresor stehen aus
    .help = Prüfe, ob der Tresor läuft und entsperrt ist. Der Computer prüft von selbst erneut.

keystore_unreadable = { $computer ->
        [here] Dieser Computer kann seine Sicherungseinstellungen nicht lesen. Die Kopien in der Cloud sind möglicherweise von einem anderen Computer aus noch erreichbar.
        [unnamed] Der betreffende Computer kann seine Sicherungseinstellungen nicht lesen. Die Kopien in der Cloud sind möglicherweise von einem anderen Computer aus noch erreichbar.
       *[other] { $computer } kann seine Sicherungseinstellungen nicht lesen. Die Kopien in der Cloud sind möglicherweise von einem anderen Computer aus noch erreichbar.
    }
    .short = Sicherungseinstellungen nicht lesbar
    .help = Lösche die Sicherungsdateien nicht. Prüfe, ob der Computer von seiner Festplatte lesen kann.

keystore_vault_conflict = { $computer ->
        [here] Die Schlüssel im Tresor passen nicht zu den Sicherungseinstellungen auf diesem Computer. Sie lassen sich nicht zusammen verwenden.
        [unnamed] Die Schlüssel im Tresor passen nicht zu den Sicherungseinstellungen auf dem betreffenden Computer. Sie lassen sich nicht zusammen verwenden.
       *[other] Die Schlüssel im Tresor passen nicht zu den Sicherungseinstellungen auf { $computer }. Sie lassen sich nicht zusammen verwenden.
    }
    .short = Tresorschlüssel passen nicht zu den Sicherungseinstellungen
    .help = Lösche keine der beiden Kopien. Prüfe, ob der Tresor oder die Sicherungseinstellungen von einem anderen Computer wiederhergestellt wurden.

local_read_error = Der Computer konnte einige seiner Sicherungsdateien auf dem Laufwerk nicht lesen.
    .short = Einige Sicherungsdateien ließen sich nicht lesen
    .help = Prüfe das Laufwerk und lösche die Originaldateien nicht.

network_metered = Die automatischen Uploads warten, weil diese Verbindung möglicherweise nach Datenmenge abgerechnet wird.
    .short = Uploads warten: Verbindung kostet vielleicht Geld
    .help = Nutze ein anderes Netz oder erlaube Uploads in Netzen, die möglicherweise nach Datenmenge abrechnen.

no_backup = Dieses Konto hat keine Cloud-Sicherung.
    .help = Prüfe, ob du mit dem Konto angemeldet bist, dessen Sicherung du wiederherstellen möchtest.

not_enough_disk_space = { $computer ->
        [here] Auf diesem Computer ist nicht genug Platz für die Sicherung.
        [unnamed] Auf dem betreffenden Computer ist nicht genug Platz für die Sicherung.
       *[other] Auf { $computer } ist nicht genug Platz für die Sicherung.
    }
    .short = Nicht genug Platz für die Sicherung
    .help = { $free ->
        [missing] { $needed ->
            [missing] Gib etwas Speicherplatz frei. Automatische Sicherungen werden erneut versucht.
           *[other] Die Sicherung braucht etwa { $needed }. Gib etwas Speicherplatz frei. Automatische Sicherungen werden erneut versucht.
        }
       *[other] { $needed ->
            [missing] Freier Platz: { $free }. Gib etwas Speicherplatz frei. Automatische Sicherungen werden erneut versucht.
           *[other] Freier Platz: { $free }. Die Sicherung braucht etwa { $needed }. Gib etwas Speicherplatz frei. Automatische Sicherungen werden erneut versucht.
        }
    }

not_enrolled = { $computer ->
        [here] Dieser Computer gehört nicht zu der angeforderten Sicherung.
        [unnamed] Der betreffende Computer gehört nicht zu der angeforderten Sicherung.
       *[other] { $computer } gehört nicht zu der angeforderten Sicherung.
    }
    .help = Prüfe, welches Konto und welchen Computer du ausgewählt hast.

not_in_backup = { $computer ->
        [here] Dieser Computer wurde aus deinen Sicherungen entfernt.
        [unnamed] Der betreffende Computer wurde aus deinen Sicherungen entfernt.
       *[other] { $computer } wurde aus deinen Sicherungen entfernt.
    }

object_corrupt = Ein Teil der Sicherung ist beschädigt oder stimmt nicht mit den erwarteten Daten überein.
    .short = Teil der Sicherung beschädigt oder abweichend
    .help = Lösche die Originale nicht und versuche es mit einem anderen Wiederherstellungspunkt.

objects_unavailable = Ein Teil der Daten, die für diese Sicherung nötig sind, ist nicht verfügbar.
    .short = Einige Sicherungsdaten nicht verfügbar
    .help = Lösche die Originaldateien nicht und versuche es mit einem anderen Wiederherstellungspunkt.

operator_carrier_required = Nur eine vertrauenswürdige App kann diese Anfrage stellen.

operator_declined = Die Anfrage wurde nicht genehmigt.

operator_presence_unavailable = Der Computer konnte nicht überprüfen, ob du es bist.
    .help = Prüfe, ob du die Anfrage zur Identitätsprüfung auf dem Computer beantworten kannst.

publish_cloud_not_configured = { $computer ->
        [here] Dieser Computer ist nicht für Sicherungen in der Cloud eingerichtet.
        [unnamed] Der betreffende Computer ist nicht für Sicherungen in der Cloud eingerichtet.
       *[other] { $computer } ist nicht für Sicherungen in der Cloud eingerichtet.
    }

publish_cloud_purged = { $computer ->
        [here] Die Sicherungen in der Cloud wurden gelöscht. Dieser Computer kann ihnen nichts hinzufügen.
        [unnamed] Die Sicherungen in der Cloud wurden gelöscht. Der betreffende Computer kann ihnen nichts hinzufügen.
       *[other] Die Sicherungen in der Cloud wurden gelöscht. { $computer } kann ihnen nichts hinzufügen.
    }
    .short = Cloud-Sicherungen gelöscht, keine Ergänzungen möglich
    .help = Lösche deine Originaldateien nicht und richte die Sicherung neu ein.

publish_device_not_enrolled = { $computer ->
        [here] Dieser Computer steht nicht mehr auf der Liste für Sicherungen in der Cloud.
        [unnamed] Der betreffende Computer steht nicht mehr auf der Liste für Sicherungen in der Cloud.
       *[other] { $computer } steht nicht mehr auf der Liste für Sicherungen in der Cloud.
    }

publish_stale = { $computer ->
        [here] { $last_upload ->
            [missing] Dieser Computer hat keine aktuelle Sicherung in der Cloud bestätigt. Neuere Änderungen könnten nur auf diesem Computer liegen.
           *[other] Dieser Computer hat keine aktuelle Sicherung in der Cloud bestätigt. Neuere Änderungen könnten nur auf diesem Computer liegen. Letzter bestätigter vollständiger Upload: { $last_upload }.
        }
        [unnamed] { $last_upload ->
            [missing] Der betreffende Computer hat keine aktuelle Sicherung in der Cloud bestätigt. Neuere Änderungen könnten nur dort liegen.
           *[other] Der betreffende Computer hat keine aktuelle Sicherung in der Cloud bestätigt. Neuere Änderungen könnten nur dort liegen. Letzter bestätigter vollständiger Upload: { $last_upload }.
        }
       *[other] { $last_upload ->
            [missing] { $computer } hat keine aktuelle Sicherung in der Cloud bestätigt. Neuere Änderungen könnten nur dort liegen.
           *[other] { $computer } hat keine aktuelle Sicherung in der Cloud bestätigt. Neuere Änderungen könnten nur dort liegen. Letzter bestätigter vollständiger Upload: { $last_upload }.
        }
    }
    .short = Keine aktuelle Cloud-Sicherung bestätigt
    .help = Prüfe die Verbindung, pausierte Uploads und freien Platz im Cloud-Speicher.

publish_storage_ceiling_exceeded = Der Upload würde dein Cloud-Speicherlimit überschreiten. Diese neue Sicherung liegt nicht in der Cloud.
    .short = Nicht hochgeladen: Cloud-Speicherlimit
    .help = { $computer ->
        [here] Erhöhe das Limit oder gib Platz im Cloud-Speicher frei. Lösche die Dateien auf diesem Computer nicht.
        [unnamed] Erhöhe das Limit oder gib Platz im Cloud-Speicher frei. Lösche die Dateien auf dem betreffenden Computer nicht.
       *[other] Erhöhe das Limit oder gib Platz im Cloud-Speicher frei. Lösche die Dateien auf { $computer } nicht.
    }

quota_above_account_limit = { $maximum ->
        [missing] Das neue Speicherlimit liegt über dem aktuellen Höchstwert pro Konto.
       *[other] Pro Konto sind derzeit höchstens { $maximum } Speicherplatz erlaubt. Das neue Speicherlimit liegt darüber.
    }
    .help = Wähle ein niedrigeres Limit. Wenn du mehr brauchst, schreib an help@cortexkit.io.

quota_below_used = Das neue Speicherlimit liegt unter dem bereits belegten Speicherplatz.

recovery_lock_wrong = Der Eintrag für deinen Wiederherstellungsschlüssel in der Cloud-Sicherung stammt nicht von dir. Vielleicht hat jemand die Kontrolle über einen deiner Computer.
    .help = Prüfe die Computer in deiner Sicherung und entferne jeden, den du nicht kennst.

recovery_key_none = Dieser Computer hat keinen Wiederherstellungsschlüssel. Geht der Computer verloren, lassen sich seine Anmeldungen und gespeicherten Schlüssel nicht aus der Sicherung wiederherstellen.
    .help = Hol dir deinen Wiederherstellungsschlüssel von einem anderen Computer oder gib ihn hier ein.

recovery_key_wrong = Der Wiederherstellungsschlüssel konnte diese Sicherung nicht öffnen.
    .help = Prüfe, ob der Schlüssel zu dieser Sicherung gehört.

restore_database_check_problem = Eine Datenbank war beschädigt oder ließ sich nicht prüfen.
    .help = Lösche das Original nicht und prüfe das Ergebnis der Wiederherstellung.

restore_database_damaged_as_is = { $module ->
        [missing] Eine Datenbank wurde so wiederhergestellt, wie sie war. Sie war schon beschädigt, als sie gesichert wurde.
       *[other] Die Datenbank von „{ $module }“ wurde so wiederhergestellt, wie sie war. Sie war schon beschädigt, als sie gesichert wurde.
    }
    .short = Beschädigte Datenbank unverändert wiederhergestellt
    .help = Lösche keine anderen Kopien, bis du die wiederhergestellten Daten geprüft hast.

restore_database_unchecked = { $module ->
        [missing] Eine Datenbank wurde nicht wiederhergestellt. Sie ließ sich nicht auf Schäden prüfen.
       *[other] Die Datenbank von „{ $module }“ wurde nicht wiederhergestellt. Sie ließ sich nicht auf Schäden prüfen.
    }
    .short = Ungeprüfte Datenbank nicht wiederhergestellt
    .help = Lösche das Original nicht und prüfe einen anderen Wiederherstellungspunkt.

restore_database_unchecked_as_is = { $module ->
        [missing] Eine Datenbank wurde wiederhergestellt, ließ sich aber nicht auf Schäden prüfen.
       *[other] Die Datenbank von „{ $module }“ wurde wiederhergestellt, ließ sich aber nicht auf Schäden prüfen.
    }
    .short = Ungeprüfte Datenbank wurde wiederhergestellt
    .help = Prüfe die wiederhergestellten Daten, bevor du andere Kopien löschst.

restore_failed = Die Wiederherstellung ist fehlgeschlagen. Einige Dateien könnten bereits am Ziel liegen.
    .short = Wiederherstellung fehlgeschlagen, Dateien könnten schon am Ziel sein
    .help = Prüfe das Ziel, bevor du es erneut versuchst. Lösche weder die Originaldateien noch wiederhergestellte Kopien.

restore_from_another_machine = Diese Sicherung wurde auf einem anderen Computer erstellt.

restore_installing = Bei der Wiederherstellung werden bereits Dateien am Ziel abgelegt. Sie lässt sich nicht mehr abbrechen.
    .short = Dateien werden abgelegt, Abbruch nicht mehr möglich
    .help = Warte mit der Prüfung der Dateien, bis die Wiederherstellung fertig ist.

restore_journal_failed = Der Computer konnte nicht speichern, welche Schritte der Wiederherstellung fertig waren.
    .short = Fertige Wiederherstellungsschritte nicht aufgezeichnet
    .help = Prüfe das Ziel. Lösche weder alte noch neue Kopien, bis du weißt, welche Dateien vollständig sind.

restore_origin_unknown = Es ließ sich nicht feststellen, auf welchem Computer diese Sicherung erstellt wurde.
    .short = Computer, von dem die Sicherung stammt, unbekannt

restore_paths_unmatched = Von deiner Auswahl ist in dieser Sicherung nichts zu finden.
    .help = Prüfe das Datum der Sicherung und wähle die Dateien erneut aus.

restore_pin_failed = Der Computer konnte diese Sicherung nicht für die Wiederherstellung verfügbar halten.
    .short = Sicherung für Wiederherstellung nicht verfügbar gehalten
    .help = Prüfe, ob der Wiederherstellungspunkt noch existiert und die Cloud erreichbar ist.

restore_plan_changed = Die Dateien stimmen nicht mehr mit der Vorschau der Wiederherstellung überein.
    .help = Sieh dir die Änderungen noch einmal an.

restore_point_changed = Der ausgewählte Wiederherstellungspunkt hat sich geändert.
    .help = Prüfe die aktuelle Liste, bevor du erneut wählst.

restore_point_deleted = Dieser Wiederherstellungspunkt wurde gelöscht.
    .help = Wähle einen anderen Wiederherstellungspunkt.

restore_point_holds_last_copy = Dieser Wiederherstellungspunkt schützt die letzte Sicherung einiger Daten.
    .short = Wiederherstellungspunkt schützt eine letzte Sicherung
    .help = Prüfe, welche Kopien er schützt, bevor du entscheidest, was du löschst.

restore_point_in_use = Dieser Wiederherstellungspunkt wird gerade verwendet.
    .help = Warte, bis die andere Aufgabe fertig ist.

restore_point_is_newest = Der neueste Wiederherstellungspunkt ist vor dem Löschen geschützt.

restore_prepared_content_changed = Die für die Wiederherstellung bereitgelegten Dateien haben sich noch vor dem Ablegen am Ziel geändert.
    .short = Dateien vor dem Ablegen am Ziel geändert
    .help = Prüfe das Ziel, bevor du eine neue Wiederherstellung startest.

restore_prepared_expectation_missing = Dem Computer fehlen Angaben, um die für die Wiederherstellung bereitgelegten Dateien zu prüfen.
    .short = Angaben zum Prüfen der Wiederherstellungsdateien fehlen
    .help = Lösche die Originale nicht und wähle den Wiederherstellungspunkt erneut aus.

restore_recovery_pending = Der Computer kann eine frühere Wiederherstellung nicht sicher abschließen oder rückgängig machen.
    .short = Frühere Wiederherstellung nicht sicher abschließbar oder rückgängig zu machen
    .help = Lösche keine der Kopien. Prüfe die Dateien aus der früheren Wiederherstellung, bevor du etwas ersetzt.

restore_target_unsafe = Am ausgewählten Ziel ist eine sichere Wiederherstellung nicht möglich.
    .help = Wähle einen anderen Ordner.

restored_database_damaged = { $module ->
        [missing] Eine Datenbank wurde nicht wiederhergestellt. Sie war schon beschädigt, als sie gesichert wurde.
       *[other] Die Datenbank von „{ $module }“ wurde nicht wiederhergestellt. Sie war schon beschädigt, als sie gesichert wurde.
    }
    .short = Beschädigte Datenbank nicht wiederhergestellt
    .help = Lösche das Original nicht und versuche es mit einem anderen Wiederherstellungspunkt.

store_damaged = Die Datenbank von „Sichern und Wiederherstellen“ ist beschädigt. Neue Sicherungen werden deshalb nicht erstellt oder können fehlschlagen. Sicherungen, die schon in der Cloud liegen, sind nicht betroffen.
    .short = Datenbank der Sicherung beschädigt
    .help = Sie lässt sich reparieren.

target_in_use = Ein anderes Programm verwendet das Ziel der Wiederherstellung.
    .help = Schließe das Programm oder wähle einen anderen Ordner.

target_unsupported_reparse_point = Das Ziel der Wiederherstellung enthält eine Verknüpfung, die sich nicht sicher verwenden lässt.
    .short = Verknüpfung am Ziel nicht sicher nutzbar
    .help = Wähle einen Ordner ohne Verknüpfungen.

unknown_job = Der Computer findet keinen Eintrag zu dieser Aufgabe.

update_required = Um fortzufahren, ist ein Update nötig.
    .help = Suche nach Updates.

upload_paused_by_person = Der Upload wurde angehalten, weil Sicherungen pausiert wurden.
    .help = Setze die Sicherungen fort oder warte, bis die Pause endet.

upload_stepped_aside = Der Upload wurde vorübergehend angehalten. Vorhandene Sicherungen in der Cloud werden dadurch nicht gelöscht.
    .short = Upload vorübergehend angehalten
    .help = Prüfe, ob Uploads pausiert sind oder das Netz möglicherweise nach Datenmenge abrechnet. Der Upload kann weiterlaufen, wenn der Grund für den Stopp wegfällt.

upload_yielded = Der Upload pausiert, damit eine andere Anfrage fertig werden kann.
    .help = Der Upload wird automatisch fortgesetzt.

waiting_backup_not_uploaded = { $computer ->
        [here] Eine frühere Sicherung wartet auf diesem Computer. Die Projektsicherung kann erst weitergehen, wenn sie hochgeladen wurde.
        [unnamed] Eine frühere Sicherung wartet auf dem betreffenden Computer. Die Projektsicherung kann erst weitergehen, wenn sie hochgeladen wurde.
       *[other] Eine frühere Sicherung wartet auf { $computer }. Die Projektsicherung kann erst weitergehen, wenn sie hochgeladen wurde.
    }
    .short = Frühere Sicherung muss zuerst hochgeladen werden
    .help = Prüfe, was den früheren Upload aufhält.
