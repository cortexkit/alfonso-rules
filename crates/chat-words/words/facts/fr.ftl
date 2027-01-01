module_name = { $module ->
    [prefrontal] { -agent-coordination }
    [broca] { -model-runner }
    [thalamus] { -third-party-harnesses }
    [insula] { -usage-limits }
    [claustrum] { -credential-vault }
    [callosum] { -connected-devices }
    [entorhinal] { -fonsos-and-projects }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [occipital] { -chat-views }
    [colliculus] { -voice-and-media }
    [engram] { -backup-and-restore }
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[core] { -cortexkit }
}
chat_kind = { $chat_kind ->
    [thinking] Réflexion
    [commentary] Notes de travail
    [shell] Commandes
    [edits] Modifications
    [reads] Lecture et recherche
    [workers] Agents auxiliaires
    [sent] Messages à d’autres Fonsos
    [arrivals] Ce qui arrive des autres
    [rides] Ce qui accompagne un résultat
    [housekeeping] Entretien
   *[other_tools] Autres outils
}
chat_short_thinking = Trois lignes par passage
chat_short_commentary = Une ligne
chat_short_shell = Sans leur sortie
chat_short_messages = Une ligne par élément
chat_short_rides = Un repère sur l’appel d’outil
chat_stretches = { $stretches ->
    [hidden] Non affichées
    [collapsed] Une ligne chacune
    [older] Dernière développée, autres sur une ligne
   *[open] Toutes développées
}
chat_level = { $level ->
    [conversation] Conversation
    [activity] Activité
    [work] Travail
   *[everything] Tout
}
chat_level_conversation = Les messages uniquement. Pendant que { $agent } travaille, une ligne indique ce qui est en cours.
chat_level_activity = Les messages et, entre eux, une ligne pour chaque phase de travail. Appuyez sur une ligne pour l’ouvrir.
chat_level_work = La dernière phase est développée, avec chaque appel d’outil, la réflexion et un repère pour ce qui sera retiré du contexte. Chaque phase plus ancienne tient sur une ligne.
chat_level_work_no_drops = La dernière phase est développée, avec chaque appel d’outil et la réflexion. Chaque phase plus ancienne tient sur une ligne.
chat_level_everything = Tous les appels d’outils, même ceux d’entretien, avec toute la réflexion, les heures, les coûts en tokens et tout ce qui est arrivé, en entier.
chat_width = { $width ->
    [focused] Étroite
    [comfortable] Confortable
   *[wide] Large
}
chat_not_readable = Cette discussion ne peut pas s’afficher dans l’application.
chat_looking = Recherche de cette discussion…
chat_unsupported = Cette application ne sait pas lire les discussions sur ce serveur.
chat_not_kept = Cette discussion n’est plus conservée.
chat_archived = Le Fonso { $agent } est archivé.
chat_unlocking = Cette discussion est encore en cours de déverrouillage après un redémarrage. Un nouvel essai se fera automatiquement.
chat_not_backed_up = { $computer ->
     [here] Les messages de cette discussion manquent sur cet ordinateur, et la sauvegarde ne les contient pas.
     [unnamed] Les messages de cette discussion manquent sur l’autre ordinateur, et la sauvegarde ne les contient pas.
    *[other] Les messages de cette discussion manquent sur { $computer }, et la sauvegarde ne les contient pas.
}
chat_restoring = Cette discussion est en cours de restauration depuis la sauvegarde.
chat_restore_folder = { $computer ->
     [here] { $path ->
            [missing] Cette discussion sera restaurée une fois son dossier choisi sur cet ordinateur.
           *[other] Cette discussion sera restaurée une fois son dossier choisi sur cet ordinateur. Dossier d’origine : { $path }.
        }
     [unnamed] { $path ->
             [missing] Cette discussion sera restaurée une fois son dossier choisi sur l’autre ordinateur.
            *[other] Cette discussion sera restaurée une fois son dossier choisi sur l’autre ordinateur. Dossier d’origine : { $path }.
        }
    *[other] { $path ->
             [missing] Cette discussion sera restaurée une fois son dossier choisi sur { $computer }.
            *[other] Cette discussion sera restaurée une fois son dossier choisi sur { $computer }. Dossier d’origine : { $path }.
        }
}
chat_restore_in_use = { $computer ->
     [here] L’ordinateur d’où vient la sauvegarde utilise encore cette discussion. Elle sera restaurée ici quelques minutes après l’arrêt de { -cortexkit } sur l’ordinateur d’origine.
     [unnamed] L’ordinateur d’où vient la sauvegarde utilise encore cette discussion. Elle sera restaurée quelques minutes après l’arrêt de { -cortexkit } sur l’ordinateur d’origine.
    *[other] L’ordinateur d’où vient la sauvegarde utilise encore cette discussion. Elle sera restaurée sur { $computer } quelques minutes après l’arrêt de { -cortexkit } sur l’ordinateur d’origine.
}
chat_restore_retrying = Cette discussion n’a pas encore pu être restaurée depuis la sauvegarde. { -cortexkit } continue d’essayer.
chat_restore_needs_owner = { $computer ->
     [here] Discussion lisible ici, mais sur cet ordinateur, personne n’est encore responsable du compte d’IA utilisé.
     [unnamed] Discussion lisible ici, mais sur l’autre ordinateur, personne n’est encore responsable du compte d’IA utilisé.
    *[other] Discussion lisible ici, mais sur { $computer }, personne n’est encore responsable du compte d’IA utilisé.
}
host_note_interrupted = Vous avez arrêté la réponse précédente.
host_note_tool_interrupted = Vous avez arrêté la réponse pendant un appel d’outil.
host_note_continued_after_interruption = La réponse a été coupée. Le Fonso a donc reçu une demande de continuer.
host_note_continued_after_restart = Le programme hôte du Fonso a redémarré. Le Fonso a donc reçu une demande de continuer.
host_note_continued_after_output_limit = La réponse a atteint sa limite de longueur. Le Fonso a donc reçu une demande de continuer.
host_note_answer_check = Le Fonso ne vous avait pas encore répondu. Un rappel lui a donc été envoyé.
explanation_runner = le programme qui exécute le Fonso
explanation_plugin = son extension de connexion
explanation_host = son programme hôte
explanation_provider = le fournisseur du modèle
explanation_other = son composant « { $source } »
message_error_retry = Le fournisseur du modèle n’a pas pu répondre cette fois ({ NUMBER($status) }). Renvoyer le message suffira peut-être.
message_error_refused = { $status ->
    [missing] Le fournisseur du modèle a refusé cette demande.
   *[other] Le fournisseur du modèle a refusé cette demande ({ NUMBER($status) }).
}
message_error_auth = Le fournisseur du modèle demande une nouvelle connexion.
message_error_length = La réponse s’est arrêtée, car elle a atteint la longueur maximale du modèle.
message_error_unknown = La réponse a échoué.
reply_was_stopped = La réponse a été arrêtée avant d’être terminée.
voice_call_title = Appel · { $duration }
voice_call_opens = { $began ->
    [missing] Lire toute la conversation
   *[other] { $began } · Lire toute la conversation
}
voice_call_not_kept = { $began ->
    [missing] Ce qui s’est dit pendant cet appel n’a pas été conservé.
   *[other] { $began } · Ce qui s’est dit pendant cet appel n’a pas été conservé.
}
voice_call_heading = { $camera ->
    [on] { $began ->
        [missing] { $duration } · Caméra activée
       *[other] { $began } · { $duration } · Caméra activée
    }
   *[other] { $began ->
        [missing] { $duration }
       *[other] { $began } · { $duration }
    }
}
voice_call_start_missing = Le début de cet appel n’apparaît pas ici. Pour un long appel, seule la fin est conservée.
run_spending_unchecked = Réponse arrêtée : vos dépenses n’ont pas pu être vérifiées.
run_spending_paused = En pause : une limite de dépenses a été atteinte.
run_account_limit = { $time ->
    [missing] En pause : la limite d’utilisation du compte a été atteinte.
   *[other] En pause : la limite d’utilisation du compte a été atteinte. Prochain essai : { $time }.
}
fonso_paused = { $time ->
    [missing] En pause
   *[other] En pause, prochain essai : { $time }
}
run_sending_again_after = Pas encore de réponse. Renvoi possible au plus tôt : { $time }.
run_wait_approval = En attente de votre approbation.
run_wait_answer = En attente de votre réponse.
run_wait_person = En attente de votre intervention.
run_wait_until = En attente. Fin de l’attente : { $time }.
run_wait_unknown = En attente.
run_wait_summary = En attente pendant le résumé de son contexte.
run_wait_context_room = En attente de place dans son contexte.
run_step_limit = Le Fonso a atteint sa limite d’étapes. La réponse s’est donc arrêtée ici.
run_context_full = Le contexte du Fonso est plein. La réponse s’est donc arrêtée ici.
run_runner_crash = Le programme qui exécute le Fonso a redémarré pendant cette réponse. Elle n’a donc pas été terminée.
run_interrupted = La réponse a été interrompue avant d’être terminée.
run_no_account_yet = Pas encore de réponse : aucun compte n’a pu traiter ce message.
run_concurrency_full = { $time ->
    [missing] Pas encore de réponse : le compte d’IA de ce Fonso est occupé par d’autres réponses.
   *[other] Pas encore de réponse : le compte d’IA de ce Fonso est occupé par d’autres réponses. Prochaine vérification : { $time }.
}
run_no_vault = Pas de réponse : le « { -credential-vault } » de l’ordinateur du Fonso n’a pas pu être joint.
run_no_account = Pas de réponse : aucun compte du Fonso ne peut traiter ce message.
run_out_of_credit = Pas de réponse : le compte du Fonso n’a plus de crédit.
run_attachment_limit = La réponse s’est arrêtée : une pièce jointe dépasse ce que ce modèle peut accepter.
run_tls_untrusted = Pas de réponse : la connexion au fournisseur du modèle n’est pas jugée sûre. Un réseau d’entreprise ou un programme antivirus l’inspecte peut-être.
run_tls_expired = Pas de réponse : le certificat de la connexion au fournisseur du modèle a expiré. Vérifiez la date et l’heure de l’ordinateur du Fonso.
run_tls_wrong_host = Pas de réponse : autre chose a répondu à la place du fournisseur du modèle. Vérifiez le réseau de l’ordinateur du Fonso. Regardez, par exemple, si une page de connexion s’affiche.
run_proxy_unreachable = Pas de réponse : le proxy de l’ordinateur du Fonso ne répond pas. Vérifiez le réseau de cet ordinateur ou ses réglages de proxy.
run_proxy_refused = Pas de réponse : le proxy de l’ordinateur du Fonso l’empêche de joindre le fournisseur du modèle. La personne qui gère ce réseau peut autoriser la connexion.
run_proxy_sign_in = Pas de réponse : le proxy de l’ordinateur du Fonso demande des identifiants. Ajoutez-les aux réglages de proxy de cet ordinateur.
run_reasoning_deadline = La réponse s’est arrêtée : le modèle a atteint sa limite de temps.
run_not_checked = Pas de réponse : une partie de { -cortexkit } n’a pas pu vérifier votre message.
run_scope_ended = La réponse s’est arrêtée, car la connexion de cette discussion à { -cortexkit } a pris fin. Envoyez un message pour continuer.
run_output_limit = La réponse s’est arrêtée : le modèle a atteint trois fois de suite sa limite de longueur.
run_tool_loop = La réponse s’est arrêtée : le Fonso répétait sans cesse la même action avec le même résultat.
run_provider_refused = Le fournisseur du modèle a refusé la demande.
run_temporary_failure = Une erreur temporaire a arrêté la réponse.
run_provider_auth = Le fournisseur du modèle demande que vous vous connectiez à nouveau.
run_provider_unavailable = { $time ->
    [missing] Le fournisseur du modèle n’est pas disponible pour le moment.
   *[other] Le fournisseur du modèle n’est pas disponible pour le moment. Retour annoncé : { $time }.
}
run_context_overflow = La réponse ne tenait pas dans le contexte du Fonso.
run_compaction_failed = Le Fonso n’a pas pu faire de place dans son contexte. La réponse n’a donc jamais commencé.
run_plain_failure = La réponse s’est arrêtée à cause d’une erreur.
wait_key_refused = Le fournisseur a refusé la clé. Vérifiez-la dans « Sessions et clés ».
wait_sign_in = { $account ->
    [missing] En attente de votre connexion au fournisseur du modèle.
   *[other] En attente de votre connexion à « { $account } ».
}
wait_account = { $time ->
    [missing] En attente d’un compte disponible pour le Fonso.
   *[other] En attente d’un compte disponible pour le Fonso. Prochaine vérification : { $time }.
}
wait_concurrency = { $time ->
    [missing] En attente du compte du Fonso, occupé par d’autres réponses.
   *[other] En attente du compte du Fonso, occupé par d’autres réponses. Prochaine vérification : { $time }.
}
wait_retry = { $time ->
    [missing] En attente avant un nouvel essai.
   *[other] En attente. Prochain essai : { $time }.
}
wait_restart = En attente du redémarrage du programme qui exécute le Fonso.
wait_account_search = En attente d’un compte disponible parmi ceux du Fonso…
wait_network = L’ordinateur du Fonso n’a pas accès à Internet pour le moment. Cela continuera tout seul.
wait_vault = Le « { -credential-vault } » de l’ordinateur du Fonso est injoignable pour le moment. Cela continuera tout seul.
wait_compaction = Libération de place dans le contexte du Fonso…
wait_context_room = En attente de place dans le contexte du Fonso…
wait_automatic = { $time ->
    [missing] Le Fonso attend. Cela continuera tout seul.
   *[other] Le Fonso attend. Cela continuera tout seul. Reprise : { $time }.
}
run_sending_again = Renvoyer le message suffira peut-être.
run_gives_up = Fin des essais : { $time }.
computer_this_start = Cet ordinateur
computer_other_start = L’autre ordinateur
computer_this_within = cet ordinateur
computer_other_within = l’autre ordinateur
model_list_withdrawn = { -cortexkit } ne fait plus confiance à sa liste de modèles d’IA.
model_list_waiting = { $computer } ne peut pas vérifier la liste des modèles d’IA pour le moment.
model_list_not_sent = { $computer } n’a pas pu vérifier la liste des modèles d’IA.
model_list_changed_before_send = Ce message n’a pas été envoyé : la liste des modèles d’IA a changé entre-temps.
model_list_run_stopped = La réponse s’est arrêtée : { -cortexkit } ne fait plus confiance à sa liste de modèles d’IA.
model_list_run_unchecked = La réponse s’est arrêtée. { $computer } n’a pas pu vérifier la liste des modèles d’IA.
model_list_run_replaced = La réponse s’est arrêtée, car la liste des modèles d’IA a changé. Envoyez un message pour continuer.
choose_model = Choisir un modèle…
model_gone_sign_in_fonso = { $model_gone_form ->
    [part] il n’y a plus ni clé ni session pour le modèle de ce Fonso
    [no_answer] Pas de réponse : il n’y a plus ni clé ni session pour le modèle de ce Fonso.
   *[sentence] Il n’y a plus ni clé ni session pour le modèle de ce Fonso.
}
model_gone_unknown_fonso = { $model_gone_form ->
    [part] le modèle de ce Fonso n’est plus disponible
    [no_answer] Pas de réponse : le modèle de ce Fonso n’est plus disponible.
   *[sentence] Le modèle de ce Fonso n’est plus disponible.
}
model_gone_sign_in_session = { $model_gone_form ->
    [part] il n’y a plus ni clé ni session pour le modèle de cette discussion
    [no_answer] Pas de réponse : il n’y a plus ni clé ni session pour le modèle de cette discussion.
   *[sentence] Il n’y a plus ni clé ni session pour le modèle de cette discussion.
}
model_gone_unknown_session = { $model_gone_form ->
    [part] le modèle de cette discussion n’est plus disponible
    [no_answer] Pas de réponse : le modèle de cette discussion n’est plus disponible.
   *[sentence] Le modèle de cette discussion n’est plus disponible.
}
model_gone_sign_in_provider = { $model_gone_form ->
    [part] { $computer ->
        [missing] il n’y a plus ni clé ni session pour { $provider }
       *[other] il n’y a plus ni clé ni session pour { $provider } sur { $computer }
    }
    [no_answer] { $computer ->
        [missing] Pas de réponse : il n’y a plus ni clé ni session pour { $provider }.
       *[other] Pas de réponse : il n’y a plus ni clé ni session pour { $provider } sur { $computer }.
    }
   *[sentence] { $computer ->
        [missing] Il n’y a plus ni clé ni session pour { $provider }.
       *[other] Il n’y a plus ni clé ni session pour { $provider } sur { $computer }.
    }
}
model_gone_unknown_model = { $model_gone_form ->
    [part] { $computer ->
        [missing] { $model } n’est plus disponible
       *[other] { $model } n’est plus disponible sur { $computer }
    }
    [no_answer] { $computer ->
        [missing] Pas de réponse : { $model } n’est plus disponible.
       *[other] Pas de réponse : { $model } n’est plus disponible sur { $computer }.
    }
   *[sentence] { $computer ->
        [missing] { $model } n’est plus disponible.
       *[other] { $model } n’est plus disponible sur { $computer }.
    }
}
spend_agent_daily_reached = En pause : le Fonso a atteint sa limite de dépenses quotidienne de { $limit }.
spend_agent_daily_short = En pause : la prochaine étape du Fonso pourrait coûter plus que ce qui reste de sa limite de dépenses quotidienne de { $limit }.
spend_agent_monthly_reached = En pause : le Fonso a atteint sa limite de dépenses mensuelle de { $limit }.
spend_agent_monthly_short = En pause : la prochaine étape du Fonso pourrait coûter plus que ce qui reste de sa limite de dépenses mensuelle de { $limit }.
spend_project_daily_reached = En pause : le projet a atteint sa limite de dépenses quotidienne de { $limit }.
spend_project_daily_short = En pause : la prochaine étape pourrait coûter plus que ce qui reste de la limite de dépenses quotidienne du projet, fixée à { $limit }.
spend_project_monthly_reached = En pause : le projet a atteint sa limite de dépenses mensuelle de { $limit }.
spend_project_monthly_short = En pause : la prochaine étape pourrait coûter plus que ce qui reste de la limite de dépenses mensuelle du projet, fixée à { $limit }.
spend_sign_in_daily_reached = En pause : la session du Fonso a atteint sa limite de dépenses quotidienne de { $limit }.
spend_sign_in_daily_short = En pause : la prochaine étape pourrait coûter plus que ce qui reste de la limite de dépenses quotidienne de la session du Fonso, fixée à { $limit }.
spend_sign_in_monthly_reached = En pause : la session du Fonso a atteint sa limite de dépenses mensuelle de { $limit }.
spend_sign_in_monthly_short = En pause : la prochaine étape pourrait coûter plus que ce qui reste de la limite de dépenses mensuelle de la session du Fonso, fixée à { $limit }.
spend_named_sign_in_daily_reached = En pause : la session « { $name } » a atteint sa limite de dépenses quotidienne de { $limit }.
spend_named_sign_in_daily_short = En pause : la prochaine étape pourrait coûter plus que ce qui reste de la limite de dépenses quotidienne de la session « { $name } », fixée à { $limit }.
spend_named_sign_in_monthly_reached = En pause : la session « { $name } » a atteint sa limite de dépenses mensuelle de { $limit }.
spend_named_sign_in_monthly_short = En pause : la prochaine étape pourrait coûter plus que ce qui reste de la limite de dépenses mensuelle de la session « { $name } », fixée à { $limit }.
spend_overall_daily_reached = En pause : votre limite de dépenses quotidienne de { $limit } est atteinte.
spend_overall_daily_short = En pause : la prochaine étape pourrait coûter plus que ce qui reste de votre limite de dépenses quotidienne de { $limit }.
spend_overall_monthly_reached = En pause : votre limite de dépenses mensuelle de { $limit } est atteinte.
spend_overall_monthly_short = En pause : la prochaine étape pourrait coûter plus que ce qui reste de votre limite de dépenses mensuelle de { $limit }.
spend_counted_today = { $held ->
    [no] Compté aujourd’hui : { $total }.
    [unreported] Dépensé ou réservé aujourd’hui : { $total }.
   *[tiny] Compté aujourd’hui : { $total }, dont moins de 0,01 $ en réserve.
}
spend_counted_month = { $held ->
    [no] Compté ce mois-ci : { $total }.
    [unreported] Dépensé ou réservé ce mois-ci : { $total }.
   *[tiny] Compté ce mois-ci : { $total }, dont moins de 0,01 $ en réserve.
}
spend_counted_today_reserved = Compté aujourd’hui : { $total }, dont { $reserved } en réserve.
spend_counted_month_reserved = Compté ce mois-ci : { $total }, dont { $reserved } en réserve.
spend_reset_today = La limite a été réinitialisée à { $clock }.
spend_reset_past = La limite a été réinitialisée { $reset_day } à { $clock }.
spend_reset_soon = La limite sera réinitialisée dans moins d’une minute.
spend_reset_minutes = La limite sera réinitialisée dans { NUMBER($minutes) } min.
spend_reset_hours = { $minutes ->
    [0] La limite sera réinitialisée dans { NUMBER($hours) } h, à { $clock }.
   *[other] La limite sera réinitialisée dans { NUMBER($hours) } h { NUMBER($minutes) } min, à { $clock }.
}
spend_reset_days = { $days ->
    [one] La limite sera réinitialisée dans { $days } jour ({ $reset_day } à { $clock }).
    [many] La limite sera réinitialisée dans { $days } de jours ({ $reset_day } à { $clock }).
   *[other] La limite sera réinitialisée dans { $days } jours ({ $reset_day } à { $clock }).
}
spend_resume_room = Le travail reprendra quand la limite laissera de la marge.
spend_resume_card = Le travail reprendra quand vous donnerez votre accord sur la carte d’approbation ou quand la limite laissera de la marge.
spend_pause_offline = { $card ->
    [shown] En pause : { -cortexkit } ne peut pas voir ce que vos autres ordinateurs ont dépensé. Vous avez choisi de suspendre les tâches qui entraînent des frais jusqu’à la reconnexion de ces ordinateurs. Cela continuera tout seul à ce moment-là, ou dès que vous donnerez votre accord dans la carte d’approbation.
   *[other] En pause : { -cortexkit } ne peut pas voir ce que vos autres ordinateurs ont dépensé. Vous avez choisi de suspendre les tâches qui entraînent des frais jusqu’à la reconnexion de ces ordinateurs. Cela continuera tout seul à ce moment-là.
}
spend_pause_unknown = { $card ->
    [shown] En pause pour le moment à cause d’une limite de dépenses. Cela continuera tout seul, ou dès que vous donnerez votre accord dans la carte d’approbation.
   *[other] En pause pour le moment à cause d’une limite de dépenses. Cela continuera tout seul.
}
spend_worker = En pause : limite de dépenses
spend_voice_limit = Pas de transcription : une limite de dépenses a été atteinte.
spend_voice_card = Pas de transcription : une limite de dépenses a été atteinte. Donnez votre accord sur la carte d’approbation, puis réessayez.
spend_voice_offline = Pas de transcription : les dépenses de vos autres ordinateurs ne peuvent pas être vérifiées pour le moment.
spend_voice_unknown = Pas de transcription : une limite de dépenses la bloque pour le moment.
spend_voice_declined = Pas de transcription : vous n’avez pas autorisé cette dépense.
spend_voice_key = Pas de transcription : la clé qui servirait à la payer a atteint sa limite de dépenses.
spend_dictation_limit = Dictée arrêtée : une limite de dépenses a été atteinte.
spend_dictation_offline = Dictée arrêtée : les dépenses de vos autres ordinateurs ne peuvent pas être vérifiées pour le moment.
spend_dictation_unknown = Dictée arrêtée : une limite de dépenses la bloque pour le moment.
spend_dictation_declined = Dictée arrêtée : vous n’avez pas autorisé cette dépense.
spend_send_changed = La vérification des dépenses portait sur une autre clé ou un autre coût. Renvoyez le message pour vérifier le coût actuel.
spend_send_declined = Vous n’avez pas autorisé la dépense liée à ce message. Il n’a donc pas été envoyé.
spend_send_limit = Message non envoyé : une limite de dépenses a été atteinte.
spend_send_offline = Message non envoyé : les dépenses de vos autres ordinateurs ne peuvent pas être vérifiées pour le moment.
spend_run_changed = Pas de réponse : la vérification des dépenses portait sur une autre clé ou un autre coût. Envoyez un nouveau message pour vérifier le coût actuel.
spend_run_declined = Vous n’avez pas autorisé la dépense liée à l’étape suivante. La réponse s’est donc arrêtée ici.
spend_run_limit = La réponse s’est arrêtée : une limite de dépenses a été atteinte.
spend_run_offline = La réponse s’est arrêtée : les dépenses de vos autres ordinateurs ne peuvent pas être vérifiées pour le moment.
account_limit = { $window ->
    [five_hour] Pas de réponse : le compte du Fonso a atteint sa limite de 5 heures.
    [seven_day] Pas de réponse : le compte du Fonso a atteint sa limite hebdomadaire.
    [monthly] Pas de réponse : le compte du Fonso a atteint sa limite mensuelle.
    [credit] Pas de réponse : le compte du Fonso a épuisé son crédit.
   *[other] Pas de réponse : le compte du Fonso a atteint sa limite d’utilisation.
}
pool_reset_today = La prochaine réinitialisation d’une limite de compte a eu lieu à { $clock }.
pool_reset_past = La prochaine réinitialisation d’une limite de compte a eu lieu { $reset_day } à { $clock }.
pool_reset_soon = Prochaine réinitialisation d’une limite de compte dans moins d’une minute.
pool_reset_minutes = Prochaine réinitialisation d’une limite de compte dans { NUMBER($minutes) } min.
pool_reset_hours = { $minutes ->
    [0] Prochaine réinitialisation d’une limite de compte dans { NUMBER($hours) } h, à { $clock }.
   *[other] Prochaine réinitialisation d’une limite de compte dans { NUMBER($hours) } h { NUMBER($minutes) } min, à { $clock }.
}
pool_reset_days = { $days ->
    [one] Prochaine réinitialisation d’une limite de compte dans { $days } jour, { $reset_day } à { $clock }.
   *[other] Prochaine réinitialisation d’une limite de compte dans { $days } jours, { $reset_day } à { $clock }.
}

account_reset_today = La réinitialisation a eu lieu à { $clock }.
account_reset_past = La réinitialisation a eu lieu { $reset_day } à { $clock }.
account_reset_soon = La réinitialisation aura lieu dans moins d’une minute.
account_reset_minutes = La réinitialisation aura lieu dans { NUMBER($minutes) } min.
account_reset_hours = { $minutes ->
    [0] La réinitialisation aura lieu dans { NUMBER($hours) } h, à { $clock }.
   *[other] La réinitialisation aura lieu dans { NUMBER($hours) } h { NUMBER($minutes) } min, à { $clock }.
}
account_reset_days = { $days ->
    [one] La réinitialisation aura lieu dans { $days } jour ({ $reset_day } à { $clock }).
    [many] La réinitialisation aura lieu dans { $days } de jours ({ $reset_day } à { $clock }).
   *[other] La réinitialisation aura lieu dans { $days } jours ({ $reset_day } à { $clock }).
}
retry_now = Nouvel essai en cours…
retry_after = { $attempt ->
    [missing] Nouvel essai dans { $span }.
   *[other] Nouvel essai dans { $span }. Essai n° { NUMBER($attempt) }.
}
spend_check_unsent = Vos dépenses n’ont pas pu être vérifiées. Ce message n’a donc pas été envoyé.
spend_check_wait = { $time ->
    [missing] En attente : vos dépenses ne peuvent pas être vérifiées pour le moment.
   *[other] En attente : vos dépenses ne peuvent pas être vérifiées pour le moment. Fin des essais : { $time }.
}
spending_unsettled_wait = En attente : le calcul des dépenses précédentes n’est pas encore terminé.
spend_check_attention = Le « { -spending-tracker } » a peut-être besoin de votre attention. S’il est désactivé, le travail continue sans limite de dépenses.
send_folder_gone = { $path ->
    [missing] Le dossier de cette discussion n’est plus là. Remettez-le en place, puis renvoyez le message.
   *[other] Cette discussion utilise le dossier { $path }, qui n’est plus là. Remettez-le en place, puis renvoyez le message.
}
send_waits_for_wake = Message en attente jusqu’au réveil du Fonso { $agent }.
send_waits_for_runner = Le programme qui exécute le Fonso redémarre. Votre message sera traité dès que ce programme sera prêt.
send_waits_for_vault = Le « { -credential-vault } » de l’ordinateur du Fonso est injoignable pour le moment. Votre message sera traité quand le coffre sera de nouveau joignable.
send_hold_line = { $until ->
    [vault] En attente du « { -credential-vault } »
    [restore] En attente de la restauration de cette discussion
   *[other] En attente de la réponse précédente
}
send_hold_vault = { $computer ->
     [here] Il est verrouillé ou encore en cours de démarrage sur l’ordinateur du Fonso. Votre message partira automatiquement dès que le coffre sera ouvert.
     [unnamed] Le « { -credential-vault } » sur l’autre ordinateur est verrouillé ou encore en cours de démarrage. Votre message partira quand le coffre sera prêt.
    *[other] Le « { -credential-vault } » sur { $computer } est verrouillé ou encore en cours de démarrage. Votre message partira quand le coffre sera prêt.
}
send_hold_auth = { $hold_form ->
    [part] la dernière réponse de ce Fonso est en pause jusqu’à ce que sa session ou sa clé fonctionne à nouveau
   *[sentence] { $fonso ->
             [missing] La dernière réponse de ce Fonso est en pause jusqu’à ce que sa session ou sa clé fonctionne à nouveau.
            *[other] La dernière réponse du Fonso { $fonso } est en pause jusqu’à ce que sa session ou sa clé fonctionne à nouveau.
        }
}
send_hold_account = { $hold_form ->
    [part] la dernière réponse de ce Fonso est en pause jusqu’à ce qu’un compte d’IA ait de la marge
   *[sentence] { $fonso ->
             [missing] La dernière réponse de ce Fonso est en pause jusqu’à ce qu’un compte d’IA ait de la marge.
            *[other] La dernière réponse du Fonso { $fonso } est en pause jusqu’à ce qu’un compte d’IA ait de la marge.
        }
}
send_hold_spending = { $hold_form ->
    [part] une limite de dépenses met en pause la dernière réponse de ce Fonso
   *[sentence] { $fonso ->
             [missing] Une limite de dépenses met en pause la dernière réponse de ce Fonso.
            *[other] Une limite de dépenses met en pause la dernière réponse du Fonso { $fonso }.
        }
}
send_hold_spend_check = { $hold_form ->
    [part] la dernière réponse de ce Fonso attend que vos dépenses puissent être vérifiées
   *[sentence] La dernière réponse de ce Fonso attend que vos dépenses puissent être vérifiées.
}
send_hold_spending_unsettled = { $hold_form ->
    [part] la dernière réponse de ce Fonso attend la fin du calcul des dépenses précédentes
   *[sentence] La dernière réponse de ce Fonso attend la fin du calcul des dépenses précédentes.
}
send_hold_tool = { $hold_form ->
    [part] la dernière réponse de ce Fonso attend une approbation
   *[sentence] { $fonso ->
             [missing] La dernière réponse de ce Fonso attend une approbation.
            *[other] La dernière réponse du Fonso { $fonso } attend une approbation.
        }
}
send_hold_restart = { $hold_form ->
    [part] la dernière réponse de ce Fonso reprendra après un redémarrage
   *[sentence] { $fonso ->
             [missing] La dernière réponse de ce Fonso reprendra après un redémarrage.
            *[other] La dernière réponse du Fonso { $fonso } reprendra après un redémarrage.
        }
}
send_hold_unknown = { $hold_form ->
    [part] la dernière réponse de ce Fonso est en pause
   *[sentence] { $fonso ->
             [missing] La dernière réponse de ce Fonso est en pause.
            *[other] La dernière réponse du Fonso { $fonso } est en pause.
        }
}
read_refused_permission = { $item ->
    [missing] Cet ordinateur n’a pas autorisé cette application à lire cette discussion.
   *[other] Cet ordinateur n’a pas autorisé cette application à lire { $item }.
}
read_refused_unsupported = { $item ->
    [missing] Sur cet ordinateur, « { $service } » ne fournit pas encore cette discussion.
   *[other] Sur cet ordinateur, « { $service } » ne fournit pas encore { $item }.
}
read_refused_gone = { $item ->
    [missing] « { $service } » n’a plus cette discussion.
   *[other] « { $service } » n’a plus { $item }.
}
read_refused_busy = Le service « { $service } » est occupé pour le moment. L’application réessaie.
read_refused_other = { $item ->
    [missing] « { $service } » n’a pas pu fournir cette discussion.
   *[other] « { $service } » n’a pas pu fournir { $item }.
}
ask_recipient_asked = { $recipient ->
    [missing] A posé une question à un autre Fonso
   *[other] A posé une question à { $recipient }
}
ask_recipient_waits = { $recipient ->
    [missing] Attend sa réponse
   *[other] Attend une réponse du Fonso { $recipient }
}
ask_recipient_answered = { $recipient ->
    [missing] { $option ->
        [missing] L’autre Fonso a répondu
       *[other] L’autre Fonso a répondu · { $option }
    }
   *[other] { $option ->
        [missing] { $recipient } a répondu
       *[other] { $recipient } a répondu · { $option }
    }
}
ask_person_answered = { $option ->
    [missing] Vous avez répondu
   *[other] Vous avez répondu · { $option }
}
ask_not_yours = { $recipient ->
    [missing] { $asker } a posé la question à un autre Fonso, pas à vous. C’est à ce Fonso de répondre.
   *[other] { $asker } a posé la question à { $recipient }, pas à vous. C’est à { $recipient } de répondre.
}
ask_checking = Vérification…
ask_not_filed = Cette question n’a pas été enregistrée.
ask_open = En attente de votre réponse
ask_pruned = Question close
ask_dismissed = Question close sans réponse
ask_cancelled = Question annulée
ask_form_default = Pas de réponse · le Fonso a continué avec les réponses recommandées
ask_question_default = { $option ->
    [missing] Pas de réponse · le Fonso a continué
   *[other] Pas de réponse · le Fonso a continué avec { $option }
}
context_unreadable = une réponse du « { -context-and-memory-manager } » que cette application ne peut pas lire : { $error }
step_no_reply_saved = Aucune réponse enregistrée
step_no_reply_saved_detail = Le programme hôte n’a enregistré aucune réponse pour cette étape. Le programme qui exécute le Fonso a donc écrit cette entrée vide.
step_written_by_runner = Écrit par le programme qui exécute le Fonso
step_written_by_runner_detail = Le programme qui exécute le Fonso a écrit cette entrée vide. Raison indiquée : { $code }.
step_failed_no_reply = Échec, pas de réponse
step_error_retry = Échec : le fournisseur du modèle n’a pas pu répondre cette fois ({ NUMBER($status) }). Renvoyer le message suffira peut-être.
step_error_refused = { $status ->
    [missing] Échec : le fournisseur du modèle a refusé cette demande.
   *[other] Échec : le fournisseur du modèle a refusé cette demande ({ NUMBER($status) }).
}
step_error_auth = Échec : le fournisseur du modèle demande une nouvelle connexion.
step_error_stopped = Échec : la réponse a été arrêtée avant d’être terminée.
step_error_length = Échec : la réponse s’est arrêtée, car elle a atteint la longueur maximale du modèle.
step_error_unknown = Échec. La raison n’est pas connue.
full_call_unreadable = L’appel d’outil complet n’a pas pu être lu.
full_call_missing = Le programme hôte n’a pas renvoyé l’appel d’outil complet.
full_message_missing = Le programme hôte n’a pas renvoyé ce message.
decimal_with_point = Écrivez-le avec un point : { $number }
file_text = Fichier texte
file_markdown = Fichier Markdown
file_pdf = PDF
file_image = Image
file_unknown = Fichier
spoken_on = { $action } { $target }
spoken_about = { $action } : { $target }
open_conversation = { $peer ->
    [missing] Ouvrir la discussion
   *[other] Ouvrir la discussion avec { $peer }
}
open_room = { $room ->
    [missing] Ouvrir le salon au message { NUMBER($sequence) }
   *[other] Ouvrir #{ $room } au message { NUMBER($sequence) }
}
open_worker = Ouvrir la fenêtre de l’agent auxiliaire
open_command_report = Lire le rapport de la commande
open_ask = Ouvrir la question
open_approval = Ouvrir la demande d’approbation
open_notice = Lire l’avis
model_fallback_label = { $answering } a répondu à la place du modèle { $requested }
model_fallback_unspecified = { $answering } a répondu à la place du modèle { $requested }.
model_fallback_this = { $cyber ->
    [reported] { $answering } a répondu après le refus de cette demande par { $requested } pour des raisons de cybersécurité.
   *[other] { $answering } a répondu après le refus de cette demande par { $requested }.
}
model_fallback_earlier = { $cyber ->
    [reported] { $answering } a répondu après le refus d’une demande précédente par { $requested } pour des raisons de cybersécurité.
   *[other] { $answering } a répondu après le refus d’une demande précédente par { $requested }.
}
