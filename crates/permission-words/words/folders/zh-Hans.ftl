folders_approve = 批准…

folders_approved = 已批准

folders_cant_verify = { $computer ->
    [unnamed] 无法核实这个文件夹，因此不清楚它在那台电脑上是否已批准。
   *[other] 无法核实这个文件夹，因此不清楚它在 { $computer } 上是否已批准。
}

folders_changed = 文件夹有变化。请重新检查。

folders_checking = 正在检查…

folders_checking_one = 正在检查文件夹…

folders_declined = 你没有批准它。

folders_no_check = { $computer ->
    [unnamed] 那台电脑未能请你确认，因此这个文件夹在那里没有获得批准。
   *[other] { $computer } 未能请你确认，因此这个文件夹在那里没有获得批准。
}

folders_none = 没有文件夹。

folders_not_approved = { $computer ->
    [unnamed] 这个文件夹在那台电脑上没有获得批准。
   *[other] 这个文件夹在 { $computer } 上没有获得批准。
}

folders_not_confirmed = { $computer ->
    [unnamed] 不清楚这个文件夹在那台电脑上是否已批准。
   *[other] 不清楚这个文件夹在 { $computer } 上是否已批准。
}

folders_not_read = { $computer ->
    [unnamed] 无法读取那台电脑上的文件夹。
   *[other] 无法读取 { $computer } 上的文件夹。
}

folders_not_read_any = { $computer ->
    [unnamed] 无法读取那台电脑上的文件夹，因此不清楚哪些已批准。
   *[other] 无法读取 { $computer } 上的文件夹，因此不清楚哪些已批准。
}

folders_not_read_older = { $computer ->
    [unnamed] 无法读取那台电脑上的文件夹，因此这里显示的内容可能不是最新的。
   *[other] 无法读取 { $computer } 上的文件夹，因此这里显示的内容可能不是最新的。
}

folders_not_read_this = { $computer ->
    [unnamed] 无法读取那台电脑上的文件夹，因此不清楚这个文件夹目前是否已批准。
   *[other] 无法读取 { $computer } 上的文件夹，因此不清楚这个文件夹目前是否已批准。
}

folders_not_sent = { $computer ->
    [unnamed] 批准没有送达那台电脑。请再试一次。
   *[other] 批准没有送达 { $computer }。请再试一次。
}

folders_not_shown = { $computer ->
    [unnamed] 那台电脑拒绝显示它的文件夹。
   *[other] { $computer } 拒绝显示它的文件夹。
}

folders_on_computer = { $computer ->
    [unnamed] 请在那台电脑上批准它。
   *[other] 请在 { $computer } 上批准它。
}

folders_project = 项目文件夹

folders_projects = 项目

folders_reading = 正在读取文件夹…

folders_refused = { $computer ->
    [unnamed] 那台电脑拒绝了这次批准，因此这个文件夹在那里没有获得批准。
   *[other] { $computer } 拒绝了这次批准，因此这个文件夹在那里没有获得批准。
}

folders_title = 文件夹批准

folders_too_old = { $computer ->
    [unnamed] 那台电脑的文件夹还无法在这里显示。请更新那台电脑上的 CortexKit。
   *[other] { $computer } 的文件夹还无法在这里显示。请更新那台电脑上的 CortexKit。
}

folders_unreadable = { $count ->
   *[other] { $computer ->
        [unnamed] 有 { NUMBER($count) } 个文件夹无法在这里显示。请在那台电脑上查看。
       *[other] 有 { NUMBER($count) } 个文件夹无法在这里显示。请在 { $computer } 上查看。
    }
}

folders_waiting = 正在等待确认…

folders_warning = 请只批准你信任的文件夹。Fonso 可以读取和更改已批准文件夹中的文件。

folders_workspace = 工作区文件夹

folders_workspaces = 工作区

folders_yes = 批准
