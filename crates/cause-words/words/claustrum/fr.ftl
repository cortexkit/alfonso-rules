account_changed = La nouvelle session concerne un autre compte, une autre organisation, un autre espace de travail ou une autre personne.
    .help = Regardez laquelle vous voulez garder. Rien n’a été remplacé.
account_deletion_requested = Quelqu’un a demandé la suppression de votre compte.
    .help = Si ce n’était pas vous, annulez la demande maintenant.
account_device_requested = Un nouvel appareil veut rejoindre votre compte.
    .help = Si vous ne le reconnaissez pas, arrêtez la demande.
account_link_requested = Quelqu’un a demandé à lier un autre compte au vôtre.
    .help = Si ce n’était pas vous, arrêtez la demande.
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
key_source_unreadable = Le coffre ne peut pas lire l’information qui indique où sa clé est conservée.
    .help = Envoyez un rapport de diagnostic pour que cela puisse être réparé.
key_store_unavailable = { $computer ->
        [here] Le trousseau de mots de passe de cet ordinateur est verrouillé ou ne répond pas.
        [unnamed] Le trousseau de mots de passe d’un ordinateur est verrouillé ou ne répond pas.
       *[other] Le trousseau de mots de passe de { $computer } est verrouillé ou ne répond pas.
    }
    .help = Déverrouillez-le pour que le coffre puisse lire sa clé.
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
recovery_key_elsewhere = Un autre ordinateur a une clé de récupération que ce coffre n’utilise pas encore.
    .help = { $computer ->
        [here] Utilisez la même clé de récupération ici.
        [unnamed] Utilisez la même clé de récupération pour ce coffre.
       *[other] Utilisez la même clé de récupération sur { $computer }.
    }
recovery_key_unreadable = Le coffre ne peut pas lire sa clé de récupération enregistrée.
    .help = Vérifiez la clé de récupération avant de compter dessus.
recovery_key_wrong = Cette clé de récupération n’ouvre pas la sauvegarde.
    .help = Saisissez celle que vous aviez quand cette sauvegarde a été faite. Elle est peut-être plus ancienne que celle que vous utilisez maintenant.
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
        [unnamed] Mettez CortexKit à jour sur l’ordinateur où se trouve ce coffre.
       *[other] Mettez CortexKit à jour sur { $computer }.
    }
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
writer_changed = Un autre programme a pris en charge les données du coffre. Ce coffre n’enregistre plus les modifications.
    .help = Redémarrez « { -credential-vault } ».
