agent_archived = Le Fonso à qui appartient cette automatisation est archivé.
    .help = Faites revenir le Fonso avant de modifier ses automatisations.
agent_moved = Le Fonso a été déplacé vers un autre ordinateur.
    .help = Gérez cette automatisation sur cet autre ordinateur.
agent_moving = Le Fonso est en cours de déplacement vers un autre ordinateur.
    .help = Aucune nouvelle exécution ne commence pendant le déplacement. Ensuite, certaines automatisations auront peut-être besoin d’une approbation.
agent_rests = { $computer ->
        [here] Cet ordinateur a été retiré de votre compte. Ce Fonso n’y travaille donc pas pour l’instant.
        [unnamed] L’ordinateur a été retiré de votre compte. Ce Fonso n’y travaille donc pas pour l’instant.
       *[other] { $computer } a été retiré de votre compte. Ce Fonso n’y travaille donc pas pour l’instant.
    }
    .help = Ses automatisations reprendront d’elles-mêmes dès que vous l’autoriserez à y travailler de nouveau.
agent_rests_other = { $computer ->
        [here] Ce Fonso ne travaille pas sur cet ordinateur pour l’instant.
        [unnamed] Ce Fonso ne travaille pas sur l’ordinateur pour l’instant.
       *[other] Ce Fonso ne travaille pas sur { $computer } pour l’instant.
    }
agent_retired = Cette automatisation a besoin d’un Fonso qui est à la retraite.
    .help = Demandez à un Fonso de la configurer sans le Fonso à la retraite.
approval_declined = Vous avez refusé que cette automatisation s’exécute.
    .help = Si vous la voulez maintenant, demandez au Fonso d’installer une nouvelle version.
approval_expired = La demande d’approbation s’est terminée sans réponse.
    .help = Demandez au Fonso de réinstaller l’automatisation pour recevoir une nouvelle demande.
bus_unreachable = { $duration ->
        [missing] « { -automations } » n’arrive pas à recevoir d’événements.
       *[other] « { -automations } » n’arrive plus à recevoir d’événements depuis { $duration }.
    }
    .help = Les essais se poursuivent. Certains événements arriveront peut-être en retard ou seront trop anciens pour servir.
computer_replaced = Cette automatisation est en pause, car cet ordinateur a été remplacé.
event_reader_retrying = « { -automations } » essaie à nouveau de recevoir des événements. Certaines automatisations démarreront peut-être en retard.
    .help = Certains événements seront peut-être trop anciens pour servir quand ils arriveront.
flow_change_unknown = « { -automations } » n’a pas pu déterminer si la modification a été appliquée.
    .help = Regardez l’automatisation avant de réessayer.
flow_needs_reconcile = On ne sait pas si une étape de cette automatisation est terminée.
    .help = Regardez ce que l’étape a fait avant de la recommencer.
flow_not_found = Cette automatisation est introuvable.
    .help = Actualisez la liste.
flow_read_failed = « { -automations } » n’a pas pu lire les informations demandées.
    .help = Réessayez dans un instant.
flow_removed = Cette automatisation a été retirée.
key_not_granted = Cette automatisation n’a pas reçu l’autorisation d’utiliser une clé dont elle a besoin.
    .help = Ajoutez la clé et demandez au Fonso d’installer une nouvelle version de l’automatisation.
managed_copy = Vous ne pouvez pas retirer cette automatisation de la liste des automatisations.
    .help = Modifiez-la là où elle a été configurée.
module_not_running = { $computer ->
        [here] « { $module } » ne tourne pas sur cet ordinateur.
        [unnamed] « { $module } » ne tourne pas sur l’ordinateur.
       *[other] « { $module } » ne tourne pas sur { $computer }.
    }
    .help = { $computer ->
        [here] Vérifiez que cette fonction est bien installée ici.
        [unnamed] Vérifiez que cette fonction y est bien installée.
       *[other] Vérifiez que cette fonction est bien installée sur { $computer }.
    }
move_check_pending = La vérification de cette automatisation sur le nouvel ordinateur n’a pas pu se terminer.
    .help = « { -automations } » réessaiera.
move_install_failed = Cette automatisation n’a pas pu être installée sur le nouvel ordinateur.
    .help = « { -automations } » réessaiera dans l’heure.
move_not_checked = Cette automatisation n’a pas encore été vérifiée sur le nouvel ordinateur.
move_package_missing = { $computer ->
        [here] Cet ordinateur n’a pas de version approuvée du paquet dont cette automatisation a besoin.
        [unnamed] L’ordinateur n’a pas de version approuvée du paquet dont cette automatisation a besoin.
       *[other] { $computer } n’a pas de version approuvée du paquet dont cette automatisation a besoin.
    }
    .help = { $computer ->
        [here] Installez le paquet sur cet ordinateur.
        [unnamed] Installez le paquet sur l’ordinateur.
       *[other] Installez le paquet sur { $computer }.
    }
move_reason_unknown = On ne sait pas pourquoi cette automatisation attend encore après le déplacement.
    .help = Réessayez dans un instant.
move_settings_invalid = Les réglages de cette automatisation ne fonctionnent pas sur le nouvel ordinateur.
    .help = Demandez au Fonso de la démarrer avec d’autres réglages.
move_version_mismatch = { $computer ->
        [here] La même version du paquet contient d’autres instructions sur cet ordinateur.
        [unnamed] La même version du paquet contient d’autres instructions sur l’ordinateur.
       *[other] La même version du paquet contient d’autres instructions sur { $computer }.
    }
    .help = Mettez le paquet à jour.
permission_lost = Cette automatisation a perdu une autorisation dont elle a besoin.
    .help = Vérifiez ses autorisations. Si vous les rétablissez et que l’automatisation reste en pause, choisissez « Reprendre ».
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] Cet ordinateur a refusé une demande d’autorisations pour des automatisations.
            [one] Cet ordinateur a refusé { $count } demande d’autorisations pour des automatisations.
            [many] Cet ordinateur a refusé { $count } de demandes d’autorisations pour des automatisations.
           *[other] Cet ordinateur a refusé { $count } demandes d’autorisations pour des automatisations.
        }
        [unnamed] { $count ->
            [missing] Un ordinateur a refusé une demande d’autorisations pour des automatisations.
            [one] Un ordinateur a refusé { $count } demande d’autorisations pour des automatisations.
            [many] Un ordinateur a refusé { $count } de demandes d’autorisations pour des automatisations.
           *[other] Un ordinateur a refusé { $count } demandes d’autorisations pour des automatisations.
        }
       *[other] { $count ->
            [missing] { $computer } a refusé une demande d’autorisations pour des automatisations.
            [one] { $computer } a refusé { $count } demande d’autorisations pour des automatisations.
            [many] { $computer } a refusé { $count } de demandes d’autorisations pour des automatisations.
           *[other] { $computer } a refusé { $count } demandes d’autorisations pour des automatisations.
        }
    }
    .help = Les automatisations qui ont besoin de ces autorisations ne s’exécuteront peut-être pas.
persona_off = Le persona d’où vient cette automatisation est désactivé.
    .help = Réactivez le persona.
persona_unknown = Ce paquet n’a pas d’automatisation pour ce persona.
    .help = Actualisez la liste.
rate_paused = Cette automatisation est en pause, car elle a atteint sa limite plusieurs fois.
    .help = Elle reste en pause jusqu’à ce que vous la réactiviez.
restarting_after_error = La fonction « { -automations } » s’est arrêtée après une erreur et doit redémarrer.
    .help = CortexKit essaiera de la redémarrer. Si cela échoue encore, laissez CortexKit se vérifier lui-même.
restore_automations_paused = { $count ->
        [0] Après une restauration, des automatisations sont en pause, pour que vous puissiez d’abord les vérifier.
        [1] Après une restauration, une automatisation est en pause, pour que vous puissiez d’abord la vérifier.
        [many] Après une restauration, { $count } d’automatisations sont en pause, pour que vous puissiez d’abord les vérifier.
       *[other] Après une restauration, { $count } automatisations sont en pause, pour que vous puissiez d’abord les vérifier.
    }
    .help = { $count ->
        [1] Elle reste en pause jusqu’à ce que vous la réactiviez.
       *[other] Elles restent en pause jusqu’à ce que vous les réactiviez.
    }
restore_reminders_due = { $count ->
        [0] Des rappels étaient prévus avant la restauration, et ils ne vous sont peut-être jamais parvenus.
        [1] Un rappel était prévu avant la restauration, et il ne vous est peut-être jamais parvenu.
        [many] { $count } de rappels étaient prévus avant la restauration, et ils ne vous sont peut-être jamais parvenus.
       *[other] { $count } rappels étaient prévus avant la restauration, et ils ne vous sont peut-être jamais parvenus.
    }
    .help = { $count ->
        [1] Vérifiez si vous l’avez reçu avant de le redemander.
       *[other] Vérifiez lesquels vous avez reçus avant d’en redemander un.
    }
restore_reminders_unfinished = { $count ->
        [0] D’après la sauvegarde, des rappels ont démarré, mais elle ne dit pas s’ils se sont terminés. Ils ne vous sont peut-être jamais parvenus.
        [1] D’après la sauvegarde, un rappel a démarré, mais elle ne dit pas s’il s’est terminé. Il ne vous est peut-être jamais parvenu.
        [many] D’après la sauvegarde, { $count } de rappels ont démarré, mais elle ne dit pas s’ils se sont terminés. Ils ne vous sont peut-être jamais parvenus.
       *[other] D’après la sauvegarde, { $count } rappels ont démarré, mais elle ne dit pas s’ils se sont terminés. Ils ne vous sont peut-être jamais parvenus.
    }
    .help = { $count ->
        [1] Vérifiez si vous l’avez reçu avant de le redemander.
       *[other] Vérifiez lesquels vous avez reçus avant d’en redemander un.
    }
restore_changed = Il y a eu un changement depuis votre dernière consultation. Vérifiez à nouveau.
restore_folder_needed = Sélectionnez à nouveau le dossier du projet sur l’ordinateur restauré.
restore_not_verified = L’ordinateur restauré n’a pas pu vérifier cette automatisation.
restore_package_unconfirmed = L’ordinateur restauré n’a pas pu confirmer qu’il disposait du même paquet.
restore_permission_needed = Cette automatisation nécessite une autorisation sur l’ordinateur restauré.
restore_reminder_missed = Ce rappel figure sur la liste des rappels à vérifier. Il ne sera pas exécuté à nouveau.
restore_time_ended = La date de fin de cette automatisation est passée.
restore_undo_pending = L’annulation n’est pas terminée.
    .help = Annulez de nouveau la même restauration.
restore_home_unconfirmed = « { -automations } » ne peut pas confirmer que les données et les discussions de ce Fonso sont conservées sur cet ordinateur. Cette automatisation reste donc désactivée.
restore_kind_stays_off = Les automatisations de ce type restent désactivées après une restauration sur un autre ordinateur.
    .help = Reprenez-la si elle doit s’exécuter ici.
restore_schedule_unreadable = Impossible de lire l’horaire enregistré de cette automatisation. Elle reste donc désactivée.
    .help = Supprimez-la et configurez-la à nouveau.
restore_waits_for_package = { $computer ->
        [here] Cette automatisation reprendra d’elle-même dès que son paquet sera installé et approuvé sur cet ordinateur.
        [unnamed] Cette automatisation reprendra d’elle-même dès que son paquet sera installé et approuvé sur l’ordinateur.
       *[other] Cette automatisation reprendra d’elle-même dès que son paquet sera installé et approuvé sur { $computer }.
    }
restore_package_approval_required = Cette version du paquet nécessite une nouvelle approbation sur cet ordinateur avant que vous puissiez reprendre l’automatisation.
restore_review_not_ready = La liste des automatisations à vérifier n’est pas encore prête.
    .help = Réessayez dans un instant.
returned_without_data = Ce Fonso était sur un autre ordinateur et il est revenu sans les données plus récentes. Cette automatisation s’y est peut-être déjà exécutée.
    .help = Reprenez-la si elle doit s’exécuter ici.
restore_stage_failed = La copie venant de la sauvegarde n’a pas pu être préparée. Ce qui était là avant n’a pas changé.
    .help = Vérifiez que le disque fonctionne et qu’il reste de l’espace libre, puis réessayez.
restore_swap_failed = « { -automations } » n’a pas pu terminer le déplacement des données restaurées.
    .help = Annulez la restauration. Vous pouvez répéter l’annulation si nécessaire.
run_cancelled = L’exécution a été annulée. Certaines étapes sont peut-être déjà terminées.
run_engine_mismatch = Cette exécution ne peut pas continuer, car le programme qui s’en charge a changé.
run_failed = L’exécution a échoué. Certaines étapes sont peut-être déjà terminées.
run_log_damaged = « { -automations } » ne peut pas démarrer, car son registre des exécutions inachevées est endommagé.
    .help = Laissez CortexKit se vérifier lui-même. Il vous indiquera comment rétablir le fonctionnement.
start_failed = « { -automations } » n’a pas pu démarrer.
    .help = CortexKit essaiera à nouveau de le démarrer. Si cela échoue encore, laissez CortexKit se vérifier lui-même.
starting = « { -automations } » démarre.
stopping = « { -automations } » est en train de s’arrêter.
template_copies_allowed = Les Fonsos peuvent désormais lancer eux-mêmes des copies de cette automatisation.
template_copies_in_all = { $after ->
        [0] Aucune copie ne peut fonctionner. Auparavant, la limite totale était de { $before }.
        [one] Jusqu’à { $after } copie peut fonctionner au total, contre { $before } auparavant.
       *[other] Jusqu’à { $after } copies peuvent fonctionner au total, contre { $before } auparavant.
    }
template_copies_no_total_limit = { $before ->
        [one] Le nombre total de copies n’est plus limité. La limite était auparavant de { $before } copie.
       *[other] Le nombre total de copies n’est plus limité. La limite était auparavant de { $before } copies.
    }
template_copies_per_fonso = { $after ->
        [0] Un Fonso ne peut avoir aucune copie de cette automatisation. Auparavant, la limite par Fonso était de { $before }.
        [one] Un Fonso peut avoir jusqu’à { $after } copie de cette automatisation, contre { $before } auparavant.
       *[other] Un Fonso peut avoir jusqu’à { $after } copies de cette automatisation, contre { $before } auparavant.
    }
template_due_date_not_shown = L’heure prévue pour cette automatisation ne s’affiche plus comme échéance sur les éléments du tableau qui l’attendent.
template_due_date_shown = L’heure prévue pour cette automatisation s’affiche désormais comme échéance sur les éléments du tableau qui l’attendent.
template_no_longer_copied = Cette automatisation ne s’exécute plus sous forme de copies lancées par les Fonsos eux-mêmes.
template_rule_changed = Une règle du modèle a changé et autorise peut-être plus qu’avant.
template_setting_wider = Le réglage « { $setting } » autorise plus qu’avant.
waiting_for_card = Cette automatisation a besoin de votre approbation.
    .help = Regardez la demande d’approbation.
waiting_for_key = Une clé dont cette automatisation a besoin n’est pas encore confirmée.
    .help = Vérifiez si vous devez ajouter la clé.
worker_missing = Le programme qui exécute vos automatisations est introuvable.
    .help = Réinstallez-le.
worker_needs_native_program = « { -automations } » ne peut pas fonctionner, car la version x64 de CortexKit est installée sur un ordinateur à processeur Arm.
    .help = Installez-y la version Arm64 de CortexKit.
worker_start_failed = Le programme qui exécute vos automatisations n’a pas pu démarrer.
    .help = CortexKit essaiera à nouveau de le démarrer. Si cela échoue encore, laissez CortexKit se vérifier lui-même.
automation_skipped_by_undo = Cette automatisation était prévue à un moment où les données restaurées étaient utilisées. Elle a peut-être déjà été exécutée, donc elle ne l’a pas été de nouveau.
reminder_skipped_by_undo = Ce rappel était prévu à un moment où les données restaurées étaient utilisées. Il a peut-être déjà été envoyé, donc il ne l’a pas été de nouveau.
reminder_missed_by_restore = L’heure d’envoi de ce rappel est arrivée avant que les automatisations restaurées puissent démarrer. Comme il a peut-être déjà été envoyé, il n’a pas été renvoyé.
