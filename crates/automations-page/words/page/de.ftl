needs_you = WARTET AUF DICH
running = AKTIV
paused_heading = PAUSIERT
today_heading = HEUTE
tomorrow_heading = MORGEN
later_heading = SPÄTER
runs_heading = LÄUFE
paused = Pausiert
paused_list = Pausiert
removed_list = Entfernt
can_set_up = Was Fonsos einrichten können
nothing_yet = Noch keine Automatisierungen.
waits_for_approval = { $count ->
    [one] { $count } wartet auf deine Genehmigung
   *[other] { $count } warten auf deine Genehmigung
}
waits_for_approval_of = { $count ->
    [one] { $count } von { NUMBER($whole) } wartet auf deine Genehmigung
   *[other] { $count } von { NUMBER($whole) } warten auf deine Genehmigung
}
waits_for_update = { $count ->
    [one] { $count } wartet auf deine Genehmigung fürs Update
   *[other] { $count } warten auf deine Genehmigung fürs Update
}
waits_for_update_of = { $count ->
    [one] { $count } von { NUMBER($whole) } wartet auf deine Genehmigung fürs Update
   *[other] { $count } von { NUMBER($whole) } warten auf deine Genehmigung fürs Update
}
waits_for_key = { $count ->
    [one] { $count } wartet auf einen Schlüssel
   *[other] { $count } warten auf einen Schlüssel
}
waits_for_key_of = { $count ->
    [one] { $count } von { NUMBER($whole) } wartet auf einen Schlüssel
   *[other] { $count } von { NUMBER($whole) } warten auf einen Schlüssel
}
waits_for_sign_in = { $count ->
    [one] { $count } wartet auf deine Anmeldung
   *[other] { $count } warten auf deine Anmeldung
}
waits_for_sign_in_of = { $count ->
    [one] { $count } von { NUMBER($whole) } wartet auf deine Anmeldung
   *[other] { $count } von { NUMBER($whole) } warten auf deine Anmeldung
}
failed = { $count } fehlgeschlagen
failed_of = { $count } von { NUMBER($whole) } fehlgeschlagen
needs_decision = { $count ->
    [one] { $count } braucht deine Entscheidung
   *[other] { $count } brauchen deine Entscheidung
}
needs_decision_of = { $count ->
    [one] { $count } von { NUMBER($whole) } braucht deine Entscheidung
   *[other] { $count } von { NUMBER($whole) } brauchen deine Entscheidung
}
stopped = { $count } automatisch gestoppt
stopped_of = { $count } von { NUMBER($whole) } automatisch gestoppt
stopped_by_move = { $count } gestoppt: Fonso verschoben
stopped_by_move_of = { $count } von { NUMBER($whole) } gestoppt: Fonso verschoben
next_today = Als Nächstes: heute um { $time }
next_tomorrow = Als Nächstes: morgen um { $time }
next_date = Als Nächstes: am { $date } um { $time }
last_runs = { $count ->
    [one] Letzter Lauf
   *[other] Letzte { $count } Läufe
}
all_fine = Alles in Ordnung
runs_failed = { $count } fehlgeschlagen
never_ran = Sie ist noch nicht gelaufen.
