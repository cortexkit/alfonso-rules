app_too_old = 这需要较新版本的 Alfonso。
    .help = 请更新 Alfonso 后重试。
approvals_unavailable = { $computer ->
        [here] 目前无法批准任何内容。你的权限保持不变。
        [unnamed] 目前无法在那台电脑上批准任何内容。你的权限保持不变。
       *[other] 目前无法在 { $computer } 上批准任何内容。你的权限保持不变。
    }
database_open_to_others = { $folder ->
        [missing] 在电脑上有账户的其他人可以读取“{ -approvals }”的数据。
       *[other] 在电脑上有账户的其他人可以读取 { $folder } 中“{ -approvals }”的数据。
    }
    .help = 请更改这些数据所在文件夹的访问权限，只让你自己能打开它。
modules_unknown = “{ -approvals }”未能查明电脑上有 CortexKit 的哪些部分。
    .help = 请稍后重试。
never_started = “{ -approvals }”还没有启动过，因此没有可检查的内容。
not_verified = 身份验证没有完成，因此没有更改任何内容。
    .help = 请重试。
permission_too_large = 这项权限无法确认。它太长，或取代了太多以前的权限。
    .help = 请撤销它，然后再次允许，尽量减少其中的内容。
permissions_expired = 给你其他电脑的 { $count } 项权限在发送之前就已过期。
    .help = 请确保那些电脑在线，并在再次询问时允许。
removals_waiting = { $count ->
        [1] 你在六天多以前撤销了一项权限，但“{ $module }”还没有确认已撤销这项权限。在它确认之前，它可能仍会使用这项权限。
       *[other] 你在六天多以前撤销了 { $count } 项权限，但“{ $module }”还没有确认已撤销这些权限。在它确认之前，它可能仍会使用这些权限。
    }
    .help = 请启动“{ $module }”。如果它正在运行，请重新启动它。如果你已将它卸载，就什么都不用做。
settings_unreadable = “{ -approvals }”读不出自己的设置。在此期间，日常批准也需要验证身份。
    .help = 请检查“{ -approvals }”的设置。
too_many_permissions = 权限太多，无法一次全部确认。
    .help = 请少选一些。

a_worker_wants_to_change = { $lead } 的一个辅助智能体想更改 { $path }
a_worker_wants_to_change_in = { $lead } 的一个辅助智能体想更改 { $folder } 中的 { $count } 个文件或文件夹
a_worker_wants_to_change_these = { $lead } 的一个辅助智能体想更改 { $count } 个文件或文件夹：{ $paths }
a_worker_wants_to_change_unnamed_file = { $lead } 的一个辅助智能体想更改一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
a_worker_wants_to_read = { $lead } 的一个辅助智能体想读取 { $path }
a_worker_wants_to_read_in = { $lead } 的一个辅助智能体想读取 { $folder } 中的 { $count } 个文件或文件夹
a_worker_wants_to_read_these = { $lead } 的一个辅助智能体想读取 { $count } 个文件或文件夹：{ $paths }
a_worker_wants_to_read_unnamed_file = { $lead } 的一个辅助智能体想读取一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
a_worker_wants_to_run = { $lead } 的一个辅助智能体想运行：{ $command }
action = 操作
allow_changes_covered_for_worker = 在这个辅助智能体结束工作之前允许更改“适用范围”中的所有内容
allow_changes_for_worker = 在这个辅助智能体结束工作之前允许更改 { $file }
allow_changes_in_for_worker = 在这个辅助智能体结束工作之前允许更改 { $folder } 中的所有内容
allow_commands_in_for_worker = 在这个辅助智能体结束工作之前允许在 { $folder } 中运行命令
allow_commands_like_for_worker = 在这个辅助智能体结束工作之前允许运行类似 { $pattern } 的命令
allow_every_command_for_worker = 在这个辅助智能体结束工作之前允许运行任何命令
allow_once = 允许一次
allow_reading_covered_for_worker = 在这个辅助智能体结束工作之前允许读取“适用范围”中的所有内容
allow_reading_for_worker = 在这个辅助智能体结束工作之前允许读取 { $file }
allow_reading_in_for_worker = 在这个辅助智能体结束工作之前允许读取 { $folder } 中的所有内容
allow_this_command_for_worker = 在这个辅助智能体结束工作之前允许运行这条命令
always_allow_changes = 始终允许更改 { $file }
always_allow_changes_covered = 始终允许更改“适用范围”中的所有内容
always_allow_changes_in = 始终允许更改 { $folder } 中的所有内容
always_allow_changes_to_everything_in = 始终允许更改 { $folder } 中的所有内容
always_allow_commands_in = 始终允许在 { $folder } 中运行命令
always_allow_commands_like = 始终允许运行类似 { $pattern } 的命令
always_allow_every_command = 始终允许运行任何命令
always_allow_programs = 始终允许这些程序用于此项目
always_allow_reading = 始终允许读取 { $file }
always_allow_reading_covered = 始终允许读取“适用范围”中的所有内容
always_allow_reading_everything_in = 始终允许读取 { $folder } 中的所有内容
always_allow_reading_in = 始终允许读取 { $folder } 中的所有内容
always_allow_this_command = 始终允许运行这条命令
always_let_programs_run_outside = 在此项目中，始终允许这些程序在沙盒之外运行
changes_files = 更改文件
command = 命令
command_not_read_in_full = “{ -agent-foundational-toolkit }”没能看懂整条命令，因此这条命令可能会用到这里没有显示的文件。
covers = 适用范围
do_not_allow = 不允许
do_not_run = 不运行
everything = 所有内容
files_and_folders = 文件和文件夹
folder = 文件夹
folder_and_everything = { $folder } 及其中的所有内容
fonso_note = Fonso 的备注
fonso_permission = Fonso 的权限
macos_permission = macOS 权限
paths = 文件和文件夹
program_needs_folder = { $program } 需要 macOS 的权限才能访问 { $folder }
reads_files = 读取文件
reason = 原因
run_once = 运行一次
run_one_command_outside_sandbox = 要在沙盒之外运行一条命令吗？
runs_command = 运行命令
runs_outside_sandbox = { $level ->
        [credentials] 在“仅凭据”沙盒之外运行，可以完全访问你的凭据和文件。
        [strict] 在“严格”沙盒之外运行，可以完全访问你的凭据和文件。
       *[standard] 在“标准”沙盒之外运行，可以完全访问你的凭据和文件。
    }
runs_outside_sandbox_level = { $level ->
        [credentials] 在“仅凭据”沙盒之外运行，可以完全访问你的凭据和文件。
        [strict] 在“严格”沙盒之外运行，可以完全访问你的凭据和文件。
       *[standard] 在“标准”沙盒之外运行，可以完全访问你的凭据和文件。
    }
session_permission = 快速聊天的权限
shell_command = Shell 命令
until_worker_ends_changes = 在这个辅助智能体结束工作之前允许更改 { $file }
until_worker_ends_changes_covered = 在这个辅助智能体结束工作之前允许更改“适用范围”中的所有内容
until_worker_ends_changes_to_everything_in = 在这个辅助智能体结束工作之前允许更改 { $folder } 中的所有内容
until_worker_ends_reading = 在这个辅助智能体结束工作之前允许读取 { $file }
until_worker_ends_reading_covered = 在这个辅助智能体结束工作之前允许读取“适用范围”中的所有内容
until_worker_ends_reading_everything_in = 在这个辅助智能体结束工作之前允许读取 { $folder } 中的所有内容
wants_to_change = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想更改 { $path }
           *[other] { $asker } 想更改 { $path }
        }
        [session] 一个快速聊天想更改 { $path }
       *[unnamed] 一个 Fonso 想更改 { $path }
    }
wants_to_change_in = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想更改 { $folder } 中的 { $count } 个文件或文件夹
           *[other] { $asker } 想更改 { $folder } 中的 { $count } 个文件或文件夹
        }
        [session] 一个快速聊天想更改 { $folder } 中的 { $count } 个文件或文件夹
       *[unnamed] 一个 Fonso 想更改 { $folder } 中的 { $count } 个文件或文件夹
    }
wants_to_change_these = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想更改 { $count } 个文件或文件夹：{ $paths }
           *[other] { $asker } 想更改 { $count } 个文件或文件夹：{ $paths }
        }
        [session] 一个快速聊天想更改 { $count } 个文件或文件夹：{ $paths }
       *[unnamed] 一个 Fonso 想更改 { $count } 个文件或文件夹：{ $paths }
    }
wants_to_change_unknown = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想更改一个文件，但没有说明是哪一个
           *[other] { $asker } 想更改一个文件，但没有说明是哪一个
        }
        [session] 一个快速聊天想更改一个文件，但没有说明是哪一个
       *[unnamed] 一个 Fonso 想更改一个文件，但没有说明是哪一个
    }
wants_to_change_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想更改一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
           *[other] { $asker } 想更改一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
        }
        [session] 一个快速聊天想更改一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
       *[unnamed] 一个 Fonso 想更改一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
    }
wants_to_read = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想读取 { $path }
           *[other] { $asker } 想读取 { $path }
        }
        [session] 一个快速聊天想读取 { $path }
       *[unnamed] 一个 Fonso 想读取 { $path }
    }
wants_to_read_in = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想读取 { $folder } 中的 { $count } 个文件或文件夹
           *[other] { $asker } 想读取 { $folder } 中的 { $count } 个文件或文件夹
        }
        [session] 一个快速聊天想读取 { $folder } 中的 { $count } 个文件或文件夹
       *[unnamed] 一个 Fonso 想读取 { $folder } 中的 { $count } 个文件或文件夹
    }
wants_to_read_these = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想读取 { $count } 个文件或文件夹：{ $paths }
           *[other] { $asker } 想读取 { $count } 个文件或文件夹：{ $paths }
        }
        [session] 一个快速聊天想读取 { $count } 个文件或文件夹：{ $paths }
       *[unnamed] 一个 Fonso 想读取 { $count } 个文件或文件夹：{ $paths }
    }
wants_to_read_unknown = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想读取一个文件，但没有说明是哪一个
           *[other] { $asker } 想读取一个文件，但没有说明是哪一个
        }
        [session] 一个快速聊天想读取一个文件，但没有说明是哪一个
       *[unnamed] 一个 Fonso 想读取一个文件，但没有说明是哪一个
    }
wants_to_read_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想读取一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
           *[other] { $asker } 想读取一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
        }
        [session] 一个快速聊天想读取一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
       *[unnamed] 一个 Fonso 想读取一个文件，但没有说明是哪一个。请仅在你预料到这个请求时才允许。
    }
wants_to_run = { $who ->
        [named] { $asker ->
            [missing] 一个 Fonso 想运行：{ $command }
           *[other] { $asker } 想运行：{ $command }
        }
        [session] 一个快速聊天想运行：{ $command }
       *[unnamed] 一个 Fonso 想运行：{ $command }
    }
worker_permission = 辅助智能体的权限

all_settings = “{ $module }”：所有设置
also_in_worktrees = 也适用于项目的工作树
always_programs = 始终允许的程序
answer_allowed = 已允许
answer_always = 始终允许
answer_deleted = 已删除
answer_for_a_day = 已允许，一天内有效
answer_for_an_hour = 已允许，一小时内有效
answer_for_this_run = 已允许，仅限这次运行
answer_for_this_task = 已允许，用于此任务
answer_for_this_worker = 已允许，到这个辅助智能体结束工作为止
answer_in_part = 部分允许
answer_not_allowed = 未允许
answer_once = 已允许一次
automation_version = { $computer } 上的版本 { $version }
back_to_version = 恢复到版本
can_change = 可以更改：{ $what }
can_change_label = 可以更改
can_read = 可以读取：{ $what }
can_read_label = 可以读取
can_send = 可以发送：{ $what }
can_send_label = 可以发送
computers = 电脑
covers_fonso_only = 仅适用于这个 Fonso，不包括它的辅助智能体
covers_workers = 适用于这个 Fonso 和它的所有辅助智能体
for_a_day = 一天内
for_an_hour = 一小时内
history_change_files = 更改 { $count } 个文件或文件夹
history_change_files_in = 更改 { $folder } 中的 { $count } 个文件或文件夹
history_change_path = 更改 { $path }
history_change_service_settings = 更改 CortexKit 服务的设置
history_change_settings = 更改“{ $module }”的设置
history_change_settings_of_several = 更改以下部分的设置：{ $modules }
history_change_unnamed_file = 更改一个文件
history_deleted = 历史记录已删除
history_give_program_more_access = 给程序“{ $program }”更多保险库访问权限
history_install_automation = 安装自动化“{ $automation }”
history_install_package = 安装 { $package } v{ $version }
history_let_program_use_vault = 让新程序“{ $program }”使用保险库
history_permission = { $place ->
        [none] { $is ->
                [secret] 机密信息“{ $subject }”
               *[named] { $subject }
            }
        [to] { $is ->
                [secret] 机密信息“{ $subject }”
               *[named] { $subject }
            }{ $resource ->
                [missing] （发送给一个收件人）
               *[other] （发送给 { $resource }）
            }
        [on] { $is ->
                [secret] 机密信息“{ $subject }”
               *[named] { $subject }
            }{ $resource ->
                [missing] （在一个网站上）
               *[other] （在 { $resource } 上）
            }
       *[in] { $is ->
                [secret] 机密信息“{ $subject }”
               *[named] { $subject }
            }{ $resource ->
                [missing] （在一个位置）
               *[other] （{ $resource }）
            }
    }{ $what ->
        [nothing] 。
        [named] ：{ $named }。
        [read] ：读取。
        [change] ：更改。
        [send] ：发送。
        [read_change] ：读取和更改。
        [read_send] ：读取和发送。
        [change_send] ：更改和发送。
        [all_three] ：读取、更改和发送。
        [sent_only_to] { $places ->
                [missing] ：仅发送给特定的接收方。
               *[other] ：仅发送给 { $places }。
            }
        [sign_in_to] { $places ->
                [missing] ：用于登录特定的网站。
               *[other] ：用于登录 { $places }。
            }
       *[sudo_on] { $sudo_computer ->
                [missing] ：供一台电脑上的 sudo 使用。
                [unnamed] ：供一台电脑上的 sudo 使用。
               *[other] ：供 { $sudo_computer } 上的 sudo 使用。
            }
    }{ $holder ->
        [fonso] { $who ->
                [missing] 适用于一个 Fonso
               *[other] 适用于 { $who }
            }，{ $computers ->
                [1] { $computer ->
                        [missing] 在一台电脑上
                        [unnamed] 在一台电脑上
                       *[other] 在 { $computer } 上
                    }
               *[other] 在 { $computers } 台电脑上
            }
        [fonso_and_workers] { $who ->
                [missing] 适用于一个 Fonso 及其辅助智能体
               *[other] 适用于 { $who } 及其辅助智能体
            }，{ $computers ->
                [1] { $computer ->
                        [missing] 在一台电脑上
                        [unnamed] 在一台电脑上
                       *[other] 在 { $computer } 上
                    }
               *[other] 在 { $computers } 台电脑上
            }
        [project] { $who ->
                [missing] 适用于一个项目
               *[other] 适用于项目“{ $who }”
            }，{ $computers ->
                [1] { $computer ->
                        [missing] 在一台电脑上
                        [unnamed] 在一台电脑上
                       *[other] 在 { $computer } 上
                    }
               *[other] 在 { $computers } 台电脑上
            }
        [package] { $who ->
                [missing] 适用于一个软件包
               *[other] 适用于软件包“{ $who }”
            }，{ $computers ->
                [1] { $computer ->
                        [missing] 在一台电脑上
                        [unnamed] 在一台电脑上
                       *[other] 在 { $computer } 上
                    }
               *[other] 在 { $computers } 台电脑上
            }
        [automation] { $who ->
                [missing] 适用于一项自动化
               *[other] 适用于自动化“{ $who }”
            }，{ $computers ->
                [1] { $computer ->
                        [missing] 在一台电脑上
                        [unnamed] 在一台电脑上
                       *[other] 在 { $computer } 上
                    }
               *[other] 在 { $computers } 台电脑上
            }
       *[computer] { $computers ->
                [1] { $computer ->
                        [missing] 适用于一整台电脑
                        [unnamed] 适用于一整台电脑
                       *[other] 适用于整台电脑 { $computer }
                    }
               *[other] 适用于整台电脑，共 { $computers } 台
            }
    }。
history_permissions = { $fonsos ->
        [missing] { $automations ->
            [missing] { $count } 项权限，{ $computers ->
                [1] { $computer ->
                        [missing] 在一台电脑上
                        [unnamed] 在一台电脑上
                       *[other] 在 { $computer } 上
                    }
               *[other] 在 { $computers } 台电脑上
            }
           *[other] { $count } 项权限，适用于 { $automations } 项自动化，{ $computers ->
                [1] { $computer ->
                        [missing] 在一台电脑上
                        [unnamed] 在一台电脑上
                       *[other] 在 { $computer } 上
                    }
               *[other] 在 { $computers } 台电脑上
            }
        }
       *[other] { $automations ->
            [missing] { $count } 项权限，适用于 { $fonsos } 个 Fonso，{ $computers ->
                [1] { $computer ->
                        [missing] 在一台电脑上
                        [unnamed] 在一台电脑上
                       *[other] 在 { $computer } 上
                    }
               *[other] 在 { $computers } 台电脑上
            }
           *[other] { $count } 项权限，适用于 { $fonsos } 个 Fonso 和 { $automations } 项自动化，{ $computers ->
                [1] { $computer ->
                        [missing] 在一台电脑上
                        [unnamed] 在一台电脑上
                       *[other] 在 { $computer } 上
                    }
               *[other] 在 { $computers } 台电脑上
            }
        }
    }
history_read_files = 读取 { $count } 个文件或文件夹
history_read_files_in = 读取 { $folder } 中的 { $count } 个文件或文件夹
history_read_path = 读取 { $path }
history_read_unnamed_file = 读取一个文件
history_recovery_file = 为 { $computer } 创建用于恢复的通行密钥文件
history_run_command = 运行：{ $command }
history_run_command_more = 运行：{ $command }…
history_run_outside_sandbox = 在沙盒之外运行一条命令
history_sign_in_with = 用“{ $secret }”登录 { $places }
history_use_secret = 将“{ $secret }”用于 { $places }
history_use_secret_for_ssh = 用“{ $secret }”通过 SSH 连接 { $user }@{ $host }
history_use_secret_for_sudo = 将“{ $secret }”用于 sudo
history_use_secrets = 使用 { $count } 个已保存的机密信息
holder_computer = { $computer ->
    [missing] 这台电脑
    [unnamed] 那台电脑
   *[other] { $computer }
}
how_long = 有效时长
may_read_category = 读取“{ $category }”中所有机密信息的内容
may_read_entry = 读取“{ $entry }”的内容
may_see_category = 查看“{ $category }”中有哪些机密信息，但不能读取内容
may_see_entry = 查看“{ $entry }”是否存在，但不能读取内容
module_declares = { $module ->
        [missing] 模块声明的需求
       *[other] “{ $module }”：模块声明的需求
    }
named_in = { $subject }（{ $resource }）
named_on = { $subject }（在 { $resource } 上）
named_secret = 机密信息“{ $secret }”
named_to = { $subject }（发送给 { $resource }）
new_program = 新程序
once = 一次
program = “{ $module }”：程序 { $program }
program_changed = “{ $module }”：它的程序有变化
project = 项目
reviewed_program = { $module ->
    [missing] 已批准的程序
   *[other] “{ $module }”：已批准的程序
}
safety_level = 安全级别
sent_to = 仅发送给 { $places }
service_settings = { $module ->
        [missing] CortexKit 服务
       *[other] “{ $module }”：CortexKit 服务
    }
setting = 设置
setting_name = { $project ->
        [missing] “{ $module }”：{ $setting }
       *[other] “{ $module }”：{ $setting }（项目“{ $project }”）
    }
settings_file = 设置文件
settings_file_accepted = 接受 { $folder } 中 { $file } 当时的内容
settings_file_changes = 更改 { $folder } 中的 { $file }
settings_file_deletion_accepted = 接受 { $folder } 中的 { $file } 已被删除
settings_file_only = { $module ->
        [missing] 设置文件有变化，但没有设置被更改
       *[other] “{ $module }”：设置文件有变化，但没有设置被更改
    }
sign_in_with_this_login = 用这个登录信息登录
until_revoked = 直到你撤销
used_by_ssh_for = 供 SSH 用于 { $user }@{ $host }:{ $port }
used_by_sudo_on = 供 { $computer } 上的 sudo 使用

# A program receives a saved password. Only the name of the password is shown.
arguments = 参数
history_use_secret_for_program = 将“{ $secret }”用于 { $program }
no_arguments = 无
program_file = 实际程序文件
program_path = 程序
used_by_program_on = 供 { $computer } 上的 { $program } 使用
warning = 警告
what_for = 用途
a_permission_in = “{ $module }”中的一项权限
about = 相关内容
all_computers = 所有电脑
and_more = 以及另外 { $count } 项
answer_allowed_again = 已重新允许
answer_removed = 已移除
answer_revoked = 已撤销
by_ability_off = 关闭该能力
by_ability_reduced = 为该能力保留更少的选项
by_command_line = 使用命令行
history_allowed = 已允许
history_denial_given = 已设置一条“不允许”规则
allowed_with = 允许方式
set_with = 设置方式
counts_on = 生效位置
by_plugin_on = 开启该插件
by_server_added = 添加工具服务器
by_rule_added = 添加规则
by_ability_on = 开启该能力
by_ability_widened = 为该能力保留更多选项
by_ability_changed = 更改能力选项
by_command = 一条命令（不知道是谁运行的）
by_plugin_off = 关闭该插件
by_plugin_only_read = 选择“只读”
by_plugin_read_and_write = 选择“读写”
by_server = 移除工具服务器
by_server_change = 接受工具服务器的更改
do_not_allow_rule = 不允许
every_fonso = 所有 Fonso
everyone_in = “{ $project }”中的所有成员
history_denial_removed = 已移除一条“不允许”规则
history_denials_lifted = { $count ->
    [1] 已在所有电脑上收回一条“不允许”规则
   *[other] 已在所有电脑上收回 { $count } 条“不允许”规则
}
history_revoked = 已撤销
kept_by = 保存方
module_name = { $module }
no_longer_counts = 不再生效
permission = 权限
removed_on = 移除位置
removed_with = 移除方式
revoke_only_here = { $computer ->
    [here] 这可能也适用于你的其他电脑。这个版本的 CortexKit 只能在这台电脑上撤销它。
    [unnamed] 这可能也适用于你的其他电脑。那台电脑上的 CortexKit 版本只能在那里撤销它。
   *[other] 这可能也适用于你的其他电脑。{ $computer } 上的 CortexKit 版本只能在那里撤销它。
}
revoked_on = 撤销位置
revoked_with = 撤销方式
stopped_by_a_denial = 目前不起作用：有一条“不允许”规则阻止了它。
this_computer = { $computer ->
    [here] 这台电脑
    [unnamed] 那台电脑
   *[other] { $computer }
}
you = 你

recovery_transfer = 给另一台电脑的恢复密钥
give_recovery_key_question = 要把 { $sender } 的恢复密钥交给 { $receiver } 吗？
recovery_transfer_from = 提供方
recovery_transfer_to = 接收方
computer_with_id = { $computer } ({ $id })
recovery_transfer_opens = 可解锁的内容
recovery_key_opens = 此密钥保护的任何云备份或保险库副本，包括其中仅保存在一台电脑上的密钥。
recovery_transfer_later = 之后
recovery_key_stays = 即使移除 { $receiver }，也无法收回已交给它的密钥
give_recovery_key = 提供恢复密钥
decline = 拒绝
