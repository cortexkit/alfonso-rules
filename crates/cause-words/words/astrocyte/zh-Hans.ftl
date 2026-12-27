approvals_unavailable = “{ -approvals }”不可用，因此需要批准的付费工作无法开始。
    .help = 请稍后重试。
breakdown_unavailable = 这份报告无法使用这个类别。
    .help = 请选择另一个类别。
breakdowns_incompatible = 这些类别不能在同一份报告中一起使用。
    .help = 请选择其他组合。
call_not_found = “{ -spending-tracker }”找不到这个请求。
combined_read_unavailable = “{ -spending-tracker }”未能汇总你所有电脑的数据。
    .help = 请只选择一台电脑，或稍后重试。
filter_empty = 有一个筛选条件没有选择任何值。
    .help = 请选择一个值，或移除这个筛选条件。
freshness_unknown = “{ -spending-tracker }”未能检查自己的记录是否最新。
    .help = 如果一直这样，请让 CortexKit 自行检查。
history_not_supported = 这个版本的“{ -spending-tracker }”无法显示该程序的缓存历史记录。
hour_offset_unsupported = 只有整个时段内与 UTC 的时差都是整小时，才有按小时的数据。
    .help = 请选择按天的数据，或使用 UTC。
invalid_date_range = 报告的开始日期必须早于结束日期。
limits_not_updated = “{ -spending-tracker }”未能更新总额。支出可能会超出某项限额。
limits_use_utc = { $computer ->
        [here] 这台电脑的时区未知。每日和每月的支出限额在 UTC 午夜重新开始。
        [unnamed] 那台电脑的时区未知。那里每日和每月的支出限额在 UTC 午夜重新开始。
       *[other] { $computer } 的时区未知。那里每日和每月的支出限额在 UTC 午夜重新开始。
    }
    .help = { $computer ->
        [here] 请检查这台电脑的时区。
        [unnamed] 请检查那台电脑的时区。
       *[other] 请检查 { $computer } 的时区。
    }
period_too_long = 所选时段对这份报告来说太长。
    .help = 请选择较短的时段。
recording_failed = { $program ->
        [missing] { $module ->
            [missing] “{ -spending-tracker }”记录新请求时出了问题。
           *[other] “{ -spending-tracker }”记录来自“{ $module }”的新请求时出了问题。
        }
       *[other] { $module ->
            [missing] “{ -spending-tracker }”记录来自 { $program } 的新请求时出了问题。
           *[other] “{ -spending-tracker }”记录来自“{ $module }”中 { $program } 的新请求时出了问题。
        }
    }
    .help = 请查看“{ -spending-tracker }”的状态，了解详情。
records_late = { $program ->
        [missing] { $module ->
            [missing] “{ -spending-tracker }”最近没有收到新数据。它会继续尝试。
           *[other] “{ -spending-tracker }”最近没有收到来自“{ $module }”的新数据。它会继续尝试。
        }
       *[other] { $module ->
            [missing] “{ -spending-tracker }”最近没有收到来自 { $program } 的新数据。它会继续尝试。
           *[other] “{ -spending-tracker }”最近没有收到来自“{ $module }”中 { $program } 的新数据。它会继续尝试。
        }
    }
records_skipped = { $program ->
        [missing] { $module ->
            [missing] “{ -spending-tracker }”未能读取一些新记录。支出可能不完整。
           *[other] “{ -spending-tracker }”未能读取来自“{ $module }”的一些新记录。支出可能不完整。
        }
       *[other] { $module ->
            [missing] “{ -spending-tracker }”未能读取来自 { $program } 的一些新记录。支出可能不完整。
           *[other] “{ -spending-tracker }”未能读取来自“{ $module }”中 { $program } 的一些新记录。支出可能不完整。
        }
    }
    .help = 请查看 CortexKit 有没有更新。
reply_too_large = 结果太大，无法一次发送。
    .help = 请减少每次请求的数据。
run_not_found = 找不到这次运行。
    .help = 它所在的电脑可能已不在列表中。
settings_not_applied = “{ -spending-tracker }”未能应用新设置，之前的设置仍然有效。
    .help = 请检查你的支出设置。
shared_totals_unavailable = { $computer ->
        [here] 这台电脑未能与你的其他电脑交换支出总额，因此不允许受支出限额约束的新付费工作。
        [unnamed] 那台电脑未能与你的其他电脑交换支出总额，因此不允许受支出限额约束的新付费工作。
       *[other] { $computer } 未能与你的其他电脑交换支出总额，因此不允许受支出限额约束的新付费工作。
    }
    .help = 请检查与主电脑的连接。支出总额更新后，受限额约束的付费工作就可以继续进行。
shared_totals_unreadable = { $computer ->
        [here] 这台电脑未能读取另一台电脑的支出总额，因此不允许受支出限额约束的新付费工作。
        [unnamed] 那台电脑未能读取另一台电脑的支出总额，因此不允许受支出限额约束的新付费工作。
       *[other] { $computer } 未能读取另一台电脑的支出总额，因此不允许受支出限额约束的新付费工作。
    }
    .help = 请查看你所有电脑上的 CortexKit 有没有更新。
spending_history_here = { $computer ->
        [here] 这台电脑上已经有支出记录。这些记录已保留，备份中的记录没有加入。
        [unnamed] 那台电脑上已经有支出记录。这些记录已保留，备份中的记录没有加入。
       *[other] { $computer } 上已经有支出记录。这些记录已保留，备份中的记录没有加入。
    }
    .help = 请把备份中的记录恢复到一台还没有支出记录的电脑上。
step_position_expired = 已保存的位置已不在实时历史记录中。
    .help = 请重新加载步骤。
unknown_time_zone = “{ -spending-tracker }”不认识这个时区。
    .help = 请选择另一个时区。
