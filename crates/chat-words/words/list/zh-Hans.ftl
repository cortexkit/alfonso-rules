unreadable_part = 无法读取聊天的这一部分。
unsupported_part = 这个版本的 Alfonso 无法显示这项内容。
failed_no_reply = 失败，没有回复
# A divider where another AI model starts replying, not an instruction. $model is its unchanged name.
model_changed = 现在由 { $model } 回复
stopped_without_part = 已停止。模型没有收到这部分回复。
stands_still = 目前收不到新消息。应用会自动重试。
cannot_reach_views = 目前无法连接“{ -chat-views }”。
views_not_running = “{ -chat-views }”目前没有运行。
computer_restoring = 正在恢复 { $computer }。恢复完成后，你可以继续写消息。
update_computer = 要读取这段聊天，请更新 { $computer } 上的 { -cortexkit }。
moved = 这个 Fonso 现已在另一台电脑上，这个应用还无法在那里读取它的聊天。
backup_restoring = 正在从备份恢复这段聊天。
program_not_running = { $program } 目前没有运行。程序恢复运行后，聊天会继续。
older_need_update = { $computer ->
     [here] 要读取较早的消息，需要较新版本的 { -cortexkit }。请更新这台电脑上的 { -cortexkit }。
     [unnamed] 要读取较早的消息，需要较新版本的 { -cortexkit }。请更新那台电脑上的 { -cortexkit }。
    *[other] 要读取较早的消息，需要较新版本的 { -cortexkit }。请更新 { $computer } 上的 { -cortexkit }。
}
older_unavailable = 目前无法显示较早的消息。
chat_needs_update = { $computer ->
     [here] 要读取这段聊天，需要较新版本的 { -cortexkit }。请更新这台电脑上的 { -cortexkit }。
     [unnamed] 要读取这段聊天，需要较新版本的 { -cortexkit }。请更新那台电脑上的 { -cortexkit }。
    *[other] 要读取这段聊天，需要较新版本的 { -cortexkit }。请更新 { $computer } 上的 { -cortexkit }。
}
send_sending = 正在发送…
send_queued = 已排队：{ $recipient } 完成这一轮后，消息会自动发送
send_unconfirmed = 可能没有送达
send_failed = 无法发送
withdraw_asking = 正在撤回…
withdraw_checking = 正在检查这条消息是否已撤回…
withdraw_delivered = 消息已送达，无法撤回。
withdraw_removed = 已撤回
withdraw_unsupported = 这段聊天不支持撤回这条消息。
withdraw_unavailable = 这条消息仍在等待。请再试一次。
withdraw_not_saved = 无法保存更改。这条消息仍在等待。
edit_message = 编辑
delete_message = 删除
resend_message = 再次发送
not_deleted = 未删除：{ $reason }
program_switched_off = 这段聊天所用的程序已停用。
account_limited = 轮到这个 Fonso 回复时，它的模型账户都已达到限额。
no_chosen_account = 轮到这个 Fonso 回复时，没能为它选出模型账户。
account_busy = 轮到这个 Fonso 回复时，它的模型账户正忙着处理其他回复。
no_allowed_account = 没有这个 Fonso 可以使用的模型账户。
not_checked = { -cortexkit } 的某个部分未能检查你的消息。
vault_unreachable = 未能连接这个 Fonso 所在电脑上的“{ -credential-vault }”。
attachment_unreadable = 这个 Fonso 的宿主程序无法读取这条消息中的一个文件。
host_setup = 这个 Fonso 的宿主程序没有正确设置。
host_version = 这个 Fonso 的宿主程序版本不受支持。
host_policy = 这个 Fonso 的宿主程序设有规则，不允许这条消息通过。
host_handover = 这个 Fonso 的宿主程序没能及时恢复。
runner_restarting = 这个 Fonso 当时正在重新启动，没能及时恢复。
session_moving = 这个 Fonso 当时仍在迁移或更换程序。
message_withdrawn = 这条消息在送达这个 Fonso 之前已撤回。
message_superseded = 另一条消息取代了这条消息。
message_expired = 这条消息等待超时，未能送达。
steering_expired = 这条消息还没送达，对应的那轮回复就结束了。
session_ended = 这条消息还没送达，聊天就结束了。
file_gone = 这条消息附带的一个文件已不存在。
from_your_call = 来自你的通话
said_on_call = 在通话中说的
on_ask = 在问题中写的
form_answered = 已回答 { NUMBER($total) } 个问题中的 { NUMBER($answered) } 个
ask_name_missing = 一个问题
ask_filed = 已提问
ask_part_count = { NUMBER($count) } 个问题
another_session = 另一个会话
ask_not_filed = 未提交
sender_unknown = 未知
mail_arrived = { $address } 收到 { NUMBER($count) } 封新邮件

room_posts = { NUMBER($count) } 条消息
ask_no_answer = 没有回答
ask_default_applied = 已按默认方式处理。
elapsed_so_far = 已用时 { $duration }
command_printed = 输出“{ $output }”
watch_matched = 等待的内容已出现
still_running = 仍在运行
command_ended = 已结束
notice_sent = 发送了一条提示
command_exit = 退出代码 { $code }
file_size_bytes = { $number } B
file_size_kilobytes = { $number } KB
file_size_megabytes = { $number } MB
worker_running = 正在运行
worker_pending = 等待开始
worker_failed = 失败
worker_stopped = 已停止
