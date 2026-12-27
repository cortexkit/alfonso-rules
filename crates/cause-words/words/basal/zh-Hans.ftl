agent_archived = 这个自动化所属的 Fonso 已归档。
    .help = 请先恢复这个 Fonso，再更改它的自动化。
agent_moved = 这个 Fonso 已迁移到另一台电脑。
    .help = 请在那台电脑上管理这个自动化。
agent_moving = 这个 Fonso 正在迁移到另一台电脑。
    .help = 请在迁移完成后重试。
agent_retired = 这个自动化需要的 Fonso 已经退休。
approval_declined = 你拒绝了运行这个自动化的请求。
    .help = 如果现在想要它，请让 Fonso 安装一个新版本。
approval_expired = 批准请求没有得到回答就结束了。
    .help = 请让 Fonso 重新安装这个自动化，这样会收到新的请求。
bus_unreachable = { $duration ->
        [missing] “{ -automations }”无法接收事件。
       *[other] “{ -automations }”已有 { $duration } 无法接收事件。
    }
event_reader_retrying = “{ -automations }”正在重新尝试接收事件。有些自动化可能会晚一点开始。
flow_change_unknown = “{ -automations }”无法确认更改是否已生效。
    .help = 请先查看这个自动化，再决定是否重试。
flow_needs_reconcile = 无法判断这个自动化的某个步骤是否已完成。
    .help = 请先查看请求，再决定是否重复这个步骤。
flow_not_found = 找不到这个自动化。
flow_read_failed = “{ -automations }”未能读取所请求的信息。
flow_removed = 这个自动化已被移除。
key_not_granted = 这个自动化没有获得使用某个必需密钥的权限。
    .help = 请添加这个密钥，然后让 Fonso 安装这个自动化的新版本。
managed_copy = 你不能从自动化列表中移除这个自动化。
module_not_running = { $computer ->
        [here] “{ $module }”没有在这台电脑上运行。
       *[other] “{ $module }”没有在 { $computer } 上运行。
    }
    .help = { $computer ->
        [here] 请检查这里是否已安装它。
       *[other] 请检查 { $computer } 上是否已安装它。
    }
move_check_pending = 这个自动化在新电脑上的检查未能完成。
    .help = “{ -automations }”会再次尝试。
move_install_failed = 这个自动化未能安装到新电脑上。
    .help = “{ -automations }”会在一小时内再次尝试。
move_not_checked = 这个自动化还没有在新电脑上检查过。
move_package_missing = { $computer ->
        [here] 这台电脑上没有这个自动化所需软件包的已批准版本。
       *[other] { $computer } 上没有这个自动化所需软件包的已批准版本。
    }
    .help = { $computer ->
        [here] 请在这台电脑上安装这个软件包。
       *[other] 请在 { $computer } 上安装这个软件包。
    }
move_reason_unknown = 无法判断这个自动化为什么在迁移后仍在等待。
move_settings_invalid = 这个自动化的设置在新电脑上不起作用。
    .help = 请让 Fonso 用其他设置启动它。
move_version_mismatch = { $computer ->
        [here] 同一版本的软件包在这台电脑上包含不同的指令。
       *[other] 同一版本的软件包在 { $computer } 上包含不同的指令。
    }
    .help = 请更新这个软件包。
permission_lost = 这个自动化失去了一项必需的权限。
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] 这台电脑拒绝了一个自动化权限请求。
           *[other] 这台电脑拒绝了 { $count } 个自动化权限请求。
        }
       *[other] { $count ->
            [missing] { $computer } 拒绝了一个自动化权限请求。
           *[other] { $computer } 拒绝了 { $count } 个自动化权限请求。
        }
    }
persona_off = 提供这个自动化的角色设定已关闭。
persona_unknown = 这个软件包没有适用于该角色设定的自动化。
rate_paused = 这个自动化多次达到上限，因此已暂停。
restarting_after_error = “{ -automations }”因出错而停止，需要重新启动。
run_cancelled = 这次运行已取消。有些步骤可能已经完成。
run_engine_mismatch = 这次运行无法继续，因为负责运行的程序已经改变。
run_failed = 这次运行失败了。有些步骤可能已经完成。
run_log_damaged = “{ -automations }”无法启动，因为未完成运行的记录已损坏。
start_failed = “{ -automations }”未能启动。
starting = “{ -automations }”正在启动。
stopping = “{ -automations }”正在停止。
waiting_for_card = 这个自动化需要你的批准。
    .help = 请查看批准请求。
waiting_for_key = 这个自动化需要的一个密钥还没有得到确认。
worker_missing = 找不到运行你的自动化的程序。
    .help = 请重新安装它。
worker_start_failed = 未能启动运行你的自动化的程序。
