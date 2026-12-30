approvals_unavailable = “{ -approvals }”不可用，因此需要批准的付费工作无法开始。
    .help = 请稍后重试。
breakdown_unavailable = 这份报告无法使用这个类别。
    .help = 请选择另一个类别。
breakdowns_incompatible = 这些类别不能在同一份报告中一起使用。
    .help = 请选择其他组合。
call_not_found = “{ -spending-tracker }”找不到这个请求。
combined_read_unavailable = “{ -spending-tracker }”未能获取你所有电脑的数据。
    .help = 请只选择一台电脑，或稍后重试。
filter_empty = 有一个筛选条件没有选择任何值。
    .help = 请选择一个值，或移除这个筛选条件。
freshness_unknown = “{ -spending-tracker }”未能检查自己的记录是否最新。
    .help = 如果一直这样，请让 CortexKit 自行检查。
history_not_supported = 当前运行的“{ -spending-tracker }”版本无法显示该程序的缓存历史记录。
hour_offset_unsupported = 只有整个时段内与 UTC 的时差都是整小时，才有按小时的数据。
    .help = 请选择按天的数据，或使用 UTC。
invalid_date_range = 报告的开始日期必须早于结束日期。
limits_not_updated = “{ -spending-tracker }”未能更新总额。支出可能会超出某项限额。
limits_use_utc = { $computer ->
        [here] 这台电脑的时区未知。每日和每月的支出限额在 UTC 时间的午夜重置。
        [unnamed] 那台电脑的时区未知。那里每日和每月的支出限额在 UTC 时间的午夜重置。
       *[other] { $computer } 的时区未知。那里每日和每月的支出限额在 UTC 时间的午夜重置。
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
            [missing] “{ -spending-tracker }”未能读取一些新记录。支出记录可能不完整。
           *[other] “{ -spending-tracker }”未能读取来自“{ $module }”的一些新记录。支出记录可能不完整。
        }
       *[other] { $module ->
            [missing] “{ -spending-tracker }”未能读取来自 { $program } 的一些新记录。支出记录可能不完整。
           *[other] “{ -spending-tracker }”未能读取来自“{ $module }”中 { $program } 的一些新记录。支出记录可能不完整。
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
store_damaged = { $computer ->
        [here] 这台电脑上的支出记录已损坏。
        [unnamed] 那台电脑上的支出记录已损坏。
       *[other] { $computer } 上的支出记录已损坏。
    }
    .help = 请停止“{ -spending-tracker }”，把文件夹“{ $folder }”移到别处，然后重新开始恢复。旧文件夹会保持原样。
unknown_time_zone = “{ -spending-tracker }”不认识这个时区。
    .help = 请选择另一个时区。

### Phrases: the texts of the cards that ask whether money may be spent

add_with_reservation = 算上之前预留的金额，总额会增加 { $amount }。
allow_from_total = 允许在目前总额 { $total } 的基础上最多再增加 { $extra }
allow_once = 允许一次
allow_over_limit = 允许最多比限额多花 { $extra }
allow_run = 允许最多额外支出 { $extra }
allow_search = 选择“允许一次”就会运行这次搜索。
already_counted = { $period ->
        [day] 算上预留金额，今天的总额已经达到 { $total }。
       *[month] 算上预留金额，本月的总额已经达到 { $total }。
    }
amount = { $amount }
approval_ceiling = { $period ->
        [day] 批准后今天允许的最高总额
       *[month] 批准后本月允许的最高总额
    }
ask_once = 要允许一次吗？
blocked_at = 只要限额已用完，这笔支出就会一直被阻止。
blocked_media = 没有获得批准，这个媒体请求就会一直被阻止。
blocked_over = 只要超出限额，这笔支出就会一直被阻止。
blocked_request = 没有获得批准，这个请求就会一直被阻止。
blocked_step = 没有获得批准，这个步骤就会一直被阻止。
cost = 费用
daily_limit = 每日限额
deny = 不允许
estimated_request = 请求的预计费用
estimated_step = 步骤的预计费用
exceeds_allowance = 这会超出一项媒体预算。
exceeds_limit = 这会超出一项支出限额。
extra_run = 仅限这次运行的额外支出
extra_step = 仅限这个步骤的额外支出
images = { $count } 张图片
limit_amount = { $period ->
        [day] { $scope ->
            [overall] 你的每日限额为 { $limit }。
            [sign_in] 这个登录的每日限额为 { $limit }。
            [project] 这个项目的每日限额为 { $limit }。
           *[alfonso] 这个 Fonso 的每日限额为 { $limit }。
        }
       *[month] { $scope ->
            [overall] 你的每月限额为 { $limit }。
            [sign_in] 这个登录的每月限额为 { $limit }。
            [project] 这个项目的每月限额为 { $limit }。
           *[alfonso] 这个 Fonso 的每月限额为 { $limit }。
        }
    }
limit_balance = 限额 { $limit }，已计入 { $counted }，剩余 { $left }
limit_remaining = { $period ->
        [day] { $scope ->
            [overall] 你的每日限额为 { $limit }，扣除预留金额后还剩 { $left }。
            [sign_in] 这个登录的每日限额为 { $limit }，扣除预留金额后还剩 { $left }。
            [project] 这个项目的每日限额为 { $limit }，扣除预留金额后还剩 { $left }。
           *[alfonso] 这个 Fonso 的每日限额为 { $limit }，扣除预留金额后还剩 { $left }。
        }
       *[month] { $scope ->
            [overall] 你的每月限额为 { $limit }，扣除预留金额后还剩 { $left }。
            [sign_in] 这个登录的每月限额为 { $limit }，扣除预留金额后还剩 { $left }。
            [project] 这个项目的每月限额为 { $limit }，扣除预留金额后还剩 { $left }。
           *[alfonso] 这个 Fonso 的每月限额为 { $limit }，扣除预留金额后还剩 { $left }。
        }
    }
limit_used = { $period ->
        [day] { $scope ->
            [overall] 你的每日限额 { $limit } 已用完。
            [sign_in] 这个登录的每日限额 { $limit } 已用完。
            [project] 这个项目的每日限额 { $limit } 已用完。
           *[alfonso] 这个 Fonso 的每日限额 { $limit } 已用完。
        }
       *[month] { $scope ->
            [overall] 你的每月限额 { $limit } 已用完。
            [sign_in] 这个登录的每月限额 { $limit } 已用完。
            [project] 这个项目的每月限额 { $limit } 已用完。
           *[alfonso] 这个 Fonso 的每月限额 { $limit } 已用完。
        }
    }
make_for = 要花 { $amount } 生成“{ $output }”吗？
make_images = 要生成 { $count } 张图片吗？
make_music = 要生成 { $count } 段音乐吗？
make_output = 要生成“{ $output }”吗？
make_speech = 要把文字转换成语音吗？
make_transcript = 要把录音中说的内容转写成文字吗？
make_videos = 要生成 { $count } 个视频吗？
media_allowance = { $kind ->
        [media] { $media_scope ->
            [overall] 媒体总预算
            [project] 项目的媒体预算
            [alfonso] Fonso 的媒体预算
           *[workspace] 工作区的媒体预算
        }
        [image] { $media_scope ->
            [overall] 图片总预算
            [project] 项目的图片预算
            [alfonso] Fonso 的图片预算
           *[workspace] 工作区的图片预算
        }
        [video] { $media_scope ->
            [overall] 视频总预算
            [project] 项目的视频预算
            [alfonso] Fonso 的视频预算
           *[workspace] 工作区的视频预算
        }
        [speech] { $media_scope ->
            [overall] 语音总预算
            [project] 项目的语音预算
            [alfonso] Fonso 的语音预算
           *[workspace] 工作区的语音预算
        }
        [transcription] { $media_scope ->
            [overall] 转写总预算
            [project] 项目的转写预算
            [alfonso] Fonso 的转写预算
           *[workspace] 工作区的转写预算
        }
       *[music] { $media_scope ->
            [overall] 音乐总预算
            [project] 项目的音乐预算
            [alfonso] Fonso 的音乐预算
           *[workspace] 工作区的音乐预算
        }
    }
media_balance = 限额 { $limit }，剩余 { $left }
media_cost = 预计 { $estimate }，为此将预留 { $reserve }
media_length = { $duration }
media_limit = { $period ->
        [day] { $scope ->
            [overall] 每日总限额
            [sign_in] 登录的每日限额
            [project] 项目的每日限额
           *[alfonso] Fonso 的每日限额
        }
       *[month] { $scope ->
            [overall] 每月总限额
            [sign_in] 登录的每月限额
            [project] 项目的每月限额
           *[alfonso] Fonso 的每月限额
        }
    }
media_reservation = 预计费用为 { $estimate }，为此将预留 { $reserve }。
media_size = { $width } × { $height }
media_title = 要允许媒体支出吗？
model = 模型
monthly_limit = 每月限额
music_pieces = { $count } 段音乐
need_approval = 需要批准的原因
no_allowance = 没有设定媒体预算。
not_known = 未知
other_limit = { $period ->
        [day] { $scope ->
            [overall] 每日总限额
            [sign_in] 登录的每日限额
            [project] 项目的每日限额
           *[alfonso] Fonso 的每日限额
        }
       *[month] { $scope ->
            [overall] 每月总限额
            [sign_in] 登录的每月限额
            [project] 项目的每月限额
           *[alfonso] Fonso 的每月限额
        }
    }
output = 生成内容
paid_month = 本月已付
paid_today = 今天已付
pending_price = 预计金额，价格待定
price = 价格
price_unknown = 这个请求的价格未知。
provider = 提供商
request_cost = 这个请求可能要花费 { $amount }。
request_title = 要允许这个请求超出一项支出限额吗？
reserved = 已预留
restored_reservation = 算上之前为这项工作预留的金额，总额会增加 { $amount }。
resume_search = 如果 Fonso 已不再等待，等它继续这次搜索时，搜索才会运行。
rule_asks = 一项媒体规则要求批准。
run_above_limit = { $period ->
        [day] 要允许这次运行今天最多比限额多花 { $extra } 吗？
       *[month] 要允许这次运行本月最多比限额多花 { $extra } 吗？
    }
run_above_total = { $period ->
        [day] 要允许这次运行今天在目前总额 { $total } 的基础上最多再增加 { $extra } 吗？
       *[month] 要允许这次运行本月在目前总额 { $total } 的基础上最多再增加 { $extra } 吗？
    }
run_from_total = 要允许这次运行在目前总额 { $total } 的基础上最多再增加 { $extra } 吗？
run_over_limit = 要允许这次运行最多比限额多花 { $extra } 吗？
run_title = 要允许这次运行最多额外支出 { $extra } 吗？
search_resume = 否则，需要由该程序继续同一次搜索。
search_waiting = 如果请求这次搜索的程序仍在等待，选择“允许一次”就会运行这次搜索。
speech_clips = { $count } 段语音
spending_limit = 支出限额
spoken_characters = { $count } 个字符
step_above_limit = { $period ->
        [day] 要只允许这个步骤今天比限额多花 { $extra } 吗？
       *[month] 要只允许这个步骤本月比限额多花 { $extra } 吗？
    }
step_above_total = { $period ->
        [day] 要只允许这个步骤今天在目前总额 { $total } 的基础上再增加 { $extra } 吗？
       *[month] 要只允许这个步骤本月在目前总额 { $total } 的基础上再增加 { $extra } 吗？
    }
step_cost = 下一个步骤可能要花费 { $amount }。
step_from_total = 要允许这个步骤在目前总额 { $total } 的基础上最多再增加 { $extra } 吗？
step_over_limit = 要允许这个步骤最多比限额多花 { $extra } 吗？
step_title = 要允许这个步骤额外支出 { $extra } 吗？
tracker = “{ -spending-tracker }”
transcripts = { $count } 份转写文本
videos = { $count } 个视频
