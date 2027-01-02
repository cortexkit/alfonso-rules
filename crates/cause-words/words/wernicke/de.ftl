switch_on_bots = { $count ->
        [0] Die Bots aus deiner Sicherung sind ausgeschaltet.
        [one] { $count } Bot aus deiner Sicherung ist ausgeschaltet.
       *[other] { $count } Bots aus deiner Sicherung sind ausgeschaltet.
    }
    .help = Um einen Bot einzuschalten, öffne in den Details seines Fonsos „Bot-Verknüpfungen“. Stelle vorher sicher, dass der alte Computer den Bot nicht mehr verwendet.

allow_to_ask = { $handle ->
        [missing] „{ $name }“
       *[other] „@{ $handle } ({ $name })“
    } erlauben, künftig auf { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } mit { $fonso ->
        [missing] { $fonso_id ->
            [missing] einem Fonso
           *[other] dem Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } Nachrichten auszutauschen
    .alone = Darf { $handle ->
        [missing] „{ $name }“
       *[other] „@{ $handle } ({ $name })“
    } künftig auf { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } mit { $fonso ->
        [missing] { $fonso_id ->
            [missing] einem Fonso
           *[other] dem Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } Nachrichten austauschen?

allow_to_ask_all = { $handle ->
        [missing] „{ $name }“
       *[other] „@{ $handle } ({ $name })“
    } erlauben, künftig auf { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } mit jedem deiner Fonsos Nachrichten auszutauschen
    .alone = Darf { $handle ->
        [missing] „{ $name }“
       *[other] „@{ $handle } ({ $name })“
    } künftig auf { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } mit jedem deiner Fonsos Nachrichten austauschen?

connect_bot = { $bot ->
        [missing] einen neuen { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        }-Bot
       *[other] den { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        }-Bot „{ $bot }“
    } mit { $fonso ->
        [missing] { $fonso_id ->
            [missing] einem Fonso
           *[other] dem Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } verbinden
    .alone = { $bot ->
        [missing] Einen neuen { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        }-Bot
       *[other] Den { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        }-Bot „{ $bot }“
    } mit { $fonso ->
        [missing] { $fonso_id ->
            [missing] einem Fonso
           *[other] dem Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } verbinden?

connect_slack_workspace = deinen Slack-Arbeitsbereich mit „{ -chat-bots }“ verbinden
    .alone = Deinen Slack-Arbeitsbereich mit „{ -chat-bots }“ verbinden?

make_chat_code = dein eigenes Konto bei { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } mit dem Bot „{ $bot }“ für { $fonso ->
        [missing] { $fonso_id ->
            [missing] einen Fonso
           *[other] den Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } verknüpfen
    .alone = Dein eigenes Konto bei { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } mit dem Bot „{ $bot }“ für { $fonso ->
        [missing] { $fonso_id ->
            [missing] einen Fonso
           *[other] den Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } verknüpfen?

set_up_slack_bot = den Slack-Bot für { $fonso ->
        [missing] { $fonso_id ->
            [missing] einen Fonso
           *[other] den Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } einrichten
    .alone = Den Slack-Bot für { $fonso ->
        [missing] { $fonso_id ->
            [missing] einen Fonso
           *[other] den Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } einrichten?

switch_on_bot = den { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    }-Bot „{ $bot }“ für { $fonso ->
        [missing] { $fonso_id ->
            [missing] einen Fonso
           *[other] den Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } einschalten
    .alone = Den { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    }-Bot „{ $bot }“ für { $fonso ->
        [missing] { $fonso_id ->
            [missing] einen Fonso
           *[other] den Fonso mit der ID „{ $fonso_id }“
        }
       *[other] { $fonso }
    } einschalten?
