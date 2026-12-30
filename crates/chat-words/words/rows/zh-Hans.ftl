copy_card = 复制
approval_closed = 这条批准请求已不再等待回答。
ask_unavailable = 无法打开这个问题。
mark_message = 消息
mark_rooms = 聊天室
mark_worker = 工作已交付
mark_worker_asks = 辅助智能体有事询问
mark_sidekick = Sidekick
mark_approval = 批准
mark_automation = 自动化
mark_ask = 给你的问题
mark_command = 命令
mark_notice = 提示
mark_mail = 新邮件
delivery_woken = { $clock ->
    [missing] 被唤醒
   *[other] { $clock } 被唤醒
}
delivery_arrived = { $clock ->
    [missing] 已收到
   *[other] { $clock } 收到
}
delivery_with_result = { $clock ->
    [missing] 随结果一起收到
   *[other] { $clock } 随结果一起收到
}
event_asked = { $clock } 提问
event_posted = { $clock } 发布
event_delivered = { $clock } 交付
event_answered = { $clock } 回答
event_requested = { $clock } 请求
event_sent = { $clock } 发送
message_changed_by = 更改来源：{ $modules }
notice_excerpt = 这里只有提示的开头部分；聊天中没有保存其余内容。
notice_others = 收到这条提示时还收到另外 { $count } 项内容。这里一并显示。
command_running = { $time ->
    [missing] 仍在运行
   *[other] 仍在运行，已用时 { $time }
}
command_watch_matched = { $time ->
    [missing] 等待的内容已出现 · 仍在运行
   *[other] 等待的内容已出现 · 仍在运行，已用时 { $time }
}
command_killed = { $time ->
    [missing] 已强制终止
   *[other] 运行 { $time }后被强制终止
}
command_timed_out = { $time ->
    [missing] 已超时
   *[other] 运行 { $time }后超时
}
command_failed = { $time ->
    [missing] 失败
   *[other] 失败 · 用时 { $time }
}
command_ended = { $time ->
    [missing] 已结束
   *[other] 已结束 · 用时 { $time }
}
command_exit = { $time ->
    [missing] 退出代码 { $code }
   *[other] 退出代码 { $code } · 用时 { $time }
}
command_output_cut = 这里只保留了输出的最后一部分。
woke_line = { $clock } 唤醒了 { $agent }
call_stopped = 已停止
call_refused = 已拒绝
call_not_run = 没有运行
call_no_answer = 没有响应
call_failed = 失败
thinking = 正在思考
writing = 正在写回复
working = 正在工作
stretch_more = 另有 { NUMBER($count) } 类
ask_present_person = 正在向你提问
ask_past_person = 已向你提问
ask_stub_person = 问你：{ $question }
ask_stub_fonso = { $recipient ->
    [missing] 问另一个 Fonso：{ $question }
   *[other] 问 { $recipient }：{ $question }
}
stretch_arrived = 收到 { NUMBER($count) } 项
stretch_thought = 进行了思考
