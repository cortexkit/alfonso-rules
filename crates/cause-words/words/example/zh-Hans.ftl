answered_slowly = { $fonso } 在 { $project } 中的回答用了 { $took }。{ $project } 很大。
backup_away = { $computer ->
        [unnamed] 你的一台电脑连接不上。
       *[other] { $computer } 连接不上。
    }
    .help = { $since ->
        [missing] 请打开它。
       *[other] 请打开它。它上次在线是 { DAY($since) }，时间是 { $since }。
    }
files_changed = { $files } 已更改。
no_space = 磁盘还剩 { $free }，而需要 { $needed }。
    .help = 请腾出空间。
refused = { $why ->
        [missing] { $company } 拒绝了：“{ $said }”
        [too_long] 文本对 { $model } 来说太长。{ $company } 说：“{ $said }”
        [too_many] 对 { $model } 的请求太多。{ $company } 说：“{ $said }”
       *[other] { $company } 拒绝使用 { $model }：“{ $said }”
    }
spent = { $amount } 的限额已用完。
    .help = 再过 { LEFT($ends) }，限额会重置。
    .short = 限额已用完
two_keys_stored = { $count ->
        [missing] 为 { $provider } 保存了多个密钥
        [2] 为 { $provider } 保存了两个密钥
       *[other] 为 { $provider } 保存了 { $count } 个密钥
    }，“{ $module }”分不清哪个是谁的。
    .help = 请移除你不用的那个。
    .short = 多个密钥，一个提供商
wrong_setting = { $program } 不认识 { $file } 中的一项设置。
    .help = 让 CortexKit 检查哪里出了问题。

# Approval card phrases.
about_report = 关于这份报告
allow_once = 允许一次
allow_over_limit = 允许超出限额 { $amount }
allow_settings_change = 允许为 { $plugin } 更改 { $count } 项设置
    .alone = 允许为 { $plugin } 更改 { $count } 项设置吗？
always_allow_recipient = { $where ->
    [this_computer] 始终允许在这台电脑上向 { $recipient } 发送邮件
   *[signed_computers] 始终允许向 { $recipient } 发送邮件
}
amount = { $amount }
calendar_heading = 日历
calendar_noun = 日历
card_count = { $count } 个日历
card_ignored_optional = 继续。
card_names = { $names }
card_optional = { $folder ->
    [missing] 继续。
   *[other] 在 { $folder } 中继续。
}
card_quote = 内容是“{ $quote }”。
card_set = { WORDS($permissions, -example-permission) }
card_system = { $computer ->
        [here] 发送一条消息
        [unnamed] 在你的一台电脑上发送一条消息
       *[other] 在 { $computer } 上发送一条消息
    }
    .alone = { $computer ->
        [here] 发送一条消息吗？
        [unnamed] 在你的一台电脑上发送一条消息吗？
       *[other] 在 { $computer } 上发送一条消息吗？
    }
card_time = { $at }
choose_calendars = 选择日历
confirm_amount_over_limit = 确认超出每日限额 { $amount } 吗？
daily = 每天
daily_limit = 每日限额
dont_send = 不发送
dry_run = 试运行
enter_one_use_password = 输入一次性密码
hourly = 每小时
interval = 间隔
may_send_more_mail = 这份报告可能会发送更多邮件。
not_now = 暂不
over_daily_limit = 比每日限额多支出 { $amount } 吗？
password_opens_for_this_command = 密码仅对此命令开放。
report_interval = 报告现在每隔 { $interval } 运行一次。
run_over_daily_limit = 允许此次运行超出今天的限额 { $amount } 吗？
send = 发送
send_email = 发送邮件
send_one_email = 向 { $recipient } 发送一封邮件
sudo_password = sudo 密码
total_with_run = 计入此次运行的总额
update_report = 更新 { $report } 吗？
version = 第 { $number } 版
wants_to_send_email = { $sender } 想通过 { $plugin } 发送一封邮件。
which_calendars_to_read = { $agent } 可以读取哪些日历？
