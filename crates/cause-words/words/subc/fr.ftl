answered_elsewhere = La question a déjà reçu une réponse ailleurs ou était déjà fermée. Votre réponse n’a pas été prise en compte.
approval_key_unknown = Cet appareil ne peut pas encore approuver de demandes sur l’ordinateur.
    .help = Répondez sur l’ordinateur lui-même ou sur un autre appareil autorisé à y approuver des demandes.
approval_key_waits = Cet appareil attend l’autorisation d’approuver des demandes sur l’ordinateur.
    .help = Sur l’ordinateur, répondez à la question concernant cet appareil, puis réessayez.
approval_proof_invalid = L’ordinateur n’a pas pu vérifier votre approbation. Rien n’a été approuvé.
    .help = Répondez sur l’ordinateur lui-même ou sur un autre appareil autorisé à y approuver des demandes.
computer_needs_sign_in = Connectez-vous à votre compte pour démarrer { -cortexkit } sur cet ordinateur.
    .help = Connectez-vous sur cet ordinateur.

ask_approver_device = autoriser « { $device } » ({ $kind ->
        [phone] téléphone
        [paired_computer] ordinateur associé
       *[this_computer] cet ordinateur
    }, { $fingerprint }) à approuver des demandes sur cet ordinateur. Si c’est inattendu, refusez
    .alone = Autoriser « { $device } » ({ $kind ->
        [phone] téléphone
        [paired_computer] ordinateur associé
       *[this_computer] cet ordinateur
    }, { $fingerprint }) à approuver des demandes sur cet ordinateur ? Si c’est inattendu, refusez.
ask_approver_key = autoriser « { $device } » ({ $kind }, { $fingerprint }) à approuver des demandes sur cet ordinateur. Si c’est inattendu, refusez
    .alone = Autoriser « { $device } » ({ $kind }, { $fingerprint }) à approuver des demandes sur cet ordinateur ? Si c’est inattendu, refusez.
ask_reset_approvers = créer une nouvelle liste d’appareils autorisés à approuver, car cet ordinateur a une nouvelle identité dans votre compte
    .alone = Cet ordinateur a une nouvelle identité dans votre compte. Créer une nouvelle liste d’appareils autorisés à approuver ?

helpers_not_ended = { -cortexkit } n’a pas pu vérifier si les programmes lancés par une partie s’étaient arrêtés. Les données de cette partie n’ont pas été modifiées.
part_busy = La fonction « { $module } » est occupée à autre chose en ce moment.
    .help = Réessayez dans un instant.
part_coming_back = Les données de « { $module } » sont en cours de restauration depuis une sauvegarde. Cela peut prendre des heures.
    .help = « { $module } » redémarrera ensuite. Réessayez à ce moment-là.
part_needs_update = « { $module } » a besoin d’une autre partie de { -cortexkit }, qui manque ou qui est trop ancienne.
    .help = Vérifiez s’il y a des mises à jour et si tout est installé.
part_not_installed = { $computer ->
        [here] La fonction « { $module } » n’est pas installée sur cet ordinateur.
        [unnamed] La fonction « { $module } » n’est pas installée sur l’ordinateur.
       *[other] La fonction « { $module } » n’est pas installée sur { $computer }.
    }
    .help = Installez-la si vous voulez l’utiliser.
part_not_working = « { $module } » ne peut pas fonctionner pour le moment.
part_settings_unreadable = { -cortexkit } n’arrive pas à lire les réglages que vous avez approuvés, donc « { $module } » ne peut pas démarrer.
    .help = Approuvez à nouveau les réglages, ou laissez { -cortexkit } se vérifier lui-même.
part_starting = « { $module } » est encore en train de démarrer.
    .help = Réessayez dans un instant.
part_stopped = La fonction « { $module } » est à l’arrêt.
    .help = Démarrez-la. Si elle s’arrête à nouveau, laissez { -cortexkit } se vérifier lui-même.
part_switched_off = La fonction « { $module } » est désactivée.
    .help = Activez-la si vous voulez l’utiliser.
part_waits_for_settings = « { $module } » ne peut pas démarrer tant qu’une modification de ses réglages ou du programme n’est pas approuvée.
    .help = Regardez les modifications qui attendent votre approbation.
update_cut_off = La dernière mise à jour s’est terminée sans indiquer son résultat.
    .help = Relancez la mise à jour. Elle terminera ce qui reste à faire ou l’annulera.
verify_another_open = Une question « Confirmez que c’est vous » posée plus tôt attend encore une réponse.
    .help = Répondez à cette question ou fermez-la, puis réessayez.
verify_declined = La réponse à « Confirmez que c’est vous » a été négative.
verify_failed = { -cortexkit } n’a pas pu vérifier que c’est vous.
    .help = Réessayez. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
verify_needs_setup = { $computer ->
        [here] Cet ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
        [unnamed] L’ordinateur n’est pas encore configuré pour « Confirmez que c’est vous ».
       *[other] { $computer } n’est pas encore configuré pour « Confirmez que c’est vous ».
    }
    .help = Relancez la configuration initiale. Elle complétera ce qui manque.
verify_no_password = { $computer ->
        [here] Votre compte utilisateur sur cet ordinateur n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
        [unnamed] Votre compte utilisateur sur l’ordinateur n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
       *[other] Votre compte utilisateur sur { $computer } n’a pas de mot de passe, donc { -cortexkit } ne peut pas vérifier que c’est vous.
    }
    .help = Donnez-lui un mot de passe, puis réessayez.
verify_nobody_here = { $computer ->
        [here] Personne n’a ouvert de session sur cet ordinateur, donc « Confirmez que c’est vous » n’a pas pu s’afficher.
        [unnamed] Personne n’a ouvert de session sur l’ordinateur, donc « Confirmez que c’est vous » n’a pas pu s’afficher.
       *[other] Personne n’a ouvert de session sur { $computer }, donc « Confirmez que c’est vous » n’a pas pu s’afficher.
    }
    .help = Ouvrez une session directement sur l’ordinateur, puis réessayez.
verify_not_for_root = { $computer ->
        [here] { -cortexkit } fonctionne sur cet ordinateur avec le compte « root », et « Confirmez que c’est vous » ne marche pas avec ce compte.
        [unnamed] { -cortexkit } fonctionne sur l’ordinateur avec le compte « root », et « Confirmez que c’est vous » ne marche pas avec ce compte.
       *[other] { -cortexkit } fonctionne sur { $computer } avec le compte « root », et « Confirmez que c’est vous » ne marche pas avec ce compte.
    }
    .help = Installez et utilisez { -cortexkit } avec votre propre compte utilisateur.
verify_not_possible = { $computer ->
        [here] « Confirmez que c’est vous » ne fonctionne pas sur cet ordinateur.
        [unnamed] « Confirmez que c’est vous » ne fonctionne pas sur l’ordinateur.
       *[other] « Confirmez que c’est vous » ne fonctionne pas sur { $computer }.
    }
verify_only_in_app = Cela ne peut pas être confirmé depuis un terminal.
    .help = Faites-le dans Alfonso.
verify_timed_out = Personne n’a répondu à temps à « Confirmez que c’est vous ».
    .help = Réessayez et répondez à la question.
verify_wait_a_moment = Plusieurs réponses à « Confirmez que c’est vous » ont été négatives. Il faut donc attendre avant d’afficher une nouvelle question.
    .help = Réessayez dans { LEFT($until) }.
verify_withdrawn = La fenêtre « Confirmez que c’est vous » a été fermée avant qu’une réponse soit prise en compte.
    .help = Réessayez si vous le voulez toujours.
verify_wrong_password = Le mot de passe n’a pas été confirmé.
    .help = Réessayez avec le mot de passe qui vous sert à ouvrir votre session sur l’ordinateur.

ask_add_parts = ajouter { WORDS($parts, -cortexkit-part) } à { -cortexkit }. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Ajouter { WORDS($parts, -cortexkit-part) } à { -cortexkit } ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_approve_review = approuver la demande de { $computer }. Vérifiez d’abord que { $computer } affiche le même code : { $code }
    .alone = Approuver la demande de { $computer } ? Vérifiez d’abord que { $computer } affiche le même code : { $code }
ask_change_level = { $from ->
        [missing] régler le niveau de sécurité sur « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } »
        [open] passer le niveau de sécurité de « Ouvert » à « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } »
        [balanced] passer le niveau de sécurité de « Équilibré » à « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } »
        [careful] passer le niveau de sécurité de « Prudent » à « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } »
       *[locked] passer le niveau de sécurité de « Verrouillé » à « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } »
    }. { $count ->
        [0] Rien d’autre ne change
        [one] { $count } réglage change
        [many] { $count } de réglages changent
       *[other] { $count } réglages changent
    }. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : programme inconnu
       *[program] { $program ->
            [missing] Attention : programme inconnu
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = { $from ->
        [missing] Régler le niveau de sécurité sur « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } » ?
        [open] Passer le niveau de sécurité de « Ouvert » à « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } » ?
        [balanced] Passer le niveau de sécurité de « Équilibré » à « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } » ?
        [careful] Passer le niveau de sécurité de « Prudent » à « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } » ?
       *[locked] Passer le niveau de sécurité de « Verrouillé » à « { $to ->
                [open] Ouvert
                [balanced] Équilibré
                [careful] Prudent
               *[locked] Verrouillé
            } » ?
    } { $count ->
        [0] Rien d’autre ne change
        [one] { $count } réglage change
        [many] { $count } de réglages changent
       *[other] { $count } réglages changent
    }. { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : programme inconnu.
       *[program] { $program ->
            [missing] Attention : programme inconnu.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_control_parts = autoriser jusqu’à 30 min : arrêter ou remplacer des parties de { -cortexkit } et appliquer des réglages. { $who ->
        [alfonso] Demande d’Alfonso
        [unknown] Programme inconnu !
       *[program] { $program ->
            [missing] Programme inconnu !
           *[other] Programme : « { $program } »
        }
    }
    .alone = Autoriser jusqu’à 30 min : arrêter ou remplacer des parties de { -cortexkit } et appliquer des réglages ? { $who ->
        [alfonso] Demande d’Alfonso.
        [unknown] Programme inconnu !
       *[program] { $program ->
            [missing] Programme inconnu !
           *[other] Programme : « { $program } ».
        }
    }
ask_delete_account = supprimer votre compte { -cortexkit }. Une fois commencée, la suppression ne peut plus être annulée
    .alone = Supprimer votre compte { -cortexkit } ? Une fois commencée, la suppression ne peut plus être annulée.
ask_keep_level = garder ce niveau de sécurité même après mise à jour. Aucun réglage ne change maintenant. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : programme inconnu
       *[program] { $program ->
            [missing] Attention : programme inconnu
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Garder ce niveau de sécurité même après mise à jour ? Aucun réglage ne change maintenant. { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : programme inconnu.
       *[program] { $program ->
            [missing] Attention : programme inconnu.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_prepare_update = préparer une mise à jour du service { -cortexkit }, vérifiée avant de démarrer. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Préparer une mise à jour du service { -cortexkit }, vérifiée avant de démarrer ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_protection_off = désactiver la protection des réglages { -cortexkit }. Tout programme que vous lancez pourra les changer. { $who ->
        [alfonso] Demande d’Alfonso
        [unknown] Programme inconnu !
       *[program] { $program ->
            [missing] Programme inconnu !
           *[other] Programme : « { $program } »
        }
    }
    .alone = Désactiver la protection des réglages { -cortexkit } ? Tout programme que vous lancez pourra les changer. { $who ->
        [alfonso] Demande d’Alfonso.
        [unknown] Programme inconnu !
       *[program] { $program ->
            [missing] Programme inconnu !
           *[other] Programme : « { $program } ».
        }
    }
ask_protection_on = activer la protection des réglages. Tout changement attendra votre accord. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Activer la protection des réglages ? Tout changement attendra votre accord. { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_release_name = libérer le nom réservé à « { $module } ». Un autre programme pourra l’utiliser. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Libérer le nom réservé à « { $module } » ? Un autre programme pourra l’utiliser. { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_reload = redémarrer « { $module } » pour que cette partie relise ses réglages. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Redémarrer « { $module } » pour que cette partie relise ses réglages ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_remove_parts = retirer { WORDS($parts, -cortexkit-part) } de { -cortexkit }. Les données restent sur cet ordinateur. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Retirer { WORDS($parts, -cortexkit-part) } de { -cortexkit } ? Les données restent sur cet ordinateur. { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_repair_parts = réparer les entrées de { WORDS($parts, -cortexkit-part) } dans les réglages de { -cortexkit }. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Réparer les entrées de { WORDS($parts, -cortexkit-part) } dans les réglages de { -cortexkit } ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_rescan = appliquer le fichier de réglages du service { -cortexkit } tel qu’il sera à la confirmation. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Programme inconnu !
       *[program] { $program ->
            [missing] Programme inconnu !
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Appliquer le fichier de réglages du service { -cortexkit } tel qu’il sera à la confirmation ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Programme inconnu !
       *[program] { $program ->
            [missing] Programme inconnu !
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_restart = redémarrer « { $module } ». { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Redémarrer « { $module } » ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_start = démarrer « { $module } ». Cette partie était arrêtée. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Démarrer « { $module } » ? Cette partie était arrêtée. { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_stop = arrêter « { $module } ». Cette partie restera arrêtée jusqu’à ce qu’on la démarre. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Arrêter « { $module } » ? Cette partie restera arrêtée jusqu’à ce qu’on la démarre. { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_swap = remplacer la copie en marche de « { $module } » par une nouvelle, sans pause. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Remplacer la copie en marche de « { $module } » par une nouvelle, sans pause ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_update_service = mettre à jour le service { -cortexkit } sans le redémarrer. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Mettre à jour le service { -cortexkit } sans le redémarrer ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
           *[other] Demandé par le programme « { $program } ».
        }
    }
continue_no_progress = La restauration a été relancée trois fois sans avancer.
    .help = Continuez-la ou annulez-la.
module_not_stopped = Une partie de { -cortexkit } ne s’est pas arrêtée, donc ses données n’ont pas encore pu être remplacées.
    .help = Continuez la restauration pour réessayer.
copied_computer = { $computer ->
        [here] { -cortexkit } a été copié sur cet ordinateur depuis un autre, donc il n’y fonctionne pas encore.
        [unnamed] { -cortexkit } a été copié sur l’ordinateur concerné depuis un autre, donc il n’y fonctionne pas encore.
       *[other] { -cortexkit } a été copié sur { $computer } depuis un autre ordinateur, donc il n’y fonctionne pas encore.
    }
    .help = Choisissez avec lequel des deux ordinateurs vous continuez.
replaced_computer = { $computer ->
        [here] Un autre ordinateur a remplacé celui-ci, donc { -cortexkit } ne fonctionne pas ici.
        [unnamed] Un autre ordinateur a remplacé l’ordinateur concerné, donc { -cortexkit } n’y fonctionne pas.
       *[other] Un autre ordinateur a remplacé { $computer }, donc { -cortexkit } n’y fonctionne pas.
    }
    .help = { $computer ->
            [here] Continuez avec l’autre ordinateur. Si vous réutilisez celui-ci, ses Fonsos et leurs discussions peuvent être supprimés définitivement.
            [unnamed] Continuez avec l’autre ordinateur. Si vous réutilisez l’ancien, ses Fonsos et leurs discussions peuvent être supprimés définitivement.
           *[other] Continuez avec l’autre ordinateur. Si vous réutilisez { $computer }, ses Fonsos et leurs discussions peuvent être supprimés définitivement.
        }
note_approvers_start_anew = Vos appareils ne peuvent pas approuver ici avant que vous les autorisiez à nouveau.
note_approvers_place_adder = Toute personne qui ajoute cet ordinateur avec ce code pourra aussi y approuver ou refuser des demandes.
