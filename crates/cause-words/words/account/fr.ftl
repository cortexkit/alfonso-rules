account_deleted = Ce compte CortexKit n’existe plus.
account_deletion_pending = Ce compte est en attente de suppression.
    .help = Regardez la demande de suppression avant de continuer.
account_key_mismatch = { $computer ->
        [here] Cet ordinateur ne reconnaît pas la clé de signature du compte.
        [unnamed] Un ordinateur ne reconnaît pas la clé de signature du compte.
       *[other] { $computer } ne reconnaît pas la clé de signature du compte.
    }
    .help = { $computer ->
        [here] Cela n’arrive jamais tout seul. Ne vous connectez pas sur cet ordinateur et demandez de l’aide sur cortexkit.io/support.
        [unnamed] Cela n’arrive jamais tout seul. Ne vous connectez pas sur l’ordinateur et demandez de l’aide sur cortexkit.io/support.
       *[other] Cela n’arrive jamais tout seul. Ne vous connectez pas sur { $computer } et demandez de l’aide sur cortexkit.io/support.
    }
account_key_unproven = { $computer ->
        [here] Cet ordinateur n’a pas pu vérifier si une réponse venait bien de CortexKit.
        [unnamed] L’ordinateur n’a pas pu vérifier si une réponse venait bien de CortexKit.
       *[other] { $computer } n’a pas pu vérifier si une réponse venait bien de CortexKit.
    }
    .help = Réessayez. Un réseau d’entreprise peut en être la cause. Si cela se reproduit, utilisez un autre réseau.
account_mismatch = La session ne correspond pas au compte attendu.
    .help = Vérifiez le compte et reconnectez-vous.
address_has_account = Cette adresse a déjà un compte CortexKit.
    .help = Connectez-vous de la même façon qu’avant.
already_waiting = { $computer ->
        [here] Une autre demande de cet ordinateur est encore ouverte.
        [unnamed] Une autre demande de l’ordinateur est encore ouverte.
       *[other] Une autre demande de { $computer } est encore ouverte.
    }
    .help = Regardez-la avant d’en commencer une nouvelle.
binding_pending = La connexion à GitHub est encore en cours de confirmation.
    .help = Réessayez plus tard.
connected_devices_refused = { $computer ->
        [here] La fonction « { -connected-devices } » a refusé d’ajouter cet ordinateur.
        [unnamed] La fonction « { -connected-devices } » a refusé d’ajouter l’ordinateur.
       *[other] La fonction « { -connected-devices } » a refusé d’ajouter { $computer }.
    }
    .help = { $computer ->
        [here] Pour voir pourquoi, reconnectez-vous dans un terminal.
        [unnamed] Pour voir pourquoi, reconnectez-vous dans un terminal sur l’ordinateur.
       *[other] Pour voir pourquoi, reconnectez-vous dans un terminal sur { $computer }.
    }
connected_devices_unavailable = La fonction « { -connected-devices } » n’est pas prête ou n’a pas répondu.
    .help = Attendez un instant et vérifiez à nouveau la connexion. Si cela continue, laissez CortexKit se vérifier lui-même.
credential_limit = Ce compte a atteint sa limite de connexions à GitHub.
    .help = Regardez quelles connexions vous utilisez encore.
enroll_limit = Il n’y a plus de place pour un autre ordinateur ou téléphone connecté.
    .help = Retirez un ordinateur ou un téléphone que vous n’utilisez plus, puis reconnectez-vous.
enrollment_cancelled = { $computer ->
        [here] La demande d’ajout de cet ordinateur s’est terminée sans approbation.
        [unnamed] La demande d’ajout d’un ordinateur s’est terminée sans approbation.
       *[other] La demande d’ajout de l’ordinateur { $computer } s’est terminée sans approbation.
    }
    .help = Reconnectez-vous pour faire une nouvelle demande.
enrollment_cancelled_wait = { $computer ->
        [here] La demande d’ajout de cet ordinateur s’est terminée sans approbation.
        [unnamed] La demande d’ajout d’un ordinateur s’est terminée sans approbation.
       *[other] La demande d’ajout de l’ordinateur { $computer } s’est terminée sans approbation.
    }
    .help = Reconnectez-vous au moins 24 heures après la fin de la demande.
enrollment_cooldown = Une demande précédente a été annulée ou refusée.
    .help = Attendez avant de demander à nouveau à rejoindre le compte.
enrollment_missing = { $computer ->
        [here] Le compte n’a plus la demande de cet ordinateur.
        [unnamed] Le compte n’a plus la demande de l’ordinateur.
       *[other] Le compte n’a plus la demande de { $computer }.
    }
    .help = Reconnectez-vous pour faire une nouvelle demande.
github_not_linked = Votre compte CortexKit n’est pas lié à GitHub.
    .help = Liez d’abord GitHub à votre compte.
github_unavailable = GitHub n’est pas disponible en ce moment.
    .help = Réessayez plus tard.
installation_not_authorized = Votre compte GitHub ne peut pas gérer cette organisation.
    .help = Demandez à un propriétaire de l’organisation de la connecter.
invalid_machine_name = { $computer ->
        [here] Le nom de cet ordinateur ne peut pas être utilisé pour votre compte.
        [unnamed] Le nom de l’ordinateur ne peut pas être utilisé pour votre compte.
       *[other] Le nom de { $computer } ne peut pas être utilisé pour votre compte.
    }
    .help = Renommez l’ordinateur dans les réglages du système, puis reconnectez-vous.
key_limit = Il n’y a plus de place pour un autre ordinateur dans votre compte CortexKit.
    .help = Retirez de votre compte un ordinateur que vous n’utilisez plus, puis reconnectez-vous.
key_retired = { $computer ->
        [here] Le compte n’accepte plus l’ancienne clé de cet ordinateur.
        [unnamed] Le compte n’accepte plus l’ancienne clé de l’ordinateur.
       *[other] Le compte n’accepte plus l’ancienne clé de { $computer }.
    }
    .help = L’ordinateur a peut-être été retiré du compte, ou le compte a peut-être été réinitialisé. Reconnectez-vous pour obtenir une nouvelle clé.
missing_machine_name = { $computer ->
        [here] Cet ordinateur n’a pas de nom.
        [unnamed] Un ordinateur n’a pas de nom.
       *[other] Le nom de l’ordinateur manque dans les réglages du système de { $computer }.
    }
    .help = Donnez un nom à l’ordinateur dans les réglages du système, puis reconnectez-vous.
nothing_to_resume = Aucune demande enregistrée ne peut être reprise.
    .help = Lancez une nouvelle connexion.
pair_reply_unconfirmed = { $computer ->
        [here] La demande d’ajout de cet ordinateur a peut-être été traitée.
        [unnamed] La demande d’ajout d’un ordinateur a peut-être été traitée.
       *[other] La demande d’ajout de { $computer } a peut-être été traitée.
    }
    .help = Reprenez la demande enregistrée pour voir ce qui s’est passé.
pair_request_held = { $computer ->
        [here] Votre demande d’ajout de cet ordinateur est enregistrée, mais ne peut pas encore aboutir.
        [unnamed] Votre demande d’ajout d’un ordinateur est enregistrée, mais ne peut pas encore aboutir.
       *[other] Votre demande d’ajout de { $computer } est enregistrée, mais ne peut pas encore aboutir.
    }
    .help = Regardez la demande avant de la reprendre. Elle a peut-être déjà abouti.
rate_limited = Le service des comptes reçoit trop de demandes.
    .help = Attendez un peu avant de continuer.
shared_permissions_declined = { $computer ->
        [here] Cet ordinateur n’a pas été connecté à votre compte, car personne n’a confirmé qu’il devait garder ses discussions, ses projets, ses clés enregistrées et ses autorisations.
        [unnamed] L’ordinateur n’a pas été connecté à votre compte, car personne n’a confirmé qu’il devait garder ses discussions, ses projets, ses clés enregistrées et ses autorisations.
       *[other] { $computer } n’a pas été connecté à votre compte, car personne n’a confirmé que l’ordinateur devait garder ses discussions, ses projets, ses clés enregistrées et ses autorisations.
    }
    .help = Rien n’a été supprimé. Pour ajouter l’ordinateur à votre compte, reconnectez-vous.
signin_context_required = Cette session est trop ancienne ou ne permet pas d’ajouter un ordinateur.
    .help = Reconnectez-vous.
too_many_waiting = Trop d’appareils attendent de rejoindre votre compte.
    .help = Approuvez ou annulez une demande en attente depuis un autre de vos ordinateurs.
unsupported_method = { $computer ->
        [here] Ce mode de connexion ne permet pas d’ajouter cet ordinateur.
        [unnamed] Ce mode de connexion ne permet pas d’ajouter un ordinateur.
       *[other] Ce mode de connexion ne permet pas d’ajouter { $computer }.
    }
    .help = Essayez un autre mode de connexion lié à votre compte.
vault_key_gone = { $computer ->
        [here] La clé de compte de cet ordinateur n’est plus dans le coffre.
        [unnamed] La clé de compte de l’ordinateur n’est plus dans le coffre.
       *[other] La clé de compte de { $computer } n’est plus dans le coffre.
    }
    .help = Reconnectez-vous.
