access_add = 添加插件“{ $name }”吗？
access_asked_name = 它请求使用的名称是“{ $name }”。
access_can = 它将能够：
access_give = 给插件“{ $name }”更多访问权限吗？
access_give_part = { $module ->
    [aft] 给“{ -agent-foundational-toolkit }”更多访问权限吗？
    [astrocyte] 给“{ -spending-tracker }”更多访问权限吗？
    [basal] 给“{ -automations }”更多访问权限吗？
    [broca] 给“{ -model-runner }”更多访问权限吗？
    [callosum] 给“{ -connected-devices }”更多访问权限吗？
    [cerebellum] 给“{ -browser-and-computer-use }”更多访问权限吗？
    [cingulate] 给“{ -approvals }”更多访问权限吗？
    [ckbus] 给“{ -message-bus }”更多访问权限吗？
    [claustrum] 给“{ -credential-vault }”更多访问权限吗？
    [colliculus] 给“{ -voice-and-media }”更多访问权限吗？
    [core] 给 { -cortexkit } 更多访问权限吗？
    [engram] 给“{ -backup-and-restore }”更多访问权限吗？
    [entorhinal] 给“{ -fonsos-and-projects }”更多访问权限吗？
    [fusiform] 给“{ -model-catalog }”更多访问权限吗？
    [inspect] 给“{ -process-inspector }”更多访问权限吗？
    [insula] 给“{ -usage-limits }”更多访问权限吗？
    [magic_context] 给“{ -context-and-memory-manager }”更多访问权限吗？
    [motor] 给“{ -remote-builds }”更多访问权限吗？
    [nats_hub] 给“{ -message-bus-hub }”更多访问权限吗？
    [nats_server] 给“{ -message-bus-server }”更多访问权限吗？
    [occipital] 给“{ -chat-views }”更多访问权限吗？
   *[other_service] 给“{ -unnamed-service }”更多访问权限吗？
    [plexus] 给“{ -service-connections }”更多访问权限吗？
    [prefrontal] 给“{ -agent-coordination }”更多访问权限吗？
    [striatum] 给“{ -ai-model-routing }”更多访问权限吗？
    [mcp] 给“{ -mcp-gateway }”更多访问权限吗？
    [synapse] 给“{ -local-ai-engine }”更多访问权限吗？
    [thalamus] 给“{ -third-party-harnesses }”更多访问权限吗？
    [wernicke] 给“{ -chat-bots }”更多访问权限吗？
}
access_give_unknown = 给“{ $name }”更多访问权限吗？
access_list_all = 查看“{ $name }”中有哪些机密信息，但不能读取内容
access_list_one = 查看“{ $name }”是否存在，但不能读取内容
access_nothing = 它没有请求访问权限。你以后可以再给它。
access_read_all = 读取“{ $name }”中所有机密信息的内容
access_read_one = 读取“{ $name }”的内容
act_allow_revoked = 一直允许，直到你撤销
another_computer = 另一台电脑
asked_from = { $home ->
    [unnamed] 请求来自另一台电脑
   *[other] 请求来自 { $home }
}
asker_not_yours = 请求者不是你的 Fonso。
check_everywhere = 在所有电脑上
code_changed = 这张卡片创建后，电脑上有了变化。请回到发起操作的地方，重新开始。
code_decided = 这个请求已经有了回答。
code_expired = 这个请求已过期。Fonso 必须重新请求。
code_grant_conflict = 有另一项权限与这项权限冲突。请在“权限”中查看。
code_home_elsewhere = 这些机密信息保存在另一台电脑上。
code_invalid = 电脑没有接受这次批准。它可能已过期，或者请求已经有了回答。
code_key_unproven = 那台电脑还没有确认{ WORDS($device, -this-device-of) }批准密钥。请稍后再试一次。
code_name_used = 另一个插件已经在使用这个名称。请换一个名称，重新开始。
code_no_keys = 那台电脑还没有{ WORDS($device, -this-device-of) }密钥。请再试一次。
code_no_pairing = 那台电脑刚才未能检查{ WORDS($device, -this-device-of) }配对状态。请再试一次。
code_no_programs = { $home ->
    [unnamed] 电脑还不接受 sudo 密码。
   *[other] { $home } 还不接受 sudo 密码。
}
code_not_found = 那台电脑上没有这个机密信息，或者不允许在{ WORDS($device, -this-device-on) }使用机密信息。
code_not_genuine = 只有 Alfonso 的正式发布版本才能批准这个请求。
code_not_understood = 电脑没有接受这个请求。这个版本的 Alfonso 可能与电脑上的版本不匹配。
code_other = 电脑拒绝了这个请求。
code_other_keys = 那台电脑上保存的不是{ WORDS($device, -this-device-of) }当前密钥。重新配对之前，{ WORDS($device, -this-device-cannot) }保存机密信息，也无法批准使用机密信息的请求。
code_remote_setup = 电脑无法判断机密信息保存在哪台电脑上。
code_replaced = 已保存的密钥已更改或移除。
code_revoking = 电脑仍在撤销其他权限。请稍后再试一次。
code_setup = 电脑还没有设置好，无法保存机密信息。
code_store = 电脑未能保存。没有任何更改。请再试一次。
code_sync_not_ready = { $home ->
    [unnamed] 电脑还没有开始与你的其他电脑共享密钥。
   *[other] { $home } 还没有开始与你的其他电脑共享密钥。
}
code_too_large = 内容太大，超出了电脑能接受的上限。
covers_fonso = 仅适用于这个 Fonso，不包括它的辅助智能体。
covers_what_asked = 仅适用于提出请求的一方。
covers_worker = 仅适用于这个辅助智能体。
covers_workers = 适用于这个 Fonso 和它的所有辅助智能体。
effect_change = 更改
effect_read = 读取
effect_send = 发送
expects_in_words = { $fonso ->
    [unnamed] Fonso 预期的结果
   *[other] { $fonso } 预期的结果
}
far_text = { $asker ->
    [worker] { $fonso ->
        [unnamed] 如果允许，一个 Fonso 的辅助智能体就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
       *[other] 如果允许，{ $fonso } 的一个辅助智能体就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    }
   *[other] { $fonso ->
        [unnamed] 如果允许，一个 Fonso 就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
       *[other] 如果允许，{ $fonso } 就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    }
    [unknown_worker] 如果允许，一个辅助智能体就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    [unknown_fonso] 如果允许，{ WORDS($device, -this-device-cannot) }识别的一个 Fonso 就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    [program_on_home] { $home ->
        [unnamed] 如果允许，电脑上的一个程序就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
       *[other] 如果允许，{ $home } 上的一个程序就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    }
    [something_on_home] { $home ->
        [unnamed] 如果允许，电脑上的未知来源就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
       *[other] 如果允许，{ $home } 上的未知来源就能一直使用“{ $secret }”，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    }
}
far_text_many = { $asker ->
    [worker] { $fonso ->
        [unnamed] 如果允许，一个 Fonso 的辅助智能体就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
       *[other] 如果允许，{ $fonso } 的一个辅助智能体就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    }
   *[other] { $fonso ->
        [unnamed] 如果允许，一个 Fonso 就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
       *[other] 如果允许，{ $fonso } 就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    }
    [unknown_worker] 如果允许，一个辅助智能体就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    [unknown_fonso] 如果允许，{ WORDS($device, -this-device-cannot) }识别的一个 Fonso 就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    [program_on_home] { $home ->
        [unnamed] 如果允许，电脑上的一个程序就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
       *[other] 如果允许，{ $home } 上的一个程序就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    }
    [something_on_home] { $home ->
        [unnamed] 如果允许，电脑上的未知来源就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
       *[other] 如果允许，{ $home } 上的未知来源就能一直使用这些机密信息，直到你撤销权限。这超出了这个请求目前的需要。你可以在“权限”中撤销这项权限。
    }
}
far_title = 一直有效，直到你撤销
here_away = { $home ->
    [unnamed] 无法连接电脑。
   *[other] 无法连接 { $home }。
}
here_confirm = { $home ->
    [unnamed] 请先在保险库所在的电脑上确认{ WORDS($device, -this-device) }。在此之前，{ WORDS($device, -this-device-cannot) }使用那台电脑上的机密信息。请在那台电脑上打开“电脑”页面，允许在{ WORDS($device, -this-device-on) }使用保险库，或运行下面的命令。
   *[other] 请先在 { $home } 上确认{ WORDS($device, -this-device) }。在此之前，{ WORDS($device, -this-device-cannot) }使用 { $home } 上的机密信息。请在 { $home } 上打开“电脑”页面，允许在{ WORDS($device, -this-device-on) }使用保险库，或运行下面的命令。
}
here_elsewhere = 这个请求涉及的电脑没有{ WORDS($device, -paired-with-this-device) }。请在电脑上回答。
here_no_finger = 要批准这个请求，请在{ WORDS($device, -device-settings) }中添加指纹或面容。在{ WORDS($device, -this-device-on) }，只有{ WORDS($device, -screen-lock) }还不够。
here_no_lock = 要批准这个请求，请先在{ WORDS($device, -this-device-on) }设定{ WORDS($device, -screen-lock) }。
here_no_phones = { $home ->
    [unnamed] 电脑上的保险库已关闭手机访问。
   *[other] { $home } 上的保险库已关闭手机访问。
}
here_no_sensor = { WORDS($device, -this-device-cannot) }批准这个请求。验证身份需要指纹或面容，但这台设备没有相应的传感器。请在另一台设备上批准。
here_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-cannot) }批准那台电脑上的请求，因为还没有为此完成设置。你仍可以拒绝。
   *[other] { WORDS($device, -this-device-cannot) }批准 { $home } 上的请求，因为还没有为此完成设置。你仍可以拒绝。
}
here_preparing = { $home ->
    [unnamed] 正在进行设置，以便在{ WORDS($device, -this-device-on) }批准来自那台电脑的请求…
   *[other] 正在进行设置，以便在{ WORDS($device, -this-device-on) }批准来自 { $home } 的请求…
}
here_refused = { WORDS($device, -this-device-cannot) }为这个保险库批准请求。请使用电脑。
holder_automation = 自动化“{ $flow }”，版本 { $version }
holder_computer = 每台电脑
holder_package = 软件包“{ $package }”
holder_project = 项目“{ $project }”中的所有成员
holder_fonso = { $workers ->
    [with_workers] { $fonso ->
        [unnamed] { WORDS($device, -this-device-cannot) }识别的一个 Fonso 及其辅助智能体
       *[other] { $fonso } 及其辅助智能体
    }
    [only] { $fonso ->
        [unnamed] 仅限{ WORDS($device, -this-device-cannot) }识别的一个 Fonso，不包括其辅助智能体
       *[other] 仅限 { $fonso } 本身
    }
   *[other] { $fonso ->
        [unnamed] { WORDS($device, -this-device-cannot) }识别的一个 Fonso
       *[other] { $fonso }
    }
}
how_long = 有效时长
install_runs_elsewhere = 在另一台电脑上运行
install_runs_on = { $home ->
    [unnamed] 在电脑上运行
   *[other] 在 { $home } 上运行
}
install_says_itself = 它的自我说明
install_text = 如果允许，就会安装这个版本的自动化，并授予列出的所有权限。这项自动化被卸载或版本发生变化后，这些权限就会失效。
install_title = 安装自动化“{ $flow }”吗？
install_version = 版本 { $version }
key_basic = 使用这个 token 以“{ $name }”的身份登录
key_bearer = 密钥放在 Authorization 标头中，作为 bearer token
key_header = 密钥放在“{ $name }”标头中
key_json = 密钥放在 JSON 正文的“{ $name }”处
key_place_unknown = 密钥放在这个应用无法识别的位置。
key_query = 密钥放在查询参数“{ $name }”中
lasts_day = 一天内
lasts_hour = 一小时内
lasts_hour_from_now = 你允许后的一小时内有效
lasts_installed = 直到这个版本被卸载或更换
lasts_once = 一次
lasts_revoked = 直到你撤销
lasts_until = 直到 { $time }
login_never_seen = Fonso 始终看不到密码。电脑会将密码填入登录表单。
login_pressed = Fonso 始终看不到密码。电脑会将密码填入登录表单，并按下登录按钮。
login_presses = 电脑还会按下登录按钮
neither_never_seen = Fonso 始终看不到这些机密信息。
no_contradicts = 这个请求自相矛盾，因此不能允许。请拒绝。
no_fonso = 这个请求没有说明是哪个 Fonso 在询问，因此不能允许。
no_hidden_value = 这个请求中有一个隐藏的值，{ WORDS($device, -this-device-cannot) }判断它是否会更改，因此不能在这里允许。
no_more_than_shown = 这个请求中有这个版本的 Alfonso 无法显示的内容，因此不能在这里允许。
no_needs_more = 除了你的批准，这个请求还需要其他内容，而这个版本的 Alfonso 无法向你询问。
no_newer = 这个请求需要较新版本的 Alfonso。请更新应用，或在另一台设备上回答。
no_other_computer = 这项自动化设定为在另一台电脑上运行，因此不能在这里允许。
no_other_vault = 这个请求指定的是另一台电脑的保险库，因此你只能拒绝。
no_request_over = 这个请求已过期。Fonso 必须重新请求。
no_too_many = 这需要 { $count } 个签名。请在电脑上回答。
no_unreadable = 无法在这里读取这个请求，因此不能允许。
no_words_unreadable = 无法读取这项自动化的自我说明，因此不能在这里允许。
nothing_allowed = 没有允许任何内容。{ $reason }
on_no_length = 已开启的请求没有共同的有效时长。请关闭其中一个，才能允许其他请求。
on_none = 请至少开启一个请求，才能允许。
on_not_usable = 这个请求已更改。请重新打开。
only_methods = 仅限 { $methods } 请求
open_settings = 打开设置
perm_sheet_on = 适用的电脑：{ $computers }
permission_install = 安装这项自动化吗？
permission_install_use = 安装并允许这项访问权限吗？
permission_keep = 继续保留这项权限吗？
permission_many = 允许这 { $count } 项权限吗？
permission_many_install = 安装这项自动化并允许 { $count } 项权限吗？
permission_many_keep = 继续保留这 { $count } 项权限吗？
permission_replaces = 取代以前的 { $count } 项权限
permission_use = 允许这项访问权限吗？
reach_only = { $home ->
    [unnamed] 仅在那台电脑上
   *[other] 仅在 { $home } 上
}
resource_account = 账户
resource_email = 邮件
resource_folder = 文件夹
resource_host = 主机
resource_mail_domain = 邮件域名
resource_repository = 代码仓库
resource_target = 目标
resource_website = 网站
secret_never_seen = Fonso 始终看不到这个机密信息。电脑会将它加入 Fonso 发出的请求中。
secret_sent_only = 仅发送给
secret_signs_in = 登录以下网站
secret_sudo_on = { $home ->
    [unnamed] 供电脑上的 sudo 使用
   *[other] 供 { $home } 上的 sudo 使用
}
secrets_never_seen = Fonso 始终看不到这些机密信息。电脑会将它们加入 Fonso 发出的请求中。
settings_change = 更改 CortexKit 的 { $count } 项设置

settings_changed_in_files = CortexKit 的文件中有 { $count } 项设置被更改
settings_not_yet = 在你批准之前，这些更改不会生效。
settings_on = { $home ->
    [unnamed] 电脑上的设置
   *[other] { $home } 上的设置
}
sign_settings_title = 批准这次设置更改
signed_cannot = 无法在{ WORDS($device, -this-device-on) }批准这个请求。
signed_changed = 请求已更改。没有发送任何内容。
signed_check_clock = 请检查{ WORDS($device, -this-device-of) }日期和时间。
signed_delivery_over = 发送期限已过。
signed_not_verified = 无法验证这次批准。没有更改任何内容。
signed_permission_over = 这项权限已过期。
signed_tap_not_set_up = { $home ->
    [unnamed] 无法在电脑上完成这项设置。请再试一次。
   *[other] 无法在 { $home } 上完成这项设置。请再试一次。
}
signed_vault_away = 未能及时连接保险库。没有允许任何内容。
signed_vault_not_all = 保险库没有授予这项自动化所需的全部权限，因此这项自动化未安装。
signed_vault_refused = 保险库没有允许这个请求。没有任何更改。
signed_wrong = 签名没有成功。没有发送任何内容。
subject_ability = 能力
subject_bot = 机器人
subject_connection = 连接
subject_credential = 已保存的密钥
subject_package = 软件包
subject_secret = 机密信息
thing_left_out = 不包含在内。电脑不会允许这个请求。
thing_over = 这个请求的期限已过。
undo_no = { $fonso ->
    [unnamed] Fonso 说此操作无法撤销
   *[other] { $fonso } 说此操作无法撤销
}
undo_unknown = { $fonso ->
    [unnamed] Fonso 不知道此操作能否撤销
   *[other] { $fonso } 不知道此操作能否撤销
}
undo_yes = { $fonso ->
    [unnamed] Fonso 说此操作可以撤销
   *[other] { $fonso } 说此操作可以撤销
}
unnamed_thing = 没有可以在{ WORDS($device, -this-device-on) }核对的名称。
wants_login = 使用已保存的登录信息“{ $login }”登录 { $site } 吗？
wants_login_quoted_site = 使用已保存的登录信息“{ $login }”登录“{ $site }”吗？
wants_login_several = 使用已保存的登录信息“{ $login }”登录吗？
wants_secret = { $asker ->
    [worker] { $fonso ->
        [unnamed] 一个 Fonso 的辅助智能体想使用一项机密信息
       *[other] { $fonso } 的一个辅助智能体想使用一项机密信息
    }
   *[other] { $fonso ->
        [unnamed] 一个 Fonso 想使用一项机密信息
       *[other] { $fonso } 想使用一项机密信息
    }
    [unknown_worker] 一个辅助智能体想使用一项机密信息
    [unknown_fonso] { WORDS($device, -this-device-cannot) }识别的一个 Fonso 想使用一项机密信息
    [program_on_home] { $home ->
        [unnamed] 电脑上的一个程序想使用一项机密信息
       *[other] { $home } 上的一个程序想使用一项机密信息
    }
    [something_on_home] { $home ->
        [unnamed] 电脑上的未知来源想使用一项机密信息
       *[other] { $home } 上的未知来源想使用一项机密信息
    }
}
wants_secrets = { $asker ->
    [worker] { $fonso ->
        [unnamed] 一个 Fonso 的辅助智能体想使用 { $count } 项机密信息
       *[other] { $fonso } 的一个辅助智能体想使用 { $count } 项机密信息
    }
   *[other] { $fonso ->
        [unnamed] 一个 Fonso 想使用 { $count } 项机密信息
       *[other] { $fonso } 想使用 { $count } 项机密信息
    }
    [unknown_worker] 一个辅助智能体想使用 { $count } 项机密信息
    [unknown_fonso] { WORDS($device, -this-device-cannot) }识别的一个 Fonso 想使用 { $count } 项机密信息
    [program_on_home] { $home ->
        [unnamed] 电脑上的一个程序想使用 { $count } 项机密信息
       *[other] { $home } 上的一个程序想使用 { $count } 项机密信息
    }
    [something_on_home] { $home ->
        [unnamed] 电脑上的未知来源想使用 { $count } 项机密信息
       *[other] { $home } 上的未知来源想使用 { $count } 项机密信息
    }
}
wants_ssh = { $asker ->
    [worker] { $fonso ->
        [unnamed] 一个 Fonso 的辅助智能体想登录“{ $host }”
       *[other] { $fonso } 的一个辅助智能体想登录“{ $host }”
    }
   *[other] { $fonso ->
        [unnamed] 一个 Fonso 想登录“{ $host }”
       *[other] { $fonso } 想登录“{ $host }”
    }
    [unknown_worker] 一个辅助智能体想登录“{ $host }”
    [unknown_fonso] { WORDS($device, -this-device-cannot) }识别的一个 Fonso 想登录“{ $host }”
    [program_on_home] { $home ->
        [unnamed] 电脑上的一个程序想登录“{ $host }”
       *[other] { $home } 上的一个程序想登录“{ $host }”
    }
    [something_on_home] { $home ->
        [unnamed] 电脑上的未知来源想登录“{ $host }”
       *[other] { $home } 上的未知来源想登录“{ $host }”
    }
}
wants_program = { $home ->
    [unnamed] 无法在这里确定这个请求涉及哪台电脑
   *[other] { $asker ->
        [worker] { $fonso ->
            [unnamed] 一个 Fonso 的辅助智能体想在 { $home } 上运行 { $program }
           *[other] { $fonso } 的一个辅助智能体想在 { $home } 上运行 { $program }
        }
        [unknown_worker] 一个辅助智能体想在 { $home } 上运行 { $program }
        [unknown_fonso] { WORDS($device, -this-device-cannot) }识别的一个 Fonso 想在 { $home } 上运行 { $program }
        [program_on_home] { $home } 上的一个程序想运行 { $program }
       *[other] { $fonso ->
            [unnamed] 一个 Fonso 想在 { $home } 上运行 { $program }
           *[other] { $fonso } 想在 { $home } 上运行 { $program }
        }
    }
}
program_gets_password = { $program } 会收到名为“{ $password }”的密码。CortexKit 无法检查 { $program } 如何使用这个密码。
program_path = 程序
program_file = 实际程序文件
program_arguments = 参数
program_no_arguments = 参数：无
program_computer = 电脑
wants_sudo = { $asker ->
    [worker] { $fonso ->
        [unnamed] 一个 Fonso 的辅助智能体想以管理员身份运行一条命令
       *[other] { $fonso } 的一个辅助智能体想以管理员身份运行一条命令
    }
   *[other] { $fonso ->
        [unnamed] 一个 Fonso 想以管理员身份运行一条命令
       *[other] { $fonso } 想以管理员身份运行一条命令
    }
    [unknown_worker] 一个辅助智能体想以管理员身份运行一条命令
    [unknown_fonso] { WORDS($device, -this-device-cannot) }识别的一个 Fonso 想以管理员身份运行一条命令
    [program_on_home] { $home ->
        [unnamed] 电脑上的一个程序想以管理员身份运行一条命令
       *[other] { $home } 上的一个程序想以管理员身份运行一条命令
    }
    [something_on_home] { $home ->
        [unnamed] 电脑上的未知来源想以管理员身份运行一条命令
       *[other] { $home } 上的未知来源想以管理员身份运行一条命令
    }
}
wants_sudo_as = { $asker ->
    [worker] { $fonso ->
        [unnamed] 一个 Fonso 的辅助智能体想以“{ $user }”的身份运行一条命令
       *[other] { $fonso } 的一个辅助智能体想以“{ $user }”的身份运行一条命令
    }
   *[other] { $fonso ->
        [unnamed] 一个 Fonso 想以“{ $user }”的身份运行一条命令
       *[other] { $fonso } 想以“{ $user }”的身份运行一条命令
    }
    [unknown_worker] 一个辅助智能体想以“{ $user }”的身份运行一条命令
    [unknown_fonso] { WORDS($device, -this-device-cannot) }识别的一个 Fonso 想以“{ $user }”的身份运行一条命令
    [program_on_home] { $home ->
        [unnamed] 电脑上的一个程序想以“{ $user }”的身份运行一条命令
       *[other] { $home } 上的一个程序想以“{ $user }”的身份运行一条命令
    }
    [something_on_home] { $home ->
        [unnamed] 电脑上的未知来源想以“{ $user }”的身份运行一条命令
       *[other] { $home } 上的未知来源想以“{ $user }”的身份运行一条命令
    }
}
confirm_action = { $action ->
    [use_new] { $check_by ->
        [icon] 采用新设置
       *[other] 采用新设置，{ WORDS($check_by, -check-method) }
    }
    [approve] { $check_by ->
        [icon] 批准
       *[other] 批准，{ WORDS($check_by, -check-method) }
    }
    [allow_some] { $check_by ->
        [icon] 允许 { $selected } 项（共 { $total } 项）
       *[other] 允许 { $selected } 项（共 { $total } 项），{ WORDS($check_by, -check-method) }
    }
    [allow_both] { $check_by ->
        [icon] 允许这两项
       *[other] 允许这两项，{ WORDS($check_by, -check-method) }
    }
    [allow_all] { $check_by ->
        [icon] 允许全部 { $total } 项
       *[other] 允许全部 { $total } 项，{ WORDS($check_by, -check-method) }
    }
    [allow_once] { $check_by ->
        [icon] 允许一次
       *[other] 允许一次，{ WORDS($check_by, -check-method) }
    }
   *[allow] { $check_by ->
        [icon] 允许
       *[other] 允许，{ WORDS($check_by, -check-method) }
    }
}
requester_label = { $asker ->
    [worker] { $fonso ->
        [unnamed] 一个 Fonso 的辅助智能体
       *[other] { $fonso } 的一个辅助智能体
    }
   *[other] { $fonso ->
        [unnamed] 一个 Fonso
       *[other] { $fonso }
    }
    [unknown_worker] 一个辅助智能体
    [unknown_fonso] { WORDS($device, -this-device-cannot) }识别的一个 Fonso
    [program_on_home] { $home ->
        [unnamed] 电脑上的一个程序
       *[other] { $home } 上的一个程序
    }
    [something_on_home] { $home ->
        [unnamed] 电脑上的未知来源
       *[other] { $home } 上的未知来源
    }
}
