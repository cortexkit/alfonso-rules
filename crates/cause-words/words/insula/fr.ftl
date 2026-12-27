account_gone = Ce compte n’existe plus.
address_not_allowed = L’adresse de { $provider } dans les réglages ne peut pas être utilisée.
    .help = Corrigez-la. { $computer ->
        [here] Une adresse en dehors de cet ordinateur doit commencer par https://
        [unnamed] Une adresse en dehors de l’ordinateur doit commencer par https://
       *[other] Une adresse en dehors de { $computer } doit commencer par https://
    }
answer_not_understood = { $company } a répondu d’une façon que cette version de « { -usage-limits } » ne sait pas lire.
    .help = Mettez « { -usage-limits } » à jour.
failed_inside = Une erreur s’est produite dans « { -usage-limits } », les chiffres peuvent donc être faux.
    .help = { -cortexkit } redémarre cette partie automatiquement.
internal_fault = « { -usage-limits } » n’a pas pu lire ce compte. Un nouvel essai se fera automatiquement.
key_lacks_right = Cette clé de { $provider } n’a pas le droit de lire les limites.
    .help = Donnez-lui ce droit chez { $provider } ou enregistrez une autre clé.
key_refused = { $company } n’accepte pas cette clé.
    .help = Enregistrez une nouvelle clé.
key_unreadable = La clé enregistrée pour { $provider } ne peut pas être utilisée. Autre chose a peut-être été collé.
    .help = Enregistrez à nouveau la clé.
kind_needed = Ce compte a plusieurs sortes de réinitialisations en réserve.
    .help = Choisissez celle que vous voulez utiliser.
local_file_unreadable = Le fichier de session de { $program } ne peut pas être lu.
    .help = { $computer ->
        [here] Reconnectez-vous dans { $program } sur cet ordinateur.
        [unnamed] Reconnectez-vous dans { $program } sur l’ordinateur.
       *[other] Reconnectez-vous dans { $program } sur { $computer }.
    }
local_login_ended = La session { $provider } dans { $program } n’est plus valable.
    .help = { $computer ->
        [here] Reconnectez-vous dans { $program } sur cet ordinateur.
        [unnamed] Reconnectez-vous dans { $program } sur l’ordinateur.
       *[other] Reconnectez-vous dans { $program } sur { $computer }.
    }
needs_owner = Ce compte n’a pas le droit de voir la facturation de { $provider }.
    .help = Adressez-vous à un propriétaire de l’organisation.
no_limits = { $company } n’indique aucune limite pour ce compte.
no_recent_reading = Il n’y a pas de chiffres récents de { $program }.
    .help = { $computer ->
        [here] Ouvrez { $program } sur cet ordinateur.
        [unnamed] Ouvrez { $program } sur l’ordinateur.
       *[other] Ouvrez { $program } sur { $computer }.
    }
no_reset_left = Ce compte { $provider } n’a plus de réinitialisation en réserve.
not_from_here = Les réinitialisations en réserve ne peuvent être utilisées que dans Alfonso.
not_set_up = Aucune session ni clé n’est enregistrée pour { $provider }.
old_settings_file = Un fichier de réglages d’une ancienne version est encore là. Il n’est plus utilisé.
    .help = Vous pouvez le supprimer.
payment_method_missing = { $company } demande d’abord un moyen de paiement.
    .help = Ajoutez-en un chez { $company }.
person_needed = Plusieurs personnes partagent cet espace de travail.
    .help = Choisissez la personne dont la réinitialisation sera utilisée.
program_not_running = { $program } n’est pas lancé, donc ses limites ne peuvent pas être lues.
    .help = { $computer ->
        [here] Lancez { $program } sur cet ordinateur.
        [unnamed] Lancez { $program } sur l’ordinateur.
       *[other] Lancez { $program } sur { $computer }.
    }
provider_asks_to_wait = { $until ->
        [missing] { $company } ne répond plus aux questions pendant un moment.
       *[other] { $company } répondra à nouveau à ce moment : { $until }.
    }
provider_has_a_fault = { $provider } a un problème en ce moment.
provider_unreachable = { $provider } n’est pas joignable en ce moment.
readings_stopped = Dernière lecture des limites : { $since }.
    .help = Redémarrez « { -usage-limits } ».
refused = { $company } a refusé de montrer les limites de ce compte.
reset_answer_missing = Aucune réponse claire n’est venue de { $company }.
reset_not_on_plan = { $company } n’autorise pas de réinitialisation en réserve avec le forfait de ce compte. Rien n’a été utilisé.
reset_not_recorded = La réinitialisation pour { $provider } a été utilisée, mais « { -usage-limits } » n’a pas pu le noter.
    .help = Regardez le compte avant d’en utiliser une autre.
reset_refused = { $company } a refusé d’utiliser la réinitialisation.
reset_used_recently = Une réinitialisation en réserve a été utilisée il y a peu pour ce compte. { $until ->
        [missing] Attendez un peu avant la suivante.
       *[other] La suivante sera possible à ce moment : { $until }.
    }
resets_held_back = Aucune réinitialisation en réserve n’est utilisée automatiquement, car un réglage ne peut pas être lu.
    .help = Corrigez les réglages de « { -usage-limits } ».
settings_incomplete = { $setting ->
        [missing] Il manque un réglage pour { $provider }.
       *[other] Il manque le réglage { $setting } pour { $provider }.
    }
    .help = Ajoutez-le.
sign_in_ended = La session { $provider } n’est plus valable.
    .help = Reconnectez-vous.
vault_locked = Le service « { -credential-vault } » est verrouillé, donc certaines limites ne sont pas affichées ou ne sont plus à jour.
    .help = Déverrouillez le coffre.
vault_no_access = « { -credential-vault } » ne laisse « { -usage-limits } » lire aucune session.
    .help = Vérifiez les autorisations de « { -usage-limits } ».
vault_refused = « { -credential-vault } » ne donne pas ce qui est enregistré pour { $provider }.
    .help = Reconnectez-vous ou enregistrez à nouveau la clé.
vault_silent = « { -credential-vault } » ne répond pas, donc certaines limites ne sont pas affichées ou ne sont plus à jour.
web_login_ended = La session web { $provider } n’est plus valable.
    .help = Connectez-vous sur son site web et enregistrez à nouveau la session.
workspace_closed = Cet espace de travail { $provider } est fermé.
    .help = Retirez sa session.
