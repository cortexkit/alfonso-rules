account_deleted = { $computer ->
        [here] 这台电脑已退出登录，因为它的 CortexKit 账户已被删除。它的设备配对会保留。
        [unnamed] 那台电脑已退出登录，因为它的 CortexKit 账户已被删除。它的设备配对会保留。
       *[other] { $computer } 已退出登录，因为它的 CortexKit 账户已被删除。它的设备配对会保留。
    }
account_key_changed = { $computer ->
        [here] 你的账户出示的签名密钥与这台电脑所知的不同，因此电脑没有连接到账户。
        [unnamed] 你的账户出示的签名密钥与那台电脑所知的不同，因此电脑没有连接到账户。
       *[other] 你的账户出示的签名密钥与 { $computer } 所知的不同，因此电脑没有连接到账户。
    }
    .help = { $computer ->
        [here] 这种情况绝不会自行发生。请不要在这台电脑上登录，并前往 cortexkit.io/support 寻求帮助。
        [unnamed] 这种情况绝不会自行发生。请不要在那台电脑上登录，并前往 cortexkit.io/support 寻求帮助。
       *[other] 这种情况绝不会自行发生。请不要在 { $computer } 上登录，并前往 cortexkit.io/support 寻求帮助。
    }
account_refused_computer = { $computer ->
        [here] 你的 CortexKit 账户拒绝了这台电脑的连接。直接连接仍然可用。
        [unnamed] 你的 CortexKit 账户拒绝了那台电脑的连接。直接连接仍然可用。
       *[other] 你的 CortexKit 账户拒绝了 { $computer } 的连接。直接连接仍然可用。
    }
    .help = 请检查被拒绝连接的电脑是否还在你的设备列表中。
account_unreachable = { $computer ->
        [here] { $since ->
                [missing] 目前连接不上你的 CortexKit 账户。在同一网络中，你的设备仍然可以相互连接。
               *[other] 自 { $since } 起一直连接不上你的 CortexKit 账户。在同一网络中，你的设备仍然可以相互连接。
            }
        [unnamed] { $since ->
                [missing] 那台电脑目前连接不上你的 CortexKit 账户。在同一网络中，你的设备仍然可以相互连接。
               *[other] 那台电脑自 { $since } 起一直连接不上你的 CortexKit 账户。在同一网络中，你的设备仍然可以相互连接。
            }
       *[other] { $since ->
                [missing] { $computer } 目前连接不上你的 CortexKit 账户。在同一网络中，你的设备仍然可以相互连接。
               *[other] { $computer } 自 { $since } 起一直连接不上你的 CortexKit 账户。在同一网络中，你的设备仍然可以相互连接。
            }
    }
    .help = 请检查防火墙或代理服务器是否阻止了 rdv.cortexkit.io。
add_computer_already_connected = { $computer ->
        [here] 这台电脑已在你的账户中，并与你的其他电脑协同工作。
        [unnamed] 那台电脑已在你的账户中，并与你的其他电脑协同工作。
       *[other] { $computer } 已在你的账户中，并与你的其他电脑协同工作。
    }
add_computer_in_other_account = { $computer ->
        [here] 这台电脑已在一个账户中。
        [unnamed] 那台电脑已在一个账户中。
       *[other] { $computer } 已在一个账户中。
    }
    .help = 要换用另一个账户，请先把电脑从当前所在的账户中移除。
add_computer_not_confirmed = { $computer ->
        [here] 这台电脑上没有人确认，因此它没有显示代码。
        [unnamed] 那台电脑上没有人确认，因此它没有显示代码。
       *[other] { $computer } 上没有人确认，因此它没有显示代码。
    }
add_computer_over = 这个代码已失效。
    .help = 请显示一个新代码。
add_computer_too_many_codes = { $computer ->
        [here] 已用掉太多代码，这台电脑仍未添加。
        [unnamed] 已用掉太多代码，那台电脑仍未添加。
       *[other] 已用掉太多代码，但 { $computer } 仍未添加。
    }
    .help = 请等待一段时间，然后显示一个新代码。
add_computer_waiting = { $computer ->
        [here] 这台电脑已获准添加，但添加尚未完成。
        [unnamed] 那台电脑已获准添加，但添加尚未完成。
       *[other] { $computer } 已获准添加，但添加尚未完成。
    }
    .help = 请先完成添加。要撤销添加，请运行命令。
address_unusable = { $why ->
        [in_use] 另一个程序正在使用 { $address }，因此设备通过你的账户连接，而不是直接连接。
        [not_here] { $computer ->
                [here] 这台电脑没有 { $address } 这个地址，因此设备通过你的账户连接，而不是直接连接。
                [unnamed] 那台电脑没有 { $address } 这个地址，因此设备通过你的账户连接，而不是直接连接。
               *[other] { $computer } 没有 { $address } 这个地址，因此设备通过你的账户连接，而不是直接连接。
            }
        [not_allowed] { $computer ->
                [here] 这台电脑不允许使用 { $address }，因此设备通过你的账户连接，而不是直接连接。
                [unnamed] 那台电脑不允许使用 { $address }，因此设备通过你的账户连接，而不是直接连接。
               *[other] { $computer } 不允许使用 { $address }，因此设备通过你的账户连接，而不是直接连接。
            }
       *[other] { $address } 无法使用，因此设备通过你的账户连接，而不是直接连接。
    }
    .help = 请释放该端口或更改地址，然后重新启动“{ -connected-devices }”。
app_proof_missing = 手机未能证明它运行的是正式发布的 Alfonso 版本。
    .help = 请从手机的应用商店安装 Alfonso，然后重新开始。
backup_list_old = “{ -connected-devices }”的备份内容列表缺失或已过时。在那之后创建的备份中可能缺少你已配对的设备。
    .help = 请重新启动“{ -connected-devices }”。
bus_unreachable = “{ -connected-devices }”已有 { $for } 连接不上“{ -message-bus }”。在此期间，CortexKit 的其他部分不会得知你移除了哪些设备。
    .help = 请检查“{ -message-bus }”是否正在运行。
changes_full = { $computer ->
        [here] 一台已配对的设备无法在这台电脑上更改任何内容，因为它之前的更改中还有太多未经确认。
        [unnamed] 一台已配对的设备无法在那台电脑上更改任何内容，因为它之前的更改中还有太多未经确认。
       *[other] 一台已配对的设备无法在 { $computer } 上更改任何内容，因为它之前的更改中还有太多未经确认。
    }
    .help = 请在那台设备上打开 Alfonso，并保持打开一分钟。
check_failed = “{ -connected-devices }”未能检查自身状态。
    .help = 如果一直这样，请重新启动“{ -connected-devices }”。
check_unfinished = 这次未能检查“{ -connected-devices }”的数据。这并不表示数据有问题。
    .help = 请让 CortexKit 再次自行检查。
code_expired = 这个配对码已失效。
    .help = 请在电脑上显示一个新的配对码。
code_not_from_account = 显示这个配对码的电脑不在你的账户中。
    .help = 请检查两台设备登录的是否是同一个账户。
code_too_new = 这个配对码来自较新版本的 CortexKit。
    .help = 请更新 Alfonso。
code_unknown = 这不是配对码。
    .help = 请扫描电脑上显示的配对码。
codes_differ = 两台设备上显示的代码不一致，因此没有配对。可能有人介入了两台设备之间的通信。
    .help = 请在你信任的网络中重试。
companion_not_accepted = { $computer ->
        [here] 这台电脑的添加尚未完成。
        [unnamed] 那台电脑的添加尚未完成。
       *[other] { $computer } 的添加尚未完成。
    }
    .help = 请先按“继续”。
companion_not_added_by_code = { $computer ->
        [here] 这台电脑不是用代码添加的，因此 Alfonso 无法随电脑一起自动添加。
        [unnamed] 那台电脑不是用代码添加的，因此 Alfonso 无法随电脑一起自动添加。
       *[other] { $computer } 不是用代码添加的，因此 Alfonso 无法随电脑一起自动添加。
    }
    .help = { $computer ->
        [here] 请登录 Alfonso。
        [unnamed] 请在那台电脑上登录 Alfonso。
       *[other] 请在那台电脑上登录 Alfonso。
    }
companion_not_allowed = { $computer ->
        [here] 这台电脑上的 Alfonso 未能自动添加到你的账户。
        [unnamed] 那台电脑上的 Alfonso 未能自动添加到你的账户。
       *[other] { $computer } 上的 Alfonso 未能自动添加到你的账户。
    }
    .help = { $computer ->
        [here] 请登录 Alfonso。
        [unnamed] 请在那台电脑上登录 Alfonso。
       *[other] 请在那台电脑上登录 Alfonso。
    }
computer_add_unfinished = { $reason ->
        [code_unreadable] 这不是用于添加电脑的代码。请输入新电脑上显示的 12 位数字，或扫描它的代码。
        [wrong_code] 代码不匹配。新电脑现在显示的是另一个代码，请使用那个代码。
        [too_many_codes] 不匹配的代码过多。请等待一段时间再试。
        [no_answer] 新电脑没有及时回应。请检查它是否已开机，并且仍在显示代码。
        [update_here] { $computer ->
                [here] 这台电脑上的“{ -connected-devices }”版本太旧，无法这样做。请在这台电脑上更新，然后再试一次。
                [unnamed] 负责添加新电脑的那台电脑上的“{ -connected-devices }”版本太旧，无法这样做。请在负责添加的那台电脑上更新，然后再试一次。
               *[other] { $computer } 上的“{ -connected-devices }”版本太旧，无法这样做。请在 { $computer } 上更新，然后再试一次。
            }
        [update_there] 新电脑上的“{ -connected-devices }”版本太旧，无法这样做。请在新电脑上更新，然后再试一次。
        [in_other_account] 新电脑已在另一个账户中。请先将它从那个账户中移除。
        [this_computer] { $computer ->
                [here] 这是这台电脑自己的代码。请在已加入你账户的设备上输入它。
                [unnamed] 这是你输入代码的那台电脑自己的代码。请在已加入你账户的设备上输入它。
               *[other] 这是 { $computer } 自己的代码。请在已加入你账户的设备上输入它。
            }
        [not_enrolled] { $computer ->
                [here] 这台电脑不在你的 CortexKit 账户中，因此无法添加另一台电脑。
                [unnamed] 负责添加新电脑的那台电脑不在你的 CortexKit 账户中，因此无法添加新电脑。
               *[other] { $computer } 不在你的 CortexKit 账户中，因此无法添加另一台电脑。
            }
        [not_offered] 暂时还不能用代码向你的账户添加电脑。
        [not_connected] 目前连接不上你的账户。请检查互联网连接。
        [busy] { $computer ->
                [here] 这台电脑已在添加另一台电脑。请先完成那次添加。
                [unnamed] 那台电脑已在添加另一台电脑。请先完成那次添加。
               *[other] { $computer } 已在添加另一台电脑。请先完成那次添加。
            }
        [changed] 在此期间，新电脑的某些情况发生了变化。请重新查看，再决定是否允许添加它。
        [over] 此请求已有人答复，或已超时。
        [already_joined] 新电脑已在你的账户中。要撤销添加，请将它从你的账户中移除。
        [declined] 你没有允许添加新电脑，因此它未被添加。
        [not_stored] 新电脑未能保存你的回答，因此它未被添加。请使用新的代码再试一次。
        [interrupted] { $computer ->
                [here] 这台电脑过早重新启动，因此新电脑未被添加。请使用新的代码再试一次。
                [unnamed] 负责添加新电脑的那台电脑过早重新启动，因此新电脑未被添加。请使用新的代码再试一次。
               *[other] { $computer } 过早重新启动，因此新电脑未被添加。请使用新的代码再试一次。
            }
        [ended] 新电脑没有及时加入你的账户，因此它未被添加。请使用新的代码再试一次。
        [add_not_found] 已没有电脑在用这个代码等待添加。请在新电脑上显示一个新代码。
        [enroll_limit] 你的账户中的设备数量已达上限。请先移除一台。
        [key_limit] 你的账户中的设备数量已达上限。请先移除一台。
        [account_deletion_pending] 你的账户即将被删除，因此无法添加电脑。
        [approval_unavailable] 你的账户目前不接受批准。请稍后再试一次。
        [add_limit] 你的账户要求你等待一段时间，再添加另一台电脑。
        [rate_limited] 你的账户要求你等待一段时间，再重试。
        [challenge_limit] 你的账户要求你等待一段时间，再重试。
        [enrolled_elsewhere] 新电脑已在另一个账户中。请先将它从那个账户中移除。
        [enroll_conflict] 新电脑已在你的账户中。
        [key_retired] 新电脑需要一个用于你账户的新密钥。请在新电脑上重新开始。
       *[other] 无法添加新电脑。请使用新的代码再试一次。
    }
computer_away = { $target ->
        [unnamed] { $since ->
                [missing] 那台电脑连接不上。它可能已关机、处于睡眠状态或离线。
               *[other] 那台电脑自 { $since } 起一直连接不上。它可能已关机、处于睡眠状态或离线。
            }
       *[other] { $since ->
                [missing] { $target } 连接不上。它可能已关机、处于睡眠状态或离线。
               *[other] { $target } 自 { $since } 起一直连接不上。它可能已关机、处于睡眠状态或离线。
            }
    }
computer_hung_up = { $target ->
        [unnamed] 与那台电脑的连接被关闭，没有说明原因。
       *[other] 与 { $target } 的连接被关闭，没有说明原因。
    }
computer_lists_failed = 一台已配对的电脑未能告知它提供哪些内容，因此可能缺少它的某些内容。
    .help = 请在两台电脑上更新 CortexKit。
computer_needs_permission = { $computer ->
        [here] { $target ->
                [unnamed] 另一台电脑不允许这台电脑添加设备。
               *[other] { $target } 不允许这台电脑添加设备。
            }
        [unnamed] { $target ->
                [unnamed] 另一台电脑不允许那台电脑添加设备。
               *[other] { $target } 不允许那台电脑添加设备。
            }
       *[other] { $target ->
                [unnamed] 另一台电脑不允许 { $computer } 添加设备。
               *[other] { $target } 不允许 { $computer } 添加设备。
            }
    }
    .help = { $target ->
        [unnamed] 请在另一台电脑上允许。
       *[other] 请在 { $target } 上允许。
    }
computer_needs_update = { $target ->
        [unnamed] 那台电脑上的 CortexKit 版本太旧，无法这样做。
       *[other] { $target } 上的 CortexKit 版本太旧，无法这样做。
    }
    .help = 请在那里更新。
computer_removed = { $computer ->
        [here] 这台电脑已从你的账户中移除。
        [unnamed] 那台电脑已从你的账户中移除。
       *[other] { $computer } 已从你的账户中移除。
    }
    .help = { $computer ->
        [here] 要重新添加，请在这台电脑上登录，然后配对。
        [unnamed] 要重新添加，请在那台电脑上登录，然后配对。
       *[other] 要重新添加，请在那台电脑上登录，然后配对。
    }
computer_replaced = { $computer ->
        [here] 你的另一台电脑已于 { DAY($at) } 取代了这台电脑。原来在被取代的电脑上工作的 Fonso，现在在接替它的电脑上工作。
        [unnamed] 你的另一台电脑已于 { DAY($at) } 取代了那台电脑。原来在被取代的电脑上工作的 Fonso，现在在接替它的电脑上工作。
       *[other] 你的另一台电脑已于 { DAY($at) } 取代了 { $computer }。原来在被取代的电脑上工作的 Fonso，现在在接替它的电脑上工作。
    }
    .help = { $computer ->
        [here] 你也可以把这台电脑作为一台新电脑保留下来。原来的 Fonso 会留在接替它的电脑上。
        [unnamed] 你也可以把被取代的电脑作为一台新电脑保留下来。原来的 Fonso 会留在接替它的电脑上。
       *[other] 你也可以把 { $computer } 作为一台新电脑保留下来。原来的 Fonso 会留在接替它的电脑上。
    }
computer_restarting = { $target ->
        [unnamed] 那台电脑上的 CortexKit 正在重新启动。
       *[other] { $target } 上的 CortexKit 正在重新启动。
    }
    .help = 请一分钟后重试。
computer_waiting_for_continue = { $target ->
        [unnamed] 请在那台电脑上按“继续”，才能完成添加。
       *[other] 请在 { $target } 上按“继续”，才能完成添加。
    }
connection_lost = { $target ->
        [unnamed] 与那台电脑的连接在收到回应之前中断了。
       *[other] 与 { $target } 的连接在收到回应之前中断了。
    }
device_changed = 配对期间设备的信息发生了变化，因此没有配对。
    .help = 请重新开始。
device_gone = 要配对的设备已不在你的账户中，因此没有配对。
    .help = 请检查它是否登录了你的账户。
device_key_unusable = 这台设备未能使用自己的密钥。
    .help = 请重新启动应用。如果一直这样，请重新配对这台设备。
device_link_failed = 与一台已配对设备的连接因错误而结束。
    .help = 如果一直这样，请在两台设备上更新 CortexKit。
device_list_missing = 还没有收到你的设备列表。
    .help = 请检查网络连接，并稍等片刻。
device_needs_update = 当前运行的 Alfonso 版本太旧，无法这样做。
    .help = 请更新 Alfonso。
device_not_pairable = 你选择的设备目前无法配对。
    .help = 请再看一下列表，然后重新选择。
device_settings_unread = 未能读取已配对设备的已保存设置。
    .help = 请重新启动“{ -connected-devices }”。如果一直这样，请让 CortexKit 自行检查。
devices_cannot_connect = 你的已配对设备都没有连接，而且至少有一台无法连接。
    .help = 请查看各台设备，了解原因。
devices_held = 一份较旧的设备列表被恢复了，无法得知你在那之后取消了哪些设备的配对。因此不允许任何设备连接。
    .help = 请重新配对你想使用的设备。
history_broken = { $computer ->
        [here] 设备在这台电脑上所做操作的记录已损坏。其中有内容被改动或缺失。
        [unnamed] 设备在那台电脑上所做操作的记录已损坏。其中有内容被改动或缺失。
       *[other] 设备在 { $computer } 上所做操作的记录已损坏。其中有内容被改动或缺失。
    }
    .help = 请发送一份诊断报告，以便找出原因。
history_not_kept = { $computer ->
        [here] 目前没有记录设备在这台电脑上所做的操作。
        [unnamed] 目前没有记录设备在那台电脑上所做的操作。
       *[other] 目前没有记录设备在 { $computer } 上所做的操作。
    }
    .help = 请让 CortexKit 自行检查。
identity_in_two_places = { $computer ->
        [here] 另一台电脑与这台电脑使用同一个 CortexKit 身份。例如，复制用户文件夹后就会这样。在解决之前，你的设备有时会连接到其中一台，有时会连接到另一台。
        [unnamed] 另一台电脑与那台电脑使用同一个 CortexKit 身份。例如，复制用户文件夹后就会这样。在解决之前，你的设备有时会连接到其中一台，有时会连接到另一台。
       *[other] 另一台电脑与 { $computer } 使用同一个 CortexKit 身份。例如，复制用户文件夹后就会这样。在解决之前，你的设备有时会连接到其中一台，有时会连接到另一台。
    }
    .help = 请从你不想保留 CortexKit 的那台电脑上将它移除。那里的设置和数据会保留。
identity_missing = { $computer ->
        [here] 这台电脑的身份已不在保险库中，因此没有设备能连接到该电脑。
        [unnamed] 那台电脑的身份已不在保险库中，因此没有设备能连接到该电脑。
       *[other] { $computer } 的身份已不在保险库中，因此没有设备能连接到该电脑。
    }
    .help = { $computer ->
        [here] 请恢复保险库之前的数据。如果你没有这些数据，这台电脑可以作为一台新电脑从头开始，但你必须重新配对你的设备。
        [unnamed] 请恢复保险库之前的数据。如果你没有这些数据，那台电脑可以作为一台新电脑从头开始，但你必须让你的设备重新与它配对。
       *[other] 请恢复保险库之前的数据。如果你没有这些数据，{ $computer } 可以作为一台新电脑从头开始，但你必须让你的设备重新与它配对。
    }
identity_of_another_computer = { $computer ->
        [here] 这台电脑的保险库里存的是另一台电脑的身份，因此没有设备能够连接。
        [unnamed] 那台电脑的保险库里存的是另一台电脑的身份，因此没有设备能够连接。
       *[other] { $computer } 的保险库里存的是另一台电脑的身份，因此没有设备能够连接。
    }
    .help = { $computer ->
        [here] 请恢复这台电脑自己的保险库数据。如果你没有这些数据，这台电脑可以作为一台新电脑从头开始，但你必须重新配对你的设备。
        [unnamed] 请恢复那台电脑自己的保险库数据。如果你没有这些数据，那台电脑可以作为一台新电脑从头开始，但你必须让你的设备重新与它配对。
       *[other] 请恢复 { $computer } 自己的保险库数据。如果你没有这些数据，{ $computer } 可以作为一台新电脑从头开始，但你必须让你的设备重新与它配对。
    }
identity_put_aside = { $computer ->
        [here] 这台电脑的身份已在保险库中另行存放，因此没有设备能连接到这台电脑。
        [unnamed] 那台电脑的身份已在保险库中另行存放，因此没有设备能连接到那台电脑。
       *[other] { $computer } 的身份已在保险库中另行存放，因此没有设备能连接到该电脑。
    }
    .help = { $computer ->
        [here] 请运行该命令，把身份放回原处。然后用以下命令重新启动“{ -connected-devices }”：ck module restart callosum
        [unnamed] 请在那台电脑上运行该命令，把身份放回原处。然后在那里用以下命令重新启动“{ -connected-devices }”：ck module restart callosum
       *[other] 请在 { $computer } 上运行该命令，把身份放回原处。然后在那里用以下命令重新启动“{ -connected-devices }”：ck module restart callosum
    }
identity_waiting = “{ -connected-devices }”正在等待“{ -credential-vault }”。在它回应之前，没有设备能够连接。
internal_fault = “{ -connected-devices }”出了错。
    .help = 如果再次出现，请发送一份诊断报告。
no_answer_in_time = { $target ->
        [unnamed] 那台电脑没有及时回应。
       *[other] { $target } 没有及时回应。
    }
no_network = 这台设备没有连接到任何网络。
no_network_address = { $computer ->
        [here] 未能读取这台电脑的网络地址，因此设备可能无法直接找到它。
        [unnamed] 未能读取那台电脑的网络地址，因此设备可能无法直接找到它。
       *[other] 未能读取 { $computer } 的网络地址，因此设备可能无法直接找到它。
    }
    .help = 请检查电脑的网络连接。
no_way_to_computer = 未能与电脑建立任何连接。
    .help = 请检查两台设备的互联网连接。
nobody_can_connect = { $computer ->
        [here] 手机目前连接不上这台电脑。
        [unnamed] 手机目前连接不上那台电脑。
       *[other] 手机目前连接不上 { $computer }。
    }
    .help = 请检查电脑的互联网连接。
not_allowed_there = { $device ->
        [missing] { $target ->
                [unnamed] 那台电脑不允许这台设备这样做。
               *[other] { $target } 不允许这台设备这样做。
            }
        [unnamed] { $target ->
                [unnamed] 那台电脑无权在另一台电脑上这样做。
               *[other] { $target } 不允许那台电脑这样做。
            }
       *[other] { $target ->
                [unnamed] 另一台电脑不允许 { $device } 这样做。
               *[other] { $target } 不允许 { $device } 这样做。
            }
    }
    .help = { $device ->
        [missing] { $target ->
                [unnamed] 请在那台电脑上允许这台设备这样做。
               *[other] 请在 { $target } 上允许这台设备这样做。
            }
        [unnamed] { $target ->
                [unnamed] 请在另一台电脑上允许此操作。
               *[other] 请在 { $target } 上允许那台电脑这样做。
            }
       *[other] { $target ->
                [unnamed] 请在另一台电脑上允许 { $device } 这样做。
               *[other] 请在 { $target } 上允许 { $device } 这样做。
            }
    }
not_from_this_program = 这个程序无权请求此操作。
not_in_account = { $computer ->
        [here] 这台电脑还不在你的 CortexKit 账户中。
        [unnamed] 那台电脑还不在你的 CortexKit 账户中。
       *[other] { $computer } 还不在你的 CortexKit 账户中。
    }
    .help = { $computer ->
        [here] 请先在这台电脑上登录。
        [unnamed] 请先在那台电脑上登录。
       *[other] 请先在那台电脑上登录。
    }
not_paired = { $target ->
        [unnamed] 这台设备没有与那台电脑配对。
       *[other] 这台设备没有与 { $target } 配对。
    }
    .help = 请将它们配对。
not_sent = { $target ->
        [unnamed] 与那台电脑的连接在发送之前就中断了。
       *[other] 与 { $target } 的连接在发送之前就中断了。
    }
older_data_here = { $computer ->
        [here] 一台已配对的设备知道这台电脑的密钥，而且比电脑自己所知的更新。可能有一份较旧的备份被恢复了。目前，那台设备发来的通知和消息可能无法送达该电脑。
        [unnamed] 一台已配对的设备知道那台电脑的密钥，而且比电脑自己所知的更新。可能有一份较旧的备份被恢复了。目前，那台设备发来的通知和消息可能无法送达该电脑。
       *[other] 一台已配对的设备知道 { $computer } 的密钥，而且比电脑自己所知的更新。可能有一份较旧的备份被恢复了。目前，那台设备发来的通知和消息可能无法送达该电脑。
    }
    .help = { $device ->
        [missing] 请取消它们的配对，然后重新配对。
        [unnamed] 请取消它们的配对，然后重新配对。
       *[other] 请取消与 { $device } 的配对，然后重新配对。
    }
outcome_forgotten = { $target ->
        [unnamed] 那台电脑已不记得这件事的结果。
       *[other] { $target } 已不记得这件事的结果。
    }
    .help = 请在那里查看目前的状态。
paired_otherwise = 该设备已经以其他方式配对。
    .help = 请先取消它的配对。
pairing_busy = { $for ->
        [missing] 另一次配对仍在进行中。
       *[other] 另一次配对仍在进行中。请在 { $for } 后重试。
    }
pairing_changed_meanwhile = { $target ->
        [unnamed] 与那台电脑的配对在此期间发生了变化，因此没有进行任何更改。
       *[other] 与 { $target } 的配对在此期间发生了变化，因此没有进行任何更改。
    }
    .help = 请再看一下该设备，然后重新操作。
pairing_declined = { $where ->
        [here] 你拒绝了配对。
        [there] 配对在另一台设备上被拒绝。
       *[other] 配对被拒绝。
    }
pairing_expired = 没有人及时回应，因此没有配对。
    .help = 请在两台设备上重新开始。
pairing_failed = 配对失败。
    .help = 请在两台设备上重新开始。
pairing_failed_there = { $target ->
        [unnamed] 与那台电脑的配对未能完成。
       *[other] 与 { $target } 的配对未能完成。
    }
    .help = 请在那里查看原因。
pairing_interrupted = 配对中断了。
    .help = 如果另一台设备显示已与这台设备配对，请在那里取消配对。然后重新开始。
pairing_not_confirmed = 你没有确认这些词，因此这里没有配对。
    .help = 如果电脑显示已与这台设备配对，请在那里取消配对。
pairing_over = 这次配对尝试已结束。
    .help = 请重新开始一次配对。
pairing_refused = 电脑结束了这次配对尝试。
    .help = 请在电脑上查看原因，然后用新的配对码重新开始。
pairing_unanswered = 另一台设备没有完成配对。
    .help = 请用新的配对码重新开始。
part_not_answering = { $target ->
        [unnamed] 那台电脑上的“{ $part }”没有回应。
       *[other] { $target } 上的“{ $part }”没有回应。
    }
part_not_offered = { $target ->
        [unnamed] 那台电脑不提供“{ $part }”。
       *[other] { $target } 不提供“{ $part }”。
    }
part_restoring = { $target ->
        [unnamed] 那台电脑上的“{ $part }”的数据正在从备份中恢复。这可能需要几个小时。
       *[other] { $target } 上的“{ $part }”的数据正在从备份中恢复。这可能需要几个小时。
    }
part_starting = { $target ->
        [unnamed] 那台电脑上的“{ $part }”正在启动。
       *[other] { $target } 上的“{ $part }”正在启动。
    }
permissions_paused = { $computer ->
        [here] 你为所有电脑授予的权限暂时在这台电脑上不生效。它曾有一段时间不在你的账户中，需要先向你的另一台电脑询问，你在那之后是否撤销过权限。
        [unnamed] 你为所有电脑授予的权限暂时在那台电脑上不生效。它曾有一段时间不在你的账户中，需要先向你的另一台电脑询问，你在那之后是否撤销过权限。
       *[other] 你为所有电脑授予的权限暂时在 { $computer } 上不生效。它曾有一段时间不在你的账户中，需要先向你的另一台电脑询问，你在那之后是否撤销过权限。
    }
    .help = 请打开你的另一台电脑。
permissions_unread = { $computer ->
        [here] 你在另一台电脑上撤销的一项权限在这台电脑上可能仍然有效，因为自 { $since } 起，它一直无法读取你其他电脑上的更改。
        [unnamed] 你在别处撤销的一项权限在那台电脑上可能仍然有效，因为自 { $since } 起，它一直无法读取你其他电脑上的更改。
       *[other] 你在另一台电脑上撤销的一项权限在 { $computer } 上可能仍然有效，因为自 { $since } 起，它一直无法读取你其他电脑上的更改。
    }
    .help = 请确认你的主电脑已开机。如果已开机，请发送诊断报告。
permissions_wait_for_main = { $computer ->
        [here] { $target ->
                [unnamed] 这台电脑上的 { -cortexkit } 有些部分暂时无法使用你为所有电脑授予的权限，因为连接不上你的主电脑。
               *[other] 这台电脑上的 { -cortexkit } 有些部分暂时无法使用你为所有电脑授予的权限，因为连接不上你的主电脑 { $target }。
            }
        [unnamed] { $target ->
                [unnamed] 那台电脑上的 { -cortexkit } 有些部分暂时无法使用你为所有电脑授予的权限，因为连接不上你的主电脑。
               *[other] 那台电脑上的 { -cortexkit } 有些部分暂时无法使用你为所有电脑授予的权限，因为连接不上你的主电脑 { $target }。
            }
       *[other] { $target ->
                [unnamed] { $computer } 上的 { -cortexkit } 有些部分暂时无法使用你为所有电脑授予的权限，因为连接不上你的主电脑。
               *[other] { $computer } 上的 { -cortexkit } 有些部分暂时无法使用你为所有电脑授予的权限，因为连接不上你的主电脑 { $target }。
            }
    }
    .help = { $target ->
        [unnamed] 请给你的主电脑开机，并检查它的网络连接。
       *[other] 请给 { $target } 开机，并检查它的网络连接。
    }
phone_not_verified = { $computer ->
        [here] 该手机在这台电脑上已不再是已配对且通过验证的手机。
        [unnamed] 该手机在那台电脑上已不再是已配对且通过验证的手机。
       *[other] 该手机在 { $computer } 上已不再是已配对且通过验证的手机。
    }
    .help = 请重新配对。
port_moved = 端口 { $taken } 已被占用，因此“{ -connected-devices }”使用端口 { $used }。
    .help = 无需任何操作，除非你为原来的端口设置过防火墙规则。如果设置过，请更改那条规则。
remote_tools_off = { $computer ->
        [here] 这台电脑不能使用其他电脑上的工具，因为此功能已关闭。
        [unnamed] 那台电脑不能使用其他电脑上的工具，因为此功能已关闭。
       *[other] { $computer } 不能使用其他电脑上的工具，因为此功能已关闭。
    }
    .help = 你可以在“{ -connected-devices }”的设置中开启此功能。
removal_too_new = { $computer ->
        [here] 这台电脑读不出你撤销了哪项权限，因为撤销是在装有较新版本 CortexKit 的电脑上进行的。
        [unnamed] 那台电脑读不出你撤销了哪项权限，因为撤销是在装有较新版本 CortexKit 的电脑上进行的。
       *[other] { $computer } 读不出你撤销了哪项权限，因为撤销是在装有较新版本 CortexKit 的电脑上进行的。
    }
    .help = { $computer ->
        [here] 请更新这台电脑上的 CortexKit。在那之前，这项权限在这里可能仍然有效。
        [unnamed] 请更新版本较旧的那台电脑上的 CortexKit。在那之前，这项权限在那里可能仍然有效。
       *[other] 请更新 { $computer } 上的 CortexKit。在那之前，这项权限在那里可能仍然有效。
    }
removed_by_computer = { $target ->
        [unnamed] 那台电脑不再接受这台设备。
       *[other] { $target } 不再接受这台设备。
    }
    .help = 请将它们重新配对。
router_port_lost = 路由器不再让你的设备从外部直接连入，因此它们在外部时通过你的账户连接。
    .help = 请检查路由器的 UPnP 设置。
same_computer_id = { $target ->
        [unnamed] 那台电脑与你的另一台电脑 ID 相同。其中一台很可能是另一台的副本。
       *[other] { $target } 与你的另一台电脑 ID 相同。其中一台很可能是另一台的副本。
    }
    .help = 请在作为副本的电脑上从头设置 CortexKit。
saved_request_unreadable = { $computer ->
        [here] 这台电脑上保存了一条加入你账户的请求，但无法读取。
        [unnamed] 那台电脑上保存了一条加入你账户的请求，但无法读取。
       *[other] { $computer } 上保存了一条加入你账户的请求，但无法读取。
    }
    .help = { $computer ->
        [here] 请移除该请求，然后重新登录。
        [unnamed] 请在那台电脑上移除该请求，然后重新登录。
       *[other] 请在那台电脑上移除该请求，然后重新登录。
    }
settings_not_approved = 在你批准自己的设置之前，“{ -connected-devices }”使用默认设置。
    .help = 请查看并批准你的设置。
settings_refused = “{ -connected-devices }”的设置有错误，因此没有使用这些设置。
    .help = 请更正设置。
sharing_switch_gone = 那台设备已没有这个开关。
    .help = 请再看一下该设备。
sign_in_ending = { $computer ->
        [here] 你的 CortexKit 账户登录未能续期。登录将于 { DAY($at) } 失效。
        [unnamed] 那台电脑的 CortexKit 账户登录未能续期。登录将于 { DAY($at) } 失效。
       *[other] { $computer } 的 CortexKit 账户登录未能续期。登录将于 { DAY($at) } 失效。
    }
    .help = { $computer ->
        [here] 系统会自动再次尝试续期。如果登录已失效，请重新登录。
        [unnamed] 系统会自动再次尝试续期。如果登录已失效，请在那台电脑上重新登录。
       *[other] 系统会自动再次尝试续期。如果登录已失效，请在那台电脑上重新登录。
    }
sign_in_needed = { $computer ->
        [here] 这台电脑需要重新登录你的 CortexKit 账户。
        [unnamed] 那台电脑需要重新登录你的 CortexKit 账户。
       *[other] { $computer } 需要重新登录你的 CortexKit 账户。
    }
    .help = { $computer ->
        [here] 请重新登录。
        [unnamed] 请在那台电脑上重新登录。
       *[other] 请在那台电脑上重新登录。
    }
some_devices_cannot_connect = { $total } 台已配对的设备中有 { $count } 台无法连接。
    .help = 请查看各台设备，了解各自的原因。
still_starting = { $target ->
        [unnamed] 那台电脑上的 CortexKit 仍在启动。
       *[other] { $target } 上的 CortexKit 仍在启动。
    }
store_damaged = { $computer ->
        [here] 这台电脑上与你的已配对设备相关的数据已损坏或无法读取。
        [unnamed] 那台电脑上与你的已配对设备相关的数据已损坏或无法读取。
       *[other] { $computer } 上与你的已配对设备相关的数据已损坏或无法读取。
    }
    .help = 请用下方的命令修复这些数据。修复后，你的设备通常无需重新配对。如果数据无法修复，请打开链接查看处理方法。
store_log_large = “{ -connected-devices }”的数据库占用的空间远远超过所需。
    .help = 请重新启动“{ -connected-devices }”。
target_left_account = { $target ->
        [unnamed] 那台电脑已不在你的账户中。
       *[other] { $target } 已不在你的账户中。
    }
too_large = { $most ->
        [missing] 内容太大，无法通过这个连接传输。
       *[other] 内容太大，无法通过这个连接传输。最多 { $most }。
    }
too_many_unconfirmed = { $device ->
        [missing] { $target ->
                [unnamed] 那台电脑不再接受这台设备的更改，因为之前的更改中还有太多未经确认。
               *[other] { $target } 不再接受这台设备的更改，因为之前的更改中还有太多未经确认。
            }
        [unnamed] { $target ->
                [unnamed] 那台电脑无法再向另一台发送更改，因为之前的更改中还有太多未经确认。
               *[other] { $target } 不再接受那台电脑的更改，因为之前的更改中还有太多未经确认。
            }
       *[other] { $target ->
                [unnamed] 另一台电脑不再接受 { $device } 的更改，因为之前的更改中还有太多未经确认。
               *[other] { $target } 不再接受 { $device } 的更改，因为之前的更改中还有太多未经确认。
            }
    }
    .help = { $device ->
        [missing] 请让应用保持打开一分钟，以便确认这些更改。
        [unnamed] 请让那台电脑保持开机一分钟，以便确认这些更改。
       *[other] 请让 { $device } 保持开机一分钟，以便确认这些更改。
    }
too_much_at_once = { $target ->
        [unnamed] 与那台电脑同时进行的事情太多。
       *[other] 与 { $target } 同时进行的事情太多。
    }
    .help = 请稍等片刻。
unpaired_again = 一份较旧的设备列表被恢复了。你之前已取消配对的 { $count } 台设备因此再次被取消配对。
    .help = 如果你想使用其中的设备，请重新配对。
unpaired_device_fault = 一台尚未配对的设备无法连接。
    .help = 请查看该设备，了解原因。
unpaired_record_damaged = 已取消配对设备的记录已损坏或无法读取。在修复之前，无法从备份中恢复已配对的设备。其他功能都正常。
    .help = 请发送一份诊断报告，以便修复。
vault_too_old = “{ -connected-devices }”无法启动，因为“{ -credential-vault }”版本太旧。
    .help = 请更新“{ -credential-vault }”。
words_wrong = 输入的词与手机上显示的不一致。
    .help = 请用新的配对码重新开始。
work_not_confirmed = { $computer ->
        [here] 这台电脑现在所在的账户与之前不同。在你同意之前，这台电脑上的 Fonso 无法使用已保存的密钥和你之前授予的权限。
        [unnamed] 那台电脑现在所在的账户与之前不同。你在那台电脑上同意之前，那里的 Fonso 无法使用已保存的密钥和你之前授予的权限。
       *[other] { $computer } 现在所在的账户与之前不同。你在那里同意之前，那里的 Fonso 无法使用已保存的密钥和你之前授予的权限。
    }
    .help = { $computer ->
        [here] 没有删除任何内容。你同意后，这台电脑上的工作会继续。然后请重新配对之前账户中的设备。
        [unnamed] 没有删除任何内容。你在那台电脑上同意后，那里的工作会继续。然后请让之前账户中的设备重新与它配对。
       *[other] 没有删除任何内容。你在 { $computer } 上同意后，那里的工作会继续。然后请让之前账户中的设备重新与它配对。
    }
wrong_kind_of_device = 该设备与你选择的类型不同。
    .help = 请选择正确的类型，然后重新开始。

### Phrases: the texts of the card that a computer files after its return into the account

ask_until_then = 在此之前，{ $target } 上的 Fonso 每次都会询问你
back_in_account = { $target }，自 { DAY($since) } 起重新加入你的账户
could_not_reach = 无法连接
go_on_asking = { $target } 上的 Fonso 会继续每次都询问你，直到你的另一台电脑开机。
removed_allowed_again = 如果现在重新使用权限，你这段时间在另一台电脑上撤销的权限会在 { $target } 上重新生效，直到撤销权限的那台电脑开机
stop_asking = 对于你已允许用于所有电脑的事项，{ $target } 上的 Fonso 不再询问你
this_computer = 这台电脑
unreached_computers = { $computers }
use_permissions_again = 要重新使用适用于你所有电脑的权限吗？
use_permissions_here = 要允许 { $target } 上的 Fonso 使用适用于你所有电脑的权限吗？
use_them_now = 立即使用
wait_for_others = 等待其他电脑
what_can_happen = 可能发生的情况

### Phrases: the questions of "Verify it's you"

accept_new_account_key = { $computer ->
        [here] 要在这台电脑上接受你的 CortexKit 账户的新签名密钥吗？请仅在 CortexKit 支持人员要求你这样做时确认。否则，可能有人在冒充账户服务。
        [unnamed] 要在你的一台电脑上接受你的 CortexKit 账户的新签名密钥吗？请仅在 CortexKit 支持人员要求你这样做时确认。否则，可能有人在冒充账户服务。
       *[other] 要在 { $computer } 上接受你的 CortexKit 账户的新签名密钥吗？请仅在 CortexKit 支持人员要求你这样做时确认。否则，可能有人在冒充账户服务。
    }
add_computer_that_may_add = { $network ->
        [other] { $replacement ->
                [yes] 要将“{ $name }”添加到你的账户吗？{ $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及其他电脑协同工作。以后它还可以添加其他电脑。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及其他电脑协同工作。以后它还可以添加其他电脑。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及其他电脑协同工作。以后它还可以添加其他电脑。
                                    }
                               *[other] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] 它可以使用你的登录状态和密钥，并与这台电脑协同工作。以后它还可以添加其他电脑。
                                [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑协同工作。以后它还可以添加其他电脑。
                               *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 协同工作。以后它还可以添加其他电脑。
                            }
                    }它在另一个网络中，因此需要等待 10 分钟。{ $replaces ->
                        [missing] 它将替换之前的一个条目。
                       *[other] 它将替换之前的条目“{ $replaces }”。
                    }
               *[no] 要将“{ $name }”添加到你的账户吗？{ $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及其他电脑协同工作。以后它还可以添加其他电脑。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及其他电脑协同工作。以后它还可以添加其他电脑。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及其他电脑协同工作。以后它还可以添加其他电脑。
                                    }
                               *[other] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] 它可以使用你的登录状态和密钥，并与这台电脑协同工作。以后它还可以添加其他电脑。
                                [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑协同工作。以后它还可以添加其他电脑。
                               *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 协同工作。以后它还可以添加其他电脑。
                            }
                    }它在另一个网络中，因此需要等待 10 分钟。
            }
       *[same] { $replacement ->
                [yes] 要将“{ $name }”添加到你的账户吗？{ $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及其他电脑协同工作。以后它还可以添加其他电脑。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及其他电脑协同工作。以后它还可以添加其他电脑。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及其他电脑协同工作。以后它还可以添加其他电脑。
                                    }
                               *[other] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] 它可以使用你的登录状态和密钥，并与这台电脑协同工作。以后它还可以添加其他电脑。
                                [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑协同工作。以后它还可以添加其他电脑。
                               *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 协同工作。以后它还可以添加其他电脑。
                            }
                    }{ $replaces ->
                        [missing] 它将替换之前的一个条目。
                       *[other] 它将替换之前的条目“{ $replaces }”。
                    }
               *[no] 要将“{ $name }”添加到你的账户吗？{ $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及其他电脑协同工作。以后它还可以添加其他电脑。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及其他电脑协同工作。以后它还可以添加其他电脑。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及其他电脑协同工作。以后它还可以添加其他电脑。
                                    }
                               *[other] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及另外 { $others } 台电脑协同工作。以后它还可以添加其他电脑。
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] 它可以使用你的登录状态和密钥，并与这台电脑协同工作。以后它还可以添加其他电脑。
                                [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑协同工作。以后它还可以添加其他电脑。
                               *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 协同工作。以后它还可以添加其他电脑。
                            }
                    }
            }
    }
add_computer_to_account = { $network ->
        [other] { $replacement ->
                [yes] 要将“{ $name }”添加到你的账户吗？{ $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及其他电脑协同工作。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及其他电脑协同工作。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及其他电脑协同工作。
                                    }
                               *[other] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及另外 { $others } 台电脑协同工作。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及另外 { $others } 台电脑协同工作。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及另外 { $others } 台电脑协同工作。
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] 它可以使用你的登录状态和密钥，并与这台电脑协同工作。
                                [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑协同工作。
                               *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 协同工作。
                            }
                    }它不在你的网络中，因此必须等待 10 分钟。{ $replaces ->
                        [missing] 它将替换之前的一个条目。
                       *[other] 它将替换之前的条目“{ $replaces }”。
                    }
               *[no] 要将“{ $name }”添加到你的账户吗？{ $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及其他电脑协同工作。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及其他电脑协同工作。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及其他电脑协同工作。
                                    }
                               *[other] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及另外 { $others } 台电脑协同工作。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及另外 { $others } 台电脑协同工作。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及另外 { $others } 台电脑协同工作。
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] 它可以使用你的登录状态和密钥，并与这台电脑协同工作。
                                [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑协同工作。
                               *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 协同工作。
                            }
                    }它不在你的网络中，因此必须等待 10 分钟。
            }
       *[same] { $replacement ->
                [yes] 要将“{ $name }”添加到你的账户吗？{ $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及其他电脑协同工作。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及其他电脑协同工作。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及其他电脑协同工作。
                                    }
                               *[other] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及另外 { $others } 台电脑协同工作。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及另外 { $others } 台电脑协同工作。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及另外 { $others } 台电脑协同工作。
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] 它可以使用你的登录状态和密钥，并与这台电脑协同工作。
                                [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑协同工作。
                               *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 协同工作。
                            }
                    }{ $replaces ->
                        [missing] 它将替换之前的一个条目。
                       *[other] 它将替换之前的条目“{ $replaces }”。
                    }
               *[no] 要将“{ $name }”添加到你的账户吗？{ $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及其他电脑协同工作。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及其他电脑协同工作。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及其他电脑协同工作。
                                    }
                               *[other] { $computer ->
                                        [here] 它可以使用你的登录状态和密钥，并与这台电脑以及另外 { $others } 台电脑协同工作。
                                        [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑以及另外 { $others } 台电脑协同工作。
                                       *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 以及另外 { $others } 台电脑协同工作。
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] 它可以使用你的登录状态和密钥，并与这台电脑协同工作。
                                [unnamed] 它可以使用你的登录状态和密钥，并与请求批准的电脑协同工作。
                               *[other] 它可以使用你的登录状态和密钥，并与 { $computer } 协同工作。
                            }
                    }
            }
    }
allow_alfonso_to_answer_approvals = { $computer ->
        [here] 要允许这台电脑上的 Alfonso 回答来自“{ $target }”的批准请求吗？
        [unnamed] 要允许你的一台电脑上的 Alfonso 回答来自“{ $target }”的批准请求吗？
       *[other] 要允许 { $computer } 上的 Alfonso 回答来自“{ $target }”的批准请求吗？
    }
allow_device_actions = { $availability ->
        [future_unlisted] { $computer ->
                [here] 要允许“{ $device }”在这些操作可用后，在这台电脑上使用它们吗？
                [unnamed] 要允许“{ $device }”在这些操作可用后，在你的一台电脑上使用它们吗？
               *[other] 要允许“{ $device }”在这些操作可用后，在 { $computer } 上使用它们吗？
            }
        [future_listed] { $actions ->
                [missing] { $computer ->
                        [here] 要允许“{ $device }”在这些操作可用后，在这台电脑上使用它们吗？
                        [unnamed] 要允许“{ $device }”在这些操作可用后，在你的一台电脑上使用它们吗？
                       *[other] 要允许“{ $device }”在这些操作可用后，在 { $computer } 上使用它们吗？
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] 要允许“{ $device }”在以下操作可用后，在这台电脑上使用它们吗：{ $actions }？
                                [unnamed] 要允许“{ $device }”在以下操作可用后，在你的一台电脑上使用它们吗：{ $actions }？
                               *[other] 要允许“{ $device }”在以下操作可用后，在 { $computer } 上使用它们吗：{ $actions }？
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] 要允许“{ $device }”在以下操作可用后，在这台电脑上使用它们吗：{ $actions }，以及其他操作？
                                        [unnamed] 要允许“{ $device }”在以下操作可用后，在你的一台电脑上使用它们吗：{ $actions }，以及其他操作？
                                       *[other] 要允许“{ $device }”在以下操作可用后，在 { $computer } 上使用它们吗：{ $actions }，以及其他操作？
                                    }
                               *[other] { $computer ->
                                        [here] 要允许“{ $device }”在以下操作可用后，在这台电脑上使用它们吗：{ $actions }，以及另外 { $more } 项？
                                        [unnamed] 要允许“{ $device }”在以下操作可用后，在你的一台电脑上使用它们吗：{ $actions }，以及另外 { $more } 项？
                                       *[other] 要允许“{ $device }”在以下操作可用后，在 { $computer } 上使用它们吗：{ $actions }，以及另外 { $more } 项？
                                    }
                            }
                       *[no] { $computer ->
                                [here] 要允许“{ $device }”在以下操作可用后，在这台电脑上使用它们吗：{ $actions }？
                                [unnamed] 要允许“{ $device }”在以下操作可用后，在你的一台电脑上使用它们吗：{ $actions }？
                               *[other] 要允许“{ $device }”在以下操作可用后，在 { $computer } 上使用它们吗：{ $actions }？
                            }
                    }
            }
       *[available] { $actions ->
                [missing] { $computer ->
                        [here] 要重新允许“{ $device }”在这台电脑上这样做吗？
                        [unnamed] 要重新允许“{ $device }”在你的一台电脑上这样做吗？
                       *[other] 要重新允许“{ $device }”在 { $computer } 上这样做吗？
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] 要重新允许“{ $device }”在这台电脑上执行以下操作吗：{ $actions }？
                                [unnamed] 要重新允许“{ $device }”在你的一台电脑上执行以下操作吗：{ $actions }？
                               *[other] 要重新允许“{ $device }”在 { $computer } 上执行以下操作吗：{ $actions }？
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] 要重新允许“{ $device }”在这台电脑上执行以下操作吗：{ $actions }，以及其他操作？
                                        [unnamed] 要重新允许“{ $device }”在你的一台电脑上执行以下操作吗：{ $actions }，以及其他操作？
                                       *[other] 要重新允许“{ $device }”在 { $computer } 上执行以下操作吗：{ $actions }，以及其他操作？
                                    }
                               *[other] { $computer ->
                                        [here] 要重新允许“{ $device }”在这台电脑上执行以下操作吗：{ $actions }，以及另外 { $more } 项？
                                        [unnamed] 要重新允许“{ $device }”在你的一台电脑上执行以下操作吗：{ $actions }，以及另外 { $more } 项？
                                       *[other] 要重新允许“{ $device }”在 { $computer } 上执行以下操作吗：{ $actions }，以及另外 { $more } 项？
                                    }
                            }
                       *[no] { $computer ->
                                [here] 要重新允许“{ $device }”在这台电脑上执行以下操作吗：{ $actions }？
                                [unnamed] 要重新允许“{ $device }”在你的一台电脑上执行以下操作吗：{ $actions }？
                               *[other] 要重新允许“{ $device }”在 { $computer } 上执行以下操作吗：{ $actions }？
                            }
                    }
            }
    }
allow_device_sign_ins_and_keys = { $identity ->
        [named] { $device ->
                [missing] { $computer ->
                        [here] 要允许密钥为 { $key } 的设备在这台电脑上使用登录凭据和密钥吗？
                        [unnamed] 要允许密钥为 { $key } 的设备在你的一台电脑上使用登录凭据和密钥吗？
                       *[other] 要允许密钥为 { $key } 的设备在 { $computer } 上使用登录凭据和密钥吗？
                    }
               *[other] { $computer ->
                        [here] 要允许“{ $device }”（密钥 { $key }）在这台电脑上使用登录凭据和密钥吗？
                        [unnamed] 要允许“{ $device }”（密钥 { $key }）在你的一台电脑上使用登录凭据和密钥吗？
                       *[other] 要允许“{ $device }”（密钥 { $key }）在 { $computer } 上使用登录凭据和密钥吗？
                    }
            }
       *[key_only] { $computer ->
                [here] 要允许密钥为 { $key } 的设备在这台电脑上使用登录凭据和密钥吗？
                [unnamed] 要允许密钥为 { $key } 的设备在你的一台电脑上使用登录凭据和密钥吗？
               *[other] 要允许密钥为 { $key } 的设备在 { $computer } 上使用登录凭据和密钥吗？
            }
    }
allow_named_computer_to_add_devices = { $kinds ->
        [all] { $computer ->
                [here] 要允许“{ $target }”（密钥 { $key }）向这台电脑添加新的手机、桌面应用和电脑吗？之后，手机和桌面应用可以在这里进行确认。电脑的共享方式与你手动配对的电脑相同。
                [unnamed] 要允许“{ $target }”（密钥 { $key }）向你的一台电脑添加新的手机、桌面应用和电脑吗？之后，手机和桌面应用可以在那台电脑上进行确认。电脑的共享方式与你手动配对的电脑相同。
               *[other] 要允许“{ $target }”（密钥 { $key }）向 { $computer } 添加新的手机、桌面应用和电脑吗？之后，手机和桌面应用可以在 { $computer } 上进行确认。电脑的共享方式与你手动配对的电脑相同。
            }
        [phones_and_desktops] { $computer ->
                [here] 要允许“{ $target }”（密钥 { $key }）向这台电脑添加新的手机和桌面应用吗？之后，这些手机和桌面应用可以在这里进行确认。
                [unnamed] 要允许“{ $target }”（密钥 { $key }）向你的一台电脑添加新的手机和桌面应用吗？之后，这些手机和桌面应用可以在那台电脑上进行确认。
               *[other] 要允许“{ $target }”（密钥 { $key }）向 { $computer } 添加新的手机和桌面应用吗？之后，这些手机和桌面应用可以在 { $computer } 上进行确认。
            }
        [phones_and_computers] { $computer ->
                [here] 要允许“{ $target }”（密钥 { $key }）向这台电脑添加新的手机和电脑吗？之后，手机可以在这里进行确认。电脑的共享方式与你手动配对的电脑相同。
                [unnamed] 要允许“{ $target }”（密钥 { $key }）向你的一台电脑添加新的手机和电脑吗？之后，手机可以在那台电脑上进行确认。电脑的共享方式与你手动配对的电脑相同。
               *[other] 要允许“{ $target }”（密钥 { $key }）向 { $computer } 添加新的手机和电脑吗？之后，手机可以在 { $computer } 上进行确认。电脑的共享方式与你手动配对的电脑相同。
            }
        [desktops_and_computers] { $computer ->
                [here] 要允许“{ $target }”（密钥 { $key }）向这台电脑添加新的桌面应用和电脑吗？之后，桌面应用可以在这里进行确认。电脑的共享方式与你手动配对的电脑相同。
                [unnamed] 要允许“{ $target }”（密钥 { $key }）向你的一台电脑添加新的桌面应用和电脑吗？之后，桌面应用可以在那台电脑上进行确认。电脑的共享方式与你手动配对的电脑相同。
               *[other] 要允许“{ $target }”（密钥 { $key }）向 { $computer } 添加新的桌面应用和电脑吗？之后，桌面应用可以在 { $computer } 上进行确认。电脑的共享方式与你手动配对的电脑相同。
            }
        [phones] { $computer ->
                [here] 要允许“{ $target }”（密钥 { $key }）向这台电脑添加新的手机吗？之后，这些手机可以在这里进行确认。
                [unnamed] 要允许“{ $target }”（密钥 { $key }）向你的一台电脑添加新的手机吗？之后，这些手机可以在那台电脑上进行确认。
               *[other] 要允许“{ $target }”（密钥 { $key }）向 { $computer } 添加新的手机吗？之后，这些手机可以在 { $computer } 上进行确认。
            }
        [desktops] { $computer ->
                [here] 要允许“{ $target }”（密钥 { $key }）向这台电脑添加新的桌面应用吗？之后，这些桌面应用可以在这里进行确认。
                [unnamed] 要允许“{ $target }”（密钥 { $key }）向你的一台电脑添加新的桌面应用吗？之后，这些桌面应用可以在那台电脑上进行确认。
               *[other] 要允许“{ $target }”（密钥 { $key }）向 { $computer } 添加新的桌面应用吗？之后，这些桌面应用可以在 { $computer } 上进行确认。
            }
       *[computers] { $computer ->
                [here] 要允许“{ $target }”（密钥 { $key }）向这台电脑添加新的电脑吗？这些电脑的共享方式与你手动配对的电脑相同。
                [unnamed] 要允许“{ $target }”（密钥 { $key }）向你的一台电脑添加新的电脑吗？这些电脑的共享方式与你手动配对的电脑相同。
               *[other] 要允许“{ $target }”（密钥 { $key }）向 { $computer } 添加新的电脑吗？这些电脑的共享方式与你手动配对的电脑相同。
            }
    }
allow_sharing_switch = { $computer ->
        [here] 要允许“{ $target }”（密钥 { $key }）在这台电脑上执行“{ $switch }”中的操作（{ $count } 项）吗？
        [unnamed] 要允许“{ $target }”（密钥 { $key }）在你的一台电脑上执行“{ $switch }”中的操作（{ $count } 项）吗？
       *[other] 要允许“{ $target }”（密钥 { $key }）在 { $computer } 上执行“{ $switch }”中的操作（{ $count } 项）吗？
    }
allow_unnamed_computer_to_add_devices = { $devices ->
        [none] { $computers ->
                [yes] { $computer ->
                        [here] 要允许密钥为 { $key } 的电脑在这里添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。
                        [unnamed] 要允许密钥为 { $key } 的电脑在你的一台电脑上添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。
                       *[other] 要允许密钥为 { $key } 的电脑在 { $computer } 上添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。
                    }
               *[no] { $computer ->
                        [here] 要允许密钥为 { $key } 的电脑在这里添加其他电脑吗？
                        [unnamed] 要允许密钥为 { $key } 的电脑在你的一台电脑上添加其他电脑吗？
                       *[other] 要允许密钥为 { $key } 的电脑在 { $computer } 上添加其他电脑吗？
                    }
            }
        [phones] { $computers ->
                [yes] { $computer ->
                        [here] 要允许密钥为 { $key } 的电脑为这台电脑确认新的手机吗？之后，这些手机可以在这里进行确认。还要允许密钥为 { $key } 的电脑添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。一次同意即允许这两项。
                        [unnamed] 要允许密钥为 { $key } 的电脑为你的一台电脑确认新的手机吗？之后，这些手机可以在那台电脑上进行确认。还要允许密钥为 { $key } 的电脑添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。一次同意即允许这两项。
                       *[other] 要允许密钥为 { $key } 的电脑为 { $computer } 确认新的手机吗？之后，这些手机可以在 { $computer } 上进行确认。还要允许密钥为 { $key } 的电脑添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。一次同意即允许这两项。
                    }
               *[no] { $computer ->
                        [here] 要允许密钥为 { $key } 的电脑为这台电脑确认新的手机吗？之后，这些手机可以在这里进行确认。
                        [unnamed] 要允许密钥为 { $key } 的电脑为你的一台电脑确认新的手机吗？之后，这些手机可以在那台电脑上进行确认。
                       *[other] 要允许密钥为 { $key } 的电脑为 { $computer } 确认新的手机吗？之后，这些手机可以在 { $computer } 上进行确认。
                    }
            }
        [desktops] { $computers ->
                [yes] { $computer ->
                        [here] 要允许密钥为 { $key } 的电脑为这台电脑确认新的桌面应用吗？之后，这些桌面应用可以在这里进行确认。还要允许密钥为 { $key } 的电脑添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。一次同意即允许这两项。
                        [unnamed] 要允许密钥为 { $key } 的电脑为你的一台电脑确认新的桌面应用吗？之后，这些桌面应用可以在那台电脑上进行确认。还要允许密钥为 { $key } 的电脑添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。一次同意即允许这两项。
                       *[other] 要允许密钥为 { $key } 的电脑为 { $computer } 确认新的桌面应用吗？之后，这些桌面应用可以在 { $computer } 上进行确认。还要允许密钥为 { $key } 的电脑添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。一次同意即允许这两项。
                    }
               *[no] { $computer ->
                        [here] 要允许密钥为 { $key } 的电脑为这台电脑确认新的桌面应用吗？之后，这些桌面应用可以在这里进行确认。
                        [unnamed] 要允许密钥为 { $key } 的电脑为你的一台电脑确认新的桌面应用吗？之后，这些桌面应用可以在那台电脑上进行确认。
                       *[other] 要允许密钥为 { $key } 的电脑为 { $computer } 确认新的桌面应用吗？之后，这些桌面应用可以在 { $computer } 上进行确认。
                    }
            }
       *[phones_and_desktops] { $computers ->
                [yes] { $computer ->
                        [here] 要允许密钥为 { $key } 的电脑为这台电脑确认新的手机和桌面应用吗？之后，这些手机和桌面应用可以在这里进行确认。还要允许密钥为 { $key } 的电脑添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。一次同意即允许这两项。
                        [unnamed] 要允许密钥为 { $key } 的电脑为你的一台电脑确认新的手机和桌面应用吗？之后，这些手机和桌面应用可以在那台电脑上进行确认。还要允许密钥为 { $key } 的电脑添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。一次同意即允许这两项。
                       *[other] 要允许密钥为 { $key } 的电脑为 { $computer } 确认新的手机和桌面应用吗？之后，这些手机和桌面应用可以在 { $computer } 上进行确认。还要允许密钥为 { $key } 的电脑添加其他电脑吗？所添加电脑的共享方式与你手动配对的电脑相同。一次同意即允许这两项。
                    }
               *[no] { $computer ->
                        [here] 要允许密钥为 { $key } 的电脑为这台电脑确认新的手机和桌面应用吗？之后，这些手机和桌面应用可以在这里进行确认。
                        [unnamed] 要允许密钥为 { $key } 的电脑为你的一台电脑确认新的手机和桌面应用吗？之后，这些手机和桌面应用可以在那台电脑上进行确认。
                       *[other] 要允许密钥为 { $key } 的电脑为 { $computer } 确认新的手机和桌面应用吗？之后，这些手机和桌面应用可以在 { $computer } 上进行确认。
                    }
            }
    }
choose_computer_hub = { $choice ->
        [set] { $target ->
                [missing] 将一台电脑设为你所有电脑的主电脑吗？
               *[other] 将“{ $target }”设为你所有电脑的主电脑吗？
            }
        [rejoin] { $target ->
                [missing] { $computer ->
                        [here] 从现在起让这台电脑与另一台电脑保持同步吗？你的其他电脑不受影响。
                        [unnamed] 从现在起让请求批准的电脑与另一台电脑保持同步吗？你的其他电脑不受影响。
                       *[other] 从现在起让 { $computer } 与另一台电脑保持同步吗？你的其他电脑不受影响。
                    }
               *[other] { $computer ->
                        [here] 从现在起让这台电脑与“{ $target }”保持同步吗？你的其他电脑不受影响。
                        [unnamed] 从现在起让请求批准的电脑与“{ $target }”保持同步吗？你的其他电脑不受影响。
                       *[other] 从现在起让 { $computer } 与“{ $target }”保持同步吗？你的其他电脑不受影响。
                    }
            }
        [rejoin_unnamed] { $computer ->
                [here] 从现在起让这台电脑与另一台电脑保持同步吗？你的其他电脑不受影响。
                [unnamed] 从现在起让请求批准的电脑与另一台电脑保持同步吗？你的其他电脑不受影响。
               *[other] 从现在起让 { $computer } 与另一台电脑保持同步吗？你的其他电脑不受影响。
            }
        [leave] { $target ->
                [missing] { $computer ->
                        [here] 放弃让这台电脑与另一台电脑同步吗？它会继续使用之前的内容。你的其他电脑不受影响。
                        [unnamed] 放弃让请求批准的电脑与另一台电脑同步吗？它会继续使用之前的内容。你的其他电脑不受影响。
                       *[other] 放弃让 { $computer } 与另一台电脑同步吗？它会继续使用之前的内容。你的其他电脑不受影响。
                    }
               *[other] { $computer ->
                        [here] 放弃让这台电脑与“{ $target }”同步吗？它会继续使用之前的内容。你的其他电脑不受影响。
                        [unnamed] 放弃让请求批准的电脑与“{ $target }”同步吗？它会继续使用之前的内容。你的其他电脑不受影响。
                       *[other] 放弃让 { $computer } 与“{ $target }”同步吗？它会继续使用之前的内容。你的其他电脑不受影响。
                    }
            }
        [leave_unnamed] { $computer ->
                [here] 放弃让这台电脑与另一台电脑同步吗？它会继续使用之前的内容。你的其他电脑不受影响。
                [unnamed] 放弃让请求批准的电脑与另一台电脑同步吗？它会继续使用之前的内容。你的其他电脑不受影响。
               *[other] 放弃让 { $computer } 与另一台电脑同步吗？它会继续使用之前的内容。你的其他电脑不受影响。
            }
       *[clear] 改为不设主电脑吗？之后你的电脑不会保持同步。
    }
confirm_pairing_with_other_computer = 要把“{ $device }”（{ $platform ->
        [ios] iOS
        [android] Android
        [macos] macOS
        [windows] Windows
        [linux] Linux
       *[unknown] 未知系统
    }，密钥 { $key }）与“{ $target }”配对吗？请仅在“{ $device }”上显示代码 { $digits } 时确认。{ $class ->
        [phone] 该设备会在“{ $target }”上获得手机的标准访问权限。要使用登录凭据和密钥，还需要在“{ $target }”上确认。
       *[app] 该设备会在“{ $target }”上获得桌面应用的标准访问权限。要使用登录凭据和密钥，可能还需要在“{ $target }”上确认。
    }
give_device_more_operations = 要让“{ $device }”再多使用 { $count } 项操作吗？
give_future_devices_more_operations = { $class ->
        [phone] 要通过“{ $group }”组，让其他电脑添加的手机再多使用 { $count } 项操作吗？
       *[app] 要通过“{ $group }”组，让其他电脑添加的桌面应用再多使用 { $count } 项操作吗？
    }
give_group_operation = { $grant ->
        [share_sheet] 要在共享菜单中为“{ $group }”组再增加 1 项操作吗：{ $operation }？
       *[operation] 要为“{ $group }”组再增加 1 项操作吗：{ $operation }？
    }{ $used_by ->
        [future] 使用该组的是其他电脑添加的设备。
        [current_and_future] { $devices ->
                [missing] 使用该组的设备：你的一些设备，以及其他电脑添加的设备。
               *[other] { $has_more ->
                        [missing] 使用该组的设备：{ $devices }，以及其他电脑添加的设备。
                        [yes] { $more ->
                                [missing] 使用该组的设备：{ $devices }、更多设备，以及其他电脑添加的设备。
                               *[other] 使用该组的设备：{ $devices }、另外 { $more } 台设备，以及其他电脑添加的设备。
                            }
                       *[no] 使用该组的设备：{ $devices }，以及其他电脑添加的设备。
                    }
            }
       *[current] { $devices ->
                [missing] 使用该组的设备：你的一些设备。
               *[other] { $has_more ->
                        [missing] 使用该组的设备：{ $devices }。
                        [yes] { $more ->
                                [missing] 使用该组的设备：{ $devices }，以及更多设备。
                               *[other] 使用该组的设备：{ $devices }，以及另外 { $more } 台设备。
                            }
                       *[no] 使用该组的设备：{ $devices }。
                    }
            }
    }
introduce_two_computers = { $computer ->
        [here] 要把“{ $left }”和“{ $right }”相互配对吗？之后，这台电脑会分别为它们担保。它们的共享方式与你手动配对的电脑相同。
        [unnamed] 要把“{ $left }”和“{ $right }”相互配对吗？之后，你的另一台电脑会分别为它们担保。它们的共享方式与你手动配对的电脑相同。
       *[other] 要把“{ $left }”和“{ $right }”相互配对吗？之后，{ $computer } 会分别为它们担保。它们的共享方式与你手动配对的电脑相同。
    }
join_computer_to_account = 要允许电脑“{ $device }”（{ $platform }）加入你的账户并连接你的其他设备吗？
join_device_to_account = 要允许“{ $device }”（{ $platform }）加入你的账户吗？
keep_account_device = { $request ->
        [sign_in] 要让“{ $device }”（{ $platform }）的登录保持不变吗？有人请求更换这个登录。
       *[membership] 要把“{ $device }”（{ $platform }）保留在你的账户中吗？有人请求移除这台设备。
    }
keep_replaced_computer = { $identity ->
        [named] { $target ->
                [missing] { $computer ->
                        [here] 要把这台电脑作为一台新电脑保留下来吗？你的另一台电脑接管的 Fonso 和登录凭据会留在那里。
                        [unnamed] 要把你的一台电脑作为一台新电脑保留下来吗？你的另一台电脑接管的 Fonso 和登录凭据会留在那里。
                       *[other] 要把 { $computer } 作为一台新电脑保留下来吗？你的另一台电脑接管的 Fonso 和登录凭据会留在那里。
                    }
               *[other] { $computer ->
                        [here] 要把这台电脑作为一台新电脑保留下来吗？{ $target } 接管的 Fonso 和登录凭据会留在那里。
                        [unnamed] 要把你的一台电脑作为一台新电脑保留下来吗？{ $target } 接管的 Fonso 和登录凭据会留在那里。
                       *[other] 要把 { $computer } 作为一台新电脑保留下来吗？{ $target } 接管的 Fonso 和登录凭据会留在那里。
                    }
            }
       *[unnamed] { $computer ->
                [here] 要把这台电脑作为一台新电脑保留下来吗？你的另一台电脑接管的 Fonso 和登录凭据会留在那里。
                [unnamed] 要把你的一台电脑作为一台新电脑保留下来吗？你的另一台电脑接管的 Fonso 和登录凭据会留在那里。
               *[other] 要把 { $computer } 作为一台新电脑保留下来吗？你的另一台电脑接管的 Fonso 和登录凭据会留在那里。
            }
    }
keep_work_in_new_account = { $computer ->
        [here] 这台电脑之前在另一个 CortexKit 账户中。要保留这台电脑上的聊天、项目、已保存的密钥和权限，并在这里用新账户继续吗？
        [unnamed] 请求批准的电脑之前在另一个 CortexKit 账户中。要保留那台电脑上的聊天、项目、已保存的密钥和权限，并在那里用新账户继续吗？
       *[other] { $computer } 之前在另一个 CortexKit 账户中。要保留那台电脑上的聊天、项目、已保存的密钥和权限，并在那里用新账户继续吗？
    }
leave_account_keeps_keys = { $main ->
        [yes] { $last_approver ->
                [yes] 要将“{ $target }”从你的账户中移除吗？它的所有配对都会解除，共享的登录状态也会失效。已保存的密钥会留在该电脑上。它是你其他电脑的主电脑。此后，没有任何设备可以批准新设备。
               *[no] 要将“{ $target }”从你的账户中移除吗？它的所有配对都会解除，共享的登录状态也会失效。已保存的密钥会留在该电脑上。它是你其他电脑的主电脑。
            }
       *[no] { $last_approver ->
                [yes] 要将“{ $target }”从你的账户中移除吗？它的所有配对都会解除，共享的登录状态也会失效。已保存的密钥会留在该电脑上。此后，没有任何设备可以批准新设备。
               *[no] 要将“{ $target }”从你的账户中移除吗？它的所有配对都会解除，共享的登录状态也会失效。已保存的密钥会留在该电脑上。
            }
    }
leave_account_on_this_computer = { $main ->
        [yes] { $last_approver ->
                [yes] 要将“{ $target }”从你的账户中移除吗？它会失去共享的登录状态和密钥，所有配对也都会解除。它是你其他电脑的主电脑。此后，没有任何设备可以批准新设备。
               *[no] 要将“{ $target }”从你的账户中移除吗？它会失去共享的登录状态和密钥，所有配对也都会解除。它是你其他电脑的主电脑。
            }
       *[no] { $last_approver ->
                [yes] 要将“{ $target }”从你的账户中移除吗？它会失去共享的登录状态和密钥，所有配对也都会解除。此后，没有任何设备可以批准新设备。
               *[no] 要将“{ $target }”从你的账户中移除吗？它会失去共享的登录状态和密钥，所有配对也都会解除。
            }
    }
pair_approved_computer = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”已同意添加“{ $target }”。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
                        [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”已同意添加“{ $target }”。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
                       *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”已同意添加“{ $target }”。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
                    }
               *[other] 要把“{ $local_computer }”与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”已同意添加“{ $target }”。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
            }
       *[this_computer] { $computer ->
                [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”已同意添加“{ $target }”。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
                [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”已同意添加“{ $target }”。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
               *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”已同意添加“{ $target }”。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
            }
    }
pair_computer = { $access ->
        [add_devices] { $computer ->
                [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？之后，“{ $target }”可以添加你的手机和 Alfonso。手机和 Alfonso 可以在这里使用登录凭据和密钥，并进行确认。
                [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对吗？之后，“{ $target }”可以添加你的手机和 Alfonso。手机和 Alfonso 可以在那台电脑上使用登录凭据和密钥，并进行确认。
               *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对吗？之后，“{ $target }”可以添加你的手机和 Alfonso。手机和 Alfonso 可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
            }
        [add_devices_and_computers] { $computer ->
                [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？之后，“{ $target }”可以添加其他电脑，这些电脑的共享方式与“{ $target }”相同。“{ $target }”还可以添加手机和 Alfonso。手机和 Alfonso 可以在这里使用登录凭据和密钥，并进行确认。
                [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对吗？之后，“{ $target }”可以添加其他电脑，这些电脑的共享方式与“{ $target }”相同。“{ $target }”还可以添加手机和 Alfonso。手机和 Alfonso 可以在那台电脑上使用登录凭据和密钥，并进行确认。
               *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对吗？之后，“{ $target }”可以添加其他电脑，这些电脑的共享方式与“{ $target }”相同。“{ $target }”还可以添加手机和 Alfonso。手机和 Alfonso 可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
            }
        [add_computers] { $computer ->
                [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？之后，“{ $target }”可以在这里添加其他电脑。所添加电脑的共享方式与你手动配对的电脑相同。
                [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对吗？之后，“{ $target }”可以在那台电脑上添加其他电脑。所添加电脑的共享方式与你手动配对的电脑相同。
               *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对吗？之后，“{ $target }”可以在 { $computer } 上添加其他电脑。所添加电脑的共享方式与你手动配对的电脑相同。
            }
        [alfonso_and_add_computers] { $answers ->
                [missing] { $computer ->
                        [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。“{ $target }”可以在这里添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                        [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。“{ $target }”可以在那台电脑上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                       *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。“{ $target }”可以在 { $computer } 上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                    }
                [yes] { $computer ->
                        [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。“{ $target }”可以在这里添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                        [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。“{ $target }”可以在那台电脑上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                       *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。“{ $target }”可以在 { $computer } 上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                    }
               *[no] { $computer ->
                        [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。“{ $target }”可以在这里添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                        [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。“{ $target }”可以在那台电脑上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                       *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。“{ $target }”可以在 { $computer } 上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                    }
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。
                        [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。
                       *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。
                    }
                [yes] { $computer ->
                        [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。
                        [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。
                       *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。
                    }
               *[no] { $computer ->
                        [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。
                        [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。
                       *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对吗？之后，Alfonso 可以使用“{ $target }”。
                    }
            }
       *[pair_only] { $computer ->
                [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？
                [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对吗？
               *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对吗？
            }
    }{ $introduces ->
        [some] { $others ->
                [missing] 这样，“{ $target }”也会与你的其他电脑配对。请仅在两台电脑都显示代码 { $digits } 时确认。
                [1] 这样，“{ $target }”也会与你的另一台电脑配对。请仅在两台电脑都显示代码 { $digits } 时确认。
               *[other] 这样，“{ $target }”也会与你的另外 { $others } 台电脑配对。请仅在两台电脑都显示代码 { $digits } 时确认。
            }
       *[none] 请仅在两台电脑都显示代码 { $digits } 时确认。
    }
pair_computer_replacing = { $access ->
        [add_devices] { $computer ->
                [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，“{ $target }”可以添加你的手机和 Alfonso。手机和 Alfonso 可以在这里使用登录凭据和密钥，并进行确认。
                [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，“{ $target }”可以添加你的手机和 Alfonso。手机和 Alfonso 可以在那台电脑上使用登录凭据和密钥，并进行确认。
               *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，“{ $target }”可以添加你的手机和 Alfonso。手机和 Alfonso 可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
            }
        [add_computers] { $computer ->
                [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，“{ $target }”可以在这里添加其他电脑。所添加电脑的共享方式与你手动配对的电脑相同。
                [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，“{ $target }”可以在那台电脑上添加其他电脑。所添加电脑的共享方式与你手动配对的电脑相同。
               *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，“{ $target }”可以在 { $computer } 上添加其他电脑。所添加电脑的共享方式与你手动配对的电脑相同。
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”。
                        [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”。
                       *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”。
                    }
                [yes] { $computer ->
                        [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。
                        [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。
                       *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。
                    }
               *[no] { $computer ->
                        [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”。
                        [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”。
                       *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”。
                    }
            }
       *[pair_only] { $computer ->
                [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？
                [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？
               *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？
            }
    }{ $introduces ->
        [some] { $others ->
                [missing] 这样，“{ $target }”也会与你的其他电脑配对。
                [1] 这样，“{ $target }”也会与你的另一台电脑配对。
               *[other] 这样，“{ $target }”也会与你的另外 { $others } 台电脑配对。
            }请仅在两台电脑都显示代码 { $digits } 时确认。
       *[none] 请仅在两台电脑都显示代码 { $digits } 时确认。
    }
pair_computer_replacing_and_add_devices_and_computers = { $computer ->
        [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，“{ $target }”可以添加其他电脑，这些电脑的共享方式与“{ $target }”相同。“{ $target }”还可以添加手机和 Alfonso。手机和 Alfonso 可以在这里使用登录凭据和密钥，并进行确认。
        [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，“{ $target }”可以添加其他电脑，这些电脑的共享方式与“{ $target }”相同。“{ $target }”还可以添加手机和 Alfonso。手机和 Alfonso 可以在那台电脑上使用登录凭据和密钥，并进行确认。
       *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，“{ $target }”可以添加其他电脑，这些电脑的共享方式与“{ $target }”相同。“{ $target }”还可以添加手机和 Alfonso。手机和 Alfonso 可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
    }请仅在两台电脑都显示代码 { $digits } 时确认。
pair_computer_replacing_with_alfonso_and_add_computers = { $answers ->
        [yes] { $computer ->
                [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。“{ $target }”可以在这里添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。“{ $target }”可以在那台电脑上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
               *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”，并回答来自“{ $target }”的确认请求。“{ $target }”可以在 { $computer } 上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
            }
       *[no] { $computer ->
                [here] 要把这台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”。“{ $target }”可以在这里添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
                [unnamed] 要把你的一台电脑和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”。“{ $target }”可以在那台电脑上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
               *[other] 要把 { $computer } 和 Alfonso 与“{ $target }”（密钥 { $key }）配对，并结束与“{ $old }”的配对吗？之后，Alfonso 可以使用“{ $target }”。“{ $target }”可以在 { $computer } 上添加其他电脑，这些电脑的共享方式与“{ $target }”相同。
            }
    }{ $introduces ->
        [some] { $others ->
                [missing] 这样，“{ $target }”也会与你的其他电脑配对。
                [1] 这样，“{ $target }”也会与你的另一台电脑配对。
               *[other] 这样，“{ $target }”也会与你的另外 { $others } 台电脑配对。
            }请仅在两台电脑都显示代码 { $digits } 时确认。
       *[none] 请仅在两台电脑都显示代码 { $digits } 时确认。
    }
pair_device_with_computers = { $class ->
        [phone] { $targets ->
                [none] 要授予手机“{ $device }”（密钥 { $key }）标准访问权限吗？目前没有可用的电脑，因此在任何电脑上都不会生效。
               *[listed] { $computers ->
                        [missing] 要授予手机“{ $device }”（密钥 { $key }）对你的电脑的标准访问权限吗？要使用登录凭据和密钥，仍需在每台电脑上确认。
                       *[other] 要授予手机“{ $device }”（密钥 { $key }）对以下电脑（{ $computers }）的标准访问权限吗？要使用登录凭据和密钥，仍需在每台电脑上确认。
                    }
            }
       *[app] { $targets ->
                [none] 要授予桌面应用“{ $device }”（密钥 { $key }）标准访问权限吗？目前没有可用的电脑，因此在任何电脑上都不会生效。
               *[listed] { $computers ->
                        [missing] 要授予桌面应用“{ $device }”（密钥 { $key }）对你的电脑的标准访问权限吗？要使用登录凭据和密钥，可能仍需在每台电脑上确认。
                       *[other] 要授予桌面应用“{ $device }”（密钥 { $key }）对以下电脑（{ $computers }）的标准访问权限吗？要使用登录凭据和密钥，可能仍需在每台电脑上确认。
                    }
            }
    }
# Asked before pairing a phone or desktop app to one or more computers. Yes gives the named device standard access to them.
# $class: phone or desktop app. $key: its short fingerprint. $computers: every name in straight quotes; if two computers have the same name,
# each has its short key in brackets after it.
pair_device_with_listed_computers = { $class ->
        [phone] 要授予手机“{ $device }”（密钥 { $key }）对以下电脑（{ $computers }）的标准访问权限吗？要使用登录凭据和密钥，仍需在每台电脑上确认。
       *[app] 要授予桌面应用“{ $device }”（密钥 { $key }）对以下电脑（{ $computers }）的标准访问权限吗？要使用登录凭据和密钥，可能仍需在每台电脑上确认。
    }

pair_introduced_computer = { $here ->
        [named] { $local_computer ->
                [missing] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。“{ $target }”的共享方式与你手动配对的电脑相同。
               *[other] 要把“{ $local_computer }”与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。“{ $target }”的共享方式与你手动配对的电脑相同。
            }
       *[this_computer] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。“{ $target }”的共享方式与你手动配对的电脑相同。
    }
pair_introduced_computer_with_alfonso = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
                        [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
                       *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
                    }
               *[other] 要把“{ $local_computer }”与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
            }
       *[this_computer] { $computer ->
                [here] 要把这台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
                [unnamed] 要把你的一台电脑与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
               *[other] 要把 { $computer } 与“{ $target }”（密钥 { $key }）配对吗？“{ $introducer }”为“{ $target }”担保。新电脑“{ $target }”会像手动配对的电脑一样共享，也可以带上自己的 Alfonso 应用。
            }
    }
pair_qr_device = { $proof ->
        [verified] { $class ->
                [app] 要把“{ $device }”（密钥 { $key }）作为应用配对吗？
                [sim] 要把“{ $device }”（密钥 { $key }）作为模拟手机配对吗？
               *[phone] 要把“{ $device }”（密钥 { $key }）作为手机配对吗？
            }已验证该应用是正式发布版本。
        [waiting] { $class ->
                [app] 要把“{ $device }”（密钥 { $key }）作为应用配对吗？
                [sim] 要把“{ $device }”（密钥 { $key }）作为模拟手机配对吗？
               *[phone] 要把“{ $device }”（密钥 { $key }）作为手机配对吗？
            }在 Google 的密钥列表加载完成之前，该设备无法批准任何请求。
        [unlocked] { $class ->
                [app] 要把“{ $device }”（密钥 { $key }）作为应用配对吗？
                [sim] 要把“{ $device }”（密钥 { $key }）作为模拟手机配对吗？
               *[phone] 要把“{ $device }”（密钥 { $key }）作为手机配对吗？
            }引导加载程序已解锁，因此该设备无法批准任何请求。
        [no_hardware] { $class ->
                [app] 要把“{ $device }”（密钥 { $key }）作为应用配对吗？
                [sim] 要把“{ $device }”（密钥 { $key }）作为模拟手机配对吗？
               *[phone] 要把“{ $device }”（密钥 { $key }）作为手机配对吗？
            }没有安全硬件，因此该设备无法批准任何请求。
        [other_app] { $class ->
                [app] 要把“{ $device }”（密钥 { $key }）作为应用配对吗？
                [sim] 要把“{ $device }”（密钥 { $key }）作为模拟手机配对吗？
               *[phone] 要把“{ $device }”（密钥 { $key }）作为手机配对吗？
            }这不是我们的应用，因此该设备无法批准任何请求。
        [withdrawn] { $class ->
                [app] 要把“{ $device }”（密钥 { $key }）作为应用配对吗？
                [sim] 要把“{ $device }”（密钥 { $key }）作为模拟手机配对吗？
               *[phone] 要把“{ $device }”（密钥 { $key }）作为手机配对吗？
            }该设备的密钥已被撤销，因此该设备无法批准任何请求。
        [not_proven] { $class ->
                [app] 要把“{ $device }”（密钥 { $key }）作为应用配对吗？
                [sim] 要把“{ $device }”（密钥 { $key }）作为模拟手机配对吗？
               *[phone] 要把“{ $device }”（密钥 { $key }）作为手机配对吗？
            }无法证明该应用是真实的，因此该设备无法批准任何请求。
       *[none] { $class ->
                [app] 要把“{ $device }”（密钥 { $key }）作为应用配对吗？
                [sim] 要把“{ $device }”（密钥 { $key }）作为模拟手机配对吗？
               *[phone] 要把“{ $device }”（密钥 { $key }）作为手机配对吗？
            }
    }{ $access ->
        [group] { $group ->
                [missing] { $approves ->
                        [yes] { $computer ->
                                [here] 该设备会获得一个组的访问权限。之后，该设备可以在这里使用登录凭据和密钥，并进行确认。
                                [unnamed] 该设备会获得一个组的访问权限。之后，该设备可以在你的一台电脑上使用登录凭据和密钥，并进行确认。
                               *[other] 该设备会获得一个组的访问权限。之后，该设备可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
                            }
                       *[no] 该设备会获得一个组的访问权限。
                    }
               *[other] { $approves ->
                        [yes] { $computer ->
                                [here] 该设备会获得“{ $group }”组的访问权限。之后，该设备可以在这里使用登录凭据和密钥，并进行确认。
                                [unnamed] 该设备会获得“{ $group }”组的访问权限。之后，该设备可以在你的一台电脑上使用登录凭据和密钥，并进行确认。
                               *[other] 该设备会获得“{ $group }”组的访问权限。之后，该设备可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
                            }
                       *[no] 该设备会获得“{ $group }”组的访问权限。
                    }
            }
        [none] { $approves ->
                [yes] { $computer ->
                        [here] 不会与该设备共享任何操作。之后，该设备可以在这里使用登录凭据和密钥，并进行确认。
                        [unnamed] 不会与该设备共享任何操作。之后，该设备可以在你的一台电脑上使用登录凭据和密钥，并进行确认。
                       *[other] 不会与该设备共享任何操作。之后，该设备可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
                    }
               *[no] 不会与该设备共享任何操作。
            }
       *[declared] { $approves ->
                [yes] { $computer ->
                        [here] 该设备会获得标准访问权限。之后，该设备可以在这里使用登录凭据和密钥，并进行确认。
                        [unnamed] 该设备会获得标准访问权限。之后，该设备可以在你的一台电脑上使用登录凭据和密钥，并进行确认。
                       *[other] 该设备会获得标准访问权限。之后，该设备可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
                    }
               *[no] 该设备会获得标准访问权限。
            }
    }
record_phone_release_build = { $verification ->
        [waiting] { $computer ->
                [here] 要认定“{ $phone }”（密钥 { $key }）运行的是 Alfonso 的正式发布版本吗？只有在 Google 的已撤销密钥列表加载完成后，该手机才可以在这里使用登录凭据和密钥，并进行确认。
                [unnamed] 要认定“{ $phone }”（密钥 { $key }）运行的是 Alfonso 的正式发布版本吗？只有在 Google 的已撤销密钥列表加载完成后，该手机才可以在你的一台电脑上使用登录凭据和密钥，并进行确认。
               *[other] 要认定“{ $phone }”（密钥 { $key }）运行的是 Alfonso 的正式发布版本吗？只有在 Google 的已撤销密钥列表加载完成后，该手机才可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
            }
       *[verified] { $computer ->
                [here] 要认定“{ $phone }”（密钥 { $key }）运行的是 Alfonso 已验证的正式发布版本吗？之后，该手机可以在这里使用登录凭据和密钥，并进行确认。
                [unnamed] 要认定“{ $phone }”（密钥 { $key }）运行的是 Alfonso 已验证的正式发布版本吗？之后，该手机可以在你的一台电脑上使用登录凭据和密钥，并进行确认。
               *[other] 要认定“{ $phone }”（密钥 { $key }）运行的是 Alfonso 已验证的正式发布版本吗？之后，该手机可以在 { $computer } 上使用登录凭据和密钥，并进行确认。
            }
    }
remove_account_device = 要从你的账户中移除“{ $device }”（{ $platform }）吗？
restore_device_access = { $shows_count ->
        [yes] { $count ->
                [missing] { $computer ->
                        [here] 要为“{ $device }”恢复在这里被关闭的所有权限吗？
                        [unnamed] 要为“{ $device }”恢复在你的一台电脑上被关闭的所有权限吗？
                       *[other] 要为“{ $device }”恢复在 { $computer } 上被关闭的所有权限吗？
                    }
               *[other] { $computer ->
                        [here] 要为“{ $device }”恢复在这里被关闭的所有权限（{ $count } 项操作）吗？
                        [unnamed] 要为“{ $device }”恢复在你的一台电脑上被关闭的所有权限（{ $count } 项操作）吗？
                       *[other] 要为“{ $device }”恢复在 { $computer } 上被关闭的所有权限（{ $count } 项操作）吗？
                    }
            }
       *[no] { $computer ->
                [here] 要为“{ $device }”恢复在这里被关闭的所有权限吗？
                [unnamed] 要为“{ $device }”恢复在你的一台电脑上被关闭的所有权限吗？
               *[other] 要为“{ $device }”恢复在 { $computer } 上被关闭的所有权限吗？
            }
    }
review_pair_device_with_computers = { $class ->
        [phone] 要授予手机“{ $device }”（密钥 { $key }）对 { $count } 台电脑的标准访问权限吗？要使用登录凭据和密钥，仍需在每台电脑上确认。
       *[app] 要授予桌面应用“{ $device }”（密钥 { $key }）对 { $count } 台电脑的标准访问权限吗？要使用登录凭据和密钥，可能仍需在每台电脑上确认。
    }
set_device_class = { $class ->
        [phone] 要把“{ $device }”设为手机吗？
        [sim] 要把“{ $device }”设为模拟手机吗？
        [app] 要把“{ $device }”设为应用吗？
       *[computer] 要把“{ $device }”设为电脑吗？
    }
set_local_approval_key = { $change ->
        [replace] { $computer ->
                [here] 要更换 Alfonso 用来批准来自这台电脑的请求的批准密钥吗？
                [unnamed] 要更换 Alfonso 用来批准来自你的一台电脑的请求的批准密钥吗？
               *[other] 要更换 Alfonso 用来批准来自 { $computer } 的请求的批准密钥吗？
            }
       *[register] { $computer ->
                [here] 要允许 Alfonso 使用新的批准密钥来批准来自这台电脑的请求吗？
                [unnamed] 要允许 Alfonso 使用新的批准密钥来批准来自你的一台电脑的请求吗？
               *[other] 要允许 Alfonso 使用新的批准密钥来批准来自 { $computer } 的请求吗？
            }
    }
set_local_approval_key_on_computers = { $computer ->
        [here] 要允许 Alfonso 使用新的批准密钥吗？你用它允许的内容，在你的其他电脑上也可能有效。你可以在其他电脑上逐台关闭这项功能。
        [unnamed] 要允许你的一台电脑上的 Alfonso 使用新的批准密钥吗？你用它允许的内容，在你的其他电脑上也可能有效。你可以在其他电脑上逐台关闭这项功能。
       *[other] 要允许 { $computer } 上的 Alfonso 使用新的批准密钥吗？你用它允许的内容，在你的其他电脑上也可能有效。你可以在其他电脑上逐台关闭这项功能。
    }
show_add_computer_code = { $computer ->
        [here] 要显示用于将这台电脑添加到一个账户的代码吗？
        [unnamed] 要显示用于将请求批准的电脑添加到一个账户的代码吗？
       *[other] 要显示用于将 { $computer } 添加到一个账户的代码吗？
    }
start_as_new_computer = { $computer ->
        [here] 要在“{ -connected-devices }”中为这台电脑设置新的身份吗？它的所有配对都会结束。
        [unnamed] 要在“{ -connected-devices }”中为你的一台电脑设置新的身份吗？它的所有配对都会结束。
       *[other] 要在“{ -connected-devices }”中为 { $computer } 设置新的身份吗？它的所有配对都会结束。
    }
use_shared_permissions_before_sync = { $computer ->
        [here] 要在这里重新使用适用于你所有电脑的权限吗？如果重新使用，你这段时间在另一台电脑上撤销的权限会在这里重新生效，直到撤销权限的那台电脑开机。
        [unnamed] 要在你的一台电脑上重新使用适用于你所有电脑的权限吗？如果重新使用，你这段时间在另一台电脑上撤销的权限会在发出请求的电脑上重新生效，直到撤销权限的那台电脑开机。
       *[other] 要在 { $computer } 上重新使用适用于你所有电脑的权限吗？如果重新使用，你这段时间在另一台电脑上撤销的权限会在 { $computer } 上重新生效，直到撤销权限的那台电脑开机。
    }
