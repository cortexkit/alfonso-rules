project_ask_clear = 要清除项目类型吗？

project_ask_default = 要使用默认记忆包吗？

project_ask_pack = 要使用这个记忆包吗？

project_back_none = 恢复为无类型…

project_cant_check = 无法检查这项更改。

project_cant_verify = { $computer ->
    [unnamed] 那台电脑未能请你验证身份，因此没有任何更改。
   *[other] { $computer } 未能请你验证身份，因此没有任何更改。
}

project_certified = 已验证的官方版本

project_change_link = 更改…

project_changed_there = 项目已在电脑上更改。此页面显示项目的当前状态。如果仍想更改，请重新选择。

project_checking = 正在向电脑查询…

project_declined = 之前的选择保持不变。身份验证没有完成。

project_default_built_in = 内置的默认记忆包

project_default_chosen = 为这个项目选定

project_default_kind = 此类型的默认记忆包

project_folders = 文件夹

project_folders_not_read = 无法读取文件夹。

project_folders_old = 无法重新读取文件夹。显示的是上次读取的文件夹。

project_follow = 始终使用此类型的默认记忆包

project_follows = 随项目类型使用默认记忆包

project_fonsos = Fonso

project_fonsos_not_read = 无法读取有哪些 Fonso 在这里工作。

project_fonsos_old = 无法重新读取有哪些 Fonso 在这里工作。显示的是上次读取的名单。

project_gone = { $computer ->
    [unnamed] 那台电脑上已经没有这个项目。
   *[other] { $computer } 上已经没有这个项目。
}

project_head = 项目负责人

project_in_use = 使用中

project_kind = 类型

project_kind_unread = 无法读取类型

project_left_behind = { $count ->
   *[other] 这个记忆包不包含项目中 { NUMBER($count) } 条记忆所属的类别。这些记忆仍会保存，但夜间整理会跳过它们。
}

project_left_uncounted = 目前无法确定会跳过多少条记忆。所属类别不在这个记忆包中的记忆仍会保存，但夜间整理会跳过它们。

project_looking = 正在检查电脑是否已保存更改…

project_maybe_old = 无法重新读取，因此这项内容可能已有变化。

project_new_default = 新记忆将使用此类型的默认记忆包。

project_new_pack = 新记忆将使用这个记忆包。

project_no_default = 这个项目没有默认记忆包，因此不会保存新的记忆。

project_no_folders = 这个项目没有文件夹。

project_no_folders_here = { $computer ->
    [unnamed] 那台电脑上没有这个项目的文件夹。
   *[other] { $computer } 上没有这个项目的文件夹。
}

project_no_fonsos = 没有 Fonso 在这个项目中工作。

project_no_pack = { $computer ->
    [unnamed] 那台电脑上已经没有这个记忆包。请在那里安装，或选择其他记忆包。
   *[other] { $computer } 上已经没有这个记忆包。请在那里安装，或选择其他记忆包。
}

project_no_replacement = 电脑无法告知这个项目会改用哪个记忆包。

project_none_outside = 这个记忆包涵盖了项目现有记忆的全部类别。

project_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device) }不能更改那台电脑上的项目。请在那台电脑上的 Alfonso 中更改。
   *[other] { WORDS($device, -this-device) }不能更改 { $computer } 上的项目。请在那台电脑上的 Alfonso 中更改。
}

project_not_checked_kind = 无法确认这个项目今后是否还会保存新记忆。

project_not_for_projects = 这个软件包不是用于项目的记忆包。

project_not_sent = 更改没有发送。

project_not_set = 未设置

project_not_trusted = { $computer ->
    [unnamed] 那台电脑不信任这个记忆包的发布者。
   *[other] { $computer } 不信任这个记忆包的发布者。
}

project_only_there = 请在电脑上的 Alfonso 中更改类型或记忆包。

project_pack = 记忆包

project_pack_not_there = { $computer ->
    [unnamed] 未安装在那台电脑上
   *[other] 未安装在 { $computer } 上
}

project_pack_stays = 记忆包保持不变。

project_pack_unavailable = { $computer ->
    [unnamed] 在那台电脑上不可用
   *[other] 在 { $computer } 上不可用
}

project_pack_unknown = 状态未知

project_pack_unread = 无法读取记忆包

project_packs = 记忆包

project_pick = 选择一项，先查看更改，再验证身份。

project_question_kind = 要将类型更改为“{ $kind }”吗？

project_reading = 正在读取…

project_reading_folders = 正在读取文件夹…

project_refused = 电脑拒绝了这项更改。

project_reply_lost = 没有收到电脑的响应。目前还不知道更改是否已保存。

project_return_to = 恢复为“{ $pack }”…

project_return_to_default = 恢复为此类型的默认记忆包…

project_return_to_kind = 恢复为“{ $kind }”…

project_saved = 已保存

project_show = 显示

project_status_checking = 正在等待电脑检查一项更改。

project_status_ended = 上次更改需要你处理。

project_stops_saving = 这个项目将不再保存新的记忆。现有记忆仍会保存。要继续保存新的记忆，请选择一个记忆包，或将类型改回来。

project_stops_skips = { $count ->
   *[other] 夜间整理会跳过 { NUMBER($count) } 条记忆。
}

project_title = 项目

project_use_default = 使用默认记忆包

project_verifying_another = { $computer ->
    [unnamed] 那台电脑正在请你完成另一次身份验证。请在那次验证完成后再试一次。
   *[other] { $computer } 正在请你完成另一次身份验证。请在那次验证完成后再试一次。
}

project_version = 版本 { $version }

project_version_blocked = { $computer ->
    [unnamed] 这个版本无法在那台电脑上使用。请选择其他记忆包。
   *[other] 这个版本无法在 { $computer } 上使用。请选择其他记忆包。
}

project_waiting = { $computer ->
    [unnamed] 正在等待那台电脑…
   *[other] 正在等待 { $computer }…
}

project_yes_clear = 清除类型，随后请验证身份

project_yes_default = 使用默认记忆包，随后请验证身份

project_yes_kind = 更改类型，随后请验证身份

project_yes_pack = 使用“{ $pack }”，随后请验证身份
