post_sending = 正在发送…

cant_reach = { $computer ->
     [here] 无法连接这台电脑
     [unnamed] 无法连接那台电脑
    *[other] 无法连接 { $computer }
}

post_cant_reach_text = { $computer ->
     [here] Alfonso 无法连接这台电脑上的一项服务，会继续尝试。
     [unnamed] { $device ->
             [android_phone] 这部手机目前无法连接那台电脑。它会继续尝试，连接成功后就会发送消息。
             [iphone] 这部 iPhone 目前无法连接那台电脑。它会继续尝试，连接成功后就会发送消息。
             [ipad] 这台 iPad 目前无法连接那台电脑。它会继续尝试，连接成功后就会发送消息。
            *[computer] 这台电脑目前无法连接那台电脑。它会继续尝试，连接成功后就会发送消息。
        }
    *[other] { $device ->
             [android_phone] 这部手机目前无法连接 { $computer }。它会继续尝试，连接成功后就会发送消息。
             [iphone] 这部 iPhone 目前无法连接 { $computer }。它会继续尝试，连接成功后就会发送消息。
             [ipad] 这台 iPad 目前无法连接 { $computer }。它会继续尝试，连接成功后就会发送消息。
            *[computer] 这台电脑目前无法连接 { $computer }。它会继续尝试，连接成功后就会发送消息。
        }
}

post_offline = 没有互联网连接

post_offline_text = { $device ->
     [android_phone] 这部手机未联网。恢复联网后，消息就会发出。
     [iphone] 这部 iPhone 未联网。恢复联网后，消息就会发出。
     [ipad] 这台 iPad 未联网。恢复联网后，消息就会发出。
    *[computer] 这台电脑未联网。恢复联网后，消息就会发出。
}

post_not_ready = { $computer ->
     [here] 这台电脑尚未就绪
     [unnamed] 那台电脑尚未就绪
    *[other] { $computer } 尚未就绪
}

post_not_ready_text = { $computer ->
     [here] 这台电脑上有一项服务正在启动或正忙。服务就绪后，消息就会发出。
     [unnamed] 那台电脑上有一项服务正在启动或正忙。服务就绪后，消息就会发出。
    *[other] { $computer } 上有一项服务正在启动或正忙。服务就绪后，消息就会发出。
}

post_sends_when_it_can = { $reason }一旦可以发送，消息就会发出。

post_computer_restored = { $computer ->
     [here] 正在从备份中恢复这台电脑
     [unnamed] 正在从备份中恢复那台电脑
    *[other] 正在从备份中恢复 { $computer }
}

post_computer_restored_text = 恢复完成后，你的消息就会发出。

post_dropped = 尚未收到确认

post_dropped_text = { $device ->
    [android_phone] 消息可能已经送达。这部手机会继续尝试发送，Fonso 不会收到重复的消息。
    [iphone] 消息可能已经送达。这部 iPhone 会继续尝试发送，Fonso 不会收到重复的消息。
    [ipad] 消息可能已经送达。这台 iPad 会继续尝试发送，Fonso 不会收到重复的消息。
    *[computer] 消息可能已经送达。这台电脑会继续尝试发送，Fonso 不会收到重复的消息。
}

post_dropped_room = { $device ->
    [android_phone] 消息可能已经送达。这部手机会继续尝试发送，消息不会重复出现。
    [iphone] 消息可能已经送达。这部 iPhone 会继续尝试发送，消息不会重复出现。
    [ipad] 消息可能已经送达。这台 iPad 会继续尝试发送，消息不会重复出现。
    *[computer] 消息可能已经送达。这台电脑会继续尝试发送，消息不会重复出现。
}

post_waiting_fonso = 正在等待 Fonso

post_place_text = { $device ->
     [android_phone] { $recipient ->
             [unnamed] 这部手机正在查找{ $recipient }在哪台电脑上。
            *[other] 这部手机正在查找 { $recipient } 在哪台电脑上。
        }
     [iphone] { $recipient ->
             [unnamed] 这部 iPhone 正在查找{ $recipient }在哪台电脑上。
            *[other] 这部 iPhone 正在查找 { $recipient } 在哪台电脑上。
        }
     [ipad] { $recipient ->
             [unnamed] 这台 iPad 正在查找{ $recipient }在哪台电脑上。
            *[other] 这台 iPad 正在查找 { $recipient } 在哪台电脑上。
        }
    *[computer] { $recipient ->
             [unnamed] 这台电脑正在查找{ $recipient }在哪台电脑上。
            *[other] 这台电脑正在查找 { $recipient } 在哪台电脑上。
        }
}

post_move_text = { $recipient ->
     [unnamed] { $recipient }正在迁移。迁移完成后，你的消息就会发出。
    *[other] { $recipient } 正在迁移。迁移完成后，你的消息就会发出。
}

post_agree = { $recipient ->
     [unnamed] { $recipient }现已在另一台电脑上
    *[other] { $recipient } 现已在另一台电脑上
}

post_agree_text = { $computer ->
     [here] { $recipient ->
             [unnamed] 这条消息原本要发往另一台电脑。要将它发送给这台电脑上的{ $recipient }吗？
            *[other] 这条消息原本要发往另一台电脑。要将它发送给这台电脑上的 { $recipient } 吗？
        }
     [unnamed] { $recipient ->
             [unnamed] 这条消息原本要发往另一台电脑。要将它发送到{ $recipient }现在所在的电脑吗？
            *[other] 这条消息原本要发往另一台电脑。要将它发送到 { $recipient } 现在所在的电脑吗？
        }
    *[other] { $recipient ->
             [unnamed] 这条消息原本要发往另一台电脑。要将它发送给 { $computer } 上的{ $recipient }吗？
            *[other] 这条消息原本要发往另一台电脑。要将它发送给 { $computer } 上的 { $recipient } 吗？
        }
}

post_waiting_account = 正在等待可用的账户

post_waiting_models = 正在等待 AI 模型列表

post_keeps_trying = { $reason }到 { $time } 就会停止尝试。

post_sends_at = { $reason }下次尝试：{ $time }。

short_limit = 已达使用上限。
short_busy = 账户正忙。
short_no_account = 暂无空闲账户。

post_limit = 这个 Fonso 的账户已达到用量限额。

post_busy_account = 这个 Fonso 的账户正忙着处理其他回复。

post_no_account_now = 目前还没有账户可以处理这条消息。

post_busy = { $computer ->
     [here] 这台电脑上有一项服务正在启动或正忙。
     [unnamed] 那台电脑上有一项服务正在启动或正忙。
    *[other] { $computer } 上有一项服务正在启动或正忙。
}

post_models_withdrawn = CortexKit 不再信任当前的 AI 模型列表。

post_models_unchecked = { $computer ->
     [here] 这台电脑目前无法检查 AI 模型列表。
     [unnamed] 那台电脑目前无法检查 AI 模型列表。
    *[other] { $computer } 目前无法检查 AI 模型列表。
}

post_models_changed = AI 模型列表刚刚有了变化。

post_models_other = 目前无法使用 AI 模型列表。

post_files = 正在发送文件…

post_storage = { $device ->
     [android_phone] 这部手机目前无法保存任何内容
     [iphone] 这部 iPhone 目前无法保存任何内容
     [ipad] 这台 iPad 目前无法保存任何内容
    *[computer] 这台电脑目前无法保存任何内容
}

post_storage_text = 消息保存后才能发出。

post_restarting = 这个 Fonso 的程序正在重新启动。你的消息会等它准备好。

post_vault = { $computer ->
     [here] 目前无法连接这台电脑上的“{ -credential-vault }”。
     [unnamed] 目前无法连接那台电脑上的“{ -credential-vault }”。
    *[other] 目前无法连接 { $computer } 上的“{ -credential-vault }”。
}

post_waiting_asleep = { $recipient ->
     [unnamed] 这条消息会等到{ $recipient }结束休眠。
    *[other] 这条消息会等到 { $recipient } 结束休眠。
}

post_vault_blocked = { $computer ->
     [here] 这台电脑上的“{ -credential-vault }”已锁定或仍在启动。
     [unnamed] 那台电脑上的“{ -credential-vault }”已锁定或仍在启动。
    *[other] { $computer } 上的“{ -credential-vault }”已锁定或仍在启动。
}

post_restore_wait = { $reason }聊天恢复后，你的消息就会发出。

post_reply_wait = { $reason }上一条回复继续后，你的消息就会发出。

post_spend_check = 正在等待：目前无法检查你的支出。

post_hub = 正在等待共享聊天室的电脑

post_taken_waits = { $computer ->
     [here] { $recipient ->
             [unnamed] 这台电脑已收到消息，会尽快交给{ $recipient }。
            *[other] 这台电脑已收到消息，会尽快交给 { $recipient }。
        }
     [unnamed] { $recipient ->
             [unnamed] 那台电脑已收到消息，会尽快交给{ $recipient }。
            *[other] 那台电脑已收到消息，会尽快交给 { $recipient }。
        }
    *[other] { $recipient ->
             [unnamed] { $computer } 已收到消息，会尽快交给{ $recipient }。
            *[other] { $computer } 已收到消息，会尽快交给 { $recipient }。
        }
}

details_paused = 已暂停
