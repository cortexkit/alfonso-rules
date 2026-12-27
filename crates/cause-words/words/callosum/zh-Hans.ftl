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
codes_differ = 两台设备上显示的验证码不一致，因此没有配对。可能有人介入了两台设备之间的通信。
    .help = 请在你信任的网络中重试。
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
    .help = 请恢复保险库之前的数据。
identity_of_another_computer = { $computer ->
        [here] 这台电脑上的保险库存有另一台电脑的身份，因此没有设备能够连接。
        [unnamed] 那台电脑上的保险库存有另一台电脑的身份，因此没有设备能够连接。
       *[other] { $computer } 上的保险库存有另一台电脑的身份，因此没有设备能够连接。
    }
    .help = { $computer ->
        [here] 请恢复这台电脑自己的保险库数据。
        [unnamed] 请恢复那台电脑自己的保险库数据。
       *[other] 请恢复 { $computer } 自己的保险库数据。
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
        [here] 这台电脑上有关已配对设备的数据已损坏或无法读取。每台设备获得的权限也无法再读取。
        [unnamed] 那台电脑上有关已配对设备的数据已损坏或无法读取。每台设备获得的权限也无法再读取。
       *[other] { $computer } 上有关已配对设备的数据已损坏或无法读取。每台设备获得的权限也无法再读取。
    }
    .help = 这些数据无法从备份中恢复。请从空的数据库开始，然后重新配对你的设备。页面上有详细的步骤说明。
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
