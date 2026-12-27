answered_slowly = { $fonso } a mis { $took } pour répondre dans { $project }. { $project } est grand.
backup_away = { $computer ->
        [unnamed] L’un de vos ordinateurs n’est pas joignable.
       *[other] { $computer } n’est pas joignable.
    }
    .help = { $since ->
        [missing] Allumez-le.
       *[other] Allumez-le. Dernière connexion : { DAY($since) }, { $since }.
    }
files_changed = { $files ->
        [one] { $files } a changé.
       *[other] { $files } ont changé.
    }
no_space = Il reste { $free } sur le disque, et il faut { $needed }.
    .help = Libérez de l’espace.
refused = { $why ->
        [missing] { $company } a refusé : « { $said } »
        [too_long] Le texte est trop long pour { $model } ; { $company } dit : « { $said } »
        [too_many] Il y a eu trop de demandes pour { $model } ! { $company } dit : « { $said } »
       *[other] { $company } a refusé d’utiliser { $model } : « { $said } »
    }
spent = La limite de { $amount } est atteinte.
    .help = Elle repart à zéro dans { LEFT($ends) }.
    .short = Limite atteinte
two_keys_stored = { $count ->
        [missing] Plusieurs clés sont enregistrées pour { $provider }
        [2] Deux clés sont enregistrées pour { $provider }
        [1] Une clé de trop est enregistrée pour { $provider }
        [many] { $count } de clés sont enregistrées pour { $provider }
       *[other] { $count } clés sont enregistrées pour { $provider }
    }, et « { $module } » ne sait pas à qui est chacune.
    .help = Supprimez celle que vous n’utilisez pas.
    .short = Plusieurs clés, un fournisseur
wrong_setting = { $program } ne connaît pas un réglage de { $file }.
    .help = Laissez CortexKit chercher ce qui ne va pas.
