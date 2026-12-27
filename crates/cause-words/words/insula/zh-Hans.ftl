account_gone = 这个账户已经不存在了。
address_not_allowed = 设置中 { $provider } 的地址无法使用。
    .help = 请更正。{ $computer ->
        [here] 这台电脑以外的地址必须以 https:// 开头。
        [unnamed] 那台电脑以外的地址必须以 https:// 开头。
       *[other] { $computer } 以外的地址必须以 https:// 开头。
    }
answer_not_understood = 当前运行的“{ -usage-limits }”版本读不懂 { $company } 的回应。
    .help = 请更新“{ -usage-limits }”。
failed_inside = “{ -usage-limits }”内部出错，因此数字可能不准确。
    .help = { -cortexkit } 会自动重新启动这个部分。
internal_fault = “{ -usage-limits }”未能读取这个账户。它会自动重试。
key_lacks_right = 这个 { $provider } 密钥没有读取限额的权限。
    .help = 请在 { $provider } 那里授予这项权限，或保存另一个密钥。
key_refused = { $company } 不接受这个密钥。
    .help = 请保存一个新密钥。
key_unreadable = 为 { $provider } 保存的密钥无法使用。可能粘贴了别的内容。
    .help = 请重新保存密钥。
kind_needed = 这个账户有多种已存的重置机会。
    .help = 请选择要使用哪一种。
local_file_unreadable = 无法读取 { $program } 的登录文件。
    .help = { $computer ->
        [here] 请在这台电脑上的 { $program } 中重新登录。
        [unnamed] 请在那台电脑上的 { $program } 中重新登录。
       *[other] 请在 { $computer } 上的 { $program } 中重新登录。
    }
local_login_ended = { $program } 中的 { $provider } 登录已失效。
    .help = { $computer ->
        [here] 请在这台电脑上的 { $program } 中重新登录。
        [unnamed] 请在那台电脑上的 { $program } 中重新登录。
       *[other] 请在 { $computer } 上的 { $program } 中重新登录。
    }
needs_owner = 这个账户无权查看 { $provider } 的账单。
    .help = 请联系组织的所有者。
no_limits = { $company } 没有给出这个账户的限额。
no_recent_reading = 近期没有来自 { $program } 的数据。
    .help = { $computer ->
        [here] 请在这台电脑上打开 { $program }。
        [unnamed] 请在那台电脑上打开 { $program }。
       *[other] 请在 { $computer } 上打开 { $program }。
    }
no_reset_left = 这个 { $provider } 账户没有任何已存的重置机会了。
not_from_here = 已存的重置机会只能在 Alfonso 中使用。
not_set_up = 没有保存 { $provider } 的登录或密钥。
old_settings_file = 旧版本留下的一个设置文件还在。它已不再使用。
    .help = 你可以删除它。
payment_method_missing = { $company } 要求先添加付款方式。
    .help = 请在 { $company } 那里添加。
person_needed = 这个工作区由多人共用。
    .help = 请选择使用谁的重置机会。
program_not_running = { $program } 没有运行，因此无法读取它的限额。
    .help = { $computer ->
        [here] 请在这台电脑上启动 { $program }。
        [unnamed] 请在那台电脑上启动 { $program }。
       *[other] 请在 { $computer } 上启动 { $program }。
    }
provider_asks_to_wait = { $until ->
        [missing] { $company } 暂时不再回应新的请求。
       *[other] { $company } 将在 { $until } 恢复回应。
    }
provider_has_a_fault = { $provider } 目前出了问题。
provider_unreachable = 目前无法连接 { $provider }。
readings_stopped = 自 { $since } 起就没有读取到限额。
    .help = 请重新启动“{ -usage-limits }”。
refused = { $company } 拒绝显示这个账户的限额。
reset_answer_missing = { $company } 没有给出明确的回应。
reset_not_on_plan = { $company } 不允许这个账户的套餐使用已存的重置机会。没有用掉任何机会。
reset_not_recorded = { $provider } 的重置机会已使用，但“{ -usage-limits }”未能记录下来。
    .help = 请先查看这个账户，再使用下一次。
reset_refused = { $company } 拒绝使用这次重置机会。
reset_used_recently = 这个账户不久前刚用过一次已存的重置机会。{ $until ->
        [missing] 请稍等一会儿再用下一次。
       *[other] 下一次可在 { $until } 使用。
    }
resets_held_back = 有一项设置无法读取，因此不会自动使用已存的重置机会。
    .help = 请更正“{ -usage-limits }”的设置。
settings_incomplete = { $setting ->
        [missing] 缺少 { $provider } 的一项设置。
       *[other] 缺少 { $provider } 的设置 { $setting }。
    }
    .help = 请补上这项设置。
sign_in_ended = { $provider } 的登录已失效。
    .help = 请重新登录。
vault_locked = “{ -credential-vault }”已锁定，因此限额缺失或不是最新的。
    .help = 请解锁。
vault_no_access = “{ -credential-vault }”不允许“{ -usage-limits }”读取任何登录。
    .help = 请查看“{ -usage-limits }”的权限。
vault_refused = “{ -credential-vault }”不提供为 { $provider } 保存的内容。
    .help = 请重新登录，或重新保存密钥。
vault_silent = “{ -credential-vault }”没有回应，因此限额缺失或不是最新的。
web_login_ended = { $provider } 的网页登录已失效。
    .help = 请在它的网站上登录，然后重新保存这个登录。
workspace_closed = 这个 { $provider } 工作区已关闭。
    .help = 请移除它的登录。
