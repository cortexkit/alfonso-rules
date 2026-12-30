stop_title = Konnte nicht gesendet werden

stop_not_reached = Nicht bei { $recipient } angekommen

stop_not_reached_sender_unknown = Nicht im Chat angekommen

stop_not_reached_room = { $room ->
     [missing] Nicht im Raum angekommen
    *[other] Nicht in { $room } angekommen
}

stop_maybe = Vielleicht nicht angekommen

stop_maybe_text = { $computer ->
     [here] Dieser Computer hat die Nachricht vielleicht schon. Sobald der Computer den Empfang bestätigt, verschwindet sie hier.
     [unnamed] Der Computer hat die Nachricht vielleicht schon. Sobald der Computer den Empfang bestätigt, verschwindet sie hier.
    *[other] { $computer } hat die Nachricht vielleicht schon. Sobald der Computer den Empfang bestätigt, verschwindet sie hier.
}

stop_busy_account = Das Konto des Fonsos war durch andere Antworten ausgelastet.

stop_no_account_now = Kein Konto konnte diese Nachricht annehmen.

stop_busy = { $computer ->
     [here] Ein Dienst auf diesem Computer startete gerade oder war beschäftigt.
     [unnamed] Ein Dienst auf dem Computer startete gerade oder war beschäftigt.
    *[other] Ein Dienst auf { $computer } startete gerade oder war beschäftigt.
}

stop_models_unchecked = { $computer ->
     [here] Dieser Computer konnte die Liste der KI-Modelle nicht prüfen.
     [unnamed] Der Computer konnte die Liste der KI-Modelle nicht prüfen.
    *[other] { $computer } konnte die Liste der KI-Modelle nicht prüfen.
}

stop_models_changed = Die Liste der KI-Modelle hat sich geändert, bevor diese Nachricht gesendet wurde.

stop_until = { $reason } Erneut senden erst nach: { $time }.

stop_taken_back = Zurückgeholt

stop_taken_back_text = Die Nachricht kommt nicht bei { $recipient } an. Der Text und die Dateien sind noch hier.

stop_too_long = { WORDS($device, -this-device-first) } konnte die Nachricht eine Woche lang nicht senden und versucht es nicht mehr. Du kannst sie noch einmal senden.

stop_moved = { $recipient } wurde auf einen anderen Computer verschoben, den { WORDS($device, -this-device) } nicht erreicht.

stop_not_there = { $computer ->
     [here] { $recipient } ist nicht mehr auf diesem Computer.
     [unnamed] { $recipient } ist nicht mehr auf dem Computer.
    *[other] { $recipient } ist nicht mehr auf { $computer }.
}

stop_not_paired = Computer nicht mehr gekoppelt

stop_not_paired_text = { $device ->
     [android_phone] Diese Nachricht war für einen Computer, der nicht mehr mit diesem Telefon gekoppelt ist. Bearbeite sie, um sie noch einmal zu senden, oder lösche sie.
     [iphone] Diese Nachricht war für einen Computer, der nicht mehr mit diesem iPhone gekoppelt ist. Bearbeite sie, um sie noch einmal zu senden, oder lösche sie.
     [ipad] Diese Nachricht war für einen Computer, der nicht mehr mit diesem iPad gekoppelt ist. Bearbeite sie, um sie noch einmal zu senden, oder lösche sie.
    *[computer] Diese Nachricht war für einen Computer, der nicht mehr mit diesem Computer gekoppelt ist. Bearbeite sie, um sie noch einmal zu senden, oder lösche sie.
}

stop_not_running = { $recipient } läuft nicht mehr.

stop_paused = { $recipient } ist pausiert.

stop_spending_placement_changed = Die Prüfung der Kosten galt für einen anderen Schlüssel oder Betrag. Sende die Nachricht noch einmal, um die aktuellen Kosten zu prüfen.

stop_spend_check_unavailable = Deine Ausgaben konnten nicht geprüft werden, deshalb wurde die Nachricht nicht gesendet.

stop_no_program = { $program ->
     [missing] { $computer ->
             [here] Auf diesem Computer fehlt das Programm für diesen Chat. Installiere es und sende die Nachricht dann noch einmal.
             [unnamed] Auf dem Computer fehlt das Programm für diesen Chat. Installiere es und sende die Nachricht dann noch einmal.
            *[other] Auf { $computer } fehlt das Programm für diesen Chat. Installiere es und sende die Nachricht dann noch einmal.
        }
    *[other] { $computer ->
             [here] Auf diesem Computer fehlt { $program }. Installiere es und sende die Nachricht dann noch einmal.
             [unnamed] Auf dem Computer fehlt { $program }. Installiere es und sende die Nachricht dann noch einmal.
            *[other] Auf { $computer } fehlt { $program }. Installiere es und sende die Nachricht dann noch einmal.
        }
}

stop_program_switched_off = { $program ->
     [missing] { $computer ->
             [here] Auf diesem Computer ist das Programm für diesen Chat ausgeschaltet. Schalte es ein und sende die Nachricht dann noch einmal.
             [unnamed] Auf dem Computer ist das Programm für diesen Chat ausgeschaltet. Schalte es ein und sende die Nachricht dann noch einmal.
            *[other] Auf { $computer } ist das Programm für diesen Chat ausgeschaltet. Schalte es ein und sende die Nachricht dann noch einmal.
        }
    *[other] { $computer ->
             [here] Auf diesem Computer ist { $program } ausgeschaltet. Schalte es ein und sende die Nachricht dann noch einmal.
             [unnamed] Auf dem Computer ist { $program } ausgeschaltet. Schalte es ein und sende die Nachricht dann noch einmal.
            *[other] Auf { $computer } ist { $program } ausgeschaltet. Schalte es ein und sende die Nachricht dann noch einmal.
        }
}

stop_program_broken = { $program ->
     [missing] { $computer ->
             [here] Auf diesem Computer läuft das Programm für diesen Chat nicht. Repariere es und sende die Nachricht dann noch einmal.
             [unnamed] Auf dem Computer läuft das Programm für diesen Chat nicht. Repariere es und sende die Nachricht dann noch einmal.
            *[other] Auf { $computer } läuft das Programm für diesen Chat nicht. Repariere es und sende die Nachricht dann noch einmal.
        }
    *[other] { $computer ->
             [here] Auf diesem Computer läuft { $program } nicht. Repariere es und sende die Nachricht dann noch einmal.
             [unnamed] Auf dem Computer läuft { $program } nicht. Repariere es und sende die Nachricht dann noch einmal.
            *[other] Auf { $computer } läuft { $program } nicht. Repariere es und sende die Nachricht dann noch einmal.
        }
}

stop_no_folder = { $path ->
     [missing] Den Ordner dieses Chats gibt es nicht mehr. Stell ihn wieder her und sende dann noch einmal.
    *[other] Dieser Chat arbeitet im Ordner { $path }, und den gibt es nicht mehr. Stell ihn wieder her und sende dann noch einmal.
}

stop_vault = { $computer ->
     [here] Der „{ -credential-vault }“ auf diesem Computer war nicht rechtzeitig erreichbar.
     [unnamed] Der „{ -credential-vault }“ auf dem Computer war nicht rechtzeitig erreichbar.
    *[other] Der „{ -credential-vault }“ auf { $computer } war nicht rechtzeitig erreichbar.
}

stop_restarted = { $recipient } wurde gerade neu gestartet und war nicht rechtzeitig zurück.

stop_host_file = Das Agentenprogramm des Fonsos kann eine Datei in dieser Nachricht nicht lesen.

stop_host_setup = Das Agentenprogramm des Fonsos ist nicht richtig eingerichtet.

stop_host_version = Die Version des Agentenprogramms, in dem der Fonso läuft, wird nicht unterstützt.

stop_host_policy = Eine Regel im Agentenprogramm des Fonsos erlaubt diese Nachricht nicht.

stop_host_other = Das Agentenprogramm, in dem { $recipient } läuft, hat die Nachricht abgelehnt.

stop_archived = { $recipient } ist archiviert.

stop_released = Dieser Chat endet. Er nimmt keine neuen Nachrichten mehr an.

stop_released_at = Dieser Chat endet und nimmt keine neuen Nachrichten an. Löschung: { $time }.

stop_not_allowed = { $computer ->
     [here] Dieser Computer erlaubt Alfonso nicht, Nachrichten an diesen Fonso zu senden.
     [unnamed] { $device ->
             [android_phone] Der Computer erlaubt diesem Telefon nicht, Nachrichten an diesen Fonso zu senden.
             [iphone] Der Computer erlaubt diesem iPhone nicht, Nachrichten an diesen Fonso zu senden.
             [ipad] Der Computer erlaubt diesem iPad nicht, Nachrichten an diesen Fonso zu senden.
            *[computer] Der andere Computer erlaubt diesem Computer nicht, Nachrichten an diesen Fonso zu senden.
        }
    *[other] { $device ->
             [android_phone] { $computer } erlaubt diesem Telefon nicht, Nachrichten an diesen Fonso zu senden.
             [iphone] { $computer } erlaubt diesem iPhone nicht, Nachrichten an diesen Fonso zu senden.
             [ipad] { $computer } erlaubt diesem iPad nicht, Nachrichten an diesen Fonso zu senden.
            *[computer] { $computer } erlaubt diesem Computer nicht, Nachrichten an diesen Fonso zu senden.
        }
}

stop_not_allowed_room = Dafür hast du hier keine Berechtigung.

stop_runner = Das Agentenprogramm dieses Fonsos hat die Nachricht abgelehnt.

stop_invalid = { $computer ->
     [here] Dieser Computer konnte den Text oder die Anhänge dieser Nachricht nicht annehmen.
     [unnamed] Der Computer konnte den Text oder die Anhänge dieser Nachricht nicht annehmen.
    *[other] { $computer } konnte den Text oder die Anhänge dieser Nachricht nicht annehmen.
}

stop_too_large = Nachricht zu groß

stop_too_large_text = Diese Nachricht ist zu groß zum Senden. Kürze sie oder entferne einen Anhang.

message_too_long = { $computer ->
     [here] Zu lang: { $size }. Auf diesem Computer liegt das Limit bei { $most }. Speichere den Text in einer Datei und hänge sie an.
     [unnamed] Zu lang: { $size }. Auf dem Computer liegt das Limit bei { $most }. Speichere den Text in einer Datei und hänge sie an.
    *[other] Zu lang: { $size }. Auf { $computer } liegt das Limit bei { $most }. Speichere den Text in einer Datei und hänge sie an.
}

stop_conflict = { $computer ->
     [here] Dieser Computer hat diese Nachricht abgelehnt, weil sie dort schon mit anderem Text oder anderen Anhängen liegt. Bearbeite sie, um sie als neue Nachricht zu senden.
     [unnamed] Der Computer hat diese Nachricht abgelehnt, weil sie dort schon mit anderem Text oder anderen Anhängen liegt. Bearbeite sie, um sie als neue Nachricht zu senden.
    *[other] { $computer } hat diese Nachricht abgelehnt, weil sie dort schon mit anderem Text oder anderen Anhängen liegt. Bearbeite sie, um sie als neue Nachricht zu senden.
}

stop_files = Anhang nicht angenommen

stop_files_text = { $computer ->
     [here] Dieser Computer hat einen Anhang abgelehnt.
     [unnamed] Der Computer hat einen Anhang abgelehnt.
    *[other] { $computer } hat einen Anhang abgelehnt.
}

stop_file_too_large = Datei zu groß

stop_file_too_large_text = Ein Anhang ist zu groß.

stop_file_too_large_limit = { $computer ->
     [here] Dieser Computer nimmt Dateien bis { $size } an.
     [unnamed] Der Computer nimmt Dateien bis { $size } an.
    *[other] { $computer } nimmt Dateien bis { $size } an.
}

stop_file_no_space = { $computer ->
     [here] Dieser Computer hat zu wenig Platz für die Datei.
     [unnamed] Der Computer hat zu wenig Platz für die Datei.
    *[other] { $computer } hat zu wenig Platz für die Datei.
}

stop_file_not_taken = Das Modell kann diese Art von Datei nicht lesen, und der Chat hat keinen Projektordner dafür.

stop_file_damaged = Die Datei ist mehrmals beschädigt angekommen. Füge sie noch einmal hinzu, bevor du sendest.

stop_file_lost = { $computer ->
     [here] Dieser Computer hatte die Datei nicht mehr, als die Nachricht ankam. Sende die Nachricht noch einmal.
     [unnamed] Der Computer hatte die Datei nicht mehr, als die Nachricht ankam. Sende die Nachricht noch einmal.
    *[other] { $computer } hatte die Datei nicht mehr, als die Nachricht ankam. Sende die Nachricht noch einmal.
}

stop_file_not_permitted = { $computer ->
     [here] Dieser Computer darf im Ordner des Projekts keine Dateien speichern. Erlaube es zuerst für dieses Projekt.
     [unnamed] Der Computer darf im Ordner des Projekts keine Dateien speichern. Erlaube es zuerst für dieses Projekt.
    *[other] { $computer } darf im Ordner des Projekts keine Dateien speichern. Erlaube es zuerst für dieses Projekt.
}

stop_file_folder_changed = Das Projekt hat jetzt einen anderen Ordner. Füge die Datei noch einmal hinzu, bevor du sendest.

stop_file_folder_unsafe = { $computer ->
     [here] Dieser Computer speichert im Ordner des Projekts keine Dateien, weil der Ordner nicht sicher ist.
     [unnamed] Der Computer speichert im Ordner des Projekts keine Dateien, weil der Ordner nicht sicher ist.
    *[other] { $computer } speichert im Ordner des Projekts keine Dateien, weil der Ordner nicht sicher ist.
}

stop_file_gone = Anhang verloren

stop_file_gone_text = { $device ->
     [android_phone] Die Datei ist nicht mehr auf diesem Telefon. Füge sie noch einmal hinzu, bevor du sendest.
     [iphone] Die Datei ist nicht mehr auf diesem iPhone. Füge sie noch einmal hinzu, bevor du sendest.
     [ipad] Die Datei ist nicht mehr auf diesem iPad. Füge sie noch einmal hinzu, bevor du sendest.
    *[computer] Die Datei ist nicht mehr auf diesem Computer. Füge sie noch einmal hinzu, bevor du sendest.
}

stop_too_many_files = Zu viele Dateien

stop_too_many_files_text = Die Nachricht enthält zu viele Fotos oder Dateien für dieses Modell. Entferne einige und sende die Nachricht noch einmal.

stop_files_too_large = Dateien zu groß

stop_files_too_large_text = Zusammen sind die Dateien zu groß. Entferne einige und sende die Nachricht noch einmal.

stop_files_too_large_limit = Zusammen dürfen die Dateien bis zu { $size } groß sein. Entferne einige und sende die Nachricht noch einmal.

stop_room_closed = { $room ->
     [missing] Der Raum wurde geschlossen.
    *[other] { $room } wurde geschlossen.
}

stop_not_in_room = { $room ->
     [missing] Du bist nicht mehr in diesem Raum.
    *[other] Du bist nicht mehr in { $room }.
}

stop_unknown = { $computer ->
     [here] Dieser Computer hat diese Nachricht abgelehnt.
     [unnamed] Der Computer hat diese Nachricht abgelehnt.
    *[other] { $computer } hat diese Nachricht abgelehnt.
}

stop_model_gone = { $model ->
     [missing] Das Modell dieses Fonsos ist nicht mehr verfügbar. Wähle ein anderes Modell und sende dann noch einmal.
    *[other] { $computer ->
             [here] { $model } ist auf diesem Computer nicht mehr verfügbar. Wähle ein anderes Modell und sende dann noch einmal.
             [unnamed] { $model } ist auf dem Computer nicht mehr verfügbar. Wähle ein anderes Modell und sende dann noch einmal.
            *[other] { $model } ist auf { $computer } nicht mehr verfügbar. Wähle ein anderes Modell und sende dann noch einmal.
        }
}

stop_model_no_sign_in = { $provider ->
     [missing] { $computer ->
             [here] Für das Modell dieses Fonsos gibt es keinen Schlüssel und keine Anmeldung mehr. Füge auf diesem Computer eins von beiden hinzu oder wähle ein anderes Modell. Sende dann noch einmal.
             [unnamed] Für das Modell dieses Fonsos gibt es keinen Schlüssel und keine Anmeldung mehr. Füge auf dem Computer eins von beiden hinzu oder wähle ein anderes Modell. Sende dann noch einmal.
            *[other] Für das Modell dieses Fonsos gibt es keinen Schlüssel und keine Anmeldung mehr. Füge auf { $computer } eins von beiden hinzu oder wähle ein anderes Modell. Sende dann noch einmal.
        }
    *[other] { $computer ->
             [here] Auf diesem Computer gibt es für { $provider } keinen Schlüssel und keine Anmeldung mehr. Füge hier eins von beiden hinzu oder wähle ein anderes Modell. Sende dann noch einmal.
             [unnamed] Auf dem Computer gibt es für { $provider } keinen Schlüssel und keine Anmeldung mehr. Füge dort eins von beiden hinzu oder wähle ein anderes Modell. Sende dann noch einmal.
            *[other] Auf { $computer } gibt es für { $provider } keinen Schlüssel und keine Anmeldung mehr. Füge dort eins von beiden hinzu oder wähle ein anderes Modell. Sende dann noch einmal.
        }
}
