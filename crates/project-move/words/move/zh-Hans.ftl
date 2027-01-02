workspace = 工作区
change = 更改
no_workspace = 无工作区
unnamed_workspace = 未命名的工作区
choose = { $computer ->
    [here] { $project ->
        [unnamed] 在这台电脑上。请选择要将这个项目移到哪个工作区。
       *[other] 在这台电脑上。请选择要将 { $project } 移到哪个工作区。
    }
    [unnamed] { $project ->
        [unnamed] 在那台电脑上。请选择要将这个项目移到哪个工作区。
       *[other] 在那台电脑上。请选择要将 { $project } 移到哪个工作区。
    }
   *[other] { $project ->
        [unnamed] 在 { $computer } 上。请选择要将这个项目移到哪个工作区。
       *[other] 在 { $computer } 上。请选择要将 { $project } 移到哪个工作区。
    }
}
project_count = { NUMBER($count) } 个项目
known_by = { $count }：{ $names }
known_by_more = { $count }：{ $names } 等

title = { $project ->
    [unnamed] { $workspace ->
        [unnamed] 要将这个项目移到这个工作区吗？
       *[other] 要将这个项目移到 { $workspace } 吗？
    }
   *[other] { $workspace ->
        [unnamed] 要将 { $project } 移到这个工作区吗？
       *[other] 要将 { $project } 移到 { $workspace } 吗？
    }
}
stays = 项目的文件夹和专属记忆会随项目保留。
comes_along = { $fonsos } 会随项目一起移动。项目的文件夹和专属记忆会随项目保留。
some_come_along = { NUMBER($count) } 个 Fonso 会随项目一起移动。项目的文件夹和专属记忆会随项目保留。
shares = { $from ->
    [unnamed] { $to ->
        [unnamed] 原工作区共用的规则和记忆会留在那里。移动后，项目将使用新工作区共用的规则和记忆。
       *[other] 原工作区共用的规则和记忆会留在那里。移动后，项目将使用 { $to } 工作区共用的规则和记忆。
    }
   *[other] { $to ->
        [unnamed] { $from } 工作区共用的规则和记忆会留在那里。移动后，项目将使用新工作区共用的规则和记忆。
       *[other] { $from } 工作区共用的规则和记忆会留在那里。移动后，项目将使用 { $to } 工作区共用的规则和记忆。
    }
}
shares_first = { $to ->
    [unnamed] 移动后，项目将使用新工作区共用的规则和记忆。
   *[other] 移动后，项目将使用 { $to } 工作区共用的规则和记忆。
}
ends = { $workspace ->
    [missing] { $fonso } 目前向 { $supervisor } 汇报。移动后这一关系会结束，{ $fonso } 将改为向你汇报。
   *[other] { $fonso } 目前向 { $workspace } 中的 { $supervisor } 汇报。移动后这一关系会结束，{ $fonso } 将改为向你汇报。
}
more_end = { $count ->
    [1] 还有 { NUMBER($count) } 个 Fonso 目前向不会随项目移动的上级汇报。移动项目后，这一汇报关系也会结束，这个 Fonso 将改为向你汇报。
   *[other] 还有 { NUMBER($count) } 个 Fonso 目前向不会随项目移动的上级汇报。移动项目后，这些汇报关系也会结束，这些 Fonso 将改为向你汇报。
}
some_end = { $count ->
    [1] 有 { NUMBER($count) } 个 Fonso 目前向不会随项目移动的上级汇报。移动项目后，这一汇报关系会结束，这个 Fonso 将改为向你汇报。
   *[other] 有 { NUMBER($count) } 个 Fonso 目前向不会随项目移动的上级汇报。移动项目后，这些汇报关系会结束，这些 Fonso 将改为向你汇报。
}
move_now = 移动
cancel = 取消
close = 关闭
try_again = 再试一次

changed = 情况有变。请再看一下。
unread = 目前无法查看移动项目后会有哪些变化。
cant_agree = 你的电脑目前无法就此达成一致。没有移动任何内容。请稍后再试。
gone = 这个项目已不存在。
workspace_gone = 此工作区已不存在。请选择其他工作区。
not_permitted = { $computer ->
    [here] 这台设备无权在这台电脑上移动项目。
    [unnamed] 这台设备无权在那台电脑上移动项目。
   *[other] 这台设备无权在 { $computer } 上移动项目。
}
not_moved = 项目未能移动。
not_known = 目前还不清楚项目是否已移动。
