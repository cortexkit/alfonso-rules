not_checked_elsewhere = { $module ->
        [missing] La base de données d’une partie de { -cortexkit } se trouve dans un autre dossier, donc elle n’a pas été vérifiée.
       *[other] La base de données de « { $module } » se trouve dans un autre dossier, donc elle n’a pas été vérifiée.
    }
    .help = Arrêtez { -cortexkit }, remettez-la dans le dossier de cette partie, puis relancez { -cortexkit }. D’ici là, { -cortexkit } ne peut pas la vérifier, et une mise à jour qui doit d’abord en enregistrer une copie s’arrêtera.
not_checked_in_use = { $module ->
        [missing] La base de données d’une partie de { -cortexkit } était utilisée à ce moment-là, donc elle n’a pas été vérifiée.
       *[other] La base de données de « { $module } » était utilisée à ce moment-là, donc elle n’a pas été vérifiée.
    }
    .help = C’est normal quand cette partie est en marche. Pour vérifier la base de données, { -cortexkit } doit arrêter cette partie pendant un certain temps. Il vous demande d’abord.
not_checked_maybe_in_use = { $module ->
        [missing] La base de données d’une partie de { -cortexkit } était peut-être utilisée à ce moment-là, donc elle n’a pas été vérifiée.
       *[other] La base de données de « { $module } » était peut-être utilisée à ce moment-là, donc elle n’a pas été vérifiée.
    }
    .help = Pour vérifier la base de données, { -cortexkit } doit arrêter cette partie pendant un certain temps. Il vous demande d’abord.
not_checked_needs_start = { $module ->
        [missing] La base de données d’une partie de { -cortexkit } ne peut être vérifiée qu’après un nouveau démarrage de cette partie.
       *[other] La base de données de « { $module } » ne peut être vérifiée qu’après un nouveau démarrage de « { $module } ».
    }
    .help = Démarrez cette partie. Pour vérifier ensuite la base de données, { -cortexkit } doit l’arrêter pendant un certain temps. Il vous demande d’abord.
not_checked_network_disk = { $module ->
        [missing] La base de données d’une partie de { -cortexkit } se trouve sur un disque réseau, donc elle ne peut pas être vérifiée.
       *[other] La base de données de « { $module } » se trouve sur un disque réseau, donc elle ne peut pas être vérifiée.
    }
    .help = { $computer ->
        [here] Le dossier de { -cortexkit } devrait se trouver sur un disque de cet ordinateur lui-même.
        [unnamed] Le dossier de { -cortexkit } devrait se trouver sur un disque de l’ordinateur lui-même.
       *[other] Le dossier de { -cortexkit } devrait se trouver sur un disque propre à { $computer }.
    }
not_checked_unreadable = { $module ->
        [missing] La base de données d’une partie de { -cortexkit } n’a pas pu être vérifiée. Cela ne veut pas dire qu’elle a un problème.
       *[other] La base de données de « { $module } » n’a pas pu être vérifiée. Cela ne veut pas dire qu’elle a un problème.
    }
    .help = Laissez { -cortexkit } se vérifier lui-même encore une fois. Si cela n’aide pas, envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
