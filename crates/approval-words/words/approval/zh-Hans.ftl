act_decline = 拒绝
approval_access_added = 已添加访问权限
approval_allowed = 已允许
approval_already = 已回答：“{ $choice }”
approval_always_allowed = 已设为始终允许
approval_asked_on = { $home ->
    [unnamed] 请求来自电脑
   *[other] 请求来自 { $home }
}
approval_away = { $home ->
    [unnamed] 电脑恢复响应后，这个批准请求就会打开。
   *[other] { $home } 恢复响应后，这个批准请求就会打开。
}
approval_by_fonso = 一个 Fonso 已回答：“{ $choice }”
approval_continue = 请在 { COUNTDOWN($until) } 内回答，以便现在继续
approval_declined = 已拒绝
approval_elsewhere = 请在另一台设备上回答。
approval_end_unknown = 这个请求仍可回答。{ WORDS($device, -this-device-cannot) }确定它何时过期。
approval_everywhere = 在所有电脑上
approval_expired = 已过期
approval_expired_unanswered = 已过期，没有得到回答
approval_expires_in = { COUNTDOWN($until) } 后过期
approval_filed_by = 来自“{ $part }”
approval_fonso_allowed = 一个 Fonso 已允许
approval_fonso_decides = 这个请求由一个 Fonso 决定。你不需要做任何事。
approval_fonso_declined = 一个 Fonso 已拒绝
approval_gone = 这个批准请求不可用
approval_gone_from = { $home ->
    [unnamed] 电脑上已经没有这个请求。它可能已得到回答、已撤回或已过期。
   *[other] { $home } 上已经没有这个请求。它可能已得到回答、已撤回或已过期。
}
approval_informs = 这里不需要回答。请看下面的详细信息，了解该怎么做。
approval_needed = 需要批准
approval_not_built = 这个版本的 Alfonso 无法允许这类请求。你仍可以拒绝。
approval_not_known = { $home ->
    [unnamed] 不清楚这个请求是否已允许。请在电脑上查看。
   *[other] 不清楚这个请求是否已允许。请在 { $home } 上查看。
}
approval_on = { $home ->
    [unnamed] 在电脑上
   *[other] 在 { $home } 上
}
approval_only_no = 这个请求只能拒绝。
approval_open_newer = 打开较新的请求
approval_open_permissions = 打开“权限”
approval_opening = 正在打开批准请求
approval_other_device = 已在另一台设备上回答：“{ $choice }”
approval_other_device_allowed = 已在另一台设备上允许
approval_other_device_declined = 已在另一台设备上拒绝
approval_person_stopped = 你在回答前按了“停止”
approval_recorded = 批准已记录
approval_replaced = 这个请求已被较新的请求取代
approval_sending = 正在发送你的回答…
approval_sign_in_on = { $home ->
    [unnamed] 请在电脑上登录
   *[other] 请在 { $home } 上登录
}
approval_silence = 如果你不回答：“{ $choice }”
approval_trial = 试运行的结果
approval_unclear = 已回答，但这个应用无法说明选择了什么
approval_unsure = 正在检查你的回答是否送达…
approval_verifying = 正在等待你验证身份…
approval_withdrawn = 在你回答之前已撤回
approval_worker_title = 辅助智能体的任务：“{ $text }”
approval_you_allowed = 你已允许
approval_you_chose = 你选择了：“{ $choice }”
approval_you_declined = 你已拒绝
cant_reach = { $home ->
    [unnamed] 无法连接电脑
   *[other] 无法连接 { $home }
}
capabilities_title = 它能做什么
check_line = { $who } · “{ $choice }” · { $place }
check_line_nobody = “{ $choice }” · { $place }
check_on = { $home ->
    [unnamed] 在电脑上
   *[other] 在 { $home } 上
}
check_title = 请验证身份
choice_always = 始终允许
choice_for_now = 允许
choice_then_a_tap = 从此以后，像这样的日常权限只需轻点一下就能允许。
choice_unreadable = 这个版本的 Alfonso 无法读取这个选项。
comparison_rest = 其他内容都与 { $version } 相同。
comparison_rest_quoted = 其他内容都与“{ $version }”相同。
comparison_title = 有哪些变化
details = 详细信息
entry_added = 新增
entry_changed = 更改
entry_removed = 移除
escape_keeps_running = 如果允许，它会在后台继续运行。
escape_lookalikes = 带下划线的字符可能与其他字符很像。请先仔细检查，再轻点“运行一次”。
escape_lookalikes_always = 带下划线的字符可能与其他字符很像。请先仔细检查，再轻点“运行一次”或“始终允许…”。
escape_lookalikes_only = 带下划线的字符可能与其他字符很像。
escape_title = 要在沙盒之外运行一条命令吗？
escape_warning = 在沙盒之外运行，可以完全访问你的凭据和文件。
field_cleared = 你输入的内容已从这个屏幕上清除，请重新输入。
field_sealed = { $home ->
    [unnamed] 已在{ WORDS($device, -this-device-on) }加密。只有那台电脑上的 { $requester } 能打开。
   *[other] 已在{ WORDS($device, -this-device-on) }加密。只有 { $home } 上的 { $requester } 能打开。
}
field_sealed_nobody = { $home ->
    [unnamed] 已在{ WORDS($device, -this-device-on) }加密。只有那台电脑能打开。
   *[other] 已在{ WORDS($device, -this-device-on) }加密。只有 { $home } 能打开。
}
field_too_long = 内容太长，这个请求无法接受。
field_type_first = 请先输入内容。
field_type_here = 在这里输入
install_you_allow = 你将允许的内容
line_changed = 请求已更改。请重新查看。
line_choice_gone = 在你选择时，这个请求有了变化。“{ $choice }”已不在其中，你选择的其他项仍保留。
line_choices_gone = 在你选择时，这个请求有了变化。{ $choices }已不在其中，你选择的其他项仍保留。
line_choices_gone_unnamed = 在你选择时，这个请求有了变化。你选择的 { $count } 项已不在其中，其他项仍保留。
line_confirmation_now_needed = 没有批准任何内容。这个请求现在需要你验证身份。
line_key_gone = { $device ->
    [android_phone] Android 已删除这部手机的批准密钥，原因可能是锁屏密码有了更改。请重新设置批准功能。
   *[other] { WORDS($device, -this-device-cannot) }再使用自己的批准密钥。请重新设置批准功能。
}
line_no_check = { WORDS($device, -this-device-cannot) }验证你的身份。请再试一次。
line_no_finger = 在{ WORDS($device, -this-device-on) }验证身份需要指纹或面容，只有{ WORDS($device, -screen-lock) }还不够。请在{ WORDS($device, -device-settings) }中添加。
line_no_screen_lock = { WORDS($device, -this-device-on) }没有设定{ WORDS($device, -screen-lock) }，因此无法验证你的身份。请在{ WORDS($device, -device-settings) }中设定一个。
line_no_sensor = { WORDS($device, -this-device-cannot) }验证你的身份。验证需要指纹或面容，但这台设备没有相应的传感器。请在另一台设备上批准。

line_no_sensor_delete = { WORDS($device, -this-device-cannot) }验证你的身份。验证需要指纹或面容，但这台设备没有相应的传感器。请使用另一台设备来删除。
line_not_answered = 这个请求没有得到回答。请再试一次。
line_not_offered = 这个选项已不再提供。请重新打开卡片。
line_not_sent = { $home ->
    [unnamed] 没有发送任何内容。无法连接电脑。
   *[other] 没有发送任何内容。无法连接 { $home }。
}
line_nothing_approved = 没有批准任何内容。身份验证没有完成。
line_phone_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-cannot) }回答那台电脑上的批准请求。
   *[other] { WORDS($device, -this-device-cannot) }回答 { $home } 上的批准请求。
}
line_replaced = 卡片打开期间，这个请求发生了变化。请重新查看。
line_wrong_choices = 无法发送这个选择。请查看卡片，然后重新选择。
media_allow_once = 批准一次
media_deny = 拒绝
name_alone = { $text }
no_not_read_yet = { $home ->
    [unnamed] 正在电脑上检查这个请求…
   *[other] 正在 { $home } 上检查这个请求…
}
no_too_old = { $home ->
    [unnamed] 要在这里批准，请先更新电脑上的 CortexKit。
   *[other] 要在这里批准，请先更新 { $home } 上的 CortexKit。
}
offer_armed = 再次轻点即可允许
offer_armed_danger = 再次轻点，就会授予范围大得多的访问权限
offer_armed_decline = 再次轻点即可选择此项
offer_checks = 需要验证身份才能批准
offer_danger = 危险区域
offer_danger_explained = 这些选项允许的内容远远超出这个请求的需要。
only_app_not_proven = { WORDS($device, -this-device-cannot) }证明自己运行的是官方 Alfonso 应用，因此不能批准运行这条命令。你仍可以拒绝。
only_hidden = 这个请求含有{ WORDS($device, -this-device-cannot) }显示的字符，因此不能在这里允许。你仍可以拒绝。
only_input = 这个请求需要输入内容，但这个版本的 Alfonso 还不支持。你仍可以拒绝。
only_no_computer = { WORDS($device, -this-device-cannot) }确定这个请求涉及哪台电脑，因此不能在这里允许。你仍可以拒绝。
only_unanswerable = 这个版本的 Alfonso 无法读取这个请求，因此不能在这里回答。
only_unreadable = { $asker ->
    [worker] { $fonso ->
        [unnamed] 这个版本的 Alfonso 无法读取一个 Fonso 的辅助智能体请求的内容，因此不能在这里允许。你仍可以拒绝。
       *[other] 这个版本的 Alfonso 无法读取 { $fonso } 的一个辅助智能体请求的内容，因此不能在这里允许。你仍可以拒绝。
    }
   *[other] { $fonso ->
        [unnamed] 这个版本的 Alfonso 无法读取一个 Fonso 请求的内容，因此不能在这里允许。你仍可以拒绝。
       *[other] 这个版本的 Alfonso 无法读取 { $fonso } 请求的内容，因此不能在这里允许。你仍可以拒绝。
    }
    [program] 这个版本的 Alfonso 无法读取 { $program } 请求的内容，因此不能在这里允许。你仍可以拒绝。
    [quick] 这个版本的 Alfonso 无法读取一个快速聊天请求的内容，因此不能在这里允许。你仍可以拒绝。
    [nobody] 这个版本的 Alfonso 无法读取这个请求，因此不能在这里允许。你仍可以拒绝。
}
outcome_chat_ended = 已批准，但没有运行：在此之前，Fonso 的聊天已经结束。
outcome_done = 已完成
outcome_newer = 已批准。请更新应用，查看之后的结果。
outcome_not_done = 已批准，但没有运行。
outcome_not_recorded = 已批准，但没有运行：电脑未能记录这项权限。
outcome_refused = 已批准，但没有运行：在即将运行时被拒绝。
outcome_settings_allowed = 更改设置前，电脑会先检查这次批准。
outcome_target_gone = 已批准，但没有运行：操作的对象已不存在。
outcome_unknown = 已批准，结果未知
outcome_vault_access_allowed = 它现在可以使用这项访问权限。
outcome_vault_access_new_plugin = 这个插件现在可以登录。
outcome_waiting = 正在等待 Fonso 采取行动。
parts = { $first } · { $second }
pick_at_least = 至少选择 { $minimum } 项
pick_between = 选择 { $minimum } 至 { $maximum } 项
pick_exactly = 选择 { $count } 项
pick_first_in = 请先在“{ $section }”中选择。
pick_first_known = { $what ->
    [one_mailbox] 请先选择 1 个邮箱。
    [some_mailboxes] 请先至少选择 1 个邮箱。
    [one_calendar] 请先选择 1 个日历。
   *[some_calendars] 请先至少选择 1 个日历。
}
pick_first_one = 请先选择 1 项：{ $noun }。
pick_first_some = 请先至少选择 1 项：{ $noun }。
pick_more = 另有 { $count } 项，只有允许整组时才包含。
pick_more_mailboxes = 另有 { $count } 个邮箱，只有允许访问整个账户时才包含。
pick_no_new = { $thing } 中以后新增的内容不再包含在内。
pick_no_new_mailboxes = { $account } 中以后新增的邮箱不再包含在内。
pick_no_new_mailboxes_nor_more = { $account } 中以后新增的邮箱不再包含在内，未列出的 { $count } 个邮箱也不包含。
pick_no_new_nor_more = { $thing } 中以后新增的内容不再包含在内，未列出的 { $count } 项也不包含。
pick_none = 不能选择任何项
pick_one_or_two = 选择 1 或 2 项
pick_stays_out = 不包含，除非你勾选
pick_too_many = 逐项勾选时，最多可选 { $maximum } 项。
pick_up_to = 最多选择 { $maximum } 项
programs_ask = 在此项目中，始终允许这些程序在沙盒之外运行吗？
programs_ask_worktrees = 在此项目及它的其他工作树中，始终允许这些程序在沙盒之外运行吗？
programs_from_now_on = 从现在起
programs_hidden = 这些程序或文件夹含有{ WORDS($device, -this-device-cannot) }显示的字符，因此不能在这里允许。
programs_not_plain = 这些程序或文件夹没有写成普通的路径，因此不能在这里允许。
programs_programs = 程序
programs_project = 项目
programs_warning = 这个 Fonso 可以利用这些程序的选项或项目的构建文件，让这些程序以你的全部权限运行任意代码。
programs_worktrees = 也适用于此项目的其他工作树
quick_project = 在项目“{ $project }”中
quoted = “{ $text }”
request_also_covers = 这个请求还涉及

request_covers = 这个请求涉及

send_answer_again = 再次发送回答
settings_expired = 这个请求已结束，没有得到回答
settings_keep = 保留已批准的设置
settings_leave = 不采用新设置
settings_still_wait = 这些更改仍待批准，之后会有新的请求。
settings_undo = 还原更改
sign_in_button_there = 登录按钮在那台电脑上，就在 Alfonso 的这张卡片中。
source_in = 源代码（{ $programming_language }）
text_changed = 文本已更改。请重新阅读。
text_not_opened = 无法打开文本。
text_opening = 正在打开…
text_scroll = 向下滚动到底部才能允许
text_shown_here = { $label } · 仅在这里显示
ticks_not_read = 无法读取所选项目会授予哪些权限。请再试一次。
ticks_reading = 正在读取所选项目会授予哪些权限…
ticks_to_the_end = 请滚动到底部，查看你将允许的内容。
try_again = 再试一次
vault_asking = { $home ->
    [unnamed] 正在询问电脑上的保险库…
   *[other] 正在询问 { $home } 上的保险库…
}
vault_can_close = 你可以关闭这个页面。
vault_maybe = 这个请求可能已得到允许。如果仍然需要，会再次询问你。请查看“权限”。
vault_not_heard = { $asker ->
    [worker] { $fonso ->
        [unnamed] 已允许，但一个 Fonso 的辅助智能体可能还不知道。请查看“权限”。
       *[other] 已允许，但 { $fonso } 的一个辅助智能体可能还不知道。请查看“权限”。
    }
   *[other] { $fonso ->
        [unnamed] 已允许，但一个 Fonso 可能还不知道。请查看“权限”。
       *[other] 已允许，但 { $fonso } 可能还不知道。请查看“权限”。
    }
    [program] 已允许，但 { $program } 可能还不知道。请查看“权限”。
    [quick] 已允许，但一个快速聊天可能还不知道。请查看“权限”。
    [nobody] 已允许，但 Fonso 可能还不知道。请查看“权限”。
}
vault_telling = { $asker ->
    [worker] { $fonso ->
        [unnamed] 正在通知一个 Fonso 的辅助智能体…
       *[other] 正在通知 { $fonso } 的一个辅助智能体…
    }
   *[other] { $fonso ->
        [unnamed] 正在通知一个 Fonso…
       *[other] 正在通知 { $fonso }…
    }
    [program] 正在通知 { $program }…
    [quick] 正在通知一个快速聊天…
    [nobody] 正在通知 Fonso…
}
vault_unsure = { $home ->
    [unnamed] 电脑可能已经允许了。同一个回答会再次发送，但只计算一次。
   *[other] { $home } 可能已经允许了。同一个回答会再次发送，但只计算一次。
}
who_asks = { $asker ->
    [worker] { $fonso ->
        [unnamed] 一个辅助智能体有事询问
       *[other] { $fonso } 的一个辅助智能体有事询问
    }
   *[other] { $fonso ->
        [unnamed] 一个 Fonso 有事询问
       *[other] { $fonso } 有事询问
    }
    [program] { $program } 有事询问
    [quick] 一个快速聊天有事询问
    [nobody] 需要批准
}
why_in_words = { $fonso ->
    [unnamed] 原因（Fonso 的原话）
   *[other] 原因（{ $fonso } 的原话）
}
check_requester = { $asker ->
    [worker] { $fonso ->
        [unnamed] 一个 Fonso 的辅助智能体
       *[other] { $fonso } 的一个辅助智能体
    }
   *[other] { $fonso ->
        [unnamed] 一个 Fonso
       *[other] { $fonso }
    }
    [program] { $program }
    [quick] 快速聊天
}
