spending_approval_pending = 这个请求正在等待允许更多支出。
    .help = 请查看待处理的批准请求。
spending_check_refused = 支出检查没有允许这个请求。
    .help = 请检查支出设置。
spending_limit = { $until ->
        [missing] 支出限额阻止了这个请求。
       *[other] 支出限额阻止了这个请求。下一个周期开始于 { $until }。
    }
    .help = 请查看限额，或等待下一个支出周期。
spending_totals_unavailable = 未能检查其他电脑上的支出。
    .help = 请检查那些电脑的连接。
