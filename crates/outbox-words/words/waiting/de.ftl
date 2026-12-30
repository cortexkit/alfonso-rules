post_sending = Wird gesendet…

cant_reach = { $computer ->
     [here] Dieser Computer ist nicht erreichbar
     [unnamed] Der Computer ist nicht erreichbar
    *[other] { $computer } ist nicht erreichbar
}

post_cant_reach_text = { $computer ->
     [here] Alfonso erreicht einen Dienst auf diesem Computer nicht. Die App versucht es weiter.
     [unnamed] { $device ->
             [computer] Dieser Computer kann sich gerade nicht mit dem anderen Computer verbinden, versucht es aber weiter. Die Nachricht wird gesendet, sobald es klappt.
            *[other] { WORDS($device, -this-device-first) } kann sich gerade nicht mit dem Computer verbinden, versucht es aber weiter. Die Nachricht wird gesendet, sobald es klappt.
        }
    *[other] { WORDS($device, -this-device-first) } kann sich gerade nicht mit { $computer } verbinden, versucht es aber weiter. Die Nachricht wird gesendet, sobald es klappt.
}

post_offline = Keine Internetverbindung

post_offline_text = { WORDS($device, -this-device-first) } ist offline. Die Nachricht wird gesendet, sobald du wieder online bist.

post_not_ready = { $computer ->
     [here] Dieser Computer ist nicht bereit
     [unnamed] Der Computer ist nicht bereit
    *[other] { $computer } ist nicht bereit
}

post_not_ready_text = { $computer ->
     [here] Ein Dienst auf diesem Computer startet gerade oder ist beschäftigt. Die Nachricht wird gesendet, sobald er bereit ist.
     [unnamed] Ein Dienst auf dem Computer startet gerade oder ist beschäftigt. Die Nachricht wird gesendet, sobald er bereit ist.
    *[other] Ein Dienst auf { $computer } startet gerade oder ist beschäftigt. Die Nachricht wird gesendet, sobald er bereit ist.
}

post_sends_when_it_can = { $reason } Die Nachricht wird gesendet, sobald es geht.

post_computer_restored = { $computer ->
     [here] Dieser Computer wird gerade aus einer Sicherung wiederhergestellt
     [unnamed] Der Computer wird gerade aus einer Sicherung wiederhergestellt
    *[other] { $computer } wird gerade aus einer Sicherung wiederhergestellt
}

post_computer_restored_text = Deine Nachricht wird danach gesendet.

post_dropped = Noch keine Bestätigung

post_dropped_text = Vielleicht ist die Nachricht schon angekommen. { WORDS($device, -this-device-first) } versucht es weiter, und der Fonso bekommt sie nicht doppelt.

post_dropped_room = Vielleicht ist die Nachricht schon angekommen. { WORDS($device, -this-device-first) } versucht es weiter, und sie erscheint nicht doppelt.

post_waiting_fonso = Wartet auf den Fonso

post_place_text = { WORDS($device, -this-device-first) } stellt gerade fest, auf welchem Computer { $recipient } ist.

post_move_text = { $recipient } wird gerade auf einen anderen Computer verschoben. Deine Nachricht wird danach gesendet.

post_agree = { $recipient } ist jetzt auf einem anderen Computer

post_agree_text = { $computer ->
     [here] Diese Nachricht war für einen anderen Computer bestimmt. An { $recipient } auf diesem Computer senden?
     [unnamed] Diese Nachricht war für einen anderen Computer bestimmt. An { $recipient } auf dem neuen Computer senden?
    *[other] Diese Nachricht war für einen anderen Computer bestimmt. An { $recipient } auf { $computer } senden?
}

post_waiting_account = Wartet auf ein Konto

post_waiting_models = Wartet auf die Liste der KI-Modelle

post_keeps_trying = { $reason } Weitere Versuche bis: { $time }.

post_sends_at = { $reason } Nächster Versuch: { $time }.

short_limit = Nutzungslimit erreicht.
short_busy = Das Konto ist belegt.
short_no_account = Noch ist kein Konto frei.

post_limit = Das Konto des Fonsos hat sein Nutzungslimit erreicht.

post_busy_account = Das Konto des Fonsos ist gerade durch andere Antworten ausgelastet.

post_no_account_now = Noch kann kein Konto diese Nachricht annehmen.

post_busy = { $computer ->
     [here] Ein Dienst auf diesem Computer startet gerade oder ist beschäftigt.
     [unnamed] Ein Dienst auf dem Computer startet gerade oder ist beschäftigt.
    *[other] Ein Dienst auf { $computer } startet gerade oder ist beschäftigt.
}

post_models_withdrawn = CortexKit vertraut seiner Liste der KI-Modelle nicht mehr.

post_models_unchecked = { $computer ->
     [here] Dieser Computer kann die Liste der KI-Modelle gerade nicht prüfen.
     [unnamed] Der Computer kann die Liste der KI-Modelle gerade nicht prüfen.
    *[other] { $computer } kann die Liste der KI-Modelle gerade nicht prüfen.
}

post_models_changed = Die Liste der KI-Modelle hat sich gerade geändert.

post_models_other = Die Liste der KI-Modelle kann gerade nicht verwendet werden.

post_files = Dateien werden gesendet…

post_storage = { WORDS($device, -this-device-first) } kann gerade nichts speichern

post_storage_text = Die Nachricht kann erst gesendet werden, wenn sie gespeichert ist.

post_restarting = Das Agentenprogramm des Fonsos startet neu. Deine Nachricht wartet darauf.

post_vault = { $computer ->
     [here] Der „{ -credential-vault }“ auf diesem Computer ist gerade nicht erreichbar.
     [unnamed] Der „{ -credential-vault }“ auf dem Computer ist gerade nicht erreichbar.
    *[other] Der „{ -credential-vault }“ auf { $computer } ist gerade nicht erreichbar.
}

post_waiting_asleep = Die Nachricht wartet, bis { $recipient } aufwacht.

post_vault_blocked = { $computer ->
     [here] Der „{ -credential-vault }“ auf diesem Computer ist gesperrt oder startet noch.
     [unnamed] Der „{ -credential-vault }“ auf dem Computer ist gesperrt oder startet noch.
    *[other] Der „{ -credential-vault }“ auf { $computer } ist gesperrt oder startet noch.
}

post_restore_wait = { $reason } Deine Nachricht wird gesendet, sobald der Chat wieder da ist.

post_reply_wait = { $reason } Deine Nachricht wird gesendet, sobald die Antwort weitergeht.

post_spend_check = Wartet: Deine Ausgaben können gerade nicht geprüft werden.

post_hub = Wartet auf den Computer des geteilten Raums

post_taken_waits = { $computer ->
     [here] Dieser Computer hat die Nachricht und gibt sie an { $recipient } weiter, sobald es geht.
     [unnamed] Der Computer hat die Nachricht und gibt sie an { $recipient } weiter, sobald es geht.
    *[other] { $computer } hat die Nachricht und gibt sie an { $recipient } weiter, sobald es geht.
}

details_paused = Pausiert
