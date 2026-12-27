account_not_enabled = 这个账户无法使用“{ -remote-builds }”。
    .help = 请用有权使用的账户登录。
account_unavailable = 账户服务未能确认你用于“{ -remote-builds }”的登录。
    .help = 请检查网络连接。“{ -remote-builds }”会继续尝试。
build_service_unavailable = 构建服务不可用，无法开始新的构建。
    .help = 请检查网络连接。“{ -remote-builds }”会继续尝试检查你的账户。这项检查不会停止已在运行的构建。
checking_sign_in = “{ -remote-builds }”正在检查你的登录。
    .help = 这项检查不会停止已在运行的构建。
clock_behind = { $computer ->
        [here] 这台电脑的时钟慢了，因此无法开始新的构建。
        [unnamed] 那台电脑的时钟慢了，因此无法开始新的构建。
       *[other] { $computer } 的时钟慢了，因此无法开始新的构建。
    }
    .help = 请校准日期和时间。
job_records_kept = 由于主文件缺失，“{ -remote-builds }”已开始一份新的构建历史记录。
    .help = 其余文件在报告所示的文件夹中。如果你需要以前的记录，请保留它们。
job_store_missing = 构建历史记录的主文件缺失。
    .help = “{ -remote-builds }”下次启动时，会把其余文件存到单独的文件夹，并开始一份新的历史记录。以前的构建不会出现在新的历史记录中。
job_store_newer = 构建历史记录由更新版本的“{ -remote-builds }”写入，这个版本打不开它。
    .help = 请更新“{ -remote-builds }”。
job_store_not_created = { $computer ->
        [here] 这台电脑上还没有可检查的构建历史记录。
        [unnamed] 那台电脑上还没有可检查的构建历史记录。
       *[other] { $computer } 上还没有可检查的构建历史记录。
    }
job_store_unreadable = “{ -remote-builds }”读不出构建历史记录，因此无法启动。
    .help = 请保留这些文件，并向支持团队发送一份诊断报告。
low_disk_space = { $computer ->
        [here] 这台电脑上只剩 { $free } 可用于构建文件。较大的上传可能会失败。
        [unnamed] 那台电脑上只剩 { $free } 可用于构建文件。较大的上传可能会失败。
       *[other] { $computer } 上只剩 { $free } 可用于构建文件。较大的上传可能会失败。
    }
    .help = 请腾出空间，直到至少有 { $minimum } 可用。
module_not_ready = “{ -remote-builds }”还没有准备好开始构建。
    .help = 请稍等片刻。如果一直这样，请重新启动“{ -remote-builds }”。
sign_in_required = 你需要登录 { -cortexkit } 才能开始构建。
    .help = 请登录，然后开始新的构建。
sign_in_unconfirmed = “{ -remote-builds }”未能确认你的登录。
    .help = 请检查网络连接，并确认你已登录 { -cortexkit }。
update_required = 构建服务器不再接受这个版本的“{ -remote-builds }”。
    .help = 请更新“{ -remote-builds }”。
vault_locked = 保险库锁定时，无法开始新的构建。
    .help = 请解锁保险库。
