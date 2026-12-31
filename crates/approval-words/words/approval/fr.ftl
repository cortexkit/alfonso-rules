act_decline = Refuser
approval_access_added = Accès ajouté
approval_allowed = Autorisé
approval_already = Réponse déjà donnée : « { $choice } »
approval_always_allowed = Toujours autorisé
approval_asked_on = { $home ->
    [unnamed] Demande faite sur l’ordinateur
   *[other] Demande faite sur { $home }
}
approval_away = { $home ->
    [unnamed] Cette demande s’ouvrira dès que l’ordinateur répondra à nouveau.
   *[other] Cette demande s’ouvrira dès que { $home } répondra à nouveau.
}
approval_by_fonso = Un Fonso a répondu : « { $choice } »
approval_continue = Pour continuer maintenant, répondez avant la fin du délai : { COUNTDOWN($until) }
approval_declined = Refusé
approval_elsewhere = Répondez à cette demande sur un autre appareil.
approval_end_unknown = La demande est encore ouverte. { WORDS($device, -this-device-first) } ne sait pas jusqu’à quand.
approval_everywhere = Sur tous les ordinateurs
approval_expired = Expiré
approval_expired_unanswered = Expiré sans réponse
approval_expires_in = Expire dans { COUNTDOWN($until) }
approval_filed_by = Via « { $part } »
approval_fonso_allowed = Un Fonso a autorisé la demande
approval_fonso_decides = C’est un Fonso qui décide ici. Vous n’avez rien à faire.
approval_fonso_declined = Un Fonso a refusé la demande
approval_gone = Cette demande n’est pas disponible
approval_gone_from = { $home ->
    [unnamed] L’ordinateur n’a plus cette demande. Elle a peut-être reçu une réponse, été retirée ou expiré.
   *[other] { $home } n’a plus cette demande. Elle a peut-être reçu une réponse, été retirée ou expiré.
}
approval_informs = Aucune réponse à donner ici. Les détails ci-dessous indiquent quoi faire.
approval_needed = Approbation nécessaire
approval_not_built = Cette version d’Alfonso ne peut pas autoriser ce type de demande. Vous pouvez quand même la refuser.
approval_not_known = { $home ->
    [unnamed] On ne sait pas si cela a été autorisé. Regardez sur l’ordinateur.
   *[other] On ne sait pas si cela a été autorisé. Regardez sur { $home }.
}
approval_on = { $home ->
    [unnamed] Sur l’ordinateur
   *[other] Sur { $home }
}
approval_only_no = Vous pouvez seulement refuser cette demande.
approval_open_newer = Ouvrir la nouvelle demande
approval_open_permissions = Ouvrir les autorisations
approval_opening = Ouverture de la demande
approval_other_device = Réponse donnée sur un autre appareil : « { $choice } »
approval_other_device_allowed = Autorisé sur un autre appareil
approval_other_device_declined = Refusé sur un autre appareil
approval_person_stopped = Vous avez appuyé sur Arrêter avant de répondre
approval_recorded = Approbation enregistrée
approval_replaced = Cette demande a été remplacée par une plus récente
approval_sending = Envoi de votre réponse…
approval_sign_in_on = { $home ->
    [unnamed] Connectez-vous sur l’ordinateur
   *[other] Connectez-vous sur { $home }
}
approval_silence = Si vous ne répondez pas : « { $choice } »
approval_trial = Ce qu’un essai a montré
approval_unclear = Réponse déjà donnée : un choix que cette application ne peut pas nommer
approval_unsure = Vérification de la réception de votre réponse…
approval_verifying = En attente : confirmez que c’est vous…
approval_withdrawn = Demande retirée avant votre réponse
approval_worker_title = La tâche de l’agent auxiliaire : « { $text } »
approval_you_allowed = Vous avez autorisé la demande
approval_you_chose = Vous avez choisi : « { $choice } »
approval_you_declined = Vous avez refusé la demande
cant_reach = { $home ->
    [unnamed] Impossible de joindre l’ordinateur
   *[other] Impossible de joindre { $home }
}
capabilities_title = Actions possibles
check_line = { $who } · « { $choice } » · { $place }
check_line_nobody = « { $choice } » · { $place }
check_on = { $home ->
    [unnamed] sur l’ordinateur
   *[other] sur { $home }
}
check_title = Confirmez que c’est vous
choice_always = Toujours autoriser
choice_for_now = Autoriser
choice_then_a_tap = Ensuite, un simple toucher suffira pour les autorisations courantes comme celle-ci.
choice_unreadable = Cette version d’Alfonso ne peut pas lire ce choix.
comparison_rest = Tout le reste est identique à la version { $version }.
comparison_rest_quoted = Tout le reste est identique à la version « { $version } ».
comparison_title = Ce qui a changé
details = Détails
entry_added = Ajouté
entry_changed = Modifié
entry_removed = Retiré
escape_keeps_running = Si vous l’autorisez, elle continue de s’exécuter en arrière-plan.
escape_lookalikes = Les caractères soulignés peuvent ressembler à d’autres. Vérifiez-les avant de toucher « Exécuter une fois ».
escape_lookalikes_always = Les caractères soulignés peuvent ressembler à d’autres. Vérifiez-les avant de toucher « Exécuter une fois » ou « Toujours autoriser… ».
escape_lookalikes_only = Les caractères soulignés peuvent ressembler à d’autres.
escape_title = Exécuter une commande hors du bac à sable ?
escape_warning = S’exécute hors du bac à sable, avec un accès complet à vos identifiants et à vos fichiers.
field_cleared = Votre texte a été effacé de cet écran. Saisissez-le à nouveau.
field_sealed = { $home ->
    [unnamed] Chiffré sur { WORDS($device, -this-device) }. Seul le programme { $requester } sur l’ordinateur peut l’ouvrir.
   *[other] Chiffré sur { WORDS($device, -this-device) }. Seul le programme { $requester } sur { $home } peut l’ouvrir.
}
field_sealed_nobody = { $home ->
    [unnamed] Chiffré sur { WORDS($device, -this-device) }. Seul l’ordinateur peut l’ouvrir.
   *[other] Chiffré sur { WORDS($device, -this-device) }. Seul l’ordinateur { $home } peut l’ouvrir.
}
field_too_long = Texte trop long pour cette demande.
field_type_first = Saisissez d’abord le texte.
field_type_here = Saisissez le texte ici
install_you_allow = Ce que vous autorisez
line_changed = La demande a changé. Vérifiez-la à nouveau.
line_choice_gone = Cette demande a changé pendant que vous choisissiez. « { $choice } » n’y est plus ; vos autres choix sont conservés.
line_choices_gone = Cette demande a changé pendant que vous choisissiez. { $choices } n’y sont plus ; vos autres choix sont conservés.
line_choices_gone_unnamed = { $count ->
    [0] Cette demande a changé pendant que vous choisissiez. Certains de vos choix n’y sont plus ; les autres sont conservés.
    [1] Cette demande a changé pendant que vous choisissiez. L’un de vos choix n’y est plus ; les autres sont conservés.
   *[other] Cette demande a changé pendant que vous choisissiez. { $count } de vos choix n’y sont plus ; les autres sont conservés.
}
line_confirmation_now_needed = Rien n’a été approuvé. Il faut maintenant confirmer que c’est vous pour cette demande.
line_key_gone = { $device ->
    [android_phone] Android a supprimé la clé d’approbation de ce téléphone, par exemple parce que le verrouillage de l’écran a été modifié. Configurez à nouveau les approbations.
   *[other] { WORDS($device, -this-device-first) } ne peut plus utiliser sa clé d’approbation. Configurez à nouveau les approbations.
}
line_no_check = { WORDS($device, -this-device-first) } n’a pas pu confirmer que c’est vous. Réessayez.
line_no_finger = { WORDS($device, -this-device-first) } a besoin d’une empreinte ou de votre visage pour confirmer que c’est vous ; { WORDS($device, -screen-lock-the) } seul ne suffit pas. Enregistrez votre empreinte ou votre visage dans { WORDS($device, -device-settings) }.
line_no_screen_lock = { WORDS($device, -this-device-first) } n’a pas de { WORDS($device, -screen-lock-bare) } et ne peut donc pas confirmer que c’est vous. Définissez-en un dans { WORDS($device, -device-settings) }.
line_no_sensor = { WORDS($device, -this-device-first) } ne peut pas confirmer que c’est vous. Il faut pour cela une empreinte ou votre visage, et cet appareil n’a de capteur ni pour les empreintes ni pour le visage. Approuvez sur un autre appareil.

line_no_sensor_delete = { WORDS($device, -this-device-first) } ne peut pas confirmer que c’est vous. Il faut pour cela une empreinte ou votre visage, et cet appareil n’a de capteur ni pour les empreintes ni pour le visage. Pour supprimer, utilisez un autre appareil.
line_not_answered = La demande n’a pas reçu de réponse. Réessayez.
line_not_offered = Ce choix n’est plus proposé. Ouvrez la carte à nouveau.
line_not_sent = { $home ->
    [unnamed] Rien n’a été envoyé. L’ordinateur était injoignable.
   *[other] Rien n’a été envoyé. { $home } était injoignable.
}
line_nothing_approved = Rien n’a été approuvé. La confirmation de votre identité n’a pas abouti.
line_phone_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } ne peut pas répondre aux demandes d’approbation sur l’ordinateur.
   *[other] { WORDS($device, -this-device-first) } ne peut pas répondre aux demandes d’approbation sur { $home }.
}
line_replaced = Cette demande a changé pendant qu’elle était ouverte. Regardez-la à nouveau.
line_wrong_choices = Ce choix n’a pas pu être envoyé. Vérifiez la carte et choisissez à nouveau.
media_allow_once = Approuver une fois
media_deny = Refuser
name_alone = { $text }
no_not_read_yet = { $home ->
    [unnamed] Vérification de la demande sur l’ordinateur…
   *[other] Vérification de la demande sur { $home }…
}
no_too_old = { $home ->
    [unnamed] Mettez CortexKit à jour sur l’ordinateur pour pouvoir approuver cette demande ici.
   *[other] Mettez CortexKit à jour sur { $home } pour pouvoir approuver cette demande ici.
}
offer_armed = Touchez à nouveau pour autoriser
offer_armed_danger = Touchez à nouveau pour autoriser cet accès bien plus large
offer_armed_decline = Touchez à nouveau pour choisir cette réponse
offer_checks = Pour approuver, confirmez que c’est vous
offer_danger = Zone de danger
offer_danger_explained = Ces choix donnent un accès bien plus large que celui demandé.
only_app_not_proven = { WORDS($device, -this-device-first) } ne peut pas prouver qu’il utilise l’application officielle Alfonso. Il ne peut donc pas approuver l’exécution de cette commande. Vous pouvez quand même refuser.
only_hidden = Cette demande contient des caractères que { WORDS($device, -this-device) } ne peut pas afficher. Elle ne peut donc pas être autorisée ici. Vous pouvez quand même la refuser.
only_input = Il faut saisir quelque chose pour cette demande, et cette version d’Alfonso ne le permet pas encore. Vous pouvez quand même la refuser.
only_no_computer = { WORDS($device, -this-device-first) } ne sait pas quel ordinateur cette demande concerne. Elle ne peut donc pas être autorisée ici. Vous pouvez quand même la refuser.
only_unanswerable = Cette version d’Alfonso ne peut pas lire cette demande. Il est donc impossible d’y répondre ici.
only_unreadable = { $asker ->
    [worker] { $fonso ->
        [unnamed] Cette version d’Alfonso ne peut pas lire ce que demande un agent auxiliaire lancé par un Fonso. Vous ne pouvez donc pas donner votre accord ici, mais vous pouvez refuser.
       *[other] Cette version d’Alfonso ne peut pas lire ce que demande un agent auxiliaire lancé par { $fonso }. Vous ne pouvez donc pas donner votre accord ici, mais vous pouvez refuser.
    }
   *[other] { $fonso ->
        [unnamed] Cette version d’Alfonso ne peut pas lire ce que demande un Fonso. Vous ne pouvez donc pas donner votre accord ici, mais vous pouvez refuser.
       *[other] Cette version d’Alfonso ne peut pas lire ce que demande { $fonso }. Vous ne pouvez donc pas donner votre accord ici, mais vous pouvez refuser.
    }
    [program] Cette version d’Alfonso ne peut pas lire ce que demande { $program }. Vous ne pouvez donc pas donner votre accord ici, mais vous pouvez refuser.
    [quick] Cette version d’Alfonso ne peut pas lire la demande faite dans une discussion rapide. Vous ne pouvez donc pas donner votre accord ici, mais vous pouvez refuser.
    [nobody] Cette version d’Alfonso ne peut pas lire cette demande. Vous ne pouvez donc pas donner votre accord ici, mais vous pouvez refuser.
}
outcome_chat_ended = Approuvé, mais pas exécuté : la discussion du Fonso a pris fin avant.
outcome_done = Terminé
outcome_newer = Approuvé. Mettez l’application à jour pour voir la suite.
outcome_not_done = Approuvé, mais pas exécuté.
outcome_not_recorded = Approuvé, mais pas exécuté : l’ordinateur n’a pas pu enregistrer l’autorisation.
outcome_refused = Approuvé, mais pas exécuté : l’action a été refusée juste avant son lancement.
outcome_settings_allowed = L’ordinateur vérifie l’approbation avant de modifier quoi que ce soit.
outcome_target_gone = Approuvé, mais pas exécuté : la cible de l’action n’est plus disponible.
outcome_unknown = Approuvé ; le résultat est inconnu
outcome_vault_access_allowed = Cet accès peut maintenant être utilisé.
outcome_vault_access_new_plugin = L’extension peut maintenant se connecter.
outcome_waiting = Le Fonso doit encore y donner suite.
parts = { $first } · { $second }
pick_at_least = Choisissez-en au moins { $minimum }
pick_between = Choisissez-en de { $minimum } à { $maximum }
pick_exactly = Choisissez-en { $count }
pick_first_in = Choisissez d’abord dans « { $section } ».
pick_first_known = { $what ->
    [one_mailbox] Choisissez d’abord une boîte aux lettres.
    [some_mailboxes] Choisissez d’abord au moins une boîte aux lettres.
    [one_calendar] Choisissez d’abord un calendrier.
   *[some_calendars] Choisissez d’abord au moins un calendrier.
}
pick_first_one = Choisissez d’abord un élément : { $noun }.
pick_first_some = Choisissez d’abord au moins un élément : { $noun }.
pick_more = { $count } de plus, seulement si vous autorisez l’ensemble.
pick_more_mailboxes = { $count ->
    [one] { $count } boîte aux lettres de plus, seulement si vous autorisez tout le compte.
    [many] { $count } de boîtes aux lettres de plus, seulement si vous autorisez tout le compte.
   *[other] { $count } boîtes aux lettres de plus, seulement si vous autorisez tout le compte.
}
pick_no_new = Ce qui s’ajoutera à { $thing } ne sera plus inclus.
pick_no_new_mailboxes = Les boîtes aux lettres qui s’ajouteront à { $account } ne seront plus incluses.
pick_no_new_mailboxes_nor_more = { $count ->
    [0] Les boîtes aux lettres qui s’ajouteront à { $account } ne seront plus incluses. Celles qui ne sont pas affichées ici ne le seront pas non plus.
    [1] Les boîtes aux lettres qui s’ajouteront à { $account } ne seront plus incluses. Celle qui n’est pas affichée ici ne le sera pas non plus.
   *[other] Les boîtes aux lettres qui s’ajouteront à { $account } ne seront plus incluses. Les { $count } qui ne sont pas affichées ici ne le seront pas non plus.
}
pick_no_new_nor_more = { $count ->
    [0] Ce qui s’ajoutera à { $thing } ne sera plus inclus. Les éléments qui ne sont pas affichés ici ne le seront pas non plus.
    [1] Ce qui s’ajoutera à { $thing } ne sera plus inclus. L’élément qui n’est pas affiché ici ne le sera pas non plus.
    [many] Ce qui s’ajoutera à { $thing } ne sera plus inclus. Les { $count } d’éléments qui ne sont pas affichés ici ne le seront pas non plus.
   *[other] Ce qui s’ajoutera à { $thing } ne sera plus inclus. Les { $count } éléments qui ne sont pas affichés ici ne le seront pas non plus.
}
pick_none = Ne choisissez rien
pick_one_or_two = Choisissez-en 1 ou 2
pick_stays_out = Inclus seulement si vous cochez la case
pick_too_many = Vous pouvez en choisir au maximum { $maximum } en cochant les cases une par une.
pick_up_to = Choisissez-en { $maximum } au maximum
programs_ask = Toujours autoriser ces programmes à s’exécuter hors du bac à sable dans ce projet ?
programs_ask_worktrees = Toujours autoriser ces programmes à s’exécuter hors du bac à sable dans ce projet et ses autres copies de travail ?
programs_from_now_on = Désormais
programs_hidden = Les chemins de ces programmes ou dossiers contiennent des caractères que { WORDS($device, -this-device) } ne peut pas afficher. Vous ne pouvez donc pas les autoriser ici.
programs_not_plain = Les chemins de ces programmes ou dossiers ne sont pas écrits sous une forme que l’application peut vérifier. Vous ne pouvez donc pas les autoriser ici.
programs_programs = Programmes
programs_project = Projet
programs_warning = Le Fonso peut faire exécuter n’importe quel code par ces programmes, avec tous vos droits d’accès, via les options des programmes ou les fichiers de compilation du projet.
programs_worktrees = Aussi dans les autres copies de travail de ce projet
quick_project = Dans le projet « { $project } »
quoted = « { $text } »
request_also_covers = Cette demande porte aussi sur

request_covers = Cette demande porte sur

send_answer_again = Renvoyer la réponse
settings_expired = Cette demande a pris fin sans réponse
settings_keep = Garder les réglages approuvés
settings_leave = Ne pas utiliser les nouveaux réglages
settings_still_wait = Les modifications sont toujours en attente, et une nouvelle demande vous sera envoyée à leur sujet.
settings_undo = { $count ->
    [1] Annuler la modification
   *[other] Annuler les modifications
}
sign_in_button_there = Le bouton se trouve sur l’ordinateur, sur cette même carte, dans Alfonso.
source_in = Code source ({ $programming_language })
text_changed = Le texte a changé. Relisez-le.
text_not_opened = Impossible d’ouvrir le texte.
text_opening = Ouverture…
text_scroll = Faites défiler jusqu’en bas pour pouvoir autoriser
text_shown_here = { $label } · Visible seulement ici
ticks_not_read = Impossible de lire les autorisations que vous donneriez. Réessayez.
ticks_reading = Lecture des autorisations que vous donneriez…
ticks_to_the_end = Faites défiler jusqu’à la fin pour voir ce que vous autorisez.
try_again = Réessayer
vault_asking = { $home ->
    [unnamed] Demande en cours auprès du coffre sur l’ordinateur…
   *[other] Demande en cours auprès du coffre sur { $home }…
}
vault_can_close = Vous pouvez fermer cette page.
vault_maybe = C’est peut-être déjà autorisé. Si c’est encore nécessaire, la question vous sera posée à nouveau. Regardez dans « Autorisations ».
vault_not_heard = { $asker ->
    [worker] { $fonso ->
        [unnamed] C’est autorisé, mais un agent auxiliaire lancé par un Fonso ne le sait peut-être pas encore. Regardez dans « Autorisations ».
       *[other] C’est autorisé, mais un agent auxiliaire lancé par { $fonso } ne le sait peut-être pas encore. Regardez dans « Autorisations ».
    }
   *[other] { $fonso ->
        [unnamed] C’est autorisé, mais un Fonso ne le sait peut-être pas encore. Regardez dans « Autorisations ».
       *[other] C’est autorisé, mais { $fonso } ne le sait peut-être pas encore. Regardez dans « Autorisations ».
    }
    [program] C’est autorisé, mais { $program } ne le sait peut-être pas encore. Regardez dans « Autorisations ».
    [quick] C’est autorisé, mais une discussion rapide ne le sait peut-être pas encore. Regardez dans « Autorisations ».
    [nobody] C’est autorisé, mais le Fonso ne le sait peut-être pas encore. Regardez dans « Autorisations ».
}
vault_telling = { $asker ->
    [worker] { $fonso ->
        [unnamed] Transmission de l’autorisation à un agent auxiliaire lancé par un Fonso…
       *[other] Transmission de l’autorisation à un agent auxiliaire lancé par { $fonso }…
    }
   *[other] { $fonso ->
        [unnamed] Transmission de l’autorisation à un Fonso…
       *[other] Transmission de l’autorisation à { $fonso }…
    }
    [program] Transmission de l’autorisation à { $program }…
    [quick] Transmission de l’autorisation dans une discussion rapide…
    [nobody] Transmission de l’autorisation au Fonso…
}
vault_unsure = { $home ->
    [unnamed] L’ordinateur l’a peut-être déjà autorisé. La même réponse est renvoyée et ne compte qu’une fois.
   *[other] { $home } l’a peut-être déjà autorisé. La même réponse est renvoyée et ne compte qu’une fois.
}
who_asks = { $asker ->
    [worker] { $fonso ->
        [unnamed] Demande présentée par un agent auxiliaire
       *[other] Demande présentée par un agent auxiliaire lancé par { $fonso }
    }
   *[other] { $fonso ->
        [unnamed] Demande présentée par un Fonso
       *[other] Demande présentée par { $fonso }
    }
    [program] Demande présentée par { $program }
    [quick] Demande faite dans une discussion rapide
    [nobody] Approbation nécessaire
}
why_in_words = { $fonso ->
    [unnamed] Pourquoi, selon le Fonso
   *[other] Pourquoi, selon { $fonso }
}
check_requester = { $asker ->
    [worker] { $fonso ->
        [unnamed] Agent auxiliaire lancé par un Fonso
       *[other] Agent auxiliaire lancé par { $fonso }
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso
       *[other] { $fonso }
    }
    [program] { $program }
    [quick] Discussion rapide
}
