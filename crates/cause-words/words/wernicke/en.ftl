### Chat Bots lets people write to a Fonso in Slack, Discord and Telegram. A Fonso is an AI partner of the person, and it works with the person’s computer and accounts.

# Bots came back with a backup on a new computer. They stay off until the person switches each of them on, because the old computer may still run them, and then both would answer. “Bot links” is a page of the app; use its name in this language. $count: how many bots.
switch_on_bots = { $count ->
        [0] The bots from your backup are switched off.
        [one] { $count } bot from your backup is switched off.
       *[other] { $count } bots from your backup are switched off.
    }
    .help = To switch on a bot, open “Bot links” in its Fonso’s details. Make sure first that the old computer doesn’t use the bot any more.

## The questions of “Verify it’s you”

# Before one of these changes, the computer checks who is there, with a fingerprint or a password. The first form continues “CortexKit is trying to …” in the window of macOS, and `.alone` is the whole question for Windows, Linux and phones. These sentences protect the person, and the window shows at most 200 characters with all names, so keep them short and exact.
#
# The service sends the first form in English, and it’s compared with ours letter for letter. Changing a word here makes the question stay in English.
#
# $service: where the chat is. Their names are the same in every language.
# $fonso: the Fonso’s name, such as “Clio”. If nobody knows it, $fonso_id is there instead, such as “agent-juniper”. The service always sends one of the two. Without both, it’s “a Fonso”.
# $bot: the name that the bot has in the chat, such as “Juniper”.
# Names never get an ending, and no article that would give them a gender.

# A yes lets somebody else write to this Fonso in the chat from now on. The Fonso answers and can do work for them, with the person’s computer and accounts. So “ask” means: write to the Fonso and get answers. It isn’t a single question, and nobody asks for permission here.
# $name and $handle: what that stranger is called in the chat, such as “Sam Ortiz” and “sam_o”. They chose both themselves, and can have chosen words that sound like a part of this question. So a translation puts them between quotation marks, both inside of the same pair. Not everybody has a handle.
allow_to_ask = let { $handle ->
        [missing] { $name }
       *[other] @{ $handle } ({ $name })
    } on { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } ask { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }
    .alone = Let { $handle ->
        [missing] { $name }
       *[other] @{ $handle } ({ $name })
    } on { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } ask { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }?

# The same for every Fonso of the person, not only for those that are in some list or chat right now. So say “all your Fonsos”.
allow_to_ask_all = let { $handle ->
        [missing] { $name }
       *[other] @{ $handle } ({ $name })
    } on { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } ask all Fonsos
    .alone = Let { $handle ->
        [missing] { $name }
       *[other] @{ $handle } ({ $name })
    } on { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } ask all Fonsos?

# A yes connects a bot of Telegram or Discord to this Fonso: the bot then speaks for it there. Mostly the bot has no name yet, and then it’s “a new bot”.
connect_bot = connect { $bot ->
        [missing] a new { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } bot
       *[other] the { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } bot “{ $bot }”
    } to { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }
    .alone = Connect { $bot ->
        [missing] a new { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } bot
       *[other] the { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } bot “{ $bot }”
    } to { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }?

# The workspace in Slack is the person’s own. A yes lets Chat Bots make bots there. “Chat Bots” is the name of this part of CortexKit.
connect_slack_workspace = connect your Slack workspace to { -chat-bots }
    .alone = Connect your Slack workspace to { -chat-bots }?

# The person shows a bot which account in the chat is their own. Whoever has this account counts as the person from then on, so it has to be clear that it’s the person’s account and nobody else’s. The bot belongs to the Fonso that is named last.
make_chat_code = link your account on { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } to the bot “{ $bot }” for { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }
    .alone = Link your account on { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } to the bot “{ $bot }” for { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }?

# A yes makes a bot in Slack for this Fonso, in the workspace that is connected already.
set_up_slack_bot = set up the Slack bot for { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }
    .alone = Set up the Slack bot for { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }?

# The bot came back with a backup and is switched off. A yes starts it on this computer.
switch_on_bot = switch on the { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } bot “{ $bot }” for { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }
    .alone = Switch on the { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } bot “{ $bot }” for { $fonso ->
        [missing] { $fonso_id ->
            [missing] a Fonso
           *[other] the Fonso with the ID “{ $fonso_id }”
        }
       *[other] { $fonso }
    }?
