media_a_day = 每天 { $amount }
media_a_month = 每月 { $amount }
media_a_project = 一个项目
media_a_provider = { WORDS($device, -this-device-cannot) }识别的提供商
media_a_sign_in = 某个已保存的登录
media_a_workspace = 一个工作区
media_all = 所有生成的媒体
media_ask_every_time = 每次都询问
media_asked_by = 询问你的原因
media_cost = 费用
media_cost_short = 费用：{ $amount }
media_default_ask = 没有设定媒体预算 · 每次都询问（默认）
media_estimate_short = 预计费用：{ $amount } · 将预留：{ $reserved }
media_estimated_cost = 预计费用
media_everyone = 所有 Fonso
media_exceeds = { $allowances ->
    [0] 这个请求会超出 { $limits } 项支出限额。
   *[other] { $limits ->
        [0] 这个请求会超出 { $allowances } 项媒体预算。
       *[other] 这个请求会超出 { $allowances } 项媒体预算和 { $limits } 项支出限额。
    }
}
media_images = 图片
media_left = 剩余 { $amount }
media_may_cost_more = 提供商实际收取的费用可能高于预留金额。
media_model = 模型
media_fonso_label = { $fonso ->
    [unnamed] 一个 Fonso
   *[other] { $fonso }
}
media_music = 音乐
media_one_off = 一次性 { $amount }
media_only_this_one = “批准一次”仅适用于这个请求。
media_other = 其他媒体
media_speech = 语音
media_spending_limit = 支出限额
media_to_reserve = { $amount } · 将预留 { $reserved }
media_transcription = 转写
media_unshown = 无法在{ WORDS($device, -this-device-on) }显示
media_video = 视频
media_wants = { $fonso ->
    [unnamed] 一个 Fonso 想生成“{ $output }”
   *[other] { $fonso } 想生成“{ $output }”
}
media_wants_unnamed = { $fonso ->
    [unnamed] 一个 Fonso 想生成媒体内容
   *[other] { $fonso } 想生成媒体内容
}
spending_for = 计入 { $fonso } 的支出
