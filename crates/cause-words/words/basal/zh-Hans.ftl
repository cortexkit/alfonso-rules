agent_archived = 这个自动化所属的 Fonso 已归档。
    .help = 请先恢复这个 Fonso，再更改它的自动化。
agent_moved = 这个 Fonso 已迁移到另一台电脑。
    .help = 请在那台电脑上管理这个自动化。
agent_moving = 这个 Fonso 正在迁移到另一台电脑。
    .help = 迁移期间不会开始新的运行。之后，有些自动化可能需要批准。
agent_rests = { $computer ->
        [here] 这台电脑已从你的账户中移除，因此这个 Fonso 暂时不在这里工作。
        [unnamed] 那台电脑已从你的账户中移除，因此这个 Fonso 暂时不在那里工作。
       *[other] { $computer } 已从你的账户中移除，因此这个 Fonso 暂时不在那里工作。
    }
    .help = 你允许它重新在那里工作后，它的自动化会自行继续。
agent_rests_other = { $computer ->
        [here] 这个 Fonso 暂时不在这台电脑上工作。
        [unnamed] 这个 Fonso 暂时不在那台电脑上工作。
       *[other] 这个 Fonso 暂时不在 { $computer } 上工作。
    }
agent_retired = 这个自动化需要的 Fonso 已经退休。
    .help = 请让一个 Fonso 重新设置它，不再使用已退休的 Fonso。
approval_declined = 你拒绝了运行这个自动化的请求。
    .help = 如果现在想要它，请让 Fonso 安装一个新版本。
approval_expired = 批准请求没有得到回答就结束了。
    .help = 请让 Fonso 重新安装这个自动化，这样会收到新的请求。
bus_unreachable = { $duration ->
        [missing] “{ -automations }”无法接收事件。
       *[other] “{ -automations }”已有 { $duration } 无法接收事件。
    }
    .help = 它会继续尝试。有些事件可能会晚到，或因太旧而无法使用。
computer_replaced = 这台电脑已被取代，因此这个自动化已暂停。
event_reader_retrying = “{ -automations }”正在重新尝试接收事件。有些自动化可能会晚一点开始。
    .help = 有些事件到达时可能已太旧，无法使用。
flow_change_unknown = “{ -automations }”无法确认更改是否已生效。
    .help = 请先查看这个自动化，再决定是否重试。
flow_needs_reconcile = 无法判断这个自动化的某个步骤是否已完成。
    .help = 重复这个步骤之前，请先查看它做了什么。
flow_not_found = 找不到这个自动化。
    .help = 请刷新列表。
flow_read_failed = “{ -automations }”未能读取所请求的信息。
    .help = 请稍后重试。
flow_removed = 这个自动化已被移除。
key_not_granted = 这个自动化没有获得使用某个必需密钥的权限。
    .help = 请添加这个密钥，然后让 Fonso 安装这个自动化的新版本。
managed_copy = 你不能从自动化列表中移除这个自动化。
    .help = 请在设置它的地方更改。
module_not_running = { $computer ->
        [here] “{ $module }”没有在这台电脑上运行。
        [unnamed] “{ $module }”没有在那台电脑上运行。
       *[other] “{ $module }”没有在 { $computer } 上运行。
    }
    .help = { $computer ->
        [here] 请检查这里是否已安装它。
        [unnamed] 请检查那台电脑上是否已安装它。
       *[other] 请检查 { $computer } 上是否已安装它。
    }
move_check_pending = 这个自动化在新电脑上的检查未能完成。
    .help = “{ -automations }”会再次尝试。
move_install_failed = 这个自动化未能安装到新电脑上。
    .help = “{ -automations }”会在一小时内再次尝试。
move_not_checked = 这个自动化还没有在新电脑上检查过。
move_package_missing = { $computer ->
        [here] 这台电脑上没有这个自动化所需软件包的已批准版本。
        [unnamed] 那台电脑上没有这个自动化所需软件包的已批准版本。
       *[other] { $computer } 上没有这个自动化所需软件包的已批准版本。
    }
    .help = { $computer ->
        [here] 请在这台电脑上安装这个软件包。
        [unnamed] 请在那台电脑上安装这个软件包。
       *[other] 请在 { $computer } 上安装这个软件包。
    }
move_reason_unknown = 无法判断这个自动化为什么在迁移后仍在等待。
    .help = 请稍后重试。
move_settings_invalid = 这个自动化的设置在新电脑上不起作用。
    .help = 请让 Fonso 用其他设置启动它。
move_version_mismatch = { $computer ->
        [here] 同一版本的软件包在这台电脑上包含不同的指令。
        [unnamed] 同一版本的软件包在那台电脑上包含不同的指令。
       *[other] 同一版本的软件包在 { $computer } 上包含不同的指令。
    }
    .help = 请更新这个软件包。
permission_lost = 这个自动化失去了一项必需的权限。
    .help = 请检查它的权限。如果恢复权限后它仍处于暂停状态，请选择“继续”。
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] 这台电脑拒绝了一个自动化权限请求。
           *[other] 这台电脑拒绝了 { $count } 个自动化权限请求。
        }
        [unnamed] { $count ->
            [missing] 那台电脑拒绝了一个自动化权限请求。
           *[other] 那台电脑拒绝了 { $count } 个自动化权限请求。
        }
       *[other] { $count ->
            [missing] { $computer } 拒绝了一个自动化权限请求。
           *[other] { $computer } 拒绝了 { $count } 个自动化权限请求。
        }
    }
    .help = 需要这些权限的自动化可能无法运行。
persona_off = 提供这个自动化的角色设定已关闭。
    .help = 请重新开启这个角色设定。
persona_unknown = 这个软件包没有适用于该角色设定的自动化。
    .help = 请刷新列表。
rate_paused = 这个自动化多次达到上限，因此已暂停。
    .help = 在你重新开启之前，它会一直暂停。
restarting_after_error = “{ -automations }”因出错而停止，需要重新启动。
    .help = CortexKit 会再次尝试启动它。如果仍然失败，请让 CortexKit 自行检查。
restore_automations_paused = 恢复之后，有 { $count } 个自动化处于暂停状态，方便你先查看一下。
    .help = 在你重新开启之前，会一直保持暂停。
restore_reminders_due = 有 { $count } 个提醒在恢复之前就该发出了，但你可能从未收到。
    .help = 请先查看你收到了哪些，再决定要不要重新设置提醒。
restore_reminders_unfinished = 备份显示有 { $count } 个提醒已经开始，但没有显示是否完成。你可能从未收到。
    .help = 请先查看你收到了哪些，再决定要不要重新设置提醒。
restore_changed = 自上次查看后，内容已更改。请重新检查。
restore_folder_needed = 请在恢复后的电脑上重新选择项目文件夹。
restore_not_verified = 恢复后的电脑无法验证这个自动化。
restore_package_unconfirmed = 恢复后的电脑无法确认是否有相同的软件包。
restore_permission_needed = 这个自动化需要在恢复后的电脑上获得权限。
restore_reminder_missed = 这条提醒在待检查列表中，不会再次运行。
restore_time_ended = 这个自动化的结束日期已过。
restore_undo_pending = 撤销尚未完成。
    .help = 请重试撤销这次恢复。
restore_home_unconfirmed = “{ -automations }”无法确认这个 Fonso 的数据和聊天记录是否保存在这台电脑上，因此这项自动化仍处于关闭状态。
restore_kind_stays_off = 恢复到另一台电脑后，这类自动化会保持关闭。
    .help = 如果这项自动化应在这台电脑上运行，请继续运行这项自动化。
restore_schedule_unreadable = 无法读取这项自动化已保存的定时计划，因此它仍处于关闭状态。
    .help = 请移除它，然后重新设置。
restore_waits_for_package = { $computer ->
        [here] 所需的软件包在这台电脑上安装并获得批准后，这个自动化会自动继续运行。
        [unnamed] 所需的软件包在那台电脑上安装并获得批准后，这个自动化会自动继续运行。
       *[other] 所需的软件包在 { $computer } 上安装并获得批准后，这个自动化会自动继续运行。
    }
restore_package_approval_required = 这个版本的软件包需要先在这台电脑上重新获得批准，你才能继续运行这个自动化。
restore_review_not_ready = 待检查的自动化列表尚未准备好。
    .help = 请稍后再试。
returned_without_data = 这个 Fonso 曾在另一台电脑上运行，回来时没有带回较新的数据。这项自动化可能已经在那里运行过。
    .help = 如果这项自动化应在这台电脑上运行，请继续运行这项自动化。
restore_stage_failed = 无法准备来自备份的副本。原有的内容没有任何变化。
    .help = 请确认磁盘工作正常且有可用空间，然后重试。
restore_swap_failed = “{ -automations }”未能完成已恢复数据的移动。
    .help = 请撤销恢复操作。如有必要，可以再次执行撤销操作。
run_cancelled = 这次运行已取消。有些步骤可能已经完成。
run_engine_mismatch = 这次运行无法继续，因为负责运行的程序已经改变。
run_failed = 这次运行失败了。有些步骤可能已经完成。
run_log_damaged = “{ -automations }”无法启动，因为未完成运行的记录已损坏。
    .help = 请让 CortexKit 自行检查。它会告诉你可以怎样恢复。
start_failed = “{ -automations }”未能启动。
    .help = CortexKit 会再次尝试启动它。如果仍然失败，请让 CortexKit 自行检查。
starting = “{ -automations }”正在启动。
stopping = “{ -automations }”正在停止。
template_copies_allowed = Fonso 现在可以自行启动此自动化的副本。
template_copies_in_all = 总共最多可以运行 { $after } 个副本，之前最多 { $before } 个。
template_copies_no_total_limit = 副本总数不再有限制。之前总共最多可以运行 { $before } 个。
template_copies_per_fonso = 此自动化的副本，每个 Fonso 最多可以有 { $after } 个，之前最多 { $before } 个。
template_due_date_not_shown = 等待此自动化的看板事项不再将自动化的预定运行时间显示为截止时间。
template_due_date_shown = 等待此自动化的看板事项现在会将自动化的预定运行时间显示为截止时间。
template_no_longer_copied = 此自动化不再以 Fonso 自行启动的副本形式运行。
template_rule_changed = 模板的一条规则已更改，允许的范围可能比以前更大。
template_setting_wider = 设置“{ $setting }”允许的范围比以前更大。
waiting_for_card = 这个自动化需要你的批准。
    .help = 请查看批准请求。
waiting_for_key = 这个自动化需要的一个密钥还没有得到确认。
    .help = 请查看是否需要添加这个密钥。
worker_missing = 找不到运行你的自动化的程序。
    .help = 请重新安装它。
worker_needs_native_program = “{ -automations }”无法运行，因为一台使用 Arm 处理器的电脑上安装了 x64 版本的 CortexKit。
    .help = 请在那台电脑上安装 Arm64 版本的 CortexKit。
worker_start_failed = 未能启动运行你的自动化的程序。
    .help = CortexKit 会再次尝试启动它。如果仍然失败，请让 CortexKit 自行检查。
automation_skipped_by_undo = 这项自动化到了预定的运行时间，当时系统正在使用恢复后的数据。它可能已经运行过，因此没有再次运行。
reminder_skipped_by_undo = 这条提醒到了预定的发送时间，当时系统正在使用恢复后的数据。它可能已经发出，因此没有再次发送。
reminder_missed_by_restore = 恢复后的自动化还没能启动，这条提醒就到了预定发送时间。它可能已经发出，因此没有再次发送。
