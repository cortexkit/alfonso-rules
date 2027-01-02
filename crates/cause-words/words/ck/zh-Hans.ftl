network_clock_wrong = { $at ->
        [missing] 这台电脑的时间可能不对。
       *[other] 这台电脑的时间可能不对。当前显示的时间是 { $at }。
    }
    .help = 请校准时间后重试。

account_deletion_pending = { $at ->
        [missing] 你的 { -cortexkit } 账户正在等待删除。
       *[other] 你的 { -cortexkit } 账户正在等待删除，最早会在 { DAY($at) } 删除。
    }
    .help = 如果你想保留账户，请停止删除。
account_has_no_password = { $computer ->
        [here] 你在这台电脑上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
        [unnamed] 你在那台电脑上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
       *[other] 你在 { $computer } 上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
    }
    .help = 请为这个用户账户设置密码，然后重试。
administrator_needed = { $computer ->
        [here] 你在这台电脑上的用户账户无权进行这项更改。
        [unnamed] 你在那台电脑上的用户账户无权进行这项更改。
       *[other] 你在 { $computer } 上的用户账户无权进行这项更改。
    }
    .help = 在电脑上有管理员账户的人可以完成初始设置。
agent_bad_command = 诊断助手目前无法这样做。
agent_busy = 诊断助手还在回答。
    .help = 请等待回答完成，或停止这个回答。
agent_failed = 诊断助手未能继续。
    .help = 如果你仍然需要帮助，请与它开始新的对话。
agent_provider_failed = AI 提供商没有回答你向诊断助手提出的问题。
    .help = 请稍后重试。
agent_setup_failed = 未能安装诊断助手。
    .help = 请检查互联网连接，然后重试。
agent_sign_in_failed = 诊断助手未能使用新的登录。
    .help = 请检查账户或密钥是否正确，然后重试。
agent_sign_in_needed = 诊断助手需要自己的登录。
    .help = 请为它登录，或给它一个 API 密钥。
already_opened = 初始设置已经打开过一次应用，无法再次检查它。
    .help = 请自己打开应用。
app_being_placed = 正在安装应用的新版本。
app_changed = { $app ->
        [missing] 有一个应用在安装后被更改了。
       *[other] 应用“{ $app }”在安装后被更改了。
    }
    .help = 请再次运行初始设置，它会装回正确的应用。
app_did_not_open = 应用通过了检查，但没有打开。
    .help = 请再试着打开一次。
app_files_differ = 应用的文件与下载并检查过的文件不同，因此没有打开应用。
    .help = 打开应用之前，请先再次运行初始设置，它会装回正确的应用。
app_is_open = 应用或它的一部分还在运行，因此新版本还没有安装。
    .help = 请退出应用，之后就可以安装新版本。
app_link_changed = { $app ->
        [missing] 有一个应用现在打开的程序与当初安装的不同。
       *[other] 应用“{ $app }”现在打开的程序与当初安装的不同。
    }
    .help = 请再次运行初始设置，它会装回正确的应用。
app_missing = { $app ->
        [missing] 有一个已安装的应用现在找不到了。
       *[other] 应用“{ $app }”安装过，但现在找不到了。
    }
    .help = 请再次运行初始设置，它会装回正确的应用。
app_not_placed = 应用的新版本已下载，但未能安装。
    .help = 请重新开始更新。
app_only = 安全级别不允许用这种方式让你的电脑加入同一组。
    .help = 请在 Alfonso 中操作。
app_state_unknown = 无法确定应用是否打开着，因此更新没有动它。
    .help = 下一次更新会包含应用的新版本。
approval_timed_out = 没有人及时回答“请验证身份”。
    .help = 请重试并回答问题。
approved_settings_unreadable = { -cortexkit } 无法读取你已批准的设置。
    .help = 请重新批准这些设置。
asked_too_often = 刚才对“请验证身份”的回答是“否”，因此下一次提问需要等一等。
    .help = { $wait ->
        [missing] 请稍后重试。
       *[other] 请在 { $wait } 后重试。
    }
backup_not_possible = { -cortexkit } 未能在更新前创建备份，因此没有更新任何内容。
    .help = 在决定不备份就更新之前，请先检查磁盘是否已满。
bad_args = 当前运行的 { -cortexkit } 版本无法识别这个请求，所以不能让你的电脑加入同一组。
    .help = 请更新 { -cortexkit }。
bootstrap_release_mismatch = 这个安装程序与它要安装的 { -cortexkit } 版本不匹配。
    .help = 请下载最新的安装程序，然后运行那一个。
cancel_hub_has_other_members = { $computer ->
        [here] 这台电脑无法重新成为自己的主电脑。
        [unnamed] 那台电脑无法重新成为自己的主电脑。
       *[other] { $computer } 无法重新成为自己的主电脑。
    }
    .help = 请查看哪些电脑把它用作主电脑，以及它是否仍与其他电脑合并在一起。
cancel_hub_move_held = 主电脑的更换还没有完成。
    .help = 请等待更换完成，然后重试。
cancel_hub_unavailable = 还不能取消加入，因为连接不上你的主电脑。
    .help = 请稍后重试。
cancel_join_changed = 等待确认期间，你的电脑合并情况有了变化。
    .help = 请重试取消合并。
cancel_pending = { $computer ->
        [here] 这台电脑正在重新成为自己的主电脑。
        [unnamed] 那台电脑正在重新成为自己的主电脑。
       *[other] { $computer } 正在重新成为自己的主电脑。
    }
    .help = 要查看结果，请再次运行取消合并的命令。
cancel_unavailable = { $computer ->
        [here] 这个 { -cortexkit } 版本无法让这台电脑重新成为自己的主电脑。
        [unnamed] 这个 { -cortexkit } 版本无法让那台电脑重新成为自己的主电脑。
       *[other] 这个 { -cortexkit } 版本无法让 { $computer } 重新成为自己的主电脑。
    }
    .help = 请更新 { -cortexkit }。
cancel_unconfirmed = 无法确定是否已取消加入。
    .help = 重试之前，请先查看你正在使用哪台主电脑。
cancel_verify_declined = 没有取消加入，因为没有确认是你本人。
    .help = 如果你想取消，请重试并回答问题。
cancel_verify_unavailable = { $computer ->
        [here] 没有取消加入，因为未能在这台电脑上显示“请验证身份”。
        [unnamed] 没有取消加入，因为未能在那台电脑上显示“请验证身份”。
       *[other] 没有取消加入，因为未能在 { $computer } 上显示“请验证身份”。
    }
    .help = 请到无法显示验证提示的那台电脑前重试。
cannot_verify = { $computer ->
        [here] 未能在这台电脑上显示“请验证身份”，因此没有批准任何内容。
        [unnamed] 未能在那台电脑上显示“请验证身份”，因此没有批准任何内容。
       *[other] 未能在 { $computer } 上显示“请验证身份”，因此没有批准任何内容。
    }
    .help = 请重试。如果一直这样，请让 { -cortexkit } 自行检查。
check_diagnostic = { $module ->
        [missing] 检查记录了一些详细信息，在你寻求支持时可能有用。
       *[other] 检查记录了有关“{ $module }”的一些详细信息，在你寻求支持时可能有用。
    }
check_failed = { $module ->
        [missing] 检查的一部分未能完成。
       *[other] 对“{ $module }”的检查未能完成。
    }
    .help = 请让 { -cortexkit } 再次自行检查。如果不起作用，请到 cortexkit.io/support 寻求帮助。
check_skipped = { $module ->
        [missing] 检查的一部分没有做完。
       *[other] 对“{ $module }”的检查没有做完。
    }
check_timed_out = { $module ->
        [missing] 检查的一部分花了太长时间。
       *[other] 对“{ $module }”的检查花了太长时间。
    }
    .help = 请稍后让 { -cortexkit } 再次自行检查。
ckni = 让你的电脑加入同一组，需要你回答一些问题，而这个程序无法向你提问。
    .help = 请在 Alfonso 中操作。
computer_not_supported = { -cortexkit } 不提供适用于这类电脑的版本。
computer_unavailable = { $computer ->
        [missing] 那台电脑连接不上。它可能已关机、处于睡眠状态或离线。
        [unnamed] 那台电脑连接不上。它可能已关机、处于睡眠状态或离线。
       *[other] { $computer } 连接不上。它可能已关机、处于睡眠状态或离线。
    }
    .help = 请检查它是否已开机并连接，然后重试。
contents_unread = { $computer ->
        [here] { -cortexkit } 未能查明这台电脑上有哪些 Fonso 和项目。
        [unnamed] { -cortexkit } 未能查明那台电脑上有哪些 Fonso 和项目。
       *[other] { -cortexkit } 未能查明 { $computer } 上有哪些 Fonso 和项目。
    }
    .help = 请稍后重试。
core_update_incomplete = { $updated ->
        [missing] { $not_updated ->
                [missing] { -cortexkit } 服务已更新，但程序“ck”仍是旧版本。
               *[other] { -cortexkit } 服务已更新，但程序“ck”仍是旧版本。尚未更新：{ $not_updated }。
            }
       *[other] { $not_updated ->
                [missing] { -cortexkit } 服务已更新，但程序“ck”仍是旧版本。已更新：{ $updated }。
               *[other] { -cortexkit } 服务已更新，但程序“ck”仍是旧版本。已更新：{ $updated }。尚未更新：{ $not_updated }。
            }
    }
    .help = 请重新开始更新，完成余下的步骤。
daemon_busy = { -cortexkit } 服务正在运行，但没有及时回应。
    .help = 请稍后让 { -cortexkit } 再次自行检查。
daemon_connection_lost = 检查期间，与 { -cortexkit } 服务的连接中断了。
    .help = 请让 { -cortexkit } 再次自行检查。
daemon_cpu_high = { -cortexkit } 服务让处理器比平时更忙。你什么都不用做。
daemon_not_answering = { -cortexkit } 服务没有回应。
    .help = 请再次启动这项服务。如果一直这样，请到 cortexkit.io/support 寻求帮助。
daemon_override_not_answering = 为这次检查选择的 { -cortexkit } 服务没有回应。
    .help = 请检查选择的服务是否正确。
declined = 你的电脑没有加入同一组，因为没有确认是你本人。
    .help = 请重试并回答问题。
devices_unavailable = 还无法显示你已配对的电脑，因为“{ -connected-devices }”没有回应。
    .help = 请稍后重试。
disk_low_space = { $free ->
        [missing] { -cortexkit } 使用的磁盘快满了。
       *[other] { -cortexkit } 使用的磁盘快满了，只剩 { $free } 可用。
    }
    .help = 请腾出一些空间。
disk_too_full = { $needed ->
        [missing] 磁盘上没有足够的可用空间。
       *[other] 磁盘上没有足够的可用空间，需要 { $needed }。
    }
    .help = 请腾出一些空间，然后重试。
doctor_context_refused = 检查未能使用提供给它的附加信息。
    .help = 请让 { -cortexkit } 不带这些信息自行检查。
doctor_nested_fix_refused = 诊断助手不能自己开始这项修复。
    .help = 请让 { -cortexkit } 再次自行检查，并在那里选择这项修复。
doctor_usage = 启动检查时缺少选项，或选项之间不匹配。
    .help = 请查看有哪些选项。
download_damaged = 下载的文件已损坏，或不是正确的文件。
    .help = 请重新下载。
download_failed = 下载没有完成。
    .help = 请检查互联网连接，然后重试。
download_missing = 下载的文件已经不在了，因此初始设置无法检查应用。
    .help = 请自己打开应用。
drain_press_r = 按 R 键可立即重新启动这个部分。
drain_restarting_now = “{ $module }”正在重新启动。只有正在写的部分会重新写。
drain_time = { $unit ->
        [second] { $count } 秒
       *[other] { $count } 分钟
    }
drain_wait_general = “{ $module }”会先完成手头的工作，再重新启动。最多还需要 { $left }。
drain_wait_legacy = “{ $module }”会先完成手头的工作，再重新启动。这最多需要 { $limit }。
drain_wait_named = { $phase ->
        [answer] “{ $module }”只等以下各项工作完成各自的当前步骤，再重新启动：{ $work }。最早开始的那条回复已写了 { $age }。最多还要等 { $left }。
        [tool] “{ $module }”只等以下各项工作完成各自的当前步骤，再重新启动：{ $work }。最早的一次工具调用已运行 { $age }。最多还要等 { $left }。
       *[other] “{ $module }”只等以下各项工作完成各自的当前步骤，再重新启动：{ $work }。手头的工作已持续 { $age }，最多还要等 { $left }。
    }
drain_work_count = { $kind ->
        [chat] { $count ->
                [0] 一些回复
               *[other] { $count } 条回复
            }
        [worker] { $count ->
                [0] 一些辅助智能体的任务
               *[other] { $count } 项辅助智能体的任务
            }
        [consultation] { $count ->
                [0] 一些咨询
               *[other] { $count } 次咨询
            }
        [side_question] { $count ->
                [0] 一些附带问题
               *[other] { $count } 个附带问题
            }
        [automation] { $count ->
                [0] 一些自动化
               *[other] { $count } 项自动化
            }
        [summary] { $count ->
                [0] 一些摘要
               *[other] { $count } 份摘要
            }
       *[other] { $count ->
                [0] 一些其他工作
               *[other] { $count } 项其他工作
            }
    }
drain_work_more = { $count ->
        [0] 另外还有一些工作
       *[other] 另外 { $count } 项工作
    }
files_not_saved = 初始设置未能保存它需要的一个文件。
    .help = 请检查磁盘是否已满，以及你的账户是否有权在那里保存文件。然后重试。
fix_applied = 这个部分报告说修复已完成。
fix_failed = 这个部分未能进行修复。
    .help = 请让 { -cortexkit } 再次自行检查。
fix_finding_gone = 这项修复所针对的问题已经不存在了。
fix_no_result = 无法确定修复是否成功，因为这个部分没有报告结果。
    .help = 再次尝试修复之前，请让 { -cortexkit } 再次自行检查。
fix_not_available = 这个问题没有可以选择的修复。
    .help = 请阅读检查给出的建议。
fix_not_safe_to_run = 没有进行修复，因为当时这样做并不安全。
    .help = 再次尝试修复之前，请让 { -cortexkit } 再次自行检查。
fix_not_verified = 修复前未能停止这个部分，因为没有确认是你本人。
    .help = 请重试并回答问题。
fix_plan_changed = 这项修复现在要做的，与你查看过的不同。
    .help = 请让 { -cortexkit } 再次自行检查，并查看新的修复。
fix_program_changed = 这个部分的程序在此期间有了变化，因此没有开始修复。
    .help = 再次尝试修复之前，请让 { -cortexkit } 再次自行检查。
fix_refused = 这个部分拒绝进行修复。
    .help = 再次尝试修复之前，请让 { -cortexkit } 再次自行检查。
fix_restart_failed = 修复之后，未能让这个部分回到之前运行或停止的状态。
    .help = 请查看它是否正在运行，如果需要，请启动它。
fix_risky_not_allowed = 这项修复有风险，因此只有你允许时才会进行。
    .help = 允许之前，请先阅读它会做什么。
fix_stop_failed = 修复前未能停止这个部分。
    .help = 再次尝试修复之前，请让 { -cortexkit } 再次自行检查。
folder_has_unknown_files = { $folder ->
        [missing] 用于 { -cortexkit } 的文件夹不是空的，而初始设置不认识里面的内容。
       *[other] 用于 { -cortexkit } 的文件夹 { $folder } 不是空的，而初始设置不认识里面的内容。
    }
folder_permissions = { $computer ->
        [here] 这台电脑上的其他账户可能可以访问 { -cortexkit } 的文件。
        [unnamed] 那台电脑上的其他账户可能可以访问 { -cortexkit } 的文件。
       *[other] { $computer } 上的其他账户可能可以访问 { -cortexkit } 的文件。
    }
    .help = 请确保只有你自己的用户账户可以打开 { -cortexkit } 的文件和文件夹。
fonso_stays_behind = { $fonso ->
        [missing] { $name ->
                [missing] 有一个 Fonso 不会一起过来，而是留在原处。
               *[other] { $name } 不会一起过来，而是留在原处。
            }
        [unnamed] 有一个 Fonso 不会一起过来，而是留在原处。
       *[other] { $fonso } 不会一起过来，而是留在原处。
    }
    .help = { $computer ->
        [missing] { $computer_name ->
                [missing] 它在另一台电脑上运行。
               *[other] 它在 { $computer_name } 上运行。
            }
        [unnamed] 它在另一台电脑上运行。
       *[other] 它在 { $computer } 上运行。
    }
hub_change_refused = “{ -connected-devices }”拒绝切换到另一台主电脑。
    .help = 请检查你的所有电脑是否有更新，然后重试。
hub_change_unconfirmed = 无法确定你现在使用的是哪台主电脑。
    .help = 重试之前，请先查看一下。
hub_changed = { $computer ->
        [missing] 在你把两台电脑加入同一组时，另一台电脑换了主电脑。
        [unnamed] 在你把两台电脑加入同一组时，另一台电脑换了主电脑。
       *[other] 在你把两台电脑加入同一组时，{ $computer } 换了主电脑。
    }
    .help = 请重试，并再看一下会一起过来的内容。
hub_not_named = { $computer ->
        [missing] 另一台电脑还没有说明它使用哪台主电脑。
        [unnamed] 另一台电脑还没有说明它使用哪台主电脑。
       *[other] { $computer } 还没有说明它使用哪台主电脑。
    }
    .help = 请检查它是否已开机并连接，然后重试。
hub_peer_away = { $computer ->
        [here] { $main_computer ->
                [missing] 这台电脑连接不上你的主电脑。在恢复连接之前，这台电脑上的共享项目不会有任何变化。
                [unnamed] 这台电脑连接不上你的主电脑。在恢复连接之前，这台电脑上的共享项目不会有任何变化。
               *[other] 这台电脑连接不上你的主电脑 { $main_computer }。在恢复连接之前，这台电脑上的共享项目不会有任何变化。
            }
        [unnamed] { $main_computer ->
                [missing] 那台电脑连接不上你的主电脑。在恢复连接之前，那台电脑上的共享项目不会有任何变化。
                [unnamed] 那台电脑连接不上你的主电脑。在恢复连接之前，那台电脑上的共享项目不会有任何变化。
               *[other] 那台电脑连接不上你的主电脑 { $main_computer }。在恢复连接之前，那台电脑上的共享项目不会有任何变化。
            }
       *[other] { $main_computer ->
                [missing] { $computer } 连接不上你的主电脑。在恢复连接之前，{ $computer } 上的共享项目不会有任何变化。
                [unnamed] { $computer } 连接不上你的主电脑。在恢复连接之前，{ $computer } 上的共享项目不会有任何变化。
               *[other] { $computer } 连接不上你的主电脑 { $main_computer }。在恢复连接之前，{ $computer } 上的共享项目不会有任何变化。
            }
    }
    .help = 请检查你的主电脑是否已开机并连接。
hub_signed_out = { $computer ->
        [here] { $main_computer ->
                [missing] 这台电脑上的 { -cortexkit } 账户登录已失效，因此它连接不上你的主电脑。
                [unnamed] 这台电脑上的 { -cortexkit } 账户登录已失效，因此它连接不上你的主电脑。
               *[other] 这台电脑上的 { -cortexkit } 账户登录已失效，因此它连接不上你的主电脑 { $main_computer }。
            }
        [unnamed] { $main_computer ->
                [missing] 那台电脑上的 { -cortexkit } 账户登录已失效，因此它连接不上你的主电脑。
                [unnamed] 那台电脑上的 { -cortexkit } 账户登录已失效，因此它连接不上你的主电脑。
               *[other] 那台电脑上的 { -cortexkit } 账户登录已失效，因此它连接不上你的主电脑 { $main_computer }。
            }
       *[other] { $main_computer ->
                [missing] { $computer } 上的 { -cortexkit } 账户登录已失效，因此它连接不上你的主电脑。
                [unnamed] { $computer } 上的 { -cortexkit } 账户登录已失效，因此它连接不上你的主电脑。
               *[other] { $computer } 上的 { -cortexkit } 账户登录已失效，因此它连接不上你的主电脑 { $main_computer }。
            }
    }
    .help = { $computer ->
        [here] 请在这台电脑上重新登录。
        [unnamed] 请在那台电脑上重新登录。
       *[other] 请在 { $computer } 上重新登录。
    }
guards_pending = 你的电脑暂时还不能同步，因为这台电脑上有一个 { -cortexkit } 组件尚未暂停适用于你所有电脑的权限。
    .help = 请更新这台电脑上的 { -cortexkit }，然后重试。
hub_unavailable = { $computer ->
        [missing] 你的主电脑没有回应。
        [unnamed] 你的主电脑没有回应。
       *[other] 你的主电脑 { $computer } 没有回应。
    }
    .help = 请检查它是否已开机并连接，然后重试。
hub_unknown = { $computer ->
        [missing] 无法确定另一台电脑使用哪台主电脑。
        [unnamed] 无法确定另一台电脑使用哪台主电脑。
       *[other] 无法确定 { $computer } 使用哪台主电脑。
    }
    .help = 请检查你的所有电脑是否有更新，然后重试。
hub_verify_busy = { -cortexkit } 还在等待之前一次“请验证身份”的回答。
    .help = 请先回答或关闭那个问题，然后重试。
hub_verify_needs_password = { $computer ->
        [here] 你在这台电脑上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
        [unnamed] 你在那台电脑上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
       *[other] 你在 { $computer } 上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
    }
    .help = 请为这个用户账户设置密码，然后重试。
hub_verify_needs_service = { $computer ->
        [here] “请验证身份”无法在这台电脑上使用，因为缺少 Linux 中负责询问密码的组件。
        [unnamed] “请验证身份”无法在那台电脑上使用，因为缺少 Linux 中负责询问密码的组件。
       *[other] “请验证身份”无法在 { $computer } 上使用，因为缺少 Linux 中负责询问密码的组件。
    }
    .help = 在电脑上有管理员账户的人可以安装它。软件包在 Ubuntu 和 Debian 上叫“polkitd”，在 Fedora 和 Red Hat 上叫“polkit”。桌面环境还需要自己的密码窗口，例如“polkit-kde-agent-1”。然后请重试。
hub_verify_needs_setup = { $computer ->
        [here] 这台电脑还没有为“请验证身份”做好设置。
        [unnamed] 那台电脑还没有为“请验证身份”做好设置。
       *[other] { $computer } 还没有为“请验证身份”做好设置。
    }
    .help = 请再次运行初始设置，它会补上缺少的部分。
hub_verify_no_presence = { $computer ->
        [here] 未能在这台电脑上显示“请验证身份”。
        [unnamed] 未能在那台电脑上显示“请验证身份”。
       *[other] 未能在 { $computer } 上显示“请验证身份”。
    }
    .help = 请解锁它的屏幕，然后直接在电脑上重试。
hub_verify_root_user = { $computer ->
        [here] { -cortexkit } 在这台电脑上以“root”账户运行，而“请验证身份”不适用于这个账户。
        [unnamed] { -cortexkit } 在那台电脑上以“root”账户运行，而“请验证身份”不适用于这个账户。
       *[other] { -cortexkit } 在 { $computer } 上以“root”账户运行，而“请验证身份”不适用于这个账户。
    }
    .help = 请用你自己的用户账户安装并使用 { -cortexkit }。
hub_verify_timed_out = 没有人及时回答“请验证身份”。
    .help = 请重试并回答问题。
install_layout_old = 程序“ck”仍在磁盘上原来的位置。
    .help = 请再次运行初始设置，它会把程序移到新的位置。
install_records_unreadable = 无法读取已安装内容的记录，因此 { -cortexkit } 无法更新。
    .help = 请让 { -cortexkit } 自行检查，然后重试。
installation_needs_repair = { $computer ->
        [here] 这台电脑上的 { -cortexkit } 有问题，因此初始设置暂时无法更改它。
        [unnamed] 那台电脑上的 { -cortexkit } 有问题，因此初始设置暂时无法更改它。
       *[other] { $computer } 上的 { -cortexkit } 有问题，因此初始设置暂时无法更改它。
    }
    .help = 请让 { -cortexkit } 自行检查，并使用它提供的修复。然后重试。
installer_too_new = 目前可下载的版本对这个安装程序来说太旧。
    .help = 请稍后重试。
intel_local_ai_unavailable = { $computer ->
        [here] “{ -local-ai-engine }”需要配备 Apple 芯片的 Mac。在这台电脑上，搜索会查找完全相同的词，语音则交给提供商处理。
        [unnamed] “{ -local-ai-engine }”需要配备 Apple 芯片的 Mac。在那台电脑上，搜索会查找完全相同的词，语音则交给提供商处理。
       *[other] “{ -local-ai-engine }”需要配备 Apple 芯片的 Mac。在 { $computer } 上，搜索会查找完全相同的词，语音则交给提供商处理。
    }
intel_packages_pending = { -cortexkit } 将推出适用于 Intel 芯片 Mac 的版本。尚不能下载：{ $parts }。
issue_no_targets = 没有可以在 GitHub 上发布的报告。
issue_not_confirmed = 无法确定报告是否已在 GitHub 上发布。
    .help = 重试之前，请先在 GitHub 上查看它是否在那里。
issue_preview_changed = 预览之后，报告有了变化，或它现在会发送到别处。
    .help = 请查看新的预览。
issue_sign_in_unavailable = 未能发布报告，因为 GitHub CLI 没有登录。
    .help = 请在 GitHub CLI 中登录，然后重试。
join_agent_archived_in_fleet = 一个本应一起过来的 Fonso 在你的另一台电脑上已归档。
    .help = 请先在那里恢复这个 Fonso，然后重试。
join_agent_conflict = 一个本应一起过来的 Fonso 在你的其他电脑上职责不同，或向另一个 Fonso 汇报。
    .help = 请发送一份诊断报告，以便找出原因。
join_agent_held_in_fleet = 一个本应一起过来的 Fonso 已经在你的另一台电脑上运行。
    .help = 请发送一份诊断报告，以便找出原因。
join_agent_name_unavailable = { $computer ->
        [here] 没有为这台电脑上的一个 Fonso 找到可用的名称。
        [unnamed] 没有为那台电脑上的一个 Fonso 找到可用的名称。
       *[other] 没有为 { $computer } 上的一个 Fonso 找到可用的名称。
    }
    .help = 请给它换一个名称，然后重试。
join_agent_retired_in_fleet = { $computer ->
        [here] 一个在这台电脑上工作的 Fonso 在你的其他电脑上已退休。
        [unnamed] 一个在那台电脑上工作的 Fonso 在你的其他电脑上已退休。
       *[other] 一个在 { $computer } 上工作的 Fonso 在你的其他电脑上已退休。
    }
    .help = { $computer ->
        [here] 请让它在这台电脑上也退休，然后重试。
        [unnamed] 请让它在那台电脑上也退休，然后重试。
       *[other] 请让它在 { $computer } 上也退休，然后重试。
    }
join_archived_agents_present = { $computer ->
        [here] 这台电脑上的一个 Fonso 已归档，因此不能一起过来。
        [unnamed] 那台电脑上的一个 Fonso 已归档，因此不能一起过来。
       *[other] { $computer } 上的一个 Fonso 已归档，因此不能一起过来。
    }
    .help = 请先恢复这个 Fonso，然后重试。
join_hub_replaced = 你现在使用的主电脑与开始加入时不同。
    .help = 请重新选择之前的主电脑，然后再试一次。
join_member_removed = { $computer ->
        [here] 这台电脑早些时候已从你的电脑组中移除。
        [unnamed] 那台电脑早些时候已从你的电脑组中移除。
       *[other] { $computer } 早些时候已从你的电脑组中移除。
    }
    .help = 请在其中一台上再次允许它，然后重试。
join_not_cancellable = 让你的电脑加入同一组的流程已经开始，不能再取消。
join_record_refused = 你的其他电脑没有接受某项本应一起过来的内容。
    .help = 请发送一份诊断报告，以便找出原因。
join_residence_unknown = { $computer ->
        [here] { -cortexkit } 还不能确定有哪些 Fonso 在这台电脑上运行。
        [unnamed] { -cortexkit } 还不能确定有哪些 Fonso 在那台电脑上运行。
       *[other] { -cortexkit } 还不能确定有哪些 Fonso 在 { $computer } 上运行。
    }
    .help = 请稍后重试。
join_unconfirmed = 无法确定是否已开始让你的电脑加入同一组。
    .help = 重试之前，请先查看你正在使用哪台主电脑。
list_not_usable = 未能使用新版本的列表。
    .help = 请稍后重试。
lists_parted = { $computer ->
        [missing] 你的电脑之间已不同步：每台电脑都各自更改了你的 Fonso 和项目。没有丢失任何内容。
        [unnamed] 你的电脑之间已不同步：每台电脑都各自更改了你的 Fonso 和项目。没有丢失任何内容。
       *[other] { $computer } 与你的其他电脑已不同步：每台电脑都各自更改了你的 Fonso 和项目。没有丢失任何内容。
    }
    .help = 请更新“{ -fonsos-and-projects }”，然后重试。
permission_recovery_unavailable = 需要更高版本的“{ -connected-devices }”才能恢复权限。
    .help = 请更新“{ -connected-devices }”，然后重试。
split_blocked = 你的电脑没有重新同步。
    .help = 请重试。如果仍然不行，请发送诊断报告。
split_report_changed = 你查看差异期间，你的 Fonso 或项目又发生了变化。
    .help = 请先查看新的差异，再重新同步。
message_hub_missing = 还不能共享聊天室、文件夹和记忆，因为你的电脑中还没有主电脑。
    .help = 请选择你的主电脑。
message_hub_not_chosen = 你已配对的电脑中还没有主电脑。
    .help = 请选择其中一台。
module_admission_refused = { $module ->
        [missing] { -cortexkit } 服务拒绝启动一个部分。
       *[other] { -cortexkit } 服务拒绝启动“{ $module }”。
    }
    .help = 请检查是否有更新。如果不起作用，请到 cortexkit.io/support 寻求帮助。
module_checks_local_only = 没有检查 { -cortexkit } 的各个部分，因为只能在它们自己的电脑上检查。
    .help = 请让 { -cortexkit } 在那里自行检查。
module_crash_loop = { $module ->
        [missing] { -cortexkit } 的一个部分在十分钟内至少崩溃了三次。
       *[other] “{ $module }”在十分钟内至少崩溃了三次。
    }
    .help = 请检查是否有更新。如果不起作用，请到 cortexkit.io/support 寻求帮助。
module_degraded = { $module ->
        [missing] { -cortexkit } 的一个部分目前并非所有功能都正常。
       *[other] “{ $module }”目前并非所有功能都正常。
    }
    .help = 如果一直这样，请到 cortexkit.io/support 寻求帮助。
module_draining = { $module ->
        [missing] { -cortexkit } 的一个部分正在完成手头的工作，然后就会停止。
       *[other] “{ $module }”正在完成手头的工作，然后就会停止。
    }
module_failed = { $module ->
        [missing] { -cortexkit } 的一个部分未能启动，或者又停止了。
       *[other] “{ $module }”未能启动，或者又停止了。
    }
    .help = 请再次启动它。如果一直这样，请到 cortexkit.io/support 寻求帮助。
module_needs_approval = { $module ->
        [missing] { -cortexkit } 的一个部分的设置或程序有一项更改需要批准，批准后它才能启动。
       *[other] “{ $module }”的设置或程序有一项更改需要批准，批准后它才能启动。
    }
    .help = 请查看正在等待你批准的更改。
module_needs_service_update = “{ $module }”需要更新版本的 { -cortexkit } 服务。
    .help = 请先更新 { -cortexkit }。
module_not_serving = { $module ->
        [missing] { -cortexkit } 的一个部分还没有准备好工作。
       *[other] “{ $module }”还没有准备好工作。
    }
    .help = 请再次启动它。如果一直这样，请到 cortexkit.io/support 寻求帮助。
module_observed_unhealthy = { $module ->
        [missing] { -cortexkit } 服务发现有一个部分没有完成对它的请求。
       *[other] { -cortexkit } 服务发现“{ $module }”没有完成对它的请求。
    }
    .help = 请重新启动它。如果一直这样，请到 cortexkit.io/support 寻求帮助。
module_refused = { $module ->
        [missing] { -cortexkit } 的一个部分无法以目前的设置或目前的版本启动。
       *[other] “{ $module }”无法以目前的设置或目前的版本启动。
    }
    .help = 请检查它的设置，并查看是否有更新。
module_registration_unsupported = { $module ->
        [missing] 一个部分的这个版本不支持设置保护，因此无法启动。
       *[other] 这个版本的“{ $module }”不支持设置保护，因此无法启动。
    }
    .help = 请更新它。
module_release_list_missing = { $module ->
        [missing] { -cortexkit } 服务的版本列表不是最新的，因此无法检查一个部分。
       *[other] { -cortexkit } 服务的版本列表不是最新的，因此无法检查“{ $module }”。
    }
    .help = 请检查是否有更新。
module_release_refused = { $module ->
        [missing] { -cortexkit } 服务不启动一个部分的这个版本，因为它太旧或已被撤回。
       *[other] { -cortexkit } 服务不启动这个版本的“{ $module }”，因为它太旧或已被撤回。
    }
    .help = 请安装更新。
module_release_withdrawn = { -cortexkit } 服务不启动“{ $module }”的新版本，因为这个版本已被撤回。
    .help = 有更新的版本时，请进行更新。
module_restarting = { $module ->
        [missing] { -cortexkit } 的一个部分正在重新启动。
       *[other] “{ $module }”正在重新启动。
    }
module_setting_invalid = { $setting ->
        [missing] { $module ->
                [missing] 已保存的设置中有一项的值，当前运行的版本不接受。
               *[other] “{ $module }”已保存的设置中有一项的值，当前运行的版本不接受。
            }
       *[other] { $module ->
                [missing] 当前运行的版本不接受已保存设置“{ $setting }”的值。
               *[other] 当前运行的“{ $module }”版本不接受已保存设置“{ $setting }”的值。
            }
    }
    .help = 请更正这个值，或移除这项设置。
module_setting_unknown = { $setting ->
        [missing] { $module ->
                [missing] 当前运行的版本无法识别一项已保存的设置。
               *[other] 当前运行的“{ $module }”版本无法识别一项已保存的设置。
            }
       *[other] { $module ->
                [missing] 当前运行的版本无法识别已保存的设置“{ $setting }”。
               *[other] 当前运行的“{ $module }”版本无法识别已保存的设置“{ $setting }”。
            }
    }
    .help = 请更正它的名称，或移除这项设置。
module_settings_problems_partial = 设置中的问题太多，无法一次全部显示。
    .help = 请先解决已显示的问题，然后让 { -cortexkit } 再次自行检查。
module_settings_refused = { $module ->
        [missing] 一个部分已保存的设置与它的版本不匹配。
       *[other] 已保存的设置与这个版本的“{ $module }”不匹配。
    }
    .help = 请检查这些设置。
module_starting = { $module ->
        [missing] { -cortexkit } 的一个部分还在启动。
       *[other] “{ $module }”还在启动。
    }
module_stopped_by_operator = { $module ->
        [missing] { -cortexkit } 的一个部分被有意停止了。
       *[other] “{ $module }”被有意停止了。
    }
    .help = 需要时，请再次启动它。
module_unhealthy = { $module ->
        [missing] { -cortexkit } 的一个部分报告说自己无法工作。
       *[other] “{ $module }”报告说自己无法工作。
    }
    .help = 请重新启动它。如果一直这样，请到 cortexkit.io/support 寻求帮助。
module_unknown_state = { $module ->
        [missing] 检查未能查明 { -cortexkit } 的一个部分处于什么状态。
       *[other] 检查未能查明“{ $module }”处于什么状态。
    }
    .help = 请检查是否有更新。
module_unrecognized = { $module ->
        [missing] 有一个已安装的部分，但此处运行的 { -cortexkit } 无法识别它。
       *[other] { -cortexkit } 无法识别已安装的“{ $module }”。
    }
    .help = 请再次运行初始设置，它会装回正确的部分。
module_unresponsive = { $module ->
        [missing] { -cortexkit } 的一个部分没有回应。
       *[other] “{ $module }”没有回应。
    }
    .help = 如果一直这样，请重新启动它。
module_waits_for_approval = 你批准之后，“{ $module }”的新版本才能启动。
    .help = 请查看正在等待你批准的更改。
modules_unavailable = 未能检查 { -cortexkit } 的各个部分，因为它的服务没有回应。
    .help = 请重新启动这项服务，其间你的 Fonso 会暂停一分钟。然后让 { -cortexkit } 再次自行检查。
move_wait_expired = 更换主电脑花的时间比预期长。更换仍在进行。
    .help = 请稍后查看你正在使用哪台主电脑。
move_waits_for_join = 主电脑的更换无法完成，因为新的主电脑还没有识别出这些电脑属于同一组。
    .help = { $computer ->
        [missing] 你可以把之前那台重新设为主电脑。
        [unnamed] 你可以把之前那台重新设为主电脑。
       *[other] 你可以把 { $computer } 重新设为主电脑。
    }
needs_pairing_again = { $computer ->
        [missing] 那台电脑有一段时间不在你的账户中，因此需要重新配对。
        [unnamed] 那台电脑有一段时间不在你的账户中，因此需要重新配对。
       *[other] { $computer } 有一段时间不在你的账户中，因此需要重新配对。
    }
    .help = 请将这两台电脑配对。
network_inspected = 你的网络中有程序或设备会查看加密连接的内容。{ -cortexkit } 仍然可以连接。
network_inspection_blocks = { -cortexkit } 无法连接，因为你的网络中有程序或设备会查看加密连接的内容，而发起连接的电脑不信任它的证书。
    .help = { $computer ->
        [here] 这台电脑必须信任这个证书。请询问管理你网络的人。
        [unnamed] 那台电脑必须信任这个证书。请询问管理你网络的人。
       *[other] { $computer } 必须信任这个证书。请询问管理你网络的人。
    }
new_version_not_proved = 无法确定“{ $module }”的新版本能否正常工作。
    .help = 请重新开始更新，这样会再检查一次。
new_version_not_running = { $data_updated ->
        [yes] “{ $module }”的新版本还没有运行，而旧版本读不了更新后的数据。
       *[other] “{ $module }”的新版本已安装，但还不能正常工作。
    }
    .help = 请让 { -cortexkit } 自行检查，找出问题所在。
new_version_put_back = “{ $module }”的新版本无法工作，因此已换回旧版本。
    .help = 有更新的版本时，请再次更新。
no_join_pending = 已经没有等待你回答的加入请求。
    .help = 如果你仍想让这些电脑加入同一组，请从头开始。
no_module_checks = { $module ->
        [missing] 目前还没有针对这个部分的检查。
       *[other] 目前还没有针对“{ $module }”的检查。
    }
not_approved = 这项更改还没有得到批准。
    .help = 请查看它，如果你想要，就批准它。
not_installed = { $computer ->
        [here] 这台电脑上还没有设置 { -cortexkit }。
        [unnamed] 那台电脑上还没有设置 { -cortexkit }。
       *[other] { $computer } 上还没有设置 { -cortexkit }。
    }
    .help = 请先进行设置，然后重试。
not_paired = { $computer ->
        [here] 你选择的电脑没有与这台电脑配对。
        [unnamed] 你选择的电脑没有与那台电脑配对。
       *[other] 你选择的电脑没有与 { $computer } 配对。
    }
    .help = 请先将这两台电脑配对，然后重试。
nothing_to_cancel = 没有电脑在等待加入，因此没有什么可取消的。
old_hub_unknown = { -cortexkit } 未能查明你现在使用的是哪台主电脑。
    .help = 请稍后重试。
old_version_kept = 更新停止了，因此这个部分仍是旧版本。
operator_install_timed_out = 安装 { -cortexkit } 需要的一个程序花了太长时间，因此初始设置停止了。
    .help = 请稍等一会儿，然后再次运行初始设置。它会从停止的地方接着进行。
operator_setup_left_for_later = 你把初始设置的最后一步留到了以后。
    .help = 想完成时，请再次运行初始设置。它会从停止的地方接着进行。
operator_setup_not_finished = 初始设置的最后一步未能完成。
    .help = 请再次运行初始设置，它会补上缺少的部分。
other_app_in_the_way = 在初始设置要安装应用的位置，已经有另一个应用。
    .help = 请把那个应用移到别处，然后重试。
other_ck_in_the_way = 已经有一个名为“ck”的程序，但它不是由初始设置安装的。
    .help = 请把它移到别处，然后重试。
other_copy_is_open = 应用的另一个副本正从别的文件夹中运行。
    .help = 请退出那个副本，然后重试。
other_installation = 初始设置找到的 { -cortexkit } 不是它刚刚安装的那个，因此没有打开应用。
    .help = 请自己打开应用。
other_installer_running = { $computer ->
        [here] 另一个初始设置正在更改这台电脑上的 { -cortexkit }。
        [unnamed] 另一个初始设置正在更改那台电脑上的 { -cortexkit }。
       *[other] 另一个初始设置正在更改 { $computer } 上的 { -cortexkit }。
    }
    .help = 请等它完成，然后重试。
pair_with_hub = { $computer ->
        [here] { $main_computer ->
                [missing] 这台电脑没有与你的主电脑配对。
                [unnamed] 这台电脑没有与你的主电脑配对。
               *[other] 这台电脑没有与你其他电脑的主电脑 { $main_computer } 配对。
            }
        [unnamed] { $main_computer ->
                [missing] 那台电脑没有与你的主电脑配对。
                [unnamed] 那台电脑没有与你的主电脑配对。
               *[other] 那台电脑没有与你其他电脑的主电脑 { $main_computer } 配对。
            }
       *[other] { $main_computer ->
                [missing] { $computer } 没有与你的主电脑配对。
                [unnamed] { $computer } 没有与你的主电脑配对。
               *[other] { $computer } 没有与你其他电脑的主电脑 { $main_computer } 配对。
            }
    }
    .help = 请先将这两台电脑配对，然后重试。
part_cannot_be_used = 一个已更新的部分还不能使用，因为它需要的另一个部分不可用。
    .help = 请让 { -cortexkit } 自行检查，找出是哪一个。
part_not_running = 更新之后，“{ $module }”仍然无法工作。
    .help = 请让 { -cortexkit } 自行检查，找出问题所在。
parts_are_needed = { -cortexkit } 还需要：{ $parts }。
    .help = 请选中缺少的部分。
parts_cannot_be_chosen = 这个初始设置不提供：{ $parts }。
    .help = 请取消选择。
pending_writes = { $count ->
        [missing] 有一些更改还没有送达你之前的主电脑。
       *[other] 有 { $count } 项更改还没有送达你之前的主电脑。
    }
    .help = { $computer ->
        [missing] 请重新选择之前的主电脑，并稍等片刻。然后再次尝试让你的电脑加入同一组。
        [unnamed] 请重新选择之前的主电脑，并稍等片刻。然后再次尝试让你的电脑加入同一组。
       *[other] 请重新选择 { $computer } 作为主电脑，并稍等片刻。然后再次尝试让你的电脑加入同一组。
    }
permissions_not_checked = 在 Windows 上，{ -cortexkit } 还不检查谁可以访问它的文件夹。
permissions_went_back = 更新恢复了较早保存的一份权限副本。你撤销过的一些权限可能又生效了。
    .help = 请仔细查看你的权限，并撤销你不想要的权限。
plan_changed = { $earlier_update ->
        [missing] 在你查看之后，更新计划有了变化。
        [finished] 之前的更新现已完成，因此更新计划有了变化。
        [put_back] 之前更新停下的那个部分已恢复为旧版本，因此更新计划有了变化。
       *[other] 在你查看之后，更新计划有了变化。
    }
    .help = 重试之前，请先查看新的计划。
program_changed = { $program ->
        [missing] { -cortexkit } 的一个程序在安装后被更改了。
       *[other] { $program } 在安装后被更改了。
    }
    .help = 请再次运行初始设置，它会装回正确的程序。
program_missing = { $program ->
        [missing] { -cortexkit } 的一个程序安装过，但现在找不到了。
       *[other] { $program } 安装过，但现在找不到了。
    }
    .help = 请再次运行初始设置，它会装回正确的程序。
program_signature_invalid = { $program ->
        [missing] 无法确认 { -cortexkit } 的一个程序确实来自它的发布者。
       *[other] 无法确认 { $program } 确实来自它的发布者。
    }
    .help = 请再次运行初始设置，它会装回正确的程序。
programs_emulated = { $computer ->
        [here] 这台电脑上的 { -cortexkit } 是为另一种处理器制作的，因此有些部分无法工作。
        [unnamed] 那台电脑上的 { -cortexkit } 是为另一种处理器制作的，因此有些部分无法工作。
       *[other] { $computer } 上的 { -cortexkit } 是为另一种处理器制作的，因此有些部分无法工作。
    }
    .help = 请从电脑上移除 { -cortexkit }，然后重新安装。你的设置和数据会保留。
programs_unprotected = { $computer ->
        [here] 这台电脑上的其他程序可以查看正在运行的程序的内部，因此保险库不会交出任何已保存的密钥。
        [unnamed] 那台电脑上的其他程序可以查看正在运行的程序的内部，因此保险库不会交出任何已保存的密钥。
       *[other] { $computer } 上的其他程序可以查看正在运行的程序的内部，因此保险库不会交出任何已保存的密钥。
    }
    .help = 请再次运行初始设置，它会开启为此缺少的保护。
project_limit_unused = { $project ->
        [missing] { $computer ->
                [here] 某个项目设置中的一项限额在这台电脑上不起作用。
                [unnamed] 某个项目设置中的一项限额在那台电脑上不起作用。
               *[other] 某个项目设置中的一项限额在 { $computer } 上不起作用。
            }
        [unnamed] { $computer ->
                [here] 某个项目设置中的一项限额在这台电脑上不起作用。
                [unnamed] 某个项目设置中的一项限额在那台电脑上不起作用。
               *[other] 某个项目设置中的一项限额在 { $computer } 上不起作用。
            }
       *[other] { $computer ->
                [here] { $project } 的设置中有一项限额在这台电脑上不起作用。
                [unnamed] { $project } 的设置中有一项限额在那台电脑上不起作用。
               *[other] { $project } 的设置中有一项限额在 { $computer } 上不起作用。
            }
    }
    .help = 请不要依靠这项限额，并检查这个项目的设置。
project_setting_unused = { $project ->
        [missing] { $computer ->
                [here] 某个项目的设置中有内容在这台电脑上不起作用。
                [unnamed] 某个项目的设置中有内容在那台电脑上不起作用。
               *[other] 某个项目的设置中有内容在 { $computer } 上不起作用。
            }
        [unnamed] { $computer ->
                [here] 某个项目的设置中有内容在这台电脑上不起作用。
                [unnamed] 某个项目的设置中有内容在那台电脑上不起作用。
               *[other] 某个项目的设置中有内容在 { $computer } 上不起作用。
            }
       *[other] { $computer ->
                [here] { $project } 的设置中有内容在这台电脑上不起作用。
                [unnamed] { $project } 的设置中有内容在那台电脑上不起作用。
               *[other] { $project } 的设置中有内容在 { $computer } 上不起作用。
            }
    }
    .help = 请检查这个项目的设置。
project_settings_scan_incomplete = 未能检查某些项目的设置。
    .help = 等这些项目的文件夹可用时，请让 { -cortexkit } 再次自行检查。
project_settings_unused_partial = { $count ->
        [missing] { $computer ->
                [here] 还有更多项目设置在这台电脑上不起作用，无法一次全部显示。
                [unnamed] 还有更多项目设置在那台电脑上不起作用，无法一次全部显示。
               *[other] 还有更多项目设置在 { $computer } 上不起作用，无法一次全部显示。
            }
       *[other] { $computer ->
                [here] 还有 { $count } 项项目设置在这台电脑上不起作用。
                [unnamed] 还有 { $count } 项项目设置在那台电脑上不起作用。
               *[other] 还有 { $count } 项项目设置在 { $computer } 上不起作用。
            }
    }
    .help = 请检查你各个项目的设置。
protection_cannot_confirm = { $computer ->
        [here] 设置保护已关闭，因为这台电脑还没有为“请验证身份”做好设置。
        [unnamed] 设置保护已关闭，因为那台电脑还没有为“请验证身份”做好设置。
       *[other] 设置保护已关闭，因为 { $computer } 还没有为“请验证身份”做好设置。
    }
    .help = 请再次运行初始设置，它会补上缺少的部分。
protection_needs_review = { $computer ->
        [here] 设置保护已关闭，因为需要先检查这台电脑上的 { -cortexkit }。
        [unnamed] 设置保护已关闭，因为需要先检查那台电脑上的 { -cortexkit }。
       *[other] 设置保护已关闭，因为需要先检查 { $computer } 上的 { -cortexkit }。
    }
    .help = 请让 { -cortexkit } 自行检查。
protection_not_enabled = 未能开启设置保护。
    .help = 请重试。如果一直这样，请让 { -cortexkit } 自行检查。
protection_turned_off = { $computer ->
        [here] 这台电脑上的设置保护已被关闭。
        [unnamed] 那台电脑上的设置保护已被关闭。
       *[other] { $computer } 上的设置保护已被关闭。
    }
    .help = 如果你希望设置的更改先等你批准，请将它开启。
proxy_failed = { -cortexkit } 未能通过你网络的代理服务器连接。
    .help = { $setting ->
        [missing] 请检查代理设置，或询问管理你网络的人。
       *[other] 请检查设置 { $setting }，或询问管理你网络的人。
    }
proxy_not_answering = 你网络的代理服务器没有回应，因此无法连接。
    .help = { $setting ->
        [missing] 请检查代理设置中的地址，或询问管理你网络的人。
       *[other] 请检查设置 { $setting } 中的代理地址，或询问管理你网络的人。
    }
proxy_refused = 你网络的代理服务器不让这个连接通过。
    .help = { $setting ->
        [missing] 请让管理你网络的人允许它。
       *[other] 请让管理你网络的人允许它。代理服务器来自设置 { $setting }。
    }
proxy_script_unsupported = 你的网络用脚本来选择代理服务器。{ -cortexkit } 不支持这种方式，而且不用代理也未能连接。
    .help = 请自己输入代理服务器的地址。管理你网络的人知道这个地址。
proxy_setting_invalid = { $setting ->
        [missing] { -cortexkit } 无法使用已保存的代理设置。
       *[other] { -cortexkit } 无法使用已保存的代理设置“{ $setting }”。
    }
    .help = 请更正代理设置。
proxy_sign_in = 你网络的代理服务器要求登录，因此无法连接。
    .help = { $setting ->
        [missing] 请检查代理设置中的用户名和密码。
       *[other] 请检查设置 { $setting } 中的用户名和密码。
    }
proxy_sign_in_unsupported = 你网络的代理服务器要求的登录方式，{ -cortexkit } 不支持，因此无法连接。
    .help = { $setting ->
        [missing] 请让管理你网络的人允许 { -cortexkit } 不登录就通过。
       *[other] 请让管理你网络的人允许 { -cortexkit } 不登录就通过。代理服务器来自设置 { $setting }。
    }
proxy_terminal_only = { $setting ->
        [missing] 只有这个终端使用代理服务器。{ -cortexkit } 的各个部分不通过它连接。
       *[other] 只有这个终端使用设置 { $setting } 中的代理服务器。{ -cortexkit } 的各个部分不通过它连接。
    }
    .help = 如果它们也应该使用代理服务器，请再次运行初始设置。
release_list_too_old = 新版本的列表已过时，因此目前无法更新任何内容。
    .help = 请稍后重试。
release_not_published = 适用于这个系统的更新还有一部分尚未提供。
    .help = 请稍后重试。
release_withdrawn = 等待安装的新版本已不再提供。
    .help = 下一次更新会提供届时可用的版本。
chat_bots_detail = 让你的 Fonso 能在 Slack、Discord 和 Telegram 上回复消息。
remote_builds_detail = 在 { -cortexkit } 的构建服务器上构建程序并运行测试。你的账户需要有这些服务器的访问权限。
report_changed = 会一起过来的内容在此期间有了变化。
    .help = 请重试，并查看新的列表。
report_of_another_hub = 这份列表列出的是会一起过来的内容，但它对应的主电脑不是你正在使用的那台。
    .help = 重试之前，请先查看你正在使用哪台主电脑。
report_timeout = { $computer ->
        [here] { $main_computer ->
                [missing] 这台电脑现在使用你新的主电脑，但你的其他电脑都还没有接受这台电脑。
                [unnamed] 这台电脑现在使用你新的主电脑，但你的其他电脑都还没有接受这台电脑。
               *[other] 这台电脑现在使用 { $main_computer } 作为主电脑，但你的其他电脑都还没有接受这台电脑。
            }
        [unnamed] { $main_computer ->
                [missing] 那台电脑现在使用你新的主电脑，但你的其他电脑都还没有接受那台电脑。
                [unnamed] 那台电脑现在使用你新的主电脑，但你的其他电脑都还没有接受那台电脑。
               *[other] 那台电脑现在使用 { $main_computer } 作为主电脑，但你的其他电脑都还没有接受那台电脑。
            }
       *[other] { $main_computer ->
                [missing] { $computer } 现在使用你新的主电脑，但你的其他电脑都还没有接受 { $computer }。
                [unnamed] { $computer } 现在使用你新的主电脑，但你的其他电脑都还没有接受 { $computer }。
               *[other] { $computer } 现在使用 { $main_computer } 作为主电脑，但你的其他电脑都还没有接受 { $computer }。
            }
    }
    .help = 请检查你的主电脑是否已开机并连接，然后重试。
report_unreadable = 未能读取会一起过来的内容的列表。
    .help = 请稍后重试。
safety_level_failed = 未能保存你选择的安全级别。
    .help = 请重试。如果一直这样，请让 { -cortexkit } 自行检查。
safety_level_not_set = { $computer ->
        [here] 这台电脑上还没有选择安全级别。
        [unnamed] 那台电脑上还没有选择安全级别。
       *[other] { $computer } 上还没有选择安全级别。
    }
    .help = 请选择一个。
safety_level_refused = { -cortexkit } 无法判断你的用户账户是否有权更改设置，因此无法设定安全级别。
    .help = 请到 cortexkit.io/support 寻求帮助。
safety_level_unavailable = 无法用这种方式更改安全级别，因为你需要确认这项更改。
    .help = 请在 Alfonso 中更改。
service_not_installed_by_setup = { -cortexkit } 服务不是通过初始设置安装的，因此程序“ck”无法更新它。重新开始更新也没有用。
service_not_loaded = { $computer ->
        [here] { -cortexkit } 服务在这台电脑上没有正确设置，因此无法启动。
        [unnamed] { -cortexkit } 服务在那台电脑上没有正确设置，因此无法启动。
       *[other] { -cortexkit } 服务在 { $computer } 上没有正确设置，因此无法启动。
    }
    .help = 请再次运行初始设置，它会修正这个问题。
service_not_running = { $computer ->
        [here] { -cortexkit } 服务没有在这台电脑上运行。
        [unnamed] { -cortexkit } 服务没有在那台电脑上运行。
       *[other] { -cortexkit } 服务没有在 { $computer } 上运行。
    }
    .help = 请启动它，然后重试。
service_port_in_use = { $program ->
        [missing] 另一个程序正在使用 { -cortexkit } 服务需要的端口 { $port }。
       *[other] 程序 { $program } 正在使用 { -cortexkit } 服务需要的端口 { $port }。
    }
    .help = 请释放该端口，或在设置中选择另一个端口。
service_start_blocked = { -cortexkit } 服务无法启动，因为还没有完成对一次更新的撤销。
    .help = 请先完成这次撤销。
service_state_unknown = 检查未能查明 { -cortexkit } 服务是否正在运行。
service_stop_marker_stale = { -cortexkit } 服务正在运行，但在记录中仍标为已停止。你什么都不用做。
service_stopped = { -cortexkit } 服务被有意停止了。
    .help = 需要时，请再次启动它。
settings_change_refused = { -cortexkit } 不允许这个用户账户更改它的设置。
    .help = 请使用运行 { -cortexkit } 的那个账户。
settings_protection_off = 设置保护已关闭。
    .help = 如果你希望设置的更改先等你批准，请将它开启。
settings_waiting = { $count ->
        [missing] 有一些设置更改正在等待你批准。
       *[other] 有 { $count } 项设置更改正在等待你批准。
    }
    .help = 批准之前，请先查看更改的内容。
setup_did_not_start = { $computer ->
        [here] 初始设置未能在这台电脑上启动。
        [unnamed] 初始设置未能在那台电脑上启动。
       *[other] 初始设置未能在 { $computer } 上启动。
    }
    .help = 请重试。如果一直这样，请到 cortexkit.io/support 寻求帮助。
setup_part_failed = 初始设置未能完成这个部分。
    .help = 初始设置的日志中写有原因。
setup_part_limited = 这个部分已设置好，但其中还不是所有功能都能用。
setup_part_skipped = 初始设置没有改动这个部分。
    .help = 请让 { -cortexkit } 自行检查，然后重试。
several_computers = 你已配对的电脑中有几台叫这个名称。
    .help = 请给其中一台换一个名称，然后重试。
signature_not_accepted = 无法确认应用确实来自 { -cortexkit }，因此没有打开它。
    .help = 打开应用之前，请先再次运行初始设置，它会装回正确的应用。
stack_container_unproven = { $program ->
        [missing] 没有停止一个程序，因为无法确定它是否属于此次安装的 { -cortexkit }。
       *[other] 没有停止 { $program }，因为无法确定它是否属于此次安装的 { -cortexkit }。
    }
stack_executable_changed = { $program ->
        [missing] 没有停止一个程序，因为它已经不是 { -cortexkit } 启动的那个程序。
       *[other] 没有停止 { $program }，因为它已经不是 { -cortexkit } 启动的那个程序。
    }
stack_identity_unreadable = { $program ->
        [missing] 没有停止一个程序，因为 { -cortexkit } 未能识别它是哪个程序。
       *[other] 没有停止 { $program }，因为 { -cortexkit } 未能识别它是哪个程序。
    }
stack_manager_error = 无法确定系统是否完成了 { -cortexkit } 的请求。
    .help = 重试之前，请先让 { -cortexkit } 自行检查。
stack_presence_declined = 没有启动或停止 { -cortexkit }，因为没有确认是你本人。
    .help = 请重试并回答问题。
stack_presence_unavailable = 没有启动或停止 { -cortexkit }，因为“请验证身份”无法使用。
    .help = 请到那台电脑前重试。
stack_roster_malformed = { -cortexkit } 所启动程序的记录已损坏。
    .help = 请让 { -cortexkit } 自行检查。
stack_roster_unknown_version = 当前运行的 { -cortexkit } 版本读不了它所启动程序的记录。
    .help = 请检查是否有更新。
stack_roster_unreadable = 无法读取 { -cortexkit } 所启动程序的记录。
    .help = 请让 { -cortexkit } 自行检查。
status_unread = { -cortexkit } 未能查明是否有电脑在等待加入。
    .help = 请稍后重试。
still_connecting = { $computer ->
        [here] { $main_computer ->
                [missing] 这台电脑与你的主电脑的连接还没有就绪。
                [unnamed] 这台电脑与你的主电脑的连接还没有就绪。
               *[other] 这台电脑与你的主电脑 { $main_computer } 的连接还没有就绪。
            }
        [unnamed] { $main_computer ->
                [missing] 那台电脑与你的主电脑的连接还没有就绪。
                [unnamed] 那台电脑与你的主电脑的连接还没有就绪。
               *[other] 那台电脑与你的主电脑 { $main_computer } 的连接还没有就绪。
            }
       *[other] { $main_computer ->
                [missing] { $computer } 与你的主电脑的连接还没有就绪。
                [unnamed] { $computer } 与你的主电脑的连接还没有就绪。
               *[other] { $computer } 与你的主电脑 { $main_computer } 的连接还没有就绪。
            }
    }
    .help = 请检查你的主电脑是否已开机并连接，然后重试。
system_too_old = { $system ->
        [macos] { $needs ->
                [missing] 已安装的 macOS 对 { -cortexkit } 来说太旧。
               *[other] { $has ->
                        [missing] 已安装的 macOS 太旧。{ -cortexkit } 需要 macOS { $needs }。
                       *[other] 已安装的 macOS { $has } 太旧。{ -cortexkit } 需要 macOS { $needs }。
                    }
            }
       *[other] { $needs ->
                [missing] 已安装的 Linux 对应用来说太旧。
               *[other] { $has ->
                        [missing] 已安装的 Linux 对应用来说太旧。需要 { $needs }。
                       *[other] 已安装的 Linux 对应用来说太旧。需要 { $needs }，而电脑上是 { $has }。
                    }
            }
    }
    .help = 请更新系统，或使用另一台电脑。
took_too_long = 检查应用花了太长时间，因此没有打开它。
    .help = 请重试。
unfinished_app_protection = 应用无法连接，你的 Fonso 运行的命令也无法使用已保存的密钥。
    .help = 请再次运行初始设置，它会开启为此缺少的保护。
unfinished_command_limits = 你的 Fonso 运行的命令可以使用你的 SSH 密钥，还可以更改 { -cortexkit } 自己的文件，即使这些命令本应受到限制。
    .help = 请再次运行初始设置，它会安装缺少的保护。
unfinished_computer_added = { $computer ->
        [here] 这台电脑已添加到你的账户，但尚未启用。
        [unnamed] 那台电脑已添加到你的账户，但尚未启用。
       *[other] { $computer } 已添加到你的账户，但尚未启用。
    }
    .help = 请在已添加到你账户的电脑上按“继续”。之后它就会与你的其他电脑协同工作。
unfinished_confirm_needs_password = { $computer ->
        [here] 你在这台电脑上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
        [unnamed] 你在那台电脑上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
       *[other] 你在 { $computer } 上的用户账户没有密码，因此 { -cortexkit } 无法确认是不是你本人。
    }
    .help = 请为这个用户账户设置密码。
unfinished_confirm_needs_service = { $computer ->
        [here] “请验证身份”无法在这台电脑上使用，因为缺少 Linux 中负责询问密码的组件。
        [unnamed] “请验证身份”无法在那台电脑上使用，因为缺少 Linux 中负责询问密码的组件。
       *[other] “请验证身份”无法在 { $computer } 上使用，因为缺少 Linux 中负责询问密码的组件。
    }
    .help = 在电脑上有管理员账户的人可以安装它。软件包在 Ubuntu 和 Debian 上叫“polkitd”，在 Fedora 和 Red Hat 上叫“polkit”。桌面环境还需要自己的密码窗口，例如“polkit-kde-agent-1”。
unfinished_confirm_not_set_up = { $computer ->
        [here] 这台电脑还没有为“请验证身份”做好设置。
        [unnamed] 那台电脑还没有为“请验证身份”做好设置。
       *[other] { $computer } 还没有为“请验证身份”做好设置。
    }
    .help = 请再次运行初始设置，它会补上缺少的部分。
unfinished_confirm_outdated = { $computer ->
        [here] 只能在这台电脑前回答“请验证身份”，不能从别处回答。
        [unnamed] 只能在那台电脑前回答“请验证身份”，不能从别处回答。
       *[other] 只能在 { $computer } 前回答“请验证身份”，不能从别处回答。
    }
    .help = 如果你也想从其他设备上回答，请再次运行初始设置。
unfinished_powershell = { $computer ->
        [here] 在这台电脑上，{ -cortexkit } 无法把你的 Fonso 运行的命令限制在你设定的范围内。这些命令仍会运行。
        [unnamed] 在那台电脑上，{ -cortexkit } 无法把你的 Fonso 运行的命令限制在你设定的范围内。这些命令仍会运行。
       *[other] 在 { $computer } 上，{ -cortexkit } 无法把你的 Fonso 运行的命令限制在你设定的范围内。这些命令仍会运行。
    }
    .help = 请再次运行初始设置。它会安装应用这些限制所需的 PowerShell 7。
unfinished_ranking_model = 按含义搜索可以使用，但还不能把最好的结果排在前面。
    .help = 请再次运行初始设置，它会下载为此需要的模型。
unfinished_recovery_key_change = 你的恢复密钥还没有更换完成。
    .help = 在依靠恢复密钥之前，请先检查它。
unfinished_recovery_key_conflict = 你的电脑各自使用的恢复密钥不同。
    .help = 请查看每台电脑上是哪个恢复密钥。
unfinished_recovery_key_elsewhere = { $computer ->
        [here] 这台电脑没有恢复密钥，但你的另一台电脑有。
        [unnamed] 那台电脑没有恢复密钥，但你的另一台电脑有。
       *[other] { $computer } 没有恢复密钥，但你的另一台电脑有。
    }
    .help = { $computer ->
        [here] 请在这台电脑上也使用同一个恢复密钥。
        [unnamed] 请在那台电脑上也使用同一个恢复密钥。
       *[other] 请在 { $computer } 上也使用同一个恢复密钥。
    }
unfinished_recovery_key_missing = 你的所有电脑都没有恢复密钥。如果保险库自己的密钥丢失，就没有人能打开保险库。
    .help = 请在需要之前先创建一个恢复密钥。
unfinished_recovery_key_unheard = { $computer ->
        [here] 这台电脑没有恢复密钥，而你的另一台电脑还没有说明它有没有。
        [unnamed] 那台电脑没有恢复密钥，而你的另一台电脑还没有说明它有没有。
       *[other] { $computer } 没有恢复密钥，而你的另一台电脑还没有说明它有没有。
    }
    .help = 创建新的恢复密钥之前，请先查看你的其他电脑。
unfinished_safety_level = 还没有选择安全级别，因此只有各个部分自己的设置在限制你的 Fonso 能做什么。
    .help = 请再次运行初始设置，选择一个安全级别。
unfinished_search_models = 搜索只能找到完全相同的词，因为按含义搜索所需的模型还没有下载。
    .help = 请再次运行初始设置，它会下载这些模型。
unfinished_settings_protection = 设置保护尚未开启，因此设置的更改不会先等你批准。
    .help = 请再次运行初始设置，它会开启这项保护。
unfinished_setup_cut_off = 初始设置还没有完成就结束了，因此可能缺少 { -cortexkit } 的某些部分。
    .help = 请再次运行初始设置，它会补上缺少的部分。
unfinished_vault_closed = 保险库已关闭，因此无法使用你已保存的密钥。原因不是缺少密码。
    .help = { $computer ->
        [here] 请在这台电脑上查看保险库的状态。
        [unnamed] 请在那台电脑上查看保险库的状态。
       *[other] 请在 { $computer } 上查看保险库的状态。
    }
unfinished_vault_locked = { $computer ->
        [here] 这台电脑启动后，保险库一直处于锁定状态，因此无法使用你已保存的密钥。
        [unnamed] 那台电脑启动后，保险库一直处于锁定状态，因此无法使用你已保存的密钥。
       *[other] { $computer } 启动后，保险库一直处于锁定状态，因此无法使用你已保存的密钥。
    }
    .help = 请输入保险库的密码。
unfinished_vault_missing = 保险库还没有设置好，因此你的 Fonso 无法登录，也无法使用已保存的密钥。
    .help = 请再次运行初始设置，它会设置好保险库。
unfinished_vault_protection = 你的 Fonso 运行的命令无法使用你已保存的密钥。
    .help = 请再次运行初始设置，它会开启为此缺少的保护。
unknown_module = { $computer ->
        [here] { $module ->
                [missing] 应用请求检查一个不在这台电脑上的部分。
               *[other] 应用请求检查“{ $module }”，但这台电脑上没有这个部分。
            }
        [unnamed] { $module ->
                [missing] 应用请求检查一个不在那台电脑上的部分。
               *[other] 应用请求检查“{ $module }”，但那台电脑上没有这个部分。
            }
       *[other] { $module ->
                [missing] 应用请求检查一个不在 { $computer } 上的部分。
               *[other] 应用请求检查“{ $module }”，但在 { $computer } 上没有这个部分。
            }
    }
update_already_ended = 这次更新已经结束。
    .help = 请查看它的结果。
update_cleanup_blocked = { $parts ->
        [missing] 磁盘快满了，但还不能删除某次更新保存的数据。
       *[other] 磁盘快满了，但还不能删除某次更新保存的数据。此次更新包含的部分：{ $parts }。
    }
    .help = 请在磁盘的其他地方腾出一些空间。
update_closed_low_space = { $parts ->
        [missing] { $at ->
                [missing] 磁盘快满了，因此提前删除了某次更新保存的数据。这次更新已无法再撤销。
               *[other] 磁盘快满了，因此提前删除了某次更新保存的数据。这次更新已无法再撤销。更新时间：{ $at }。
            }
       *[other] { $at ->
                [missing] 磁盘快满了，因此提前删除了某次更新保存的数据。这次更新已无法再撤销。此次更新包含的部分：{ $parts }。
               *[other] 磁盘快满了，因此提前删除了某次更新保存的数据。这次更新已无法再撤销。此次更新包含的部分：{ $parts }。更新时间：{ $at }。
            }
    }
update_did_not_start = 无法确定更新是否已开始。
    .help = 重试之前，请先查看最近一次更新。
update_failed = 更新失败，所有部分都仍是旧版本。
    .help = 请稍后重试。
update_interrupted = { $parts ->
        [missing] { $step ->
                [missing] 有一次更新还没有完成就停止了。
               *[other] { $total ->
                        [missing] 有一次更新在第 { $step } 步停止了，还没有完成。
                       *[other] 有一次更新在第 { $step } 步停止了，一共有 { $total } 步。
                    }
            }
       *[other] { $step ->
                [missing] 有一次更新还没有完成就停止了。此次更新包含的部分：{ $parts }。
               *[other] { $total ->
                        [missing] 有一次更新在第 { $step } 步停止了，还没有完成。此次更新包含的部分：{ $parts }。
                       *[other] 有一次更新在第 { $step } 步停止了，一共有 { $total } 步。此次更新包含的部分：{ $parts }。
                    }
            }
    }
    .help = 请重新开始更新，以便将它完成。
update_module_unhealthy = { $parts ->
        [missing] { $module ->
                [missing] 在一次更新之后，{ -cortexkit } 的一个部分无法工作了。
               *[other] 在一次更新之后，“{ $module }”无法工作了。
            }
       *[other] { $module ->
                [missing] 在一次更新之后，{ -cortexkit } 的一个部分无法工作了。此次更新包含的部分：{ $parts }。
               *[other] 在一次更新之后，“{ $module }”无法工作了。此次更新包含的部分：{ $parts }。
            }
    }
    .help = 请重新启动它。如果一直这样，请到 cortexkit.io/support 寻求帮助。
update_not_finished = { $updated ->
        [missing] { $not_updated ->
                [missing] 更新没有完成。
               *[other] 更新没有完成。尚未更新：{ $not_updated }。
            }
       *[other] { $not_updated ->
                [missing] 更新没有完成。已更新：{ $updated }。
               *[other] 更新没有完成。已更新：{ $updated }。尚未更新：{ $not_updated }。
            }
    }
    .help = 请重新开始更新，以便将它完成。
update_plan_not_possible = { -cortexkit } 没有找到进行这次更新的安全方法。
    .help = 请让 { -cortexkit } 自行检查，然后重试。
update_record_unreadable = 无法读取某次更新的记录。
    .help = 请到 cortexkit.io/support 寻求帮助。
update_recovered = 之前停下的更新已处理好：它已经完成或撤销。
    .help = 你可以继续进行其他更新。
update_recovery_failed = 之前有一次更新停止了，既未能完成，也未能撤销。
    .help = 请重试。如果一直这样，请到 cortexkit.io/support 寻求帮助。
update_run_not_found = 这次更新的详细信息已经不在了。
    .help = 请改为查看最近一次更新。
update_running = { $parts ->
        [missing] 有一次更新仍在进行。
       *[other] 有一次更新仍在进行。此次更新包含的部分：{ $parts }。
    }
update_stop_too_late = 更新已经进行到无法再停止的阶段。
    .help = 请等它完成。
update_undo_interrupted = { $parts ->
        [missing] 撤销某次更新时停止了，还没有完成。
       *[other] 撤销某次更新时停止了，还没有完成。此次更新包含的部分：{ $parts }。
    }
    .help = 请查看这次更新，或继续撤销。
update_undo_running = { $parts ->
        [missing] 正在撤销一次更新。
       *[other] 正在撤销一次更新。此次更新包含的部分：{ $parts }。
    }
update_undo_unconfirmed = { $parts ->
        [missing] 无法确定是否仍在撤销某次更新。
       *[other] 无法确定是否仍在撤销某次更新。此次更新包含的部分：{ $parts }。
    }
    .help = 启动 { -cortexkit } 之前，请再查看一下这次更新。
vault_did_not_restart = “{ -credential-vault }”停止后没有重新启动。
    .help = 请再次启动 { -cortexkit } 服务。如果不起作用，请让 { -cortexkit } 自行检查。
vault_key_missing = { $computer ->
        [here] 这台电脑找不到能打开保险库的密钥。
        [unnamed] 那台电脑找不到能打开保险库的密钥。
       *[other] { $computer } 找不到能打开保险库的密钥。
    }
    .help = 请检查电脑的密码存储，或在存有密钥的设备上打开保险库。
vault_key_store_unavailable = { $computer ->
        [here] 保险库拿不到自己的密钥，因为这台电脑的密码存储已锁定或没有响应。
        [unnamed] 保险库拿不到自己的密钥，因为那台电脑的密码存储已锁定或没有响应。
       *[other] 保险库拿不到自己的密钥，因为 { $computer } 的密码存储已锁定或没有响应。
    }
    .help = 请将它解锁，让保险库能够读取自己的密钥。
vault_locked = 保险库无法读取你已保存的密钥。
    .help = { $computer ->
        [here] 请在这台电脑上查看保险库的状态。
        [unnamed] 请在那台电脑上查看保险库的状态。
       *[other] 请在 { $computer } 上查看保险库的状态。
    }
vault_password_needed = 输入保险库的密码之后，它才能读取你已保存的密钥。
    .help = 请输入保险库的密码。
vault_waits_for_password = 保险库正在等待密码。
    .help = 请解锁保险库，然后重试。
verify_cancelled = 还没有任何回答生效，“请验证身份”就关闭了。
    .help = 如果你仍想继续，请重试。
verify_declined = 对“请验证身份”的回答是“否”。
verify_setup_needed = { $computer ->
        [here] 这台电脑还没有为“请验证身份”做好设置。
        [unnamed] 那台电脑还没有为“请验证身份”做好设置。
       *[other] { $computer } 还没有为“请验证身份”做好设置。
    }
    .help = 请再次运行初始设置，它会补上缺少的部分。
verify_unavailable = { $computer ->
        [here] “请验证身份”未能在这台电脑上使用。
        [unnamed] “请验证身份”未能在那台电脑上使用。
       *[other] “请验证身份”未能在 { $computer } 上使用。
    }
    .help = 请重试，或在另一台已配对的设备上操作。

account_entry_changed = 所选电脑与账户中的任何一项都不匹配。
    .help = 请重新选择这台电脑在账户中对应的条目。

account_list_unreadable = { -cortexkit } 无法读取你账户中的电脑列表。
    .help = 请重试。

backup_changed = 那份备份已不可用。
    .help = 请重新选择一份备份。

backup_needed = 尚未选择备份。
    .help = 请先列出备份，再用备份 ID 选择一份。

backup_not_ready = 这份备份尚未准备好用于恢复。
    .help = 请先检查网络连接，再继续恢复。

backup_unreadable = { -cortexkit } 无法读取备份列表或详细信息。
    .help = 请重试。

data_on_other_disk = { $module } 使用另一块磁盘，其数据保持不变。

delete_last_backup = { $computer ->
        [unnamed] 不再需要丢失的电脑的最后一份备份时，删除这份备份
       *[other] 不再需要 { $computer } 的最后一份备份时，删除这份备份
    }

destination_unreadable = { $computer ->
        [here] { -cortexkit } 无法检查这台电脑上的数据文件夹。没有任何更改。
        [unnamed] { -cortexkit } 无法检查那台电脑上的数据文件夹。没有任何更改。
       *[other] { -cortexkit } 无法检查 { $computer } 上的数据文件夹。没有任何更改。
    }
    .short = 无法检查数据文件夹。没有任何更改。

dismiss_not_allowed = 目前无法关闭这次恢复。

download_models = 下载搜索和语音所需的模型
    .help = 你已开启的搜索或语音功能需要这些模型。

download_timed_out = 下载已有五分钟没有进展。
    .help = 请检查网络连接，然后继续恢复。

folder_unreadable = 备份中的数据或用于存放这些数据的文件夹无法使用。
    .short = 备份数据或目标文件夹无法使用

here_unreadable = { $computer ->
        [here] { -cortexkit } 无法检查这台电脑上有哪些数据会丢失。没有任何更改。
        [unnamed] { -cortexkit } 无法检查那台电脑上有哪些数据会丢失。没有任何更改。
       *[other] { -cortexkit } 无法检查 { $computer } 上有哪些数据会丢失。没有任何更改。
    }
    .short = 无法确认会丢失哪些数据。没有任何更改。

installer_busy = 已有安装、更新、卸载或恢复正在进行。
    .help = 请等它结束后再继续。

interrupted = 恢复在放置其中一个部分的数据时中断了。
    .short = 恢复在放置数据时中断

look_at_permissions = { $computer ->
        [here] 查看这台电脑上的权限
        [unnamed] 查看那台电脑上的权限
       *[other] 查看 { $computer } 上的权限
    }
    .help = 有些权限需要重新授予。

loss_changed = { $computer ->
        [here] 自你看过计划后，这台电脑上会被删除的数据已经变了。
        [unnamed] 自你看过计划后，那台电脑上会被删除的数据已经变了。
       *[other] 自你看过计划后， { $computer } 上会被删除的数据已经变了。
    }
    .short = 将被删除的数据列表已变更
    .help = 请制定新计划。

machine_bad_args = 此版本无法识别用于选择继续使用哪台电脑的请求。
    .short = 此版本无法识别这项选择
    .help = 请检查是否有更新。

machine_keep_both_not_yet = 此版本还不能保留两台电脑。在你作出选择之前，{ -cortexkit } 的所有功能都不会在复制后的电脑上运行。
    .short = 复制后的电脑正在等待你的选择
    .help = 请选择继续使用哪一台电脑。

machine_needs_person = 保险库需要你的恢复密钥或密码，但没能向你询问。
    .short = 保险库需要恢复密钥或密码
    .help = 请从终端打开保险库。

machine_not_waiting = { $computer ->
        [here] 这台电脑并未在等待你选择继续使用哪台电脑。
        [unnamed] 那台电脑并未在等待你选择继续使用哪台电脑。
       *[other] { $computer } 并未在等待你选择继续使用哪台电脑。
    }
    .short = 无需作出选择

machine_service_too_old = { -cortexkit } 服务的版本太旧，无法询问你要继续使用哪台电脑。
    .short = 服务版本太旧，无法询问
    .help = 请安装更新。

machine_service_unreadable = { $computer ->
        [here] 服务没有说明 { -cortexkit } 是否是复制到这台电脑上的。
        [unnamed] 服务没有说明 { -cortexkit } 是否是复制到那台电脑上的。
       *[other] 服务没有说明 { -cortexkit } 是否是复制到 { $computer } 上的。
    }
    .short = 服务没有说明是否是从另一台电脑复制的
    .help = 请确认 { -cortexkit } 正在运行，然后重试。

machine_state_changed = { $computer ->
        [here] 自上次询问你要使用哪台电脑以来，这台电脑的状态已经变了。
        [unnamed] 自上次询问你要使用哪台电脑以来，那台电脑的状态已经变了。
       *[other] 自上次询问你要使用哪台电脑以来， { $computer } 的状态已经变了。
    }
    .short = 电脑的状态已改变
    .help = 请重新打开问题。

machine_use_again_not_yet = 一台电脑被另一台取代后，这个版本无法重新使用它，因为其中的 Fonso 及其聊天会被删除。没有更改任何内容。
    .help = 请继续使用另一台电脑，并检查更新。
machine_vault_closed = { $computer ->
        [here] 无法在这台电脑上打开已保存的密钥。
        [unnamed] 无法在那台电脑上打开已保存的密钥。
       *[other] 无法在 { $computer } 上打开已保存的密钥。
    }
    .help = 请使用恢复密钥或密码打开保险库。

machine_vault_not_opened = 无法从你发出请求的地方打开已保存的密钥。
    .short = 无法打开已保存的密钥
    .help = { $computer ->
            [here] 请在这台电脑上使用终端打开保险库。
            [unnamed] 请在那台电脑上使用终端打开保险库。
           *[other] 请在 { $computer } 上使用终端打开保险库。
        }

machine_vault_too_old = { $computer ->
        [here] “{ -credential-vault }”的版本太旧，无法检查已保存的密钥能否在这台电脑上打开。
        [unnamed] “{ -credential-vault }”的版本太旧，无法检查已保存的密钥能否在那台电脑上打开。
       *[other] “{ -credential-vault }”的版本太旧，无法检查已保存的密钥能否在 { $computer } 上打开。
    }
    .short = 保险库版本太旧，无法检查已保存的密钥
    .help = 请安装更新。

machine_vault_unsure = { $computer ->
        [here] “{ -credential-vault }”无法确认已保存的密钥能否在这台电脑上打开。
        [unnamed] “{ -credential-vault }”无法确认已保存的密钥能否在那台电脑上打开。
       *[other] “{ -credential-vault }”无法确认已保存的密钥能否在 { $computer } 上打开。
    }
    .short = 无法确认能否打开已保存的密钥
    .help = 请重试。

module_restore_failed = { -cortexkit } 的一个部分没有完整报告恢复结果。
    .short = 有一个部分没有报告恢复结果

module_start_failed = { -cortexkit } 的一个部分无法用备份中的数据启动。
    .short = 有一个部分无法用备份中的数据启动

new_plan_needed = { $computer ->
        [here] 这台电脑上没有任何更改。
        [unnamed] 那台电脑上没有任何更改。
       *[other] { $computer } 上没有任何更改。
    }
    .help = 请制定新的恢复计划，确认现在会丢失哪些数据。

new_recovery_key = 创建新的恢复密钥
    .help = 如果保险库自己的密钥丢失，你可以用这个恢复密钥打开保险库。

no_device_list = “{ -connected-devices }”还没有读取你账户中的电脑列表。
    .short = 账户中的电脑列表尚未就绪
    .help = 请检查网络连接。

no_room = 没有足够的空间恢复这些数据。可用空间：{ $free_bytes }。所需空间：{ $needed_bytes }。
    .short = 恢复所需空间不足
    .help = 请腾出空间后重试。

not_in_account = { $computer ->
        [here] 这台电脑还没有加入你的 { -cortexkit } 账户。
        [unnamed] 那台电脑还没有加入你的 { -cortexkit } 账户。
       *[other] { $computer } 还没有加入你的 { -cortexkit } 账户。
    }
    .help = 请先在那台电脑上加入你的账户，再恢复备份。

operator_declined = 请求未获批准。没有任何更改。

operator_presence_unavailable = { -cortexkit } 没能请你验证身份。

output_unavailable = { -cortexkit } 无法显示恢复的详细信息。

pair_phone = { $computer ->
        [here] 将你的手机与这台电脑配对
        [unnamed] 将你的手机与那台电脑配对
       *[other] 将你的手机与 { $computer } 配对
    }

plan_invalid = { -cortexkit } 无法为这份备份制定恢复计划。
    .help = 请检查是否有更新。

programs_changed = { $computer ->
        [here] 自这次恢复开始后，这台电脑上的程序已经变了。
        [unnamed] 自这次恢复开始后，那台电脑上的程序已经变了。
       *[other] 自这次恢复开始后， { $computer } 上的程序已经变了。
    }
    .short = 恢复期间程序发生了变化
    .help = 请先撤销恢复，再制定新计划。

remove_lost_computer = 请将旧电脑从你的账户中移除：可以在另一台电脑或你的手机上使用 Alfonso，也可以前往 account.cortexkit.io。
remove_lost_unavailable = 此版本的 { -cortexkit } 无法在恢复期间从你的账户中移除丢失的电脑。
    .short = 恢复期间无法移除丢失的电脑
    .help = 请先从账户中移除丢失的电脑，再重新开始。

restore_interrupted = 不清楚恢复已经进行到哪一步。
    .help = 请检查恢复状态，再决定是否重试。

restore_open = 已有一项恢复尚未结束。

restore_record_unreadable = 请让数据文件夹留在原处。{ -cortexkit } 无法检查或记录发生了哪些更改。
    .short = 请让数据文件夹留在原处。
    .help = 请在不移动文件夹的情况下尝试继续恢复。

restore_running = 这次恢复已在进行中。

resume_not_allowed = 这次恢复当前无法继续。
    .help = 请检查恢复状态。

review_too_long = { $computer ->
        [here] 如果进行这次恢复，这台电脑上要删除的数据太多，无法在一次询问中全部列出。
        [unnamed] 如果进行这次恢复，那台电脑上要删除的数据太多，无法在一次询问中全部列出。
       *[other] 如果进行这次恢复，{ $computer } 上要删除的数据太多，无法在一次询问中全部列出。
    }
    .short = 将被删除的数据太多，无法全部列出
    .help = 请先移动或删除其中一些数据。

run_unknown = { -cortexkit } 找不到那次恢复。
    .help = 请检查恢复 ID。

service_unavailable = { -cortexkit } 无法确认恢复请求的结果。
    .short = 恢复请求的结果不明确
    .help = 请检查恢复状态，再决定是否重试。

settings_unavailable = 此版本的 { -cortexkit } 无法应用那份恢复计划中的设置。
    .short = 无法应用计划中的设置
    .help = 请先制定新计划，再继续恢复。

space_unknown = { -cortexkit } 无法确认这份备份需要多少空间。没有任何更改。
    .short = 所需空间不明。没有任何更改。

start_timed_out = 这个部分尚未用备份中的数据完成启动。
    .short = 有一个部分尚未完成启动

still_writing = 先前一次尝试启动的程序仍在处理这个部分的数据。没有其他更改。
    .short = 数据仍在处理。没有其他更改。
    .help = 请等该程序结束后再试。

too_many_fonsos = { $computer ->
        [here] 如果进行这次恢复，这台电脑上会有超过 200 个 Fonso 被删除，无法逐一列出。
        [unnamed] 如果进行这次恢复，那台电脑上会有超过 200 个 Fonso 被删除，无法逐一列出。
       *[other] 如果进行这次恢复，{ $computer } 上会有超过 200 个 Fonso 被删除，无法逐一列出。
    }
    .short = 将被删除的 Fonso 太多，无法全部列出
    .help = 请先迁移或删除这些 Fonso。

undo_not_allowed = 这次恢复目前没有可撤销的内容。

update_first = { $parts ->
        [missing] 继续恢复需要更新 { -cortexkit }。
       *[other] 需要先更新以下部分，才能继续恢复：{ $parts }。
    }
    .short = 更新后才能继续恢复
    .help = 请先更新 { -cortexkit }。

update_required = 恢复这份备份需要较新版本。
    .help = 请先更新 { -cortexkit }。

wrong_account = 这份备份来自另一个账户。
    .help = 请选择当前账户中的备份。

needs_recovery_key = 没有你账户的恢复密钥，就无法打开这份备份。
    .short = 需要恢复密钥
    .help = 请输入恢复密钥，然后继续恢复。

needs_sign_in = 恢复备份前，需要先登录你的 { -cortexkit } 账户。
    .short = 需要登录
    .help = 请先登录，再继续恢复。

plan_not_confirmed = { -cortexkit } 暂时无法检查这份备份或你账户中的电脑。
    .short = 无法检查备份或电脑
    .help = 请检查互联网连接，然后重试。

recovery_incomplete = 你账户的恢复副本中缺少一个密钥。换用其他恢复密钥也没有用。
    .short = 你账户的恢复副本中缺少一个密钥

recovery_key_wrong = 这个恢复密钥没能打开你账户的备份。
    .help = 请检查恢复密钥，然后重新输入。

recovery_not_set_up = 这份备份无法用恢复密钥打开，因为备份时还没有设置恢复密钥。
    .short = 这份备份没有对应的恢复密钥
    .help = 如果旧电脑还能使用，请在那里设置恢复密钥并创建新的备份，然后恢复那份新备份。

recovery_other_key = 这个恢复密钥有效，但它属于别的内容，不属于你账户的备份。
    .short = 请保留这个恢复密钥：它属于别的内容
    .help = 请务必保留这个恢复密钥。

recovery_unavailable = 保险库无法检查恢复密钥。
    .help = 请重试。

recovery_unreachable = 无法连接你的 { -cortexkit } 账户，因此没有检查恢复密钥。
    .short = 无法检查恢复密钥
    .help = 请检查互联网连接，然后重试。

recovery_uses_old_code = 你账户的备份仍需用旧的恢复码打开，不能用 24 个恢复词打开。
    .short = 需要旧的恢复码
    .help = 请输入旧的恢复码，然后继续恢复。

restore_data_moved = 恢复之后，“{ $module }”的数据文件夹设置已更改，因此没有移动任何内容。
    .short = 有数据文件夹的设置发生了变化
    .help = 请在设置中把数据文件夹的位置改回原处，然后重试。

restore_name_taken = 恢复需要用到的位置已被占用：{ $path }。
    .short = 恢复需要的名称已被占用
    .help = 请查看那里的内容。如果不需要，请把它移到其他位置，然后重试。
