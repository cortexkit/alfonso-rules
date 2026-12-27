account_deleted = { $computer ->
        [here] Cet ordinateur est déconnecté de son compte CortexKit, car ce compte a été supprimé. Ses appareils associés le restent.
        [unnamed] L’ordinateur est déconnecté de son compte CortexKit, car ce compte a été supprimé. Ses appareils associés le restent.
       *[other] { $computer } est déconnecté de son compte CortexKit, car ce compte a été supprimé. Ses appareils associés le restent.
    }
account_key_changed = { $computer ->
        [here] Votre compte présente une clé de signature différente de celle que cet ordinateur connaît, donc l’ordinateur ne se connecte pas au compte.
        [unnamed] Votre compte présente une clé de signature différente de celle que l’ordinateur connaît, donc l’ordinateur ne se connecte pas au compte.
       *[other] Votre compte présente une clé de signature différente de celle que { $computer } connaît, donc l’ordinateur ne se connecte pas au compte.
    }
    .help = { $computer ->
        [here] Cela n’arrive jamais tout seul. Ne vous connectez pas sur cet ordinateur et demandez de l’aide sur cortexkit.io/support.
        [unnamed] Cela n’arrive jamais tout seul. Ne vous connectez pas sur l’ordinateur et demandez de l’aide sur cortexkit.io/support.
       *[other] Cela n’arrive jamais tout seul. Ne vous connectez pas sur { $computer } et demandez de l’aide sur cortexkit.io/support.
    }
account_refused_computer = { $computer ->
        [here] Votre compte CortexKit a refusé la connexion de cet ordinateur. Les connexions directes fonctionnent toujours.
        [unnamed] Votre compte CortexKit a refusé la connexion de l’ordinateur. Les connexions directes fonctionnent toujours.
       *[other] Votre compte CortexKit a refusé la connexion de { $computer }. Les connexions directes fonctionnent toujours.
    }
    .help = Vérifiez que l’ordinateur fait toujours partie de vos appareils.
account_unreachable = { $computer ->
        [here] { $since ->
                [missing] Votre compte CortexKit n’est pas joignable en ce moment. Sur un même réseau, vos appareils se connectent toujours entre eux.
               *[other] Votre compte CortexKit n’est pas joignable depuis ce moment : { $since }. Sur un même réseau, vos appareils se connectent toujours entre eux.
            }
        [unnamed] { $since ->
                [missing] L’ordinateur n’arrive pas à joindre votre compte CortexKit en ce moment. Sur un même réseau, vos appareils se connectent toujours entre eux.
               *[other] L’ordinateur n’arrive pas à joindre votre compte CortexKit depuis ce moment : { $since }. Sur un même réseau, vos appareils se connectent toujours entre eux.
            }
       *[other] { $since ->
                [missing] { $computer } n’arrive pas à joindre votre compte CortexKit en ce moment. Sur un même réseau, vos appareils se connectent toujours entre eux.
               *[other] { $computer } n’arrive pas à joindre votre compte CortexKit depuis ce moment : { $since }. Sur un même réseau, vos appareils se connectent toujours entre eux.
            }
    }
    .help = Vérifiez si un pare-feu ou un proxy bloque rdv.cortexkit.io.
address_unusable = { $why ->
        [in_use] Un autre programme utilise { $address }, donc les appareils se connectent via votre compte et non directement.
        [not_here] { $computer ->
                [here] Cet ordinateur n’a pas l’adresse { $address }, donc les appareils se connectent via votre compte et non directement.
                [unnamed] L’ordinateur n’a pas l’adresse { $address }, donc les appareils se connectent via votre compte et non directement.
               *[other] { $computer } n’a pas l’adresse { $address }, donc les appareils se connectent via votre compte et non directement.
            }
        [not_allowed] { $computer ->
                [here] Cet ordinateur n’autorise pas { $address }, donc les appareils se connectent via votre compte et non directement.
                [unnamed] L’ordinateur n’autorise pas { $address }, donc les appareils se connectent via votre compte et non directement.
               *[other] { $computer } n’autorise pas { $address }, donc les appareils se connectent via votre compte et non directement.
            }
       *[other] { $address } ne peut pas être utilisé, donc les appareils se connectent via votre compte et non directement.
    }
    .help = Libérez le port ou changez l’adresse, puis redémarrez « { -connected-devices } ».
app_proof_missing = Le téléphone n’a pas pu prouver qu’il utilise une version publiée d’Alfonso.
    .help = Installez Alfonso depuis la boutique d’applications du téléphone, puis recommencez.
backup_list_old = La liste de ce qu’il faut sauvegarder pour « { -connected-devices } » manque ou n’est plus à jour. Vos appareils associés manquent peut-être dans les sauvegardes faites depuis.
    .help = Redémarrez « { -connected-devices } ».
bus_unreachable = « { -connected-devices } » n’arrive plus à joindre « { -message-bus } » depuis { $for }. Pendant ce temps, les autres parties de CortexKit n’apprennent pas quels appareils vous avez retirés.
    .help = Vérifiez que « { -message-bus } » est en marche.
changes_full = { $computer ->
        [here] Un appareil associé ne peut rien modifier sur cet ordinateur, car trop de ses modifications précédentes ne sont pas encore confirmées.
        [unnamed] Un appareil associé ne peut rien modifier sur l’ordinateur, car trop de ses modifications précédentes ne sont pas encore confirmées.
       *[other] Un appareil associé ne peut rien modifier sur { $computer }, car trop de ses modifications précédentes ne sont pas encore confirmées.
    }
    .help = Ouvrez Alfonso sur cet appareil et laissez-le ouvert une minute.
check_failed = « { -connected-devices } » n’a pas pu se vérifier.
    .help = Si cela continue, redémarrez « { -connected-devices } ».
check_unfinished = Les données de « { -connected-devices } » n’ont pas pu être vérifiées cette fois-ci. Cela ne veut pas dire qu’elles ont un problème.
    .help = Laissez CortexKit se vérifier lui-même encore une fois.
code_expired = Ce code n’est plus valable.
    .help = Affichez-en un nouveau sur l’ordinateur.
code_not_from_account = L’ordinateur qui affiche ce code n’est pas dans votre compte.
    .help = Vérifiez que les deux sont connectés au même compte.
code_too_new = Ce code vient d’une version plus récente de CortexKit.
    .help = Mettez Alfonso à jour.
code_unknown = Ce n’est pas un code d’association.
    .help = Scannez celui que l’ordinateur affiche.
codes_differ = Les codes des deux appareils ne correspondent pas, donc rien n’a été associé. Quelqu’un s’est peut-être glissé entre les deux.
    .help = Réessayez sur un réseau de confiance.
computer_away = { $target ->
        [unnamed] { $since ->
                [missing] L’ordinateur n’est pas joignable. Il est peut-être éteint, en veille ou hors ligne.
               *[other] L’ordinateur n’est pas joignable depuis ce moment : { $since }. Il est peut-être éteint, en veille ou hors ligne.
            }
       *[other] { $since ->
                [missing] { $target } n’est pas joignable. Il est peut-être éteint, en veille ou hors ligne.
               *[other] { $target } n’est pas joignable depuis ce moment : { $since }. Il est peut-être éteint, en veille ou hors ligne.
            }
    }
computer_hung_up = { $target ->
        [unnamed] La connexion à l’ordinateur a été fermée sans qu’aucune raison soit donnée.
       *[other] La connexion à { $target } a été fermée sans qu’aucune raison soit donnée.
    }
computer_lists_failed = Un ordinateur associé n’a pas pu indiquer ce qu’il propose, donc il manque peut-être quelque chose venant de lui.
    .help = Mettez CortexKit à jour sur les deux ordinateurs.
computer_needs_permission = { $computer ->
        [here] { $target ->
                [unnamed] Un autre ordinateur n’autorise pas cet ordinateur à ajouter des appareils.
               *[other] { $target } n’autorise pas cet ordinateur à ajouter des appareils.
            }
        [unnamed] { $target ->
                [unnamed] Un autre ordinateur n’autorise pas l’ordinateur à ajouter des appareils.
               *[other] { $target } n’autorise pas l’ordinateur à ajouter des appareils.
            }
       *[other] { $target ->
                [unnamed] Un autre ordinateur n’autorise pas { $computer } à ajouter des appareils.
               *[other] { $target } n’autorise pas { $computer } à ajouter des appareils.
            }
    }
    .help = { $target ->
        [unnamed] Autorisez-le là-bas.
       *[other] Autorisez-le sur { $target }.
    }
computer_needs_update = { $target ->
        [unnamed] La version de CortexKit sur l’ordinateur est trop ancienne pour cela.
       *[other] La version de CortexKit sur { $target } est trop ancienne pour cela.
    }
    .help = Mettez-la à jour là-bas.
computer_removed = { $computer ->
        [here] Cet ordinateur a été retiré de votre compte.
        [unnamed] L’ordinateur a été retiré de votre compte.
       *[other] { $computer } a été retiré de votre compte.
    }
    .help = { $computer ->
        [here] Pour l’ajouter à nouveau, connectez-vous ici, puis associez-le.
        [unnamed] Pour l’ajouter à nouveau, connectez-vous là-bas, puis associez-le.
       *[other] Pour l’ajouter à nouveau, connectez-vous là-bas, puis associez-le.
    }
computer_replaced = { $computer ->
        [here] Un autre de vos ordinateurs a remplacé celui-ci le { DAY($at) }. Les Fonsos de l’ordinateur remplacé fonctionnent maintenant sur l’autre.
        [unnamed] Un autre de vos ordinateurs a remplacé l’ordinateur le { DAY($at) }. Les Fonsos de l’ordinateur remplacé fonctionnent maintenant sur l’autre.
       *[other] Un autre de vos ordinateurs a remplacé { $computer } le { DAY($at) }. Les Fonsos de l’ordinateur remplacé fonctionnent maintenant sur l’autre.
    }
    .help = { $computer ->
        [here] Vous pouvez aussi garder cet ordinateur comme nouvel ordinateur. Les Fonsos de l’ordinateur remplacé restent sur l’autre.
        [unnamed] Vous pouvez aussi garder l’ordinateur comme nouvel ordinateur. Les Fonsos de l’ordinateur remplacé restent sur l’autre.
       *[other] Vous pouvez aussi garder { $computer } comme nouvel ordinateur. Les Fonsos de l’ordinateur remplacé restent sur l’autre.
    }
computer_restarting = { $target ->
        [unnamed] CortexKit redémarre sur l’ordinateur.
       *[other] CortexKit redémarre sur { $target }.
    }
    .help = Réessayez dans une minute.
connection_lost = { $target ->
        [unnamed] La connexion à l’ordinateur a été perdue avant l’arrivée de la réponse.
       *[other] La connexion à { $target } a été perdue avant l’arrivée de la réponse.
    }
device_changed = Quelque chose a changé sur l’appareil pendant l’association, donc il n’a pas été associé.
    .help = Recommencez.
device_gone = L’appareil n’est plus dans votre compte, donc il n’a pas été associé.
    .help = Vérifiez qu’il est connecté à votre compte.
device_key_unusable = Cet appareil n’a pas pu utiliser sa propre clé.
    .help = Relancez l’application. Si cela continue, associez l’appareil à nouveau.
device_link_failed = La connexion à un appareil associé s’est terminée par une erreur.
    .help = Si cela continue, mettez CortexKit à jour sur les deux appareils.
device_list_missing = La liste de vos appareils n’est pas encore arrivée.
    .help = Vérifiez la connexion à internet et attendez un instant.
device_needs_update = Cette version d’Alfonso est trop ancienne pour cela.
    .help = Mettez Alfonso à jour.
device_not_pairable = L’appareil que vous avez choisi ne peut pas être associé en ce moment.
    .help = Regardez à nouveau la liste, puis choisissez-le encore une fois.
device_settings_unread = Les réglages enregistrés de vos appareils associés n’ont pas pu être lus.
    .help = Redémarrez « { -connected-devices } ». Si cela continue, laissez CortexKit se vérifier lui-même.
devices_cannot_connect = Aucun de vos appareils associés n’est connecté, et au moins l’un d’eux ne peut pas se connecter.
    .help = Regardez les appareils pour voir la raison.
devices_held = Une ancienne liste d’appareils a été remise en place, et on ne sait pas lesquels vous aviez dissociés depuis. Aucun appareil n’est donc autorisé à se connecter.
    .help = Associez à nouveau les appareils que vous voulez utiliser.
history_broken = { $computer ->
        [here] Le journal de ce que les appareils ont fait sur cet ordinateur est endommagé. Quelque chose y a été modifié ou y manque.
        [unnamed] Le journal de ce que les appareils ont fait sur l’ordinateur est endommagé. Quelque chose y a été modifié ou y manque.
       *[other] Le journal de ce que les appareils ont fait sur { $computer } est endommagé. Quelque chose y a été modifié ou y manque.
    }
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
history_not_kept = { $computer ->
        [here] Ce que font les appareils sur cet ordinateur n’est pas enregistré en ce moment.
        [unnamed] Ce que font les appareils sur l’ordinateur n’est pas enregistré en ce moment.
       *[other] Ce que font les appareils sur { $computer } n’est pas enregistré en ce moment.
    }
    .help = Laissez CortexKit se vérifier lui-même.
identity_in_two_places = { $computer ->
        [here] Un autre ordinateur utilise la même identité CortexKit que celui-ci. Cela arrive par exemple après la copie d’un dossier utilisateur. Tant que c’est le cas, vos appareils se connectent tantôt à l’un, tantôt à l’autre.
        [unnamed] Un autre ordinateur utilise la même identité CortexKit que l’ordinateur. Cela arrive par exemple après la copie d’un dossier utilisateur. Tant que c’est le cas, vos appareils se connectent tantôt à l’un, tantôt à l’autre.
       *[other] Un autre ordinateur utilise la même identité CortexKit que { $computer }. Cela arrive par exemple après la copie d’un dossier utilisateur. Tant que c’est le cas, vos appareils se connectent tantôt à l’un, tantôt à l’autre.
    }
    .help = Retirez CortexKit de l’ordinateur où vous ne voulez pas le garder. Ses réglages et ses données y restent.
identity_missing = { $computer ->
        [here] L’identité de cet ordinateur n’est plus dans le coffre, donc aucun appareil ne peut se connecter à l’ordinateur.
        [unnamed] L’identité de l’ordinateur n’est plus dans le coffre, donc aucun appareil ne peut se connecter à l’ordinateur.
       *[other] L’identité de { $computer } n’est plus dans le coffre, donc aucun appareil ne peut se connecter à l’ordinateur.
    }
    .help = Remettez en place les données précédentes du coffre.
identity_of_another_computer = { $computer ->
        [here] Le coffre de cet ordinateur contient l’identité d’un autre ordinateur, donc aucun appareil ne peut se connecter.
        [unnamed] Le coffre de l’ordinateur contient l’identité d’un autre ordinateur, donc aucun appareil ne peut se connecter.
       *[other] Le coffre de { $computer } contient l’identité d’un autre ordinateur, donc aucun appareil ne peut se connecter.
    }
    .help = { $computer ->
        [here] Remettez en place les données du coffre qui appartiennent à cet ordinateur.
        [unnamed] Remettez en place les données du coffre qui appartiennent à l’ordinateur.
       *[other] Remettez en place les données du coffre qui appartiennent à { $computer }.
    }
identity_waiting = « { -connected-devices } » attend « { -credential-vault } ». Tant que le coffre ne répond pas, aucun appareil ne peut se connecter.
internal_fault = Une erreur s’est produite dans « { -connected-devices } ».
    .help = Si cela se reproduit, envoyez un rapport de diagnostic.
no_answer_in_time = { $target ->
        [unnamed] L’ordinateur n’a pas répondu à temps.
       *[other] { $target } n’a pas répondu à temps.
    }
no_network = Cet appareil n’est connecté à aucun réseau.
no_network_address = { $computer ->
        [here] Les adresses réseau de cet ordinateur n’ont pas pu être lues, donc les appareils ne le trouveront peut-être pas directement.
        [unnamed] Les adresses réseau de l’ordinateur n’ont pas pu être lues, donc les appareils ne le trouveront peut-être pas directement.
       *[other] Les adresses réseau de { $computer } n’ont pas pu être lues, donc les appareils ne le trouveront peut-être pas directement.
    }
    .help = Vérifiez la connexion réseau de l’ordinateur.
no_way_to_computer = Aucune connexion à l’ordinateur n’a pu être établie.
    .help = Vérifiez la connexion à internet des deux appareils.
nobody_can_connect = { $computer ->
        [here] Aucun téléphone ne peut joindre cet ordinateur en ce moment.
        [unnamed] Aucun téléphone ne peut joindre l’ordinateur en ce moment.
       *[other] Aucun téléphone ne peut joindre { $computer } en ce moment.
    }
    .help = Vérifiez la connexion à internet de l’ordinateur.
not_allowed_there = { $device ->
        [missing] { $target ->
                [unnamed] L’ordinateur n’autorise pas cet appareil à faire cela.
               *[other] { $target } n’autorise pas cet appareil à faire cela.
            }
        [unnamed] { $target ->
                [unnamed] L’ordinateur n’est pas autorisé à faire cela sur l’autre.
               *[other] L’ordinateur n’est pas autorisé à faire cela sur { $target }.
            }
       *[other] { $target ->
                [unnamed] { $device } n’est pas autorisé à faire cela sur l’autre ordinateur.
               *[other] { $device } n’est pas autorisé à faire cela sur { $target }.
            }
    }
    .help = { $device ->
        [missing] { $target ->
                [unnamed] Donnez cette autorisation à cet appareil sur l’ordinateur.
               *[other] Donnez cette autorisation à cet appareil sur { $target }.
            }
        [unnamed] { $target ->
                [unnamed] Donnez-lui cette autorisation sur l’autre ordinateur.
               *[other] Donnez-lui cette autorisation sur { $target }.
            }
       *[other] { $target ->
                [unnamed] Donnez cette autorisation à { $device } sur l’autre ordinateur.
               *[other] Donnez cette autorisation à { $device } sur { $target }.
            }
    }
not_from_this_program = Ce programme n’est pas autorisé à demander cela.
not_in_account = { $computer ->
        [here] Cet ordinateur n’est pas encore dans votre compte CortexKit.
        [unnamed] L’ordinateur n’est pas encore dans votre compte CortexKit.
       *[other] { $computer } n’est pas encore dans votre compte CortexKit.
    }
    .help = { $computer ->
        [here] Connectez-vous d’abord ici.
        [unnamed] Connectez-vous d’abord là-bas.
       *[other] Connectez-vous d’abord là-bas.
    }
not_paired = { $target ->
        [unnamed] Cet appareil n’est pas associé à l’ordinateur.
       *[other] Cet appareil n’est pas associé à { $target }.
    }
    .help = Associez-les.
not_sent = { $target ->
        [unnamed] La connexion à l’ordinateur a été perdue avant l’envoi.
       *[other] La connexion à { $target } a été perdue avant l’envoi.
    }
older_data_here = { $computer ->
        [here] Un appareil associé connaît des clés de cet ordinateur plus récentes que celles que l’ordinateur connaît lui-même. Une ancienne sauvegarde a peut-être été restaurée. Pour l’instant, les notifications et les messages de cet appareil n’arrivent peut-être pas jusqu’à l’ordinateur.
        [unnamed] Un appareil associé connaît des clés de l’ordinateur plus récentes que celles que l’ordinateur connaît lui-même. Une ancienne sauvegarde a peut-être été restaurée. Pour l’instant, les notifications et les messages de cet appareil n’arrivent peut-être pas jusqu’à l’ordinateur.
       *[other] Un appareil associé connaît des clés de { $computer } plus récentes que celles que l’ordinateur connaît lui-même. Une ancienne sauvegarde a peut-être été restaurée. Pour l’instant, les notifications et les messages de cet appareil n’arrivent peut-être pas jusqu’à l’ordinateur.
    }
    .help = { $device ->
        [missing] Dissociez-les, puis associez-les à nouveau.
        [unnamed] Dissociez-les, puis associez-les à nouveau.
       *[other] Dissociez { $device }, puis associez à nouveau cet appareil.
    }
outcome_forgotten = { $target ->
        [unnamed] L’ordinateur ne sait plus comment cela s’est terminé.
       *[other] { $target } ne sait plus comment cela s’est terminé.
    }
    .help = Regardez là-bas où cela en est.
paired_otherwise = L’appareil est déjà associé d’une autre façon.
    .help = Dissociez-le d’abord.
pairing_busy = { $for ->
        [missing] Une autre association est encore en cours.
       *[other] Une autre association est encore en cours. Réessayez dans { $for }.
    }
pairing_changed_meanwhile = { $target ->
        [unnamed] L’association avec l’ordinateur a changé entre-temps, donc rien n’a été fait.
       *[other] L’association avec { $target } a changé entre-temps, donc rien n’a été fait.
    }
    .help = Regardez à nouveau l’appareil, puis recommencez.
pairing_declined = { $where ->
        [here] Vous avez refusé l’association.
        [there] L’association a été refusée sur l’autre appareil.
       *[other] L’association a été refusée.
    }
pairing_expired = Personne n’a répondu à temps, donc rien n’a été associé.
    .help = Recommencez sur les deux appareils.
pairing_failed = L’association a échoué.
    .help = Recommencez sur les deux appareils.
pairing_failed_there = { $target ->
        [unnamed] L’association avec l’ordinateur n’a pas pu aboutir.
       *[other] L’association avec { $target } n’a pas pu aboutir.
    }
    .help = Regardez là-bas pour connaître la raison.
pairing_interrupted = L’association a été interrompue.
    .help = Si l’autre appareil affiche celui-ci comme associé, dissociez-le là-bas. Puis recommencez.
pairing_not_confirmed = Vous n’avez pas confirmé les mots, donc rien n’a été associé ici.
    .help = Si l’ordinateur affiche cet appareil comme associé, dissociez-le là-bas.
pairing_over = Cette tentative d’association est terminée.
    .help = Commencez-en une nouvelle.
pairing_refused = L’ordinateur a mis fin à cette tentative d’association.
    .help = Regardez sur l’ordinateur pour connaître la raison, puis recommencez avec un nouveau code.
pairing_unanswered = L’autre appareil n’a pas terminé l’association.
    .help = Recommencez avec un nouveau code.
part_not_answering = { $target ->
        [unnamed] « { $part } » ne répond pas sur l’ordinateur.
       *[other] « { $part } » ne répond pas sur { $target }.
    }
part_not_offered = { $target ->
        [unnamed] L’ordinateur ne propose pas « { $part } ».
       *[other] { $target } ne propose pas « { $part } ».
    }
part_restoring = { $target ->
        [unnamed] « { $part } » est en cours de restauration depuis une sauvegarde sur l’ordinateur. Cela peut prendre des heures.
       *[other] « { $part } » est en cours de restauration depuis une sauvegarde sur { $target }. Cela peut prendre des heures.
    }
part_starting = { $target ->
        [unnamed] « { $part } » démarre sur l’ordinateur.
       *[other] « { $part } » démarre sur { $target }.
    }
permissions_paused = { $computer ->
        [here] Les autorisations que vous avez données pour tous vos ordinateurs ne comptent pas pour l’instant sur cet ordinateur. L’ordinateur a été absent de votre compte pendant un temps et doit d’abord demander à un autre de vos ordinateurs si vous en avez révoqué depuis.
        [unnamed] Les autorisations que vous avez données pour tous vos ordinateurs ne comptent pas pour l’instant sur l’ordinateur. L’ordinateur a été absent de votre compte pendant un temps et doit d’abord demander à un autre de vos ordinateurs si vous en avez révoqué depuis.
       *[other] Les autorisations que vous avez données pour tous vos ordinateurs ne comptent pas pour l’instant sur { $computer }. L’ordinateur a été absent de votre compte pendant un temps et doit d’abord demander à un autre de vos ordinateurs si vous en avez révoqué depuis.
    }
    .help = Allumez un autre de vos ordinateurs.
permissions_unread = { $computer ->
        [here] Une autorisation que vous avez révoquée sur un autre ordinateur s’applique peut-être encore sur cet ordinateur, car les changements de vos autres ordinateurs n’y sont plus lisibles depuis ce moment : { $since }.
        [unnamed] Une autorisation que vous avez révoquée ailleurs s’applique peut-être encore sur l’ordinateur, car les changements de vos autres ordinateurs n’y sont plus lisibles depuis ce moment : { $since }.
       *[other] Une autorisation que vous avez révoquée sur un autre ordinateur s’applique peut-être encore sur { $computer }, car les changements de vos autres ordinateurs n’y sont plus lisibles depuis ce moment : { $since }.
    }
    .help = Vérifiez que votre ordinateur principal est allumé. S’il l’est, envoyez un rapport de diagnostic.
phone_not_verified = { $computer ->
        [here] Le téléphone n’est plus associé et vérifié sur cet ordinateur.
        [unnamed] Le téléphone n’est plus associé et vérifié sur l’ordinateur.
       *[other] Le téléphone n’est plus associé et vérifié sur { $computer }.
    }
    .help = Associez-le à nouveau.
port_moved = Le port { $taken } était occupé, donc « { -connected-devices } » utilise le port { $used }.
    .help = Il n’y a rien à faire, sauf si vous avez créé une règle de pare-feu pour l’ancien port. Dans ce cas, modifiez-la.
remote_tools_off = { $computer ->
        [here] Les outils des autres ordinateurs sont désactivés pour cet ordinateur.
        [unnamed] Les outils des autres ordinateurs sont désactivés pour l’ordinateur.
       *[other] Les outils des autres ordinateurs sont désactivés pour { $computer }.
    }
    .help = Vous pouvez les activer dans les réglages de « { -connected-devices } ».
removal_too_new = { $computer ->
        [here] Cet ordinateur ne peut pas lire quelle autorisation vous avez révoquée, car cela a été fait sur un ordinateur avec une version plus récente de CortexKit.
        [unnamed] L’ordinateur ne peut pas lire quelle autorisation vous avez révoquée, car cela a été fait sur un ordinateur avec une version plus récente de CortexKit.
       *[other] { $computer } ne peut pas lire quelle autorisation vous avez révoquée, car cela a été fait sur un ordinateur avec une version plus récente de CortexKit.
    }
    .help = { $computer ->
        [here] Mettez CortexKit à jour sur cet ordinateur. D’ici là, l’autorisation s’y applique peut-être encore.
        [unnamed] Mettez CortexKit à jour sur l’ordinateur qui a l’ancienne version. D’ici là, l’autorisation s’y applique peut-être encore.
       *[other] Mettez CortexKit à jour sur { $computer }. D’ici là, l’autorisation s’y applique peut-être encore.
    }
removed_by_computer = { $target ->
        [unnamed] L’ordinateur n’accepte plus cet appareil.
       *[other] { $target } n’accepte plus cet appareil.
    }
    .help = Associez-les à nouveau.
router_port_lost = Depuis l’extérieur, le routeur ne laisse plus entrer vos appareils directement, donc ils se connectent via votre compte.
    .help = Vérifiez le réglage UPnP de votre routeur.
same_computer_id = { $target ->
        [unnamed] L’ordinateur a le même identifiant qu’un autre de vos ordinateurs. L’un des deux est probablement une copie de l’autre.
       *[other] { $target } a le même identifiant qu’un autre de vos ordinateurs. L’un des deux est probablement une copie de l’autre.
    }
    .help = Configurez CortexKit à partir de zéro sur la copie.
saved_request_unreadable = { $computer ->
        [here] La demande enregistrée de cet ordinateur pour rejoindre votre compte ne peut pas être lue.
        [unnamed] La demande enregistrée de l’ordinateur pour rejoindre votre compte ne peut pas être lue.
       *[other] La demande enregistrée de { $computer } pour rejoindre votre compte ne peut pas être lue.
    }
    .help = { $computer ->
        [here] Retirez la demande, puis reconnectez-vous.
        [unnamed] Retirez la demande là-bas, puis reconnectez-vous.
       *[other] Retirez la demande là-bas, puis reconnectez-vous.
    }
settings_not_approved = « { -connected-devices } » utilise les réglages par défaut tant que vous n’avez pas approuvé les vôtres.
    .help = Regardez vos réglages et approuvez-les.
settings_refused = Les réglages de « { -connected-devices } » contiennent une erreur, donc ils ne sont pas utilisés.
    .help = Corrigez-les.
sharing_switch_gone = Cette option n’existe plus pour cet appareil.
    .help = Regardez à nouveau l’appareil.
sign_in_ending = { $computer ->
        [here] La session sur votre compte CortexKit n’a pas pu être renouvelée. Elle se termine le { DAY($at) }.
        [unnamed] La session de l’ordinateur sur votre compte CortexKit n’a pas pu être renouvelée. Elle se termine le { DAY($at) }.
       *[other] La session de { $computer } sur votre compte CortexKit n’a pas pu être renouvelée. Elle se termine le { DAY($at) }.
    }
    .help = { $computer ->
        [here] Un nouvel essai se fera automatiquement. Si la session est terminée, reconnectez-vous.
        [unnamed] Un nouvel essai se fera automatiquement. Si la session est terminée, reconnectez-vous là-bas.
       *[other] Un nouvel essai se fera automatiquement. Si la session est terminée, reconnectez-vous là-bas.
    }
sign_in_needed = { $computer ->
        [here] Cet ordinateur doit se reconnecter à votre compte CortexKit.
        [unnamed] L’ordinateur doit se reconnecter à votre compte CortexKit.
       *[other] { $computer } doit se reconnecter à votre compte CortexKit.
    }
    .help = { $computer ->
        [here] Reconnectez-vous.
        [unnamed] Reconnectez-vous là-bas.
       *[other] Reconnectez-vous là-bas.
    }
some_devices_cannot_connect = { $count ->
        [0] Certains appareils associés ne peuvent pas se connecter.
        [1] Un appareil associé ne peut pas se connecter.
       *[other] Appareils associés qui ne peuvent pas se connecter : { $count }.
    } { $total ->
        [0] Le nombre total d’appareils associés n’est pas connu.
       *[other] Nombre total d’appareils associés : { $total }.
    }
    .help = Regardez les appareils pour voir la raison de chacun.
still_starting = { $target ->
        [unnamed] CortexKit est encore en train de démarrer sur l’ordinateur.
       *[other] CortexKit est encore en train de démarrer sur { $target }.
    }
store_damaged = { $computer ->
        [here] Les données sur vos appareils associés sur cet ordinateur sont endommagées ou illisibles. Les autorisations de chaque appareil ne sont plus lisibles, elles non plus.
        [unnamed] Les données sur vos appareils associés sur l’ordinateur sont endommagées ou illisibles. Les autorisations de chaque appareil ne sont plus lisibles, elles non plus.
       *[other] Les données sur vos appareils associés sur { $computer } sont endommagées ou illisibles. Les autorisations de chaque appareil ne sont plus lisibles, elles non plus.
    }
    .help = Une sauvegarde ne peut pas les ramener. Commencez avec une base de données vide, puis associez à nouveau vos appareils. La page explique comment faire, étape par étape.
store_log_large = La base de données de « { -connected-devices } » prend beaucoup plus de place que nécessaire.
    .help = Redémarrez « { -connected-devices } ».
target_left_account = { $target ->
        [unnamed] L’ordinateur n’est plus dans votre compte.
       *[other] { $target } n’est plus dans votre compte.
    }
too_large = { $most ->
        [missing] C’est trop volumineux pour la connexion.
       *[other] C’est trop volumineux pour la connexion. Le maximum est de { $most }.
    }
too_many_unconfirmed = { $device ->
        [missing] { $target ->
                [unnamed] L’ordinateur n’accepte plus de modifications de cet appareil, car trop de modifications précédentes ne sont pas encore confirmées.
               *[other] { $target } n’accepte plus de modifications de cet appareil, car trop de modifications précédentes ne sont pas encore confirmées.
            }
        [unnamed] { $target ->
                [unnamed] L’ordinateur ne peut plus envoyer de modifications à l’autre, car trop de modifications précédentes ne sont pas encore confirmées.
               *[other] { $target } n’accepte plus de modifications de l’ordinateur, car trop de modifications précédentes ne sont pas encore confirmées.
            }
       *[other] { $target ->
                [unnamed] L’autre ordinateur n’accepte plus de modifications de { $device }, car trop de modifications précédentes ne sont pas encore confirmées.
               *[other] { $target } n’accepte plus de modifications de { $device }, car trop de modifications précédentes ne sont pas encore confirmées.
            }
    }
    .help = { $device ->
        [missing] Laissez l’application ouverte une minute pour qu’elles soient confirmées.
        [unnamed] Laissez l’ordinateur allumé une minute pour qu’elles soient confirmées.
       *[other] Laissez { $device } allumé une minute pour qu’elles soient confirmées.
    }
too_much_at_once = { $target ->
        [unnamed] Trop de choses sont en cours en même temps avec l’ordinateur.
       *[other] Trop de choses sont en cours en même temps avec { $target }.
    }
    .help = Attendez un instant.
unpaired_again = { $count ->
        [0] Une ancienne liste d’appareils a été remise en place. Des appareils que vous aviez dissociés ont donc été dissociés à nouveau.
        [1] Une ancienne liste d’appareils a été remise en place. Un appareil que vous aviez dissocié a donc été dissocié à nouveau.
        [many] Une ancienne liste d’appareils a été remise en place. { $count } d’appareils que vous aviez dissociés ont donc été dissociés à nouveau.
       *[other] Une ancienne liste d’appareils a été remise en place. { $count } appareils que vous aviez dissociés ont donc été dissociés à nouveau.
    }
    .help = { $count ->
        [1] Si vous voulez l’utiliser, associez-le à nouveau.
       *[other] Si vous voulez utiliser l’un d’eux, associez-le à nouveau.
    }
unpaired_device_fault = Un appareil qui n’est pas encore associé ne peut pas se connecter.
    .help = Regardez l’appareil pour voir la raison.
unpaired_record_damaged = Le registre des appareils que vous avez dissociés est endommagé ou illisible. Tant qu’il n’est pas réparé, aucun appareil associé ne peut être récupéré depuis une sauvegarde. Tout le reste fonctionne.
    .help = Envoyez un rapport de diagnostic pour qu’il puisse être réparé.
vault_too_old = « { -connected-devices } » ne peut pas démarrer, car la version de « { -credential-vault } » est trop ancienne.
    .help = Mettez « { -credential-vault } » à jour.
words_wrong = Les mots saisis ne correspondent pas à ceux du téléphone.
    .help = Recommencez avec un nouveau code.
wrong_kind_of_device = L’appareil n’est pas du type que vous avez choisi.
    .help = Choisissez le bon type et recommencez.

### Phrases: the texts of the card that a computer files after its return into the account

ask_until_then = D’ici là, les Fonsos sur { $target } vous demandent votre accord à chaque fois
back_in_account = { $target }, de retour dans votre compte depuis le { DAY($since) }
could_not_reach = Connexion impossible avec
go_on_asking = Les Fonsos sur { $target } continuent à vous demander votre accord à chaque fois, jusqu’à ce qu’un autre de vos ordinateurs soit allumé.
removed_allowed_again = Les autorisations que vous avez révoquées entre-temps sur un autre ordinateur seraient à nouveau valables sur { $target }, jusqu’à ce que cet autre ordinateur soit allumé
stop_asking = Les Fonsos sur { $target } ne vous demandent plus votre accord pour ce que vous avez autorisé pour tous vos ordinateurs
this_computer = Cet ordinateur
unreached_computers = { $computers }
use_permissions_again = Utiliser à nouveau les autorisations pour tous vos ordinateurs ?
use_permissions_here = Autoriser les Fonsos sur { $target } à utiliser ce que vous avez autorisé pour tous vos ordinateurs ?
use_them_now = Les utiliser maintenant
wait_for_others = Attendre les autres
what_can_happen = Ce qui peut arriver
