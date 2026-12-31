pkg_a_file = 一个文件

pkg_a_permission = 一项权限

pkg_access_erases = 更新后，这项自动化首次运行时会清除它已保存的数据。

pkg_access_no_more = 没有新增访问权限。

pkg_access_unchecked = 无法确认这个版本的访问权限有哪些变化。

pkg_action_unavailable = 在这个版本中不可用。

pkg_action_unnamed = 一项操作

pkg_actions_changed = 插件操作的更改

pkg_after = 更改后

pkg_also_destinations = 用来确定接收方的字段变了。

pkg_also_inputs = 输入要求有更改。

pkg_also_other = 其他详细信息有更改。

pkg_also_preview = 批准前的预览有更改。

pkg_also_risk_source = 提供风险评级的一方变了。

pkg_also_wording = 请求批准时的措辞有更改。

pkg_and_more = 还有 { NUMBER($count) } 项

pkg_approve_before_all = 你可以在连接之前先批准。每个服务连接后就会开始工作。

pkg_asks_first = 每次都先询问

pkg_asks_not = 不会先询问

pkg_asks_once_more = { $computer ->
    [unnamed] 部分软件包并非来自 CortexKit，那台电脑之后还会请你再次验证身份。
   *[other] 部分软件包并非来自 CortexKit，{ $computer } 之后还会请你再次验证身份。
}

pkg_aspect_access = 访问权限

pkg_aspect_checks = 检查项目

pkg_aspect_files = 文件

pkg_aspect_package = 软件包

pkg_aspect_publisher = 发布者

pkg_aspect_signins = 登录

pkg_aspect_skills = 附带的技能

pkg_aspect_version = 版本

pkg_aspect_warnings = 警告

pkg_aspect_words = 名称和简介

pkg_before = 更改前

pkg_blocked = 已阻止

pkg_can_change = 可以更改

pkg_can_read = 可以读取

pkg_cancel = 取消

pkg_cant_compare = 无法在{ WORDS($device, -this-device) }上逐行比较这两个版本。

pkg_change_added = 新增

pkg_change_changed = 已更改

pkg_change_other = 其他更改

pkg_change_removed = 已移除

pkg_changes = 更新内容

pkg_check_again = 重新检查

pkg_check_status = 检查状态

pkg_checking_status = 正在检查状态…

pkg_checksum = 校验值

pkg_choice_unnamed = 一个选项

pkg_choices_heading = 选项

pkg_close = 关闭

pkg_compare_cut = 比较不完整。只显示了部分文件更改。

pkg_compare_title = 比较文件

pkg_connect_heading = 连接所需的服务

pkg_connection_goes = { $service ->
    [missing] 这个版本会移除这个连接。你的登录及其权限会保留。
   *[other] 这个版本会移除这个连接。你的 { $service } 登录及其权限会保留。
}

pkg_connection_removed_title = 移除的连接

pkg_details = 详细信息

pkg_done_approval = 批准已保存。

pkg_earlier_missing = 可能缺少更早的更改。

pkg_end_not_known = 不清楚这份审核何时过期。

pkg_explanation = 说明

pkg_fail_compare = 无法比较这两个版本。

pkg_fail_source = 无法加载这个版本的源代码。

pkg_failure_no_answer = { $computer ->
    [unnamed] 无法在那台电脑上检查。
   *[other] 无法在 { $computer } 上检查。
}

pkg_failure_old = { $computer ->
    [unnamed] 那台电脑发来的审核内容不是最新的。请重新检查。
   *[other] { $computer } 发来的审核内容不是最新的。请重新检查。
}

pkg_file_changes = 文件更改

pkg_file_mismatch = 这个文件与审核内容不符。请重新检查软件包。

pkg_flow_allow_first = 请先允许上面列出的新增访问权限。

pkg_flow_allow_more = 允许“{ $flow }”获得更多访问权限

pkg_flow_can_more = 这次更新后，“{ $flow }”可以做更多事情

pkg_flow_erases = 这次更新会删除这项自动化已保存的数据。请在电脑上的 Alfonso 中批准。

pkg_flow_not_compared = { $computer ->
    [unnamed] 那台电脑无法比较更新前后这项自动化能做的事。请在电脑上的 Alfonso 中批准。
   *[other] { $computer } 无法比较更新前后这项自动化能做的事。请在电脑上的 Alfonso 中批准。
}

pkg_for_proposal = 这份审核对应的是一项提议。

pkg_grows_change_data = 现在可以通过 { $operation } 更改数据

pkg_grows_claims = 请求将 { $kind } 归属于 { $fonso }。“智能体协调”不会对此采取任何操作。

pkg_grows_claims_audience = 请求将 { $kind } 归属于它所面向的 Fonso。“智能体协调”不会对此采取任何操作。

pkg_grows_claims_self = 请求将 { $kind } 归属于运行这个自动化的 Fonso。“智能体协调”不会对此采取任何操作。

pkg_grows_event = 可以在 { $source } 报告事件时启动。

pkg_grows_folder = 可以访问另一个文件夹：{ $folder }

pkg_grows_folder_wider = 对这个文件夹有更多访问权限：{ $folder }

pkg_grows_folder_write = 现在可以写入这个文件夹：{ $folder }

pkg_grows_mentions = 可以在 { $room } 中提及更多 Fonso。

pkg_grows_operation = 可以使用一项新操作：{ $operation }

pkg_grows_private_provider = 可以将私密内容发送给另一个模型提供商：{ $provider }

pkg_grows_site = 可以连接另一个网站：{ $site }

pkg_grows_site_method = 现在可以对 { $site } 使用 { $method }

pkg_grows_spend_with = 可以通过 { $operation } 调用模型并产生费用

pkg_grows_use_on_behalf = 可以代表另一个 Fonso 执行 { $operation }。

pkg_incomplete_title = 有些软件包无法检查。

pkg_keeps_access = 现在可以使用这个插件的 Fonso，更新后仍可使用。

pkg_limited_inputs = 这个插件会设定或限制部分输入内容。

pkg_line_no_answer = { $computer ->
    [unnamed] 那台电脑没有响应。
   *[other] { $computer } 没有响应。
}

pkg_loaded = { $here }，共 { $total }

pkg_loading_compare = 正在比较文件…

pkg_loading_source = 正在加载源代码…

pkg_loses_plugin = Fonso 将无法再通过这个插件访问这项服务。

pkg_mark_kept = 保留

pkg_mark_new = 新增

pkg_mark_removed = 已移除

pkg_more_aud_agent = 可以面向另一个 Fonso。

pkg_more_aud_global = 可以面向所有工作区的 Fonso。

pkg_more_aud_ws = 可以面向另一个工作区里的 Fonso。

pkg_more_break = 可以在 { $fonso } 的安静时段唤醒它。

pkg_more_break_audience = 可以在安静时段唤醒它所面向的 Fonso。

pkg_more_break_self = 可以在安静时段唤醒运行这个自动化的 Fonso。

pkg_more_cap_removed = 一项模型支出限额已移除。

pkg_more_cap_run = 每次运行可用于调用模型的金额增加了。

pkg_more_cap_usd = 可用于调用模型的金额增加了。

pkg_more_cap_window = 可以更早再次按同样的额度支出。

pkg_more_digest_piggy = 可以把摘要附在另一条消息里，不必唤醒 Fonso。

pkg_more_digest_silent = 可以静默保存摘要。

pkg_more_digest_wake = 可以唤醒 Fonso，把摘要发给它。

pkg_more_facts = 可以读取有关 Fonso 的信息记录。

pkg_more_facts_target = 可以读取有关 { $fonso } 的信息记录。

pkg_more_facts_target_audience = 可以读取有关它所面向的 Fonso 的信息记录。

pkg_more_facts_target_self = 可以读取有关运行这个自动化的 Fonso 的信息记录。

pkg_more_facts_text = 可以读取信息记录中的私密文字。

pkg_more_max_targets = 现在每次运行最多可以对 { NUMBER($count) } 个 Fonso 执行操作。

pkg_more_notice_louder = 可以把提示标为需要留意。

pkg_more_notice_sink = 可以向所有者发送提示。

pkg_more_secret_added = 可以使用另一个密钥。

pkg_more_secret_changed = 可以将一个密钥用于更多类型的请求。

pkg_more_sink_digest = 可以多向一个接收方发送摘要。

pkg_more_sink_room = 可以在另一个聊天室中发布消息。

pkg_more_sink_wait = 可以结束看板上条目的等待状态。

pkg_more_spend_money = 可以调用模型并产生费用。

pkg_more_target_board = 可以对更多看板执行操作。

pkg_more_target_board_read = 可以读取更多看板。

pkg_more_target_status = 可以查看更多 Fonso 的状态。

pkg_more_template_body = 自动化模板有更改。

pkg_more_template_params = 模板设置有更改。

pkg_needs_newer_app = 请更新{ WORDS($device, -this-device) }上的 Alfonso，以查看这项审核。

pkg_needs_permission_again = 更新后，Fonso 需要重新获得权限才能使用这个插件。

pkg_never_arrived = { $computer ->
    [unnamed] 那台电脑上没有这次请求的记录。请先重新检查，再安装。
   *[other] { $computer } 上没有这次请求的记录。请先重新检查，再安装。
}

pkg_new_in = { $version } 版更新内容

pkg_no_computer = { WORDS($device, -this-device) }不知道涉及的是哪台电脑，因此无法在这里安装。

pkg_no_connection = 不会添加服务连接。

pkg_no_diff_lines = 这里不显示有更改的行。请在电脑上比较。

pkg_no_notes = 暂无版本说明。

pkg_no_notes_compare = 暂无版本说明。请在“详细信息”中比较文件。

pkg_no_yes_hidden = 审核中有肉眼看不见的字符，已标出。

pkg_no_yes_incomplete = { $count ->
   *[other] { $computer ->
        [unnamed] 那台电脑没能检查全部内容：缺少 { NUMBER($count) } 个软件包。
       *[other] { $computer } 没能检查全部内容：缺少 { NUMBER($count) } 个软件包。
    }
}

pkg_no_yes_not_clear = 审核中的部分内容前后不符，因此无法在这里批准。请重新检查。

pkg_no_yes_update_app = 审核中有这个版本的 Alfonso 无法显示的内容。请更新 Alfonso，然后重新检查。

pkg_not_accepted = { $computer ->
    [unnamed] 要能批准那台电脑上的请求，还需先设置{ WORDS($device, -this-device) }。
   *[other] 要能批准 { $computer } 上的请求，还需先设置{ WORDS($device, -this-device) }。
}

pkg_not_sent_over = 未发送：这份审核已不再有效。没有安装任何内容。

pkg_not_sent_stored = 未发送：{ WORDS($device, -this-device) }没能先把请求记录下来。没有安装任何内容。

pkg_not_sent_way = { $computer ->
    [unnamed] 未发送：无法连接那台电脑。没有安装任何内容。
   *[other] 未发送：无法连接 { $computer }。没有安装任何内容。
}

pkg_nothing_installed = 没有安装任何内容。

pkg_nothing_value = 无

pkg_only_on = { $computer ->
    [unnamed] 仅在那台电脑上
   *[other] 仅在 { $computer } 上
}

pkg_outside_publisher = { $count ->
    [1] 这个软件包来自外部发布者。
   *[other] 这些软件包来自外部发布者。
}

pkg_overview = 概览

pkg_package_of = { $package } { $version }

pkg_package_version = { $package } · { $version }

pkg_parent = 上级软件包：{ $parent }

pkg_part_of_request = 属于一个请求

pkg_permissions_changed = 在此期间，权限有更改。没有安装任何内容。

pkg_permissions_count = { $count ->
   *[other] { NUMBER($count) } 项权限
}

pkg_permissions_size = 占用 { $size }

pkg_permissions_too_many = 共 { NUMBER($count) } 项权限，但一次批准最多只能签署 { NUMBER($most) } 项。

pkg_persona_note = 会安装到你的电脑上。聘用 Fonso 需另行操作。

pkg_pick_at_least_in = 请在“{ $heading }”中选择至少 { NUMBER($count) } 项

pkg_pick_between_in = 请在“{ $heading }”中选择 { NUMBER($low) } 到 { NUMBER($high) } 项

pkg_pick_exactly_in = 请在“{ $heading }”中选择 { NUMBER($count) } 项

pkg_pick_none_in = 不要在“{ $heading }”中选择任何项

pkg_pick_one_or_two_in = 请在“{ $heading }”中选择 1 或 2 项

pkg_pick_up_to_in = 请在“{ $heading }”中选择最多 { NUMBER($count) } 项

pkg_reads_fact = 读取

pkg_refusal_applying = 针对这份审核的另一个请求仍在处理中。

pkg_refusal_changed = 审核内容已更改。请重新检查软件包。

pkg_refusal_held = 这个软件包必须保持当前版本，因为另一个已安装的软件包需要它。请先在电脑上更改另一个软件包。

pkg_refusal_key = 这个请求之前已经发送过。如要继续，请重新检查。

pkg_refusal_mod_broken = “{ $service }”返回的内容无法使用。

pkg_refusal_mod_broken_unknown = 有一项服务返回的内容无法使用。

pkg_refusal_mod_refused = “{ $service }”没有接受这些软件包。

pkg_refusal_mod_refused_unknown = 有一项服务没有接受这些软件包。

pkg_refusal_mod_silent = 检查这个软件包时，“{ $service }”没有响应。

pkg_refusal_mod_silent_unknown = 检查这个软件包时，有一项服务没有响应。

pkg_refusal_nobody = 电脑目前无法验证你的身份。

pkg_refusal_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device) }无权在那台电脑上执行此操作。
   *[other] { WORDS($device, -this-device) }无权在 { $computer } 上执行此操作。
}

pkg_refusal_not_needed = { $computer ->
    [unnamed] 这个版本在那台电脑上已不再需要批准。
   *[other] 这个版本在 { $computer } 上已不再需要批准。
}

pkg_refusal_not_there = 电脑上已没有这份审核。请重新检查。

pkg_refusal_over = 审核已过期。请重新检查软件包。

pkg_refusal_permissions = 在此期间，所勾选的权限有更改。

pkg_refusal_too_large = 审核内容过多。请少选几个软件包。

pkg_refusal_wrong_choice = 所选内容不在电脑提供的选项中。请检查你的选择。

pkg_refused_request = 这个请求被拒绝了。

pkg_reply_missing = 还没收到响应。请先检查状态，再试一次。

pkg_requested_by = 由 { $fonso } 请求

pkg_requested_by_unknown = 由一个 Fonso 请求

pkg_returns_keys = 已阻止，因为它能返回登录凭据，例如密码或密钥。

pkg_review_mismatch = 审核内容与所选的软件包版本不符。

pkg_review_replaced = 审核内容已更改。请先查看新的列表，再重新决定。

pkg_review_unreadable = 无法检查。应用无法识别电脑返回的审核信息。

pkg_risk_destructive = 破坏性操作

pkg_risk_other = 风险未知

pkg_risk_read = 读取

pkg_risk_write = 更改

pkg_runs = 触发条件

pkg_saved_no_hire = 没有聘用任何 Fonso。

pkg_saved_version = 已为你的电脑选定版本 { $version }。

pkg_saving_approval = 正在记录批准结果…

pkg_saving_selection = 正在保存选择…

pkg_scopes_asked = 请求的登录权限

pkg_scopes_changed = 登录权限的更改

pkg_scopes_fewer = { $service ->
    [missing] 这个插件请求的访问权限减少了。这次更新不会撤销你账户中的权限。
   *[other] 这个插件请求的访问权限减少了。这次更新不会撤销你的 { $service } 账户中的权限。
}

pkg_scopes_new = { $count ->
   *[other] 更新插件并不会授予它新的权限。
}

pkg_scopes_note = 这是插件请求的权限。仅安装插件，不会授予这些权限。

pkg_scopes_same = 这个插件请求的权限与之前相同。

pkg_scopes_untouched = { $service ->
    [missing] 这次更新不会授予或撤销你账户中的权限。
   *[other] 这次更新不会授予或撤销你的 { $service } 账户中的权限。
}

pkg_sends_email = 会发送邮件。需要选择“发送一次”，或有相符的邮件规则。

pkg_service_label = 服务连接

pkg_signin_fallback = 一个登录

pkg_signin_label = 登录方式

pkg_signin_method_changed = 登录方式有更改。

pkg_source_title = 源代码

pkg_state_checking = 正在检查软件包及其要求…

pkg_status_there = 已安装

pkg_status_will_go = 将移除

pkg_status_will_install = 将安装

pkg_status_will_update = 将更新

pkg_target_email = 邮箱地址

pkg_target_other = 其他目标

pkg_target_web = 网站

pkg_targets = { $count ->
   *[other] 目标：{ $targets }
}

pkg_ticks_too_large = 勾选的权限过多，超出了大小上限。请减少勾选。

pkg_title_approval = 审核批准请求

pkg_title_install = 审核安装内容

pkg_title_update = 审核更新

pkg_tools_from_server = 工具列表由服务器提供。

pkg_tools_label = 工具

pkg_tools_other = 不清楚它的工具来自哪里。

pkg_tools_reviewed_label = 已审核

pkg_unchecked = 无法检查 { $package }。

pkg_unchecked_dependency = { $package } 依赖的一个软件包无法检查，因此没有检查 { $package }。

pkg_unchecked_no_answer = 向“{ $service }”查询 { $package } 时没有收到响应。请稍后重新审核。

pkg_unchecked_no_role = { $computer ->
    [unnamed] 那台电脑上没有服务能提供 { $package } 所需的功能。
   *[other] { $computer } 上没有服务能提供 { $package } 所需的功能。
}

pkg_unchecked_no_service = { $computer ->
    [unnamed] 那台电脑上没有可以运行 { $package } 的服务。
   *[other] { $computer } 上没有可以运行 { $package } 的服务。
}

pkg_unchecked_off = { $computer ->
    [unnamed] “{ $service }”在那台电脑上已关闭，因此无法检查 { $package }。
   *[other] “{ $service }”在 { $computer } 上已关闭，因此无法检查 { $package }。
}

pkg_unchecked_on = { $computer ->
    [unnamed] 无法在那台电脑上检查 { $package }。
   *[other] 无法在 { $computer } 上检查 { $package }。
}

pkg_unchecked_too_old = { $computer ->
    [unnamed] 那台电脑上的“{ $service }”版本太旧，无法检查 { $package }。请更新“{ $service }”，然后重新审核。
   *[other] { $computer } 上的“{ $service }”版本太旧，无法检查 { $package }。请更新“{ $service }”，然后重新审核。
}

pkg_url_label = 网址

pkg_usage_not_reported = 未说明使用情况。

pkg_used_by = 使用者

pkg_used_by_fonsos = { $count ->
   *[other] 使用者：{ NUMBER($count) } 个 Fonso
}

pkg_used_by_nobody = 没有 Fonso 使用

pkg_detach_auto = 自动
pkg_detach_other = 其他

pkg_uses_unlisted = { $count ->
   *[other] 还有 { NUMBER($count) } 处使用未列出。
}

pkg_verify_incomplete = 身份验证没有完成。

pkg_version_change = 版本 { $before } → { $after }

pkg_what_changed = 更改内容

pkg_whats_new = 更新内容

pkg_writes_fact = 写入

pkg_written_by = 由 { $publisher } 撰写

pkg_written_by_publisher = 由其发布者撰写

pkg_wrong_contradicts = 审核中有两处内容互相矛盾。

pkg_wrong_hidden = 其中有肉眼看不见的字符。

pkg_wrong_newer = 其中有些内容需要更新版本的 Alfonso 才能显示。

pkg_wrong_unreadable = 审核中的部分内容无法读取。

pkg_yes_approve = { $check_by ->
    [icon] { $computer ->
        [unnamed] 批准那台电脑使用
       *[other] 批准 { $computer } 使用
    }
    [then_verify] { $computer ->
        [unnamed] 批准那台电脑使用，随后请验证身份
       *[other] 批准 { $computer } 使用，随后请验证身份
    }
   *[other] { $computer ->
        [unnamed] 批准那台电脑使用，{ WORDS($check_by, -check-method) }
       *[other] 批准 { $computer } 使用，{ WORDS($check_by, -check-method) }
    }
}

pkg_yes_install = { $check_by ->
    [icon] 安装
    [then_verify] 安装，随后请验证身份
   *[other] 安装，{ WORDS($check_by, -check-method) }
}

pkg_yes_update = { $check_by ->
    [icon] 更新
    [then_verify] 更新，随后请验证身份
   *[other] 更新，{ WORDS($check_by, -check-method) }
}

pkg_you_can_close = 现在可以关闭此页面。
