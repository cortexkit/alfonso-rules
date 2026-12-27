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
    .help = 请撤销它，然后重新允许，尽量减少其中的内容。
permissions_expired = 给你其他电脑的 { $count } 项权限在发送之前就已过期。
    .help = 请确保那些电脑在线，并在再次询问时允许。
removals_waiting = 你在六天多以前撤销了 { $count } 项权限，但“{ $module }”还没有确认。在它确认之前，它可能仍会使用这些权限。
    .help = 请启动“{ $module }”。如果它正在运行，请重新启动它。如果你已将它卸载，就什么都不用做。
settings_unreadable = “{ -approvals }”读不出自己的设置。在此期间，日常批准也需要验证身份。
    .help = 请检查“{ -approvals }”的设置。
too_many_permissions = 权限太多，无法一次全部确认。
    .help = 请少选一些。
