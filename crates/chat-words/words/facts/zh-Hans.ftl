module_name = { $module ->
    [prefrontal] { -agent-coordination }
    [broca] { -model-runner }
    [thalamus] { -third-party-harnesses }
    [insula] { -usage-limits }
    [claustrum] { -credential-vault }
    [callosum] { -connected-devices }
    [entorhinal] { -fonsos-and-projects }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [occipital] { -chat-views }
    [colliculus] { -voice-and-media }
    [engram] { -backup-and-restore }
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[core] { -cortexkit }
}
chat_kind = { $chat_kind ->
    [thinking] 思考
    [commentary] 工作笔记
    [shell] 命令
    [edits] 编辑
    [reads] 读取和搜索
    [workers] 辅助智能体
    [sent] 发给其他 Fonso 的消息
    [arrivals] 从别处收到的内容
    [rides] 随结果收到的内容
    [housekeeping] 日常整理
   *[other_tools] 其他工具
}
chat_short_thinking = 每段显示三行
chat_short_commentary = 显示一行
chat_short_shell = 不显示输出
chat_short_messages = 每条显示一行
chat_short_rides = 在工具调用上显示标记
chat_stretches = { $stretches ->
    [hidden] 不显示
    [collapsed] 每段一行
    [older] 展开最近一段，更早的每段一行
   *[open] 全部展开
}
chat_level = { $level ->
    [conversation] 对话
    [activity] 活动
    [work] 工作
   *[everything] 所有内容
}
chat_level_conversation = 仅显示消息。{ $agent } 工作时，会用一行文字说明它正在做什么。
chat_level_activity = 显示消息。两条消息之间的每段工作显示为一行，点一下即可展开。
chat_level_work = 展开最近一段工作，逐次显示工具调用，并显示思考过程和“即将移出”标记。更早的每段工作显示为一行。
chat_level_work_no_drops = 展开最近一段工作，逐次显示工具调用，并显示思考过程。更早的每段工作显示为一行。
chat_level_everything = 完整显示每次工具调用，包括日常整理，以及所有思考、时间、token 用量和收到的内容。
chat_width = { $width ->
    [focused] 专注
    [comfortable] 舒适
   *[wide] 宽
}
chat_not_readable = 这段聊天无法在应用中显示。
chat_looking = 正在查找这段聊天…
chat_unsupported = 这个应用无法从服务器读取这段聊天。
chat_not_kept = 这段聊天已不再保留。
chat_archived = { $agent } 已归档。
chat_unlocking = 重新启动后，这段聊天仍在解锁。应用会自动重试。
chat_not_backed_up = { $computer ->
     [here] 这台电脑上找不到这段聊天的消息，备份中也没有。
     [unnamed] 那台电脑上找不到这段聊天的消息，备份中也没有。
    *[other] { $computer } 上找不到这段聊天的消息，备份中也没有。
}
chat_restoring = 正在从备份恢复这段聊天。
chat_restore_folder = { $computer ->
     [here] { $path ->
            [missing] 在这台电脑上为这段聊天选好文件夹后，聊天就会恢复。
           *[other] 在这台电脑上为这段聊天选好文件夹后，聊天就会恢复。原来的文件夹是 { $path }。
        }
     [unnamed] { $path ->
             [missing] 在那台电脑上为这段聊天选好文件夹后，聊天就会恢复。
            *[other] 在那台电脑上为这段聊天选好文件夹后，聊天就会恢复。原来的文件夹是 { $path }。
        }
    *[other] { $path ->
             [missing] 在 { $computer } 上为这段聊天选好文件夹后，聊天就会恢复。
            *[other] 在 { $computer } 上为这段聊天选好文件夹后，聊天就会恢复。原来的文件夹是 { $path }。
        }
}
chat_restore_in_use = { $computer ->
     [here] 备份来源电脑仍在使用这段聊天。那台电脑上的 { -cortexkit } 停止运行后，再过几分钟，这段聊天就会在这里恢复。
     [unnamed] 备份来源电脑仍在使用这段聊天。原电脑上的 { -cortexkit } 停止运行后，再过几分钟，这段聊天就会恢复。
    *[other] 备份来源电脑仍在使用这段聊天。原电脑上的 { -cortexkit } 停止运行后，再过几分钟，这段聊天就会在 { $computer } 上恢复。
}
chat_restore_retrying = 还无法从备份恢复这段聊天。{ -cortexkit } 会继续尝试。
chat_restore_needs_owner = { $computer ->
     [here] 可以在这里阅读这段聊天，但这台电脑上还没有人负责它使用的账户。
     [unnamed] 可以在这里阅读这段聊天，但那台电脑上还没有人负责它使用的账户。
    *[other] 可以在这里阅读这段聊天，但 { $computer } 上还没有人负责它使用的账户。
}
host_note_interrupted = 你停止了上一条回复。
host_note_tool_interrupted = 你在工具调用期间停止了回复。
host_note_continued_after_interruption = 回复中断了，因此已要求这个 Fonso 继续。
host_note_continued_after_restart = 这个 Fonso 的宿主程序重新启动了，因此已要求它继续。
host_note_continued_after_output_limit = 回复达到长度上限，因此已要求这个 Fonso 继续。
host_note_answer_check = 这个 Fonso 还没回复你，所以收到了提醒。
explanation_runner = 运行程序
explanation_plugin = 登录插件
explanation_host = 宿主程序
explanation_provider = 模型提供商
explanation_other = { $source }
message_error_retry = 模型提供商刚才无法回复（{ NUMBER($status) }）。再次发送也许能成功。
message_error_refused = { $status ->
    [missing] 模型提供商拒绝了这个请求。
   *[other] 模型提供商拒绝了这个请求（{ NUMBER($status) }）。
}
message_error_auth = 需要重新登录模型提供商的账户。
message_error_length = 回复达到模型的输出上限，已停止。
message_error_unknown = 这条回复失败了。
reply_was_stopped = 回复没有完成就被停止了。
voice_call_title = 通话 · { $duration }
voice_call_opens = { $began ->
    [missing] 阅读完整对话
   *[other] { $began } · 阅读完整对话
}
voice_call_not_kept = { $began ->
    [missing] 这次通话的内容没有保留。
   *[other] { $began } · 这次通话的内容没有保留。
}
voice_call_heading = { $camera ->
    [on] { $began ->
        [missing] { $duration } · 摄像头已打开
       *[other] { $began } · { $duration } · 摄像头已打开
    }
   *[other] { $began ->
        [missing] { $duration }
       *[other] { $began } · { $duration }
    }
}
voice_call_start_missing = 这次通话的开头未保留。较长的通话只保留最后一段。
run_spending_unchecked = 已停止：无法检查你的支出。
run_spending_paused = 已暂停：已达到支出限额。
run_account_limit = { $time ->
    [missing] 已暂停：账户已达使用上限。
   *[other] 已暂停：账户已达使用上限。下次尝试：{ $time }。
}
fonso_paused = { $time ->
    [missing] 已暂停
   *[other] 已暂停，下次尝试：{ $time }
}
run_sending_again_after = 还没有回复。{ $time } 起可以再次发送。
run_wait_approval = 等待你批准。
run_wait_answer = 等待你回答。
run_wait_person = 等待你操作。
run_wait_until = 正在等待，直到 { $time }。
run_wait_unknown = 正在等待。
run_wait_summary = 正在等待上下文摘要完成。
run_wait_context_room = 正在等待上下文腾出空间。
run_step_limit = 这个 Fonso 达到了步骤上限，因此回复在这里结束。
run_context_full = 这个 Fonso 的上下文已满，因此回复在这里结束。
run_runner_crash = 回复过程中，这个 Fonso 的运行程序重新启动了，因此回复没有完成。
run_interrupted = 回复没有完成就中断了。
run_no_account_yet = 还没有回复：暂时没有账户可用于这次回复。
run_concurrency_full = { $time ->
    [missing] 还没有回复：这个 Fonso 的模型账户正忙着处理其他回复。
   *[other] 还没有回复：这个 Fonso 的模型账户正忙着处理其他回复。会在 { $time } 再次检查账户。
}
run_no_vault = 没有回复：未能连接这个 Fonso 所在电脑上的“{ -credential-vault }”。
run_no_account = 没有回复：这个 Fonso 的账户都无法用于这次回复。
run_out_of_credit = 没有回复：这个 Fonso 的账户余额已用完。
run_attachment_limit = 回复已停止：有附件超出了这个模型能处理的范围。
run_tls_untrusted = 没有回复：无法信任与模型提供商的连接。公司网络或杀毒软件可能正在检查这个连接。
run_tls_expired = 没有回复：连接模型提供商时使用的证书已过期。请检查这个 Fonso 所在电脑的日期和时间。
run_tls_wrong_host = 没有回复：响应来自别处，而非模型提供商。请检查这个 Fonso 所在电脑的网络，例如看看是否有需要登录的页面。
run_proxy_unreachable = 没有回复：这个 Fonso 所在电脑的代理服务器没有响应。请检查那台电脑的网络或代理设置。
run_proxy_refused = 没有回复：这个 Fonso 所在电脑的代理服务器不允许连接模型提供商。网络管理员可以允许连接。
run_proxy_sign_in = 没有回复：这个 Fonso 所在电脑的代理服务器要求登录。请在那台电脑的代理设置中添加登录信息。
run_reasoning_deadline = 回复已停止：模型达到了时间上限。
run_not_checked = 没有回复：{ -cortexkit } 的某个部分未能检查你的消息。
run_scope_ended = 这段聊天与 { -cortexkit } 的连接已结束，因此回复已停止。请发送一条新消息继续聊天。
run_output_limit = 回复已停止：模型连续三次达到输出上限。
run_tool_loop = 回复已停止：这个 Fonso 一直重复同一个操作，得到的结果也一样。
run_provider_refused = 模型提供商拒绝了请求。
run_temporary_failure = 因为暂时出错，回复已停止。
run_provider_auth = 模型提供商要求你重新登录。
run_provider_unavailable = { $time ->
    [missing] 模型提供商的服务目前不可用。
   *[other] 到 { $time } 之前，模型提供商的服务都不可用。
}
run_context_overflow = 这个 Fonso 的上下文容纳不下这条回复。
run_compaction_failed = 这个 Fonso 无法在上下文中腾出空间，因此回复没有开始。
run_plain_failure = 因为出错，回复已停止。
wait_key_refused = 提供商拒绝了密钥。请在“登录与密钥”中检查。
wait_sign_in = { $account ->
    [missing] 等待你登录模型提供商的账户。
   *[other] 等待你登录“{ $account }”。
}
wait_account = { $time ->
    [missing] 正在等待这个 Fonso 的账户可用。
   *[other] 正在等待这个 Fonso 的账户可用。会在 { $time } 重试。
}
wait_concurrency = { $time ->
    [missing] 这个 Fonso 的账户正忙着处理其他回复。正在等待账户可用。
   *[other] 这个 Fonso 的账户正忙着处理其他回复。正在等待账户可用，会在 { $time } 重试。
}
wait_retry = { $time ->
    [missing] 正在等待重试。
   *[other] 正在等待，会在 { $time } 重试。
}
wait_restart = 正在等待这个 Fonso 的运行程序重新启动。
wait_account_search = 正在等待可供这个 Fonso 使用的账户…
wait_network = 这个 Fonso 所在的电脑目前没有连接互联网。恢复连接后会自动继续。
wait_vault = 目前无法连接这个 Fonso 所在电脑上的“{ -credential-vault }”。恢复连接后会自动继续。
wait_compaction = 正在为这个 Fonso 的上下文腾出空间…
wait_context_room = 正在等待这个 Fonso 的上下文腾出空间…
wait_automatic = { $time ->
    [missing] 这个 Fonso 正在等待，之后会自动继续。
   *[other] 这个 Fonso 正在等待，{ $time } 会自动继续。
}
run_sending_again = 再次发送也许能成功。
run_gives_up = 到 { $time } 就会停止尝试。
computer_this_start = 这台电脑
computer_other_start = 另一台电脑
computer_this_within = 这台电脑
computer_other_within = 另一台电脑
model_list_withdrawn = { -cortexkit } 不再信任当前的 AI 模型列表。
model_list_waiting = { $computer } 目前无法检查 AI 模型列表。
model_list_not_sent = { $computer } 未能检查 AI 模型列表。
model_list_changed_before_send = AI 模型列表有变化，这条消息未发送。
model_list_run_stopped = 回复已停止：{ -cortexkit } 不再信任当前的 AI 模型列表。
model_list_run_unchecked = 回复已停止。{ $computer } 未能检查 AI 模型列表。
model_list_run_replaced = AI 模型列表有变化，因此回复已停止。请发送一条新消息继续聊天。
choose_model = 选择模型…
model_gone_sign_in_fonso = { $model_gone_form ->
    [part] 这个 Fonso 的模型已经没有可用的密钥或登录
    [no_answer] 没有回复：这个 Fonso 的模型已经没有可用的密钥或登录。
   *[sentence] 这个 Fonso 的模型已经没有可用的密钥或登录。
}
model_gone_unknown_fonso = { $model_gone_form ->
    [part] 这个 Fonso 的模型已不可用
    [no_answer] 没有回复：这个 Fonso 的模型已不可用。
   *[sentence] 这个 Fonso 的模型已不可用。
}
model_gone_sign_in_session = { $model_gone_form ->
    [part] 这个快速聊天的模型已经没有可用的密钥或登录
    [no_answer] 没有回复：这个快速聊天的模型已经没有可用的密钥或登录。
   *[sentence] 这个快速聊天的模型已经没有可用的密钥或登录。
}
model_gone_unknown_session = { $model_gone_form ->
    [part] 这个快速聊天的模型已不可用
    [no_answer] 没有回复：这个快速聊天的模型已不可用。
   *[sentence] 这个快速聊天的模型已不可用。
}
model_gone_sign_in_provider = { $model_gone_form ->
    [part] { $computer ->
        [missing] 已经没有 { $provider } 的密钥或登录
       *[other] { $computer } 上已经没有 { $provider } 的密钥或登录
    }
    [no_answer] { $computer ->
        [missing] 没有回复：已经没有 { $provider } 的密钥或登录。
       *[other] 没有回复：{ $computer } 上已经没有 { $provider } 的密钥或登录。
    }
   *[sentence] { $computer ->
        [missing] 已经没有 { $provider } 的密钥或登录。
       *[other] { $computer } 上已经没有 { $provider } 的密钥或登录。
    }
}
model_gone_unknown_model = { $model_gone_form ->
    [part] { $computer ->
        [missing] { $model } 已不可用
       *[other] { $model } 在 { $computer } 上已不可用
    }
    [no_answer] { $computer ->
        [missing] 没有回复：{ $model } 已不可用。
       *[other] 没有回复：{ $model } 在 { $computer } 上已不可用。
    }
   *[sentence] { $computer ->
        [missing] { $model } 已不可用。
       *[other] { $model } 在 { $computer } 上已不可用。
    }
}
spend_agent_daily_reached = 已暂停：这个 Fonso 已达到 { $limit } 的每日支出限额。
spend_agent_daily_short = 已暂停：下一步费用可能超过剩余额度。这个 Fonso 的每日支出限额为 { $limit }。
spend_agent_monthly_reached = 已暂停：这个 Fonso 已达到 { $limit } 的每月支出限额。
spend_agent_monthly_short = 已暂停：下一步费用可能超过剩余额度。这个 Fonso 的每月支出限额为 { $limit }。
spend_project_daily_reached = 已暂停：这个项目已达到 { $limit } 的每日支出限额。
spend_project_daily_short = 已暂停：下一步费用可能超过剩余额度。这个项目的每日支出限额为 { $limit }。
spend_project_monthly_reached = 已暂停：这个项目已达到 { $limit } 的每月支出限额。
spend_project_monthly_short = 已暂停：下一步费用可能超过剩余额度。这个项目的每月支出限额为 { $limit }。
spend_sign_in_daily_reached = 已暂停：这个 Fonso 所用的登录已达到 { $limit } 的每日支出限额。
spend_sign_in_daily_short = 已暂停：下一步费用可能超过剩余额度。这个 Fonso 所用登录的每日支出限额为 { $limit }。
spend_sign_in_monthly_reached = 已暂停：这个 Fonso 所用的登录已达到 { $limit } 的每月支出限额。
spend_sign_in_monthly_short = 已暂停：下一步费用可能超过剩余额度。这个 Fonso 所用登录的每月支出限额为 { $limit }。
spend_named_sign_in_daily_reached = 已暂停：名为“{ $name }”的登录已达到 { $limit } 的每日支出限额。
spend_named_sign_in_daily_short = 已暂停：下一步费用可能超过剩余额度。名为“{ $name }”的登录，其每日支出限额为 { $limit }。
spend_named_sign_in_monthly_reached = 已暂停：名为“{ $name }”的登录已达到 { $limit } 的每月支出限额。
spend_named_sign_in_monthly_short = 已暂停：下一步费用可能超过剩余额度。名为“{ $name }”的登录，其每月支出限额为 { $limit }。
spend_overall_daily_reached = 已暂停：总支出已达到你设置的每日支出限额 { $limit }。
spend_overall_daily_short = 已暂停：下一步费用可能超过剩余额度。你的每日总支出限额为 { $limit }。
spend_overall_monthly_reached = 已暂停：总支出已达到你设置的每月支出限额 { $limit }。
spend_overall_monthly_short = 已暂停：下一步费用可能超过剩余额度。你的每月总支出限额为 { $limit }。
spend_counted_today = { $held ->
    [no] 今天已计入 { $total }。
    [unreported] 今天的支出和预留金额合计 { $total }。
   *[tiny] 今天已计入 { $total }，其中预留不到 $0.01。
}
spend_counted_month = { $held ->
    [no] 本月已计入 { $total }。
    [unreported] 本月的支出和预留金额合计 { $total }。
   *[tiny] 本月已计入 { $total }，其中预留不到 $0.01。
}
spend_counted_today_reserved = 今天已计入 { $total }，其中预留 { $reserved }。
spend_counted_month_reserved = 本月已计入 { $total }，其中预留 { $reserved }。
spend_reset_today = 限额已于 { $clock } 重置。
spend_reset_past = 限额已于{ $reset_day } { $clock } 重置。
spend_reset_soon = 限额将在一分钟内重置。
spend_reset_minutes = 限额将在 { NUMBER($minutes) } 分钟后重置。
spend_reset_hours = { $minutes ->
    [0] 限额将在 { NUMBER($hours) } 小时后重置，时间是 { $clock }。
   *[other] 限额将在 { NUMBER($hours) } 小时 { NUMBER($minutes) } 分后重置，时间是 { $clock }。
}
spend_reset_days = 限额将在 { $days } 天后重置，时间是{ $reset_day } { $clock }。
spend_resume_room = 剩余额度足够时会继续。
spend_resume_card = 在卡片上批准后，或剩余额度足够时，就会继续。
spend_pause_offline = { $card ->
    [shown] 已暂停：{ -cortexkit } 无法查看你其他电脑的支出。按你的设置，在它们重新连接之前，付费工作会停下。重新连接后会自动继续，你也可以在卡片上批准，让它继续。
   *[other] 已暂停：{ -cortexkit } 无法查看你其他电脑的支出。按你的设置，在它们重新连接之前，付费工作会停下。重新连接后会自动继续。
}
spend_pause_unknown = { $card ->
    [shown] 已暂停：这项工作目前受支出限额限制。之后会自动继续，你也可以在卡片上批准，让它继续。
   *[other] 已暂停：这项工作目前受支出限额限制。之后会自动继续。
}
spend_worker = 已暂停：支出限额
spend_voice_limit = 未转换为文字：已达到支出限额。
spend_voice_card = 未转换为文字：已达到支出限额。请先在卡片上批准，再试一次。
spend_voice_offline = 未转换为文字：目前无法检查你其他电脑的支出。
spend_voice_unknown = 未转换为文字：目前受支出限额限制。
spend_voice_declined = 未转换为文字：你没有同意支付这笔费用。
spend_voice_key = 未转换为文字：用来付费的密钥已达到它的支出限额。
spend_dictation_limit = 听写已停止：已达到支出限额。
spend_dictation_offline = 听写已停止：目前无法检查你其他电脑的支出。
spend_dictation_unknown = 听写已停止：目前受支出限额限制。
spend_dictation_declined = 听写已停止：你没有同意支付这笔费用。
spend_send_changed = 先前核对支出时用的是另一个密钥或不同的费用。请再次发送这条消息，核对当前费用。
spend_send_declined = 你没有同意支付发送这条消息的费用，因此消息未发送。
spend_send_limit = 消息未发送：已达到支出限额。
spend_send_offline = 消息未发送：目前无法核对你在其他电脑上的支出。
spend_run_changed = 没有回复：先前核对支出时用的是另一个密钥或不同的费用。请发送一条新消息，核对当前费用。
spend_run_declined = 你没有同意支付下一步的费用，因此回复到这里就停止了。
spend_run_limit = 回复已停止：已达到支出限额。
spend_run_offline = 回复已停止：目前无法核对你在其他电脑上的支出。
account_limit = { $window ->
    [five_hour] 没有回复：这个 Fonso 的账户已达到 5 小时用量限额。
    [seven_day] 没有回复：这个 Fonso 的账户已达到每周用量限额。
    [monthly] 没有回复：这个 Fonso 的账户已达到每月用量限额。
    [credit] 没有回复：这个 Fonso 的账户余额已用完。
   *[other] 没有回复：这个 Fonso 的账户已达到用量限额。
}
pool_reset_today = 最近一次账户限额重置已于 { $clock } 发生。
pool_reset_past = 最近一次账户限额重置已于{ $reset_day } { $clock } 发生。
pool_reset_soon = 距下次账户限额重置不到一分钟。
pool_reset_minutes = 距下次账户限额重置还有 { NUMBER($minutes) } 分钟。
pool_reset_hours = { $minutes ->
    [0] 距下次账户限额重置还有 { NUMBER($hours) } 小时，重置时间为 { $clock }。
   *[other] 距下次账户限额重置还有 { NUMBER($hours) } 小时 { NUMBER($minutes) } 分钟，重置时间为 { $clock }。
}
pool_reset_days = 距下次账户限额重置还有 { $days } 天，重置时间为{ $reset_day } { $clock }。

account_reset_today = 限额已于 { $clock } 重置。
account_reset_past = 限额已于{ $reset_day } { $clock } 重置。
account_reset_soon = 限额将在一分钟内重置。
account_reset_minutes = 限额将在 { NUMBER($minutes) } 分钟后重置。
account_reset_hours = { $minutes ->
    [0] 限额将在 { NUMBER($hours) } 小时后重置，时间是 { $clock }。
   *[other] 限额将在 { NUMBER($hours) } 小时 { NUMBER($minutes) } 分后重置，时间是 { $clock }。
}
account_reset_days = 限额将在 { $days } 天后重置，时间是{ $reset_day } { $clock }。
retry_now = 正在重试…
retry_after = { $attempt ->
    [missing] { $span }后重试。
   *[other] { $span }后重试。第 { NUMBER($attempt) } 次尝试。
}
spend_check_unsent = 无法检查你的支出，因此没有发送。
spend_check_wait = { $time ->
    [missing] 正在等待：目前无法检查你的支出。
   *[other] 正在等待：目前无法检查你的支出。到 { $time } 就会停止尝试。
}
spending_unsettled_wait = 正在等待：之前的支出仍在汇总。
spend_check_attention = 可能需要查看一下“{ -spending-tracker }”的状态。如果停用它，工作会继续，但不受支出限额限制。
send_folder_gone = { $path ->
    [missing] 这段聊天的文件夹已不存在。请将文件夹放回原处，然后再次发送。
   *[other] 这段聊天使用的文件夹 { $path } 已不存在。请将文件夹放回原处，然后再次发送。
}
send_waits_for_wake = 这条消息会等到 { $agent } 结束休眠。
send_waits_for_runner = 运行程序正在重新启动。准备好后，就会开始处理你的消息。
send_waits_for_vault = 目前无法连接这个 Fonso 所在电脑上的“{ -credential-vault }”。恢复后，就会开始处理你的消息。
send_hold_line = { $until ->
    [vault] 正在等待“{ -credential-vault }”
    [restore] 正在等待这段聊天恢复
   *[other] 正在等待上一条回复
}
send_hold_vault = { $computer ->
     [here] 保险库在这个 Fonso 所在的电脑上已锁定，或仍在启动。保险库就绪后，你的消息会自动发出。
     [unnamed] 那台电脑上的“{ -credential-vault }”已锁定或仍在启动。保险库就绪后，你的消息就会发出。
    *[other] { $computer } 上的“{ -credential-vault }”已锁定或仍在启动。保险库就绪后，你的消息就会发出。
}
send_hold_auth = { $hold_form ->
    [part] 这个 Fonso 的上一条回复已暂停，等它的登录或密钥恢复可用后才会继续
   *[sentence] { $fonso ->
             [missing] 这个 Fonso 的上一条回复已暂停，等它的登录或密钥恢复可用后才会继续。
            *[other] { $fonso } 的上一条回复已暂停，等它的登录或密钥恢复可用后才会继续。
        }
}
send_hold_account = { $hold_form ->
    [part] 这个 Fonso 的上一条回复已暂停，等有模型账户可用后才会继续
   *[sentence] { $fonso ->
             [missing] 这个 Fonso 的上一条回复已暂停，等有模型账户可用后才会继续。
            *[other] { $fonso } 的上一条回复已暂停，等有模型账户可用后才会继续。
        }
}
send_hold_spending = { $hold_form ->
    [part] 由于支出限额，这个 Fonso 的上一条回复已暂停
   *[sentence] { $fonso ->
             [missing] 由于支出限额，这个 Fonso 的上一条回复已暂停。
            *[other] 由于支出限额，{ $fonso } 的上一条回复已暂停。
        }
}
send_hold_spend_check = { $hold_form ->
    [part] 这个 Fonso 的上一条回复正在等待，直到可以检查你的支出
   *[sentence] 这个 Fonso 的上一条回复正在等待，直到可以检查你的支出。
}
send_hold_spending_unsettled = { $hold_form ->
    [part] 这个 Fonso 的上一条回复正在等待，直到之前的支出汇总完成
   *[sentence] 这个 Fonso 的上一条回复正在等待，直到之前的支出汇总完成。
}
send_hold_tool = { $hold_form ->
    [part] 这个 Fonso 的上一条回复正在等待你批准
   *[sentence] { $fonso ->
             [missing] 这个 Fonso 的上一条回复正在等待你批准。
            *[other] { $fonso } 的上一条回复正在等待你批准。
        }
}
send_hold_restart = { $hold_form ->
    [part] 重新启动后，这个 Fonso 的上一条回复会继续
   *[sentence] { $fonso ->
             [missing] 重新启动后，这个 Fonso 的上一条回复会继续。
            *[other] 重新启动后，{ $fonso } 的上一条回复会继续。
        }
}
send_hold_unknown = { $hold_form ->
    [part] 这个 Fonso 的上一条回复已暂停
   *[sentence] { $fonso ->
             [missing] 这个 Fonso 的上一条回复已暂停。
            *[other] { $fonso } 的上一条回复已暂停。
        }
}
read_refused_permission = { $item ->
    [missing] 这台电脑不允许这个应用读取这段聊天。
   *[other] 这台电脑不允许这个应用读取{ $item }。
}
read_refused_unsupported = { $item ->
    [missing] 这台电脑上的“{ $service }”还无法提供这段聊天。
   *[other] 这台电脑上的“{ $service }”还无法提供{ $item }。
}
read_refused_gone = { $item ->
    [missing] “{ $service }”中已经没有这段聊天。
   *[other] “{ $service }”中已经没有{ $item }。
}
read_refused_busy = “{ $service }”目前正忙。应用会自动重试。
read_refused_other = { $item ->
    [missing] “{ $service }”未能提供这段聊天。
   *[other] “{ $service }”未能提供{ $item }。
}
ask_recipient_asked = { $recipient ->
    [missing] 已向另一个 Fonso 提问
   *[other] 已向 { $recipient } 提问
}
ask_recipient_waits = { $recipient ->
    [missing] 等待另一个 Fonso 回答
   *[other] 等待 { $recipient } 回答
}
ask_recipient_answered = { $recipient ->
    [missing] { $option ->
        [missing] 另一个 Fonso 已回答
       *[other] 另一个 Fonso 已回答 · { $option }
    }
   *[other] { $option ->
        [missing] { $recipient } 已回答
       *[other] { $recipient } 已回答 · { $option }
    }
}
ask_person_answered = { $option ->
    [missing] 你已回答
   *[other] 你已回答 · { $option }
}
ask_not_yours = { $recipient ->
    [missing] { $asker } 问的是另一个 Fonso，不是你。由那个 Fonso 来回答。
   *[other] { $asker } 问的是 { $recipient }，不是你。由 { $recipient } 来回答。
}
ask_checking = 正在检查…
ask_not_filed = 这个问题没有提交成功。
ask_open = 等待你回答
ask_pruned = 已关闭
ask_dismissed = 已关闭，未回答
ask_cancelled = 已取消
ask_form_default = 没有回答 · 已按推荐的回答继续
ask_question_default = { $option ->
    [missing] 没有回答 · 已继续
   *[other] 没有回答 · 已按 { $option } 继续
}
context_unreadable = 应用无法读取“{ -context-and-memory-manager }”的响应：{ $error }
step_no_reply_saved = 没有已保存的回复
step_no_reply_saved_detail = 宿主程序没有为这个步骤保存回复，因此运行程序写入了这条空记录。
step_written_by_runner = 由运行程序写入
step_written_by_runner_detail = 这条空记录由运行程序写入。原因：{ $code }。
step_failed_no_reply = 失败，没有回复
step_error_retry = 失败：模型提供商刚才无法回复（{ NUMBER($status) }）。再次发送也许能成功。
step_error_refused = { $status ->
    [missing] 失败：模型提供商拒绝了这个请求。
   *[other] 失败：模型提供商拒绝了这个请求（{ NUMBER($status) }）。
}
step_error_auth = 失败：需要重新登录模型提供商的账户。
step_error_stopped = 失败：回复没有完成就被停止了。
step_error_length = 失败：回复达到模型的输出上限，已停止。
step_error_unknown = 失败，原因不明。
full_call_unreadable = 无法读取完整的工具调用。
full_call_missing = 宿主程序没有返回完整的工具调用。
full_message_missing = 宿主程序没有返回这条消息。
decimal_with_point = 请使用小数点：{ $number }
file_text = 文本文件
file_markdown = Markdown 文件
file_pdf = PDF
file_image = 图片
file_unknown = 文件
spoken_on = { $action } { $target }
spoken_about = { $action }：{ $target }
open_conversation = { $peer ->
    [missing] 打开对话
   *[other] 打开与 { $peer } 的对话
}
open_room = { $room ->
    [missing] 打开聊天室的第 { NUMBER($sequence) } 条消息
   *[other] 打开 #{ $room } 的第 { NUMBER($sequence) } 条消息
}
open_worker = 打开辅助智能体的窗口
open_command_report = 查看命令报告
open_ask = 打开问题
open_approval = 打开批准请求
open_notice = 查看提示
model_fallback_label = 由 { $answering } 代替 { $requested } 回复
model_fallback_unspecified = 由 { $answering } 代替 { $requested } 回复。
model_fallback_this = { $cyber ->
    [reported] { $requested } 出于网络安全考虑拒绝了这项请求，之后由 { $answering } 回复。
   *[other] { $requested } 拒绝了这项请求，之后由 { $answering } 回复。
}
model_fallback_earlier = { $cyber ->
    [reported] { $requested } 出于网络安全考虑拒绝了先前的一项请求，之后由 { $answering } 回复。
   *[other] { $requested } 拒绝了先前的一项请求，之后由 { $answering } 回复。
}
