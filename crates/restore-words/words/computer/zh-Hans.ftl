running_named = 正在恢复 { $lost }
running_day = 正在从 { DAY($day) } 的备份恢复
running = 正在恢复一台电脑
interrupted = 恢复已中断
undoing = 正在撤销恢复
undo_interrupted = 撤销恢复的过程已中断
spending_stopped = 这台电脑已有支出记录
spending_advice = 请使用没有支出历史的电脑。Alfonso 无法合并这两份支出历史。
download_stopped = 恢复在下载期间停止
stopped = 恢复已停止
partial = 只恢复了部分备份
expired = 恢复期限已过
undone = 恢复已撤销
done_named = { $lost } 已恢复
done_day = 已从 { DAY($day) } 的备份恢复
done = 恢复已完成
unknown = 恢复状态

goes_on = 这个过程会自动继续。
starts_again = { $computer ->
     [here] 这台电脑重新启动后，这个过程会继续。
     [unnamed] 这台电脑重新启动后，这个过程会继续。
    *[other] { $computer } 重新启动后，这个过程会继续。
    }
go_on_in_alfonso = { $computer ->
     [here] 你可以在这台电脑上的 Alfonso 里继续。
     [unnamed] 你可以在这台电脑上的 Alfonso 里继续。
    *[other] 你可以在 { $computer } 上的 Alfonso 里继续。
    }
unchanged = 没有任何更改。
lost_removed = { $lost } 已不在你的账户中。

chats = { $computer ->
     [here] 这个过程完成前，你无法在这台电脑上的聊天中写消息。
     [unnamed] 这个过程完成前，你无法在这台电脑上的聊天中写消息。
    *[other] 这个过程完成前，你无法在 { $computer } 上的聊天中写消息。
    }
unknown_part = 备份的一部分
waiting = 等待中
downloading = 正在下载
ready = 已就绪
placing = 正在放回
back = 已恢复
left_out = 已跳过
as_before = 保持原样
bytes = { $done } / { $total }

checklist = 待办事项
tick_not_sent = 你的待办事项更改未发送。
tick_refused = 电脑未接受你的待办事项更改。
tick_uncertain = 你的待办事项更改可能已到达电脑。
list_label = 正在恢复
