part_busy = « { $module } » est occupé à autre chose en ce moment.
    .help = Réessayez dans un instant.
part_coming_back = Les données de « { $module } » sont en cours de restauration depuis une sauvegarde. Cela peut prendre des heures.
    .help = « { $module } » redémarrera ensuite. Réessayez à ce moment-là.
part_needs_update = « { $module } » a besoin d’une autre partie de { -cortexkit }, qui manque ou qui est trop ancienne.
    .help = Vérifiez s’il y a des mises à jour et si tout est installé.
part_not_installed = { $computer ->
        [here] « { $module } » n’est pas installé sur cet ordinateur.
        [unnamed] « { $module } » n’est pas installé sur l’ordinateur.
       *[other] « { $module } » n’est pas installé sur { $computer }.
    }
    .help = Installez-le si vous voulez l’utiliser.
part_settings_unreadable = { -cortexkit } n’arrive pas à lire les réglages que vous avez approuvés, donc « { $module } » ne peut pas démarrer.
    .help = Approuvez à nouveau les réglages, ou laissez { -cortexkit } se vérifier lui-même.
part_starting = « { $module } » est encore en train de démarrer.
    .help = Réessayez dans un instant.
part_stopped = « { $module } » n’est pas lancé.
    .help = Relancez-le. S’il s’arrête à nouveau, laissez { -cortexkit } se vérifier lui-même.
part_switched_off = « { $module } » est désactivé.
    .help = Activez-le si vous voulez l’utiliser.
part_waits_for_settings = « { $module } » ne peut pas démarrer tant qu’une modification de ses réglages ou du programme n’est pas approuvée.
    .help = Regardez les modifications qui attendent votre approbation.
update_cut_off = La dernière mise à jour s’est terminée sans indiquer son résultat.
    .help = Relancez la mise à jour. Elle terminera ce qui reste à faire ou l’annulera.
verify_another_open = Une question « Confirmez que c’est vous » posée plus tôt attend encore une réponse.
    .help = Répondez à cette question ou fermez-la, puis réessayez.
verify_declined = La réponse à « Confirmez que c’est vous » a été non.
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
verify_wait_a_moment = La réponse à « Confirmez que c’est vous » a été non plusieurs fois, donc la prochaine question doit attendre.
    .help = Réessayez dans { LEFT($until) }.
verify_withdrawn = « Confirmez que c’est vous » s’est fermé avant qu’une réponse soit prise en compte.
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
ask_control_parts = autoriser 30 min au plus : arrêter, (re)démarrer, remplacer des parties de { -cortexkit }. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : programme inconnu
       *[program] { $program ->
            [missing] Attention : programme inconnu
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Autoriser 30 min au plus : arrêter, (re)démarrer, remplacer des parties de { -cortexkit } ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : programme inconnu.
       *[program] { $program ->
            [missing] Attention : programme inconnu.
           *[other] Demandé par le programme « { $program } ».
        }
    }
ask_delete_account = supprimer votre compte { -cortexkit }. Une fois commencée, la suppression ne peut plus être annulée
    .alone = Supprimer votre compte { -cortexkit } ? Une fois commencée, la suppression ne peut plus être annulée.
ask_keep_level = garder ce niveau de sécurité après les mises à jour. Rien ne change. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Garder ce niveau de sécurité après les mises à jour ? Rien ne change. { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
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
ask_protection_off = désactiver la protection des réglages de { -cortexkit }. Tout programme pourra les modifier. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : programme inconnu
       *[program] { $program ->
            [missing] Attention : programme inconnu
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Désactiver la protection des réglages de { -cortexkit } ? Tout programme pourra les modifier. { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : programme inconnu.
       *[program] { $program ->
            [missing] Attention : programme inconnu.
           *[other] Demandé par le programme « { $program } ».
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
ask_rescan = appliquer le fichier de réglages du service { -cortexkit } tel qu’il est. { $who ->
        [alfonso] Demandé par Alfonso
        [unknown] Attention : un programme inconnu le demande
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande
           *[other] Demandé par le programme « { $program } »
        }
    }
    .alone = Appliquer le fichier de réglages du service { -cortexkit } tel qu’il est ? { $who ->
        [alfonso] Demandé par Alfonso.
        [unknown] Attention : un programme inconnu le demande.
       *[program] { $program ->
            [missing] Attention : un programme inconnu le demande.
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
