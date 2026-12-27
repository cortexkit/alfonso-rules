answered_slowly = { $fonso } a mis { $took } pour répondre dans { $project }. Le projet est de grande taille.
backup_away = { $computer ->
        [unnamed] L’un de vos ordinateurs n’est pas joignable.
       *[other] { $computer } n’est pas joignable.
    }
    .help = { $since ->
        [missing] Allumez l’ordinateur concerné.
       *[other] Allumez l’ordinateur concerné. Dernière connexion : { DAY($since) }, { $since }.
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
    .help = La prochaine période commence dans { LEFT($ends) }.
    .short = Limite atteinte
two_keys_stored = { $count ->
        [missing] Plusieurs clés sont enregistrées pour { $provider }
        [0] Plusieurs clés sont enregistrées pour { $provider }
        [2] Deux clés sont enregistrées pour { $provider }
        [1] Une clé de trop est enregistrée pour { $provider }
        [many] { $count } de clés sont enregistrées pour { $provider }
       *[other] { $count } clés sont enregistrées pour { $provider }
    }, et « { $module } » ne sait pas à qui est chacune.
    .help = Retirez celle que vous n’utilisez pas.
    .short = Plusieurs clés, un fournisseur
wrong_setting = { $program } ne connaît pas un réglage de { $file }.
    .help = Laissez CortexKit chercher ce qui ne va pas.

# Approval card phrases.
about_report = À propos du rapport
allow_once = Autoriser une fois
allow_over_limit = Autoriser { $amount } au-delà de la limite
allow_settings_change = { $count ->
    [1] autoriser la modification d’un réglage pour { $plugin }
    [one] autoriser la modification de { $count } réglage pour { $plugin }
    [many] autoriser la modification de { $count } de réglages pour { $plugin }
   *[other] autoriser la modification de { $count } réglages pour { $plugin }
}
    .alone = { $count ->
        [1] Autoriser la modification d’un réglage pour { $plugin } ?
        [one] Autoriser la modification de { $count } réglage pour { $plugin } ?
        [many] Autoriser la modification de { $count } de réglages pour { $plugin } ?
       *[other] Autoriser la modification de { $count } réglages pour { $plugin } ?
    }
always_allow_recipient = { $where ->
    [this_computer] Toujours autoriser les e-mails à { $recipient } sur cet ordinateur
   *[signed_computers] Toujours autoriser les e-mails à { $recipient }
}
amount = { $amount }
calendar_heading = Calendriers
calendar_noun = calendriers
card_count = { $count ->
    [one] { $count } calendrier
    [many] { $count } de calendriers
   *[other] { $count } calendriers
}
card_ignored_optional = Continuez.
card_names = { $names }
card_optional = { $folder ->
    [missing] Continuez.
   *[other] Continuez dans { $folder }.
}
card_quote = Le message dit « { $quote } ».
card_set = { WORDS($permissions, -example-permission) }
card_system = { $computer ->
        [here] envoyer un message
        [unnamed] envoyer un message sur l’un de vos ordinateurs
       *[other] envoyer un message sur { $computer }
    }
    .alone = { $computer ->
        [here] Envoyer un message ?
        [unnamed] Envoyer un message sur l’un de vos ordinateurs ?
       *[other] Envoyer un message sur { $computer } ?
    }
card_time = { $at }
choose_calendars = Choisir les calendriers
confirm_amount_over_limit = Confirmer un dépassement de { $amount } de la limite quotidienne ?
daily = Tous les jours
daily_limit = Limite quotidienne
dont_send = Ne pas envoyer
dry_run = Simulation
enter_one_use_password = Saisir un mot de passe à usage unique
hourly = Toutes les heures
interval = Intervalle
may_send_more_mail = Ce rapport peut envoyer plus d’e-mails.
not_now = Pas maintenant
over_daily_limit = Dépasser la limite quotidienne de { $amount } ?
password_opens_for_this_command = Le mot de passe n’est ouvert que pour cette commande.
report_interval = Le rapport s’exécute désormais à intervalle régulier ({ $interval }).
run_over_daily_limit = Autoriser cette exécution à dépasser la limite du jour de { $amount } ?
send = Envoyer
send_email = Envoyer un e-mail
send_one_email = Envoyer un seul e-mail à { $recipient }
sudo_password = Mot de passe sudo
total_with_run = Total avec cette exécution
update_report = Mettre à jour { $report } ?
version = Version { $number }
wants_to_send_email = { $sender } souhaite envoyer un e-mail avec { $plugin }.
which_calendars_to_read = Quels calendriers est-ce que { $agent } peut lire ?
