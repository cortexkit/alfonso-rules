app_too_old = Il faut pour cela une version plus récente d’Alfonso.
    .help = Mettez Alfonso à jour et réessayez.
approvals_unavailable = { $computer ->
        [here] Rien ne peut être approuvé en ce moment. Vos autorisations restent telles quelles.
        [unnamed] Rien ne peut être approuvé en ce moment sur l’ordinateur. Vos autorisations restent telles quelles.
       *[other] Rien ne peut être approuvé en ce moment sur { $computer }. Vos autorisations restent telles quelles.
    }
database_open_to_others = { $folder ->
        [missing] D’autres personnes qui ont un compte sur l’ordinateur peuvent lire les données de « { -approvals } ».
       *[other] D’autres personnes qui ont un compte sur l’ordinateur peuvent lire les données de « { -approvals } » dans { $folder }.
    }
    .help = Modifiez les droits d’accès au dossier qui contient ces données pour que personne d’autre ne puisse l’ouvrir.
modules_unknown = « { -approvals } » n’a pas pu savoir quelles parties de CortexKit sont présentes.
    .help = Réessayez dans un instant.
never_started = « { -approvals } » n’a encore jamais démarré, donc il n’y a rien à vérifier.
not_verified = Rien n’a été modifié, car il n’a pas été confirmé que c’est vous.
    .help = Réessayez.
permission_too_large = Cette autorisation ne peut pas être confirmée. Elle est trop longue ou en a remplacé trop d’anciennes.
    .help = Révoquez-la et accordez-la à nouveau, si possible avec moins de contenu.
permissions_expired = { $count ->
        [0] Des autorisations pour vos autres ordinateurs ont expiré avant de pouvoir être envoyées.
        [one] Une autorisation pour vos autres ordinateurs a expiré avant de pouvoir être envoyée.
        [many] { $count } d’autorisations pour vos autres ordinateurs ont expiré avant de pouvoir être envoyées.
       *[other] { $count } autorisations pour vos autres ordinateurs ont expiré avant de pouvoir être envoyées.
    }
    .help = Vérifiez que ces ordinateurs sont en ligne et autorisez à nouveau quand la question vous sera posée.
removals_waiting = { $count ->
        [0] Vous avez révoqué des autorisations il y a plus de six jours, mais « { $module } » ne l’a pas encore confirmé. D’ici là, elles y sont peut-être encore utilisées.
        [one] Vous avez révoqué une autorisation il y a plus de six jours, mais « { $module } » ne l’a pas encore confirmé. D’ici là, elle y est peut-être encore utilisée.
        [many] Vous avez révoqué { $count } d’autorisations il y a plus de six jours, mais « { $module } » ne l’a pas encore confirmé. D’ici là, elles y sont peut-être encore utilisées.
       *[other] Vous avez révoqué { $count } autorisations il y a plus de six jours, mais « { $module } » ne l’a pas encore confirmé. D’ici là, elles y sont peut-être encore utilisées.
    }
    .help = Lancez « { $module } », ou redémarrez-le s’il est déjà lancé. Si vous l’avez désinstallé, vous n’avez rien à faire.
settings_unreadable = « { -approvals } » n’arrive pas à lire ses réglages. En attendant, vous devrez confirmer que c’est vous, même pour les approbations courantes.
    .help = Vérifiez les réglages de « { -approvals } ».
too_many_permissions = Il y a trop d’autorisations à confirmer en une seule fois.
    .help = Choisissez-en moins.
