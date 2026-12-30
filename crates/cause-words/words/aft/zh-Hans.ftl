bubblewrap_blocked = { $computer ->
        [here] Linux 不允许 bubblewrap 程序在这台电脑上运行。Fonso 的命令受到的保护较少。
        [unnamed] Linux 不允许 bubblewrap 程序在那台电脑上运行。Fonso 的命令受到的保护较少。
       *[other] Linux 不允许 bubblewrap 程序在 { $computer } 上运行。Fonso 的命令受到的保护较少。
    }
    .short = 命令受到的保护较少

bubblewrap_install_apt = Fonso 的命令需要 bubblewrap 才能获得更强的保护。
    .help = 用 apt 安装 bubblewrap。

bubblewrap_install_dnf = Fonso 的命令需要 bubblewrap 才能获得更强的保护。
    .help = 用 dnf 安装 bubblewrap。

bubblewrap_missing = { $computer ->
        [here] Fonso 的命令在这台电脑上受到的保护较少。没有安装 bubblewrap 程序。
        [unnamed] Fonso 的命令在那台电脑上受到的保护较少。没有安装 bubblewrap 程序。
       *[other] Fonso 的命令在 { $computer } 上受到的保护较少。没有安装 bubblewrap 程序。
    }
    .short = 命令受到的保护较少
    .help = 安装 bubblewrap 软件包，再让 CortexKit 自检一次。

bubblewrap_needs_ubuntu_setup = { $computer ->
        [here] Fonso 的命令在这台电脑上受到的保护较少。Ubuntu 还需要为 bubblewrap 做额外设置。
        [unnamed] Fonso 的命令在那台电脑上受到的保护较少。Ubuntu 还需要为 bubblewrap 做额外设置。
       *[other] Fonso 的命令在 { $computer } 上受到的保护较少。Ubuntu 还需要为 bubblewrap 做额外设置。
    }
    .short = 命令受到的保护较少
    .help = 安装 bubblewrap，并加载 Ubuntu 为它提供的规则。

bubblewrap_needs_update = { $computer ->
        [here] Fonso 的命令在这台电脑上受到的保护较少。这里的 bubblewrap 程序版本太旧。
        [unnamed] Fonso 的命令在那台电脑上受到的保护较少。那里的 bubblewrap 程序版本太旧。
       *[other] Fonso 的命令在 { $computer } 上受到的保护较少。那里的 bubblewrap 程序版本太旧。
    }
    .short = 命令受到的保护较少
    .help = { $computer ->
        [here] 这台电脑上的 Linux 系统在下一次大版本更新时应该会带来更新的 bubblewrap。在那之前，你可以继续使用当前的 CortexKit。
        [unnamed] 那台电脑上的 Linux 系统在下一次大版本更新时应该会带来更新的 bubblewrap。在那之前，你可以继续使用当前的 CortexKit。
       *[other] { $computer } 上的 Linux 系统在下一次大版本更新时应该会带来更新的 bubblewrap。在那之前，你可以继续使用当前的 CortexKit。
    }

call_graph_late = “{ -agent-foundational-toolkit }”已经一个多小时没能准备好函数之间的调用关系。文件和命令仍可用，但查询哪些函数调用了哪些函数时，结果可能不全。
    .short = 函数调用关系可能查不全

card_check_moved = 批准前验证身份的设置已移到“{ -approvals }”。“{ -agent-foundational-toolkit }”不再读取 approvals.card_check。
    .short = 身份验证设置已移到“{ -approvals }”

chat_busy = 这次聊天的撤销历史记录正在使用中。
    .help = 请过一分钟再试。

command_lookup_unconfirmed = “{ -agent-foundational-toolkit }”无法确定这条命令是否还在运行，所以没有发出停止指令。
    .short = 无法确认命令状态
    .help = 查看命令的状态。

command_message_check = “{ -agent-foundational-toolkit }”正在检查是否漏掉了一条关于运行中命令的消息。你不需要做什么。
    .short = 正在检查是否漏掉命令消息

command_message_missed = “{ -agent-foundational-toolkit }”可能漏掉了一条关于命令的消息。命令本身不受影响，请直接查看它的输出。
    .short = 可能漏掉了一条命令消息

command_record_gone = { $computer ->
        [here] 这里的列表没有这条命令。
        [unnamed] 那台电脑的列表没有这条命令。
       *[other] { $computer } 的列表没有这条命令。
    }
    .help = 刷新命令列表。

command_results_delayed = “{ -agent-foundational-toolkit }”暂时无法送达某些后台命令的结果。文件和命令仍可用。它会继续自行尝试。
    .short = 有些命令结果延迟送达

command_stop_unconfirmed = “{ -agent-foundational-toolkit }”无法确认这条命令是否已经停止。
    .help = 请先查看命令的状态，再决定是否重试。

data_folder_unusable = “{ -agent-foundational-toolkit }”无法使用自己的数据文件夹，因此无法启动。
    .help = 检查磁盘是否可用，以及是否允许写入。

data_format_file_unreadable = { $path ->
        [missing] “{ -agent-foundational-toolkit }”无法读取记录数据格式的文件，因此无法启动。
       *[other] “{ -agent-foundational-toolkit }”无法读取记录数据格式的文件 { $path }，因此无法启动。
    }
    .short = 无法启动：读不到数据格式文件
    .help = 请发送一份报告，以便我们查看。

data_format_needs_update = 已保存的数据需要更新版本的“{ -agent-foundational-toolkit }”才能使用。
    .help = 更新“{ -agent-foundational-toolkit }”。

database_damaged = “{ -agent-foundational-toolkit }”的数据库已损坏，因此它无法编辑文件或运行命令。
    .short = 无法编辑文件或运行命令
    .help = 让 CortexKit 自检。它会告诉你该怎么做。

database_part_damaged = “{ -agent-foundational-toolkit }”的数据库有一部分已损坏，因此有些编辑或命令可能会被拒绝。
    .short = 有些编辑或命令可能会被拒绝
    .help = 让 CortexKit 自检。它会告诉你该怎么做。

disk_almost_full = 存放“{ -agent-foundational-toolkit }”数据的磁盘只剩 { $free } 空间。
    .help = 释放一些空间。

disk_check_unavailable = “{ -agent-foundational-toolkit }”无法检查磁盘还剩多少空间。

first_check_pending = “{ -agent-foundational-toolkit }”可以使用，但第一次自检还没完成。
    .help = 请过几分钟再查看。

first_settings_wait_for_approval = “{ -agent-foundational-toolkit }”正在等你。请在 CortexKit 中检查并批准它的设置，之后工具才会启动。
    .short = 批准设置后启动工具

github_bot_unconfirmed = “{ -service-connections }”无法确认你的 GitHub 机器人，因此 Fonso 暂时无法用它的身份在 GitHub 上写入内容。“{ -agent-foundational-toolkit }”的其他功能不受影响。
    .short = Fonso 无法用你的 GitHub 机器人写入

head_landlock_unavailable = 在所选安全级别下，你的 Fonso 无法自行运行命令。沙盒需要 Linux 5.13 或更新版本，并且需要启用 Landlock。
    .short = Fonso 无法在所选级别运行命令

head_sandbox_needs_landlock = Landlock 不可用，你的 Fonso 自行运行的命令不受沙盒保护。沙盒需要 Linux 5.13 或更新版本，并且需要启用 Landlock。
    .short = Fonso 的命令不受沙盒保护

index_from_newer_version = 有一份搜索索引是由更新版本的“{ -agent-foundational-toolkit }”建立的。
    .help = 更新“{ -agent-foundational-toolkit }”。

index_update_failed = { $projects ->
        [0] “{ -agent-foundational-toolkit }”无法更新一些项目的搜索索引。文件和命令仍可用，但这些项目的搜索可能变慢或漏掉最新更改。
        [1] “{ -agent-foundational-toolkit }”无法更新一个项目的搜索索引。文件和命令仍可用，但该项目的搜索可能变慢或漏掉最新更改。
       *[other] “{ -agent-foundational-toolkit }”无法更新 { $projects } 个项目的搜索索引。文件和命令仍可用，但这些项目的搜索可能变慢或漏掉最新更改。
    }
    .short = 有些项目的搜索可能漏掉更改

indexes_preparing = “{ -agent-foundational-toolkit }”正在为你的项目建立搜索索引。你可以继续使用它的工具。

landlock_unavailable = { $computer ->
        [here] 辅助智能体无法在这台电脑上运行命令。“{ -agent-foundational-toolkit }”的沙盒需要 Linux 5.13 或更新版本，并且需要启用 Landlock。
        [unnamed] 辅助智能体无法在那台电脑上运行命令。“{ -agent-foundational-toolkit }”的沙盒需要 Linux 5.13 或更新版本，并且需要启用 Landlock。
       *[other] 辅助智能体无法在 { $computer } 上运行命令。“{ -agent-foundational-toolkit }”的沙盒需要 Linux 5.13 或更新版本，并且需要启用 Landlock。
    }
    .short = 辅助智能体无法运行命令

meaning_engine_missing = 没有安装“{ $module }”，因此无法按含义搜索。文字搜索仍可用。
    .help = 安装“{ $module }”。

meaning_graphics_unsupported = { $computer ->
        [here] 这台电脑的图形硬件不支持按含义搜索。文字搜索仍可用。
        [unnamed] 那台电脑的图形硬件不支持按含义搜索。文字搜索仍可用。
       *[other] { $computer } 的图形硬件不支持按含义搜索。文字搜索仍可用。
    }
    .short = 只能使用文字搜索

meaning_index_late = “{ -agent-foundational-toolkit }”已经一个多小时没能准备好按含义搜索。文件和命令仍可用，但搜索可能变慢或找不到部分结果。
    .short = 按含义搜索还没准备好

meaning_model_missing = 没有安装 { $model }，因此无法按含义搜索。文字搜索仍可用。
    .help = 下载模型（{ $download }）。

page_file_closed = { $file ->
        [missing] 你的访问规则不允许“{ -agent-foundational-toolkit }”打开页面文件。
       *[other] 你的访问规则不允许“{ -agent-foundational-toolkit }”打开 { $file }。
    }
    .short = 访问规则不允许打开页面文件

page_file_missing = { $file ->
        [missing] 找不到页面文件。
       *[other] 找不到页面文件 { $file }。
    }
    .help = 检查所选文件是否存在。

page_file_unconfirmed = { $file ->
        [missing] “{ -agent-foundational-toolkit }”无法确定为什么读不到页面文件。
       *[other] “{ -agent-foundational-toolkit }”无法确定为什么读不到 { $file }。
    }
    .short = 无法确定读不到页面文件的原因
    .help = 检查这个文件是否可用。

page_too_big = 页面大于 { $limit }，无法显示。

permission_gone = 列表中已没有这项保存的权限。
    .help = 刷新权限列表。

plugin_needs_update = 插件 { $plugin } 比已安装的“{ -agent-foundational-toolkit }”旧。它已无法编辑文件或运行命令。
    .short = 更新 { $plugin } 后才能编辑文件或运行命令
    .help = 更新插件。

sandbox_sockets_open = 命令可以访问你保存的密钥和密码，也可以访问 CortexKit 自己的文件，因为命令能启动不受自身限制约束的程序。
    .short = 命令可以访问已保存的密钥和密码

sandbox_sockets_restricted = 命令仍然可以更改你的大部分文件，也可以读取 CortexKit 自己的文件。命令无法使用 Docker、SSH 代理或项目之外的其他程序。
    .short = 命令仍可访问许多文件

saved_folder_moved = 一个已保存的文件夹现在指向别处，“{ -agent-foundational-toolkit }”不再更新它的搜索索引。其他文件夹仍可建立索引。
    .short = 移走的文件夹的搜索索引不再更新

saved_keys_memory_unsupported = { $computer ->
        [here] Fonso 无法在这台电脑上使用已保存的密钥，因为这里的 Linux 系统无法阻止程序读取彼此的内存。
        [unnamed] Fonso 无法在那台电脑上使用已保存的密钥，因为那里的 Linux 系统无法阻止程序读取彼此的内存。
       *[other] Fonso 无法在 { $computer } 上使用已保存的密钥，因为那里的 Linux 系统无法阻止程序读取彼此的内存。
    }
    .short = 无法使用已保存的密钥：不支持内存保护

saved_keys_need_memory_protection = { $computer ->
        [here] Fonso 无法在这台电脑上使用已保存的密钥，因为这里的 Linux 允许程序读取彼此的内存。
        [unnamed] Fonso 无法在那台电脑上使用已保存的密钥，因为那里的 Linux 允许程序读取彼此的内存。
       *[other] Fonso 无法在 { $computer } 上使用已保存的密钥，因为那里的 Linux 允许程序读取彼此的内存。
    }
    .short = 无法使用已保存的密钥：内存保护未启用
    .help = 运行这条命令，阻止程序读取彼此的内存。

search_paused_disk_full = 磁盘已满。“{ -agent-foundational-toolkit }”仍可用，但在腾出空间前，搜索可能会漏掉最新更改。
    .short = 磁盘已满，搜索可能漏掉最近更改

service_setup_unfinished = “{ -agent-foundational-toolkit }”无法启动工具，因为还未完成与 CortexKit 服务的设置。它会继续自行尝试。
    .short = 完成设置后才能启动工具

service_too_old = “{ -agent-foundational-toolkit }”的一些功能需要更新版本的 CortexKit。文件、搜索和命令仍可用。
    .short = 部分工具需要更新 CortexKit
    .help = 更新 CortexKit。

settings_disagree = “{ -agent-foundational-toolkit }”与 CortexKit 对它的设置不一致，因此无法启动。
    .short = 无法启动：设置不一致
    .help = 检查它的设置，然后更新 CortexKit。

settings_file_could_not_read = { $path ->
        [missing] “{ -agent-foundational-toolkit }”无法读取自己的设置文件。
       *[other] “{ -agent-foundational-toolkit }”无法读取设置文件 { $path }。
    }
    .help = 检查文件是否可用，且是否允许读取。

settings_file_not_utf8 = { $path ->
        [missing] 设置文件不是用 UTF-8 文本格式保存的。
       *[other] 设置文件 { $path } 不是用 UTF-8 文本格式保存的。
    }
    .help = 把文件保存为 UTF-8。

settings_file_too_large = { $path ->
        [missing] 设置文件太大，无法读取。
       *[other] 设置文件 { $path } 太大，无法读取。
    }
    .help = 缩小文件。

settings_file_unusable = “{ -agent-foundational-toolkit }”无法使用设置文件，改用默认设置，可能会采用更严格的限制。
    .short = 正在使用默认设置
    .help = 检查哪些设置无法读取。

settings_invalid_jsonc = { $path ->
        [missing] “{ -agent-foundational-toolkit }”的设置文件有书写错误。
       *[other] 设置文件 { $path } 有书写错误。
    }
    .help = { $line ->
        [missing] 检查是否少了逗号、引号或括号。
       *[other] 在第 { $line } 行附近检查是否少了逗号、引号或括号。
    }

settings_retired_keys = “{ -agent-foundational-toolkit }”的设置文件使用了旧的设置名称。
    .help = 让 CortexKit 更新这些名称。

settings_skipped = “{ -agent-foundational-toolkit }”跳过了文件中无法使用的设置。其余设置仍然有效。
    .short = 已跳过部分设置
    .help = 检查被跳过的设置。

settings_wait_for_approval = “{ -agent-foundational-toolkit }”的新设置正等你批准。在那之前，它仍会使用你上次批准的设置。
    .short = 新设置等待批准

starting = “{ -agent-foundational-toolkit }”正在启动。工具还没准备好。

stop_not_allowed_here = { $computer ->
        [here] 你可以在这里查看命令，但不能停止它们。
        [unnamed] 你可以用这种方式查看那台电脑上的命令，但不能停止它们。
       *[other] 你可以用这种方式查看 { $computer } 上的命令，但不能停止它们。
    }

text_index_late = “{ -agent-foundational-toolkit }”已经一个多小时没能准备好文字搜索索引。文件和命令仍可用，但搜索可能变慢或找不到部分结果。
    .short = 文字搜索的结果可能不全

too_busy_to_check = “{ -agent-foundational-toolkit }”仍可用，但目前太忙，无法自检。
    .help = 请过几分钟再查看。

tools_not_ready = “{ -agent-foundational-toolkit }”未能准备好工具。
    .help = 重启“{ -agent-foundational-toolkit }”。如果仍然不行，让 CortexKit 自检。

undo_history_exists = 接收撤销历史记录的聊天已经有自己的撤销历史记录。

undo_history_of_another_fonso = 撤销历史记录不能从一个 Fonso 复制到另一个 Fonso。

undo_history_unconfirmed = “{ -agent-foundational-toolkit }”无法确认撤销历史记录是否已复制。
    .help = 请先在新的聊天中检查能否撤销，再决定是否重试。

windows_sandbox_launcher_invalid = “{ -agent-foundational-toolkit }”无法验证启动 Windows 沙盒的程序 { $program }。
    .help = 重新安装“{ -agent-foundational-toolkit }”。

windows_sandbox_launcher_missing = 找不到启动 Windows 沙盒的程序 { $program }。
    .help = 重新安装“{ -agent-foundational-toolkit }”。

windows_sandbox_needs_shell = Windows 沙盒需要 PowerShell 7 或 Git Bash。
    .help = 用这条命令安装 PowerShell 7，或安装 Git Bash。

windows_sandbox_needs_update = 沙盒需要安装了最新更新的 Windows 11。
    .help = 运行 Windows 更新，然后重启电脑。

local_secret_allow_hour = 允许一小时

local_secret_allow_hours = { $hours ->
        [1] 允许一小时
       *[other] 允许 { $hours } 小时
    }
local_secret_allow_once = 允许一次
local_secret_allow_session = 允许至本次聊天结束
local_secret_command = 命令
local_secret_decline = 拒绝
local_secret_expects = Fonso 预期的结果
local_secret_folder = 文件夹
local_secret_git_fetch_prompt = 要允许 Git 使用你已保存的登录信息从 { $repository } 下载数据吗？
local_secret_git_fetch_title = 允许使用 Git 下载吗？
local_secret_git_how = 工作方式
local_secret_git_push_prompt = 要允许 Git 使用你已保存的登录信息向 { $repository } 上传更改吗？
local_secret_git_push_title = 允许使用 Git 上传更改吗？
local_secret_git_token = Git 本身看不到你的登录信息。“{ -agent-foundational-toolkit }”只会将这些信息加入发往 { $host } 的请求中。
local_secret_purpose = Fonso 的说明
local_secret_send = 发送
local_secret_ssh_allows = 同意后允许的操作
local_secret_ssh_passphrase = SSH 密钥 { $file } 的密码
local_secret_ssh_passphrase_prompt = “{ -agent-foundational-toolkit }”会收到密码，并用它解锁 SSH 密钥。Fonso 和 SSH 程序始终看不到密码。登录后，这个 Fonso 可以在 { $host } 上以 { $user } 的身份运行任何命令。
local_secret_ssh_passphrase_title = 要输入 SSH 密钥 { $file } 的密码并登录 { $user }@{ $host } 吗？
local_secret_ssh_prompt = 要使用你的 SSH 密钥登录 { $user }@{ $host } 吗？
local_secret_ssh_shell = 登录后，这个 Fonso 可以在 { $host } 上以 { $user } 的身份运行任何命令。
local_secret_ssh_title = 允许通过 SSH 登录吗？
local_secret_sudo_password = { $user } 在 { $computer } 上的密码
local_secret_sudo_prompt = 以管理员身份在沙盒之外运行，可以完全访问整台电脑。密码仅用于这条命令，Fonso 始终看不到密码。
local_secret_sudo_title = 要输入密码，以管理员身份在 { $computer } 上运行一条命令吗？
local_secret_undoable = Fonso 认为这条命令造成的更改可以撤销吗？
local_secret_undoable_no = 不能
local_secret_undoable_unknown = Fonso 不知道
local_secret_undoable_yes = 可以
sandbox_escape_agent_writable = 每次都会询问你，因为可能有 Fonso 会修改这条命令可能启动的某个程序。

permission_bash = 运行这条命令需要你的允许。
permission_macos_steps = 请在“系统设置” → “隐私与安全” → “文件和文件夹”中允许 { $program } 访问这个文件夹，然后重试。
permission_read_file = 仅适用于读取这个文件。
permission_read_tree = 适用于读取这个文件夹及其子文件夹中的所有内容，但始终不开放的位置除外，例如已保存的登录信息。
permission_remote_read = { $computer } 上的 { $agent } 想读取 { $folder } 中的文件。
permission_remote_write = { $computer } 上的 { $agent } 想读取和更改 { $folder } 中的文件。
permission_write_file = 仅适用于读取和更改这个文件。
permission_write_tree = 适用于读取和更改这个文件夹及其子文件夹中的所有内容，但始终不开放的位置除外，例如已保存的登录信息。

permission_row_programs = 可以在沙盒之外运行：{ $programs }
permission_row_programs_with_checkouts = 可以在沙盒之外运行：{ $programs }。在这些工作树中也可以：{ $checkouts }
permission_row_read_file = 读取文件 { $file }
permission_row_read_tree = 读取 { $folder } 中的文件
permission_row_remote_read = { $computer } 上的 { $agent }，只读
permission_row_remote_write = { $computer } 上的 { $agent }，可读取和更改
permission_row_write_file = 读取和更改文件 { $file }
permission_row_write_tree = 读取和更改 { $folder } 中的文件

only_this_program_runs_outside = 只有这个程序在沙盒之外运行。命令的其余部分仍在沙盒之内。
program_door_can_change_whole_login = “{ $program }”可以更改你的用户账户能更改的一切。
program_door_can_open_any_folder = “{ $program }”可以向命令开放这台电脑上的任何文件夹。
program_door_pin_changed = “{ $program }”在你允许它之后发生了变化。
program_door_runs_project_code = “{ $program }”会运行这个项目中的文件。如果选择“始终允许”，Fonso 就可以借此在沙盒之外执行任意代码。
program_door_runs_project_files = “{ $program }”会运行这个项目中的文件。
sudo_consent_dont_run = 不运行
sudo_consent_fingerprint = 这条命令将获得对整台电脑的完全访问权限。你同意后，Mac 会在它自己的屏幕上要求你提供指纹或密码。
sudo_consent_full_access = 这条命令将获得对整台电脑的完全访问权限。
sudo_consent_run_once = 运行一次
sudo_consent_title = 要在 { $computer } 上以管理员身份运行一条命令吗？
