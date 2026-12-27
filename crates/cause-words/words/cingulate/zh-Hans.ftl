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
always_let_programs_run_outside = 始终允许在此项目中于沙盒之外运行这些程序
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
