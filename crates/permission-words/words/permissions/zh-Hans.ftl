a_computer = 一台电脑

a_computer_marked = 未命名的电脑 · { $mark }

a_fonso = 一个 Fonso

a_fonso_first = 一个 Fonso

a_service = 某个未命名的服务

a_service_first = 某个未命名的服务

alone = { $name }

another_computer = 另一台电脑

another_computer_inside = 另一台电脑

another_computer_marked = 另一台电脑 · { $mark }

beside = { $left } · { $right }

comma = { $left }、{ $right }

computer_unnamed = 未命名的电脑

holder_project = “{ $project }”项目中的所有人

holder_unknown = 未知 Fonso

holder_with_workers = { $name } 及其辅助智能体

holder_with_workers_unknown = 未知 Fonso 及其辅助智能体

one_worker = { $fonso } 的一个辅助智能体

perm_a_project = 一个项目中的所有成员

perm_again = 再次允许…

perm_again_not = 无法再次允许。目前仍然不允许。

perm_again_not_known = 不清楚是否已再次允许。目前可能已经允许。结果会显示在列表中。

perm_again_not_reached = { $computer ->
    [unnamed] 无法连接那台电脑。那里仍然不允许。请等它恢复响应后再试一次。
   *[other] 无法连接 { $computer }。那里仍然不允许。请等它恢复响应后再试一次。
}

perm_again_pending = { $computer ->
    [unnamed] 那台电脑还没有移除这条规则。在此之前，仍然不允许。
   *[other] { $computer } 还没有移除这条规则。在此之前，仍然不允许。
}

perm_all_computers = 在所有电脑上

perm_also_allowed = 据其他电脑所知，那里也允许

perm_also_denied = 据其他电脑所知，那里也不允许

perm_also_ends = 以下权限也会失效：

perm_linked = 上面的权限失效时，以下权限也会失效。

perm_linked_bot = 当机器人失去对此代码仓库的访问权限时，以下权限也会失效。

perm_any_fonso = 任何 Fonso

perm_ask_again = 再次允许吗？

perm_ask_cant_sign = 这个版本的 Alfonso 无法确认此操作。请在电脑上操作。

perm_ask_changed = 这条规则在此期间发生了变化。

perm_ask_counts_again = 你之前允许的内容会重新生效，除非另一条“不允许”规则也适用于它。

perm_ask_for = 适用对象：{ $holder }

perm_ask_gone = 这条规则已经不存在。

perm_ask_module_away = { $service ->
    [unnamed] { $computer ->
        [unnamed] 那台电脑上的某个未命名的服务未回应。请稍后重试。
       *[other] { $computer } 上的某个未命名的服务未回应。请稍后重试。
    }
   *[other] { $computer ->
        [unnamed] 那台电脑上的 { $service } 未回应。请稍后重试。
       *[other] { $computer } 上的 { $service } 未回应。请稍后重试。
    }
}

perm_ask_must_ask = { $fonso } 需要重新请求权限。

perm_ask_must_ask_something = 电脑上的某个程序或组件需要重新请求权限。

perm_ask_must_ask_unknown = 某个 Fonso 需要重新请求权限。

perm_ask_must_ask_with_workers = { $fonso } 及其辅助智能体需要重新请求权限。

perm_ask_must_ask_with_workers_unknown = 某个 Fonso 及其辅助智能体需要重新请求权限。

perm_ask_no_answer = { $computer ->
    [unnamed] 无法连接那台电脑。没有任何更改。
   *[other] 无法连接 { $computer }。没有任何更改。
}

perm_ask_not_before = 从 { $time } 起才能解除。当初选择“不允许”的设备时间不正确。

perm_ask_not_ready = 稍等片刻就能解除。请再试一次。

perm_ask_not_yet = 暂时无法解除。当初选择“不允许”的设备时间不正确。

perm_ask_over = 这个问题已经失效。

perm_ask_revoke = 撤销这项权限吗？

perm_ask_will_ask = 下次 { $fonso } 会先询问你。

perm_ask_will_ask_unknown = 这条规则适用的一方下次会询问你。

perm_broad = 访问范围广泛

perm_by_itself = 会自动结束

perm_changed = 这里在此期间有了变化，因此没有执行任何操作。请重新查看。

perm_checked_days = { $count ->
   *[other] { NUMBER($count) } 天前检查过
}

perm_checked_hours = { NUMBER($count) } 小时前检查过

perm_checked_minutes = { NUMBER($count) } 分钟前检查过

perm_checked_now = 刚刚检查过

perm_confirm = 确认…

perm_confirm_all = 全部确认…

perm_count = { $count ->
   *[other] { NUMBER($count) } 项权限
}

perm_doesnt_count = 目前不生效

perm_effect_unknown = 这个版本的应用无法判断这条规则允许什么

perm_elsewhere_not_known = { WORDS($device, -this-device) }不知道那台电脑是否在这里列出。

perm_elsewhere_not_paired = 那台电脑未与{ WORDS($device, -this-device) }配对。

perm_elsewhere_not_paired_allowed = { $device ->
        [iphone] 那台电脑未与{ WORDS($device, -this-device) } 配对。请在那台电脑上撤销。
        [ipad] 那台电脑未与{ WORDS($device, -this-device) } 配对。请在那台电脑上撤销。
       *[other] 那台电脑未与{ WORDS($device, -this-device) }配对。请在那台电脑上撤销。
    }

perm_elsewhere_not_paired_refused = { $device ->
        [iphone] 那台电脑未与{ WORDS($device, -this-device) } 配对。请在那台电脑上更改。
        [ipad] 那台电脑未与{ WORDS($device, -this-device) } 配对。请在那台电脑上更改。
       *[other] 那台电脑未与{ WORDS($device, -this-device) }配对。请在那台电脑上更改。
    }

perm_elsewhere_not_read = { WORDS($device, -this-device) }目前无法检查那台电脑。

perm_flows = 自动化

perm_heading_fonsos = Fonso

perm_heading_other = 其他

perm_here_not_accepted = { $computer ->
    [unnamed] { WORDS($device, -this-device) }尚未设置为在那台电脑上批准权限。
   *[other] { WORDS($device, -this-device) }尚未设置为在 { $computer } 上批准权限。
}

perm_installed = 已安装的插件

perm_intro = 你的 Fonso 无需询问就能做的事。

perm_keeps = { $computers ->
    [unnamed] 此权限在以下电脑上仍然有效：{ $computers }。
   *[other] 此权限在 { $computers } 上仍然有效。
}

perm_latest = 最迟到 { $time }

perm_left = { $computer ->
    [unnamed] { $other_computer ->
        [unnamed] 留在了那台电脑上。{ $fonso } 现在在另一台电脑上运行。
       *[other] 留在了那台电脑上。{ $fonso } 现在在 { $other_computer } 上运行。
    }
   *[other] { $other_computer ->
        [unnamed] 留在了 { $computer } 上。{ $fonso } 现在在另一台电脑上运行。
       *[other] 留在了 { $computer } 上。{ $fonso } 现在在 { $other_computer } 上运行。
    }
}

perm_mail_account = 账户：{ $address }

perm_mail_anyone = 任何人

perm_mail_anyone_at = { $site } 的任何人

perm_mail_from = 发件人：{ $address }

perm_mail_replies = 仅限回复发送到 { $address } 的邮件

perm_mail_rule_id = 规则 ID：{ $id }

perm_mail_same = 另一条规则的文字相同，但使用的是另一个 Google 登录。

perm_mail_sent_from = { $computer ->
    [unnamed] 从那台电脑发送
   *[other] 从 { $computer } 发送
}

perm_mail_sent_from_unknown = 从另一台电脑发送

perm_mail_sent_from_unknown_with_id = 从另一台电脑发送 · { $id }

perm_mail_to = 收件人：{ $recipient }

perm_mail_unreadable = 无法获取发件人和收件人信息。

perm_needs_confirm = { $computer ->
    [unnamed] 要在那台电脑上生效，需要你确认
   *[other] 要在 { $computer } 上生效，需要你确认
}

perm_no_match = 没有与“{ $query }”相符的权限

perm_no_matches = 没有匹配的权限

perm_none = 没有权限。

perm_none_here = 这里没有列出任何权限。

perm_not_checked = 尚未检查

perm_not_counting_yet = { $computer ->
    [unnamed] 在那台电脑上还未生效
   *[other] 在 { $computer } 上还未生效
}

perm_not_known = 不清楚这项权限是否已撤销。目前可能仍然允许。

perm_not_known_only = 不清楚这项权限是否已撤销。

perm_not_reached = { $computer ->
    [unnamed] 无法连接那台电脑，因此那里没有撤销任何权限。
   *[other] 无法连接 { $computer }，因此那里没有撤销任何权限。
}

perm_not_revoked = 未能撤销。目前仍然允许。

perm_not_revoked_only = 未能撤销。

perm_not_since = { $time } 之后未再检查

perm_not_verified = 没有任何更改。身份验证没有完成。

perm_note_from = 它的权限信息截至 { $time }。

perm_note_incomplete = { $service ->
    [unnamed] { $computer ->
        [unnamed] 那台电脑上某个未命名的服务的部分权限无法读取。在能够读取之前，这些权限不会生效。
       *[other] { $computer } 上某个未命名的服务的部分权限无法读取。在能够读取之前，这些权限不会生效。
    }
   *[other] { $computer ->
        [unnamed] 那台电脑上“{ $service }”的部分权限无法读取。在能够读取之前，这些权限不会生效。
       *[other] { $computer } 上“{ $service }”的部分权限无法读取。在能够读取之前，这些权限不会生效。
    }
}

perm_note_not_allowed = { $device ->
        [iphone] { $computer ->
            [unnamed] { WORDS($device, -this-device) } 无权查看那台电脑上的权限。
           *[other] { WORDS($device, -this-device) } 无权查看 { $computer } 上的权限。
        }
        [ipad] { $computer ->
            [unnamed] { WORDS($device, -this-device) } 无权查看那台电脑上的权限。
           *[other] { WORDS($device, -this-device) } 无权查看 { $computer } 上的权限。
        }
       *[other] { $computer ->
            [unnamed] { WORDS($device, -this-device) }无权查看那台电脑上的权限。
           *[other] { WORDS($device, -this-device) }无权查看 { $computer } 上的权限。
        }
    }

perm_note_not_kept = { $count ->
   *[other] { $computer ->
        [unnamed] 那台电脑响应之前，这里会缺少 { NUMBER($count) } 条邮件规则。
       *[other] { $computer } 响应之前，这里会缺少 { NUMBER($count) } 条邮件规则。
    }
}

perm_note_not_yet = { $computer ->
    [unnamed] 那台电脑尚未响应
   *[other] { $computer } 尚未响应
}

perm_note_off = { $service ->
    [unnamed] { $computer ->
        [unnamed] 某个未命名的服务在那台电脑上已关闭
       *[other] 某个未命名的服务在 { $computer } 上已关闭
    }
   *[other] { $computer ->
        [unnamed] “{ $service }”在那台电脑上已关闭
       *[other] “{ $service }”在 { $computer } 上已关闭
    }
}

perm_note_off_from = 这些信息截至 { $time }。

perm_note_quiet = { $computer ->
    [unnamed] 那台电脑未回应
   *[other] { $computer } 未回应
}

perm_note_rows = { $count ->
   *[other] { $computer ->
        [unnamed] 有 { NUMBER($count) } 项权限无法显示。请在那台电脑上查看。
       *[other] 有 { NUMBER($count) } 项权限无法显示。请在 { $computer } 上查看。
    }
}

perm_note_silent = { $computer ->
    [unnamed] 那台电脑没有响应，因此这里没有列出它的权限。
   *[other] { $computer } 没有响应，因此这里没有列出它的权限。
}

perm_note_silent_many = 以下电脑未回应，因此此处未列出它们的权限：{ $computers }。

perm_note_starting = { $computer ->
    [unnamed] 那台电脑仍在启动，因此这里可能缺少它的部分权限。
   *[other] { $computer } 仍在启动，因此这里可能缺少它的部分权限。
}

perm_note_starting_long = { $computer ->
    [unnamed] 那台电脑上的 CortexKit 还有部分功能未启动，因此这里可能缺少它的部分权限。
   *[other] { $computer } 上的 CortexKit 还有部分功能未启动，因此这里可能缺少这台电脑的部分权限。
}

perm_note_unread = { $service ->
    [unnamed] { $computer ->
        [unnamed] 无法读取某个未命名的服务在那台电脑上允许了什么，因此这里可能缺少这些内容。
       *[other] 无法读取某个未命名的服务在 { $computer } 上允许了什么，因此这里可能缺少这些内容。
    }
   *[other] { $computer ->
        [unnamed] 无法读取“{ $service }”在那台电脑上允许了什么，因此这里可能缺少这些内容。
       *[other] 无法读取“{ $service }”在 { $computer } 上允许了什么，因此这里可能缺少这些内容。
    }
}

perm_note_unread_older = { $service ->
    [unnamed] { $computer ->
        [unnamed] 无法读取某个未命名的服务在那台电脑上允许了什么，因此这里显示的相关内容可能不是最新的。
       *[other] 无法读取某个未命名的服务在 { $computer } 上允许了什么，因此这里显示的相关内容可能不是最新的。
    }
   *[other] { $computer ->
        [unnamed] 无法读取“{ $service }”在那台电脑上允许了什么，因此这里显示的相关内容可能不是最新的。
       *[other] 无法读取“{ $service }”在 { $computer } 上允许了什么，因此这里显示的相关内容可能不是最新的。
    }
}

perm_nothing = 没有任何操作可以不经询问就进行。

perm_on_computer = 请在电脑上更改。

perm_only_on = { $computer ->
    [unnamed] 仅在那台电脑上
   *[other] 仅在 { $computer } 上
}

perm_others = 其他

perm_pending = 等待撤销。访问权限可能仍然有效。

perm_programs = 程序

perm_reading = 正在读取权限…

perm_refused = 不允许

perm_removal_unreadable = 无法读取移除的进度。

perm_removed_failed = { $computer ->
    [unnamed] 已在那台电脑上移除。未能确认其他电脑上的移除。请在下方它仍然有效的电脑上移除。
   *[other] 已在 { $computer } 上移除。未能确认其他电脑上的移除。请在下方它仍然有效的电脑上移除。
}

perm_removed_everywhere = 已从所有电脑上移除。

perm_removed_here = { $computer ->
    [unnamed] 已从那台电脑上移除。
   *[other] 已从 { $computer } 上移除。
}

perm_removed_not_confirmed = { $computer ->
    [unnamed] 已在那台电脑上移除。未能确认其他电脑上的移除。
   *[other] 已在 { $computer } 上移除。未能确认其他电脑上的移除。
}

perm_removed_only_here = { $computer ->
    [unnamed] 只在那台电脑上移除了。
   *[other] 只在 { $computer } 上移除了。
}

perm_removing = { $computer ->
    [unnamed] 已在那台电脑上移除。正在其他电脑上移除…
   *[other] 已在 { $computer } 上移除。正在其他电脑上移除…
}

perm_revoke = 撤销

perm_revoke_unreadable = 无法读取撤销的进度。

perm_revoked = 已撤销

perm_revoked_everywhere = 已在所有电脑上撤销。

perm_revoked_everywhere_stopping = 已在所有电脑上撤销。正在停止那些使用了这项权限的工作。

perm_revoked_failed = { $computer ->
    [unnamed] 已在那台电脑上撤销。未能确认其他电脑上的撤销。请在下方这项权限仍然有效的电脑上撤销。
   *[other] 已在 { $computer } 上撤销。未能确认其他电脑上的撤销。请在下方这项权限仍然有效的电脑上撤销。
}

perm_revoked_here = { $computer ->
    [unnamed] 已在那台电脑上撤销。
   *[other] 已在 { $computer } 上撤销。
}

perm_revoked_not_confirmed = { $computer ->
    [unnamed] 已在那台电脑上撤销。未能确认其他电脑上的撤销。
   *[other] 已在 { $computer } 上撤销。未能确认其他电脑上的撤销。
}

perm_revoked_only_here = { $computer ->
    [unnamed] 只在那台电脑上撤销了。
   *[other] 只在 { $computer } 上撤销了。
}

perm_revoked_stopping = 已撤销。正在停止使用这项权限的工作。

perm_revoked_stopping_on = { $computer ->
    [unnamed] 已在那台电脑上撤销。正在停止那些使用了这项权限的工作。
   *[other] 已在 { $computer } 上撤销。正在停止使用这项权限的工作。
}

perm_revoked_stopping_only_on = { $computer ->
    [unnamed] 只在那台电脑上撤销了。正在停止那些使用了这项权限的工作。
   *[other] 只在 { $computer } 上撤销了。正在停止那些使用了这项权限的工作。
}

perm_revoking = 正在撤销…

perm_revoking_elsewhere = { $computer ->
    [unnamed] 已在那台电脑上撤销。正在其他电脑上撤销…
   *[other] 已在 { $computer } 上撤销。正在其他电脑上撤销…
}

perm_says = { $computer }：

perm_search = 搜索权限

perm_services = CortexKit 的服务

perm_sheet_again = 允许 { $fonso } 再次请求吗？

perm_sheet_again_unknown = 允许一个 Fonso 再次请求吗？

perm_sheet_older = 如果那里有针对此项的旧权限，{ $fonso } 无需询问就能使用它。

perm_sheet_older_unknown = 如果那里有针对此项的旧权限，它会在不询问你的情况下重新生效。

perm_sheet_again_yes = { $check_by ->
    [icon] 再次允许
    [then_verify] 再次允许，然后验证身份
   *[other] 再次允许，{ WORDS($check_by, -check-method) }
}

perm_sheet_confirm_title = { $count ->
   *[other] 确认这 { NUMBER($count) } 项权限吗？
}

perm_sheet_confirm_yes = { $check_by ->
    [icon] 确认
    [then_verify] 确认，然后验证身份
   *[other] 确认，{ WORDS($check_by, -check-method) }
}

perm_sheet_goes_away_all = 这条禁止规则会从你的所有电脑上移除。

perm_sheet_goes_away_on = { $computers ->
    [unnamed] 这条禁止规则会从以下电脑上移除：{ $computers }。
   *[other] 这条禁止规则会从 { $computers } 上移除。
}

perm_sheet_not_signed = { WORDS($device, -this-device) }未能签名，因此没有任何更改。请重试。

perm_sheet_scroll = 向下滚动到底部才能确认

perm_sheet_scroll_again = 向下滚动到底部才能再次允许

perm_sheet_some = { NUMBER($count) } 项，共 { NUMBER($total) } 项

perm_sheet_whole_again = 这些内容是一个整体，只能一起再次允许。

perm_sheet_whole_confirm = 这些内容是一个整体，只能一起确认。

perm_signed_again = 已发送。正在等待各台电脑使其生效。

perm_signed_confirmed = { $computer ->
    [unnamed] 已确认。正在等待那台电脑使其生效。
   *[other] 已确认。正在等待 { $computer } 使其生效。
}

perm_signed_not_confirmed = { $computer ->
    [unnamed] 无法确认这项权限。它在那台电脑上仍不生效。
   *[other] 无法确认这项权限。它在 { $computer } 上仍不生效。
}

perm_signed_not_known = 不清楚是否已送达。Alfonso 不会自动再次发送。

perm_signed_unsure = 目前还不知道是否已送达。Alfonso 会继续尝试。

perm_state_active = 有效

perm_state_changing = 正在更改

perm_state_expired = 已过期

perm_state_not_confirmed = 未确认

perm_state_not_there_yet = 尚未送达

perm_state_on = { $computer }：{ $state }

perm_state_other = 状态不可用

perm_state_pending = 正在移除

perm_state_queued = 等待那台电脑

perm_state_refused = 已拒绝

perm_state_removed = 已移除

perm_state_replaced = 已被替换

perm_state_revoking = 正在撤销

perm_still_allowed = { $computers ->
    [unnamed] 无法连接以下电脑，那里仍然允许：{ $computers }。
   *[other] 无法连接 { $computers }，那里仍然允许。
}

perm_still_counts = { $computers ->
    [unnamed] 在以下电脑确认这项更改之前，这条规则在那里仍然有效：{ $computers }。
   *[other] 在 { $computers } 确认这项更改之前，这条规则在那里仍然有效。
}

perm_still_counts_and_another = 在 { $computers } 和另一台电脑确认这项更改之前，这条规则在那里仍然有效。

perm_still_counts_another = 在另一台电脑确认这项更改之前，这条规则在那里仍然有效。

perm_still_not = { $computers ->
    [unnamed] 以下电脑上仍然不允许：{ $computers }。
   *[other] 在 { $computers } 上仍然不允许。
}

perm_still_refused = { $computers ->
    [unnamed] 无法连接以下电脑，那里仍然不允许：{ $computers }。
   *[other] 无法连接 { $computers }，那里仍然不允许。
}

perm_stopped_by = 已被“{ $rule }”禁止

perm_stopped_by_other = 因另一条规则而不生效

perm_these_computers = 在这些电脑上

perm_time_over = 有效时间已过

perm_title = 权限

perm_unavailable = { $computer ->
    [unnamed] 那台电脑目前无法执行此操作，因此没有任何更改。请稍后再试。
   *[other] { $computer } 目前无法执行此操作，因此没有任何更改。请稍后再试。
}

perm_until_worker = 直到这个辅助智能体结束工作

perm_unread = { $service ->
    [unnamed] { $computer ->
        [unnamed] 无法读取某个未命名的服务在那台电脑上允许了什么。
       *[other] 无法读取某个未命名的服务在 { $computer } 上允许了什么。
    }
   *[other] { $computer ->
        [unnamed] 无法读取“{ $service }”在那台电脑上允许了什么。
       *[other] 无法读取“{ $service }”在 { $computer } 上允许了什么。
    }
}

perm_went_back = { $computer ->
    [unnamed] 那台电脑上的权限已恢复到 { DAY($date) } 时的状态。你自那天以来撤销的部分权限可能又生效了。
   *[other] { $computer } 上的权限已恢复到 { DAY($date) } 时的状态。你自那天以来撤销的部分权限可能又生效了。
}

perm_went_back_dismiss = 关闭

perm_yes_again_all = 在所有电脑上再次允许

perm_yes_again_on = { $computer ->
    [unnamed] 在那台电脑上再次允许
   *[other] 在 { $computer } 上再次允许
}

perm_yes_again_these = 在这些电脑上再次允许

perm_yes_all = 在所有电脑上撤销

perm_yes_on = { $computer ->
    [unnamed] 在那台电脑上撤销
   *[other] 在 { $computer } 上撤销
}

perm_yes_these = 在这些电脑上撤销

perm_yours = 你的权限

state_with_reason = { $state } · { $reason }

the_computer = 那台电脑
