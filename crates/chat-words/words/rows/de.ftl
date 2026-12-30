copy_card = Kopieren
approval_closed = Diese Anfrage wartet nicht mehr auf eine Antwort.
ask_unavailable = Die Frage kann nicht geöffnet werden.
mark_message = Nachricht
mark_rooms = Räume
mark_worker = Ergebnis eingegangen
mark_worker_asks = Hilfsagent fragt
mark_sidekick = Sidekick
mark_approval = Genehmigung
mark_automation = Automatisierung
mark_ask = Frage an dich
mark_command = Befehl
mark_notice = Hinweis
mark_mail = Neue E-Mail
delivery_woken = { $clock ->
    [missing] Geweckt
   *[other] Geweckt: { $clock }
}
delivery_arrived = { $clock ->
    [missing] Angekommen
   *[other] Angekommen: { $clock }
}
delivery_with_result = { $clock ->
    [missing] Mit einem Ergebnis angekommen
   *[other] Mit einem Ergebnis angekommen: { $clock }
}
event_asked = Gefragt: { $clock }
event_posted = Geschrieben: { $clock }
event_delivered = Geliefert: { $clock }
event_answered = Geantwortet: { $clock }
event_requested = Angefragt: { $clock }
event_sent = Gesendet: { $clock }
message_changed_by = Geändert durch: { $modules }
notice_excerpt = Das ist der Anfang des Hinweises. Mehr davon steht nicht im Chat.
notice_others = { $count ->
    [one] Das kam zusammen mit { $count } weiteren Eintrag an. Beides wird angezeigt.
   *[other] Das kam zusammen mit { $count } weiteren Einträgen an. Alles wird angezeigt.
}
command_running = { $time ->
    [missing] Läuft noch
   *[other] Läuft noch, bisher { $time }
}
command_watch_matched = { $time ->
    [missing] Erwartete Ausgabe da · Läuft noch
   *[other] Erwartete Ausgabe da · Läuft noch, bisher { $time }
}
command_killed = { $time ->
    [missing] Zwangsweise beendet
   *[other] Nach { $time } zwangsweise beendet
}
command_timed_out = { $time ->
    [missing] Wegen Zeitlimit beendet
   *[other] Nach { $time } wegen Zeitlimit beendet
}
command_failed = { $time ->
    [missing] Fehlgeschlagen
   *[other] Fehlgeschlagen · Dauer: { $time }
}
command_ended = { $time ->
    [missing] Beendet
   *[other] Beendet · Dauer: { $time }
}
command_exit = { $time ->
    [missing] Exit-Code { $code }
   *[other] Exit-Code { $code } · Dauer: { $time }
}
command_output_cut = Gespeichert ist nur das Ende der Ausgabe.
woke_line = { $agent } geweckt: { $clock }
call_stopped = Gestoppt
call_refused = Abgelehnt
call_not_run = Nicht ausgeführt
call_no_answer = Keine Antwort
call_failed = Fehlgeschlagen
thinking = Denkt nach
writing = Schreibt
working = Arbeitet
stretch_more = und { NUMBER($count) } mehr
ask_present_person = Frage an dich
ask_past_person = Hat dich gefragt
ask_stub_person = Hat dich gefragt: { $question }
ask_stub_fonso = { $recipient ->
    [missing] Hat einen anderen Fonso gefragt: { $question }
   *[other] Hat { $recipient } gefragt: { $question }
}
stretch_arrived = { NUMBER($count) } angekommen
stretch_thought = Nachgedacht
