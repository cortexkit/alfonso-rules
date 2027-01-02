account_deleted = 这个 CortexKit 账户已不存在。
account_deletion_pending = 这个账户正在等待删除。
    .help = 继续之前，请先查看删除请求。
account_key_mismatch = { $computer ->
        [here] 这台电脑不认识该账户的签名密钥。
        [unnamed] 那台电脑不认识该账户的签名密钥。
       *[other] { $computer } 不认识该账户的签名密钥。
    }
    .help = { $computer ->
        [here] 这种情况绝不会自行发生。请不要在这台电脑上登录，并前往 cortexkit.io/support 寻求帮助。
        [unnamed] 这种情况绝不会自行发生。请不要在那台电脑上登录，并前往 cortexkit.io/support 寻求帮助。
       *[other] 这种情况绝不会自行发生。请不要在 { $computer } 上登录，并前往 cortexkit.io/support 寻求帮助。
    }
account_key_unproven = { $computer ->
        [here] 这台电脑无法确认收到的回应是否真的来自 CortexKit。
        [unnamed] 那台电脑无法确认收到的回应是否真的来自 CortexKit。
       *[other] { $computer } 无法确认收到的回应是否真的来自 CortexKit。
    }
    .help = 请重试。公司网络可能会造成这种情况。如果再次出现，请换一个网络。
account_mismatch = 这次登录与预期的账户不符。
    .help = 请检查账户，然后重新登录。
address_has_account = 这个邮箱地址已有 CortexKit 账户。
    .help = 请使用你以前的登录方式。
already_waiting = { $computer ->
        [here] 这台电脑还有另一个请求没有处理完。
        [unnamed] 那台电脑还有另一个请求没有处理完。
       *[other] { $computer } 还有另一个请求没有处理完。
    }
    .help = 请先查看那个请求，再发起新的请求。
binding_pending = 与 GitHub 的连接仍在确认中。
    .help = 请稍后重试。
connected_devices_refused = { $computer ->
        [here] “{ -connected-devices }”拒绝添加这台电脑。
        [unnamed] “{ -connected-devices }”拒绝添加那台电脑。
       *[other] “{ -connected-devices }”拒绝添加 { $computer }。
    }
    .help = { $computer ->
        [here] 请在终端中重新登录，以查看原因。
        [unnamed] 请在那台电脑的终端中重新登录，以查看原因。
       *[other] 请在 { $computer } 的终端中重新登录，以查看原因。
    }
connected_devices_unavailable = “{ -connected-devices }”尚未就绪，或没有回应。
    .help = 请稍等片刻，再检查一次连接。如果一直这样，请让 CortexKit 自行检查。
credential_limit = 这个账户的 GitHub 连接数已达到上限。
    .help = 请看看哪些连接你还在使用。
enroll_limit = 无法再连接更多电脑或手机了。
    .help = 请移除一台不再使用的电脑或手机，然后重新登录。
enrollment_cancelled = { $computer ->
        [here] 添加这台电脑的请求没有获得批准就结束了。
        [unnamed] 添加那台电脑的请求没有获得批准就结束了。
       *[other] 添加 { $computer } 的请求没有获得批准就结束了。
    }
    .help = 请重新登录，以发起新的请求。
enrollment_cancelled_wait = { $computer ->
        [here] 添加这台电脑的请求没有获得批准就结束了。
        [unnamed] 添加那台电脑的请求没有获得批准就结束了。
       *[other] 添加 { $computer } 的请求没有获得批准就结束了。
    }
    .help = 请在请求结束满 24 小时后重新登录。
enrollment_cooldown = 之前的一个请求已被取消或拒绝。
    .help = 请等一段时间，再请求加入账户。
enrollment_missing = { $computer ->
        [here] 账户中已没有这台电脑的请求。
        [unnamed] 账户中已没有那台电脑的请求。
       *[other] 账户中已没有 { $computer } 的请求。
    }
    .help = 请重新登录，以发起新的请求。
github_not_linked = 你的 CortexKit 账户没有关联 GitHub。
    .help = 请先将 GitHub 关联到你的账户。
github_unavailable = GitHub 目前不可用。
    .help = 请稍后重试。
installation_not_authorized = 你的 GitHub 账户无权管理这个组织。
    .help = 请让组织的所有者来连接。
invalid_machine_name = { $computer ->
        [here] 这台电脑的名称不能用于你的账户。
        [unnamed] 那台电脑的名称不能用于你的账户。
       *[other] { $computer } 的名称不能用于你的账户。
    }
    .help = 请在系统设置中更改电脑名称，然后重新登录。
key_limit = 你的 CortexKit 账户无法再添加更多电脑了。
    .help = 请从账户中移除一台不再使用的电脑，然后重新登录。
key_retired = { $computer ->
        [here] 账户不再接受这台电脑的旧密钥。
        [unnamed] 账户不再接受那台电脑的旧密钥。
       *[other] 账户不再接受 { $computer } 的旧密钥。
    }
    .help = 电脑可能已从账户中移除，或账户已被重置。请重新登录，以获取新密钥。
missing_machine_name = { $computer ->
        [here] 这台电脑没有名称。
        [unnamed] 那台电脑的系统设置中没有电脑名称。
       *[other] { $computer } 的系统设置中没有电脑名称。
    }
    .help = 请在系统设置中为电脑设置名称，然后重新登录。
nothing_to_resume = 没有可以继续的已保存请求。
    .help = 请从头开始登录。
pair_reply_unconfirmed = { $computer ->
        [here] 添加这台电脑的请求可能已经成功。
        [unnamed] 添加那台电脑的请求可能已经成功。
       *[other] 添加 { $computer } 的请求可能已经成功。
    }
    .help = 请继续已保存的请求，看看结果如何。
pair_request_held = { $computer ->
        [here] 你添加这台电脑的请求已保存，但暂时还无法完成。
        [unnamed] 你添加那台电脑的请求已保存，但暂时还无法完成。
       *[other] 你添加 { $computer } 的请求已保存，但暂时还无法完成。
    }
    .help = 继续之前，请先查看这个请求。它可能已经成功。
rate_limited = 账户服务收到的请求过多。
    .help = 请稍等一会儿再继续。
shared_permissions_declined = { $computer ->
        [here] 这台电脑没有连接到你的账户，因为没有人确认要保留电脑上的聊天、项目、已保存的密钥和权限。
        [unnamed] 那台电脑没有连接到你的账户，因为没有人确认要保留电脑上的聊天、项目、已保存的密钥和权限。
       *[other] { $computer } 没有连接到你的账户，因为没有人确认要保留电脑上的聊天、项目、已保存的密钥和权限。
    }
    .help = 没有删除任何内容。如要将电脑添加到账户，请重新登录。
signin_context_required = 这次登录距今太久，或不能用来添加电脑。
    .help = 请重新登录。
too_many_waiting = 等待加入你账户的设备太多。
    .help = 请在你的另一台电脑上批准或取消一个等待中的请求。
unsupported_method = { $computer ->
        [here] 这种登录方式无法添加这台电脑。
        [unnamed] 这种登录方式无法添加那台电脑。
       *[other] 这种登录方式无法添加 { $computer }。
    }
    .help = 请试试与你的账户关联的其他登录方式。
vault_key_gone = { $computer ->
        [here] 保险库中已没有这台电脑的账户密钥。
        [unnamed] 保险库中已没有那台电脑的账户密钥。
       *[other] 保险库中已没有 { $computer } 的账户密钥。
    }
    .help = 请重新登录。
