answered_elsewhere = 这个问题已在别处得到回答，或已经关闭。你的回答未生效。
approval_key_unknown = 此设备还不能批准那台电脑上的请求。
    .help = 请在那台电脑上回答，或在另一台有权批准其请求的设备上回答。
approval_key_waits = 此设备正在等待授权，以便批准那台电脑上的请求。
    .help = 请在那台电脑上回答有关此设备的问题，然后重试。
approval_proof_invalid = 电脑无法验证你的批准操作。未批准任何请求。
    .help = 请在那台电脑上回答，或在另一台有权批准其请求的设备上回答。
computer_needs_sign_in = 请登录你的账户，以便在这台电脑上启动 { -cortexkit }。
    .help = 请在这台电脑上登录。

ask_approver_device = 允许“{ $device }”（{ $kind ->
        [phone] 手机
        [paired_computer] 已配对的电脑
       *[this_computer] 这台电脑
    }，{ $fingerprint }）批准这台电脑上的请求。如果这不是你预期的操作，请拒绝
    .alone = 允许“{ $device }”（{ $kind ->
        [phone] 手机
        [paired_computer] 已配对的电脑
       *[this_computer] 这台电脑
    }，{ $fingerprint }）批准这台电脑上的请求吗？如果这不是你预期的操作，请拒绝。
ask_approver_key = 允许“{ $device }”（{ $kind }，{ $fingerprint }）批准这台电脑上的请求。如果这不是你预期的操作，请拒绝
    .alone = 允许“{ $device }”（{ $kind }，{ $fingerprint }）批准这台电脑上的请求吗？如果这不是你预期的操作，请拒绝。
ask_reset_approvers = 重新建立可批准请求的设备列表，因为这台电脑在你的账户中有了新身份
    .alone = 这台电脑在你的账户中有了新身份。要重新建立可批准请求的设备列表吗？

helpers_not_ended = { -cortexkit } 未能确认由某个部分启动的程序是否已经结束。这个部分的数据没有更改。
part_busy = “{ $module }”正忙于其他任务。
    .help = 请稍后重试。
part_coming_back = 正在从备份中恢复“{ $module }”的数据。这可能需要几个小时。
    .help = 恢复完成后，“{ $module }”会重新启动。请到那时再试。
part_needs_update = “{ $module }”需要 { -cortexkit } 的另一个部分，但那个部分缺失或版本太旧。
    .help = 请检查是否有更新，以及是否都已安装。
part_not_installed = { $computer ->
        [here] 这台电脑上没有安装“{ $module }”。
        [unnamed] 那台电脑上没有安装“{ $module }”。
       *[other] { $computer } 上没有安装“{ $module }”。
    }
    .help = 如果你想使用它，请先安装。
part_not_working = “{ $module }”目前无法工作。
part_settings_unreadable = { -cortexkit } 无法读取你已批准的设置，因此“{ $module }”无法启动。
    .help = 请重新批准这些设置，或让 { -cortexkit } 自行检查。
part_starting = “{ $module }”还在启动。
    .help = 请稍后重试。
part_stopped = “{ $module }”没有运行。
    .help = 请重新启动它。如果它再次停止，请让 { -cortexkit } 自行检查。
part_switched_off = “{ $module }”已关闭。
    .help = 如果你想使用它，请将它开启。
part_waits_for_settings = “{ $module }”的设置或程序有一项更改需要批准，批准后它才能启动。
    .help = 请查看正在等待你批准的更改。
update_cut_off = 上一次更新结束时没有报告结果。
    .help = 请重新开始更新。它会完成剩下的部分，或撤销这次更新。
verify_another_open = { -cortexkit } 还在等待之前一次“请验证身份”的回答。
    .help = 请先回答或关闭那个问题，然后重试。
verify_declined = 对“请验证身份”的回答是“否”。
verify_failed = { -cortexkit } 未能确认是不是你本人。
    .help = 请重试。如果一直这样，请让 { -cortexkit } 自行检查。
verify_needs_setup = { $computer ->
        [here] 这台电脑还没有为“请验证身份”做好设置。
        [unnamed] 那台电脑还没有为“请验证身份”做好设置。
       *[other] { $computer } 还没有为“请验证身份”做好设置。
    }
    .help = 请再次运行初始设置，它会补上缺少的部分。
verify_no_password = { $computer ->
        [here] 你在这台电脑上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
        [unnamed] 你在那台电脑上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
       *[other] 你在 { $computer } 上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
    }
    .help = 请为这个用户账户设置密码，然后重试。
verify_nobody_here = { $computer ->
        [here] 这台电脑上没有人登录，因此无法显示“请验证身份”。
        [unnamed] 那台电脑上没有人登录，因此无法显示“请验证身份”。
       *[other] { $computer } 上没有人登录，因此无法显示“请验证身份”。
    }
    .help = 请到无法显示验证提示的那台电脑前登录，然后重试。
verify_not_for_root = { $computer ->
        [here] { -cortexkit } 在这台电脑上以“root”账户运行，而“请验证身份”不适用于这个账户。
        [unnamed] { -cortexkit } 在那台电脑上以“root”账户运行，而“请验证身份”不适用于这个账户。
       *[other] { -cortexkit } 在 { $computer } 上以“root”账户运行，而“请验证身份”不适用于这个账户。
    }
    .help = 请用你自己的用户账户安装并使用 { -cortexkit }。
verify_not_possible = { $computer ->
        [here] “请验证身份”无法在这台电脑上使用。
        [unnamed] “请验证身份”无法在那台电脑上使用。
       *[other] “请验证身份”无法在 { $computer } 上使用。
    }
verify_only_in_app = 这无法在终端中确认。
    .help = 请在 Alfonso 中操作。
verify_timed_out = 没有人及时回答“请验证身份”。
    .help = 请重试并回答问题。
verify_wait_a_moment = 对“请验证身份”的回答多次是“否”，因此下一次提问需要等一等。
    .help = 请在 { LEFT($until) } 后重试。
verify_withdrawn = 还没有任何回答生效，“请验证身份”就关闭了。
    .help = 如果你仍想继续，请重试。
verify_wrong_password = 密码没有得到确认。
    .help = 请用你登录电脑时使用的密码重试。

ask_add_parts = 将{ WORDS($parts, -cortexkit-part) }添加到 { -cortexkit }。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 将{ WORDS($parts, -cortexkit-part) }添加到 { -cortexkit } 吗？{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_approve_review = 批准来自 { $computer } 的请求。请先核对 { $computer } 上显示的确认码是否相同：{ $code }
    .alone = 批准来自 { $computer } 的请求吗？请先核对 { $computer } 上显示的确认码是否相同：{ $code }
ask_change_level = { $from ->
        [missing] 将安全级别设为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”
        [open] 将安全级别从“开放”改为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”
        [balanced] 将安全级别从“均衡”改为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”
        [careful] 将安全级别从“谨慎”改为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”
       *[locked] 将安全级别从“锁定”改为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”
    }。{ $count ->
        [0] 其他设置不变
       *[other] 将更改 { $count } 项设置
    }。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = { $from ->
        [missing] 将安全级别设为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”吗？
        [open] 将安全级别从“开放”改为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”吗？
        [balanced] 将安全级别从“均衡”改为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”吗？
        [careful] 将安全级别从“谨慎”改为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”吗？
       *[locked] 将安全级别从“锁定”改为“{ $to ->
                [open] 开放
                [balanced] 均衡
                [careful] 谨慎
               *[locked] 锁定
            }”吗？
    }{ $count ->
        [0] 其他设置不变
       *[other] 将更改 { $count } 项设置
    }。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_control_parts = 允许最长 30 分钟：停止、启动和替换 { -cortexkit } 的各个部分，并应用更改后的设置。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 要允许在最长 30 分钟的时间内停止、启动和替换 { -cortexkit } 的各个部分，并应用更改后的设置吗？{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_delete_account = 删除你的 { -cortexkit } 账户。删除一旦开始，就无法撤销
    .alone = 删除你的 { -cortexkit } 账户吗？删除一旦开始，就无法撤销。
ask_keep_level = 保持当前的安全级别，更新后也不变。现在不会更改任何设置。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 保持当前的安全级别，更新后也不变吗？现在不会更改任何设置。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_prepare_update = 准备 { -cortexkit } 服务的更新。新版本启动前会先经过检查。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 准备 { -cortexkit } 服务的更新吗？新版本启动前会先经过检查。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_protection_off = 关闭设置保护。之后，你运行的任何程序都能更改 { -cortexkit } 的设置。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 关闭设置保护吗？之后，你运行的任何程序都能更改 { -cortexkit } 的设置。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_protection_on = 开启设置保护。之后，设置的更改要经你批准才会生效。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 开启设置保护吗？之后，设置的更改要经你批准才会生效。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_release_name = 放弃为“{ $module }”保留的名称。之后，其他程序可以使用这个名称。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 放弃为“{ $module }”保留的名称吗？之后，其他程序可以使用这个名称。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_reload = 重新启动“{ $module }”，让它重新读取自己的设置。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 重新启动“{ $module }”，让它重新读取自己的设置吗？{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_remove_parts = 从 { -cortexkit } 中移除{ WORDS($parts, -cortexkit-part) }。数据会保留在这台电脑上。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 从 { -cortexkit } 中移除{ WORDS($parts, -cortexkit-part) }吗？数据会保留在这台电脑上。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_repair_parts = 修复 { -cortexkit } 设置中{ WORDS($parts, -cortexkit-part) }的条目。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 修复 { -cortexkit } 设置中{ WORDS($parts, -cortexkit-part) }的条目吗？{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_rescan = 按你确认时的内容应用 { -cortexkit } 服务的设置文件。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 按你确认时的内容应用 { -cortexkit } 服务的设置文件吗？{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_restart = 重新启动“{ $module }”。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 重新启动“{ $module }”吗？{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_start = 启动“{ $module }”。它之前已被停止。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 启动“{ $module }”吗？它之前已被停止。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_stop = 停止“{ $module }”。在有人启动它之前，它不会运行。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 停止“{ $module }”吗？在有人启动它之前，它不会运行。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_swap = 让新启动的“{ $module }”接替正在运行的那份。运行不会中断。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 让新启动的“{ $module }”接替正在运行的那份吗？运行不会中断。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
ask_update_service = 更新 { -cortexkit } 服务，更新时不重新启动。{ $who ->
        [alfonso] 请求来自 Alfonso
        [unknown] 警告：请求来自未知程序
       *[program] { $program ->
            [missing] 警告：请求来自未知程序
           *[other] 请求来自程序“{ $program }”
        }
    }
    .alone = 更新 { -cortexkit } 服务吗？更新时不重新启动。{ $who ->
        [alfonso] 请求来自 Alfonso。
        [unknown] 警告：请求来自未知程序。
       *[program] { $program ->
            [missing] 警告：请求来自未知程序。
           *[other] 请求来自程序“{ $program }”。
        }
    }
continue_no_progress = 恢复任务已重新启动三次，但没有进展。
    .help = 请继续恢复，或撤销恢复。
module_not_stopped = { -cortexkit } 的一个部分没有停止，因此暂时无法替换它的数据。
    .help = 请继续恢复，以便重试。
copied_computer = { $computer ->
        [here] 这台电脑上的 { -cortexkit } 是从另一台电脑复制过来的，因此还没有在这里运行。
        [unnamed] 那台电脑上的 { -cortexkit } 是从另一台电脑复制过来的，因此还没有在那里运行。
       *[other] { $computer } 上的 { -cortexkit } 是从另一台电脑复制过来的，因此还没有在那里运行。
    }
    .help = 请选择继续使用哪一台电脑。
replaced_computer = { $computer ->
        [here] 另一台电脑已取代这台电脑，因此 { -cortexkit } 没有在这里运行。
        [unnamed] 另一台电脑已取代那台电脑，因此 { -cortexkit } 没有在那里运行。
       *[other] 另一台电脑已取代 { $computer }，因此 { -cortexkit } 没有在那里运行。
    }
    .help = { $computer ->
            [here] 请继续使用另一台电脑。如果重新使用这台电脑，其中的 Fonso 及其聊天可能会被永久删除。
            [unnamed] 请继续使用另一台电脑。如果重新使用旧电脑，其中的 Fonso 及其聊天可能会被永久删除。
           *[other] 请继续使用另一台电脑。如果重新使用 { $computer }，其中的 Fonso 及其聊天可能会被永久删除。
        }
note_approvers_start_anew = 在你再次允许之前，你的设备无法在这里批准请求。
note_approvers_place_adder = 任何人用此代码添加这台电脑后，也能批准或拒绝这台电脑上的请求。
