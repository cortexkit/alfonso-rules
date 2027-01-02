network_clock_wrong = { $at ->
        [missing] L’horloge de cet ordinateur est peut-être mal réglée.
       *[other] L’horloge de cet ordinateur est peut-être mal réglée. Elle indique ceci : { $at }.
    }
    .help = Réglez l’horloge, puis réessayez.

account_deletion_pending = { $at ->
        [missing] Votre compte { -cortexkit } est en attente de suppression.
       *[other] Votre compte { -cortexkit } est en attente de suppression. Il ne sera pas supprimé avant le { DAY($at) }.
    }
    .help = Arrêtez la suppression si vous voulez garder votre compte.
account_has_no_password = { $computer ->
        [here] Votre compte utilisateur sur cet ordinateur n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
        [unnamed] Votre compte utilisateur sur l’ordinateur n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
       *[other] Votre compte utilisateur sur { $computer } n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
    }
    .help = Donnez-lui un mot de passe, puis réessayez.
administrator_needed = { $computer ->
        [here] Votre compte utilisateur sur cet ordinateur n’a pas le droit de faire cette modification.
        [unnamed] Votre compte utilisateur sur l’ordinateur n’a pas le droit de faire cette modification.
       *[other] Votre compte utilisateur sur { $computer } n’a pas le droit de faire cette modification.
    }
    .help = Une personne qui a un compte administrateur sur l’ordinateur peut terminer la configuration initiale.
agent_bad_command = L’assistant de diagnostic ne peut pas faire cela en ce moment.
agent_busy = L’assistant de diagnostic est encore en train de répondre.
    .help = Attendez la réponse ou arrêtez-la.
agent_failed = L’assistant de diagnostic n’a pas pu continuer.
    .help = Si vous avez encore besoin d’aide, commencez une nouvelle conversation avec lui.
agent_provider_failed = Le fournisseur d’IA n’a pas répondu à la question que vous avez posée à l’assistant de diagnostic.
    .help = Réessayez plus tard.
agent_setup_failed = L’assistant de diagnostic n’a pas pu être installé.
    .help = Vérifiez la connexion internet, puis réessayez.
agent_sign_in_failed = L’assistant de diagnostic n’a pas pu utiliser la nouvelle session.
    .help = Vérifiez que c’est le bon compte ou la bonne clé, puis réessayez.
agent_sign_in_needed = L’assistant de diagnostic a besoin de sa propre session.
    .help = Connectez-vous à un compte pour lui, ou donnez-lui une clé d’API.
already_opened = La configuration initiale a déjà ouvert l’application une fois et ne peut pas la vérifier à nouveau.
    .help = Ouvrez l’application vous-même.
app_being_placed = La nouvelle version de l’application est en cours d’installation.
app_changed = { $app ->
        [missing] Une application a été modifiée après son installation.
       *[other] L’application { $app } a été modifiée après son installation.
    }
    .help = Relancez la configuration initiale. Elle remettra la bonne application en place.
app_did_not_open = L’application a passé la vérification, mais ne s’est pas ouverte.
    .help = Essayez encore une fois de l’ouvrir.
app_files_differ = Les fichiers de l’application ne sont pas ceux qui ont été téléchargés et vérifiés, donc l’application n’a pas été ouverte.
    .help = Relancez la configuration initiale avant d’ouvrir l’application. Elle remettra la bonne en place.
app_is_open = L’application ou une partie de celle-ci est encore en marche, donc la nouvelle version n’est pas encore installée.
    .help = Quittez l’application. La nouvelle version pourra ensuite être installée.
app_link_changed = { $app ->
        [missing] Une application ouvre maintenant un autre programme que celui qui a été installé.
       *[other] L’application { $app } ouvre maintenant un autre programme que celui qui a été installé.
    }
    .help = Relancez la configuration initiale. Elle remettra la bonne application en place.
app_missing = { $app ->
        [missing] Une application qui était installée est maintenant introuvable.
       *[other] L’application { $app } était installée, mais elle est maintenant introuvable.
    }
    .help = Relancez la configuration initiale. Elle remettra la bonne application en place.
app_not_placed = La nouvelle version de l’application a été téléchargée, mais n’a pas pu être installée.
    .help = Relancez la mise à jour.
app_only = Le niveau de sécurité ne permet pas de regrouper vos ordinateurs de cette manière.
    .help = Faites-le dans Alfonso.
app_state_unknown = On ne savait pas si l’application était ouverte, donc la mise à jour n’y a pas touché.
    .help = La nouvelle version de l’application arrivera avec la prochaine mise à jour.
approval_timed_out = Personne n’a répondu à temps à « Confirmez que c’est vous ».
    .help = Réessayez et répondez à la question.
approved_settings_unreadable = { -cortexkit } n’arrive pas à lire les réglages que vous avez approuvés.
    .help = Approuvez à nouveau les réglages.
asked_too_often = La réponse à « Confirmez que c’est vous » vient d’être négative. Il faut donc attendre avant d’afficher une nouvelle question.
    .help = { $wait ->
        [missing] Réessayez dans un instant.
       *[other] Réessayez dans { $wait }.
    }
backup_not_possible = { -cortexkit } n’a pas pu faire de sauvegarde avant la mise à jour, donc rien n’a été mis à jour.
    .help = Vérifiez que le disque n’est pas plein avant de décider de faire la mise à jour sans sauvegarde.
bad_args = Cette version de { -cortexkit } ne comprend pas la demande, donc elle ne peut pas regrouper vos ordinateurs.
    .help = Mettez { -cortexkit } à jour.
bootstrap_release_mismatch = Ce programme d’installation ne correspond pas à la version de { -cortexkit } qu’il doit installer.
    .help = Téléchargez le programme d’installation le plus récent et lancez celui-ci.
cancel_hub_has_other_members = { $computer ->
        [here] Cet ordinateur ne peut pas redevenir son propre ordinateur principal.
        [unnamed] L’ordinateur ne peut pas redevenir son propre ordinateur principal.
       *[other] { $computer } ne peut pas redevenir son propre ordinateur principal.
    }
    .help = Regardez quels ordinateurs l’utilisent comme ordinateur principal et s’il est encore regroupé avec d’autres.
cancel_hub_move_held = Le changement d’ordinateur principal n’est pas encore terminé.
    .help = Attendez qu’il soit terminé, puis réessayez.
cancel_hub_unavailable = Le regroupement de vos ordinateurs ne peut pas encore être annulé, car il n’y a pas de connexion à votre ordinateur principal.
    .help = Réessayez dans un instant.
cancel_join_changed = Quelque chose a changé dans le regroupement de vos ordinateurs pendant l’attente de la confirmation.
    .help = Réessayez d’annuler le regroupement.
cancel_pending = { $computer ->
        [here] Cet ordinateur est en train de redevenir son propre ordinateur principal.
        [unnamed] L’ordinateur est en train de redevenir son propre ordinateur principal.
       *[other] { $computer } est en train de redevenir son propre ordinateur principal.
    }
    .help = Pour voir le résultat, relancez la commande d’annulation du regroupement.
cancel_unavailable = { $computer ->
        [here] Avec cette version de { -cortexkit }, cet ordinateur ne peut pas redevenir son propre ordinateur principal.
        [unnamed] Avec cette version de { -cortexkit }, l’ordinateur ne peut pas redevenir son propre ordinateur principal.
       *[other] Avec cette version de { -cortexkit }, { $computer } ne peut pas redevenir son propre ordinateur principal.
    }
    .help = Mettez { -cortexkit } à jour.
cancel_unconfirmed = On ne sait pas si le regroupement de vos ordinateurs a été annulé.
    .help = Regardez quel ordinateur principal vous utilisez avant de réessayer.
cancel_verify_declined = Le regroupement de vos ordinateurs n’a pas été annulé, car il n’a pas été confirmé que c’est vous.
    .help = Si vous voulez l’annuler, réessayez et répondez à la question.
cancel_verify_unavailable = { $computer ->
        [here] Le regroupement de vos ordinateurs n’a pas été annulé, car « Confirmez que c’est vous » n’a pas pu s’afficher sur cet ordinateur.
        [unnamed] Le regroupement de vos ordinateurs n’a pas été annulé, car « Confirmez que c’est vous » n’a pas pu s’afficher sur l’ordinateur.
       *[other] Le regroupement de vos ordinateurs n’a pas été annulé, car « Confirmez que c’est vous » n’a pas pu s’afficher sur { $computer }.
    }
    .help = Réessayez quand vous serez devant l’ordinateur concerné.
cannot_verify = { $computer ->
        [here] « Confirmez que c’est vous » n’a pas pu s’afficher sur cet ordinateur, donc rien n’a été approuvé.
        [unnamed] « Confirmez que c’est vous » n’a pas pu s’afficher sur l’ordinateur, donc rien n’a été approuvé.
       *[other] « Confirmez que c’est vous » n’a pas pu s’afficher sur { $computer }, donc rien n’a été approuvé.
    }
    .help = Réessayez. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
check_diagnostic = { $module ->
        [missing] La vérification a noté des détails qui peuvent être utiles si vous demandez de l’aide.
       *[other] La vérification a noté des détails sur « { $module } » qui peuvent être utiles si vous demandez de l’aide.
    }
check_failed = { $module ->
        [missing] Une partie de la vérification n’a pas pu être terminée.
       *[other] La vérification de « { $module } » n’a pas pu être terminée.
    }
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
check_skipped = { $module ->
        [missing] Une partie de la vérification n’a pas été faite en entier.
       *[other] La vérification de « { $module } » n’a pas été faite en entier.
    }
check_timed_out = { $module ->
        [missing] Une partie de la vérification a pris trop de temps.
       *[other] La vérification de « { $module } » a pris trop de temps.
    }
    .help = Dans un instant, laissez { -cortexkit } se vérifier lui-même encore une fois.
ckni = Pour regrouper vos ordinateurs, il faut répondre à des questions, et ce programme ne peut pas vous les poser.
    .help = Faites-le dans Alfonso.
computer_not_supported = { -cortexkit } n’est pas disponible pour ce type d’ordinateur.
computer_unavailable = { $computer ->
        [missing] L’ordinateur n’est pas joignable. Il est peut-être éteint, en veille ou hors ligne.
        [unnamed] L’ordinateur n’est pas joignable. Il est peut-être éteint, en veille ou hors ligne.
       *[other] { $computer } n’est pas joignable. Il est peut-être éteint, en veille ou hors ligne.
    }
    .help = Vérifiez qu’il est allumé et connecté, puis réessayez.
contents_unread = { $computer ->
        [here] { -cortexkit } n’a pas pu savoir quels Fonsos et projets se trouvent sur cet ordinateur.
        [unnamed] { -cortexkit } n’a pas pu savoir quels Fonsos et projets se trouvent sur l’ordinateur.
       *[other] { -cortexkit } n’a pas pu savoir quels Fonsos et projets se trouvent sur { $computer }.
    }
    .help = Réessayez dans un instant.
core_update_incomplete = { $updated ->
        [missing] { $not_updated ->
                [missing] Le service { -cortexkit } est à jour, mais le programme « ck » a toujours son ancienne version.
               *[other] Le service { -cortexkit } est à jour, mais le programme « ck » a toujours son ancienne version. Parties pas encore mises à jour : { $not_updated }.
            }
       *[other] { $not_updated ->
                [missing] Le service { -cortexkit } est à jour, mais le programme « ck » a toujours son ancienne version. Parties déjà mises à jour : { $updated }.
               *[other] Le service { -cortexkit } est à jour, mais le programme « ck » a toujours son ancienne version. Parties déjà mises à jour : { $updated }. Parties pas encore mises à jour : { $not_updated }.
            }
    }
    .help = Relancez la mise à jour pour la terminer.
daemon_busy = Le service { -cortexkit } est en marche, mais n’a pas répondu à temps.
    .help = Dans un instant, laissez { -cortexkit } se vérifier lui-même encore une fois.
daemon_connection_lost = La connexion au service { -cortexkit } a été perdue pendant la vérification.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois.
daemon_cpu_high = Le service { -cortexkit } occupe le processeur plus que d’habitude. Vous n’avez rien à faire.
daemon_not_answering = Le service { -cortexkit } ne répond pas.
    .help = Relancez le service. Si cela continue, demandez de l’aide sur cortexkit.io/support.
daemon_override_not_answering = Le service { -cortexkit } choisi pour cette vérification ne répond pas.
    .help = Vérifiez que le bon a été choisi.
declined = Vos ordinateurs n’ont pas été regroupés, car il n’a pas été confirmé que c’est vous.
    .help = Réessayez et répondez à la question.
devices_unavailable = Vos ordinateurs associés ne peuvent pas encore être affichés, car « { -connected-devices } » n’a pas répondu.
    .help = Réessayez dans un instant.
disk_low_space = { $free ->
        [missing] Le disque qu’utilise { -cortexkit } est presque plein.
       *[other] Le disque qu’utilise { -cortexkit } est presque plein. Il ne reste que { $free } de libre.
    }
    .help = Libérez de la place.
disk_too_full = { $needed ->
        [missing] Il n’y a pas assez d’espace libre sur le disque.
       *[other] Il n’y a pas assez d’espace libre sur le disque. Il en faut { $needed }.
    }
    .help = Libérez de la place, puis réessayez.
doctor_context_refused = La vérification n’a pas pu utiliser les informations supplémentaires qu’elle a reçues.
    .help = Laissez { -cortexkit } se vérifier lui-même sans ces informations.
doctor_nested_fix_refused = L’assistant de diagnostic ne peut pas lancer cette réparation lui-même.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois, et choisissez la réparation à ce moment-là.
doctor_usage = La vérification a été lancée avec des options qui manquent ou qui ne vont pas ensemble.
    .help = Regardez quelles options existent.
download_damaged = Le fichier téléchargé est endommagé ou n’est pas le bon.
    .help = Téléchargez-le à nouveau.
download_failed = Le téléchargement ne s’est pas terminé.
    .help = Vérifiez la connexion internet, puis réessayez.
download_missing = La configuration initiale ne peut pas vérifier l’application, car le fichier téléchargé n’est plus là.
    .help = Ouvrez l’application vous-même.
drain_press_r = Appuyez sur R pour redémarrer cette partie maintenant.
drain_restarting_now = « { $module } » redémarre maintenant. Seul ce qui est en cours de rédaction sera rédigé à nouveau.
drain_time = { $unit ->
        [second] { $count ->
                [one] { $count } seconde
                [many] { $count } de secondes
               *[other] { $count } secondes
            }
       *[other] { $count ->
                [one] { $count } minute
                [many] { $count } de minutes
               *[other] { $count } minutes
            }
    }
drain_wait_general = « { $module } » termine le travail en cours avant de redémarrer. Cela peut durer encore { $left } au maximum.
drain_wait_legacy = « { $module } » termine le travail en cours avant de redémarrer. Cela peut durer { $limit } au maximum.
drain_wait_named = { $phase ->
        [answer] « { $module } » attend seulement la fin de l’étape en cours pour chaque tâche avant de redémarrer : { $work }. La rédaction de la réponse la plus ancienne a commencé il y a { $age }. Il reste au maximum { $left } d’attente.
        [tool] « { $module } » attend seulement la fin de l’étape en cours pour chaque tâche avant de redémarrer : { $work }. L’appel d’outil le plus ancien est en cours depuis { $age }. Il reste au maximum { $left } d’attente.
       *[other] « { $module } » attend seulement la fin de l’étape en cours pour chaque tâche avant de redémarrer : { $work }. Le travail a commencé il y a { $age }. Il reste au maximum { $left } d’attente.
    }
drain_work_count = { $kind ->
        [chat] { $count ->
                [0] des réponses
                [1] une réponse
                [many] { $count } de réponses
               *[other] { $count } réponses
            }
        [worker] { $count ->
                [0] des tâches d’agents auxiliaires
                [1] une tâche d’un agent auxiliaire
                [many] { $count } de tâches d’agents auxiliaires
               *[other] { $count } tâches d’agents auxiliaires
            }
        [consultation] { $count ->
                [0] des consultations
                [1] une consultation
                [many] { $count } de consultations
               *[other] { $count } consultations
            }
        [side_question] { $count ->
                [0] des questions à part
                [1] une question à part
                [many] { $count } de questions à part
               *[other] { $count } questions à part
            }
        [automation] { $count ->
                [0] des automatisations
                [1] une automatisation
                [many] { $count } d’automatisations
               *[other] { $count } automatisations
            }
        [summary] { $count ->
                [0] des résumés
                [1] un résumé
                [many] { $count } de résumés
               *[other] { $count } résumés
            }
       *[other] { $count ->
                [0] d’autres tâches
                [1] une autre tâche
                [many] { $count } d’autres tâches
               *[other] { $count } autres tâches
            }
    }
drain_work_more = { $count ->
        [0] d’autres tâches
        [1] une autre tâche
        [many] { $count } d’autres tâches
       *[other] { $count } autres tâches
    }
files_not_saved = La configuration initiale n’a pas pu enregistrer un fichier dont elle a besoin.
    .help = Vérifiez que le disque n’est pas plein et que votre compte a le droit d’y enregistrer des fichiers. Réessayez ensuite.
fix_applied = La partie signale que la réparation est faite.
fix_failed = La partie n’a pas pu faire la réparation.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois.
fix_finding_gone = Le problème que cette réparation devait régler n’existe plus.
fix_no_result = On ne sait pas si la réparation a fonctionné, car la partie n’a pas signalé de résultat.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois avant de tenter à nouveau la réparation.
fix_not_available = Il n’y a pas de réparation à choisir pour ce problème.
    .help = Lisez ce que la vérification conseille.
fix_not_safe_to_run = La réparation n’a pas été faite, car cela aurait été risqué.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois avant de tenter à nouveau la réparation.
fix_not_verified = La partie n’a pas pu être arrêtée pour la réparation, car il n’a pas été confirmé que c’est vous.
    .help = Réessayez et répondez à la question.
fix_plan_changed = La réparation ferait maintenant autre chose que ce que vous avez regardé.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois et regardez la nouvelle réparation.
fix_program_changed = Le programme de la partie a changé entre-temps, donc la réparation n’a pas été lancée.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois avant de tenter à nouveau la réparation.
fix_refused = La partie a refusé de faire la réparation.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois avant de tenter à nouveau la réparation.
fix_restart_failed = Après la réparation, la partie n’a pas pu être remise dans son état d’avant : en marche ou arrêtée.
    .help = Regardez si elle est en marche, et démarrez-la si vous en avez besoin.
fix_risky_not_allowed = Cette réparation comporte des risques, donc elle ne se fait que si vous l’autorisez.
    .help = Lisez ce qu’elle fait avant de l’autoriser.
fix_stop_failed = La partie n’a pas pu être arrêtée pour la réparation.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois avant de tenter à nouveau la réparation.
folder_has_unknown_files = { $folder ->
        [missing] Le dossier prévu pour { -cortexkit } n’est pas vide, et la configuration initiale ne reconnaît pas ce qu’il contient.
       *[other] Le dossier { $folder } prévu pour { -cortexkit } n’est pas vide, et la configuration initiale ne reconnaît pas ce qu’il contient.
    }
folder_permissions = { $computer ->
        [here] D’autres comptes de cet ordinateur ont peut-être accès à des fichiers de { -cortexkit }.
        [unnamed] D’autres comptes de l’ordinateur ont peut-être accès à des fichiers de { -cortexkit }.
       *[other] D’autres comptes de { $computer } ont peut-être accès à des fichiers de { -cortexkit }.
    }
    .help = Faites en sorte que seul votre propre compte utilisateur puisse ouvrir les fichiers et les dossiers de { -cortexkit }.
fonso_stays_behind = { $fonso ->
        [missing] { $name ->
                [missing] Un Fonso ne fait pas partie du regroupement et reste au même endroit.
               *[other] { $name } ne fait pas partie du regroupement et reste au même endroit.
            }
        [unnamed] Un Fonso ne fait pas partie du regroupement et reste au même endroit.
       *[other] { $fonso } ne fait pas partie du regroupement et reste au même endroit.
    }
    .help = { $computer ->
        [missing] { $computer_name ->
                [missing] Ce Fonso fonctionne sur un autre ordinateur.
               *[other] Ce Fonso fonctionne sur { $computer_name }.
            }
        [unnamed] Ce Fonso fonctionne sur un autre ordinateur.
       *[other] Ce Fonso fonctionne sur { $computer }.
    }
hub_change_refused = « { -connected-devices } » a refusé de passer à l’autre ordinateur principal.
    .help = Regardez s’il y a des mises à jour sur tous vos ordinateurs, puis réessayez.
hub_change_unconfirmed = On ne sait pas quel ordinateur principal vous utilisez maintenant.
    .help = Vérifiez-le avant de réessayer.
hub_changed = { $computer ->
        [missing] L’autre ordinateur est passé à un autre ordinateur principal pendant que vous regroupiez les deux.
        [unnamed] L’autre ordinateur est passé à un autre ordinateur principal pendant que vous regroupiez les deux.
       *[other] { $computer } est passé à un autre ordinateur principal pendant que vous regroupiez les deux.
    }
    .help = Réessayez et regardez à nouveau ce qui vient avec l’ordinateur.
hub_not_named = { $computer ->
        [missing] L’autre ordinateur n’a pas encore dit quel ordinateur principal il utilise.
        [unnamed] L’autre ordinateur n’a pas encore dit quel ordinateur principal il utilise.
       *[other] { $computer } n’a pas encore dit quel ordinateur principal il utilise.
    }
    .help = Vérifiez qu’il est allumé et connecté, puis réessayez.
hub_peer_away = { $computer ->
        [here] { $main_computer ->
                [missing] Cet ordinateur n’a pas de connexion à votre ordinateur principal. Tant qu’elle n’est pas revenue, rien ne change dans les projets partagés sur cet ordinateur.
                [unnamed] Cet ordinateur n’a pas de connexion à votre ordinateur principal. Tant qu’elle n’est pas revenue, rien ne change dans les projets partagés sur cet ordinateur.
               *[other] Cet ordinateur n’a pas de connexion à { $main_computer }, votre ordinateur principal. Tant qu’elle n’est pas revenue, rien ne change dans les projets partagés sur cet ordinateur.
            }
        [unnamed] { $main_computer ->
                [missing] L’ordinateur n’a pas de connexion à votre ordinateur principal. Tant qu’elle n’est pas revenue, rien ne change dans les projets partagés sur l’ordinateur.
                [unnamed] L’ordinateur n’a pas de connexion à votre ordinateur principal. Tant qu’elle n’est pas revenue, rien ne change dans les projets partagés sur l’ordinateur.
               *[other] L’ordinateur n’a pas de connexion à { $main_computer }, votre ordinateur principal. Tant qu’elle n’est pas revenue, rien ne change dans les projets partagés sur l’ordinateur.
            }
       *[other] { $main_computer ->
                [missing] { $computer } n’a pas de connexion à votre ordinateur principal. Tant qu’elle n’est pas revenue, rien ne change dans les projets partagés sur { $computer }.
                [unnamed] { $computer } n’a pas de connexion à votre ordinateur principal. Tant qu’elle n’est pas revenue, rien ne change dans les projets partagés sur { $computer }.
               *[other] { $computer } n’a pas de connexion à { $main_computer }, votre ordinateur principal. Tant qu’elle n’est pas revenue, rien ne change dans les projets partagés sur { $computer }.
            }
    }
    .help = Vérifiez que votre ordinateur principal est allumé et connecté.
hub_signed_out = { $computer ->
        [here] { $main_computer ->
                [missing] La session de votre compte { -cortexkit } sur cet ordinateur a pris fin, ce qui empêche la connexion à votre ordinateur principal.
                [unnamed] La session de votre compte { -cortexkit } sur cet ordinateur a pris fin, ce qui empêche la connexion à votre ordinateur principal.
               *[other] La session de votre compte { -cortexkit } sur cet ordinateur a pris fin, ce qui empêche la connexion à { $main_computer }, votre ordinateur principal.
            }
        [unnamed] { $main_computer ->
                [missing] La session de votre compte { -cortexkit } sur l’ordinateur a pris fin, ce qui empêche la connexion à votre ordinateur principal.
                [unnamed] La session de votre compte { -cortexkit } sur l’ordinateur a pris fin, ce qui empêche la connexion à votre ordinateur principal.
               *[other] La session de votre compte { -cortexkit } sur l’ordinateur a pris fin, ce qui empêche la connexion à { $main_computer }, votre ordinateur principal.
            }
       *[other] { $main_computer ->
                [missing] La session de votre compte { -cortexkit } sur { $computer } a pris fin, ce qui empêche la connexion à votre ordinateur principal.
                [unnamed] La session de votre compte { -cortexkit } sur { $computer } a pris fin, ce qui empêche la connexion à votre ordinateur principal.
               *[other] La session de votre compte { -cortexkit } sur { $computer } a pris fin, ce qui empêche la connexion à { $main_computer }, votre ordinateur principal.
            }
    }
    .help = { $computer ->
        [here] Reconnectez-vous à votre compte sur cet ordinateur.
        [unnamed] Reconnectez-vous à votre compte sur l’ordinateur.
       *[other] Reconnectez-vous à votre compte sur { $computer }.
    }
guards_pending = Vos ordinateurs ne peuvent pas encore être synchronisés, car une partie de { -cortexkit } sur cet ordinateur n’a pas mis en pause les autorisations valables sur tous vos ordinateurs.
    .help = Mettez à jour { -cortexkit } sur cet ordinateur, puis réessayez.
hub_unavailable = { $computer ->
        [missing] Votre ordinateur principal n’a pas répondu.
        [unnamed] Votre ordinateur principal n’a pas répondu.
       *[other] { $computer }, votre ordinateur principal, n’a pas répondu.
    }
    .help = Vérifiez qu’il est allumé et connecté, puis réessayez.
hub_unknown = { $computer ->
        [missing] On ne sait pas quel ordinateur principal l’autre ordinateur utilise.
        [unnamed] On ne sait pas quel ordinateur principal l’autre ordinateur utilise.
       *[other] On ne sait pas quel ordinateur principal { $computer } utilise.
    }
    .help = Regardez s’il y a des mises à jour sur tous vos ordinateurs, puis réessayez.
hub_verify_busy = Une question « Confirmez que c’est vous » posée plus tôt attend encore une réponse.
    .help = Répondez à cette question ou fermez-la, puis réessayez.
hub_verify_needs_password = { $computer ->
        [here] Votre compte utilisateur sur cet ordinateur n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
        [unnamed] Votre compte utilisateur sur l’ordinateur n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
       *[other] Votre compte utilisateur sur { $computer } n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
    }
    .help = Donnez-lui un mot de passe, puis réessayez.
hub_verify_needs_service = { $computer ->
        [here] « Confirmez que c’est vous » ne fonctionne pas sur cet ordinateur, car la partie de Linux qui demande les mots de passe est absente.
        [unnamed] « Confirmez que c’est vous » ne fonctionne pas sur l’ordinateur, car la partie de Linux qui demande les mots de passe est absente.
       *[other] « Confirmez que c’est vous » ne fonctionne pas sur { $computer }, car la partie de Linux qui demande les mots de passe est absente.
    }
    .help = Une personne qui a un compte administrateur sur l’ordinateur peut l’installer. Le paquet s’appelle « polkitd » sur Ubuntu et Debian, et « polkit » sur Fedora et Red Hat. Le bureau a aussi besoin de sa propre fenêtre pour les mots de passe, par exemple « polkit-kde-agent-1 ». Réessayez ensuite.
hub_verify_needs_setup = { $computer ->
        [here] Cet ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
        [unnamed] L’ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
       *[other] { $computer } n’est pas encore configuré pour « Confirmez que c’est vous ».
    }
    .help = Relancez la configuration initiale. Elle complétera ce qui manque.
hub_verify_no_presence = { $computer ->
        [here] « Confirmez que c’est vous » n’a pas pu s’afficher sur cet ordinateur.
        [unnamed] « Confirmez que c’est vous » n’a pas pu s’afficher sur l’ordinateur.
       *[other] « Confirmez que c’est vous » n’a pas pu s’afficher sur { $computer }.
    }
    .help = Déverrouillez son écran, puis réessayez directement sur l’ordinateur.
hub_verify_root_user = { $computer ->
        [here] { -cortexkit } fonctionne sur cet ordinateur avec le compte « root », et « Confirmez que c’est vous » ne marche pas avec ce compte.
        [unnamed] { -cortexkit } fonctionne sur l’ordinateur avec le compte « root », et « Confirmez que c’est vous » ne marche pas avec ce compte.
       *[other] { -cortexkit } fonctionne sur { $computer } avec le compte « root », et « Confirmez que c’est vous » ne marche pas avec ce compte.
    }
    .help = Installez et utilisez { -cortexkit } avec votre propre compte utilisateur.
hub_verify_timed_out = Personne n’a répondu à temps à « Confirmez que c’est vous ».
    .help = Réessayez et répondez à la question.
install_layout_old = Le programme « ck » est encore à son ancien emplacement sur le disque.
    .help = Relancez la configuration initiale. Elle mettra le programme à son nouvel emplacement.
install_records_unreadable = { -cortexkit } ne peut pas être mis à jour, car la liste de ce qui est installé est illisible.
    .help = Laissez { -cortexkit } se vérifier lui-même, puis réessayez.
installation_needs_repair = { $computer ->
        [here] Il y a un problème avec { -cortexkit } sur cet ordinateur, donc la configuration initiale ne peut pas encore le modifier.
        [unnamed] Il y a un problème avec { -cortexkit } sur l’ordinateur, donc la configuration initiale ne peut pas encore le modifier.
       *[other] Il y a un problème avec { -cortexkit } sur { $computer }, donc la configuration initiale ne peut pas encore le modifier.
    }
    .help = Laissez { -cortexkit } se vérifier lui-même et utilisez les réparations qu’il propose. Réessayez ensuite.
installer_too_new = La version qui peut être téléchargée en ce moment est trop ancienne pour ce programme d’installation.
    .help = Réessayez plus tard.
intel_local_ai_unavailable = { $computer ->
        [here] « { -local-ai-engine } » a besoin d’un Mac avec une puce Apple. Sur cet ordinateur, la recherche trouve les mots exacts. Un fournisseur en ligne traite la voix.
        [unnamed] « { -local-ai-engine } » a besoin d’un Mac avec une puce Apple. Sur l’ordinateur, la recherche trouve les mots exacts. Un fournisseur en ligne traite la voix.
       *[other] « { -local-ai-engine } » a besoin d’un Mac avec une puce Apple. Sur { $computer }, la recherche trouve les mots exacts. Un fournisseur en ligne traite la voix.
    }
intel_packages_pending = { -cortexkit } pour les Mac avec une puce Intel est en préparation. Téléchargement pas encore disponible : { $parts }.
issue_no_targets = Il n’y a aucun rapport qui puisse être publié sur GitHub.
issue_not_confirmed = On ne sait pas si le rapport a été publié sur GitHub.
    .help = Regardez sur GitHub s’il y est avant de réessayer.
issue_preview_changed = Le rapport a changé depuis l’aperçu, ou il irait maintenant ailleurs.
    .help = Regardez un nouvel aperçu.
issue_sign_in_unavailable = Le rapport n’a pas pu être publié, car GitHub CLI n’est connecté à aucun compte.
    .help = Connectez-vous dans GitHub CLI, puis réessayez.
join_agent_archived_in_fleet = Un Fonso qui devait venir aussi est archivé sur un autre de vos ordinateurs.
    .help = Sortez-le des archives sur cet autre ordinateur, puis réessayez.
join_agent_conflict = Un Fonso qui devait venir a un autre rôle sur vos autres ordinateurs, ou y dépend d’un autre Fonso.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
join_agent_held_in_fleet = Un Fonso qui devait venir fonctionne déjà sur un autre de vos ordinateurs.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
join_agent_name_unavailable = { $computer ->
        [here] Aucun nom libre n’a été trouvé pour l’un des Fonsos de cet ordinateur.
        [unnamed] Aucun nom libre n’a été trouvé pour l’un des Fonsos de l’ordinateur.
       *[other] Aucun nom libre n’a été trouvé pour l’un des Fonsos de { $computer }.
    }
    .help = Donnez-lui un autre nom, puis réessayez.
join_agent_retired_in_fleet = { $computer ->
        [here] Un Fonso qui travaille sur cet ordinateur est à la retraite sur vos autres ordinateurs.
        [unnamed] Un Fonso qui travaille sur l’ordinateur est à la retraite sur vos autres ordinateurs.
       *[other] Un Fonso qui travaille sur { $computer } est à la retraite sur vos autres ordinateurs.
    }
    .help = { $computer ->
        [here] Mettez-le aussi à la retraite sur cet ordinateur, puis réessayez.
        [unnamed] Mettez-le aussi à la retraite sur l’ordinateur, puis réessayez.
       *[other] Mettez-le aussi à la retraite sur { $computer }, puis réessayez.
    }
join_archived_agents_present = { $computer ->
        [here] Un Fonso de cet ordinateur est archivé, donc il ne peut pas venir.
        [unnamed] Un Fonso de l’ordinateur est archivé, donc il ne peut pas venir.
       *[other] Un Fonso de { $computer } est archivé, donc il ne peut pas venir.
    }
    .help = Faites-le d’abord revenir des archives, puis réessayez.
join_hub_replaced = Vous utilisez maintenant un autre ordinateur principal qu’au début du regroupement de vos ordinateurs.
    .help = Choisissez à nouveau l’ordinateur principal précédent, puis réessayez.
join_member_removed = { $computer ->
        [here] Cet ordinateur a été retiré du groupe de vos ordinateurs il y a quelque temps.
        [unnamed] L’ordinateur a été retiré du groupe de vos ordinateurs il y a quelque temps.
       *[other] { $computer } a été retiré du groupe de vos ordinateurs il y a quelque temps.
    }
    .help = Autorisez-le à nouveau sur l’un d’eux, puis réessayez.
join_not_cancellable = Le regroupement de vos ordinateurs a déjà commencé et ne peut plus être annulé.
join_record_refused = Vos autres ordinateurs n’ont pas accepté quelque chose qui devait venir.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
join_residence_unknown = { $computer ->
        [here] { -cortexkit } ne sait pas encore avec certitude quels Fonsos fonctionnent sur cet ordinateur.
        [unnamed] { -cortexkit } ne sait pas encore avec certitude quels Fonsos fonctionnent sur l’ordinateur.
       *[other] { -cortexkit } ne sait pas encore avec certitude quels Fonsos fonctionnent sur { $computer }.
    }
    .help = Réessayez dans un instant.
join_unconfirmed = On ne sait pas si le regroupement de vos ordinateurs a commencé.
    .help = Regardez quel ordinateur principal vous utilisez avant de réessayer.
list_not_usable = La liste des nouvelles versions n’a pas pu être utilisée.
    .help = Réessayez plus tard.
lists_parted = { $computer ->
        [missing] Vos ordinateurs ne sont plus synchronisés : chacun a modifié vos Fonsos et vos projets de son côté. Rien n’est perdu.
        [unnamed] Vos ordinateurs ne sont plus synchronisés : chacun a modifié vos Fonsos et vos projets de son côté. Rien n’est perdu.
       *[other] { $computer } n’est plus synchronisé avec vos autres ordinateurs : chacun a modifié vos Fonsos et vos projets de son côté. Rien n’est perdu.
    }
    .help = Mettez à jour « { -fonsos-and-projects } », puis réessayez.
permission_recovery_unavailable = Pour récupérer les autorisations, il faut une version plus récente d’« { -connected-devices } ».
    .help = Mettez à jour « { -connected-devices } », puis réessayez.
split_blocked = Vos ordinateurs n’ont pas été resynchronisés.
    .help = Réessayez. Si cela ne fonctionne toujours pas, envoyez un rapport de diagnostic.
split_report_changed = Vos Fonsos ou vos projets ont encore changé pendant que vous consultiez les différences.
    .help = Consultez les nouvelles différences avant de resynchroniser vos ordinateurs.
message_hub_missing = Les salons, les dossiers et les souvenirs ne peuvent pas encore être partagés, car aucun de vos ordinateurs n’est l’ordinateur principal.
    .help = Choisissez votre ordinateur principal.
message_hub_not_chosen = Aucun de vos ordinateurs associés n’est encore l’ordinateur principal.
    .help = Choisissez-en un.
module_admission_refused = { $module ->
        [missing] Le service { -cortexkit } a refusé de démarrer une partie.
       *[other] Le service { -cortexkit } a refusé de démarrer « { $module } ».
    }
    .help = Regardez s’il y a des mises à jour. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
module_checks_local_only = Les parties de { -cortexkit } n’ont pas été vérifiées, car ce n’est possible que sur leur propre ordinateur.
    .help = Laissez { -cortexkit } se vérifier lui-même là-bas.
module_crash_loop = { $module ->
        [missing] Une partie de { -cortexkit } a planté au moins trois fois en dix minutes.
       *[other] « { $module } » a planté au moins trois fois en dix minutes.
    }
    .help = Regardez s’il y a des mises à jour. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
module_degraded = { $module ->
        [missing] Une partie de { -cortexkit } ne fonctionne pas entièrement en ce moment.
       *[other] « { $module } » ne fonctionne pas entièrement en ce moment.
    }
    .help = Si cela continue, demandez de l’aide sur cortexkit.io/support.
module_draining = { $module ->
        [missing] Une partie de { -cortexkit } termine son travail avant de s’arrêter.
       *[other] « { $module } » termine son travail avant de s’arrêter.
    }
module_failed = { $module ->
        [missing] Une partie de { -cortexkit } n’a pas pu démarrer ou s’est à nouveau arrêtée.
       *[other] « { $module } » n’a pas pu démarrer ou a de nouveau cessé de fonctionner.
    }
    .help = Relancez cette partie. Si cela continue, demandez de l’aide sur cortexkit.io/support.
module_needs_approval = { $module ->
        [missing] Une partie de { -cortexkit } ne peut pas démarrer tant qu’une modification de ses réglages ou du programme n’est pas approuvée.
       *[other] « { $module } » ne peut pas démarrer tant qu’une modification de ses réglages ou du programme n’est pas approuvée.
    }
    .help = Regardez les modifications qui attendent votre approbation.
module_needs_service_update = « { $module } » a besoin d’une version plus récente du service { -cortexkit }.
    .help = Mettez d’abord { -cortexkit } à jour.
module_not_serving = { $module ->
        [missing] Une partie de { -cortexkit } ne peut pas traiter les demandes pour le moment.
       *[other] « { $module } » ne peut pas traiter les demandes pour le moment.
    }
    .help = Relancez cette partie. Si cela continue, demandez de l’aide sur cortexkit.io/support.
module_observed_unhealthy = { $module ->
        [missing] Le service { -cortexkit } a remarqué qu’une partie ne fait pas ce qui lui est demandé.
       *[other] Le service { -cortexkit } a remarqué que « { $module } » ne fait pas ce qui lui est demandé.
    }
    .help = Redémarrez cette partie. Si cela continue, demandez de l’aide sur cortexkit.io/support.
module_refused = { $module ->
        [missing] Une partie de { -cortexkit } ne peut pas démarrer avec ses réglages actuels ou sa version actuelle.
       *[other] « { $module } » ne peut pas démarrer avec ses réglages actuels ou sa version actuelle.
    }
    .help = Vérifiez ses réglages et regardez s’il y a une mise à jour.
module_registration_unsupported = { $module ->
        [missing] Une partie de { -cortexkit } ne peut pas démarrer, car cette version ne prend pas en charge la protection des réglages.
       *[other] « { $module } » ne peut pas démarrer, car cette version ne prend pas en charge la protection des réglages.
    }
    .help = Mettez cette partie à jour.
module_release_list_missing = { $module ->
        [missing] Le service { -cortexkit } ne peut pas vérifier une partie, car la liste des versions n’est pas à jour.
       *[other] Le service { -cortexkit } ne peut pas vérifier « { $module } », car la liste des versions n’est pas à jour.
    }
    .help = Regardez s’il y a des mises à jour.
module_release_refused = { $module ->
        [missing] Le service { -cortexkit } ne démarre pas cette version d’une partie, car elle est trop ancienne ou a été retirée.
       *[other] Le service { -cortexkit } ne démarre pas cette version de « { $module } », car elle est trop ancienne ou a été retirée.
    }
    .help = Installez les mises à jour.
module_release_withdrawn = Le service { -cortexkit } ne démarre pas la nouvelle version de « { $module } », car cette version a été retirée.
    .help = Faites une mise à jour quand il y en aura une plus récente.
module_restarting = { $module ->
        [missing] Une partie de { -cortexkit } est en train de redémarrer.
       *[other] « { $module } » est en train de redémarrer.
    }
module_setting_invalid = { $setting ->
        [missing] { $module ->
                [missing] L’un des réglages enregistrés a une valeur que cette version n’accepte pas.
               *[other] L’un des réglages enregistrés de « { $module } » a une valeur que cette version n’accepte pas.
            }
       *[other] { $module ->
                [missing] Le réglage enregistré « { $setting } » a une valeur que cette version n’accepte pas.
               *[other] Le réglage enregistré « { $setting } » de « { $module } » a une valeur que cette version n’accepte pas.
            }
    }
    .help = Corrigez la valeur ou retirez le réglage.
module_setting_unknown = { $setting ->
        [missing] { $module ->
                [missing] Cette version ne connaît pas l’un des réglages enregistrés.
               *[other] Cette version de « { $module } » ne connaît pas l’un des réglages enregistrés.
            }
       *[other] { $module ->
                [missing] Cette version ne reconnaît pas le réglage enregistré « { $setting } ».
               *[other] Cette version de « { $module } » ne reconnaît pas le réglage enregistré « { $setting } ».
            }
    }
    .help = Corrigez son nom ou retirez le réglage.
module_settings_problems_partial = Il y a plus de problèmes de réglages qu’on ne peut en afficher à la fois.
    .help = Corrigez ceux qui sont affichés. Laissez ensuite { -cortexkit } se vérifier lui-même encore une fois.
module_settings_refused = { $module ->
        [missing] Les réglages enregistrés d’une partie ne correspondent pas à sa version.
       *[other] Les réglages enregistrés ne correspondent pas à cette version de « { $module } ».
    }
    .help = Vérifiez les réglages.
module_starting = { $module ->
        [missing] Une partie de { -cortexkit } est encore en train de démarrer.
       *[other] « { $module } » est encore en train de démarrer.
    }
module_stopped_by_operator = { $module ->
        [missing] Une partie de { -cortexkit } a été arrêtée volontairement.
       *[other] « { $module } » ne fonctionne plus : l’arrêt était volontaire.
    }
    .help = Relancez cette partie quand vous en aurez besoin.
module_unhealthy = { $module ->
        [missing] Une partie de { -cortexkit } signale qu’elle ne fonctionne pas.
       *[other] « { $module } » signale ne pas fonctionner.
    }
    .help = Redémarrez cette partie. Si cela continue, demandez de l’aide sur cortexkit.io/support.
module_unknown_state = { $module ->
        [missing] La vérification n’a pas pu savoir dans quel état est une partie de { -cortexkit }.
       *[other] La vérification n’a pas pu savoir dans quel état est « { $module } ».
    }
    .help = Regardez s’il y a des mises à jour.
module_unrecognized = { $module ->
        [missing] Une partie que ce { -cortexkit } ne connaît pas est installée.
       *[other] { -cortexkit } ne reconnaît pas « { $module } » tel qu’il est installé.
    }
    .help = Relancez la configuration initiale. Elle remettra la bonne partie en place.
module_unresponsive = { $module ->
        [missing] Une partie de { -cortexkit } ne répond pas.
       *[other] « { $module } » ne répond pas.
    }
    .help = Si cela continue, redémarrez cette partie.
module_waits_for_approval = La nouvelle version de « { $module } » ne peut pas démarrer tant que vous ne l’avez pas approuvée.
    .help = Regardez les modifications qui attendent votre approbation.
modules_unavailable = Les parties de { -cortexkit } n’ont pas pu être vérifiées, car son service ne répond pas.
    .help = Redémarrez le service ; vos Fonsos s’interrompent pendant une minute. Laissez ensuite { -cortexkit } se vérifier lui-même encore une fois.
move_wait_expired = Le changement d’ordinateur principal prend plus de temps que prévu. Il ne s’est pas arrêté.
    .help = Regardez un peu plus tard quel ordinateur principal vous utilisez.
move_waits_for_join = Le changement d’ordinateur principal ne peut pas se terminer, car le nouveau ne sait pas encore que vos ordinateurs vont ensemble.
    .help = { $computer ->
        [missing] Vous pouvez reprendre l’ancien comme ordinateur principal.
        [unnamed] Vous pouvez reprendre l’ancien comme ordinateur principal.
       *[other] Vous pouvez reprendre { $computer } comme ordinateur principal.
    }
needs_pairing_again = { $computer ->
        [missing] L’ordinateur est resté un certain temps hors de votre compte, donc il faut l’associer à nouveau.
        [unnamed] L’ordinateur est resté un certain temps hors de votre compte, donc il faut l’associer à nouveau.
       *[other] { $computer } est resté un certain temps hors de votre compte, donc il faut l’associer à nouveau.
    }
    .help = Associez les deux ordinateurs.
network_inspected = Quelque chose sur votre réseau inspecte les connexions chiffrées. { -cortexkit } peut quand même se connecter.
network_inspection_blocks = { -cortexkit } ne peut pas se connecter, car quelque chose sur votre réseau inspecte les connexions chiffrées et l’ordinateur ne fait pas confiance au certificat utilisé.
    .help = { $computer ->
        [here] Cet ordinateur doit faire confiance à ce certificat. Demandez à la personne qui gère votre réseau.
        [unnamed] L’ordinateur doit faire confiance à ce certificat. Demandez à la personne qui gère votre réseau.
       *[other] { $computer } doit faire confiance à ce certificat. Demandez à la personne qui gère votre réseau.
    }
new_version_not_proved = Il n’est pas certain que la nouvelle version de « { $module } » fonctionne.
    .help = Relancez la mise à jour. Cela sera alors vérifié à nouveau.
new_version_not_running = { $data_updated ->
        [yes] La nouvelle version de « { $module } » n’est pas encore en marche, et l’ancienne ne peut pas lire les données mises à jour.
       *[other] La nouvelle version de « { $module } » est installée, mais ne fonctionne pas encore correctement.
    }
    .help = Laissez { -cortexkit } se vérifier lui-même pour trouver le problème.
new_version_put_back = La nouvelle version de « { $module } » n’a pas fonctionné, donc l’ancienne est de retour.
    .help = Refaites une mise à jour quand il y aura une version plus récente.
no_join_pending = Il n’y a plus de demande de regroupement d’ordinateurs qui attend votre réponse.
    .help = Si vous voulez toujours les regrouper, recommencez depuis le début.
no_module_checks = { $module ->
        [missing] Il n’y a pas encore de vérification pour cette partie.
       *[other] Il n’y a pas encore de vérification pour « { $module } ».
    }
not_approved = Cette modification n’est pas encore approuvée.
    .help = Regardez-la, et approuvez-la si vous la voulez.
not_installed = { $computer ->
        [here] { -cortexkit } n’est pas encore configuré sur cet ordinateur.
        [unnamed] { -cortexkit } n’est pas encore configuré sur l’ordinateur.
       *[other] { -cortexkit } n’est pas encore configuré sur { $computer }.
    }
    .help = Configurez-le, puis réessayez.
not_paired = { $computer ->
        [here] L’ordinateur que vous avez choisi n’est pas associé à cet ordinateur.
        [unnamed] L’ordinateur que vous avez choisi n’est pas associé à l’ordinateur.
       *[other] L’ordinateur que vous avez choisi n’est pas associé à { $computer }.
    }
    .help = Associez d’abord les deux, puis réessayez.
nothing_to_cancel = Aucun ordinateur n’attend d’être regroupé, donc il n’y a rien à annuler.
old_hub_unknown = { -cortexkit } n’a pas pu savoir quel ordinateur principal vous utilisez maintenant.
    .help = Réessayez dans un instant.
old_version_kept = La mise à jour s’est arrêtée, donc cette partie a toujours son ancienne version.
operator_install_timed_out = L’installation d’un programme nécessaire à { -cortexkit } a pris trop de temps, donc la configuration initiale s’est arrêtée.
    .help = Attendez un peu, puis relancez la configuration initiale. Elle reprendra là où elle s’est arrêtée.
operator_setup_left_for_later = Vous avez laissé la dernière étape de la configuration initiale pour plus tard.
    .help = Relancez la configuration initiale quand vous voudrez la terminer. Elle reprendra là où elle s’est arrêtée.
operator_setup_not_finished = La dernière étape de la configuration initiale n’a pas pu être terminée.
    .help = Relancez la configuration initiale. Elle complétera ce qui manque.
other_app_in_the_way = À l’endroit où la configuration initiale veut installer l’application, il y en a déjà une autre.
    .help = Déplacez l’autre application ailleurs, puis réessayez.
other_ck_in_the_way = Il y a déjà un programme « ck » qui ne vient pas de la configuration initiale.
    .help = Déplacez-le ailleurs, puis réessayez.
other_copy_is_open = Une autre copie de l’application est ouverte depuis un autre dossier.
    .help = Quittez cette copie, puis réessayez.
other_installation = La configuration initiale a trouvé un autre { -cortexkit } que celui qu’elle venait d’installer, donc elle n’a pas ouvert l’application.
    .help = Ouvrez l’application vous-même.
other_installer_running = { $computer ->
        [here] Une autre configuration initiale est en train de modifier { -cortexkit } sur cet ordinateur.
        [unnamed] Une autre configuration initiale est en train de modifier { -cortexkit } sur l’ordinateur.
       *[other] Une autre configuration initiale est en train de modifier { -cortexkit } sur { $computer }.
    }
    .help = Attendez qu’elle ait terminé, puis réessayez.
pair_with_hub = { $computer ->
        [here] { $main_computer ->
                [missing] Cet ordinateur n’est pas associé à votre ordinateur principal.
                [unnamed] Cet ordinateur n’est pas associé à votre ordinateur principal.
               *[other] Cet ordinateur n’est pas associé à { $main_computer }, l’ordinateur principal de vos autres ordinateurs.
            }
        [unnamed] { $main_computer ->
                [missing] L’ordinateur n’est pas associé à votre ordinateur principal.
                [unnamed] L’ordinateur n’est pas associé à votre ordinateur principal.
               *[other] L’ordinateur n’est pas associé à { $main_computer }, l’ordinateur principal de vos autres ordinateurs.
            }
       *[other] { $main_computer ->
                [missing] { $computer } n’est pas associé à votre ordinateur principal.
                [unnamed] { $computer } n’est pas associé à votre ordinateur principal.
               *[other] { $computer } n’est pas associé à { $main_computer }, l’ordinateur principal de vos autres ordinateurs.
            }
    }
    .help = Associez d’abord les deux, puis réessayez.
part_cannot_be_used = Une partie mise à jour ne peut pas encore être utilisée, car une autre partie dont elle a besoin n’est pas disponible.
    .help = Laissez { -cortexkit } se vérifier lui-même pour savoir laquelle.
part_not_running = « { $module } » ne fonctionne toujours pas après la mise à jour.
    .help = Laissez { -cortexkit } se vérifier lui-même pour trouver le problème.
parts_are_needed = Éléments également nécessaires à { -cortexkit } : { $parts }.
    .help = Sélectionnez ce qui manque.
parts_cannot_be_chosen = Cette configuration initiale ne propose pas : { $parts }.
    .help = Retirez cela de la sélection.
pending_writes = { $count ->
        [missing] Certaines modifications ne sont pas encore arrivées sur votre ordinateur principal précédent.
        [0] Des modifications ne sont pas encore arrivées sur votre ordinateur principal précédent.
        [1] Une modification n’est pas encore arrivée sur votre ordinateur principal précédent.
        [many] { $count } de modifications ne sont pas encore arrivées sur votre ordinateur principal précédent.
       *[other] { $count } modifications ne sont pas encore arrivées sur votre ordinateur principal précédent.
    }
    .help = { $computer ->
        [missing] Choisissez à nouveau l’ordinateur principal précédent et attendez un instant. Regroupez ensuite vos ordinateurs encore une fois.
        [unnamed] Choisissez à nouveau l’ordinateur principal précédent et attendez un instant. Regroupez ensuite vos ordinateurs encore une fois.
       *[other] Choisissez à nouveau { $computer } comme ordinateur principal et attendez un instant. Regroupez ensuite vos ordinateurs encore une fois.
    }
permissions_not_checked = Sous Windows, { -cortexkit } ne vérifie pas encore qui a accès à ses dossiers.
permissions_went_back = La mise à jour a rétabli une copie plus ancienne de vos autorisations. Certaines que vous aviez révoquées s’appliquent peut-être à nouveau.
    .help = Passez vos autorisations en revue et révoquez celles que vous ne voulez pas.
plan_changed = { $earlier_update ->
        [missing] Le plan de la mise à jour a changé depuis que vous l’avez regardé.
        [finished] La mise à jour précédente est maintenant terminée, donc le plan a changé.
        [put_back] La partie où la mise à jour précédente s’est arrêtée a retrouvé son ancienne version, donc le plan a changé.
       *[other] Le plan de la mise à jour a changé depuis que vous l’avez regardé.
    }
    .help = Regardez le nouveau plan avant de réessayer.
program_changed = { $program ->
        [missing] Un programme de { -cortexkit } a été modifié après son installation.
       *[other] { $program } a été modifié après son installation.
    }
    .help = Relancez la configuration initiale. Elle remettra le bon programme en place.
program_missing = { $program ->
        [missing] Un programme de { -cortexkit } était installé, mais il est maintenant introuvable.
       *[other] { $program } était installé, mais il est maintenant introuvable.
    }
    .help = Relancez la configuration initiale. Elle remettra le bon programme en place.
program_signature_invalid = { $program ->
        [missing] Il n’a pas été possible de confirmer qu’un programme de { -cortexkit } vient bien de son éditeur.
       *[other] Il n’a pas été possible de confirmer que { $program } vient bien de son éditeur.
    }
    .help = Relancez la configuration initiale. Elle remettra le bon programme en place.
programs_emulated = { $computer ->
        [here] Le { -cortexkit } installé sur cet ordinateur est fait pour un autre type de processeur, donc certaines parties ne fonctionnent pas.
        [unnamed] Le { -cortexkit } installé sur l’ordinateur est fait pour un autre type de processeur, donc certaines parties ne fonctionnent pas.
       *[other] Le { -cortexkit } installé sur { $computer } est fait pour un autre type de processeur, donc certaines parties ne fonctionnent pas.
    }
    .help = Retirez { -cortexkit } de l’ordinateur, puis installez-le à nouveau. Vos réglages et vos données sont conservés.
programs_unprotected = { $computer ->
        [here] Sur cet ordinateur, d’autres programmes peuvent accéder aux données des programmes en cours d’exécution, donc le coffre ne donne aucune clé enregistrée.
        [unnamed] Sur l’ordinateur, d’autres programmes peuvent accéder aux données des programmes en cours d’exécution, donc le coffre ne donne aucune clé enregistrée.
       *[other] Sur { $computer }, d’autres programmes peuvent accéder aux données des programmes en cours d’exécution, donc le coffre ne donne aucune clé enregistrée.
    }
    .help = Relancez la configuration initiale. Elle activera la protection qui manque pour cela.
project_limit_unused = { $project ->
        [missing] { $computer ->
                [here] Une limite des réglages d’un projet ne s’applique pas sur cet ordinateur.
                [unnamed] Une limite des réglages d’un projet ne s’applique pas sur l’ordinateur.
               *[other] Une limite des réglages d’un projet ne s’applique pas sur { $computer }.
            }
        [unnamed] { $computer ->
                [here] Une limite des réglages d’un projet ne s’applique pas sur cet ordinateur.
                [unnamed] Une limite des réglages d’un projet ne s’applique pas sur l’ordinateur.
               *[other] Une limite des réglages d’un projet ne s’applique pas sur { $computer }.
            }
       *[other] { $computer ->
                [here] Une limite des réglages de { $project } ne s’applique pas sur cet ordinateur.
                [unnamed] Une limite des réglages de { $project } ne s’applique pas sur l’ordinateur.
               *[other] Une limite des réglages de { $project } ne s’applique pas sur { $computer }.
            }
    }
    .help = Ne comptez pas sur cette limite. Vérifiez les réglages du projet.
project_setting_unused = { $project ->
        [missing] { $computer ->
                [here] Quelque chose dans les réglages d’un projet n’a pas d’effet sur cet ordinateur.
                [unnamed] Quelque chose dans les réglages d’un projet n’a pas d’effet sur l’ordinateur.
               *[other] Quelque chose dans les réglages d’un projet n’a pas d’effet sur { $computer }.
            }
        [unnamed] { $computer ->
                [here] Quelque chose dans les réglages d’un projet n’a pas d’effet sur cet ordinateur.
                [unnamed] Quelque chose dans les réglages d’un projet n’a pas d’effet sur l’ordinateur.
               *[other] Quelque chose dans les réglages d’un projet n’a pas d’effet sur { $computer }.
            }
       *[other] { $computer ->
                [here] Quelque chose dans les réglages de { $project } n’a pas d’effet sur cet ordinateur.
                [unnamed] Quelque chose dans les réglages de { $project } n’a pas d’effet sur l’ordinateur.
               *[other] Quelque chose dans les réglages de { $project } n’a pas d’effet sur { $computer }.
            }
    }
    .help = Vérifiez les réglages du projet.
project_settings_scan_incomplete = Les réglages de certains projets n’ont pas pu être vérifiés.
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois quand les dossiers des projets seront disponibles.
project_settings_unused_partial = { $count ->
        [missing] { $computer ->
                [here] Il y a encore plus de réglages de projets sans effet sur cet ordinateur qu’on ne peut en afficher à la fois.
                [unnamed] Il y a encore plus de réglages de projets sans effet sur l’ordinateur qu’on ne peut en afficher à la fois.
               *[other] Il y a encore plus de réglages de projets sans effet sur { $computer } qu’on ne peut en afficher à la fois.
            }
        [one] { $computer ->
                [here] Il y a { $count } autre réglage de projet sans effet sur cet ordinateur.
                [unnamed] Il y a { $count } autre réglage de projet sans effet sur l’ordinateur.
               *[other] Il y a { $count } autre réglage de projet sans effet sur { $computer }.
            }
        [many] { $computer ->
                [here] Il y a { $count } d’autres réglages de projets sans effet sur cet ordinateur.
                [unnamed] Il y a { $count } d’autres réglages de projets sans effet sur l’ordinateur.
               *[other] Il y a { $count } d’autres réglages de projets sans effet sur { $computer }.
            }
       *[other] { $computer ->
                [here] Il y a { $count } autres réglages de projets sans effet sur cet ordinateur.
                [unnamed] Il y a { $count } autres réglages de projets sans effet sur l’ordinateur.
               *[other] Il y a { $count } autres réglages de projets sans effet sur { $computer }.
            }
    }
    .help = Vérifiez les réglages de vos projets.
protection_cannot_confirm = { $computer ->
        [here] La protection des réglages est désactivée, car cet ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
        [unnamed] La protection des réglages est désactivée, car l’ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
       *[other] La protection des réglages est désactivée, car { $computer } n’est pas encore configuré pour « Confirmez que c’est vous ».
    }
    .help = Relancez la configuration initiale. Elle complétera ce qui manque.
protection_needs_review = { $computer ->
        [here] La protection des réglages est désactivée, car { -cortexkit } doit d’abord être vérifié sur cet ordinateur.
        [unnamed] La protection des réglages est désactivée, car { -cortexkit } doit d’abord être vérifié sur l’ordinateur.
       *[other] La protection des réglages est désactivée, car { -cortexkit } doit d’abord être vérifié sur { $computer }.
    }
    .help = Laissez { -cortexkit } se vérifier lui-même.
protection_not_enabled = La protection des réglages n’a pas pu être activée.
    .help = Réessayez. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
protection_turned_off = { $computer ->
        [here] La protection des réglages a été désactivée sur cet ordinateur.
        [unnamed] La protection des réglages a été désactivée sur l’ordinateur.
       *[other] La protection des réglages a été désactivée sur { $computer }.
    }
    .help = Activez-la si les modifications des réglages doivent attendre votre approbation.
proxy_failed = { -cortexkit } n’a pas pu se connecter par le proxy de votre réseau.
    .help = { $setting ->
        [missing] Vérifiez les réglages du proxy ou demandez à la personne qui gère votre réseau.
       *[other] Vérifiez le réglage { $setting } ou demandez à la personne qui gère votre réseau.
    }
proxy_not_answering = Le proxy de votre réseau ne répond pas, donc aucune connexion n’est possible.
    .help = { $setting ->
        [missing] Vérifiez son adresse dans les réglages du proxy ou demandez à la personne qui gère votre réseau.
       *[other] Vérifiez son adresse dans le réglage { $setting } ou demandez à la personne qui gère votre réseau.
    }
proxy_refused = Le proxy de votre réseau ne laisse pas passer cette connexion.
    .help = { $setting ->
        [missing] Demandez à la personne qui gère votre réseau de l’autoriser.
       *[other] Demandez à la personne qui gère votre réseau de l’autoriser. Le proxy vient du réglage { $setting }.
    }
proxy_script_unsupported = Votre réseau choisit son proxy avec un script. { -cortexkit } ne sait pas s’en servir, et il n’a pas pu se connecter sans proxy.
    .help = Saisissez vous-même l’adresse du proxy. La personne qui gère votre réseau la connaît.
proxy_setting_invalid = { $setting ->
        [missing] { -cortexkit } ne peut pas utiliser le réglage du proxy qui est enregistré.
       *[other] { -cortexkit } ne peut pas utiliser le réglage de proxy enregistré « { $setting } ».
    }
    .help = Corrigez le réglage du proxy.
proxy_sign_in = Le proxy de votre réseau demande de se connecter avec un compte, donc aucune connexion n’est possible.
    .help = { $setting ->
        [missing] Vérifiez le nom et le mot de passe dans les réglages du proxy.
       *[other] Vérifiez le nom et le mot de passe dans le réglage { $setting }.
    }
proxy_sign_in_unsupported = Le proxy de votre réseau demande une forme d’identification que { -cortexkit } ne connaît pas, donc aucune connexion n’est possible.
    .help = { $setting ->
        [missing] Demandez à la personne qui gère votre réseau d’autoriser { -cortexkit } à se connecter sans avoir à s’identifier auprès du proxy.
       *[other] Demandez à la personne qui gère votre réseau d’autoriser { -cortexkit } à se connecter sans avoir à s’identifier auprès du proxy. Le proxy vient du réglage { $setting }.
    }
proxy_terminal_only = { $setting ->
        [missing] Seul ce terminal utilise un proxy. Les parties de { -cortexkit } se connectent sans lui.
       *[other] Seul ce terminal utilise le proxy du réglage { $setting }. Les parties de { -cortexkit } se connectent sans lui.
    }
    .help = Relancez la configuration initiale si elles doivent l’utiliser aussi.
release_list_too_old = La liste des nouvelles versions n’est pas à jour, donc aucune mise à jour n’est possible en ce moment.
    .help = Réessayez plus tard.
release_not_published = La mise à jour n’est pas encore disponible en entier pour ce système.
    .help = Réessayez plus tard.
release_withdrawn = La nouvelle version qui était en attente n’est plus proposée.
    .help = La prochaine mise à jour apportera la version désormais proposée.
chat_bots_detail = Permet à vos Fonsos de répondre sur Slack, Discord et Telegram.
remote_builds_detail = Exécute des compilations et des tests sur les serveurs de compilation de { -cortexkit }. Votre compte doit y avoir accès.
report_changed = Ce qui vient avec l’ordinateur a changé entre-temps.
    .help = Réessayez et regardez la nouvelle liste.
report_of_another_hub = Cette liste de ce qui vient avec l’ordinateur concerne un autre ordinateur principal que celui que vous utilisez.
    .help = Regardez quel ordinateur principal vous utilisez avant de réessayer.
report_timeout = { $computer ->
        [here] { $main_computer ->
                [missing] Cet ordinateur utilise maintenant votre nouvel ordinateur principal, mais aucun de vos autres ordinateurs n’a encore accepté cet ordinateur.
                [unnamed] Cet ordinateur utilise maintenant votre nouvel ordinateur principal, mais aucun de vos autres ordinateurs n’a encore accepté cet ordinateur.
               *[other] Cet ordinateur utilise maintenant { $main_computer } comme ordinateur principal, mais aucun de vos autres ordinateurs n’a encore accepté cet ordinateur.
            }
        [unnamed] { $main_computer ->
                [missing] L’ordinateur utilise maintenant votre nouvel ordinateur principal, mais aucun de vos autres ordinateurs n’a encore accepté l’ordinateur.
                [unnamed] L’ordinateur utilise maintenant votre nouvel ordinateur principal, mais aucun de vos autres ordinateurs n’a encore accepté l’ordinateur.
               *[other] L’ordinateur utilise maintenant { $main_computer } comme ordinateur principal, mais aucun de vos autres ordinateurs n’a encore accepté l’ordinateur.
            }
       *[other] { $main_computer ->
                [missing] { $computer } utilise maintenant votre nouvel ordinateur principal, mais aucun de vos autres ordinateurs n’a encore accepté { $computer }.
                [unnamed] { $computer } utilise maintenant votre nouvel ordinateur principal, mais aucun de vos autres ordinateurs n’a encore accepté { $computer }.
               *[other] { $computer } utilise maintenant { $main_computer } comme ordinateur principal, mais aucun de vos autres ordinateurs n’a encore accepté { $computer }.
            }
    }
    .help = Vérifiez que votre ordinateur principal est allumé et connecté, puis réessayez.
report_unreadable = La liste de ce qui vient avec l’ordinateur n’a pas pu être lue.
    .help = Réessayez dans un instant.
safety_level_failed = Le niveau de sécurité que vous avez choisi n’a pas pu être enregistré.
    .help = Réessayez. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
safety_level_not_set = { $computer ->
        [here] Aucun niveau de sécurité n’est encore choisi sur cet ordinateur.
        [unnamed] Aucun niveau de sécurité n’est encore choisi sur l’ordinateur.
       *[other] Aucun niveau de sécurité n’est encore choisi sur { $computer }.
    }
    .help = Choisissez-en un.
safety_level_refused = { -cortexkit } ne sait pas si votre compte utilisateur a le droit de modifier les réglages, donc aucun niveau de sécurité ne peut être défini.
    .help = Demandez de l’aide sur cortexkit.io/support.
safety_level_unavailable = Le niveau de sécurité ne peut pas être changé de cette manière, car vous devez confirmer le changement.
    .help = Changez-le dans Alfonso.
service_not_installed_by_setup = Le service { -cortexkit } n’a pas été installé par la configuration initiale, donc le programme « ck » ne peut pas le mettre à jour. Relancer la mise à jour n’y changera rien.
service_not_loaded = { $computer ->
        [here] Le service { -cortexkit } n’est pas bien configuré sur cet ordinateur, donc il ne peut pas démarrer.
        [unnamed] Le service { -cortexkit } n’est pas bien configuré sur l’ordinateur, donc il ne peut pas démarrer.
       *[other] Le service { -cortexkit } n’est pas bien configuré sur { $computer }, donc il ne peut pas démarrer.
    }
    .help = Relancez la configuration initiale. Elle corrigera cela.
service_not_running = { $computer ->
        [here] Le service { -cortexkit } n’est pas en marche sur cet ordinateur.
        [unnamed] Le service { -cortexkit } n’est pas en marche sur l’ordinateur.
       *[other] Le service { -cortexkit } n’est pas en marche sur { $computer }.
    }
    .help = Démarrez-le, puis réessayez.
service_port_in_use = { $program ->
        [missing] Un autre programme utilise le port { $port }, dont le service { -cortexkit } a besoin.
       *[other] Le programme { $program } utilise le port { $port }, dont le service { -cortexkit } a besoin.
    }
    .help = Libérez le port ou choisissez-en un autre dans les réglages.
service_start_blocked = Le service { -cortexkit } ne peut pas démarrer, car l’annulation d’une mise à jour n’est pas terminée.
    .help = Terminez d’abord cette annulation.
service_state_unknown = La vérification n’a pas pu savoir si le service { -cortexkit } est en marche.
service_stop_marker_stale = Le service { -cortexkit } est en marche, alors qu’il est encore noté comme arrêté. Vous n’avez rien à faire.
service_stopped = Le service { -cortexkit } a été arrêté volontairement.
    .help = Relancez-le quand vous en aurez besoin.
settings_change_refused = { -cortexkit } ne permet pas à ce compte utilisateur de modifier ses réglages.
    .help = Utilisez le compte avec lequel { -cortexkit } fonctionne.
settings_protection_off = La protection des réglages est désactivée.
    .help = Activez-la si les modifications des réglages doivent attendre votre approbation.
settings_waiting = { $count ->
        [missing] Des modifications de réglages attendent votre approbation.
        [0] Des modifications de réglages attendent votre approbation.
        [1] Une modification de réglage attend votre approbation.
        [many] { $count } de modifications de réglages attendent votre approbation.
       *[other] { $count } modifications de réglages attendent votre approbation.
    }
    .help = Regardez ce qui change avant de l’approuver.
setup_did_not_start = { $computer ->
        [here] La configuration initiale n’a pas pu démarrer sur cet ordinateur.
        [unnamed] La configuration initiale n’a pas pu démarrer sur l’ordinateur.
       *[other] La configuration initiale n’a pas pu démarrer sur { $computer }.
    }
    .help = Réessayez. Si cela continue, demandez de l’aide sur cortexkit.io/support.
setup_part_failed = La configuration initiale n’a pas pu terminer cette partie.
    .help = Le journal de la configuration initiale indique ce qui l’a arrêtée.
setup_part_limited = Cette partie est configurée, mais elle ne fonctionne pas encore entièrement.
setup_part_skipped = La configuration initiale a laissé cette partie telle quelle.
    .help = Laissez { -cortexkit } se vérifier lui-même, puis réessayez.
several_computers = Plusieurs de vos ordinateurs associés portent ce nom.
    .help = Donnez un autre nom à l’un d’eux, puis réessayez.
signature_not_accepted = Il n’a pas été possible de confirmer que l’application vient bien de { -cortexkit }, donc elle n’a pas été ouverte.
    .help = Relancez la configuration initiale avant d’ouvrir l’application. Elle remettra la bonne en place.
stack_container_unproven = { $program ->
        [missing] Un programme n’a pas été arrêté, car il n’est pas certain qu’il appartienne à cette installation.
       *[other] { $program } n’a pas été arrêté, car il n’est pas certain que ce programme appartienne à cette installation.
    }
stack_executable_changed = { $program ->
        [missing] Un programme n’a pas été arrêté, car ce n’est plus celui que { -cortexkit } a démarré.
       *[other] { $program } n’a pas été arrêté, car ce n’est plus le programme que { -cortexkit } a démarré.
    }
stack_identity_unreadable = { $program ->
        [missing] Un programme n’a pas été arrêté, car { -cortexkit } n’a pas pu reconnaître lequel c’est.
       *[other] { $program } n’a pas été arrêté, car { -cortexkit } n’a pas pu reconnaître quel programme c’est.
    }
stack_manager_error = Il n’est pas certain que le système ait fait ce que { -cortexkit } lui a demandé.
    .help = Laissez { -cortexkit } se vérifier lui-même avant de réessayer.
stack_presence_declined = { -cortexkit } n’a pas été démarré ni arrêté, car il n’a pas été confirmé que c’est vous.
    .help = Réessayez et répondez à la question.
stack_presence_unavailable = { -cortexkit } n’a pas été démarré ni arrêté, car « Confirmez que c’est vous » n’a pas fonctionné.
    .help = Réessayez à l’écran de l’ordinateur.
stack_roster_malformed = La liste des programmes que { -cortexkit } a démarrés est endommagée.
    .help = Laissez { -cortexkit } se vérifier lui-même.
stack_roster_unknown_version = Cette version de { -cortexkit } ne peut pas lire la liste des programmes qu’il a démarrés.
    .help = Regardez s’il y a des mises à jour.
stack_roster_unreadable = La liste des programmes que { -cortexkit } a démarrés est illisible.
    .help = Laissez { -cortexkit } se vérifier lui-même.
status_unread = { -cortexkit } n’a pas pu savoir si un ordinateur attend d’être regroupé avec les autres.
    .help = Réessayez dans un instant.
still_connecting = { $computer ->
        [here] { $main_computer ->
                [missing] La connexion de cet ordinateur à votre ordinateur principal n’est pas encore prête.
                [unnamed] La connexion de cet ordinateur à votre ordinateur principal n’est pas encore prête.
               *[other] La connexion de cet ordinateur à { $main_computer }, votre ordinateur principal, n’est pas encore prête.
            }
        [unnamed] { $main_computer ->
                [missing] La connexion de l’ordinateur à votre ordinateur principal n’est pas encore prête.
                [unnamed] La connexion de l’ordinateur à votre ordinateur principal n’est pas encore prête.
               *[other] La connexion de l’ordinateur à { $main_computer }, votre ordinateur principal, n’est pas encore prête.
            }
       *[other] { $main_computer ->
                [missing] La connexion de { $computer } à votre ordinateur principal n’est pas encore prête.
                [unnamed] La connexion de { $computer } à votre ordinateur principal n’est pas encore prête.
               *[other] La connexion de { $computer } à { $main_computer }, votre ordinateur principal, n’est pas encore prête.
            }
    }
    .help = Vérifiez que votre ordinateur principal est allumé et connecté, puis réessayez.
system_too_old = { $system ->
        [macos] { $needs ->
                [missing] Le macOS installé est trop ancien pour { -cortexkit }.
               *[other] { $has ->
                        [missing] Le macOS installé est trop ancien. { -cortexkit } a besoin de macOS { $needs }.
                       *[other] Le macOS { $has } installé est trop ancien. { -cortexkit } a besoin de macOS { $needs }.
                    }
            }
       *[other] { $needs ->
                [missing] Le Linux installé est trop ancien pour l’application.
               *[other] { $has ->
                        [missing] Le Linux installé est trop ancien pour l’application. Version nécessaire : { $needs }.
                       *[other] Le Linux installé est trop ancien pour l’application. Version nécessaire : { $needs }, version installée : { $has }.
                    }
            }
    }
    .help = Mettez le système à jour ou utilisez un autre ordinateur.
took_too_long = La vérification de l’application a pris trop de temps, donc l’application n’a pas été ouverte.
    .help = Réessayez.
unfinished_app_protection = L’application ne peut pas se connecter, et les commandes de vos Fonsos ne peuvent pas utiliser les clés enregistrées.
    .help = Relancez la configuration initiale. Elle activera la protection qui manque pour cela.
unfinished_command_limits = Les commandes de vos Fonsos peuvent utiliser vos clés SSH et modifier les fichiers de { -cortexkit }, même quand elles ne devraient pouvoir faire que certaines choses.
    .help = Relancez la configuration initiale. Elle installera la protection qui manque.
unfinished_computer_added = { $computer ->
        [here] Cet ordinateur a été ajouté à votre compte, mais il n’est pas encore utilisé.
        [unnamed] L’ordinateur a été ajouté à votre compte, mais il n’est pas encore utilisé.
       *[other] { $computer } a été ajouté à votre compte, mais il n’est pas encore utilisé.
    }
    .help = Sur l’ordinateur ajouté à votre compte, appuyez sur « Continuer ». Il fonctionnera ensuite avec vos autres ordinateurs.
unfinished_confirm_needs_password = { $computer ->
        [here] Votre compte utilisateur sur cet ordinateur n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
        [unnamed] Votre compte utilisateur sur l’ordinateur n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
       *[other] Votre compte utilisateur sur { $computer } n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
    }
    .help = Donnez-lui un mot de passe.
unfinished_confirm_needs_service = { $computer ->
        [here] « Confirmez que c’est vous » ne fonctionne pas sur cet ordinateur, car la partie de Linux qui demande les mots de passe est absente.
        [unnamed] « Confirmez que c’est vous » ne fonctionne pas sur l’ordinateur, car la partie de Linux qui demande les mots de passe est absente.
       *[other] « Confirmez que c’est vous » ne fonctionne pas sur { $computer }, car la partie de Linux qui demande les mots de passe est absente.
    }
    .help = Une personne qui a un compte administrateur sur l’ordinateur peut l’installer. Le paquet s’appelle « polkitd » sur Ubuntu et Debian, et « polkit » sur Fedora et Red Hat. Le bureau a aussi besoin de sa propre fenêtre pour les mots de passe, par exemple « polkit-kde-agent-1 ».
unfinished_confirm_not_set_up = { $computer ->
        [here] Cet ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
        [unnamed] L’ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
       *[other] { $computer } n’est pas encore configuré pour « Confirmez que c’est vous ».
    }
    .help = Relancez la configuration initiale. Elle complétera ce qui manque.
unfinished_confirm_outdated = { $computer ->
        [here] On ne peut répondre à « Confirmez que c’est vous » qu’à l’écran de cet ordinateur, et pas depuis un autre endroit.
        [unnamed] On ne peut répondre à « Confirmez que c’est vous » qu’à l’écran de l’ordinateur, et pas depuis un autre endroit.
       *[other] On ne peut répondre à « Confirmez que c’est vous » qu’à l’écran de { $computer }, et pas depuis un autre endroit.
    }
    .help = Relancez la configuration initiale si vous voulez aussi répondre depuis un autre appareil.
unfinished_powershell = { $computer ->
        [here] Sur cet ordinateur, { -cortexkit } ne peut pas faire respecter les limites que vous avez fixées pour les commandes de vos Fonsos. Les commandes s’exécutent quand même.
        [unnamed] Sur l’ordinateur, { -cortexkit } ne peut pas faire respecter les limites que vous avez fixées pour les commandes de vos Fonsos. Les commandes s’exécutent quand même.
       *[other] Sur { $computer }, { -cortexkit } ne peut pas faire respecter les limites que vous avez fixées pour les commandes de vos Fonsos. Les commandes s’exécutent quand même.
    }
    .help = Relancez la configuration initiale. Elle installera PowerShell 7, nécessaire pour faire respecter ces limites.
unfinished_ranking_model = La recherche par le sens fonctionne, mais ne peut pas encore placer les meilleurs résultats en premier.
    .help = Relancez la configuration initiale. Elle téléchargera le modèle qui manque pour cela.
unfinished_recovery_key_change = Le changement de votre clé de récupération n’est pas encore terminé.
    .help = Vérifiez la clé de récupération avant de compter dessus.
unfinished_recovery_key_conflict = Vos ordinateurs ont des clés de récupération différentes.
    .help = Regardez quelle clé de récupération se trouve sur chacun.
unfinished_recovery_key_elsewhere = { $computer ->
        [here] Cet ordinateur n’a pas de clé de récupération, mais un autre de vos ordinateurs en a une.
        [unnamed] L’ordinateur n’a pas de clé de récupération, mais un autre de vos ordinateurs en a une.
       *[other] { $computer } n’a pas de clé de récupération, mais un autre de vos ordinateurs en a une.
    }
    .help = { $computer ->
        [here] Utilisez aussi la même clé de récupération sur cet ordinateur.
        [unnamed] Utilisez aussi la même clé de récupération sur l’ordinateur.
       *[other] Utilisez aussi la même clé de récupération sur { $computer }.
    }
unfinished_recovery_key_missing = Aucun de vos ordinateurs n’a de clé de récupération. Si la propre clé du coffre est perdue, personne ne pourra plus ouvrir le coffre.
    .help = Créez une clé de récupération avant d’en avoir besoin.
unfinished_recovery_key_unheard = { $computer ->
        [here] Cet ordinateur n’a pas de clé de récupération, et un autre de vos ordinateurs n’a pas encore dit s’il en a une.
        [unnamed] L’ordinateur n’a pas de clé de récupération, et un autre de vos ordinateurs n’a pas encore dit s’il en a une.
       *[other] { $computer } n’a pas de clé de récupération, et un autre de vos ordinateurs n’a pas encore dit s’il en a une.
    }
    .help = Regardez sur vos autres ordinateurs avant d’en créer une nouvelle.
unfinished_safety_level = Aucun niveau de sécurité n’est encore choisi, donc seuls les réglages de chaque partie limitent ce que vos Fonsos peuvent faire.
    .help = Relancez la configuration initiale pour choisir un niveau de sécurité.
unfinished_search_models = La recherche ne trouve que les mots exacts, car les modèles de recherche par le sens ne sont pas encore téléchargés.
    .help = Relancez la configuration initiale. Elle téléchargera les modèles.
unfinished_settings_protection = La protection des réglages n’est pas encore activée. Les modifications des réglages n’attendent donc pas votre approbation.
    .help = Relancez la configuration initiale. Elle activera cette protection.
unfinished_setup_cut_off = La configuration initiale s’est arrêtée avant la fin, donc il manque peut-être des parties de { -cortexkit }.
    .help = Relancez la configuration initiale. Elle complétera ce qui manque.
unfinished_vault_closed = Vos clés enregistrées ne peuvent pas être utilisées, car le coffre est fermé. Ce n’est pas à cause d’un mot de passe manquant.
    .help = { $computer ->
        [here] Regardez l’état du coffre sur cet ordinateur.
        [unnamed] Regardez l’état du coffre sur l’ordinateur.
       *[other] Regardez l’état du coffre sur { $computer }.
    }
unfinished_vault_locked = { $computer ->
        [here] Vos clés enregistrées ne peuvent pas être utilisées, car le coffre est verrouillé depuis que cet ordinateur a démarré.
        [unnamed] Vos clés enregistrées ne peuvent pas être utilisées, car le coffre est verrouillé depuis que l’ordinateur a démarré.
       *[other] Vos clés enregistrées ne peuvent pas être utilisées, car le coffre est verrouillé depuis que { $computer } a démarré.
    }
    .help = Saisissez le mot de passe du coffre.
unfinished_vault_missing = Vos Fonsos ne peuvent ni se connecter à un compte ni utiliser des clés enregistrées, car le coffre n’est pas encore configuré.
    .help = Relancez la configuration initiale. Elle configurera le coffre.
unfinished_vault_protection = Les commandes de vos Fonsos ne peuvent pas utiliser vos clés enregistrées.
    .help = Relancez la configuration initiale. Elle activera la protection qui manque pour cela.
unknown_module = { $computer ->
        [here] { $module ->
                [missing] L’application a demandé de vérifier une partie qui n’est pas sur cet ordinateur.
               *[other] L’application a demandé de vérifier « { $module } », mais cette partie n’est pas sur cet ordinateur.
            }
        [unnamed] { $module ->
                [missing] L’application a demandé de vérifier une partie qui n’est pas sur cet autre ordinateur.
               *[other] L’application a demandé de vérifier « { $module } », mais cette partie n’est pas sur cet autre ordinateur.
            }
       *[other] { $module ->
                [missing] L’application a demandé de vérifier une partie qui n’est pas sur { $computer }.
               *[other] L’application a demandé de vérifier « { $module } », mais cette partie n’est pas sur { $computer }.
            }
    }
update_already_ended = Cette mise à jour a déjà pris fin.
    .help = Regardez comment elle s’est terminée.
update_cleanup_blocked = { $parts ->
        [missing] Le disque est presque plein, mais les données enregistrées d’une mise à jour ne peuvent pas encore être supprimées.
       *[other] Le disque est presque plein, mais les données enregistrées d’une mise à jour ne peuvent pas encore être supprimées. Parties incluses dans la mise à jour : { $parts }.
    }
    .help = Libérez de la place ailleurs sur le disque.
update_closed_low_space = { $parts ->
        [missing] { $at ->
                [missing] Le disque était presque plein, donc les données enregistrées d’une mise à jour ont été supprimées plus tôt que prévu. Cette mise à jour ne peut plus être annulée.
               *[other] Le disque était presque plein, donc les données enregistrées d’une mise à jour ont été supprimées plus tôt que prévu. Cette mise à jour ne peut plus être annulée. Date et heure de la mise à jour : { $at }.
            }
       *[other] { $at ->
                [missing] Le disque était presque plein, donc les données enregistrées d’une mise à jour ont été supprimées plus tôt que prévu. Cette mise à jour ne peut plus être annulée. Parties incluses dans la mise à jour : { $parts }.
               *[other] Le disque était presque plein, donc les données enregistrées d’une mise à jour ont été supprimées plus tôt que prévu. Cette mise à jour ne peut plus être annulée. Parties incluses dans la mise à jour : { $parts }. Date et heure de la mise à jour : { $at }.
            }
    }
update_did_not_start = On ne sait pas si la mise à jour a commencé.
    .help = Regardez la dernière mise à jour avant de réessayer.
update_failed = La mise à jour a échoué, et toutes les parties ont leur ancienne version.
    .help = Réessayez plus tard.
update_interrupted = { $parts ->
        [missing] { $step ->
                [missing] Une mise à jour s’est arrêtée avant la fin.
               *[other] { $total ->
                        [missing] Une mise à jour s’est arrêtée à l’étape { $step }, avant la fin.
                       *[other] Une mise à jour s’est arrêtée à l’étape { $step } sur { $total }.
                    }
            }
       *[other] { $step ->
                [missing] Une mise à jour s’est arrêtée avant la fin. Parties incluses dans la mise à jour : { $parts }.
               *[other] { $total ->
                        [missing] Une mise à jour s’est arrêtée à l’étape { $step }, avant la fin. Parties incluses dans la mise à jour : { $parts }.
                       *[other] Une mise à jour s’est arrêtée à l’étape { $step } sur { $total }. Parties incluses dans la mise à jour : { $parts }.
                    }
            }
    }
    .help = Relancez la mise à jour pour la terminer.
update_module_unhealthy = { $parts ->
        [missing] { $module ->
                [missing] Une partie de { -cortexkit } ne fonctionne plus depuis une mise à jour.
               *[other] « { $module } » ne fonctionne plus depuis une mise à jour.
            }
       *[other] { $module ->
                [missing] Une partie de { -cortexkit } ne fonctionne plus depuis une mise à jour. Parties incluses dans la mise à jour : { $parts }.
               *[other] « { $module } » ne fonctionne plus depuis une mise à jour. Parties incluses dans la mise à jour : { $parts }.
            }
    }
    .help = Redémarrez cette partie. Si cela continue, demandez de l’aide sur cortexkit.io/support.
update_not_finished = { $updated ->
        [missing] { $not_updated ->
                [missing] La mise à jour ne s’est pas terminée.
               *[other] La mise à jour ne s’est pas terminée. Parties pas encore mises à jour : { $not_updated }.
            }
       *[other] { $not_updated ->
                [missing] La mise à jour ne s’est pas terminée. Parties déjà mises à jour : { $updated }.
               *[other] La mise à jour ne s’est pas terminée. Parties déjà mises à jour : { $updated }. Parties pas encore mises à jour : { $not_updated }.
            }
    }
    .help = Relancez la mise à jour pour la terminer.
update_plan_not_possible = { -cortexkit } n’a trouvé aucun moyen sûr de faire cette mise à jour.
    .help = Laissez { -cortexkit } se vérifier lui-même, puis réessayez.
update_record_unreadable = L’historique d’une mise à jour est illisible.
    .help = Demandez de l’aide sur cortexkit.io/support.
update_recovered = La mise à jour précédente qui s’était arrêtée est réglée : elle a été terminée ou annulée.
    .help = Vous pouvez continuer avec les autres mises à jour.
update_recovery_failed = Une mise à jour précédente s’est arrêtée, et elle n’a pu être ni terminée ni annulée.
    .help = Réessayez. Si cela continue, demandez de l’aide sur cortexkit.io/support.
update_run_not_found = Les détails de cette mise à jour ne sont plus là.
    .help = Regardez plutôt la dernière mise à jour.
update_running = { $parts ->
        [missing] Une mise à jour est encore en cours.
       *[other] Une mise à jour est encore en cours. Parties incluses dans la mise à jour : { $parts }.
    }
update_stop_too_late = La mise à jour est si avancée qu’elle ne peut plus être arrêtée.
    .help = Laissez-la se terminer.
update_undo_interrupted = { $parts ->
        [missing] L’annulation d’une mise à jour s’est arrêtée avant la fin.
       *[other] L’annulation d’une mise à jour s’est arrêtée avant la fin. Parties incluses dans la mise à jour : { $parts }.
    }
    .help = Regardez la mise à jour ou poursuivez l’annulation.
update_undo_running = { $parts ->
        [missing] Une mise à jour est en cours d’annulation.
       *[other] Une mise à jour est en cours d’annulation. Parties incluses dans la mise à jour : { $parts }.
    }
update_undo_unconfirmed = { $parts ->
        [missing] On ne sait pas si une mise à jour est encore en cours d’annulation.
       *[other] On ne sait pas si une mise à jour est encore en cours d’annulation. Parties incluses dans la mise à jour : { $parts }.
    }
    .help = Regardez à nouveau la mise à jour avant de démarrer { -cortexkit }.
vault_did_not_restart = Le service « { -credential-vault } » a été arrêté et n’a pas redémarré.
    .help = Démarrez de nouveau le service { -cortexkit }. Si cela n’aide pas, laissez { -cortexkit } se vérifier lui-même.
vault_key_missing = { $computer ->
        [here] Cet ordinateur ne trouve aucune clé qui ouvre le coffre.
        [unnamed] L’ordinateur ne trouve aucune clé qui ouvre le coffre.
       *[other] { $computer } ne trouve aucune clé qui ouvre le coffre.
    }
    .help = Regardez dans le trousseau de mots de passe de l’ordinateur, ou ouvrez le coffre sur un appareil qui a la clé.
vault_key_store_unavailable = { $computer ->
        [here] Le coffre n’a pas accès à sa clé, car le trousseau de mots de passe de cet ordinateur est verrouillé ou ne répond pas.
        [unnamed] Le coffre n’a pas accès à sa clé, car le trousseau de mots de passe de l’ordinateur est verrouillé ou ne répond pas.
       *[other] Le coffre n’a pas accès à sa clé, car le trousseau de mots de passe de { $computer } est verrouillé ou ne répond pas.
    }
    .help = Déverrouillez-le pour que le coffre puisse lire sa clé.
vault_locked = Le coffre ne peut pas lire vos clés enregistrées.
    .help = { $computer ->
        [here] Regardez l’état du coffre sur cet ordinateur.
        [unnamed] Regardez l’état du coffre sur l’ordinateur.
       *[other] Regardez l’état du coffre sur { $computer }.
    }
vault_password_needed = Le coffre ne peut pas lire vos clés enregistrées tant qu’il n’a pas reçu son mot de passe.
    .help = Saisissez le mot de passe du coffre.
vault_waits_for_password = Le coffre attend son mot de passe.
    .help = Déverrouillez le coffre, puis réessayez.
verify_cancelled = La fenêtre « Confirmez que c’est vous » a été fermée avant qu’une réponse soit prise en compte.
    .help = Réessayez si vous le voulez toujours.
verify_declined = La réponse à « Confirmez que c’est vous » a été non.
verify_setup_needed = { $computer ->
        [here] Cet ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
        [unnamed] L’ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
       *[other] { $computer } n’est pas encore configuré pour « Confirmez que c’est vous ».
    }
    .help = Relancez la configuration initiale. Elle complétera ce qui manque.
verify_unavailable = { $computer ->
        [here] « Confirmez que c’est vous » n’a pas fonctionné sur cet ordinateur.
        [unnamed] « Confirmez que c’est vous » n’a pas fonctionné sur l’ordinateur.
       *[other] « Confirmez que c’est vous » n’a pas fonctionné sur { $computer }.
    }
    .help = Réessayez, ou faites-le sur un autre appareil associé.

account_entry_changed = L’ordinateur choisi ne correspond à aucune entrée de votre compte.
    .help = Sélectionnez à nouveau son entrée dans votre compte.

account_list_unreadable = { -cortexkit } n’a pas pu lire la liste des ordinateurs de votre compte.
    .help = Réessayez.

backup_changed = Cette sauvegarde n’est plus disponible.
    .help = Sélectionnez à nouveau une sauvegarde.

backup_needed = Aucune sauvegarde n’a été choisie.
    .help = Affichez la liste des sauvegardes, puis choisissez-en une par son identifiant.

backup_not_ready = Cette sauvegarde n’est pas prête pour la restauration.
    .help = Vérifiez votre connexion avant de continuer.

backup_unreadable = { -cortexkit } n’a pas pu lire la liste ou les détails des sauvegardes.
    .help = Réessayez.

data_on_other_disk = { $module } utilise un autre disque. Ses données restent en l’état.

delete_last_backup = { $computer ->
        [unnamed] Supprimer la dernière sauvegarde de l’ordinateur perdu quand vous n’en aurez plus besoin
       *[other] Supprimer la dernière sauvegarde de { $computer } quand vous n’en aurez plus besoin
    }

destination_unreadable = { $computer ->
        [here] { -cortexkit } n’a pas pu vérifier les dossiers de données de cet ordinateur. Rien n’a changé.
        [unnamed] { -cortexkit } n’a pas pu vérifier les dossiers de données de l’ordinateur concerné. Rien n’a changé.
       *[other] { -cortexkit } n’a pas pu vérifier les dossiers de données de { $computer }. Rien n’a changé.
    }
    .short = Dossiers non vérifiés. Rien n’a changé.

dismiss_not_allowed = Cette restauration ne peut pas être fermée pour le moment.

download_models = Télécharger les modèles pour la recherche et la voix
    .help = Ces modèles sont nécessaires aux fonctions de recherche ou de voix que vous avez activées.

download_timed_out = Le téléchargement n’a pas avancé pendant cinq minutes.
    .help = Vérifiez votre connexion, puis continuez la restauration.

folder_unreadable = Les données de la sauvegarde ou le dossier qui doit les recevoir ne peuvent pas être utilisés.
    .short = Données ou dossier de destination inutilisables

here_unreadable = { $computer ->
        [here] { -cortexkit } n’a pas pu vérifier ce qui serait perdu sur cet ordinateur. Rien n’a changé.
        [unnamed] { -cortexkit } n’a pas pu vérifier ce qui serait perdu sur l’ordinateur concerné. Rien n’a changé.
       *[other] { -cortexkit } n’a pas pu vérifier ce qui serait perdu sur { $computer }. Rien n’a changé.
    }
    .short = Pertes possibles non vérifiées. Rien n’a changé.

installer_busy = Une installation, une mise à jour, une désinstallation ou une restauration est déjà en cours.
    .help = Attendez qu’elle se termine avant de continuer.

interrupted = La restauration s’est interrompue en remettant en place les données d’une partie.
    .short = Restauration interrompue en plaçant les données

look_at_permissions = { $computer ->
        [here] Passer en revue les autorisations sur cet ordinateur
        [unnamed] Passer en revue les autorisations sur l’ordinateur concerné
       *[other] Passer en revue les autorisations sur { $computer }
    }
    .help = Certaines doivent être accordées à nouveau.

loss_changed = { $computer ->
        [here] Les données qui seraient supprimées sur cet ordinateur ont changé depuis que vous avez vu le plan.
        [unnamed] Les données qui seraient supprimées sur l’ordinateur concerné ont changé depuis que vous avez vu le plan.
       *[other] Les données qui seraient supprimées sur { $computer } ont changé depuis que vous avez vu le plan.
    }
    .short = La liste des données à supprimer a changé
    .help = Préparez un nouveau plan.

machine_bad_args = Cette version ne comprend pas la demande de choisir avec lequel des deux ordinateurs vous continuez.
    .short = Cette version ne comprend pas le choix
    .help = Vérifiez si une mise à jour est disponible.

machine_keep_both_not_yet = Cette version ne permet pas encore de garder les deux ordinateurs. Rien de { -cortexkit } ne fonctionne sur l’ordinateur copié tant que vous n’avez pas choisi.
    .short = L’ordinateur copié attend votre choix
    .help = Choisissez avec lequel des deux ordinateurs vous continuez.

machine_needs_person = Le coffre a besoin de votre clé de récupération ou de votre mot de passe, mais n’a pas pu vous le demander.
    .short = Clé de récupération ou mot de passe nécessaire
    .help = Ouvrez le coffre depuis un terminal.

machine_not_waiting = { $computer ->
        [here] Cet ordinateur n’est pas en attente de votre choix entre les deux ordinateurs.
        [unnamed] L’ordinateur concerné n’est pas en attente de votre choix entre les deux ordinateurs.
       *[other] { $computer } n’est pas en attente de votre choix entre les deux ordinateurs.
    }
    .short = Aucun choix n’est en attente

machine_service_too_old = Le service de { -cortexkit } est trop ancien pour vous demander avec quel ordinateur vous continuez.
    .short = Le service est trop ancien pour poser la question
    .help = Installez la mise à jour.

machine_service_unreadable = { $computer ->
        [here] Le service n’a pas indiqué si { -cortexkit } a été copié sur cet ordinateur.
        [unnamed] Le service n’a pas indiqué si { -cortexkit } a été copié sur l’ordinateur concerné.
       *[other] Le service n’a pas indiqué si { -cortexkit } a été copié sur { $computer }.
    }
    .short = Le service n’a pas indiqué s’il s’agit d’une copie
    .help = Vérifiez que { -cortexkit } est en cours d’exécution, puis réessayez.

machine_state_changed = { $computer ->
        [here] L’état de cet ordinateur a changé depuis qu’on vous a demandé quel ordinateur utiliser.
        [unnamed] L’état de l’ordinateur concerné a changé depuis qu’on vous a demandé quel ordinateur utiliser.
       *[other] L’état de { $computer } a changé depuis qu’on vous a demandé quel ordinateur utiliser.
    }
    .short = L’état de l’ordinateur a changé
    .help = Affichez à nouveau la question.

machine_use_again_not_yet = Cette version ne peut pas réutiliser un ordinateur qu’un autre a remplacé, car ses Fonsos et leurs discussions seraient supprimés. Rien n’a été modifié.
    .help = Continuez avec l’autre ordinateur et recherchez les mises à jour.
machine_vault_closed = { $computer ->
        [here] Les clés enregistrées ne peuvent pas être ouvertes sur cet ordinateur.
        [unnamed] Les clés enregistrées ne peuvent pas être ouvertes sur l’ordinateur concerné.
       *[other] Les clés enregistrées ne peuvent pas être ouvertes sur { $computer }.
    }
    .help = Ouvrez le coffre avec la clé de récupération ou le mot de passe.

machine_vault_not_opened = Les clés enregistrées n’ont pas pu être ouvertes depuis l’endroit où vous avez fait la demande.
    .short = Les clés enregistrées n’ont pas pu être ouvertes
    .help = { $computer ->
            [here] Ouvrez le coffre depuis un terminal sur cet ordinateur.
            [unnamed] Ouvrez le coffre depuis un terminal sur l’ordinateur concerné.
           *[other] Ouvrez le coffre depuis un terminal sur { $computer }.
        }

machine_vault_too_old = { $computer ->
        [here] « { -credential-vault } » est trop ancien pour vérifier si les clés enregistrées peuvent être ouvertes sur cet ordinateur.
        [unnamed] « { -credential-vault } » est trop ancien pour vérifier si les clés enregistrées peuvent être ouvertes sur l’ordinateur concerné.
       *[other] « { -credential-vault } » est trop ancien pour vérifier si les clés enregistrées peuvent être ouvertes sur { $computer }.
    }
    .short = Le coffre est trop ancien pour vérifier les clés
    .help = Installez la mise à jour.

machine_vault_unsure = { $computer ->
        [here] « { -credential-vault } » n’a pas pu vérifier si les clés enregistrées peuvent être ouvertes sur cet ordinateur.
        [unnamed] « { -credential-vault } » n’a pas pu vérifier si les clés enregistrées peuvent être ouvertes sur l’ordinateur concerné.
       *[other] « { -credential-vault } » n’a pas pu vérifier si les clés enregistrées peuvent être ouvertes sur { $computer }.
    }
    .short = On ne sait pas si les clés peuvent être ouvertes
    .help = Réessayez.

module_restore_failed = Une partie de { -cortexkit } n’a pas donné de résultat complet pour sa restauration.
    .short = Une partie n’a pas donné le résultat de sa restauration

module_start_failed = Une partie de { -cortexkit } n’a pas pu démarrer avec les données de la sauvegarde.
    .short = Une partie n’a pas démarré avec les données sauvegardées

new_plan_needed = { $computer ->
        [here] Rien n’a changé sur cet ordinateur.
        [unnamed] Rien n’a changé sur l’ordinateur concerné.
       *[other] Rien n’a changé sur { $computer }.
    }
    .help = Préparez un nouveau plan de restauration pour vérifier ce qui serait perdu maintenant.

new_recovery_key = Créer une nouvelle clé de récupération
    .help = Elle vous permettra d’ouvrir le coffre s’il perd sa propre clé.

no_device_list = « { -connected-devices } » n’a pas encore lu la liste des ordinateurs de votre compte.
    .short = La liste des ordinateurs n’est pas encore prête
    .help = Vérifiez la connexion à Internet.

no_room = Il n’y a pas assez de place pour restaurer ces données. Espace disponible : { $free_bytes }. Espace nécessaire : { $needed_bytes }.
    .short = Pas assez de place pour la restauration
    .help = Libérez de l’espace, puis réessayez.

not_in_account = { $computer ->
        [here] Cet ordinateur n’est pas encore dans votre compte { -cortexkit }.
        [unnamed] L’ordinateur concerné n’est pas encore dans votre compte { -cortexkit }.
       *[other] { $computer } n’est pas encore dans votre compte { -cortexkit }.
    }
    .help = Rejoignez votre compte depuis l’ordinateur concerné avant de restaurer la sauvegarde.

operator_declined = La demande n’a pas été approuvée. Rien n’a changé.

operator_presence_unavailable = { -cortexkit } n’a pas pu vous demander de confirmer que c’est vous.

output_unavailable = { -cortexkit } n’a pas pu afficher les détails de la restauration.

pair_phone = { $computer ->
        [here] Associer votre téléphone à cet ordinateur
        [unnamed] Associer votre téléphone à l’ordinateur concerné
       *[other] Associer votre téléphone à { $computer }
    }

plan_invalid = { -cortexkit } n’a pas pu établir de plan de restauration pour cette sauvegarde.
    .help = Vérifiez si une mise à jour est disponible.

programs_changed = { $computer ->
        [here] Les programmes sur cet ordinateur ont changé depuis le début de la restauration.
        [unnamed] Les programmes sur l’ordinateur concerné ont changé depuis le début de la restauration.
       *[other] Les programmes sur { $computer } ont changé depuis le début de la restauration.
    }
    .short = Les programmes ont changé pendant la restauration
    .help = Revenez à l’état d’avant la restauration, puis préparez un nouveau plan.

remove_lost_computer = Retirez l’ancien ordinateur de votre compte : utilisez Alfonso sur un autre ordinateur ou sur votre téléphone, ou rendez-vous sur account.cortexkit.io.
remove_lost_unavailable = Cette version de { -cortexkit } ne peut pas retirer un ordinateur perdu de votre compte pendant une restauration.
    .short = La restauration ne peut pas retirer l’ordinateur perdu
    .help = Retirez d’abord l’ordinateur perdu de votre compte, puis recommencez.

restore_interrupted = On ne sait pas jusqu’où la restauration est allée.
    .help = Vérifiez l’état de la restauration avant de réessayer.

restore_open = Une restauration est déjà ouverte.

restore_record_unreadable = Laissez les dossiers de données là où ils sont. { -cortexkit } n’a pas pu vérifier ou noter ce qui a changé.
    .short = Laissez les dossiers de données là où ils sont.
    .help = Essayez de continuer la restauration sans déplacer les dossiers.

restore_running = Cette restauration est déjà en cours.

resume_not_allowed = Cette restauration ne peut pas continuer dans son état actuel.
    .help = Vérifiez son état.

review_too_long = { $computer ->
        [here] Cette restauration supprimerait sur cet ordinateur trop de données pour les montrer dans une seule question.
        [unnamed] Cette restauration supprimerait sur l’ordinateur concerné trop de données pour les montrer dans une seule question.
       *[other] Cette restauration supprimerait sur { $computer } trop de données pour les montrer dans une seule question.
    }
    .short = Trop de données seraient supprimées pour les lister
    .help = Déplacez ou supprimez d’abord une partie de ces données.

run_unknown = { -cortexkit } n’a pas pu trouver cette restauration.
    .help = Vérifiez l’identifiant de la restauration.

service_unavailable = { -cortexkit } n’a pas pu confirmer ce qu’il est advenu de la demande de restauration.
    .short = On ne sait pas ce qu’il est advenu de la demande
    .help = Vérifiez l’état de la restauration avant de réessayer.

settings_unavailable = Cette version de { -cortexkit } ne peut pas appliquer les réglages de ce plan de restauration.
    .short = Impossible d’appliquer les réglages du plan
    .help = Préparez un nouveau plan avant de continuer.

space_unknown = { -cortexkit } n’a pas pu vérifier combien de place cette sauvegarde nécessite. Rien n’a changé.
    .short = Espace nécessaire inconnu. Rien n’a changé.

start_timed_out = Cette partie n’a pas fini de démarrer avec les données de la sauvegarde.
    .short = Une partie n’a pas fini de démarrer

still_writing = Un programme d’une tentative précédente travaille encore sur les données de cette partie. Rien d’autre n’a changé.
    .short = Données en cours de traitement. Rien d’autre n’a changé.
    .help = Réessayez lorsque le programme aura terminé.

too_many_fonsos = { $computer ->
        [here] Plus de 200 Fonsos seraient supprimés sur cet ordinateur, ce qui ne permet pas de les montrer un par un.
        [unnamed] Plus de 200 Fonsos seraient supprimés sur l’ordinateur concerné, ce qui ne permet pas de les montrer un par un.
       *[other] Plus de 200 Fonsos seraient supprimés sur { $computer }, ce qui ne permet pas de les montrer un par un.
    }
    .short = Trop de Fonsos seraient supprimés pour les lister
    .help = Déplacez-les ou supprimez-les d’abord.

undo_not_allowed = Rien ne peut être annulé dans cette restauration pour le moment.

update_first = { $parts ->
        [missing] { -cortexkit } a besoin d’une mise à jour avant que vous puissiez continuer la restauration.
        [one] { $parts } a besoin d’une mise à jour avant que vous puissiez continuer la restauration.
       *[other] Ces parties ont besoin d’une mise à jour avant que vous puissiez continuer la restauration : { $parts }.
    }
    .short = Une mise à jour est nécessaire pour continuer
    .help = Mettez d’abord { -cortexkit } à jour.

update_required = Cette sauvegarde nécessite une version plus récente.
    .help = Mettez d’abord { -cortexkit } à jour.

wrong_account = La sauvegarde vient d’un autre compte.
    .help = Choisissez une sauvegarde de ce compte.

needs_recovery_key = La sauvegarde ne peut pas être ouverte sans la clé de récupération de votre compte.
    .short = Clé de récupération nécessaire
    .help = Saisissez la clé de récupération pour continuer la restauration.

needs_sign_in = Pour restaurer une sauvegarde, vous devez être connecté à votre compte { -cortexkit }.
    .short = Connexion au compte nécessaire
    .help = Connectez-vous à votre compte, puis continuez la restauration.

plan_not_confirmed = { -cortexkit } n’a pas pu vérifier pour le moment la sauvegarde ou les ordinateurs de votre compte.
    .short = Impossible de vérifier la sauvegarde ou les ordinateurs
    .help = Vérifiez la connexion internet, puis réessayez.

recovery_incomplete = Il manque une clé dans la copie de récupération de votre compte. Une autre clé de récupération n’y changera rien.
    .short = Il manque une clé dans la copie de récupération de votre compte

recovery_key_wrong = Cette clé de récupération n’a pas ouvert la sauvegarde de votre compte.
    .help = Vérifiez la clé de récupération, puis saisissez-la de nouveau.

recovery_not_set_up = Cette sauvegarde ne peut pas être ouverte avec une clé de récupération, car aucune n’était configurée quand elle a été faite.
    .short = Aucune clé de récupération pour cette sauvegarde
    .help = Si l’ancien ordinateur fonctionne encore, configurez-y une clé de récupération et faites une nouvelle sauvegarde. Restaurez ensuite celle-ci.

recovery_other_key = Cette clé de récupération est valide, mais elle appartient à autre chose, pas aux sauvegardes de votre compte.
    .short = Gardez cette clé de récupération : elle sert à autre chose
    .help = Gardez bien cette clé de récupération.

recovery_unavailable = Le coffre n’a pas pu vérifier la clé de récupération.
    .help = Réessayez.

recovery_unreachable = Impossible d’accéder à votre compte { -cortexkit }. La clé de récupération n’a donc pas été vérifiée.
    .short = Clé de récupération non vérifiée
    .help = Vérifiez la connexion internet, puis réessayez.

recovery_uses_old_code = Les sauvegardes de votre compte s’ouvrent encore avec l’ancien code de récupération, pas avec les 24 mots de récupération.
    .short = Ancien code de récupération nécessaire
    .help = Saisissez l’ancien code de récupération pour continuer la restauration.

restore_data_moved = Le réglage du dossier de données de « { $module } » a changé depuis la restauration. Rien n’a donc été déplacé.
    .short = Le réglage d’un dossier de données a changé
    .help = Remettez le réglage du dossier comme avant, puis réessayez.

restore_name_taken = Il y a déjà quelque chose à l’emplacement dont la restauration a besoin : { $path }.
    .short = Un nom nécessaire à la restauration est déjà pris
    .help = Regardez ce qui s’y trouve. Si vous n’en avez pas besoin, déplacez-le ailleurs, puis réessayez.
