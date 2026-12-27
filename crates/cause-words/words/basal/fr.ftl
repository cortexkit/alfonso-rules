agent_archived = Le Fonso à qui appartient cette automatisation est archivé.
    .help = Faites revenir le Fonso avant de modifier ses automatisations.
agent_moved = Le Fonso a été déplacé vers un autre ordinateur.
    .help = Gérez cette automatisation sur cet autre ordinateur.
agent_moving = Le Fonso est en cours de déplacement vers un autre ordinateur.
    .help = Réessayez quand le déplacement sera terminé.
agent_retired = Cette automatisation a besoin d’un Fonso qui est à la retraite.
approval_declined = Vous avez refusé que cette automatisation s’exécute.
    .help = Si vous la voulez maintenant, demandez au Fonso d’installer une nouvelle version.
approval_expired = La demande d’approbation s’est terminée sans réponse.
    .help = Demandez au Fonso de réinstaller l’automatisation pour recevoir une nouvelle demande.
bus_unreachable = { $duration ->
        [missing] « { -automations } » n’arrive pas à recevoir d’événements.
       *[other] « { -automations } » n’arrive plus à recevoir d’événements depuis { $duration }.
    }
event_reader_retrying = « { -automations } » essaie à nouveau de recevoir des événements. Certaines automatisations démarreront peut-être en retard.
flow_change_unknown = « { -automations } » n’a pas pu confirmer que la modification a été appliquée.
    .help = Regardez l’automatisation avant de réessayer.
flow_needs_reconcile = On ne sait pas si une étape de cette automatisation est terminée.
    .help = Regardez la demande avant de recommencer l’étape.
flow_not_found = Cette automatisation est introuvable.
flow_read_failed = « { -automations } » n’a pas pu lire les informations demandées.
flow_removed = Cette automatisation a été retirée.
key_not_granted = Cette automatisation n’a pas reçu l’autorisation d’utiliser une clé dont elle a besoin.
    .help = Ajoutez la clé et demandez au Fonso d’installer une nouvelle version de l’automatisation.
managed_copy = Vous ne pouvez pas retirer cette automatisation de la liste des automatisations.
module_not_running = { $computer ->
        [here] « { $module } » n’est pas lancé sur cet ordinateur.
       *[other] « { $module } » n’est pas lancé sur { $computer }.
    }
    .help = { $computer ->
        [here] Vérifiez qu’il est bien installé ici.
       *[other] Vérifiez qu’il est bien installé sur { $computer }.
    }
move_check_pending = La vérification de cette automatisation sur le nouvel ordinateur n’a pas pu se terminer.
    .help = « { -automations } » réessaiera.
move_install_failed = Cette automatisation n’a pas pu être installée sur le nouvel ordinateur.
    .help = « { -automations } » réessaiera dans l’heure.
move_not_checked = Cette automatisation n’a pas encore été vérifiée sur le nouvel ordinateur.
move_package_missing = { $computer ->
        [here] Cet ordinateur n’a pas de version approuvée du paquet dont cette automatisation a besoin.
       *[other] { $computer } n’a pas de version approuvée du paquet dont cette automatisation a besoin.
    }
    .help = { $computer ->
        [here] Installez le paquet sur cet ordinateur.
       *[other] Installez le paquet sur { $computer }.
    }
move_reason_unknown = On ne sait pas pourquoi cette automatisation attend encore après le déplacement.
move_settings_invalid = Les réglages de cette automatisation ne fonctionnent pas sur le nouvel ordinateur.
    .help = Demandez au Fonso de la démarrer avec d’autres réglages.
move_version_mismatch = { $computer ->
        [here] La même version du paquet contient d’autres instructions sur cet ordinateur.
       *[other] La même version du paquet contient d’autres instructions sur { $computer }.
    }
    .help = Mettez le paquet à jour.
permission_lost = Cette automatisation a perdu une autorisation dont elle a besoin.
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] Cet ordinateur a refusé une demande d’autorisations pour des automatisations.
            [one] Cet ordinateur a refusé { $count } demande d’autorisations pour des automatisations.
           *[other] Cet ordinateur a refusé { $count } demandes d’autorisations pour des automatisations.
        }
       *[other] { $count ->
            [missing] { $computer } a refusé une demande d’autorisations pour des automatisations.
            [one] { $computer } a refusé { $count } demande d’autorisations pour des automatisations.
           *[other] { $computer } a refusé { $count } demandes d’autorisations pour des automatisations.
        }
    }
persona_off = Le persona d’où vient cette automatisation est désactivé.
persona_unknown = Ce paquet n’a pas d’automatisation pour ce persona.
rate_paused = Cette automatisation est en pause, car elle a atteint sa limite plusieurs fois.
restarting_after_error = « { -automations } » s’est arrêté après une erreur et doit redémarrer.
run_cancelled = L’exécution a été annulée. Certaines étapes sont peut-être déjà terminées.
run_engine_mismatch = Cette exécution ne peut pas continuer, car le programme qui s’en charge a changé.
run_failed = L’exécution a échoué. Certaines étapes sont peut-être déjà terminées.
run_log_damaged = « { -automations } » ne peut pas démarrer, car son registre des exécutions inachevées est endommagé.
start_failed = « { -automations } » n’a pas pu démarrer.
starting = « { -automations } » démarre.
stopping = « { -automations } » est en train de s’arrêter.
waiting_for_card = Cette automatisation a besoin de votre approbation.
    .help = Regardez la demande d’approbation.
waiting_for_key = Une clé dont cette automatisation a besoin n’est pas encore confirmée.
worker_missing = Le programme qui exécute vos automatisations est introuvable.
    .help = Réinstallez-le.
worker_start_failed = Le programme qui exécute vos automatisations n’a pas pu démarrer.
