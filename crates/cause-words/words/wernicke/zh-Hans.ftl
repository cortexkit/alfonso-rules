switch_on_bots = { $count ->
        [0] 从备份恢复的机器人已关闭。
       *[other] 从备份恢复的 { $count } 个机器人已关闭。
    }
    .help = 要开启机器人，请打开对应 Fonso 的详情页，再打开“机器人关联”。请先确保旧电脑不再使用这个机器人。

allow_to_ask = 允许 { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } 上的{ $handle ->
        [missing] “{ $name }”
       *[other] “@{ $handle }（{ $name }）”
    }今后{ $fonso ->
        [missing] { $fonso_id ->
            [missing] 给一个 Fonso 发消息
           *[other] 给 ID 为“{ $fonso_id }”的 Fonso 发消息
        }
       *[other] 给 { $fonso } 发消息
    }并获得回复
    .alone = 允许 { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } 上的{ $handle ->
        [missing] “{ $name }”
       *[other] “@{ $handle }（{ $name }）”
    }今后{ $fonso ->
        [missing] { $fonso_id ->
            [missing] 给一个 Fonso 发消息
           *[other] 给 ID 为“{ $fonso_id }”的 Fonso 发消息
        }
       *[other] 给 { $fonso } 发消息
    }并获得回复吗？

allow_to_ask_all = 允许 { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } 上的{ $handle ->
        [missing] “{ $name }”
       *[other] “@{ $handle }（{ $name }）”
    }今后给你的所有 Fonso 发消息并获得回复
    .alone = 允许 { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } 上的{ $handle ->
        [missing] “{ $name }”
       *[other] “@{ $handle }（{ $name }）”
    }今后给你的所有 Fonso 发消息并获得回复吗？

connect_bot = { $bot ->
        [missing] 将一个新的 { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } 机器人
       *[other] 将 { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } 机器人“{ $bot }”
    }{ $fonso ->
        [missing] { $fonso_id ->
            [missing] 连接到一个 Fonso
           *[other] 连接到 ID 为“{ $fonso_id }”的 Fonso
        }
       *[other] 连接到 { $fonso }
    }
    .alone = { $bot ->
        [missing] 将一个新的 { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } 机器人
       *[other] 将 { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } 机器人“{ $bot }”
    }{ $fonso ->
        [missing] { $fonso_id ->
            [missing] 连接到一个 Fonso 吗？
           *[other] 连接到 ID 为“{ $fonso_id }”的 Fonso 吗？
        }
       *[other] 连接到 { $fonso } 吗？
    }

connect_slack_workspace = 将你的 Slack 工作区连接到“{ -chat-bots }”
    .alone = 将你的 Slack 工作区连接到“{ -chat-bots }”吗？

make_chat_code = 将你自己的 { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } 账户{ $fonso ->
        [missing] { $fonso_id ->
            [missing] 与一个 Fonso 的
           *[other] 与 ID 为“{ $fonso_id }”的 Fonso 的
        }
       *[other] 与 { $fonso } 的
    }机器人“{ $bot }”关联
    .alone = 将你自己的 { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } 账户{ $fonso ->
        [missing] { $fonso_id ->
            [missing] 与一个 Fonso 的
           *[other] 与 ID 为“{ $fonso_id }”的 Fonso 的
        }
       *[other] 与 { $fonso } 的
    }机器人“{ $bot }”关联吗？

set_up_slack_bot = { $fonso ->
        [missing] { $fonso_id ->
            [missing] 给一个 Fonso 设置
           *[other] 给 ID 为“{ $fonso_id }”的 Fonso 设置
        }
       *[other] 给 { $fonso } 设置
    } Slack 机器人
    .alone = { $fonso ->
        [missing] { $fonso_id ->
            [missing] 给一个 Fonso 设置
           *[other] 给 ID 为“{ $fonso_id }”的 Fonso 设置
        }
       *[other] 给 { $fonso } 设置
    } Slack 机器人吗？

switch_on_bot = { $fonso ->
        [missing] { $fonso_id ->
            [missing] 开启一个 Fonso 的
           *[other] 开启 ID 为“{ $fonso_id }”的 Fonso 的
        }
       *[other] 开启 { $fonso } 的
    } { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } 机器人“{ $bot }”
    .alone = { $fonso ->
        [missing] { $fonso_id ->
            [missing] 开启一个 Fonso 的
           *[other] 开启 ID 为“{ $fonso_id }”的 Fonso 的
        }
       *[other] 开启 { $fonso } 的
    } { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } 机器人“{ $bot }”吗？
