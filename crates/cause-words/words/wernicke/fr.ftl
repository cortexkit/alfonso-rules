switch_on_bots = { $count ->
        [0] Les bots de votre sauvegarde sont désactivés.
        [one] { $count } bot de votre sauvegarde est désactivé.
        [many] { $count } de bots de votre sauvegarde sont désactivés.
       *[other] { $count } bots de votre sauvegarde sont désactivés.
    }
    .help = Pour activer un bot, ouvrez « Liens de bots » dans les détails de son Fonso. Assurez-vous d’abord que l’ancien ordinateur n’utilise plus ce bot.

allow_to_ask = laisser { $handle ->
        [missing] « { $name } »
       *[other] « @{ $handle } ({ $name }) »
    } échanger désormais des messages sur { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } avec { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] le Fonso qui a l’ID « { $fonso_id } »
        }
        *[other] { $fonso }
    }
    .alone = Laisser { $handle ->
        [missing] « { $name } »
       *[other] « @{ $handle } ({ $name }) »
    } échanger désormais des messages sur { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } avec { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] le Fonso qui a l’ID « { $fonso_id } »
        }
        *[other] { $fonso }
    } ?

allow_to_ask_all = laisser { $handle ->
        [missing] « { $name } »
       *[other] « @{ $handle } ({ $name }) »
    } échanger désormais des messages sur { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } avec chacun de vos Fonsos
    .alone = Laisser { $handle ->
        [missing] « { $name } »
       *[other] « @{ $handle } ({ $name }) »
    } échanger désormais des messages sur { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } avec chacun de vos Fonsos ?

connect_bot = connecter { $bot ->
        [missing] un nouveau bot { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        }
       *[other] le bot { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } « { $bot } »
    } { $fonso ->
        [missing] { $fonso_id ->
            [missing] à un Fonso
           *[other] au Fonso dont l’ID est « { $fonso_id } »
        }
       *[other] à { $fonso }
    }
    .alone = Connecter { $bot ->
        [missing] un nouveau bot { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        }
       *[other] le bot { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } « { $bot } »
    } { $fonso ->
        [missing] { $fonso_id ->
            [missing] à un Fonso
           *[other] au Fonso dont l’ID est « { $fonso_id } »
        }
       *[other] à { $fonso }
    } ?

connect_slack_workspace = connecter votre espace de travail Slack à « { -chat-bots } »
    .alone = Connecter votre espace de travail Slack à « { -chat-bots } » ?

make_chat_code = lier votre propre compte { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } au bot « { $bot } » pour { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] le Fonso dont l’ID est « { $fonso_id } »
        }
       *[other] { $fonso }
    }
    .alone = Lier votre propre compte { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } au bot « { $bot } » pour { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] le Fonso dont l’ID est « { $fonso_id } »
        }
       *[other] { $fonso }
    } ?

set_up_slack_bot = configurer le bot Slack pour { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] le Fonso dont l’ID est « { $fonso_id } »
        }
       *[other] { $fonso }
    }
    .alone = Configurer le bot Slack pour { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] le Fonso dont l’ID est « { $fonso_id } »
        }
       *[other] { $fonso }
    } ?

switch_on_bot = activer le bot { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } « { $bot } » pour { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] le Fonso dont l’ID est « { $fonso_id } »
        }
       *[other] { $fonso }
    }
    .alone = Activer le bot { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } « { $bot } » pour { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] le Fonso dont l’ID est « { $fonso_id } »
        }
       *[other] { $fonso }
    } ?
