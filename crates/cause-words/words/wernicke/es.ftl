switch_on_bots = { $count ->
        [0] Los bots de tu copia de seguridad están desactivados.
        [one] { $count } bot de tu copia de seguridad está desactivado.
        [many] { $count } de bots de tu copia de seguridad están desactivados.
       *[other] { $count } bots de tu copia de seguridad están desactivados.
    }
    .help = Para activar un bot, abre «Vínculos de bots» en los detalles de su Fonso. Antes, asegúrate de que el equipo anterior ya no use ese bot.

allow_to_ask = permitir a { $handle ->
        [missing] «{ $name }»
       *[other] «@{ $handle } ({ $name })»
    } chatear desde ahora por { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } con { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
        *[other] { $fonso }
    }
    .alone = ¿Permitir a { $handle ->
        [missing] «{ $name }»
       *[other] «@{ $handle } ({ $name })»
    } chatear desde ahora por { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } con { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
        *[other] { $fonso }
    }?

allow_to_ask_all = permitir a { $handle ->
        [missing] «{ $name }»
       *[other] «@{ $handle } ({ $name })»
    } chatear desde ahora por { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } con cada uno de tus Fonsos
    .alone = ¿Permitir a { $handle ->
        [missing] «{ $name }»
       *[other] «@{ $handle } ({ $name })»
    } chatear desde ahora por { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } con cada uno de tus Fonsos?

connect_bot = conectar { $bot ->
        [missing] un nuevo bot de { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        }
       *[other] el bot de { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } «{ $bot }»
    } con { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
       *[other] { $fonso }
    }
    .alone = ¿Conectar { $bot ->
        [missing] un nuevo bot de { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        }
       *[other] el bot de { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } «{ $bot }»
    } con { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
       *[other] { $fonso }
    }?

connect_slack_workspace = conectar tu espacio de trabajo de Slack con «{ -chat-bots }»
    .alone = ¿Conectar tu espacio de trabajo de Slack con «{ -chat-bots }»?

make_chat_code = vincular tu propia cuenta de { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } con el bot «{ $bot }» para { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
       *[other] { $fonso }
    }
    .alone = ¿Vincular tu propia cuenta de { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } con el bot «{ $bot }» para { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
       *[other] { $fonso }
    }?

set_up_slack_bot = configurar el bot de Slack para { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
       *[other] { $fonso }
    }
    .alone = ¿Configurar el bot de Slack para { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
       *[other] { $fonso }
    }?

switch_on_bot = activar el bot de { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } «{ $bot }» para { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
       *[other] { $fonso }
    }
    .alone = ¿Activar el bot de { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } «{ $bot }» para { $fonso ->
        [missing] { $fonso_id ->
            [missing] un Fonso
           *[other] el Fonso cuyo ID es «{ $fonso_id }»
        }
       *[other] { $fonso }
    }?
