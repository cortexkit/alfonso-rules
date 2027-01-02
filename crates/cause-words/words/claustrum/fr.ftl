account_changed = La nouvelle session concerne un autre compte, une autre organisation, un autre espace de travail ou une autre personne.
    .help = Regardez laquelle vous voulez garder. Rien n’a été remplacé.
account_deletion_requested = Quelqu’un a demandé la suppression de votre compte.
    .help = Si ce n’était pas vous, annulez la demande maintenant.
account_device_requested = Un nouvel appareil veut rejoindre votre compte.
    .help = Si vous ne le reconnaissez pas, arrêtez la demande.
account_link_requested = Quelqu’un a demandé à lier un autre compte au vôtre.
    .help = Si ce n’était pas vous, arrêtez la demande.
account_password_missing = { $computer ->
        [here] Votre compte utilisateur sur cet ordinateur n’a pas de mot de passe, donc le coffre ne peut pas vérifier que c’est vous.
        [unnamed] Votre compte utilisateur sur l’ordinateur n’a pas de mot de passe, donc le coffre ne peut pas vérifier que c’est vous.
       *[other] Votre compte utilisateur sur { $computer } n’a pas de mot de passe, donc le coffre ne peut pas vérifier que c’est vous.
    }
    .help = Donnez-lui un mot de passe, puis réessayez.
account_removal_requested = Quelqu’un a demandé à retirer un appareil de votre compte.
    .help = Si ce n’était pas vous, arrêtez la demande.
approval_declined = Vous avez refusé la confirmation.
approval_unavailable = Le coffre n’a pas pu obtenir de confirmation.
    .help = Vérifiez si la modification a été faite avant de réessayer.
bus_unreachable = Vos ordinateurs ne peuvent pas échanger leurs modifications en ce moment.
    .help = Les modifications mettront peut-être plus de temps à arriver sur vos autres ordinateurs.
claude_ended = Une session Claude n’est plus valable.
    .help = Reconnectez-vous pour continuer à l’utiliser.
claude_ending = Une session Claude va bientôt expirer.
    .help = Reconnectez-vous pour continuer à l’utiliser.
connected_devices_update_needed = { $computer ->
        [here] Les autorisations valables sur tous vos ordinateurs sont suspendues, car la version de « { -connected-devices } » sur cet ordinateur est trop ancienne.
        [unnamed] Les autorisations valables sur tous vos ordinateurs sont suspendues, car la version de « { -connected-devices } » sur l’ordinateur concerné est trop ancienne.
       *[other] Les autorisations valables sur tous vos ordinateurs sont suspendues, car la version de « { -connected-devices } » sur { $computer } est trop ancienne.
    }
    .help = { $computer ->
        [here] Mettez CortexKit à jour sur cet ordinateur.
        [unnamed] Mettez CortexKit à jour sur l’ordinateur concerné.
       *[other] Mettez CortexKit à jour sur { $computer }.
    }
earlier_recovery_key = Une ancienne clé de récupération est de nouveau utilisée.
    .help = Vérifiez quelle clé de récupération ouvre ce coffre. Une clé plus récente ne fonctionne peut-être plus.
empty_vault_key_missing = La clé de ce coffre est introuvable.
    .help = Vous n’avez rien enregistré dans ce coffre. Recommencez avec un nouveau coffre.
grant_revocations_pending = « { -credential-vault } » vérifie les autorisations révoquées pendant qu’il était arrêté.
    .help = Certaines autorisations déjà accordées doivent attendre. Si cela continue, laissez CortexKit se vérifier lui-même.
key_file_missing = Le fichier de clé du coffre est introuvable ou n’ouvre pas ce coffre.
    .help = Remettez le fichier de clé d’origine à sa place.
key_file_recoverable = Le fichier de clé du coffre est introuvable ou n’ouvre pas ce coffre.
    .help = Remettez le fichier de clé d’origine à sa place ou utilisez votre clé de récupération.
key_missing_recoverable = { $computer ->
        [here] Cet ordinateur ne trouve aucune clé qui ouvre le coffre.
        [unnamed] Un ordinateur ne trouve aucune clé qui ouvre le coffre.
       *[other] { $computer } ne trouve aucune clé qui ouvre le coffre.
    }
    .help = Ouvrez le coffre avec votre clé de récupération.
key_missing_without_recovery = { $computer ->
        [here] Cet ordinateur ne peut pas ouvrir le coffre, et il n’y a pas de clé de récupération.
        [unnamed] Un ordinateur ne peut pas ouvrir le coffre, et il n’y a pas de clé de récupération.
       *[other] { $computer } ne peut pas ouvrir le coffre, et il n’y a pas de clé de récupération.
    }
    .help = Sans la clé d’origine, il est impossible d’ouvrir ce qui y est enregistré.
key_name_not_current = L’information qui aide le coffre à retrouver sa propre clé n’est pas à jour.
    .help = Redémarrez « { -credential-vault } ». Si cela continue, redémarrez l’ordinateur.
key_name_unreadable = Le coffre ne peut pas vérifier l’information qui l’aide à retrouver sa propre clé.
    .help = Ne la supprimez pas. Laissez CortexKit se vérifier lui-même pour savoir quoi faire.
key_source_not_this_computer = { $computer ->
        [here] L’information qui indique où la clé du coffre est conservée ne correspond pas à cet ordinateur.
        [unnamed] L’information qui indique où la clé du coffre est conservée ne correspond pas à l’ordinateur.
       *[other] L’information qui indique où la clé du coffre est conservée ne correspond pas à { $computer }.
    }
    .help = Ne la supprimez pas. Regardez l’état de la clé du coffre pour connaître l’étape suivante.
key_source_unreadable = Le coffre ne peut pas lire l’information qui indique où sa clé est conservée.
    .help = Envoyez un rapport de diagnostic pour que cela puisse être réparé.
key_store_unavailable = { $computer ->
        [here] Le trousseau de mots de passe de cet ordinateur est verrouillé ou ne répond pas.
        [unnamed] Le trousseau de mots de passe d’un ordinateur est verrouillé ou ne répond pas.
       *[other] Le trousseau de mots de passe de { $computer } est verrouillé ou ne répond pas.
    }
    .help = Déverrouillez-le pour que le coffre puisse lire sa clé.
restore_no_recovery_key = Le coffre de cette sauvegarde n’a jamais eu de clé de récupération. Personne ne peut donc en ouvrir la copie. Vos autres données peuvent quand même être restaurées.
    .help = Reconnectez-vous sur cet ordinateur, puis enregistrez de nouveau vos clés et vos mots de passe.
needs_recovery_key = Le coffre a besoin de la clé de récupération de cette sauvegarde.
    .help = Saisissez la clé de récupération que vous aviez quand la sauvegarde a été faite.
needs_sign_in = Il y a un problème avec une clé ou une session enregistrée.
    .help = Regardez quelle clé remplacer ou à quel compte vous reconnecter.
password_needed = Le coffre a besoin de son mot de passe.
    .help = Saisissez le mot de passe du coffre, pas celui d’un fichier de récupération.
recovery_busy = Le coffre est occupé par une autre récupération.
    .help = Attendez qu’elle soit terminée.
recovery_change_unfinished = Le changement de clé de récupération n’est pas terminé.
    .help = Vérifiez la clé de récupération avant de compter dessus.
recovery_file_invalid = Le coffre ne peut pas lire ce fichier de récupération.
    .help = Choisissez le fichier de récupération d’origine.
recovery_input_invalid = Le coffre n’a pas pu ouvrir les données de récupération.
    .help = Vérifiez vos mots de récupération, le mot de passe du fichier ou la clé d’accès. Le fichier a peut-être aussi été modifié.
recovery_key_absent = Ce coffre n’a pas de clé de récupération.
    .help = Créez-en une avant d’avoir à restaurer le coffre.
recovery_key_changed = { $computer ->
        [here] La clé de récupération a changé sur cet ordinateur pendant que la demande était ouverte.
        [unnamed] La clé de récupération a changé sur l’ordinateur pendant que la demande était ouverte.
       *[other] La clé de récupération a changé sur { $computer } pendant que la demande était ouverte.
    }
    .help = Regardez l’état du coffre pour voir quelle clé de récupération est conservée maintenant.
recovery_key_differs_from_fleet = { $computer ->
        [here] La clé de récupération de cet ordinateur est différente de celle de vos autres ordinateurs.
        [unnamed] La clé de récupération de l’un de vos ordinateurs est différente de celle des autres.
       *[other] La clé de récupération sur { $computer } est différente de celle de vos autres ordinateurs.
    }
    .help = Utilisez la même clé de récupération sur tous. Vos sauvegardes dans le cloud ont peut-être encore besoin de celle que vous remplacez.
recovery_key_earlier = Les sessions et les clés de cette sauvegarde ne s’ouvrent qu’avec une clé de récupération que vous aviez auparavant.
    .help = { $needs_key_id ->
        [missing] Saisissez aussi les mots de récupération d’une clé de récupération que vous aviez auparavant. Une mauvaise clé ne change rien, et vous pouvez en saisir une autre.
       *[other] Saisissez aussi les mots de récupération d’une clé de récupération que vous aviez auparavant. Si vous avez noté les identifiants de vos clés, cherchez { $needs_key_id }. Une mauvaise clé ne change rien, et vous pouvez en saisir une autre.
    }
recovery_key_elsewhere = Un autre ordinateur a une clé de récupération que ce coffre n’utilise pas encore.
    .help = { $computer ->
        [here] Utilisez la même clé de récupération ici.
        [unnamed] Utilisez la même clé de récupération pour ce coffre.
       *[other] Utilisez la même clé de récupération sur { $computer }.
    }
recovery_key_exists = { $computer ->
        [here] Cet ordinateur a déjà une autre clé de récupération.
        [unnamed] L’ordinateur a déjà une autre clé de récupération.
       *[other] { $computer } a déjà une autre clé de récupération.
    }
    .help = Ne la remplacez que si vous le voulez vraiment. Vos sauvegardes dans le cloud en ont peut-être encore besoin.
recovery_key_unreadable = Le coffre ne peut pas lire sa clé de récupération enregistrée.
    .help = Vérifiez la clé de récupération avant de compter dessus.
recovery_key_wrong = Cette clé de récupération n’ouvre pas la sauvegarde.
    .help = Saisissez celle que vous aviez quand cette sauvegarde a été faite. Elle est peut-être plus ancienne que celle que vous utilisez maintenant.
recovery_lock_mismatch = { $computer ->
        [here] Les informations enregistrées dans votre sauvegarde dans le cloud ne correspondent pas à la clé de récupération qui y est indiquée. Cet ordinateur ne peut donc pas utiliser cette clé. Rien ne change sur cet ordinateur.
        [unnamed] Les informations enregistrées dans votre sauvegarde dans le cloud ne correspondent pas à la clé de récupération qui y est indiquée. L’autre ordinateur ne peut donc pas utiliser cette clé. Rien ne change sur l’autre ordinateur.
       *[other] Les informations enregistrées dans votre sauvegarde dans le cloud ne correspondent pas à la clé de récupération qui y est indiquée. Cette clé ne peut donc pas être utilisée sur { $computer }. Rien ne change sur cet ordinateur.
    }
    .help = Si le problème persiste, vérifiez si votre sauvegarde contient un ordinateur que vous ne reconnaissez pas.
recovery_lock_needs_person = { $computer ->
        [here] La clé de récupération de votre compte n’ouvre pas encore les sessions et les clés sauvegardées dans le cloud pour cet ordinateur.
        [unnamed] La clé de récupération de votre compte n’ouvre pas encore les sessions et les clés sauvegardées dans le cloud pour l’autre ordinateur.
       *[other] La clé de récupération de votre compte n’ouvre pas encore les sessions et les clés sauvegardées dans le cloud pour { $computer }.
    }
    .help = Si cette clé de récupération est la vôtre, demandez au coffre de l’accepter et confirmez que c’est vous. Vous n’avez pas besoin de vos mots de récupération pour cela.
recovery_lock_wrong_entry = { $own_words ->
        [open] Les informations enregistrées pour votre clé de récupération dans la sauvegarde dans le cloud ne vous appartiennent pas. Quelqu’un contrôle peut-être l’un de vos ordinateurs. { $computer ->
                [here] Vos 24 mots permettent toujours d’ouvrir la sauvegarde de cet ordinateur.
                [unnamed] Vos 24 mots permettent toujours d’ouvrir la sauvegarde de l’autre ordinateur.
               *[other] Vos 24 mots permettent toujours d’ouvrir la sauvegarde de { $computer }.
            }
        [missing] Les informations enregistrées pour votre clé de récupération dans la sauvegarde dans le cloud ne vous appartiennent pas. Quelqu’un contrôle peut-être l’un de vos ordinateurs.
       *[other] Les informations enregistrées pour votre clé de récupération dans la sauvegarde dans le cloud ne vous appartiennent pas. Quelqu’un contrôle peut-être l’un de vos ordinateurs.
    }
    .help = Vérifiez les ordinateurs de votre sauvegarde et retirez ceux que vous ne connaissez pas.
recovery_write_failed = Le coffre n’a pas pu finir de vérifier ou d’enregistrer ses données de récupération.
    .help = Vérifiez l’espace disque et les droits d’accès au dossier, puis redémarrez « { -credential-vault } ».
renewal_delayed = Le renouvellement d’une session prend trop de temps.
    .help = Redémarrez « { -credential-vault } » pour savoir si vous devez vous reconnecter.
renewal_failing = Depuis plus d’un jour, le coffre n’arrive pas à renouveler une session.
    .help = Si elle ne fonctionne plus, reconnectez-vous.
renewal_interrupted = « { -credential-vault } » s’est arrêté pendant le renouvellement d’une session.
    .help = Reconnectez-vous. Le service a peut-être déjà remplacé l’ancienne session.
restore_chat_key_conflict = { $count ->
        [0] Certaines anciennes discussions ne s’ouvriront peut-être pas, car certaines de leurs clés n’ont pas pu être reprises de la sauvegarde.
        [1] Certaines anciennes discussions ne s’ouvriront peut-être pas, car une de leurs clés n’a pas pu être reprise de la sauvegarde.
       *[other] Certaines anciennes discussions ne s’ouvriront peut-être pas, car { $count } de leurs clés n’ont pas pu être reprises de la sauvegarde.
    }
    .help = Gardez la sauvegarde. Ce qui manque n’existe peut-être nulle part ailleurs.
restore_earlier_recovery_key = Les sessions et les clés de cette sauvegarde n’ont pas été restaurées, car elles ne s’ouvrent qu’avec une clé de récupération que vous aviez auparavant.
    .help = { $needs_key_id ->
        [missing] Restaurez de nouveau cette sauvegarde et saisissez aussi les mots de récupération d’une clé de récupération que vous aviez auparavant.
       *[other] Restaurez de nouveau cette sauvegarde et saisissez aussi les mots de récupération d’une clé de récupération que vous aviez auparavant. Si vous avez noté les identifiants de vos clés, cherchez { $needs_key_id }.
    }
restore_not_accepted = { $count ->
        [0] Le coffre n’a pas pu reprendre des éléments enregistrés de la sauvegarde.
        [1] Le coffre n’a pas pu reprendre un élément enregistré de la sauvegarde.
        [many] Le coffre n’a pas pu reprendre { $count } d’éléments enregistrés de la sauvegarde.
       *[other] Le coffre n’a pas pu reprendre { $count } éléments enregistrés de la sauvegarde.
    }
    .help = Gardez la sauvegarde. Si un service ne fonctionne plus, vérifiez ses réglages ou demandez de l’aide sur cortexkit.io/support.
restore_sign_in_again = { $count ->
        [0] Par sécurité, des sessions de la sauvegarde n’ont pas été reprises, car elles ont peut-être pris fin ou changé depuis.
        [1] Par sécurité, une session de la sauvegarde n’a pas été reprise, car elle a peut-être pris fin ou changé depuis.
        [many] Par sécurité, { $count } de sessions de la sauvegarde n’ont pas été reprises, car elles ont peut-être pris fin ou changé depuis.
       *[other] Par sécurité, { $count } sessions de la sauvegarde n’ont pas été reprises, car elles ont peut-être pris fin ou changé depuis.
    }
    .help = Regardez quels services manquent parmi vos sessions et vos clés, puis reconnectez-vous à ces services.
restore_unreadable = { $count ->
        [0] Le coffre n’a pas pu lire certains éléments enregistrés dans la sauvegarde. Il les a laissés de côté et a continué avec les autres.
        [1] Le coffre n’a pas pu lire un élément enregistré dans la sauvegarde. Il l’a laissé de côté et a continué avec les autres.
        [many] Le coffre n’a pas pu lire { $count } d’éléments enregistrés dans la sauvegarde. Il les a laissés de côté et a continué avec les autres.
       *[other] Le coffre n’a pas pu lire { $count } éléments enregistrés dans la sauvegarde. Il les a laissés de côté et a continué avec les autres.
    }
    .help = Gardez la sauvegarde. S’il manque quelque chose dont vous avez besoin, demandez de l’aide sur cortexkit.io/support.
saved_account_unknown = Le coffre ne sait pas à quel compte appartient la session enregistrée.
    .help = Vérifiez avant de la remplacer. Rien n’a été remplacé.
saved_item_unreadable = Le coffre ne peut pas lire un élément enregistré.
    .help = Regardez quel élément il faut remplacer.
secret_key_placeholder = Cela ressemble plus à un texte d’exemple qu’à une clé.
    .help = Collez la clé fournie par le service.
secret_key_too_short = Cette clé est trop courte.
    .help = Collez la clé complète fournie par le service.
secret_key_unsendable = La clé contient un caractère qui ne peut pas être envoyé au service.
    .help = Copiez à nouveau la clé et vérifiez qu’il n’y a pas de caractères en trop.
shared_login_update_needed = { $computer ->
        [here] Des sessions partagées manquent ici ou ne sont pas à jour.
        [unnamed] Des sessions partagées manquent sur un ordinateur ou n’y sont pas à jour.
       *[other] Des sessions partagées manquent sur { $computer } ou ne sont pas à jour.
    }
    .help = { $computer ->
        [here] Mettez CortexKit à jour sur cet ordinateur.
        [unnamed] Mettez CortexKit à jour sur l’ordinateur.
       *[other] Mettez CortexKit à jour sur { $computer }.
    }
store_damaged = Les données du coffre sont endommagées.
    .help = Envoyez un rapport de diagnostic avant de changer quoi que ce soit. Une clé de récupération ne peut pas réparer des données endommagées.
store_newer = Ces données ont été enregistrées par une version plus récente de « { -credential-vault } ».
    .help = Mettez CortexKit à jour pour les ouvrir.
store_not_private = { $computer ->
        [here] D’autres comptes de cet ordinateur ont accès à certains fichiers du coffre.
        [unnamed] D’autres comptes de l’ordinateur ont accès à certains fichiers du coffre.
       *[other] D’autres comptes de { $computer } ont accès à certains fichiers du coffre.
    }
    .help = Faites en sorte que seul votre propre compte utilisateur puisse ouvrir le dossier du coffre et ses fichiers.
store_unreadable = Le coffre ne peut pas lire ses données.
    .help = Vérifiez que le disque n’est pas plein, puis redémarrez « { -credential-vault } ».
sync_failed = Les clés enregistrées ne se synchronisent pas avec un autre ordinateur.
    .help = Regardez l’état de la synchronisation pour savoir pourquoi.
sync_item_unreadable = { $computer ->
        [here] Une clé enregistrée ne peut pas être ouverte ici, donc cet ordinateur n’envoie pas de modifications.
        [unnamed] Une clé enregistrée ne peut pas être ouverte sur un ordinateur, donc aucune modification n’en part.
       *[other] Une clé enregistrée ne peut pas être ouverte sur { $computer }, donc aucune modification n’en part.
    }
    .help = Regardez l’état de la synchronisation pour trouver le problème.
sync_key_unverified = Le coffre ne peut pas vérifier la clé qui sert à la synchronisation avec un autre ordinateur.
    .help = Mettez CortexKit à jour sur les deux ordinateurs.
sync_too_many_keys = { $computer ->
        [here] Cet ordinateur a trop de clés enregistrées pour les synchroniser.
        [unnamed] Un ordinateur a trop de clés enregistrées pour les synchroniser.
       *[other] { $computer } a trop de clés enregistrées pour les synchroniser.
    }
    .help = Regardez de quelles clés vous n’avez plus besoin.
sync_update_needed = Ce coffre ne peut pas lire une modification faite sur un autre ordinateur.
    .help = { $computer ->
        [here] Mettez CortexKit à jour sur cet ordinateur.
        [unnamed] Mettez CortexKit à jour sur l’ordinateur où se trouve le coffre.
       *[other] Mettez CortexKit à jour sur { $computer }.
    }
transfer_approval_invalid = Le coffre de l’autre ordinateur n’a pas pu vérifier l’approbation.
    .help = Vérifiez que l’appareil avec lequel vous approuvez y est toujours connecté, puis réessayez.
transfer_approvals_unavailable = Le coffre de l’autre ordinateur n’a pas pu vérifier s’il peut y demander une approbation.
    .help = Vérifiez Alfonso sur cet autre ordinateur, puis réessayez.
transfer_binding_changed = La connexion avec l’autre ordinateur n’a plus pu être vérifiée.
    .help = Vérifiez l’autre ordinateur dans « { -connected-devices } » avant de réessayer.
transfer_capacity = Le coffre de l’autre ordinateur ne peut pas recevoir d’autre demande en ce moment.
    .help = Réessayez quand ses demandes ouvertes seront terminées.
transfer_clock = Les horloges des deux ordinateurs n’indiquent peut-être pas la même heure.
    .help = Vérifiez la date et l’heure sur les deux ordinateurs, puis réessayez.
transfer_computer_removed = { $computer ->
        [here] Cet ordinateur a été retiré de votre compte.
        [unnamed] L’ordinateur a été retiré de votre compte.
       *[other] { $computer } a été retiré de votre compte.
    }
    .help = { $computer ->
        [here] Reconnectez cet ordinateur à votre compte, puis réessayez.
        [unnamed] Reconnectez l’ordinateur à votre compte, puis réessayez.
       *[other] Reconnectez l’ordinateur à votre compte, puis réessayez.
    }
transfer_expired = Le délai pour approuver la demande est écoulé.
    .help = Refaites la demande si vous avez encore besoin de la clé de récupération.
transfer_key_unavailable = L’autre ordinateur ne peut pas partager la clé de récupération demandée.
    .help = Vérifiez la clé de récupération sur cet autre ordinateur avant de réessayer.
transfer_name_unusable = Le coffre n’a pas pu utiliser les noms d’ordinateur envoyés par l’autre ordinateur.
    .help = Vérifiez les noms dans « { -connected-devices } », puis réessayez.
transfer_no_reader = Personne ne peut approuver cela sur l’autre ordinateur en ce moment.
    .help = Ouvrez-y Alfonso et connectez-vous s’il vous le demande, ou utilisez un téléphone associé à cet ordinateur. Alfonso a peut-être besoin d’une mise à jour.
transfer_process_changed = Le coffre de l’autre ordinateur a redémarré pendant la demande.
    .help = Réessayez quand il sera en marche.
transfer_receiver_busy = { $computer ->
        [here] Une demande envoyée depuis cet ordinateur est déjà ouverte sur l’autre ordinateur.
        [unnamed] Une demande envoyée depuis le même ordinateur est déjà ouverte sur l’autre ordinateur.
       *[other] Une demande envoyée depuis { $computer } est déjà ouverte sur l’autre ordinateur.
    }
    .help = Réessayez quand cette demande sera fermée, ou refusez-la sur l’autre ordinateur.
transfer_reply_invalid = Le coffre n’a pas pu vérifier la réponse de l’autre ordinateur.
    .help = Vérifiez qu’Alfonso est à jour sur les deux ordinateurs, puis réessayez.
transfer_request_conflict = Le coffre de l’autre ordinateur a des informations différentes sur cette demande.
    .help = Regardez l’état du coffre avant de réessayer.
transfer_request_unknown = Le coffre de l’autre ordinateur n’a pas trouvé la demande.
    .help = Regardez l’état du coffre avant de réessayer.
transfer_sender_changed = La connexion avec l’autre ordinateur a changé pendant la demande, par exemple parce qu’il a redémarré.
    .help = Réessayez quand l’autre ordinateur sera de nouveau connecté. Si cela se reproduit, consultez les informations sur cet ordinateur dans « { -connected-devices } ».
transfer_sender_unavailable = Le coffre de l’autre ordinateur n’a pas répondu.
    .help = Vérifiez que cet autre ordinateur est en ligne et que son coffre est ouvert, puis réessayez.
transfer_version = Sur l’autre ordinateur, « { -credential-vault } » ne prend pas en charge cette demande.
    .help = Mettez « { -credential-vault } » à jour sur cet autre ordinateur.
vault_folder_moved = La clé du coffre ne fonctionne que si le dossier est à son emplacement d’origine.
    .help = Remettez le dossier à son emplacement d’origine. Un raccourci ne suffit pas.
vault_folder_moved_recoverable = La clé du coffre ne fonctionne que si le dossier est à son emplacement d’origine.
    .help = Remettez le dossier à son emplacement d’origine ou utilisez votre clé de récupération.
vault_in_roaming_folder = Le coffre est encore dans le dossier Roaming de Windows.
    .help = Déplacez-le dans le dossier Local avant de démarrer « { -credential-vault } ».
vault_locked = Le coffre est verrouillé.
    .help = { $computer ->
        [here] Regardez l’état du coffre sur cet ordinateur.
        [unnamed] Regardez l’état du coffre sur l’ordinateur.
       *[other] Regardez l’état du coffre sur { $computer }.
    }
vault_stalled = « { -credential-vault } » ne vérifie plus son propre état.
    .help = Redémarrez « { -credential-vault } ».
vault_update_needed = Sur l’autre ordinateur, « { -credential-vault } » ne prend pas en charge cette demande.
    .help = Mettez « { -credential-vault } » à jour sur cet autre ordinateur.
writer_changed = Un autre programme a pris en charge les données du coffre. Ce coffre n’enregistre plus les modifications.
    .help = Redémarrez « { -credential-vault } ».
