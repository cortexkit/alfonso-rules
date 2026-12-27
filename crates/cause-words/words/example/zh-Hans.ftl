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
spent = { $amount } 的上限已用完。
    .help = { LEFT($ends) } 后重新开始。
    .short = 上限已用完
two_keys_stored = { $count ->
        [missing] 为 { $provider } 保存了多个密钥
        [2] 为 { $provider } 保存了两个密钥
       *[other] 为 { $provider } 保存了 { $count } 个密钥
    }，“{ $module }”分不清哪个是谁的。
    .help = 请移除你不用的那个。
    .short = 多个密钥，一个提供商
wrong_setting = { $program } 不认识 { $file } 中的一项设置。
    .help = 让 CortexKit 检查哪里出了问题。
