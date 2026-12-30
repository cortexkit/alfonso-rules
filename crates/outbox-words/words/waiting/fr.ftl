post_sending = Envoi…

cant_reach = { $computer ->
     [here] Impossible de joindre cet ordinateur
     [unnamed] Impossible de joindre l’autre ordinateur
    *[other] Impossible de joindre { $computer }
}

post_cant_reach_text = { $computer ->
     [here] Alfonso ne peut pas joindre un service sur cet ordinateur. L’application continue d’essayer.
     [unnamed] { WORDS($device, -this-device-first) } ne peut pas se connecter à l’autre ordinateur pour le moment. Il continue d’essayer, et le message partira dès que la connexion sera établie.
    *[other] { WORDS($device, -this-device-first) } ne peut pas se connecter à { $computer } pour le moment. Il continue d’essayer, et le message partira dès que la connexion sera établie.
}

post_offline = Pas de connexion Internet

post_offline_text = { WORDS($device, -this-device-first) } est hors ligne. Le message partira dès que vous serez à nouveau en ligne.

post_not_ready = { $computer ->
     [here] Cet ordinateur n’est pas encore prêt
     [unnamed] L’autre ordinateur n’est pas encore prêt
    *[other] { $computer } n’est pas encore prêt
}

post_not_ready_text = { $computer ->
     [here] Un service sur cet ordinateur démarre ou est occupé. Le message partira dès que ce service sera prêt.
     [unnamed] Un service sur l’autre ordinateur démarre ou est occupé. Le message partira dès que ce service sera prêt.
    *[other] Un service sur { $computer } démarre ou est occupé. Le message partira dès que ce service sera prêt.
}

post_sends_when_it_can = { $reason } Le message partira dès que possible.

post_computer_restored = { $computer ->
     [here] Cet ordinateur est en cours de restauration depuis une sauvegarde
     [unnamed] L’autre ordinateur est en cours de restauration depuis une sauvegarde
    *[other] { $computer } est en cours de restauration depuis une sauvegarde
}

post_computer_restored_text = Votre message partira une fois la restauration terminée.

post_dropped = Pas encore de confirmation

post_dropped_text = Le message est peut-être déjà arrivé. { WORDS($device, -this-device-first) } continue d’essayer, et le Fonso ne le recevra pas deux fois.

post_dropped_room = Le message est peut-être déjà arrivé. { WORDS($device, -this-device-first) } continue d’essayer, et le message n’apparaîtra pas deux fois.

post_waiting_fonso = En attente du Fonso

post_place_text = { WORDS($device, -this-device-first) } cherche sur quel ordinateur se trouve { $recipient }.

post_move_text = { $recipient } change d’ordinateur. Votre message partira une fois le déplacement terminé.

post_agree = { $recipient } se trouve maintenant sur un autre ordinateur

post_agree_text = { $computer ->
     [here] Ce message était destiné à un autre ordinateur. L’envoyer à { $recipient } sur cet ordinateur ?
     [unnamed] Ce message était destiné à un autre ordinateur. L’envoyer à { $recipient } sur son ordinateur actuel ?
    *[other] Ce message était destiné à un autre ordinateur. L’envoyer à { $recipient } sur { $computer } ?
}

post_waiting_account = En attente d’un compte

post_waiting_models = En attente de la liste des modèles d’IA

post_keeps_trying = { $reason } Fin des essais : { $time }.

post_sends_at = { $reason } Prochain essai : { $time }.

short_limit = Limite d’utilisation atteinte.
short_busy = Le compte est occupé.
short_no_account = Aucun compte n’est encore libre.

post_limit = Le compte du Fonso a atteint sa limite d’utilisation.

post_busy_account = Le compte du Fonso est occupé par d’autres réponses.

post_no_account_now = Aucun compte ne peut traiter ce message pour le moment.

post_busy = { $computer ->
     [here] Un service sur cet ordinateur démarre ou est occupé.
     [unnamed] Un service sur l’autre ordinateur démarre ou est occupé.
    *[other] Un service sur { $computer } démarre ou est occupé.
}

post_models_withdrawn = CortexKit ne fait plus confiance à sa liste de modèles d’IA.

post_models_unchecked = { $computer ->
     [here] Cet ordinateur ne peut pas vérifier la liste des modèles d’IA pour le moment.
     [unnamed] L’autre ordinateur ne peut pas vérifier la liste des modèles d’IA pour le moment.
    *[other] { $computer } ne peut pas vérifier la liste des modèles d’IA pour le moment.
}

post_models_changed = La liste des modèles d’IA vient de changer.

post_models_other = La liste des modèles d’IA est inutilisable pour le moment.

post_files = Envoi des fichiers…

post_storage = { WORDS($device, -this-device-first) } ne peut rien enregistrer pour le moment

post_storage_text = Le message ne peut pas partir tant qu’il n’est pas enregistré.

post_restarting = Le programme du Fonso redémarre. Votre message attend qu’il soit prêt.

post_vault = { $computer ->
     [here] Le « { -credential-vault } » sur cet ordinateur est injoignable pour le moment.
     [unnamed] Le « { -credential-vault } » sur l’autre ordinateur est injoignable pour le moment.
    *[other] Le « { -credential-vault } » sur { $computer } est injoignable pour le moment.
}

post_waiting_asleep = En attente : { $recipient } doit d’abord se réveiller.

post_vault_blocked = { $computer ->
     [here] Le « { -credential-vault } » sur cet ordinateur est verrouillé ou encore en cours de démarrage.
     [unnamed] Le « { -credential-vault } » sur l’autre ordinateur est verrouillé ou encore en cours de démarrage.
    *[other] Le « { -credential-vault } » sur { $computer } est verrouillé ou encore en cours de démarrage.
}

post_restore_wait = { $reason } Votre message partira quand la discussion sera restaurée.

post_reply_wait = { $reason } Votre message partira quand la réponse reprendra.

post_spend_check = En attente : vos dépenses ne peuvent pas être vérifiées pour le moment.

post_hub = En attente de l’ordinateur du salon partagé

post_taken_waits = { $computer ->
     [here] Cet ordinateur l’a reçu et le transmettra à { $recipient } dès que possible.
     [unnamed] L’autre ordinateur l’a reçu et le transmettra à { $recipient } dès que possible.
    *[other] { $computer } l’a reçu et le transmettra à { $recipient } dès que possible.
}

details_paused = En pause
