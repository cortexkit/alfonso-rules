brought_back = { $computer ->
     [here] 这台电脑已恢复
     [unnamed] 这台电脑已恢复
    *[other] { $computer } 已恢复
    }
choose = 它的自动化已关闭。请选择是否重新开启。
off = 它的自动化已关闭。
zero = 没有可以重新开启的自动化。
can_go_on_label = 可以继续运行的自动化
reminders_label = 待检查的提醒
switch_back_on = 重新开启 { NUMBER($count) } 个
keep_all_off = 全部保持关闭
done = 完成
advice = 如果你重新开启自动化，它们将从现在开始继续运行，不会补做错过的运行。你也可以稍后单独开启某个自动化。

changed = 自你上次查看后，情况有变。请再查看一次。
checking = 正在核对你的选择。
confirmed_on = 已记录选择：重新开启。
confirmed_off = 已记录选择：全部保持关闭。
unconfirmed = 无法确认记录了哪个选择。
check_again = 再次核对
not_sent = 你的选择未发送。
refused = 电脑未接受你的选择。

can_go_on_title = 可以继续运行
can_go_on_intro = { $computer ->
     [here] 自这台电脑恢复后一直关闭。重新开启后，它们会从现在开始继续运行。
     [unnamed] 自这台电脑恢复后一直关闭。重新开启后，它们会从现在开始继续运行。
    *[other] 自 { $computer } 恢复后一直关闭。重新开启后，它们会从现在开始继续运行。
    }
some_not_listed = { $count ->
     [1] 这个自动化无法在这里显示，但按钮也会重新开启它。
    *[other] 这里只能显示 { NUMBER($count) } 个中的 { NUMBER($shown) } 个。按钮会重新开启全部 { NUMBER($count) } 个。
    }
row_off = { $computer ->
     [here] 自这台电脑恢复后一直关闭
     [unnamed] 自这台电脑恢复后一直关闭
    *[other] 自 { $computer } 恢复后一直关闭
    }

reminders_intro = { $computer ->
     [here] 这些提醒原定于这台电脑恢复前发出。它们不会自动再发一次。
     [unnamed] 这些提醒原定于这台电脑恢复前发出。它们不会自动再发一次。
    *[other] 这些提醒原定于 { $computer } 恢复前发出。它们不会自动再发一次。
    }
incomplete = 此列表尚不完整。
reminder_named = 给 { $agent } 的提醒 · { $moment }
reminder = 提醒 · { $moment }
not_started = 备份没有显示这条提醒已开始。旧电脑可能后来发出了它。
started_unknown = 已开始执行，但备份中没有结果。你可能已经收到了这条提醒。
outcome_unknown = 备份没有说明这条提醒的结果。
