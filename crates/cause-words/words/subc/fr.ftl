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
