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
    .help = 请重新开始更新。它会完成剩下的部分，或将其撤销。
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
    .help = 请直接在电脑上登录，然后重试。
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
verify_withdrawn = 还没有得到有效的回答，“请验证身份”就关闭了。
    .help = 如果你仍想继续，请重试。
verify_wrong_password = 密码没有得到确认。
    .help = 请用你登录电脑时使用的密码重试。
