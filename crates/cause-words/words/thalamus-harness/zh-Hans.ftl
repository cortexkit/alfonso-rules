setting_unusable = { $effect ->
        [not_started] { $setting ->
                [missing] “{ -third-party-harnesses }”的一项设置无法使用，因此智能体程序中不会开始任何聊天。
               *[other] 设置 { $setting } 无法使用，因此智能体程序中不会开始任何聊天。
            }
        [part_left_out] { $setting ->
                [missing] “{ -third-party-harnesses }”的一项设置无法使用，因此跳过了这个部分。
               *[other] 设置 { $setting } 无法使用，因此跳过了这个部分。
            }
        [defaults] { $setting ->
                [missing] “{ -third-party-harnesses }”的一项设置无法使用，因此采用默认值。
               *[other] 设置 { $setting } 无法使用，因此采用默认值。
            }
       *[other] { $setting ->
                [missing] “{ -third-party-harnesses }”的一项设置无法使用。
               *[other] 设置 { $setting } 无法使用。
            }
    }
    .help = 请在设置中更正。
settings_not_approved = “{ -third-party-harnesses }”的设置正在等待你的批准。在此之前采用默认值。
    .help = 请查看并批准这些设置。
vault_not_answering = “{ -third-party-harnesses }”正在等待“{ -credential-vault }”，因此智能体程序中还不会开始任何聊天。
    .help = 如果保险库已锁定，请将它解锁。
data_from_much_older = 这些聊天来自很旧的版本，当前运行的版本无法使用。
    .help = 请先安装一个介于两者之间的版本，再装回你现在使用的版本。你的聊天会保留。
older_programs_running = 由旧版本启动的智能体程序仍在工作。它们完成后，新聊天会自动开始。
folder_closed = 你的用户账户无法打开存放聊天的文件夹：{ $folder }。
    .help = 请给你的用户账户授予读取和写入它的权限。
restore_unfinished = 从备份恢复聊天的过程中途停止了。没有聊天丢失。
    .help = 请重试刚才的恢复。
data_not_open = 聊天还没有打开。更新后可能需要一点时间。
start_unclear = “{ -third-party-harnesses }”无法启动，也找不到原因。
    .help = 请让 { -cortexkit } 自行检查。
start_failed = “{ -third-party-harnesses }”未能启动。它会自动重试。
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。
service_not_connected = “{ -third-party-harnesses }”与 { -cortexkit } 的连接已断开。连接会自动恢复。
service_too_old = { -cortexkit } 太旧，不适用于当前运行的“{ -third-party-harnesses }”版本。
    .help = 请安装更新。
bus_not_reachable = 连接不上“{ -message-bus }”。聊天仍在进行，但聊天的动态可能会晚一些显示。
program_not_ready = { $program ->
        [missing] 有一个智能体程序还没有运行。它会自动重试。
       *[other] { $program } 还没有运行。它会自动重试。
    }
program_silent = { $program ->
        [missing] 有一个智能体程序在 { $chats } 个聊天中很久没有动静了。
       *[other] { $program } 在 { $chats } 个聊天中很久没有动静了。
    }
    .help = 请等待，或停止没有进展的聊天。
effort_unavailable = { $program } 无法在 { $provider } 上为 { $model } 使用 { $effort }。
    .help = 请选择另一个思考强度。
events_not_kept = 有关聊天的一些动态未能记录，因此列表中的内容可能不是最新的。
    .help = 请打开聊天，查看实际情况。
cleanup_waits = { $program ->
        [missing] 已删除聊天在某个智能体程序中的副本还没有移除。系统会自动再次尝试移除这些副本。
       *[other] 已删除聊天在 { $program } 中的副本还没有移除。系统会自动再次尝试移除这些副本。
    }
usage_records_closed = 目前无法记录智能体程序的回复花了多少钱，因此“{ -spending-tracker }”显示的金额可能偏少。
    .help = 请检查磁盘是否已满。
usage_reports_wait = 有关你账户的报告正在等待“{ -ai-model-routing }”。它们稍后会自动发送。
restored_chats_unread = { $chats ->
        [missing] 备份中的一些聊天无法读取，因此你不能在其中写消息。
       *[other] 备份中有 { $chats } 个聊天无法读取，因此你不能在其中写消息。
    }
    .help = 请从备份中再恢复一次。
moved_chats_differ = { $chats ->
        [missing] 一些迁移的聊天到达后与发送时不同，因此保持关闭。
       *[other] 有 { $chats } 个迁移的聊天到达后与发送时不同，因此保持关闭。
    }
    .help = 它们在原来的地方仍然完整。请重新迁移。
backup_waits = { $since ->
        [missing] { $chats ->
                [missing] 一些聊天已有一个多小时没有备份。系统会自动再次尝试备份。
               *[other] 有 { $chats } 个聊天已有一个多小时没有备份。系统会自动再次尝试备份。
            }
       *[other] { $chats ->
                [missing] 一些聊天自 { $since } 起没有备份。系统会自动再次尝试备份。
               *[other] 有 { $chats } 个聊天自 { $since } 起没有备份。系统会自动再次尝试备份。
            }
    }
login_part_failed = { $company ->
        [missing] { $program } 未能登录。
       *[other] { $program } 未能登录 { $company }。
    }
    .help = 请检查你的登录，然后重试。
extension_not_loaded = { $program ->
        [missing] { -cortexkit } 的一个部分未能加载到某个智能体程序中。
       *[other] { -cortexkit } 的一个部分未能加载到 { $program } 中。
    }
    .help = 请安装更新。如果一直这样，请让 { -cortexkit } 自行检查。
steps_refused = { $chats ->
        [missing] 一些聊天连续几次都没能进行下去。
       *[other] 有 { $chats } 个聊天连续几次都没能进行下去。
    }
    .help = 请打开聊天查看，里面写有原因。

program_missing = { $program } 没有安装。
    .help = 请安装它，以便在聊天中使用。
program_missing_for_plan = { $provider ->
        [missing] 你的订阅只能配合 { $program } 使用，但它没有安装。
       *[other] 你的 { $provider } 订阅只能配合 { $program } 使用，但它没有安装。
    }
    .help = 请安装 { $program }。
program_missing_for_chats = 你有使用 { $program } 的聊天，但它没有安装，因此这些聊天无法继续。
    .help = 请安装 { $program }。
pi_from_npm_needed = Pi 需要你自己安装。{ -cortexkit } 无法代劳。
    .help = 请安装它，然后重试。
program_too_old = { $needed ->
        [missing] { $program } 太旧，无法配合 { -cortexkit } 使用。
       *[other] { $program } 太旧，无法配合 { -cortexkit } 使用。需要 { $needed } 或更新的版本。
    }
    .help = 请更新 { $program }。
program_has_fault = { $program } { $version } 有一个已知的问题，因此没有使用它。
    .help = 请安装 { $program } 的其他版本。
program_does_not_start = { $program } 已安装，但无法启动。
    .help = 请重新安装它。
program_incomplete = { $program } 的文件缺失或被改动过。
    .help = 请重新安装它。
program_switched_off = { $program } 已关闭。
    .help = 请开启它，以便在聊天中使用。
program_not_for_system = { $program } 没有适用于这种电脑的版本。
program_not_offered = { -cortexkit } 没有可以安装的、经过测试的 { $program } 版本。
    .help = 请稍后重试，或自己安装 { $program }。
company_forbids = { -cortexkit } 要运行 { $program }，但你公司的规定不允许其中所需的操作。
    .help = 请询问管理电脑的人。
machine_settings_in_way = 没有启动 { $program }，因为适用于整台电脑的设置会改变它的运行方式：{ $file }。
    .help = 请把这个文件移到别处，或询问管理电脑的人。
download_failed = 未能下载 { $program }。
    .help = { $computer ->
        [here] 请检查这台电脑的网络连接，然后重试。
        [unnamed] 请检查那台电脑的网络连接，然后重试。
       *[other] 请检查 { $computer } 的网络连接，然后重试。
    }
download_damaged = 为 { $program } 下载的内容不是经过测试的文件，因此没有使用。
    .help = 请重试。在公司网络中，文件可能在途中被改动了。
install_took_too_long = 安装 { $program } 用时太长，已停止。
    .help = 请关闭其他程序，然后重试。
install_already_running = { $program } 已在安装或移除中。
    .help = 请等待完成。
install_folder_unsafe = 其他人可以写入存放已安装程序的文件夹，因此 { -cortexkit } 不使用它：{ $folder }。
    .help = 请只保留你自己对它的写入权限。
install_records_damaged = 已安装智能体程序的记录已损坏。
    .help = 请重新安装这些程序。你的聊天会保留。
program_in_use = 还不能移除 { $program }，因为有聊天正在使用它。
    .help = 请等这些聊天完成，或将它们停止。
version_list_old = 经过测试的智能体程序列表已在 { DAY($since) } 过期，未能获取更新的列表。
    .help = 请检查网络连接，然后重试。
version_list_missing = 还未能获取经过测试的智能体程序列表。
    .help = 请检查网络连接，然后重试。
version_list_damaged = 经过测试的智能体程序列表不可信，因此不会从中安装任何程序。
    .help = 请稍后重试。
clock_wrong = { $computer ->
        [here] 这台电脑的时钟似乎不准。它显示的是 { $shown }。
        [unnamed] 那台电脑的时钟似乎不准。它显示的是 { $shown }。
       *[other] { $computer } 的时钟似乎不准。它显示的是 { $shown }。
    }
    .help = 请设置正确的日期和时间。
newer_cortexkit_needed = { $program ->
        [missing] 这需要更新版本的 { -cortexkit }。
       *[other] { $program } 需要更新版本的 { -cortexkit }。
    }
    .help = 请安装更新。
installation_damaged = “{ -third-party-harnesses }”的一个部分缺失或被改动过。
    .help = 请重新安装它。你的聊天会保留。
others_can_read = { $computer ->
        [here] 使用这台电脑的其他人可以读取你的聊天：{ $folder }。
        [unnamed] 使用那台电脑的其他人可以读取你的聊天：{ $folder }。
       *[other] 使用 { $computer } 的其他人可以读取你的聊天：{ $folder }。
    }
    .help = 请只保留你自己对这个文件夹的读取权限。
