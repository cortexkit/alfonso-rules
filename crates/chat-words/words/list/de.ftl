unreadable_part = Dieser Teil des Chats kann nicht gelesen werden.
unsupported_part = Diese Version von Alfonso kann das nicht anzeigen.
failed_no_reply = Fehlgeschlagen, keine Antwort
# A divider where another AI model starts replying, not an instruction. $model is its unchanged name.
model_changed = Jetzt { $model }
stopped_without_part = Gestoppt. Das Modell hat diesen Teil der Antwort nicht bekommen.
stands_still = Neue Nachrichten kommen gerade nicht an. Die App versucht es weiter.
cannot_reach_views = „{ -chat-views }“ ist gerade nicht erreichbar.
views_not_running = „{ -chat-views }“ läuft gerade nicht.
computer_restoring = Gerade wird { $computer } wiederhergestellt. Danach kannst du weiterschreiben.
update_computer = Aktualisiere { -cortexkit } auf { $computer }, um diesen Chat zu lesen.
moved = Dieser Fonso ist jetzt auf einem anderen Computer, und diese App kann seinen Chat dort noch nicht lesen.
backup_restoring = Dieser Chat wird gerade aus der Sicherung wiederhergestellt.
program_not_running = „{ $program }“ läuft gerade nicht. Der Chat geht weiter, wenn das Programm wieder läuft.
older_need_update = { $computer ->
     [here] Für ältere Nachrichten ist eine neuere Version von { -cortexkit } nötig. Aktualisiere { -cortexkit } auf diesem Computer, um sie zu lesen.
     [unnamed] Für ältere Nachrichten ist eine neuere Version von { -cortexkit } nötig. Aktualisiere { -cortexkit } auf dem Computer, um sie zu lesen.
    *[other] Für ältere Nachrichten ist eine neuere Version von { -cortexkit } nötig. Aktualisiere { -cortexkit } auf { $computer }, um sie zu lesen.
}
older_unavailable = Ältere Nachrichten können gerade nicht angezeigt werden.
chat_needs_update = { $computer ->
     [here] Für diesen Chat ist eine neuere Version von { -cortexkit } nötig. Aktualisiere { -cortexkit } auf diesem Computer, um ihn zu lesen.
     [unnamed] Für diesen Chat ist eine neuere Version von { -cortexkit } nötig. Aktualisiere { -cortexkit } auf dem Computer, um ihn zu lesen.
    *[other] Für diesen Chat ist eine neuere Version von { -cortexkit } nötig. Aktualisiere { -cortexkit } auf { $computer }, um ihn zu lesen.
}

send_sending = Wird gesendet…
send_queued = Wartet: wird gesendet, wenn { $recipient } mit dieser Antwort fertig ist
send_unconfirmed = Vielleicht nicht angekommen
send_failed = Konnte nicht gesendet werden
withdraw_asking = Wird zurückgeholt…
withdraw_checking = Es wird geprüft, ob die Nachricht zurückgeholt wurde…
withdraw_delivered = Zu spät: Die Nachricht wurde schon zugestellt.
withdraw_removed = Zurückgeholt
withdraw_unsupported = In diesem Chat kann die Nachricht nicht zurückgeholt werden.
withdraw_unavailable = Die Nachricht wartet noch. Versuch es noch einmal.
withdraw_not_saved = Die Änderung konnte nicht gespeichert werden. Die Nachricht wartet noch.
edit_message = Bearbeiten
delete_message = Löschen
resend_message = Erneut senden
not_deleted = Nicht gelöscht: { $reason }

program_switched_off = Das Programm für diesen Chat wurde ausgeschaltet.
account_limited = Die Modellkonten dieses Fonsos hatten ihr Limit erreicht, als er an der Reihe war.
no_chosen_account = Für diesen Fonso konnte kein Modellkonto ausgewählt werden, als er an der Reihe war.
account_busy = Das Modellkonto dieses Fonsos war durch andere Antworten ausgelastet, als er an der Reihe war.
no_allowed_account = Es gibt kein Modellkonto, das dieser Fonso verwenden darf.
not_checked = Ein Teil von { -cortexkit } konnte deine Nachricht nicht prüfen.
vault_unreachable = Der „{ -credential-vault }“ auf dem Computer des Fonsos war nicht erreichbar.
attachment_unreadable = Das Agentenprogramm des Fonsos kann eine Datei in dieser Nachricht nicht lesen.
host_setup = Das Agentenprogramm des Fonsos ist nicht richtig eingerichtet.
host_version = Die Version des Agentenprogramms, in dem der Fonso läuft, wird nicht unterstützt.
host_policy = Eine Regel im Agentenprogramm des Fonsos erlaubt diese Nachricht nicht.
host_handover = Das Agentenprogramm dieses Fonsos war nicht rechtzeitig wieder da.
runner_restarting = Dieser Fonso wurde gerade neu gestartet und war nicht rechtzeitig wieder da.
session_moving = Dieser Fonso wurde noch verschoben oder wechselte gerade das Programm.
message_withdrawn = Die Nachricht wurde zurückgeholt, bevor sie bei diesem Fonso ankam.
message_superseded = Eine andere Nachricht hat diese ersetzt.
message_expired = Die Nachricht hat zu lange auf die Zustellung gewartet.
steering_expired = Die Antwort, für die diese Nachricht bestimmt war, war vorher zu Ende.
session_ended = Der Chat war zu Ende, bevor die Nachricht zugestellt wurde.
file_gone = Eine Datei aus dieser Nachricht ist nicht mehr da.

from_your_call = Aus deinem Anruf
said_on_call = In einem Anruf gesagt
on_ask = Zu einer Frage
form_answered = { $total ->
    [one] { NUMBER($answered) } von { NUMBER($total) } Frage beantwortet
   *[other] { NUMBER($answered) } von { NUMBER($total) } Fragen beantwortet
}
ask_name_missing = Eine Frage
ask_filed = Gefragt
ask_part_count = { $count ->
    [one] { NUMBER($count) } Frage
   *[other] { NUMBER($count) } Fragen
}
another_session = Ein anderer Chat
ask_not_filed = Nicht erfasst
sender_unknown = Unbekannt
mail_arrived = { $count ->
    [one] { NUMBER($count) } neue E-Mail an { $address }
    *[other] { NUMBER($count) } neue E-Mails an { $address }
}

room_posts = { $count ->
    [one] { NUMBER($count) } Nachricht
   *[other] { NUMBER($count) } Nachrichten
}
ask_no_answer = Keine Antwort
ask_default_applied = Die Standardantwort wurde verwendet.

elapsed_so_far = bisher { $duration }
command_printed = Ausgabe: „{ $output }“
watch_matched = Erwartete Ausgabe da
still_running = Läuft noch
command_ended = Beendet
notice_sent = Hat einen Hinweis gesendet
command_exit = Exit-Code { $code }
file_size_bytes = { $number } B
file_size_kilobytes = { $number } KB
file_size_megabytes = { $number } MB
worker_running = Läuft
worker_pending = Steht noch aus
worker_failed = Fehlgeschlagen
worker_stopped = Gestoppt
