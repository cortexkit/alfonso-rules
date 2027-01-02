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
add_computer_already_connected = { $computer ->
        [here] Cet ordinateur est déjà dans votre compte et fonctionne avec vos autres ordinateurs.
        [unnamed] L’ordinateur est déjà dans votre compte et fonctionne avec vos autres ordinateurs.
       *[other] { $computer } est déjà dans votre compte et fonctionne avec vos autres ordinateurs.
    }
add_computer_in_other_account = { $computer ->
        [here] Cet ordinateur est déjà dans un compte.
        [unnamed] L’ordinateur est déjà dans un compte.
       *[other] { $computer } est déjà dans un compte.
    }
    .help = Pour l’utiliser dans un autre compte, retirez-le d’abord du compte auquel il appartient.
add_computer_not_confirmed = { $computer ->
        [here] Personne n’a confirmé sur cet ordinateur, donc il n’affiche aucun code.
        [unnamed] Personne n’a confirmé sur l’ordinateur, donc il n’affiche aucun code.
       *[other] Personne n’a confirmé sur { $computer }, donc l’ordinateur n’affiche aucun code.
    }
add_computer_over = Ce code n’est plus valable.
    .help = Affichez-en un nouveau.
add_computer_too_many_codes = { $computer ->
        [here] Trop de codes ont été utilisés sans que cet ordinateur soit ajouté.
        [unnamed] Trop de codes ont été utilisés sans que l’ordinateur soit ajouté.
       *[other] Trop de codes ont été utilisés sans que l’ordinateur { $computer } soit ajouté.
    }
    .help = Attendez un moment, puis affichez-en un nouveau.
add_computer_waiting = { $computer ->
        [here] L’ajout de cet ordinateur est déjà autorisé, mais il n’est pas encore terminé.
        [unnamed] L’ajout de l’ordinateur est déjà autorisé, mais il n’est pas encore terminé.
       *[other] L’ajout de l’ordinateur { $computer } est déjà autorisé, mais il n’est pas encore terminé.
    }
    .help = Terminez d’abord l’ajout. Pour l’annuler, exécutez la commande.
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
companion_not_accepted = { $computer ->
        [here] L’ajout de cet ordinateur n’est pas encore terminé.
        [unnamed] L’ajout de l’ordinateur n’est pas encore terminé.
       *[other] L’ajout de l’ordinateur { $computer } n’est pas encore terminé.
    }
    .help = Appuyez d’abord sur « Continuer ».
companion_not_added_by_code = { $computer ->
        [here] Cet ordinateur n’a pas été ajouté avec un code, donc Alfonso ne peut pas être ajouté automatiquement en même temps.
        [unnamed] L’ordinateur n’a pas été ajouté avec un code, donc Alfonso ne peut pas être ajouté automatiquement en même temps.
       *[other] L’ordinateur { $computer } n’a pas été ajouté avec un code, donc Alfonso ne peut pas être ajouté automatiquement en même temps.
    }
    .help = { $computer ->
        [here] Connectez-vous à Alfonso.
        [unnamed] Connectez-vous à Alfonso sur ce même ordinateur.
       *[other] Connectez-vous à Alfonso sur ce même ordinateur.
    }
companion_not_allowed = { $computer ->
        [here] Alfonso sur cet ordinateur n’a pas pu être ajouté automatiquement à votre compte.
        [unnamed] Alfonso sur l’ordinateur n’a pas pu être ajouté automatiquement à votre compte.
       *[other] Alfonso sur { $computer } n’a pas pu être ajouté automatiquement à votre compte.
    }
    .help = { $computer ->
        [here] Connectez-vous à Alfonso.
        [unnamed] Connectez-vous à Alfonso sur ce même ordinateur.
       *[other] Connectez-vous à Alfonso sur ce même ordinateur.
    }
computer_add_unfinished = { $reason ->
        [code_unreadable] Ce n’est pas un code pour ajouter un ordinateur. Saisissez les 12 chiffres que le nouvel ordinateur affiche, ou scannez son code.
        [wrong_code] Le code ne correspond pas. Le nouvel ordinateur en affiche un autre maintenant : utilisez celui-là.
        [too_many_codes] Trop de codes ne correspondaient pas. Attendez un moment avant de réessayer.
        [no_answer] Le nouvel ordinateur n’a pas répondu à temps. Vérifiez qu’il est allumé et qu’il affiche encore un code.
        [update_here] { $computer ->
                [here] La version de « { -connected-devices } » sur cet ordinateur est trop ancienne pour cela. Mettez-la à jour sur cet ordinateur, puis réessayez.
                [unnamed] La version de « { -connected-devices } » sur l’ordinateur qui doit ajouter le nouveau est trop ancienne pour cela. Mettez-la à jour sur ce même ordinateur, puis réessayez.
               *[other] La version de « { -connected-devices } » sur { $computer } est trop ancienne pour cela. Mettez-la à jour sur ce même ordinateur, puis réessayez.
            }
        [update_there] La version de « { -connected-devices } » sur le nouvel ordinateur est trop ancienne pour cela. Mettez-la à jour sur le nouvel ordinateur, puis réessayez.
        [in_other_account] Le nouvel ordinateur est déjà dans un autre compte. Retirez-le d’abord de ce compte.
        [this_computer] { $computer ->
                [here] C’est le code de cet ordinateur lui-même. Saisissez-le sur un appareil qui est déjà dans votre compte.
                [unnamed] C’est le code de l’ordinateur sur lequel vous l’avez saisi. Saisissez-le sur un appareil qui est déjà dans votre compte.
               *[other] C’est le code de { $computer } lui-même. Saisissez-le sur un appareil qui est déjà dans votre compte.
            }
        [not_enrolled] { $computer ->
                [here] Cet ordinateur n’est pas dans votre compte CortexKit, donc il ne peut pas en ajouter un autre.
                [unnamed] L’ordinateur qui doit ajouter le nouveau n’est pas dans votre compte CortexKit, donc il ne peut pas en ajouter un autre.
               *[other] { $computer } n’est pas dans votre compte CortexKit, donc cet ordinateur ne peut pas en ajouter un autre.
            }
        [not_offered] Il n’est pas encore possible d’ajouter des ordinateurs à votre compte avec un code.
        [not_connected] Votre compte n’est pas joignable pour le moment. Vérifiez la connexion à Internet.
        [busy] { $computer ->
                [here] Cet ordinateur est déjà en train d’en ajouter un autre. Terminez d’abord cet ajout.
                [unnamed] L’ordinateur est déjà en train d’en ajouter un autre. Terminez d’abord cet ajout.
               *[other] { $computer } est déjà en train d’en ajouter un autre. Terminez d’abord cet ajout.
            }
        [changed] Quelque chose a changé entre-temps sur le nouvel ordinateur. Vérifiez-le à nouveau avant d’autoriser son ajout.
        [over] Cette demande a déjà reçu une réponse ou a expiré.
        [already_joined] Le nouvel ordinateur est déjà dans votre compte. Pour revenir en arrière, retirez-le de votre compte.
        [declined] Vous n’avez pas autorisé l’ajout du nouvel ordinateur. Il n’a donc pas été ajouté.
        [not_stored] Le nouvel ordinateur n’a pas pu enregistrer votre réponse, donc il n’a pas été ajouté. Réessayez avec un nouveau code.
        [interrupted] { $computer ->
                [here] Cet ordinateur a redémarré trop tôt, donc le nouveau n’a pas été ajouté. Réessayez avec un nouveau code.
                [unnamed] L’ordinateur qui devait ajouter le nouveau a redémarré trop tôt, donc le nouveau n’a pas été ajouté. Réessayez avec un nouveau code.
               *[other] { $computer } a redémarré trop tôt, donc le nouvel ordinateur n’a pas été ajouté. Réessayez avec un nouveau code.
            }
        [ended] Le nouvel ordinateur n’a pas rejoint votre compte à temps, donc il n’a pas été ajouté. Réessayez avec un nouveau code.
        [add_not_found] Plus aucun ordinateur n’attend avec ce code. Affichez un nouveau code sur le nouvel ordinateur.
        [enroll_limit] Votre compte a atteint son nombre maximal d’appareils. Retirez-en d’abord un.
        [key_limit] Votre compte a atteint son nombre maximal d’appareils. Retirez-en d’abord un.
        [account_deletion_pending] Votre compte est sur le point d’être supprimé, donc aucun ordinateur ne peut être ajouté.
        [approval_unavailable] Votre compte n’accepte pas d’approbations pour le moment. Réessayez plus tard.
        [add_limit] Votre compte vous demande d’attendre avant d’ajouter un autre ordinateur.
        [rate_limited] Votre compte vous demande d’attendre avant de réessayer.
        [challenge_limit] Votre compte vous demande d’attendre avant de réessayer.
        [enrolled_elsewhere] Le nouvel ordinateur est déjà dans un autre compte. Retirez-le d’abord de ce compte.
        [enroll_conflict] Le nouvel ordinateur est déjà dans votre compte.
        [key_retired] Le nouvel ordinateur a besoin d’une nouvelle clé pour votre compte. Recommencez sur le nouvel ordinateur.
       *[other] Le nouvel ordinateur n’a pas pu être ajouté. Réessayez avec un nouveau code.
    }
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
computer_waiting_for_continue = { $target ->
        [unnamed] Pour terminer l’ajout, appuyez sur « Continuer » sur l’ordinateur en attente.
       *[other] Pour terminer l’ajout, appuyez sur « Continuer » sur { $target }.
    }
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
    .help = { $computer ->
        [here] Remettez en place les données précédentes du coffre. Si vous ne les avez pas, cet ordinateur peut repartir de zéro comme un nouvel ordinateur. Vous devrez alors associer à nouveau vos appareils.
        [unnamed] Remettez en place les données précédentes du coffre. Si vous ne les avez pas, l’ordinateur peut repartir de zéro comme un nouvel ordinateur. Vous devrez alors lui associer à nouveau vos appareils.
       *[other] Remettez en place les données précédentes du coffre. Si vous ne les avez pas, { $computer } peut repartir de zéro comme un nouvel ordinateur. Vous devrez alors lui associer à nouveau vos appareils.
    }
identity_of_another_computer = { $computer ->
        [here] Le coffre de cet ordinateur contient l’identité d’un autre ordinateur, donc aucun appareil ne peut se connecter.
        [unnamed] Le coffre de l’ordinateur contient l’identité d’un autre ordinateur, donc aucun appareil ne peut se connecter.
       *[other] Le coffre de { $computer } contient l’identité d’un autre ordinateur, donc aucun appareil ne peut se connecter.
    }
    .help = { $computer ->
        [here] Remettez en place les données du coffre qui appartiennent à cet ordinateur. Si vous ne les avez pas, cet ordinateur peut repartir de zéro comme un nouvel ordinateur. Vous devrez alors associer à nouveau vos appareils.
        [unnamed] Remettez en place les données du coffre qui appartiennent à l’ordinateur. Si vous ne les avez pas, l’ordinateur peut repartir de zéro comme un nouvel ordinateur. Vous devrez alors lui associer à nouveau vos appareils.
       *[other] Remettez en place les données du coffre qui appartiennent à { $computer }. Si vous ne les avez pas, { $computer } peut repartir de zéro comme un nouvel ordinateur. Vous devrez alors lui associer à nouveau vos appareils.
    }
identity_put_aside = { $computer ->
        [here] L’identité propre à cet ordinateur a été mise de côté dans le coffre, donc aucun appareil ne peut se connecter à l’ordinateur.
        [unnamed] L’identité propre à l’ordinateur a été mise de côté dans le coffre, donc aucun appareil ne peut se connecter à l’ordinateur.
       *[other] L’identité de { $computer } a été mise de côté dans le coffre, donc aucun appareil ne peut se connecter à l’ordinateur.
    }
    .help = { $computer ->
        [here] Exécutez la commande pour la remettre en place. Redémarrez ensuite « { -connected-devices } » avec cette commande : ck module restart callosum
        [unnamed] Exécutez la commande sur l’ordinateur pour la remettre en place. Redémarrez-y ensuite « { -connected-devices } » avec cette commande : ck module restart callosum
       *[other] Exécutez la commande sur { $computer } pour la remettre en place. Redémarrez-y ensuite « { -connected-devices } » avec cette commande : ck module restart callosum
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
permissions_wait_for_main = { $computer ->
        [here] { $target ->
                [unnamed] Pour l’instant, les autorisations que vous avez données pour tous vos ordinateurs ne s’appliquent pas à certaines parties de { -cortexkit } sur cet ordinateur, car votre ordinateur principal n’est pas joignable.
               *[other] Pour l’instant, les autorisations que vous avez données pour tous vos ordinateurs ne s’appliquent pas à certaines parties de { -cortexkit } sur cet ordinateur, car votre ordinateur principal, { $target }, n’est pas joignable.
            }
        [unnamed] { $target ->
                [unnamed] Pour l’instant, les autorisations que vous avez données pour tous vos ordinateurs ne s’appliquent pas à certaines parties de { -cortexkit } sur l’ordinateur, car votre ordinateur principal n’est pas joignable.
               *[other] Pour l’instant, les autorisations que vous avez données pour tous vos ordinateurs ne s’appliquent pas à certaines parties de { -cortexkit } sur l’ordinateur, car votre ordinateur principal, { $target }, n’est pas joignable.
            }
       *[other] { $target ->
                [unnamed] Pour l’instant, les autorisations que vous avez données pour tous vos ordinateurs ne s’appliquent pas à certaines parties de { -cortexkit } sur { $computer }, car votre ordinateur principal n’est pas joignable.
               *[other] Pour l’instant, les autorisations que vous avez données pour tous vos ordinateurs ne s’appliquent pas à certaines parties de { -cortexkit } sur { $computer }, car votre ordinateur principal, { $target }, n’est pas joignable.
            }
    }
    .help = { $target ->
        [unnamed] Allumez votre ordinateur principal et vérifiez sa connexion.
       *[other] Allumez { $target } et vérifiez sa connexion.
    }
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
        [here] Sur cet ordinateur, les données concernant vos appareils associés sont endommagées ou illisibles.
        [unnamed] Sur l’ordinateur, les données concernant vos appareils associés sont endommagées ou illisibles.
       *[other] Sur { $computer }, les données concernant vos appareils associés sont endommagées ou illisibles.
    }
    .help = Réparez les données avec la commande ci-dessous. En général, vos appareils restent associés après la réparation. Si les données ne peuvent pas être réparées, consultez la page d’aide.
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
work_not_confirmed = { $computer ->
        [here] Cet ordinateur est maintenant dans un autre compte. Tant que vous n’avez pas donné votre accord, les Fonsos de cet ordinateur ne peuvent utiliser ni les clés enregistrées ni les autorisations que vous leur avez données.
        [unnamed] L’ordinateur est maintenant dans un autre compte. Tant que vous n’avez pas donné votre accord sur l’ordinateur, les Fonsos qui s’y trouvent ne peuvent utiliser ni les clés enregistrées ni les autorisations que vous leur avez données.
       *[other] { $computer } est maintenant dans un autre compte. Tant que vous n’avez pas donné votre accord sur l’ordinateur, les Fonsos qui s’y trouvent ne peuvent utiliser ni les clés enregistrées ni les autorisations que vous leur avez données.
    }
    .help = { $computer ->
        [here] Rien n’a été supprimé. Une fois votre accord donné, le travail reprend sur cet ordinateur. Associez ensuite à nouveau les appareils de l’ancien compte.
        [unnamed] Rien n’a été supprimé. Une fois votre accord donné sur l’ordinateur, le travail y reprend. Associez-lui ensuite à nouveau les appareils de l’ancien compte.
       *[other] Rien n’a été supprimé. Une fois votre accord donné sur { $computer }, le travail y reprend. Associez ensuite à nouveau les appareils de l’ancien compte à l’ordinateur.
    }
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

### Phrases: the questions of "Verify it's you"

accept_new_account_key = { $computer ->
        [here] Accepter la nouvelle clé de signature de votre compte CortexKit sur cet ordinateur ? Confirmez seulement si l’assistance CortexKit vous l’a demandé. Sinon, quelqu’un se fait peut-être passer pour le service des comptes.
        [unnamed] Accepter la nouvelle clé de signature de votre compte CortexKit sur l’un de vos ordinateurs ? Confirmez seulement si l’assistance CortexKit vous l’a demandé. Sinon, quelqu’un se fait peut-être passer pour le service des comptes.
       *[other] Accepter la nouvelle clé de signature de votre compte CortexKit sur { $computer } ? Confirmez seulement si l’assistance CortexKit vous l’a demandé. Sinon, quelqu’un se fait peut-être passer pour le service des comptes.
    }
add_computer_that_may_add = { $network ->
        [other] { $replacement ->
                [yes] Ajouter « { $name } » ? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés, fonctionner avec cet ordinateur et d’autres et en ajouter plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés, fonctionner avec l’ordinateur qui demande votre accord et d’autres et en ajouter plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés, fonctionner avec { $computer } et d’autres ordinateurs et en ajouter plus tard.
                                    }
                                [1] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés, fonctionner avec cet ordinateur et un autre et en ajouter plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés, fonctionner avec l’ordinateur qui demande votre accord et un autre et en ajouter plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés, fonctionner avec { $computer } et un autre ordinateur et en ajouter plus tard.
                                    }
                                [many] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés, fonctionner avec cet ordinateur et { $others } autres et en ajouter plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés, fonctionner avec l’ordinateur qui demande votre accord et { $others } autres et en ajouter plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés, fonctionner avec { $computer } et { $others } autres ordinateurs et en ajouter plus tard.
                                    }
                               *[other] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés, fonctionner avec cet ordinateur et { $others } autres et en ajouter plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés, fonctionner avec l’ordinateur qui demande votre accord et { $others } autres et en ajouter plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés, fonctionner avec { $computer } et { $others } autres ordinateurs et en ajouter plus tard.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Il pourra utiliser vos sessions et clés, fonctionner avec cet ordinateur et en ajouter d’autres ensuite.
                                [unnamed] Il pourra utiliser vos sessions et clés, fonctionner avec l’ordinateur qui demande votre accord et en ajouter d’autres ensuite.
                               *[other] Il pourra utiliser vos sessions et clés, fonctionner avec { $computer } et ajouter d’autres ordinateurs ensuite.
                            }
                    } Autre réseau : attente 10 min. { $replaces ->
                        [missing] Il remplace une ancienne entrée.
                       *[other] Il remplace « { $replaces } ».
                    }
               *[no] Ajouter « { $name } » ? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés, fonctionner avec cet ordinateur et d’autres et en ajouter d’autres plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés, fonctionner avec l’ordinateur qui demande votre accord et d’autres et en ajouter d’autres plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés, fonctionner avec { $computer } et d’autres ordinateurs et en ajouter d’autres plus tard.
                                    }
                                [1] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés, fonctionner avec cet ordinateur et un autre et en ajouter d’autres plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés, fonctionner avec l’ordinateur qui demande votre accord et un autre et en ajouter d’autres plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés, fonctionner avec { $computer } et un autre ordinateur et en ajouter d’autres plus tard.
                                    }
                                [many] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés, fonctionner avec cet ordinateur et { $others } autres et en ajouter d’autres plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés, fonctionner avec l’ordinateur qui demande votre accord et { $others } autres et en ajouter d’autres plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés, fonctionner avec { $computer } et { $others } autres ordinateurs et en ajouter d’autres plus tard.
                                    }
                               *[other] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés, fonctionner avec cet ordinateur et { $others } autres et en ajouter d’autres plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés, fonctionner avec l’ordinateur qui demande votre accord et { $others } autres et en ajouter d’autres plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés, fonctionner avec { $computer } et { $others } autres ordinateurs et en ajouter d’autres plus tard.
                                    }
                            } Il est sur un autre réseau et attendra 10 min.
                       *[this_only] { $computer ->
                                [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur. Il pourra en ajouter d’autres plus tard.
                                [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord. Il pourra en ajouter d’autres plus tard.
                               *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer }. Il pourra ajouter d’autres ordinateurs plus tard.
                            } Il est sur un autre réseau et attendra 10 minutes.
                    }
            }
       *[same] { $replacement ->
                [yes] Ajouter « { $name } » ? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et d’autres. Il pourra en ajouter d’autres plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et d’autres. Il pourra en ajouter d’autres plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et d’autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                    }
                                [1] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et un autre. Il pourra en ajouter d’autres plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et un autre. Il pourra en ajouter d’autres plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et un autre. Il pourra ajouter d’autres ordinateurs plus tard.
                                    }
                                [many] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres. Il pourra en ajouter d’autres plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres. Il pourra en ajouter d’autres plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                    }
                               *[other] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres. Il pourra en ajouter d’autres plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres. Il pourra en ajouter d’autres plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur. Il pourra ajouter d’autres ordinateurs plus tard.
                                [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord. Il pourra ajouter d’autres ordinateurs plus tard.
                               *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer }. Il pourra ajouter d’autres ordinateurs plus tard.
                            }
                    } { $replaces ->
                        [missing] Il remplace une ancienne entrée.
                       *[other] Il remplace « { $replaces } ».
                    }
               *[no] Ajouter « { $name } » ? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et d’autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et d’autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et d’autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                    }
                                [1] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et un autre. Il pourra ajouter d’autres ordinateurs plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et un autre. Il pourra ajouter d’autres ordinateurs plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et un autre. Il pourra ajouter d’autres ordinateurs plus tard.
                                    }
                                [many] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                    }
                               *[other] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres. Il pourra ajouter d’autres ordinateurs plus tard.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur. Il pourra ajouter d’autres ordinateurs plus tard.
                                [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord. Il pourra ajouter d’autres ordinateurs plus tard.
                               *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer }. Il pourra ajouter d’autres ordinateurs plus tard.
                            }
                    }
            }
    }
add_computer_to_account = { $network ->
        [other] { $replacement ->
                [yes] Ajouter « { $name } » ? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et d’autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et d’autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et d’autres.
                                    }
                                [1] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et un autre.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et un autre.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et un autre.
                                    }
                                [many] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres.
                                    }
                               *[other] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur.
                                [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord.
                               *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer }.
                            }
                    } Il est hors de votre réseau : attente 10 min. { $replaces ->
                        [missing] Il remplace une ancienne entrée.
                       *[other] Il remplace « { $replaces } ».
                    }
               *[no] Ajouter « { $name } » ? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et d’autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et d’autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et d’autres.
                                    }
                                [1] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et un autre.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et un autre.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et un autre.
                                    }
                                [many] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres.
                                    }
                               *[other] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur.
                                [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord.
                               *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer }.
                            }
                    } Il n’est pas sur votre réseau et doit donc attendre dix minutes.
            }
       *[same] { $replacement ->
                [yes] Ajouter « { $name } » ? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et d’autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et d’autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et d’autres.
                                    }
                                [1] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et un autre.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et un autre.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et un autre.
                                    }
                                [many] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres.
                                    }
                               *[other] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur.
                                [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord.
                               *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer }.
                            }
                    } { $replaces ->
                        [missing] Il remplace une ancienne entrée.
                       *[other] Il remplace l’ancienne entrée « { $replaces } ».
                    }
               *[no] Ajouter « { $name } » ? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et d’autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et d’autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et d’autres.
                                    }
                                [1] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et un autre.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et un autre.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et un autre.
                                    }
                                [many] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres.
                                    }
                               *[other] { $computer ->
                                        [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur et { $others } autres.
                                        [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord et { $others } autres.
                                       *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer } et { $others } autres.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Il pourra utiliser vos sessions et clés et fonctionnera avec cet ordinateur.
                                [unnamed] Il pourra utiliser vos sessions et clés et fonctionnera avec l’ordinateur qui demande votre accord.
                               *[other] Il pourra utiliser vos sessions et clés et fonctionnera avec { $computer }.
                            }
                    }
            }
    }
allow_alfonso_to_answer_approvals = { $computer ->
        [here] Autoriser Alfonso sur cet ordinateur à répondre aux demandes d’approbation de « { $target } » ?
        [unnamed] Autoriser Alfonso sur l’un de vos ordinateurs à répondre aux demandes d’approbation de « { $target } » ?
       *[other] Autoriser Alfonso sur { $computer } à répondre aux demandes d’approbation de « { $target } » ?
    }
allow_device_actions = { $availability ->
        [future_unlisted] { $computer ->
                [here] Autoriser « { $device } » à utiliser ces actions sur cet ordinateur dès qu’elles seront disponibles ?
                [unnamed] Autoriser « { $device } » à utiliser ces actions sur l’un de vos ordinateurs dès qu’elles seront disponibles ?
               *[other] Autoriser « { $device } » à utiliser ces actions sur { $computer } dès qu’elles seront disponibles ?
            }
        [future_listed] { $actions ->
                [missing] { $computer ->
                        [here] Autoriser « { $device } » à utiliser ces actions sur cet ordinateur dès qu’elles seront disponibles ?
                        [unnamed] Autoriser « { $device } » à utiliser ces actions sur l’un de vos ordinateurs dès qu’elles seront disponibles ?
                       *[other] Autoriser « { $device } » à utiliser ces actions sur { $computer } dès qu’elles seront disponibles ?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] Autoriser « { $device } » à utiliser ces actions sur cet ordinateur dès qu’elles seront disponibles : { $actions } ?
                                [unnamed] Autoriser « { $device } » à utiliser ces actions sur l’un de vos ordinateurs dès qu’elles seront disponibles : { $actions } ?
                               *[other] Autoriser « { $device } » à utiliser ces actions sur { $computer } dès qu’elles seront disponibles : { $actions } ?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] Autoriser « { $device } » à utiliser ces actions sur cet ordinateur dès qu’elles seront disponibles : { $actions } et d’autres ?
                                        [unnamed] Autoriser « { $device } » à utiliser ces actions sur l’un de vos ordinateurs dès qu’elles seront disponibles : { $actions } et d’autres ?
                                       *[other] Autoriser « { $device } » à utiliser ces actions sur { $computer } dès qu’elles seront disponibles : { $actions } et d’autres ?
                                    }
                                [one] { $computer ->
                                        [here] Autoriser « { $device } » à utiliser ces actions sur cet ordinateur dès qu’elles seront disponibles : { $actions } et { $more } autre ?
                                        [unnamed] Autoriser « { $device } » à utiliser ces actions sur l’un de vos ordinateurs dès qu’elles seront disponibles : { $actions } et { $more } autre ?
                                       *[other] Autoriser « { $device } » à utiliser ces actions sur { $computer } dès qu’elles seront disponibles : { $actions } et { $more } autre ?
                                    }
                                [many] { $computer ->
                                        [here] Autoriser « { $device } » à utiliser ces actions sur cet ordinateur dès qu’elles seront disponibles : { $actions } et { $more } d’autres ?
                                        [unnamed] Autoriser « { $device } » à utiliser ces actions sur l’un de vos ordinateurs dès qu’elles seront disponibles : { $actions } et { $more } d’autres ?
                                       *[other] Autoriser « { $device } » à utiliser ces actions sur { $computer } dès qu’elles seront disponibles : { $actions } et { $more } d’autres ?
                                    }
                               *[other] { $computer ->
                                        [here] Autoriser « { $device } » à utiliser ces actions sur cet ordinateur dès qu’elles seront disponibles : { $actions } et { $more } autres ?
                                        [unnamed] Autoriser « { $device } » à utiliser ces actions sur l’un de vos ordinateurs dès qu’elles seront disponibles : { $actions } et { $more } autres ?
                                       *[other] Autoriser « { $device } » à utiliser ces actions sur { $computer } dès qu’elles seront disponibles : { $actions } et { $more } autres ?
                                    }
                            }
                       *[no] { $computer ->
                                [here] Autoriser « { $device } » à utiliser ces actions sur cet ordinateur dès qu’elles seront disponibles : { $actions } ?
                                [unnamed] Autoriser « { $device } » à utiliser ces actions sur l’un de vos ordinateurs dès qu’elles seront disponibles : { $actions } ?
                               *[other] Autoriser « { $device } » à utiliser ces actions sur { $computer } dès qu’elles seront disponibles : { $actions } ?
                            }
                    }
            }
       *[available] { $actions ->
                [missing] { $computer ->
                        [here] Autoriser à nouveau « { $device } » à faire ceci sur cet ordinateur ?
                        [unnamed] Autoriser à nouveau « { $device } » à faire ceci sur l’un de vos ordinateurs ?
                       *[other] Autoriser à nouveau « { $device } » à faire ceci sur { $computer } ?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] Autoriser à nouveau « { $device } » à faire ceci sur cet ordinateur : { $actions } ?
                                [unnamed] Autoriser à nouveau « { $device } » à faire ceci sur l’un de vos ordinateurs : { $actions } ?
                               *[other] Autoriser à nouveau « { $device } » à faire ceci sur { $computer } : { $actions } ?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] Autoriser à nouveau « { $device } » à faire ceci sur cet ordinateur : { $actions } et d’autres ?
                                        [unnamed] Autoriser à nouveau « { $device } » à faire ceci sur l’un de vos ordinateurs : { $actions } et d’autres ?
                                       *[other] Autoriser à nouveau « { $device } » à faire ceci sur { $computer } : { $actions } et d’autres ?
                                    }
                                [one] { $computer ->
                                        [here] Autoriser à nouveau « { $device } » à faire ceci sur cet ordinateur : { $actions } et { $more } autre ?
                                        [unnamed] Autoriser à nouveau « { $device } » à faire ceci sur l’un de vos ordinateurs : { $actions } et { $more } autre ?
                                       *[other] Autoriser à nouveau « { $device } » à faire ceci sur { $computer } : { $actions } et { $more } autre ?
                                    }
                                [many] { $computer ->
                                        [here] Autoriser à nouveau « { $device } » à faire ceci sur cet ordinateur : { $actions } et { $more } d’autres ?
                                        [unnamed] Autoriser à nouveau « { $device } » à faire ceci sur l’un de vos ordinateurs : { $actions } et { $more } d’autres ?
                                       *[other] Autoriser à nouveau « { $device } » à faire ceci sur { $computer } : { $actions } et { $more } d’autres ?
                                    }
                               *[other] { $computer ->
                                        [here] Autoriser à nouveau « { $device } » à faire ceci sur cet ordinateur : { $actions } et { $more } autres ?
                                        [unnamed] Autoriser à nouveau « { $device } » à faire ceci sur l’un de vos ordinateurs : { $actions } et { $more } autres ?
                                       *[other] Autoriser à nouveau « { $device } » à faire ceci sur { $computer } : { $actions } et { $more } autres ?
                                    }
                            }
                       *[no] { $computer ->
                                [here] Autoriser à nouveau « { $device } » à faire ceci sur cet ordinateur : { $actions } ?
                                [unnamed] Autoriser à nouveau « { $device } » à faire ceci sur l’un de vos ordinateurs : { $actions } ?
                               *[other] Autoriser à nouveau « { $device } » à faire ceci sur { $computer } : { $actions } ?
                            }
                    }
            }
    }
allow_device_sign_ins_and_keys = { $identity ->
        [named] { $device ->
                [missing] { $computer ->
                        [here] Autoriser l’appareil avec la clé { $key } à utiliser les sessions et les clés sur cet ordinateur ?
                        [unnamed] Autoriser l’appareil avec la clé { $key } à utiliser les sessions et les clés sur l’un de vos ordinateurs ?
                       *[other] Autoriser l’appareil avec la clé { $key } à utiliser les sessions et les clés sur { $computer } ?
                    }
               *[other] { $computer ->
                        [here] Autoriser « { $device } » (clé { $key }) à utiliser les sessions et les clés sur cet ordinateur ?
                        [unnamed] Autoriser « { $device } » (clé { $key }) à utiliser les sessions et les clés sur l’un de vos ordinateurs ?
                       *[other] Autoriser « { $device } » (clé { $key }) à utiliser les sessions et les clés sur { $computer } ?
                    }
            }
       *[key_only] { $computer ->
                [here] Autoriser l’appareil avec la clé { $key } à utiliser les sessions et les clés sur cet ordinateur ?
                [unnamed] Autoriser l’appareil avec la clé { $key } à utiliser les sessions et les clés sur l’un de vos ordinateurs ?
               *[other] Autoriser l’appareil avec la clé { $key } à utiliser les sessions et les clés sur { $computer } ?
            }
    }
allow_named_computer_to_add_devices = { $kinds ->
        [all] { $computer ->
                [here] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones, de nouvelles applications de bureau et de nouveaux ordinateurs à cet ordinateur ? Les téléphones et les applications de bureau pourront alors donner des confirmations ici. Les ordinateurs partageront comme les ordinateurs que vous associez à la main.
                [unnamed] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones, de nouvelles applications de bureau et de nouveaux ordinateurs à l’un de vos ordinateurs ? Les téléphones et les applications de bureau pourront alors donner des confirmations sur l’ordinateur qui fait la demande. Les ordinateurs partageront comme les ordinateurs que vous associez à la main.
               *[other] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones, de nouvelles applications de bureau et de nouveaux ordinateurs à { $computer } ? Les téléphones et les applications de bureau pourront alors donner des confirmations sur { $computer }. Les ordinateurs partageront comme les ordinateurs que vous associez à la main.
            }
        [phones_and_desktops] { $computer ->
                [here] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones et de nouvelles applications de bureau à cet ordinateur ? Les téléphones et les applications de bureau pourront alors donner des confirmations ici.
                [unnamed] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones et de nouvelles applications de bureau à l’un de vos ordinateurs ? Les téléphones et les applications de bureau pourront alors donner des confirmations sur l’ordinateur qui fait la demande.
               *[other] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones et de nouvelles applications de bureau à { $computer } ? Les téléphones et les applications de bureau pourront alors donner des confirmations sur { $computer }.
            }
        [phones_and_computers] { $computer ->
                [here] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones et de nouveaux ordinateurs à cet ordinateur ? Les téléphones pourront alors donner des confirmations ici. Les ordinateurs partageront comme les ordinateurs que vous associez à la main.
                [unnamed] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones et de nouveaux ordinateurs à l’un de vos ordinateurs ? Les téléphones pourront alors donner des confirmations sur l’ordinateur qui fait la demande. Les ordinateurs partageront comme les ordinateurs que vous associez à la main.
               *[other] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones et de nouveaux ordinateurs à { $computer } ? Les téléphones pourront alors donner des confirmations sur { $computer }. Les ordinateurs partageront comme les ordinateurs que vous associez à la main.
            }
        [desktops_and_computers] { $computer ->
                [here] Autoriser « { $target } » (clé { $key }) à ajouter de nouvelles applications de bureau et de nouveaux ordinateurs à cet ordinateur ? Les applications de bureau pourront alors donner des confirmations ici. Les ordinateurs partageront comme les ordinateurs que vous associez à la main.
                [unnamed] Autoriser « { $target } » (clé { $key }) à ajouter de nouvelles applications de bureau et de nouveaux ordinateurs à l’un de vos ordinateurs ? Les applications de bureau pourront alors donner des confirmations sur l’ordinateur qui fait la demande. Les ordinateurs partageront comme les ordinateurs que vous associez à la main.
               *[other] Autoriser « { $target } » (clé { $key }) à ajouter de nouvelles applications de bureau et de nouveaux ordinateurs à { $computer } ? Les applications de bureau pourront alors donner des confirmations sur { $computer }. Les ordinateurs partageront comme les ordinateurs que vous associez à la main.
            }
        [phones] { $computer ->
                [here] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones à cet ordinateur ? Ces téléphones pourront alors donner des confirmations ici.
                [unnamed] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones à l’un de vos ordinateurs ? Ces téléphones pourront alors donner des confirmations sur l’ordinateur qui fait la demande.
               *[other] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux téléphones à { $computer } ? Ces téléphones pourront alors donner des confirmations sur { $computer }.
            }
        [desktops] { $computer ->
                [here] Autoriser « { $target } » (clé { $key }) à ajouter de nouvelles applications de bureau à cet ordinateur ? Ces applications de bureau pourront alors donner des confirmations ici.
                [unnamed] Autoriser « { $target } » (clé { $key }) à ajouter de nouvelles applications de bureau à l’un de vos ordinateurs ? Ces applications de bureau pourront alors donner des confirmations sur l’ordinateur qui fait la demande.
               *[other] Autoriser « { $target } » (clé { $key }) à ajouter de nouvelles applications de bureau à { $computer } ? Ces applications de bureau pourront alors donner des confirmations sur { $computer }.
            }
       *[computers] { $computer ->
                [here] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux ordinateurs à cet ordinateur ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
                [unnamed] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux ordinateurs à l’un de vos ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
               *[other] Autoriser « { $target } » (clé { $key }) à ajouter de nouveaux ordinateurs à { $computer } ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
            }
    }
allow_sharing_switch = { $count ->
        [one] { $computer ->
                [here] Autoriser ceci pour « { $target } » (clé { $key }) sur cet ordinateur : { $switch } ({ $count } action) ?
                [unnamed] Autoriser ceci pour « { $target } » (clé { $key }) sur l’un de vos ordinateurs : { $switch } ({ $count } action) ?
               *[other] Autoriser ceci pour « { $target } » (clé { $key }) sur { $computer } : { $switch } ({ $count } action) ?
            }
        [many] { $computer ->
                [here] Autoriser ceci pour « { $target } » (clé { $key }) sur cet ordinateur : { $switch } ({ $count } d’actions) ?
                [unnamed] Autoriser ceci pour « { $target } » (clé { $key }) sur l’un de vos ordinateurs : { $switch } ({ $count } d’actions) ?
               *[other] Autoriser ceci pour « { $target } » (clé { $key }) sur { $computer } : { $switch } ({ $count } d’actions) ?
            }
       *[other] { $computer ->
                [here] Autoriser ceci pour « { $target } » (clé { $key }) sur cet ordinateur : { $switch } ({ $count } actions) ?
                [unnamed] Autoriser ceci pour « { $target } » (clé { $key }) sur l’un de vos ordinateurs : { $switch } ({ $count } actions) ?
               *[other] Autoriser ceci pour « { $target } » (clé { $key }) sur { $computer } : { $switch } ({ $count } actions) ?
            }
    }
allow_unnamed_computer_to_add_devices = { $devices ->
        [none] { $computers ->
                [yes] { $computer ->
                        [here] Autoriser l’ordinateur avec la clé { $key } à ajouter d’autres ordinateurs ici ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
                        [unnamed] Autoriser l’ordinateur avec la clé { $key } à ajouter d’autres ordinateurs à l’un de vos ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
                       *[other] Autoriser l’ordinateur avec la clé { $key } à ajouter d’autres ordinateurs à { $computer } ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
                    }
               *[no] { $computer ->
                        [here] Autoriser l’ordinateur avec la clé { $key } à ajouter d’autres ordinateurs ici ?
                        [unnamed] Autoriser l’ordinateur avec la clé { $key } à ajouter d’autres ordinateurs à l’un de vos ordinateurs ?
                       *[other] Autoriser l’ordinateur avec la clé { $key } à ajouter d’autres ordinateurs à { $computer } ?
                    }
            }
        [phones] { $computers ->
                [yes] { $computer ->
                        [here] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones pour cet ordinateur ? Ces téléphones pourront alors donner des confirmations ici. L’autoriser aussi à ajouter d’autres ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main. Un seul oui autorise les deux.
                        [unnamed] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones pour l’un de vos ordinateurs ? Ces téléphones pourront alors donner des confirmations sur l’ordinateur qui fait la demande. L’autoriser aussi à ajouter d’autres ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main. Un seul oui autorise les deux.
                       *[other] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones pour { $computer } ? Ces téléphones pourront alors donner des confirmations sur { $computer }. L’autoriser aussi à ajouter d’autres ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main. Un seul oui autorise les deux.
                    }
               *[no] { $computer ->
                        [here] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones pour cet ordinateur ? Ces téléphones pourront alors donner des confirmations ici.
                        [unnamed] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones pour l’un de vos ordinateurs ? Ces téléphones pourront alors donner des confirmations sur l’ordinateur qui fait la demande.
                       *[other] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones pour { $computer } ? Ces téléphones pourront alors donner des confirmations sur { $computer }.
                    }
            }
        [desktops] { $computers ->
                [yes] { $computer ->
                        [here] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouvelles applications de bureau pour cet ordinateur ? Ces applications de bureau pourront alors donner des confirmations ici. L’autoriser aussi à ajouter d’autres ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main. Un seul oui autorise les deux.
                        [unnamed] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouvelles applications de bureau pour l’un de vos ordinateurs ? Ces applications de bureau pourront alors donner des confirmations sur l’ordinateur qui fait la demande. L’autoriser aussi à ajouter d’autres ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main. Un seul oui autorise les deux.
                       *[other] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouvelles applications de bureau pour { $computer } ? Ces applications de bureau pourront alors donner des confirmations sur { $computer }. L’autoriser aussi à ajouter d’autres ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main. Un seul oui autorise les deux.
                    }
               *[no] { $computer ->
                        [here] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouvelles applications de bureau pour cet ordinateur ? Ces applications de bureau pourront alors donner des confirmations ici.
                        [unnamed] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouvelles applications de bureau pour l’un de vos ordinateurs ? Ces applications de bureau pourront alors donner des confirmations sur l’ordinateur qui fait la demande.
                       *[other] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouvelles applications de bureau pour { $computer } ? Ces applications de bureau pourront alors donner des confirmations sur { $computer }.
                    }
            }
       *[phones_and_desktops] { $computers ->
                [yes] { $computer ->
                        [here] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones et de nouvelles applications de bureau pour cet ordinateur ? Ces téléphones et ces applications de bureau pourront alors donner des confirmations ici. L’autoriser aussi à ajouter d’autres ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main. Un seul oui autorise les deux.
                        [unnamed] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones et de nouvelles applications de bureau pour l’un de vos ordinateurs ? Ces téléphones et ces applications de bureau pourront alors donner des confirmations sur l’ordinateur qui fait la demande. L’autoriser aussi à ajouter d’autres ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main. Un seul oui autorise les deux.
                       *[other] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones et de nouvelles applications de bureau pour { $computer } ? Ces téléphones et ces applications de bureau pourront alors donner des confirmations sur { $computer }. L’autoriser aussi à ajouter d’autres ordinateurs ? Ces ordinateurs partageront comme les ordinateurs que vous associez à la main. Un seul oui autorise les deux.
                    }
               *[no] { $computer ->
                        [here] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones et de nouvelles applications de bureau pour cet ordinateur ? Ces téléphones et ces applications de bureau pourront alors donner des confirmations ici.
                        [unnamed] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones et de nouvelles applications de bureau pour l’un de vos ordinateurs ? Ces téléphones et ces applications de bureau pourront alors donner des confirmations sur l’ordinateur qui fait la demande.
                       *[other] Autoriser l’ordinateur avec la clé { $key } à confirmer de nouveaux téléphones et de nouvelles applications de bureau pour { $computer } ? Ces téléphones et ces applications de bureau pourront alors donner des confirmations sur { $computer }.
                    }
            }
    }
choose_computer_hub = { $choice ->
        [set] { $target ->
                [missing] Faire d’un ordinateur l’ordinateur principal de tous vos ordinateurs ?
               *[other] Faire de « { $target } » l’ordinateur principal de tous vos ordinateurs ?
            }
        [rejoin] { $target ->
                [missing] { $computer ->
                        [here] Garder cet ordinateur synchronisé avec l’autre ordinateur à partir de maintenant ? Vos autres ordinateurs ne changent pas.
                        [unnamed] Garder l’ordinateur qui demande l’accord synchronisé avec l’autre ordinateur à partir de maintenant ? Vos autres ordinateurs ne changent pas.
                       *[other] Garder l’ordinateur { $computer } synchronisé avec l’autre ordinateur à partir de maintenant ? Vos autres ordinateurs ne changent pas.
                    }
               *[other] { $computer ->
                        [here] Garder cet ordinateur synchronisé avec « { $target } » ? Les autres ne changent pas.
                        [unnamed] Garder l’ordinateur qui demande l’accord synchronisé avec « { $target } » à partir de maintenant ? Vos autres ordinateurs ne changent pas.
                       *[other] Garder l’ordinateur { $computer } synchronisé avec « { $target } » à partir de maintenant ? Vos autres ordinateurs ne changent pas.
                    }
            }
        [rejoin_unnamed] { $computer ->
                [here] Garder cet ordinateur synchronisé avec l’autre ordinateur à partir de maintenant ? Vos autres ordinateurs ne changent pas.
                [unnamed] Garder l’ordinateur qui demande l’accord synchronisé avec l’autre ordinateur à partir de maintenant ? Vos autres ordinateurs ne changent pas.
               *[other] Garder l’ordinateur { $computer } synchronisé avec l’autre ordinateur à partir de maintenant ? Vos autres ordinateurs ne changent pas.
            }
        [leave] { $target ->
                [missing] { $computer ->
                        [here] Renoncer à synchroniser cet ordinateur avec l’autre ordinateur ? Il reprend ce qu’il avait avant. Vos autres ordinateurs ne changent pas.
                        [unnamed] Renoncer à synchroniser l’ordinateur qui demande l’accord avec l’autre ordinateur ? Il reprend ce qu’il avait avant. Vos autres ordinateurs ne changent pas.
                       *[other] Renoncer à synchroniser l’ordinateur { $computer } avec l’autre ordinateur ? Il reprend ce qu’il avait avant. Vos autres ordinateurs ne changent pas.
                    }
               *[other] { $computer ->
                        [here] Renoncer à synchroniser cet ordinateur avec « { $target } » ? Il reprend ce qu’il avait avant. Les autres ne changent pas.
                        [unnamed] Renoncer à synchroniser l’ordinateur qui demande l’accord avec « { $target } » ? Il reprend ce qu’il avait avant. Vos autres ordinateurs ne changent pas.
                       *[other] Renoncer à synchroniser l’ordinateur { $computer } avec « { $target } » ? Il reprend ce qu’il avait avant. Vos autres ordinateurs ne changent pas.
                    }
            }
        [leave_unnamed] { $computer ->
                [here] Renoncer à synchroniser cet ordinateur avec l’autre ordinateur ? Il reprend ce qu’il avait avant. Vos autres ordinateurs ne changent pas.
                [unnamed] Renoncer à synchroniser l’ordinateur qui demande l’accord avec l’autre ordinateur ? Il reprend ce qu’il avait avant. Vos autres ordinateurs ne changent pas.
               *[other] Renoncer à synchroniser l’ordinateur { $computer } avec l’autre ordinateur ? Il reprend ce qu’il avait avant. Vos autres ordinateurs ne changent pas.
            }
       *[clear] Continuer sans ordinateur principal ? Vos ordinateurs ne resteront alors pas synchronisés.
    }
confirm_pairing_with_other_computer = Associer « { $device } » ({ $platform ->
        [ios] iOS
        [android] Android
        [macos] macOS
        [windows] Windows
        [linux] Linux
       *[unknown] système inconnu
    }, clé { $key }) à « { $target } » ? Confirmez seulement si « { $device } » affiche le code { $digits }. { $class ->
        [phone] L’appareil aura sur « { $target } » l’accès standard des téléphones. Pour utiliser les sessions et les clés, il lui faudra une confirmation là-bas.
       *[app] L’appareil aura sur « { $target } » l’accès standard des applications de bureau. Pour utiliser les sessions et les clés, il lui faudra peut-être une confirmation là-bas.
    }
give_device_more_operations = { $count ->
        [one] Donner à « { $device } » l’accès à { $count } action supplémentaire ?
        [many] Donner à « { $device } » l’accès à { $count } d’actions supplémentaires ?
       *[other] Donner à « { $device } » l’accès à { $count } actions supplémentaires ?
    }
give_future_devices_more_operations = { $class ->
        [phone] { $count ->
                [one] Donner aux téléphones ajoutés par un autre ordinateur, avec le groupe « { $group } », l’accès à { $count } action supplémentaire ?
                [many] Donner aux téléphones ajoutés par un autre ordinateur, avec le groupe « { $group } », l’accès à { $count } d’actions supplémentaires ?
               *[other] Donner aux téléphones ajoutés par un autre ordinateur, avec le groupe « { $group } », l’accès à { $count } actions supplémentaires ?
            }
       *[app] { $count ->
                [one] Donner aux applications de bureau ajoutées par un autre ordinateur, avec le groupe « { $group } », l’accès à { $count } action supplémentaire ?
                [many] Donner aux applications de bureau ajoutées par un autre ordinateur, avec le groupe « { $group } », l’accès à { $count } d’actions supplémentaires ?
               *[other] Donner aux applications de bureau ajoutées par un autre ordinateur, avec le groupe « { $group } », l’accès à { $count } actions supplémentaires ?
            }
    }
give_group_operation = { $grant ->
        [share_sheet] Donner au groupe « { $group } » 1 action supplémentaire dans le menu Partager : { $operation } ?
       *[operation] Donner au groupe « { $group } » 1 action supplémentaire : { $operation } ?
    } { $used_by ->
        [future] Ce groupe est utilisé par les appareils qu’un autre ordinateur ajoute.
        [current_and_future] { $devices ->
                [missing] Ce groupe est utilisé par certains de vos appareils, ainsi que par les appareils qu’un autre ordinateur ajoute.
               *[other] { $has_more ->
                        [missing] Ce groupe est utilisé par : { $devices }, ainsi que par les appareils qu’un autre ordinateur ajoute.
                        [yes] { $more ->
                                [missing] Ce groupe est utilisé par : { $devices } et d’autres appareils, ainsi que par les appareils qu’un autre ordinateur ajoute.
                                [one] Ce groupe est utilisé par : { $devices } et { $more } autre appareil, ainsi que par les appareils qu’un autre ordinateur ajoute.
                                [many] Ce groupe est utilisé par : { $devices } et { $more } d’autres appareils, ainsi que par les appareils qu’un autre ordinateur ajoute.
                               *[other] Ce groupe est utilisé par : { $devices } et { $more } autres appareils, ainsi que par les appareils qu’un autre ordinateur ajoute.
                            }
                       *[no] Ce groupe est utilisé par : { $devices }, ainsi que par les appareils qu’un autre ordinateur ajoute.
                    }
            }
       *[current] { $devices ->
                [missing] Ce groupe est utilisé par certains de vos appareils.
               *[other] { $has_more ->
                        [missing] Ce groupe est utilisé par : { $devices }.
                        [yes] { $more ->
                                [missing] Ce groupe est utilisé par : { $devices } et d’autres appareils.
                                [one] Ce groupe est utilisé par : { $devices } et { $more } autre appareil.
                                [many] Ce groupe est utilisé par : { $devices } et { $more } d’autres appareils.
                               *[other] Ce groupe est utilisé par : { $devices } et { $more } autres appareils.
                            }
                       *[no] Ce groupe est utilisé par : { $devices }.
                    }
            }
    }
introduce_two_computers = { $computer ->
        [here] Associer « { $left } » et « { $right } » entre eux ? Cet ordinateur se portera alors garant de chacun d’eux. Les deux partageront comme les ordinateurs que vous associez à la main.
        [unnamed] Associer « { $left } » et « { $right } » entre eux ? Un autre de vos ordinateurs se portera alors garant de chacun d’eux. Les deux partageront comme les ordinateurs que vous associez à la main.
       *[other] Associer « { $left } » et « { $right } » entre eux ? { $computer } se portera alors garant de chacun d’eux. Les deux partageront comme les ordinateurs que vous associez à la main.
    }
join_computer_to_account = Autoriser l’ordinateur « { $device } » ({ $platform }) à rejoindre votre compte et à se connecter à vos autres appareils ?
join_device_to_account = Autoriser « { $device } » ({ $platform }) à rejoindre votre compte ?
keep_account_device = { $request ->
        [sign_in] Laisser la session de « { $device } » ({ $platform }) telle quelle ? Quelqu’un a demandé à la remplacer.
       *[membership] Garder « { $device } » ({ $platform }) dans votre compte ? Quelqu’un a demandé à retirer cet appareil.
    }
keep_replaced_computer = { $identity ->
        [named] { $target ->
                [missing] { $computer ->
                        [here] Garder cet ordinateur comme un nouvel ordinateur ? Les Fonsos et les sessions repris par votre autre ordinateur restent là-bas.
                        [unnamed] Garder l’un de vos ordinateurs comme un nouvel ordinateur ? Les Fonsos et les sessions repris par votre autre ordinateur restent là-bas.
                       *[other] Garder { $computer } comme un nouvel ordinateur ? Les Fonsos et les sessions repris par votre autre ordinateur restent là-bas.
                    }
               *[other] { $computer ->
                        [here] Garder cet ordinateur comme un nouvel ordinateur ? Les Fonsos et les sessions repris par { $target } restent là-bas.
                        [unnamed] Garder l’un de vos ordinateurs comme un nouvel ordinateur ? Les Fonsos et les sessions repris par { $target } restent là-bas.
                       *[other] Garder { $computer } comme un nouvel ordinateur ? Les Fonsos et les sessions repris par { $target } restent là-bas.
                    }
            }
       *[unnamed] { $computer ->
                [here] Garder cet ordinateur comme un nouvel ordinateur ? Les Fonsos et les sessions repris par votre autre ordinateur restent là-bas.
                [unnamed] Garder l’un de vos ordinateurs comme un nouvel ordinateur ? Les Fonsos et les sessions repris par votre autre ordinateur restent là-bas.
               *[other] Garder { $computer } comme un nouvel ordinateur ? Les Fonsos et les sessions repris par votre autre ordinateur restent là-bas.
            }
    }
keep_work_in_new_account = { $computer ->
        [here] Cet ordinateur était auparavant dans un autre compte CortexKit. Garder les discussions, projets, clés enregistrées et autorisations de cet ordinateur, et continuer ici avec le nouveau compte ?
        [unnamed] L’ordinateur qui demande votre accord était auparavant dans un autre compte CortexKit. Garder les discussions, projets, clés enregistrées et autorisations de l’ordinateur, et continuer là-bas avec le nouveau compte ?
       *[other] { $computer } était auparavant dans un autre compte CortexKit. Garder les discussions, projets, clés enregistrées et autorisations de l’ordinateur, et continuer là-bas avec le nouveau compte ?
    }
leave_account_keeps_keys = { $main ->
        [yes] { $last_approver ->
                [yes] Retirer « { $target } » de votre compte ? Associations et sessions partagées cessent. Ses clés locales restent. C’est l’ordinateur principal des autres. Aucun appareil n’en autorisera d’autre.
               *[no] Retirer « { $target } » de votre compte ? Associations et sessions partagées cessent. Ses clés locales restent. C’est l’ordinateur principal des autres.
            }
       *[no] { $last_approver ->
                [yes] Retirer « { $target } » de votre compte ? Associations et sessions partagées cessent. Ses clés locales restent. Aucun appareil n’en autorisera d’autre.
               *[no] Retirer « { $target } » de votre compte ? Associations et sessions partagées cessent. Ses clés locales restent.
            }
    }
leave_account_on_this_computer = { $main ->
        [yes] { $last_approver ->
                [yes] Retirer « { $target } » de votre compte ? Il perd les sessions et clés partagées. Ses associations cessent. C’est l’ordinateur principal des autres. Aucun appareil ne pourra en autoriser d’autre.
               *[no] Retirer « { $target } » de votre compte ? Il perd les sessions et clés partagées. Ses associations cessent. C’est l’ordinateur principal des autres.
            }
       *[no] { $last_approver ->
                [yes] Retirer « { $target } » de votre compte ? Il perd les sessions et clés partagées. Ses associations cessent. Aucun appareil ne pourra en autoriser d’autre.
               *[no] Retirer « { $target } » de votre compte ? Il perd les sessions et clés partagées. Ses associations cessent.
            }
    }
pair_approved_computer = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] Associer « { $target } » (clé { $key }) à cet ordinateur ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » l’a autorisé.
                        [unnamed] Associer « { $target } » (clé { $key }) à l’un de vos ordinateurs ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » l’a autorisé.
                       *[other] Associer « { $target } » (clé { $key }) à { $computer } ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » l’a autorisé.
                    }
               *[other] Associer « { $target } » (clé { $key }) à « { $local_computer } » ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » l’a autorisé.
            }
       *[this_computer] { $computer ->
                [here] Associer « { $target } » (clé { $key }) à cet ordinateur ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » l’a autorisé.
                [unnamed] Associer « { $target } » (clé { $key }) à l’un de vos ordinateurs ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » l’a autorisé.
               *[other] Associer « { $target } » (clé { $key }) à { $computer } ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » l’a autorisé.
            }
    }
pair_computer = { $access ->
        [add_devices] { $computer ->
                [here] Associer cet ordinateur à « { $target } » (clé { $key }) ? « { $target } » pourra alors ajouter vos téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés ici, et donner des confirmations.
                [unnamed] Associer l’un de vos ordinateurs à « { $target } » (clé { $key }) ? « { $target } » pourra alors ajouter vos téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés sur l’ordinateur qui fait la demande, et donner des confirmations.
               *[other] Associer { $computer } à « { $target } » (clé { $key }) ? « { $target } » pourra alors ajouter vos téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés sur { $computer }, et donner des confirmations.
            }
        [add_devices_and_computers] { $computer ->
                [here] Associer cet ordinateur à « { $target } » (clé { $key }) ? « { $target } » pourra alors ajouter des ordinateurs, qui partageront comme « { $target } ». « { $target } » pourra aussi ajouter des téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés ici, et donner des confirmations.
                [unnamed] Associer l’un de vos ordinateurs à « { $target } » (clé { $key }) ? « { $target } » pourra alors ajouter des ordinateurs, qui partageront comme « { $target } ». « { $target } » pourra aussi ajouter des téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés sur l’ordinateur qui fait la demande, et donner des confirmations.
               *[other] Associer { $computer } à « { $target } » (clé { $key }) ? « { $target } » pourra alors ajouter des ordinateurs, qui partageront comme « { $target } ». « { $target } » pourra aussi ajouter des téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés sur { $computer }, et donner des confirmations.
            }
        [add_computers] { $computer ->
                [here] Associer cet ordinateur à « { $target } » (clé { $key }) ? « { $target } » pourra alors ajouter d’autres ordinateurs ici. Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
                [unnamed] Associer l’un de vos ordinateurs à « { $target } » (clé { $key }) ? « { $target } » pourra alors ajouter d’autres ordinateurs à l’ordinateur qui fait la demande. Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
               *[other] Associer { $computer } à « { $target } » (clé { $key }) ? « { $target } » pourra alors ajouter d’autres ordinateurs à { $computer }. Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
            }
        [alfonso_and_add_computers] { $answers ->
                [missing] { $computer ->
                        [here] Associer cet ordinateur et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ». « { $target } » pourra ajouter ici d’autres ordinateurs, qui partageront comme « { $target } ».
                        [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ». « { $target } » pourra ajouter à l’ordinateur qui fait la demande d’autres ordinateurs, qui partageront comme « { $target } ».
                       *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ». « { $target } » pourra ajouter à { $computer } d’autres ordinateurs, qui partageront comme « { $target } ».
                    }
                [yes] { $computer ->
                        [here] Associer cet ordinateur et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation. « { $target } » pourra ajouter ici d’autres ordinateurs, qui partageront comme « { $target } ».
                        [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation. « { $target } » pourra ajouter à l’ordinateur qui fait la demande d’autres ordinateurs, qui partageront comme « { $target } ».
                       *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation. « { $target } » pourra ajouter à { $computer } d’autres ordinateurs, qui partageront comme « { $target } ».
                    }
               *[no] { $computer ->
                        [here] Associer cet ordinateur et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ». « { $target } » pourra ajouter ici d’autres ordinateurs, qui partageront comme « { $target } ».
                        [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ». « { $target } » pourra ajouter à l’ordinateur qui fait la demande d’autres ordinateurs, qui partageront comme « { $target } ».
                       *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ». « { $target } » pourra ajouter à { $computer } d’autres ordinateurs, qui partageront comme « { $target } ».
                    }
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] Associer cet ordinateur et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ».
                        [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ».
                       *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ».
                    }
                [yes] { $computer ->
                        [here] Associer cet ordinateur et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation.
                        [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation.
                       *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation.
                    }
               *[no] { $computer ->
                        [here] Associer cet ordinateur et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ».
                        [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ».
                       *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) ? Alfonso pourra alors utiliser « { $target } ».
                    }
            }
       *[pair_only] { $computer ->
                [here] Associer cet ordinateur à « { $target } » (clé { $key }) ?
                [unnamed] Associer l’un de vos ordinateurs à « { $target } » (clé { $key }) ?
               *[other] Associer { $computer } à « { $target } » (clé { $key }) ?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] L’ordinateur « { $target } » sera alors aussi associé à vos autres ordinateurs. Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
                [1] L’ordinateur « { $target } » sera alors aussi associé à votre autre ordinateur. Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
                [many] L’ordinateur « { $target } » sera alors aussi associé à vos { $others } d’autres ordinateurs. Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
               *[other] L’ordinateur « { $target } » sera alors aussi associé à vos { $others } autres ordinateurs. Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
            }
       *[none] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
    }
pair_computer_replacing = { $access ->
        [add_devices] { $computer ->
                [here] Dissocier « { $old } » et associer « { $target } » (clé { $key }) ? Il peut ajouter vos téléphones et Alfonso, qui pourront ici utiliser sessions et clés et confirmer.
                [unnamed] Associer l’un de vos ordinateurs à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? « { $target } » pourra alors ajouter vos téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés sur l’ordinateur qui fait la demande, et donner des confirmations.
               *[other] Associer { $computer } à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? « { $target } » pourra alors ajouter vos téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés sur { $computer }, et donner des confirmations.
            }
        [add_computers] { $computer ->
                [here] Dissocier « { $old } » et associer « { $target } » (clé { $key }) ? Il peut ajouter ici des ordinateurs qui partageront comme ceux que vous associez à la main.
                [unnamed] Associer l’un de vos ordinateurs à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? « { $target } » pourra alors ajouter d’autres ordinateurs à l’ordinateur qui fait la demande. Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
               *[other] Associer { $computer } à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? « { $target } » pourra alors ajouter d’autres ordinateurs à { $computer }. Ces ordinateurs partageront comme les ordinateurs que vous associez à la main.
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] Associer cet ordinateur et Alfonso à « { $target } » (clé { $key }) au lieu de « { $old } » ? Alfonso pourra alors utiliser « { $target } ».
                        [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } ».
                       *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } ».
                    }
                [yes] { $computer ->
                        [here] Associer cet ordinateur et Alfonso à « { $target } » (clé { $key }) au lieu de « { $old } » ? Alfonso peut utiliser « { $target } » et répondre à ses demandes d’accord.
                        [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation.
                       *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation.
                    }
               *[no] { $computer ->
                        [here] Associer cet ordinateur et Alfonso à « { $target } » (clé { $key }) au lieu de « { $old } » ? Alfonso pourra alors utiliser « { $target } ».
                        [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } ».
                       *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } ».
                    }
            }
       *[pair_only] { $computer ->
                [here] Associer cet ordinateur à « { $target } » (clé { $key }) et le dissocier de « { $old } » ?
                [unnamed] Associer l’un de vos ordinateurs à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ?
               *[other] Associer { $computer } à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] « { $target } » sera aussi associé à vos autres ordinateurs.
                [1] « { $target } » sera aussi associé à votre autre ordinateur.
                [many] « { $target } » sera aussi associé à vos autres ordinateurs ({ $others } au total).
               *[other] « { $target } » sera aussi associé à vos { $others } autres ordinateurs.
            } { $computer ->
                [here] Les deux à associer doivent afficher { $digits }.
                [unnamed] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
               *[other] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
            }
       *[none] { $computer ->
                [here] { $access ->
                        [add_devices] Les deux doivent afficher { $digits }.
                        [add_computers] Les deux doivent afficher { $digits }.
                        [alfonso] { $answers ->
                                [missing] Confirmez seulement si les deux affichent { $digits }.
                                [yes] Les deux doivent afficher { $digits }.
                               *[no] Confirmez seulement si les deux affichent { $digits }.
                            }
                       *[pair_only] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
                    }
                [unnamed] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
               *[other] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
            }
    }
pair_computer_replacing_and_add_devices_and_computers = { $computer ->
        [here] Au lieu de « { $old } », associer « { $target } » (clé { $key }) ? Il peut ajouter ici : ordinateurs (même partage), téléphones et Alfonso (identifiants et confirmations). Si les deux affichent { $digits }.
        [unnamed] Associer l’un de vos ordinateurs à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? « { $target } » pourra alors ajouter des ordinateurs, qui partageront comme « { $target } ». « { $target } » pourra aussi ajouter des téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés sur l’ordinateur qui fait la demande, et donner des confirmations. Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
       *[other] Associer { $computer } à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? « { $target } » pourra alors ajouter des ordinateurs, qui partageront comme « { $target } ». « { $target } » pourra aussi ajouter des téléphones et Alfonso. Les téléphones et Alfonso pourront utiliser les sessions et les clés sur { $computer }, et donner des confirmations. Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
    }
pair_computer_replacing_with_alfonso_and_add_computers = { $answers ->
        [yes] { $computer ->
                [here] Dissocier « { $old } » et associer « { $target } » (clé { $key }) ? Il peut ajouter ici des ordinateurs (même partage). Alfonso peut l’utiliser et répondre à ses demandes.
                [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation. « { $target } » pourra ajouter à l’ordinateur qui fait la demande d’autres ordinateurs, qui partageront comme « { $target } ».
               *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } » et répondre à ses demandes de confirmation. « { $target } » pourra ajouter à { $computer } d’autres ordinateurs, qui partageront comme « { $target } ».
            }
       *[no] { $computer ->
                [here] Dissocier « { $old } » et associer « { $target } » (clé { $key }) ? Il pourra ajouter ici des ordinateurs partageant comme lui, et Alfonso pourra l’utiliser.
                [unnamed] Associer l’un de vos ordinateurs et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } ». « { $target } » pourra ajouter à l’ordinateur qui fait la demande d’autres ordinateurs, qui partageront comme « { $target } ».
               *[other] Associer { $computer } et Alfonso à « { $target } » (clé { $key }) et mettre fin à l’association avec « { $old } » ? Alfonso pourra alors utiliser « { $target } ». « { $target } » pourra ajouter à { $computer } d’autres ordinateurs, qui partageront comme « { $target } ».
            }
    } { $introduces ->
        [some] { $others ->
                [missing] L’ordinateur « { $target } » sera aussi associé à vos autres ordinateurs.
                [1] L’ordinateur « { $target } » sera aussi associé à votre autre ordinateur.
                [many] L’ordinateur « { $target } » sera aussi associé à vos autres ordinateurs ({ $others } au total).
               *[other] L’ordinateur « { $target } » sera aussi associé à vos { $others } autres ordinateurs.
            } { $computer ->
                [here] Les deux doivent afficher { $digits }.
                [unnamed] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
               *[other] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
            }
       *[none] { $computer ->
                [here] { $answers ->
                        [yes] Si les deux affichent { $digits }.
                       *[no] Seulement si les deux affichent { $digits }.
                    }
                [unnamed] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
               *[other] Confirmez seulement si les deux ordinateurs affichent le code { $digits }.
            }
    }
pair_device_with_computers = { $class ->
        [phone] { $targets ->
                [none] Donner au téléphone « { $device } » (clé { $key }) l’accès standard ? Cela ne vaudra sur aucun ordinateur, car aucun n’est disponible en ce moment.
               *[listed] { $computers ->
                        [missing] Donner au téléphone « { $device } » (clé { $key }) l’accès standard à vos ordinateurs ? Pour les sessions et les clés, il faudra encore une confirmation sur chaque ordinateur.
                       *[other] Donner au téléphone « { $device } » (clé { $key }) l’accès standard à ces ordinateurs : { $computers } ? Pour les sessions et les clés, il faudra encore une confirmation sur chaque ordinateur.
                    }
            }
       *[app] { $targets ->
                [none] Donner à l’application de bureau « { $device } » (clé { $key }) l’accès standard ? Cela ne vaudra sur aucun ordinateur, car aucun n’est disponible en ce moment.
               *[listed] { $computers ->
                        [missing] Donner à l’application de bureau « { $device } » (clé { $key }) l’accès standard à vos ordinateurs ? Pour les sessions et les clés, il faudra peut-être encore une confirmation sur chaque ordinateur.
                       *[other] Donner à l’application de bureau « { $device } » (clé { $key }) l’accès standard à ces ordinateurs : { $computers } ? Pour les sessions et les clés, il faudra peut-être encore une confirmation sur chaque ordinateur.
                    }
            }
    }
# Asked before pairing a phone or desktop app to one or more computers. Yes gives the named device standard access to them.
# $class: phone or desktop app. $key: its short fingerprint. $computers: every name in straight quotes; if two computers have the same name,
# each has its short key in brackets after it.
pair_device_with_listed_computers = { $class ->
        [phone] { $computers ->
                [one] Donner au téléphone « { $device } » (clé { $key }) l’accès standard à l’ordinateur { $computers } ? Pour les sessions et les clés, une confirmation y sera encore nécessaire.
               *[other] Donner au téléphone « { $device } » (clé { $key }) l’accès standard à ces ordinateurs : { $computers } ? Pour les sessions et les clés, il faudra encore une confirmation sur chaque ordinateur.
            }
       *[app] { $computers ->
                [one] Donner à l’application de bureau « { $device } » (clé { $key }) l’accès standard à l’ordinateur { $computers } ? Pour les sessions et les clés, une confirmation y sera peut-être encore nécessaire.
               *[other] Donner à l’application de bureau « { $device } » (clé { $key }) l’accès standard à ces ordinateurs : { $computers } ? Pour les sessions et les clés, il faudra peut-être encore une confirmation sur chaque ordinateur.
            }
    }

pair_introduced_computer = { $here ->
        [named] { $local_computer ->
                [missing] Associer cet ordinateur à « { $target } » (clé { $key }) ? L’ordinateur « { $introducer } » se porte garant de « { $target } ». « { $target } » partagera comme un ordinateur que vous associez à la main.
               *[other] Associer « { $local_computer } » à « { $target } » (clé { $key }) ? L’ordinateur « { $introducer } » se porte garant de « { $target } ». « { $target } » partagera comme un ordinateur que vous associez à la main.
            }
       *[this_computer] Associer cet ordinateur à « { $target } » (clé { $key }) ? L’ordinateur « { $introducer } » se porte garant de « { $target } ». « { $target } » partagera comme un ordinateur que vous associez à la main.
    }
pair_introduced_computer_with_alfonso = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] Associer « { $target } » (clé { $key }) à cet ordinateur ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » s’en porte garant.
                        [unnamed] Associer « { $target } » (clé { $key }) à l’un de vos ordinateurs ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » s’en porte garant.
                       *[other] Associer « { $target } » (clé { $key }) à { $computer } ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » s’en porte garant.
                    }
               *[other] Associer « { $target } » (clé { $key }) à « { $local_computer } » ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » s’en porte garant.
            }
       *[this_computer] { $computer ->
                [here] Associer « { $target } » (clé { $key }) à cet ordinateur ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » s’en porte garant.
                [unnamed] Associer « { $target } » (clé { $key }) à l’un de vos ordinateurs ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » s’en porte garant.
               *[other] Associer « { $target } » (clé { $key }) à { $computer } ? Le nouveau partage comme après association manuelle et peut inclure son appli Alfonso. « { $introducer } » s’en porte garant.
            }
    }
pair_qr_device = { $proof ->
        [verified] { $class ->
                [app] Associer « { $device } » (clé { $key }) en tant qu’application ?
                [sim] Associer « { $device } » (clé { $key }) en tant que téléphone simulé ?
               *[phone] Associer « { $device } » (clé { $key }) en tant que téléphone ?
            } Il a été vérifié que l’application est une version publiée.
        [waiting] { $class ->
                [app] Associer « { $device } » (clé { $key }) en tant qu’application ?
                [sim] Associer « { $device } » (clé { $key }) en tant que téléphone simulé ?
               *[phone] Associer « { $device } » (clé { $key }) en tant que téléphone ?
            } L’appareil ne peut rien approuver tant que la liste de clés de Google n’est pas chargée.
        [unlocked] { $class ->
                [app] Associer « { $device } » (clé { $key }) en tant qu’application ?
                [sim] Associer « { $device } » (clé { $key }) en tant que téléphone simulé ?
               *[phone] Associer « { $device } » (clé { $key }) en tant que téléphone ?
            } Le programme d’amorçage est déverrouillé, donc l’appareil ne peut rien approuver.
        [no_hardware] { $class ->
                [app] Associer « { $device } » (clé { $key }) en tant qu’application ?
                [sim] Associer « { $device } » (clé { $key }) en tant que téléphone simulé ?
               *[phone] Associer « { $device } » (clé { $key }) en tant que téléphone ?
            } Il n’y a pas de matériel sécurisé, donc l’appareil ne peut rien approuver.
        [other_app] { $class ->
                [app] Associer « { $device } » (clé { $key }) en tant qu’application ?
                [sim] Associer « { $device } » (clé { $key }) en tant que téléphone simulé ?
               *[phone] Associer « { $device } » (clé { $key }) en tant que téléphone ?
            } Ce n’est pas notre application, donc l’appareil ne peut rien approuver.
        [withdrawn] { $class ->
                [app] Associer « { $device } » (clé { $key }) en tant qu’application ?
                [sim] Associer « { $device } » (clé { $key }) en tant que téléphone simulé ?
               *[phone] Associer « { $device } » (clé { $key }) en tant que téléphone ?
            } La clé de l’appareil a été révoquée, donc l’appareil ne peut rien approuver.
        [not_proven] { $class ->
                [app] Associer « { $device } » (clé { $key }) en tant qu’application ?
                [sim] Associer « { $device } » (clé { $key }) en tant que téléphone simulé ?
               *[phone] Associer « { $device } » (clé { $key }) en tant que téléphone ?
            } Rien ne prouve que l’application est authentique, donc l’appareil ne peut rien approuver.
       *[none] { $class ->
                [app] Associer « { $device } » (clé { $key }) en tant qu’application ?
                [sim] Associer « { $device } » (clé { $key }) en tant que téléphone simulé ?
               *[phone] Associer « { $device } » (clé { $key }) en tant que téléphone ?
            }
    } { $access ->
        [group] { $group ->
                [missing] { $approves ->
                        [yes] { $computer ->
                                [here] L’appareil aura l’accès d’un groupe. L’appareil pourra alors utiliser les sessions et les clés ici, et donner des confirmations.
                                [unnamed] L’appareil aura l’accès d’un groupe. L’appareil pourra alors utiliser les sessions et les clés sur l’un de vos ordinateurs, et donner des confirmations.
                               *[other] L’appareil aura l’accès d’un groupe. L’appareil pourra alors utiliser les sessions et les clés sur { $computer }, et donner des confirmations.
                            }
                       *[no] L’appareil aura l’accès d’un groupe.
                    }
               *[other] { $approves ->
                        [yes] { $computer ->
                                [here] L’appareil aura l’accès du groupe « { $group } ». L’appareil pourra alors utiliser les sessions et les clés ici, et donner des confirmations.
                                [unnamed] L’appareil aura l’accès du groupe « { $group } ». L’appareil pourra alors utiliser les sessions et les clés sur l’un de vos ordinateurs, et donner des confirmations.
                               *[other] L’appareil aura l’accès du groupe « { $group } ». L’appareil pourra alors utiliser les sessions et les clés sur { $computer }, et donner des confirmations.
                            }
                       *[no] L’appareil aura l’accès du groupe « { $group } ».
                    }
            }
        [none] { $approves ->
                [yes] { $computer ->
                        [here] Aucune action ne sera partagée avec l’appareil. L’appareil pourra alors utiliser les sessions et les clés ici, et donner des confirmations.
                        [unnamed] Aucune action ne sera partagée avec l’appareil. L’appareil pourra alors utiliser les sessions et les clés sur l’un de vos ordinateurs, et donner des confirmations.
                       *[other] Aucune action ne sera partagée avec l’appareil. L’appareil pourra alors utiliser les sessions et les clés sur { $computer }, et donner des confirmations.
                    }
               *[no] Aucune action ne sera partagée avec l’appareil.
            }
       *[declared] { $approves ->
                [yes] { $computer ->
                        [here] L’appareil aura l’accès standard. L’appareil pourra alors utiliser les sessions et les clés ici, et donner des confirmations.
                        [unnamed] L’appareil aura l’accès standard. L’appareil pourra alors utiliser les sessions et les clés sur l’un de vos ordinateurs, et donner des confirmations.
                       *[other] L’appareil aura l’accès standard. L’appareil pourra alors utiliser les sessions et les clés sur { $computer }, et donner des confirmations.
                    }
               *[no] L’appareil aura l’accès standard.
            }
    }
record_phone_release_build = { $verification ->
        [waiting] { $computer ->
                [here] Considérer que « { $phone } » (clé { $key }) utilise une version publiée d’Alfonso ? Dès que la liste de Google avec les clés révoquées sera chargée, et pas avant, le téléphone pourra utiliser les sessions et les clés ici, et donner des confirmations.
                [unnamed] Considérer que « { $phone } » (clé { $key }) utilise une version publiée d’Alfonso ? Dès que la liste de Google avec les clés révoquées sera chargée, et pas avant, le téléphone pourra utiliser les sessions et les clés sur l’un de vos ordinateurs, et donner des confirmations.
               *[other] Considérer que « { $phone } » (clé { $key }) utilise une version publiée d’Alfonso ? Dès que la liste de Google avec les clés révoquées sera chargée, et pas avant, le téléphone pourra utiliser les sessions et les clés sur { $computer }, et donner des confirmations.
            }
       *[verified] { $computer ->
                [here] Considérer que « { $phone } » (clé { $key }) utilise une version publiée et vérifiée d’Alfonso ? Le téléphone pourra alors utiliser les sessions et les clés ici, et donner des confirmations.
                [unnamed] Considérer que « { $phone } » (clé { $key }) utilise une version publiée et vérifiée d’Alfonso ? Le téléphone pourra alors utiliser les sessions et les clés sur l’un de vos ordinateurs, et donner des confirmations.
               *[other] Considérer que « { $phone } » (clé { $key }) utilise une version publiée et vérifiée d’Alfonso ? Le téléphone pourra alors utiliser les sessions et les clés sur { $computer }, et donner des confirmations.
            }
    }
remove_account_device = Retirer « { $device } » ({ $platform }) de votre compte ?
restore_device_access = { $shows_count ->
        [yes] { $count ->
                [missing] { $computer ->
                        [here] Rendre à « { $device } » tout ce qui a été désactivé ici ?
                        [unnamed] Rendre à « { $device } » tout ce qui a été désactivé sur l’un de vos ordinateurs ?
                       *[other] Rendre à « { $device } » tout ce qui a été désactivé sur { $computer } ?
                    }
                [one] { $computer ->
                        [here] Rendre à « { $device } » tout ce qui a été désactivé ici ({ $count } action) ?
                        [unnamed] Rendre à « { $device } » tout ce qui a été désactivé sur l’un de vos ordinateurs ({ $count } action) ?
                       *[other] Rendre à « { $device } » tout ce qui a été désactivé sur { $computer } ({ $count } action) ?
                    }
                [many] { $computer ->
                        [here] Rendre à « { $device } » tout ce qui a été désactivé ici ({ $count } d’actions) ?
                        [unnamed] Rendre à « { $device } » tout ce qui a été désactivé sur l’un de vos ordinateurs ({ $count } d’actions) ?
                       *[other] Rendre à « { $device } » tout ce qui a été désactivé sur { $computer } ({ $count } d’actions) ?
                    }
               *[other] { $computer ->
                        [here] Rendre à « { $device } » tout ce qui a été désactivé ici ({ $count } actions) ?
                        [unnamed] Rendre à « { $device } » tout ce qui a été désactivé sur l’un de vos ordinateurs ({ $count } actions) ?
                       *[other] Rendre à « { $device } » tout ce qui a été désactivé sur { $computer } ({ $count } actions) ?
                    }
            }
       *[no] { $computer ->
                [here] Rendre à « { $device } » tout ce qui a été désactivé ici ?
                [unnamed] Rendre à « { $device } » tout ce qui a été désactivé sur l’un de vos ordinateurs ?
               *[other] Rendre à « { $device } » tout ce qui a été désactivé sur { $computer } ?
            }
    }
review_pair_device_with_computers = { $class ->
        [phone] { $count ->
                [one] Donner au téléphone « { $device } » (clé { $key }) l’accès standard à { $count } ordinateur ? Pour les sessions et les clés, il faudra encore une confirmation sur chaque ordinateur.
                [many] Donner au téléphone « { $device } » (clé { $key }) l’accès standard à { $count } d’ordinateurs ? Pour les sessions et les clés, il faudra encore une confirmation sur chaque ordinateur.
               *[other] Donner au téléphone « { $device } » (clé { $key }) l’accès standard à { $count } ordinateurs ? Pour les sessions et les clés, il faudra encore une confirmation sur chaque ordinateur.
            }
       *[app] { $count ->
                [one] Donner à l’application de bureau « { $device } » (clé { $key }) l’accès standard à { $count } ordinateur ? Pour les sessions et les clés, il faudra peut-être encore une confirmation sur chaque ordinateur.
                [many] Donner à l’application de bureau « { $device } » (clé { $key }) l’accès standard à { $count } d’ordinateurs ? Pour les sessions et les clés, il faudra peut-être encore une confirmation sur chaque ordinateur.
               *[other] Donner à l’application de bureau « { $device } » (clé { $key }) l’accès standard à { $count } ordinateurs ? Pour les sessions et les clés, il faudra peut-être encore une confirmation sur chaque ordinateur.
            }
    }
set_device_class = { $class ->
        [phone] Définir « { $device } » comme téléphone ?
        [sim] Définir « { $device } » comme téléphone simulé ?
        [app] Définir « { $device } » comme application ?
       *[computer] Définir « { $device } » comme ordinateur ?
    }
set_local_approval_key = { $change ->
        [replace] { $computer ->
                [here] Remplacer la clé d’approbation qu’Alfonso utilise pour approuver les demandes de cet ordinateur ?
                [unnamed] Remplacer la clé d’approbation qu’Alfonso utilise pour approuver les demandes de l’un de vos ordinateurs ?
               *[other] Remplacer la clé d’approbation qu’Alfonso utilise pour approuver les demandes de { $computer } ?
            }
       *[register] { $computer ->
                [here] Autoriser Alfonso à utiliser une nouvelle clé d’approbation pour approuver les demandes de cet ordinateur ?
                [unnamed] Autoriser Alfonso à utiliser une nouvelle clé d’approbation pour approuver les demandes de l’un de vos ordinateurs ?
               *[other] Autoriser Alfonso à utiliser une nouvelle clé d’approbation pour approuver les demandes de { $computer } ?
            }
    }
set_local_approval_key_on_computers = { $computer ->
        [here] Autoriser Alfonso à utiliser une nouvelle clé d’approbation ? Ce que vous autorisez avec cette clé peut aussi valoir sur vos autres ordinateurs. Vous pouvez désactiver cela sur chacun d’eux.
        [unnamed] Autoriser Alfonso à utiliser une nouvelle clé d’approbation sur l’un de vos ordinateurs ? Ce que vous autorisez avec cette clé peut aussi valoir sur vos autres ordinateurs. Vous pouvez désactiver cela sur chacun d’eux.
       *[other] Autoriser Alfonso à utiliser une nouvelle clé d’approbation sur { $computer } ? Ce que vous autorisez avec cette clé peut aussi valoir sur vos autres ordinateurs. Vous pouvez désactiver cela sur chacun d’eux.
    }
show_add_computer_code = { $computer ->
        [here] Afficher le code qui permet d’ajouter cet ordinateur à un compte ?
        [unnamed] Afficher le code qui permet d’ajouter l’ordinateur qui demande votre accord à un compte ?
       *[other] Afficher le code qui permet d’ajouter { $computer } à un compte ?
    }
start_as_new_computer = { $computer ->
        [here] Donner à cet ordinateur une nouvelle identité dans « { -connected-devices } » ? Toutes ses associations prendront fin.
        [unnamed] Donner à l’un de vos ordinateurs une nouvelle identité dans « { -connected-devices } » ? Toutes ses associations prendront fin.
       *[other] Donner à { $computer } une nouvelle identité dans « { -connected-devices } » ? Toutes ses associations prendront fin.
    }
use_shared_permissions_before_sync = { $computer ->
        [here] Utiliser à nouveau ici les autorisations pour tous vos ordinateurs ? Les autorisations que vous avez révoquées entre-temps sur un autre ordinateur seraient à nouveau valables ici, jusqu’à ce que cet autre ordinateur soit allumé.
        [unnamed] Utiliser à nouveau sur l’un de vos ordinateurs les autorisations pour tous vos ordinateurs ? Les autorisations que vous avez révoquées entre-temps sur un autre ordinateur seraient à nouveau valables sur l’ordinateur qui fait la demande, jusqu’à ce que l’autre ordinateur soit allumé.
       *[other] Utiliser à nouveau sur { $computer } les autorisations pour tous vos ordinateurs ? Les autorisations que vous avez révoquées entre-temps sur un autre ordinateur seraient à nouveau valables sur { $computer }, jusqu’à ce que l’autre ordinateur soit allumé.
    }
