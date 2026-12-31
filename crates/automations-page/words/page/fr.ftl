needs_you = À TRAITER
running = ACTIVES
paused_heading = EN PAUSE
today_heading = AUJOURD’HUI
tomorrow_heading = DEMAIN
later_heading = PLUS TARD
runs_heading = EXÉCUTIONS
paused = En pause
paused_list = En pause
removed_list = Retirées
can_set_up = Ce que les Fonsos peuvent configurer
nothing_yet = Aucune automatisation pour le moment.
waits_for_approval = { $count ->
    [one] { $count } attend votre approbation
   *[other] { $count } attendent votre approbation
}
waits_for_approval_of = { $count ->
    [one] { $count } sur { NUMBER($whole) } attend votre approbation
   *[other] { $count } sur { NUMBER($whole) } attendent votre approbation
}
waits_for_update = { $count } : mise à jour à approuver
waits_for_update_of = { $count } sur { NUMBER($whole) } : mise à jour à approuver
waits_for_key = { $count ->
    [one] { $count } attend une clé
   *[other] { $count } attendent une clé
}
waits_for_key_of = { $count ->
    [one] { $count } sur { NUMBER($whole) } attend une clé
   *[other] { $count } sur { NUMBER($whole) } attendent une clé
}
waits_for_sign_in = { $count ->
    [one] { $count } attend que vous vous connectiez
   *[other] { $count } attendent que vous vous connectiez
}
waits_for_sign_in_of = { $count ->
    [one] { $count } sur { NUMBER($whole) } attend que vous vous connectiez
   *[other] { $count } sur { NUMBER($whole) } attendent que vous vous connectiez
}
failed = { $count } en échec
failed_of = { $count } sur { NUMBER($whole) } en échec
needs_decision = { $count ->
    [one] { $count } attend votre décision
   *[other] { $count } attendent votre décision
}
needs_decision_of = { $count ->
    [one] { $count } sur { NUMBER($whole) } attend votre décision
   *[other] { $count } sur { NUMBER($whole) } attendent votre décision
}
stopped = { $count ->
    [one] { $count } arrêtée automatiquement
   *[other] { $count } arrêtées automatiquement
}
stopped_of = { $count ->
    [one] { $count } sur { NUMBER($whole) } arrêtée automatiquement
   *[other] { $count } sur { NUMBER($whole) } arrêtées automatiquement
}
stopped_by_move = { $count ->
    [one] { $count } arrêtée : Fonso déplacé
   *[other] { $count } arrêtées : Fonso déplacé
}
stopped_by_move_of = { $count ->
    [one] { $count } sur { NUMBER($whole) } arrêtée : Fonso déplacé
   *[other] { $count } sur { NUMBER($whole) } arrêtées : Fonso déplacé
}
next_today = Prochaine : aujourd’hui à { $time }
next_tomorrow = Prochaine : demain à { $time }
next_date = Prochaine : le { $date } à { $time }
last_runs = { $count ->
    [one] Dernière exécution
   *[other] { $count } dernières exécutions
}
all_fine = Tout va bien
runs_failed = { $count ->
    [one] { $count } échec
   *[other] { $count } échecs
}
never_ran = Elle n’a pas encore été exécutée.
