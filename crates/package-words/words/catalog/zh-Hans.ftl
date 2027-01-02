quoted = “{ $text }”

beside = { $left } · { $right }

comma = { $left }、{ $right }

cat_a_fonso = 一个 Fonso

cat_a_fonso_inside = 一个 Fonso

cat_a_package = 一个软件包

cat_a_project = 一个项目

cat_action_tools = 操作类工具

cat_another_service = 另一个服务

cat_came_by_itself = 已于 { DAY($date) } 自动更新

cat_can_label = 它能做什么

cat_certified = 已验证的官方版本

cat_changes_label = 会更改

cat_check_incomplete = 上次检查更新时，没有检查到所有软件包。

cat_check_invalid = 无法验证来自一个软件包来源的更新列表。

cat_check_no_registry = 一个发布者没有设置软件包来源。

cat_check_other = 无法读取一个软件包来源。

cat_check_toomany = 一个软件包来源的版本过多，电脑无法全部检查。

cat_check_unreachable = 无法连接一个软件包来源。

cat_checking = 正在检查…

cat_checksum = 校验值

cat_chosen_unknown = 不清楚选择了哪个版本

cat_computer_by_key = 电脑 · 密钥 { $key }

cat_computer_not_yet = { $computer ->
    [unnamed] 那台电脑尚未响应。
   *[other] { $computer } 尚未响应。
}

cat_computer_partial = 部分电脑尚未返回结果。

cat_computer_refused = { $computer ->
    [unnamed] 那台电脑不向{ WORDS($device, -this-device) }提供已安装内容的信息。
   *[other] { $computer } 不向{ WORDS($device, -this-device) }提供已安装内容的信息。
}

cat_computer_silent = { $computer ->
    [unnamed] 那台电脑没有响应。
   *[other] { $computer } 没有响应。
}

cat_computer_silent_at = { $computer ->
    [unnamed] 那台电脑没有响应。显示的是 { $time } 时的情况。
   *[other] { $computer } 没有响应。显示的是 { $time } 时的情况。
}

cat_computer_stale = 部分电脑的结果仍是上次的。

cat_earlier_results = 显示的是电脑之前返回的结果。

cat_filter_abilities = 能力

cat_filter_all = 全部

cat_filter_flows = 自动化

cat_filter_memory_packs = 记忆包

cat_filter_personas = 角色设定

cat_filter_plugins = 插件

cat_filter_skills = 技能

cat_here_label = 当前状态

cat_how_by_itself = 可自动更新

cat_kind_ability = 能力

cat_kind_flow = 自动化

cat_kind_memory_pack = 记忆包

cat_kind_package = 软件包

cat_kind_persona = 角色设定

cat_kind_plugin = 插件

cat_kind_skill = 技能

cat_label_publisher = 发布者

cat_latest_version = 最新版本

cat_no_button_no_answer = 目前没有电脑响应。

cat_no_button_no_computer = 请先添加一台电脑，然后才能安装软件包。

cat_no_button_not_listed = “目录”中已没有这个软件包。

cat_no_button_not_phone = 请先更新电脑上的 CortexKit，然后才能从{ WORDS($device, -this-device) }安装。

cat_no_button_not_understood = 请更新 Alfonso，然后才能在这里安装。

cat_no_button_old = 重新读取“目录”后，才能安装这个软件包。

cat_no_button_unclear = 电脑返回的信息不完整，因此目前无法从这里安装任何内容。

cat_no_match = “目录”中没有与“{ $query }”匹配的内容。

cat_not_found = “目录”中没有“{ $name }”。

cat_no_packages = 没有可显示的软件包。

cat_not_in_use = 已安装 · 未使用

cat_not_installed = 未安装

cat_not_selected = 未选择

cat_on_computers = 在你的电脑上

cat_only_dependency = 只因其他软件包需要它才安装

cat_package_unavailable = 软件包的详细信息不可用。

cat_personal_on = { $computer ->
    [unnamed] 在那台电脑上供个人使用
   *[other] 在 { $computer } 上供个人使用
}

cat_personal_unknown = 在一台电脑上供个人使用

cat_platform_other = 其他

cat_public_partial = “目录”中的结果不完整。

cat_public_reading = 正在读取“目录”…

cat_public_stale = 无法刷新“目录”。显示的是之前的结果。

cat_public_unreachable = 目前无法连接“目录”。

cat_publisher_warning = 此软件包并非来自 CortexKit。{ $publisher } 发布了此软件包，也撰写了它的介绍。CortexKit 未审核此软件包。

cat_read_tools = 读取类工具

cat_reads_label = 仅读取

cat_reason_access = 新增访问权限需要你同意

cat_reason_choices = 需要作出选择

cat_reason_connection = 需要建立新连接

cat_reason_incomplete = 审核不完整

cat_reason_major = 主版本变更

cat_reason_person = 需要由人决定

cat_reason_publisher = 需要先批准发布者

cat_reason_removes = 会移除一个软件包

cat_reason_too_new = { $time } 之后可自动更新

cat_reason_tried = 已尝试过

cat_removal_pending = 等待移除

cat_remove_ability = 请在电脑上的 Alfonso 中移除这项能力。

cat_remove_on_computer = 请在电脑上的 Alfonso 中移除。

cat_remove_persona = 要移除这个角色设定，请先在电脑上的 Alfonso 中为 { $people } 改用其他角色设定。

cat_repository = 代码仓库

cat_review_install = 审核安装内容…

cat_review_on = { $computer ->
    [unnamed] 在那台电脑上审核…
   *[other] 在 { $computer } 上审核…
}

cat_review_update = 审核更新…

cat_role = 用途

cat_role_base = 基础记忆

cat_role_fonsos = 用于 Fonso

cat_role_other = 这个应用不了解它的用途。

cat_role_project = 用于项目

cat_row_changes = 更改操作 { NUMBER($count) } 项

cat_row_reads = 读取操作 { NUMBER($count) } 项

cat_search = 搜索“目录”

cat_section_find = 查找插件

cat_section_in_use = 使用中

cat_selected = 已选择

cat_selected_versions = 已选择：{ $version }

cat_selection_unknown = 未说明是否选用

cat_show_all = 显示全部 { NUMBER($count) } 个

cat_state_needs_approval = 需要批准

cat_state_not_available = 不可用

cat_state_not_ready = 尚未就绪

cat_state_offline = 离线

cat_state_ready = 可以使用

cat_state_unknown = 状态未知

cat_switch_access = CortexKit 发布的更新可以增加访问权限。其他发布者的更新必须先在那台电脑上获得批准，且不能增加访问权限。

cat_switch_checking = 正在检查设置…

cat_switch_elsewhere = 未更改。另一台设备先更改了这项设置。

cat_switch_not_changed = 未更改。

cat_switch_not_ready = 这项设置没有更改。电脑之间尚未建立连接，请稍后再试一次。

cat_switch_not_verified = 未更改。身份验证没有完成。

cat_switch_scope = 适用于所有电脑。更新发布 24 小时后，才可以安装。

cat_switch_title = 自动更新软件包

cat_switch_unavailable = 设置不可用

cat_switch_unconfirmed = 无法确认这项更改。

cat_there_at = 显示的是 { $time } 时的情况

cat_title = 目录

cat_tools_from_server = 工具来自它自己的服务器

cat_tools_later = 连接后会列出可用的操作。

cat_topic_ai_models = AI 模型

cat_topic_browser = 浏览器和桌面

cat_topic_calendar = 日历

cat_topic_code = 代码

cat_topic_communication = 消息和电子邮件

cat_topic_data = 数据

cat_topic_design = 设计

cat_topic_documents = 文档和文件

cat_topic_finance = 财务

cat_topic_infrastructure = 服务器和云

cat_topic_lifestyle = 日常生活

cat_topic_media = 照片、视频和音乐

cat_topic_meetings = 会议

cat_topic_observability = 监控

cat_topic_other = 其他

cat_topic_sales = 销售和营销

cat_topic_search = 搜索和研究

cat_topic_tasks = 任务和项目

cat_trouble_chosen = 在此期间，那台电脑选用的版本已变更。下次会按新的版本重试。

cat_trouble_other = 这个软件包在那台电脑上尚未就绪。电脑会自动重试。

cat_trouble_other_package = 软件包 { $package } 在那台电脑上尚未就绪。电脑会自动重试。

cat_trouble_publisher = 发布者尚未在那台电脑上获得批准。

cat_trouble_refused = “{ $service }”没有接受这个软件包。电脑会自动重试。

cat_trouble_refused_package = “{ $service }”没有接受软件包 { $package }。电脑会自动重试。

cat_trouble_refused_unknown = 一项服务没有接受这个软件包。电脑会自动重试。

cat_trouble_refused_unknown_package = 一项服务没有接受软件包 { $package }。电脑会自动重试。

cat_trouble_registry = 软件包来源没有及时响应。电脑会自动重试。

cat_trouble_silent = “{ $service }”没有回应关于这个软件包的询问。电脑会自动重试。

cat_trouble_silent_package = “{ $service }”没有回应关于软件包 { $package } 的询问。电脑会自动重试。

cat_trouble_silent_unknown = 一项服务没有回应关于这个软件包的询问。电脑会自动重试。

cat_trouble_silent_unknown_package = 一项服务没有回应关于软件包 { $package } 的询问。电脑会自动重试。

cat_trouble_unclear = “{ $service }”返回的内容无法使用。电脑会自动重试。

cat_trouble_unclear_package = “{ $service }”就软件包 { $package } 返回的内容无法使用。电脑会自动重试。

cat_trouble_unclear_unknown = 一项服务返回的内容无法使用。电脑会自动重试。

cat_trouble_unclear_unknown_package = 一项服务就软件包 { $package } 返回的内容无法使用。电脑会自动重试。

cat_turn_on_for = 为一个 Fonso 开启…

cat_turn_on_title = 为一个 Fonso 开启

cat_update_available = 有可用更新

cat_update_unknown = 不清楚是否有较新的版本

cat_update_version = 有可用更新 · { $version }

cat_use_unknown = 使用情况未知

cat_used_at_least = 使用者：至少有 { $fonso }

cat_used_at_least_fonsos = { $count ->
   *[other] 使用者：至少 { NUMBER($count) } 个 Fonso
}

cat_used_at_least_fonsos_and_projects = { $projects ->
   *[other] 使用者：至少 { NUMBER($fonsos) } 个 Fonso 和 { NUMBER($projects) } 个项目
}

cat_used_at_least_name_and_projects = { $count ->
   *[other] 使用者：至少有 { $fonso } 和 { NUMBER($count) } 个项目
}

cat_used_at_least_one_fonso_and_projects = { $count ->
   *[other] 使用者：至少 1 个 Fonso 和 { NUMBER($count) } 个项目
}

cat_used_at_least_projects = { $count ->
   *[other] 使用者：至少 { NUMBER($count) } 个项目
}

cat_used_by = 使用者：{ $fonso }

cat_used_by_fonsos = { $count ->
   *[other] 使用者：{ NUMBER($count) } 个 Fonso
}

cat_used_by_fonsos_and_projects = { $projects ->
   *[other] 使用者：{ NUMBER($fonsos) } 个 Fonso 和 { NUMBER($projects) } 个项目
}

cat_used_by_name_and_projects = { $count ->
   *[other] 使用者：{ $fonso } 和 { NUMBER($count) } 个项目
}

cat_used_by_one_fonso_and_projects = { $count ->
   *[other] 使用者：1 个 Fonso 和 { NUMBER($count) } 个项目
}

cat_used_by_projects = { $count ->
   *[other] 使用者：{ NUMBER($count) } 个项目
}

cat_version_label = 版本 { $version }

cat_version_published = { $version }，发布于 { DAY($date) }

cat_waiting_for_services = 正在等待 { $services }

cat_works_on = 支持的系统
