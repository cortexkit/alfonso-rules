history_a_permission = 一项权限

history_a_request = 一个请求

history_alfonso_on = { $computer } 上的 Alfonso

history_all_fonsos = 所有 Fonso

history_allowed = 已允许

history_allowed_again = 已再次允许

history_and_others = { $name } 和另外 { NUMBER($count) } 个 Fonso

history_answer = 回答

history_answer_unknown = 不清楚回答了什么

history_answered_by = 回答者

history_asked_on = { $name } 在 { $computer } 上提出请求

history_by = 由 { $fonso } 回答

history_by_unknown = 不清楚由谁回答

history_by_unknown_first = 不清楚

history_checking = 没有收到 { $computer } 的响应。正在检查历史记录是否已删除…

history_day = { DAY($time) }

history_delete_ask = 删除 { $computer } 上的历史记录吗？

history_delete_backups = 在新备份替换旧备份之前，旧备份中仍会保留这些条目。列表中会留下一行，注明你删除了历史记录、删除时间和所用设备。

history_delete_on = 删除 { $computer } 上的历史记录…

history_delete_permissions = 你的权限保持不变。

history_delete_reason = 删除你在 { $computer } 上的回答历史记录

history_delete_what = 这会删除 { $computer } 上保存的你的回答列表。

history_delete_yes = { $check_by ->
    [then_verify] 删除，然后验证身份
   *[other] 删除，{ WORDS($check_by, -check-method) }
}

history_deleted = 已删除

history_deleting = 正在删除 { $computer } 上的历史记录…

history_device_unknown = 一台这个应用无法识别的设备

history_device_unknown_first = 一台这个应用无法识别的设备

history_done = { $computer } 上的历史记录已删除。

history_everybody = 所有人

history_for = 适用于 { $fonsos }

history_for_on = { $computer } 上的 { $name }

history_for_worker_on = { $computer } 上 { $fonso } 的一个辅助智能体

history_from = 来自

history_incomplete = 这个版本的 Alfonso 无法显示全部内容。

history_its_answer = { $fonso } 的回答

history_missing_before = 这里没有这台电脑在 { $date } 之前保存的回答。

history_needs_update = { $computer } 需要先更新，才能保存历史记录。

history_no_check = { $device ->
        [iphone] { WORDS($device, -this-device) } 目前无法验证你的身份。没有删除任何内容。
        [ipad] { WORDS($device, -this-device) } 目前无法验证你的身份。没有删除任何内容。
       *[other] { WORDS($device, -this-device) }目前无法验证你的身份。没有删除任何内容。
    }

history_nobody = 不清楚是谁请求的

history_none = 没有符合筛选条件的内容。

history_not_allowed = 未允许

history_not_known = 不清楚 { $computer } 是否已删除历史记录。请等它恢复连接后再查看。

history_not_reached = 没有删除。无法连接 { $computer }。

history_not_read = 刚才无法读取 { $computer } 上的历史记录。

history_not_shown = 目前无法显示 { $computer } 上的回答。

history_not_verified = 未删除。身份验证没有完成。

history_not_whole = 列表不完整。

history_nothing = 这里还没有内容。你回答请求后，请求就会显示在这里。

history_older = 正在读取较早的回答…

history_on_the_page = 在“权限”页面上

history_page = 已回答的请求

history_permissions = { $fonso } 的权限

history_pull = 下拉即可重试。

history_reading = 正在读取历史记录…

history_refused = 没有删除。{ $computer } 拒绝了。

history_removed = 已移除

history_revoked = 已撤销

history_shortened = 保存时已缩短。

history_show_all = 显示全部

history_still_reading = 仍在读取 { $computer } 上的回答…

history_still_there = { $computer } 上的历史记录仍然存在。

history_this_device = { WORDS($device, -this-device) }

history_this_device_first = { WORDS($device, -this-device) }

history_time = { $time }

history_title = 历史记录

history_unpaired = 一台已解除配对的设备

history_unpaired_alfonso_on = { $computer } 上的 Alfonso（已解除配对）

history_unpaired_first = 一台已解除配对的设备

history_unpaired_named = { $device_name }（已解除配对）

history_unreadable = { $count ->
   *[other] 这个版本无法显示 { $computer } 上的 { NUMBER($count) } 个回答。
}

history_verified = 已确认

history_verify = 验证身份

history_was_deleted = 历史记录已删除

history_when = 时间

history_worker = { $fonso } 的辅助智能体

history_worker_asked_on = { $fonso } 的一个辅助智能体在 { $computer } 上提出请求

history_you = 你

history_your_answer = 你的回答

history_your_fonsos = 你的 Fonso
