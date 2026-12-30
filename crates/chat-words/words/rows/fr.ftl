copy_card = Copier
approval_closed = Cette demande d’approbation n’est plus en attente.
ask_unavailable = Impossible d’ouvrir la question.
mark_message = Message
mark_rooms = Salons
mark_worker = Travail remis
mark_worker_asks = Question d’un agent auxiliaire
mark_sidekick = Sidekick
mark_approval = Approbation
mark_automation = Automatisation
mark_ask = Question pour vous
mark_command = Commande
mark_notice = Avis
mark_mail = Nouveau courriel
delivery_woken = { $clock ->
    [missing] Réveil
   *[other] Réveil : { $clock }
}
delivery_arrived = { $clock ->
    [missing] Arrivée
   *[other] Arrivée : { $clock }
}
delivery_with_result = { $clock ->
    [missing] Arrivée avec un résultat
   *[other] Arrivée avec un résultat : { $clock }
}
event_asked = Question : { $clock }
event_posted = Publication : { $clock }
event_delivered = Remise : { $clock }
event_answered = Réponse : { $clock }
event_requested = Demande : { $clock }
event_sent = Envoi : { $clock }
message_changed_by = Modifié par : { $modules }
notice_excerpt = Seul le début de l’avis est conservé dans la discussion.
notice_others = { $count ->
    [one] { $count } autre élément est arrivé en même temps. Les deux sont affichés.
    [many] { $count } d’autres éléments sont arrivés en même temps. Tout est affiché.
   *[other] { $count } autres éléments sont arrivés en même temps. Tout est affiché.
}
command_running = { $time ->
    [missing] Toujours en cours
   *[other] Toujours en cours depuis { $time }
}
command_watch_matched = { $time ->
    [missing] Texte attendu détecté · Toujours en cours
   *[other] Texte attendu détecté · Toujours en cours depuis { $time }
}
command_killed = { $time ->
    [missing] Interrompue de force
   *[other] Interrompue de force après { $time }
}
command_timed_out = { $time ->
    [missing] Délai dépassé
   *[other] Délai dépassé après { $time }
}
command_failed = { $time ->
    [missing] Échec
   *[other] Échec · durée : { $time }
}
command_ended = { $time ->
    [missing] Terminée
   *[other] Terminée · durée : { $time }
}
command_exit = { $time ->
    [missing] Code de sortie { $code }
   *[other] Code de sortie { $code } · durée : { $time }
}
command_output_cut = Seule la fin de la sortie a été conservée.
woke_line = Réveil du Fonso { $agent } : { $clock }
call_stopped = Arrêté
call_refused = Refusé
call_not_run = Non exécuté
call_no_answer = Pas de réponse
call_failed = Échec
thinking = Réfléchit
writing = Écrit
working = Travaille
stretch_more = { $count ->
    [one] et { NUMBER($count) } autre type d’action
    [many] et { NUMBER($count) } d’autres types d’action
   *[other] et { NUMBER($count) } autres types d’action
}
ask_present_person = Vous pose une question
ask_past_person = Vous a posé une question
ask_stub_person = Vous a demandé : { $question }
ask_stub_fonso = { $recipient ->
    [missing] A demandé à un autre Fonso : { $question }
   *[other] A demandé à { $recipient } : { $question }
}
stretch_arrived = { $count ->
    [one] { NUMBER($count) } élément reçu
    [many] { NUMBER($count) } d’éléments reçus
   *[other] { NUMBER($count) } éléments reçus
}
stretch_thought = Réflexion
