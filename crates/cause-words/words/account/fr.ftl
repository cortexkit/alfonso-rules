account_deleted = Ce compte CortexKit n’existe plus.
account_deletion_pending = Ce compte est en attente de suppression.
    .help = Regardez la demande de suppression avant de continuer.
account_key_mismatch = { $computer ->
        [here] Cet ordinateur ne reconnaît pas la clé de signature du compte.
       *[other] { $computer } ne reconnaît pas la clé de signature du compte.
    }
    .help = N’acceptez la nouvelle clé que si vous avez réinitialisé le compte. Sinon, arrêtez-vous et demandez de l’aide.
account_mismatch = La connexion s’est faite avec un autre compte.
    .help = { $computer ->
        [here] Utilisez le compte auquel vous avez ajouté cet ordinateur.
       *[other] Utilisez le compte auquel vous avez ajouté { $computer }.
    }
address_has_account = Cette adresse a déjà un compte CortexKit.
    .help = Connectez-vous de la même façon qu’avant.
already_waiting = { $computer ->
        [here] Une autre demande de cet ordinateur est encore ouverte.
       *[other] Une autre demande de { $computer } est encore ouverte.
    }
    .help = Regardez-la avant d’en commencer une nouvelle.
binding_pending = La connexion à GitHub est encore en cours de confirmation.
    .help = Regardez à nouveau dans une minute.
connected_devices_unavailable = « { -connected-devices } » n’est pas prêt ou n’a pas répondu.
    .help = Attendez un instant et vérifiez à nouveau la connexion.
credential_limit = Ce compte a atteint sa limite de connexions à GitHub.
    .help = Regardez quelles connexions vous utilisez encore.
enroll_limit = Il n’y a plus de place pour un autre appareil connecté.
    .help = Retirez un appareil que vous n’utilisez plus, puis reconnectez-vous.
enrollment_cancelled = { $computer ->
        [here] La demande d’ajout de cet ordinateur n’est plus active.
       *[other] La demande d’ajout de { $computer } n’est plus active.
    }
    .help = Regardez la demande avant de vous reconnecter.
github_not_linked = Votre compte CortexKit n’est pas lié à GitHub.
    .help = Liez d’abord GitHub à votre compte.
github_unavailable = GitHub n’est pas disponible en ce moment.
    .help = Regardez à nouveau dans une minute.
installation_not_authorized = Votre compte GitHub ne peut pas gérer cette organisation.
    .help = Demandez à un propriétaire de l’organisation de la connecter.
invalid_machine_name = { $computer ->
        [here] Le nom de cet ordinateur ne peut pas être utilisé pour votre compte.
       *[other] Le nom de { $computer } ne peut pas être utilisé pour votre compte.
    }
    .help = Renommez l’ordinateur dans les réglages du système, puis reconnectez-vous.
key_limit = Il n’y a plus de place pour un autre ordinateur dans votre compte CortexKit.
    .help = Retirez de votre compte un ordinateur que vous n’utilisez plus, puis reconnectez-vous.
key_retired = { $computer ->
        [here] Le compte n’accepte plus l’ancienne clé de cet ordinateur.
       *[other] Le compte n’accepte plus l’ancienne clé de { $computer }.
    }
    .help = Reconnectez-vous pour obtenir une nouvelle clé.
missing_machine_name = { $computer ->
        [here] Cet ordinateur n’a pas de nom.
       *[other] Le nom de l’ordinateur manque dans les réglages du système de { $computer }.
    }
    .help = Donnez un nom à l’ordinateur dans les réglages du système, puis reconnectez-vous.
nothing_to_resume = Aucune demande enregistrée ne peut être reprise.
    .help = Recommencez à vous connecter.
pair_reply_unconfirmed = { $computer ->
        [here] La demande d’ajout de cet ordinateur est peut-être bien arrivée.
       *[other] La demande d’ajout de { $computer } est peut-être bien arrivée.
    }
    .help = Reprenez la demande enregistrée pour voir ce qui s’est passé.
pair_request_held = { $computer ->
        [here] Votre demande d’ajout de cet ordinateur est enregistrée, mais ne peut pas encore aboutir.
       *[other] Votre demande d’ajout de { $computer } est enregistrée, mais ne peut pas encore aboutir.
    }
    .help = Reprenez plus tard la demande enregistrée.
rate_limited = Le service des comptes reçoit trop de demandes.
    .help = Attendez un peu avant de continuer.
signin_context_required = Cette identification est trop ancienne ou ne permet pas d’ajouter un ordinateur.
    .help = Reconnectez-vous.
too_many_waiting = Trop d’appareils attendent de rejoindre votre compte.
    .help = Approuvez ou annulez une demande en attente depuis un autre de vos ordinateurs.
unsupported_method = { $computer ->
        [here] Un code reçu par e-mail ne suffit pas pour ajouter cet ordinateur.
       *[other] Un code reçu par e-mail ne suffit pas pour ajouter { $computer }.
    }
    .help = Utilisez GitHub, Google, Apple ou une clé d’accès liée à votre compte.
vault_key_gone = { $computer ->
        [here] La clé de compte de cet ordinateur n’est plus dans le coffre.
       *[other] La clé de compte de { $computer } n’est plus dans le coffre.
    }
    .help = Reconnectez-vous.
