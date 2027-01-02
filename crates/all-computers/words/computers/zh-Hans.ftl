healthy = 一切正常
need_attention = { NUMBER($count) } 个需要你处理
off_as_of = 离线 · { $at } 起
off = 离线
too_old = CortexKit 版本太旧，无法在这里显示各个部分。
refused = 此设备无权查看这台电脑的各个部分。
with = 随 { $parts } 提供
missing = –
version_unknown = 未知
unnamed_computer = 未命名的电脑

parts_need_attention = { NUMBER($count) } 个部分需要你处理
older_than_on = { $computer ->
    [unnamed] { NUMBER($count) } 个部分的版本比另一台电脑上的旧
   *[other] { NUMBER($count) } 个部分的版本比 { $computer } 上的旧
}
older_than_on_others = { NUMBER($count) } 个部分的版本比你的其他电脑上的旧
version_and_newest = { $version }，最新为 { $newest }
not_running = 未运行。

from_to = { $from } → { $to }
only_to = { $to }
others_first = { $computer ->
    [unnamed] 一台未命名的电脑上的版本是 { $version }
   *[other] { $computer } 上的版本是 { $version }
}
others_next = { $computer ->
    [unnamed] { $before }，一台未命名的电脑上是 { $version }
   *[other] { $before }，{ $computer } 上是 { $version }
}
others_end = { $before }。
comes_with = 随 { $part } 发布。
older_notes_missing = 这里没有更早版本的说明。
updates = { NUMBER($count) } 项更新
up_to_date = 已是最新
off_updates = 离线。上次有 { NUMBER($count) } 项更新待安装
updates_unknown = 不确定是否有可用更新。
switched_off = { $computer ->
    [unnamed] 从此设备更新那台电脑的功能已关闭。
   *[other] 从此设备更新 { $computer } 的功能已关闭。
}
doesnt_count = { $computer ->
    [unnamed] 那台电脑还不接受你在此设备上的确认。
   *[other] { $computer } 还不接受你在此设备上的确认。
}
asks_there = 电脑会在自己的屏幕上显示“请验证身份”。请在那台电脑上开始更新。
no_room = 电脑的磁盘空间不足，无法存放更新前的备份。
unfinished = 请先在那台电脑上完成之前的更新或通过 Setup 完成安装。
not_checked = 尚未完成更新检查。
clocks_differ = 那台电脑和此设备的时间差太大。请检查两台设备的时间。
start_there = 未能从这里启动更新。请在那台电脑上启动。
not_from_here = 目前无法从这里更新这台电脑。

updating = 正在更新…
downloading = 正在下载，{ $percent }%
downloading_some = 正在下载…
backing_up = 正在备份…
installing = 正在安装…
restarting = 正在重新启动…
checking = 正在检查…

updates_heading = 更新
your_computers = 你的电脑
whats_new = 更新内容
older_heading = 版本比另一台电脑上的旧
other_parts = 其他部分
needs_attention_heading = 需要你处理
for_computers = { $computers } 有可用更新
for_count = 有 { NUMBER($count) } 台电脑可更新
on_computer = { $computer ->
    [unnamed] 在一台未命名的电脑上
   *[other] 在 { $computer } 上
}

update_all = 更新所有电脑…
update_all_title = 更新所有电脑？
open_one = { $computer ->
    [unnamed] 更新电脑…
   *[other] 更新 { $computer }…
}
open_one_title = { $computer ->
    [unnamed] 更新电脑？
   *[other] 更新 { $computer }？
}
what_happens_on_one = { $computer ->
    [unnamed] 电脑上的 Fonso 会暂停约一分钟，然后自行恢复工作。
   *[other] { $computer } 上的 Fonso 会暂停约一分钟，然后自行恢复工作。
}
what_happens = 每台电脑上的 Fonso 会暂停约一分钟，然后自行恢复工作。
what_happens_in_turn = 每台电脑上的 Fonso 会暂停约一分钟，然后自行恢复工作。电脑会逐台更新。
what_happens_here_last = { $computer ->
    [unnamed] 每台电脑上的 Fonso 会暂停约一分钟，然后自行恢复工作。这台电脑会最后更新，因为更新时 Alfonso 也会重启。
   *[other] 每台电脑上的 Fonso 会暂停约一分钟，然后自行恢复工作。{ $computer } 会最后更新，因为更新时 Alfonso 也会重启。
}
update_some = 更新 { NUMBER($count) } 台电脑
update_one = { $computer ->
    [unnamed] 更新电脑
   *[other] 更新 { $computer }
}
updating_computers = 正在更新你的电脑
may_close_window = 你可以关闭此窗口。更新会继续进行。
may_close_app = 你可以关闭 Alfonso。更新下一台电脑前，请重新打开应用。
stop_after = { $computer ->
    [unnamed] 更新完这台电脑后停止
   *[other] 更新完 { $computer } 后停止
}
stops_after = { $computer ->
    [unnamed] 会先完成这台电脑的更新。
   *[other] 会先完成 { $computer } 的更新。
}其他电脑保持不变。

waits_for = { $computer ->
    [unnamed] 正在等待另一台电脑
   *[other] 正在等待 { $computer }
}
starting = 正在启动更新…
away_since = { $computer ->
    [unnamed] 电脑自 { $at } 起一直没有恢复连接。
   *[other] { $computer } 自 { $at } 起一直没有恢复连接。
}
away = { $computer ->
    [unnamed] 电脑还没有恢复连接。
   *[other] { $computer } 还没有恢复连接。
}
updated = 已更新
updated_not_running = 已更新，但 { $parts } 未运行。
updated_need_attention = 已更新，但 { $parts } 需要你处理。
nothing_changed = 更新失败。那台电脑上没有任何改动。
not_finished = 更新未完成。请到那台电脑上查看。
not_finished_yet = 更新尚未完成。请再启动一次更新。
off_now = 当前离线。重新上线后可更新。
busy = 另一项更新正在进行。
asks_first = 你还需要在那台电脑上允许此设备。
allow_there = { $computer ->
    [unnamed] 请先在电脑上允许此设备。授权请求已显示在那台电脑的屏幕上。
   *[other] 请先在 { $computer } 上允许此设备。授权请求已显示在那台电脑的屏幕上。
}
doesnt_start = { $computer ->
    [unnamed] 电脑还没有开始更新。
   *[other] { $computer } 还没有开始更新。
}
not_started = 未开始。

but_not_running = { $computer ->
    [unnamed] 电脑已更新，但 { $parts } 未运行。
   *[other] { $computer } 已更新，但 { $parts } 未运行。
}
but_need_attention = { $computer ->
    [unnamed] 电脑已更新，但 { $parts } 需要你处理。
   *[other] { $computer } 已更新，但 { $parts } 需要你处理。
}
didnt_finish = { $computer ->
    [unnamed] 电脑上的更新未完成。
   *[other] { $computer } 上的更新未完成。
}
all_the_same = { $computer ->
    [unnamed] { $before }仍要更新下一台电脑吗？
   *[other] { $before }仍要更新 { $computer } 吗？
}

again_too_late = 上次确认已过期。请为 { $computers } 再确认一次。
again_too_late_count = 上次确认已过期。请为 { NUMBER($count) } 台电脑再确认一次。
again_changed = 待安装的更新和之前不同。请为 { $computers } 再确认一次。
again_changed_count = 待安装的更新和之前不同。请为 { NUMBER($count) } 台电脑再确认一次。
again = 请为 { $computers } 再确认一次。
again_count = 请为 { NUMBER($count) } 台电脑再确认一次。

refused_changed = { $computer ->
    [unnamed] 电脑上待安装的更新和之前不同。请查看后再确认一次。
   *[other] { $computer } 上待安装的更新和之前不同。请查看后再确认一次。
}
refused_too_late = 上次确认已过期。请再确认一次。
refused_clocks = { $computer ->
    [unnamed] 此设备与电脑的时间相差太大。请检查两边的时间，然后再确认一次。
   *[other] 此设备与 { $computer } 的时间相差太大。请检查两边的时间，然后再确认一次。
}
refused_not_kept = { $computer ->
    [unnamed] 电脑上已没有你的确认。请再确认一次。
   *[other] { $computer } 上已没有你的确认。请再确认一次。
}
refused_not_valid = { $computer ->
    [unnamed] 电脑没能接受你的确认，因此没有进行更新。
   *[other] { $computer } 没能接受你的确认，因此没有进行更新。
}
rests_on = { $computer ->
        [unnamed] 暂时不工作
       *[other] 暂时不在 { $computer } 上工作
    }
rests_removed = { $computer ->
        [unnamed] 那台电脑已从你的账户中移除，因此这个 Fonso 暂时不在那台电脑上工作。
       *[other] { $computer } 已从你的账户中移除，因此这个 Fonso 暂时不在那里工作。
    }
rests_open_there = 如果想让它重新工作，请在那台电脑的 Alfonso 中打开“电脑”页面。
rests_for_now = { $computer ->
        [unnamed] 这个 Fonso 暂时不工作。
       *[other] 这个 Fonso 暂时不在 { $computer } 上工作。
    }
removed_here = 这台电脑已从你的账户中移除
rest_here_one = { $fonso ->
        [unnamed] 这台电脑上的 Fonso 可能已经在另一台电脑上工作，因此它暂时不在这里工作，它的自动化也不会在这里运行。发给它的消息会暂时搁置。重新添加这台电脑后，一切会自行继续。
       *[other] { $fonso } 可能已经在另一台电脑上工作，因此暂时不在这里工作，它的自动化也不会在这里运行。发给它的消息会暂时搁置。重新添加这台电脑后，一切会自行继续。
    }
rest_here_several = 这台电脑上的 { $count } 个 Fonso 可能已经在另一台电脑上工作，因此它们暂时不在这里工作，它们的自动化也不会在这里运行。发给它们的消息会暂时搁置。重新添加这台电脑后，一切会自行继续。
add_again = 添加这台电脑…
let_one_work = 允许它在这里工作
let_several_work = 允许它们在这里工作
only_if_one = 如果其他电脑上有这个 Fonso，就不要允许它在这里工作。否则，同一个 Fonso 可能会同时在两台电脑上工作。
only_if_several = 只要其中有一个 Fonso 在别的电脑上，就不要允许它们在这里工作。否则，已经在别的电脑上工作的 Fonso 就会同时在两台电脑上工作。
rests_here = 暂时不在这里工作
rests_here_because = 这台电脑已从你的账户中移除，因此暂时不在这里工作。
rests_here_in_chat = { $fonso ->
        [unnamed] 这台电脑已从你的账户中移除，因此这个 Fonso 暂时不在这里工作。你的消息会暂时搁置。
       *[other] 这台电脑已从你的账户中移除，因此 { $fonso } 暂时不在这里工作。你的消息会暂时搁置。
    }
open_computers = 打开“电脑”页面
waits_while_resting = { $fonso ->
        [unnamed] 等待中。这个 Fonso 暂时不在这里工作。
       *[other] 等待中。{ $fonso } 暂时不在这里工作。
    }
