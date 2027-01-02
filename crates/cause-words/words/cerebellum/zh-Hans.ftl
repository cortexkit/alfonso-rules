removal_refused = { $computer ->
        [here] 你撤销的一项权限在这台电脑上仍然有效，因为这次撤销未能保存。
        [unnamed] 你撤销的一项权限在那台电脑上仍然有效，因为这次撤销未能保存。
       *[other] 你撤销的一项权限在 { $computer } 上仍然有效，因为这次撤销未能保存。
    }
    .help = { $computer ->
        [here] 请暂时关闭“{ -browser-and-computer-use }”，关闭期间，这项权限就无法使用。然后到 cortexkit.io/support 寻求帮助。
        [unnamed] 请在那台电脑上暂时关闭“{ -browser-and-computer-use }”，关闭期间，这项权限就无法使用。然后到 cortexkit.io/support 寻求帮助。
       *[other] 请在 { $computer } 上暂时关闭“{ -browser-and-computer-use }”，关闭期间，这项权限就无法使用。然后到 cortexkit.io/support 寻求帮助。
    }
shared_change_not_saved = { $computer ->
        [here] 你的电脑之间共享的权限有一项更改未能保存，因此在这台电脑上仍然适用旧的权限。
        [unnamed] 你的电脑之间共享的权限有一项更改未能保存，因此在那台电脑上仍然适用旧的权限。
       *[other] 你的电脑之间共享的权限有一项更改未能保存，因此在 { $computer } 上仍然适用旧的权限。
    }
    .help = { $computer ->
        [here] 请检查这台电脑的磁盘是否已满。
        [unnamed] 请检查那台电脑的磁盘是否已满。
       *[other] 请检查 { $computer } 的磁盘是否已满。
    }
removal_unfinished = { $computer ->
        [here] 你撤销的一项权限在这台电脑上可能仍然有效，因为撤销还没有完成。在撤销完成前，你在批准卡片上允许的内容暂不生效。
        [unnamed] 你撤销的一项权限在那台电脑上可能仍然有效，因为撤销还没有完成。在撤销完成前，你在批准卡片上允许的内容暂不生效。
       *[other] 你撤销的一项权限在 { $computer } 上可能仍然有效，因为撤销还没有完成。在撤销完成前，你在批准卡片上允许的内容暂不生效。
    }
    .help = { $computer ->
        [here] 在撤销完成之前，请关闭“{ -browser-and-computer-use }”。如果几分钟后还是这样，请重新启动“{ -connected-devices }”。
        [unnamed] 在撤销完成之前，请在那台电脑上关闭“{ -browser-and-computer-use }”。如果几分钟后还是这样，请重新启动“{ -connected-devices }”。
       *[other] 在撤销完成之前，请在 { $computer } 上关闭“{ -browser-and-computer-use }”。如果几分钟后还是这样，请重新启动“{ -connected-devices }”。
    }
deny_unread = { $computer ->
        [here] 你对多台电脑设置的一项禁止在这台电脑上没有生效，因为当前版本的“{ -browser-and-computer-use }”无法读取它。
        [unnamed] 你对多台电脑设置的一项禁止在那台电脑上没有生效，因为当前版本的“{ -browser-and-computer-use }”无法读取它。
       *[other] 你对多台电脑设置的一项禁止在 { $computer } 上没有生效，因为当前版本的“{ -browser-and-computer-use }”无法读取它。
    }
    .help = { $computer ->
        [here] 请更新“{ -browser-and-computer-use }”。如果不希望任何 Fonso 这样做，请在更新之前将它关闭。
        [unnamed] 请更新“{ -browser-and-computer-use }”。如果不希望任何 Fonso 这样做，请在更新之前在那台电脑上将它关闭。
       *[other] 请更新“{ -browser-and-computer-use }”。如果不希望任何 Fonso 这样做，请在更新之前在 { $computer } 上将它关闭。
    }
deny_of_another_group = { $computer ->
        [here] 你对多台电脑设置的一项禁止在这台电脑上不再有效，因为这台电脑已不在那组电脑中。
        [unnamed] 你对多台电脑设置的一项禁止在其中一台电脑上不再有效，因为那台电脑已不在这个组中。
       *[other] 你对多台电脑设置的一项禁止在 { $computer } 上不再有效，因为 { $computer } 已不在那组电脑中。
    }
    .help = { $computer ->
        [here] 如果你仍想禁止，请在这台电脑上关闭你的 Fonso 用 Apple Mail 写邮件和发送邮件的能力。
        [unnamed] 如果你仍想禁止，请在那台电脑上关闭你的 Fonso 用 Apple Mail 写邮件和发送邮件的能力。
       *[other] 如果你仍想禁止，请在 { $computer } 上关闭你的 Fonso 用 Apple Mail 写邮件和发送邮件的能力。
    }
deny_without_effect = { $computer ->
        [here] 你对多台电脑设置的一项禁止在这台电脑上没有生效，或只有一部分生效。
        [unnamed] 你对多台电脑设置的一项禁止在那台电脑上没有生效，或只有一部分生效。
       *[other] 你对多台电脑设置的一项禁止在 { $computer } 上没有生效，或只有一部分生效。
    }
    .help = { $computer ->
        [here] 要同时在多台电脑上禁止，只能禁止用 Apple Mail 发送邮件，而且只能对所有邮箱账户一起禁止。其他内容，请在这台电脑上撤销权限或关闭能力。
        [unnamed] 要同时在多台电脑上禁止，只能禁止用 Apple Mail 发送邮件，而且只能对所有邮箱账户一起禁止。其他内容，请在那台电脑上撤销权限或关闭能力。
       *[other] 要同时在多台电脑上禁止，只能禁止用 Apple Mail 发送邮件，而且只能对所有邮箱账户一起禁止。其他内容，请在 { $computer } 上撤销权限或关闭能力。
    }
permissions_were_open = { $computer ->
        [here] 这台电脑上的其他账户曾经可以更改你已保存的权限。现在已经不能了。
        [unnamed] 那台电脑上的其他账户曾经可以更改你已保存的权限。现在已经不能了。
       *[other] { $computer } 上的其他账户曾经可以更改你已保存的权限。现在已经不能了。
    }
    .help = 请仔细查看你的权限，因为其他账户可能改动过它们。
signer_unread = { $computer ->
        [here] 如果你用自己的某部手机或某台电脑允许、禁止或撤销某项内容，这在这台电脑上可能还没有生效，因为当前版本的“{ -browser-and-computer-use }”无法验证。
        [unnamed] 如果你用自己的某部手机或某台电脑允许、禁止或撤销某项内容，这在那台电脑上可能还没有生效，因为当前版本的“{ -browser-and-computer-use }”无法验证。
       *[other] 如果你用自己的某部手机或某台电脑允许、禁止或撤销某项内容，这在 { $computer } 上可能还没有生效，因为当前版本的“{ -browser-and-computer-use }”无法验证。
    }
    .help = { $computer ->
        [here] 请更新“{ -browser-and-computer-use }”。在那之前，请直接在这台电脑上允许或撤销。
        [unnamed] 请更新“{ -browser-and-computer-use }”。在那之前，请直接在那台电脑上允许或撤销。
       *[other] 请更新“{ -browser-and-computer-use }”。在那之前，请直接在 { $computer } 上允许或撤销。
    }
connected_devices_silent = { $computer ->
        [here] “{ -connected-devices }”没有回应，因此这台电脑不知道你在其他设备上允许、禁止或撤销了什么。
        [unnamed] “{ -connected-devices }”没有回应，因此那台电脑不知道你在其他设备上允许、禁止或撤销了什么。
       *[other] “{ -connected-devices }”没有回应，因此 { $computer } 不知道你在其他设备上允许、禁止或撤销了什么。
    }
    .help = { $computer ->
        [here] 在此期间，请直接在这台电脑上允许或撤销。如果一直这样，请重新启动“{ -connected-devices }”。
        [unnamed] 在此期间，请直接在那台电脑上允许或撤销。如果一直这样，请重新启动“{ -connected-devices }”。
       *[other] 在此期间，请直接在 { $computer } 上允许或撤销。如果一直这样，请重新启动“{ -connected-devices }”。
    }
permission_dated_ahead = { $computer ->
        [here] 你允许、禁止或撤销某项内容的一个决定在这台电脑上还没有生效，因为它的日期在未来。
        [unnamed] 你允许、禁止或撤销某项内容的一个决定在那台电脑上还没有生效，因为它的日期在未来。
       *[other] 你允许、禁止或撤销某项内容的一个决定在 { $computer } 上还没有生效，因为它的日期在未来。
    }
    .help = 请检查你的电脑和手机的时钟是否准确。
message_service_unreachable = “{ -browser-and-computer-use }”目前收不到 { -cortexkit } 其他部分的消息，因此你撤销的权限可能还会继续有效一段时间。
    .help = { $computer ->
        [here] 如果一直这样，请重新启动这台电脑。
        [unnamed] 如果一直这样，请重新启动那台电脑。
       *[other] 如果一直这样，请重新启动 { $computer }。
    }
permission_files_unsafe = { $computer ->
        [here] 你已保存的权限目前不生效，因为这台电脑上的其他账户可以更改它们。
        [unnamed] 你已保存的权限目前不生效，因为那台电脑上的其他账户可以更改它们。
       *[other] 你已保存的权限目前不生效，因为 { $computer } 上的其他账户可以更改它们。
    }
    .help = 请让 { -cortexkit } 自行检查。它会告诉你该怎么做。
permissions_unreadable = 无法读取你已保存的权限，因此你的 Fonso 会再次询问你已经允许过的内容。
    .help = 请让 { -cortexkit } 自行检查。它会告诉你该怎么做。
removal_newer = { $computer ->
        [here] 你在批准卡片上允许的内容在这台电脑上不生效，因为当前版本的“{ -browser-and-computer-use }”无法读取你的一项撤销。
        [unnamed] 你在批准卡片上允许的内容在那台电脑上不生效，因为当前版本的“{ -browser-and-computer-use }”无法读取你的一项撤销。
       *[other] 你在批准卡片上允许的内容在 { $computer } 上不生效，因为当前版本的“{ -browser-and-computer-use }”无法读取你的一项撤销。
    }
    .help = 请更新“{ -browser-and-computer-use }”。
removal_not_saved = 你在批准卡片上允许的内容暂时不生效，因为你的一项撤销未能保存。
    .help = { $computer ->
        [here] 请检查这台电脑的磁盘是否已满。
        [unnamed] 请检查那台电脑的磁盘是否已满。
       *[other] 请检查 { $computer } 的磁盘是否已满。
    }
removals_unreachable = 你在批准卡片上允许的内容暂时不生效，因为“{ -browser-and-computer-use }”无法得知你撤销了什么。
    .help = { $computer ->
        [here] 如果一直这样，请重新启动这台电脑。
        [unnamed] 如果一直这样，请重新启动那台电脑。
       *[other] 如果一直这样，请重新启动 { $computer }。
    }
removals_still_checked = 你在批准卡片上允许的内容暂时不生效，因为“{ -browser-and-computer-use }”还在检查你撤销了什么。
    .help = { $computer ->
        [here] 如果一直这样，请重新启动这台电脑。
        [unnamed] 如果一直这样，请重新启动那台电脑。
       *[other] 如果一直这样，请重新启动 { $computer }。
    }
permission_change_interrupted = 你的权限有一项更改中断了，因此暂时无法为网站和应用授予或撤销权限。
    .help = 请重新启动“{ -browser-and-computer-use }”以完成更改。如果不起作用，请到 cortexkit.io/support 寻求帮助。
shared_permissions_unreadable = { $computer ->
        [here] 无法读取你的电脑之间共享的权限，因此这些权限在这台电脑上都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
        [unnamed] 无法读取你的电脑之间共享的权限，因此这些权限在那台电脑上都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
       *[other] 无法读取你的电脑之间共享的权限，因此这些权限在 { $computer } 上都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
    }
    .help = 请重新启动“{ -browser-and-computer-use }”。如果不起作用，请到 cortexkit.io/support 寻求帮助。
shared_permissions_newer = { $computer ->
        [here] 你的电脑之间共享的权限是由更新版本的“{ -browser-and-computer-use }”保存的，因此这些权限在这台电脑上都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
        [unnamed] 你的电脑之间共享的权限是由更新版本的“{ -browser-and-computer-use }”保存的，因此这些权限在那台电脑上都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
       *[other] 你的电脑之间共享的权限是由更新版本的“{ -browser-and-computer-use }”保存的，因此这些权限在 { $computer } 上都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
    }
    .help = 请更新“{ -browser-and-computer-use }”。
shared_permissions_not_opened = { $computer ->
        [here] 你的电脑之间共享的权限未能保存，因此这些权限在这台电脑上都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
        [unnamed] 你的电脑之间共享的权限未能保存，因此这些权限在那台电脑上都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
       *[other] 你的电脑之间共享的权限未能保存，因此这些权限在 { $computer } 上都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
    }
    .help = { $computer ->
        [here] 请检查这台电脑的磁盘是否已满。系统会自动再次尝试保存权限。
        [unnamed] 请检查那台电脑的磁盘是否已满。系统会自动再次尝试保存权限。
       *[other] 请检查 { $computer } 的磁盘是否已满。系统会自动再次尝试保存权限。
    }
shared_permissions_missing = { $computer ->
        [here] 你的电脑之间共享的权限在这台电脑上缺失，因此在这里都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
        [unnamed] 你的电脑之间共享的权限在那台电脑上缺失，因此在那里都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
       *[other] 你的电脑之间共享的权限在 { $computer } 上缺失，因此在那里都不生效。如果受影响的是 Mac，任何 Fonso 都无法从那台电脑发送邮件。你设置的禁止仍然有效。
    }
    .help = 如果几分钟后还是这样，请重新启动“{ -connected-devices }”。
shared_permissions_paused = { $computer ->
        [here] 这台电脑还不清楚自己是否漏掉了你其他电脑上的更改。在弄清之前，你的电脑之间共享的权限在这台电脑上不生效，Fonso 会再次向你请求许可。
        [unnamed] 那台电脑还不清楚自己是否漏掉了你其他电脑上的更改。在弄清之前，你的电脑之间共享的权限在那台电脑上不生效，Fonso 会再次向你请求许可。
       *[other] { $computer } 还不清楚自己是否漏掉了你其他电脑上的更改。在弄清之前，你的电脑之间共享的权限在那台电脑上不生效，Fonso 会再次向你请求许可。
    }
    .help = 如果一直这样，Alfonso 的“电脑”页面会说明原因。
email_still_handed_over = 你在批准卡片上允许的内容暂时不生效，因为 Apple Mail 还在处理一封邮件。
    .help = { $computer ->
        [here] 如果几分钟后还是这样，请在这台电脑上退出 Apple Mail，然后重新打开。
        [unnamed] 如果几分钟后还是这样，请在那台电脑上退出 Apple Mail，然后重新打开。
       *[other] 如果几分钟后还是这样，请在 { $computer } 上退出 Apple Mail，然后重新打开。
    }
deleted_fonso_browser_left = { $computer ->
        [here] 一个已删除的 Fonso 的浏览器还没能移除，因此其中的登录可能还留在这台电脑上。
        [unnamed] 一个已删除的 Fonso 的浏览器还没能移除，因此其中的登录可能还留在那台电脑上。
       *[other] 一个已删除的 Fonso 的浏览器还没能移除，因此其中的登录可能还留在 { $computer } 上。
    }
    .help = { $computer ->
        [here] 请重新启动这台电脑，之后会再次尝试移除。
        [unnamed] 请重新启动那台电脑，之后会再次尝试移除。
       *[other] 请重新启动 { $computer }，之后会再次尝试移除。
    }
mail_text_left_no_permission = 某封邮件的文字可能还留在“邮件”应用中，而 Alfonso 没有权限移除它。
    .help = { $computer ->
        [here] 请在这台电脑的“邮件”应用中删除签名“Alfonso temporary text”。
        [unnamed] 请在那台电脑的“邮件”应用中删除签名“Alfonso temporary text”。
       *[other] 请在 { $computer } 的“邮件”应用中删除签名“Alfonso temporary text”。
    }
mail_text_left = 某封邮件的文字可能还留在“邮件”应用中，也就是签名“Alfonso temporary text”。
    .help = { $computer ->
        [here] 请在这台电脑上打开“邮件”应用，Alfonso 随后会移除这个签名。
        [unnamed] 请在那台电脑上打开“邮件”应用，Alfonso 随后会移除这个签名。
       *[other] 请在 { $computer } 上打开“邮件”应用，Alfonso 随后会移除这个签名。
    }
mail_limits_damaged = “{ -browser-and-computer-use }”无法读取对 Apple Mail 的访问限制。Fonso 无法使用 Apple Mail 的能力。
    .help = 请到 cortexkit.io/support 寻求帮助。
mail_limits_newer = 更新的版本保存了对 Apple Mail 的访问限制。
    .help = 请更新“{ -browser-and-computer-use }”。
service_too_old = { -cortexkit } 的版本对“{ -browser-and-computer-use }”来说太旧，因此有些功能无法使用。
    .help = 请更新 { -cortexkit }。
settings_refused = “{ -browser-and-computer-use }”无法使用自己的设置，因此会拒绝你的 Fonso 的所有请求。
    .help = 请查看这些设置有什么问题。
settings_missing = “{ -browser-and-computer-use }”还没有收到自己的设置。在收到之前，它会拒绝你的 Fonso 的所有请求。
    .help = 如果一直这样，请查看为什么缺少设置。
still_starting = “{ -browser-and-computer-use }”启动得很慢。在启动完成之前，它会拒绝你的 Fonso 的所有请求。
    .help = 如果一直这样，请查看它是否在等待自己的设置。
moves_unreadable = “{ -browser-and-computer-use }”会拒绝你的 Fonso 的所有请求，因为它无法读取哪些 Fonso 已迁移到另一台电脑。
    .help = 如果一直这样，请到 cortexkit.io/support 寻求帮助。
activity_not_saved = 无法把你的 Fonso 在浏览器和应用中的操作写入日志。它们仍可以继续工作。
    .help = { $computer ->
        [here] 请检查这台电脑的磁盘是否已满。
        [unnamed] 请检查那台电脑的磁盘是否已满。
       *[other] 请检查 { $computer } 的磁盘是否已满。
    }
calls_not_saved = “{ -browser-and-computer-use }”会拒绝你的 Fonso 的所有请求，因为它无法保存记录。
    .help = 如果一直这样，请腾出磁盘空间，然后重新启动“{ -browser-and-computer-use }”。如果不起作用，请让 { -cortexkit } 自行检查。
cards_newer = 你的 Fonso 无法向你提出新的请求，因为待处理的批准卡片列表是由更新版本的“{ -browser-and-computer-use }”保存的。
    .help = 请更新“{ -browser-and-computer-use }”。
cards_unreadable = 你的 Fonso 无法向你提出新的请求，因为无法读取待处理的批准卡片列表。
    .help = 请让 { -cortexkit } 自行检查。它会告诉你该怎么做。
chrome_not_listened = { $computer ->
        [here] 你的 Fonso 无法使用这台电脑上的 Chrome，因为未能建立与 Alfonso 扩展程序的连接。
        [unnamed] 你的 Fonso 无法使用那台电脑上的 Chrome，因为未能建立与 Alfonso 扩展程序的连接。
       *[other] 你的 Fonso 无法使用 { $computer } 上的 Chrome，因为未能建立与 Alfonso 扩展程序的连接。
    }
    .help = { $computer ->
        [here] 如果一直这样，请重新启动这台电脑。
        [unnamed] 如果一直这样，请重新启动那台电脑。
       *[other] 如果一直这样，请重新启动 { $computer }。
    }
private_record_unreadable = “{ -browser-and-computer-use }”无法读取哪些聊天中出现过私密内容，例如邮件。目前所有聊天都按私密处理，因此在把聊天发送给 AI 提供商之前，可能会先询问你。
    .help = 请让 { -cortexkit } 自行检查。它会告诉你该怎么做。
computer_id_missing = { $computer ->
        [here] 无法读取这台电脑的 ID，因此无法永久保存或撤销权限。
        [unnamed] 无法读取那台电脑的 ID，因此无法永久保存或撤销权限。
       *[other] 无法读取 { $computer } 的 ID，因此无法永久保存或撤销权限。
    }
    .help = { $computer ->
        [here] 请重新启动这台电脑。如果不起作用，请到 cortexkit.io/support 寻求帮助。
        [unnamed] 请重新启动那台电脑。如果不起作用，请到 cortexkit.io/support 寻求帮助。
       *[other] 请重新启动 { $computer }。如果不起作用，请到 cortexkit.io/support 寻求帮助。
    }
shared_permissions_nearly_full = 用来更改你的电脑之间共享的权限的空间快满了。目前一切仍正常。
    .help = 撤销权限不会腾出空间。请在空间用完之前到 cortexkit.io/support 寻求帮助。
action_doesnt_end = 应用或浏览器中的一项操作一直没有结束，因此后面的操作可能需要等待。
    .help = 如果几分钟后还是这样，请重新启动“{ -browser-and-computer-use }”。
action_takes_long = 某个 Fonso 在应用或浏览器中的一项操作耗时特别长，因此其他操作可能需要等待。
    .help = 如果它一直不结束，请重新启动“{ -browser-and-computer-use }”。
answers_slowly = “{ -browser-and-computer-use }”目前回应很慢，因此你的 Fonso 可能需要等待。
    .help = 如果几分钟后还是这样，请重新启动“{ -browser-and-computer-use }”。
saves_slowly = “{ -browser-and-computer-use }”保存得非常慢，因此你的 Fonso 的一些操作会被拒绝。
    .help = { $computer ->
        [here] 如果一直这样，请检查磁盘是否已满，并重新启动这台电脑。
        [unnamed] 如果一直这样，请检查磁盘是否已满，并重新启动那台电脑。
       *[other] 如果一直这样，请检查磁盘是否已满，并重新启动 { $computer }。
    }
abilities_being_checked = 正在检查已安装能力的列表。
    .help = 请稍后重试。
ability_changed = 这项能力或它的可选内容在此期间有了变化。
    .help = 请先重新查看，再开启它。
ability_copy_invalid = 这项能力无法使用，因为它的文件缺失或被改动过。
    .help = 请移除这项能力，然后重新安装。
ability_host_unavailable = 当前运行的“{ -browser-and-computer-use }”版本只能使用内置能力，不能使用另外安装的能力。
    .help = 请使用内置能力，或更新“{ -browser-and-computer-use }”。
ability_not_installed = 这项能力现在没有安装。
    .help = 如果你还想使用它，请重新安装。
ability_permissions_newer = 更新版本的“{ -browser-and-computer-use }”保存了哪些能力已开启，正在运行的版本无法读取这份记录。
    .help = 请更新“{ -browser-and-computer-use }”。
ability_permissions_not_saved = 更改未能保存。
    .help = { $computer ->
        [here] 请检查这台电脑的磁盘是否已满。然后查看这项能力是开启还是关闭。
        [unnamed] 请检查那台电脑的磁盘是否已满。然后查看这项能力是开启还是关闭。
       *[other] 请检查 { $computer } 的磁盘是否已满。然后查看这项能力是开启还是关闭。
    }
ability_permissions_unreadable = “{ -browser-and-computer-use }”无法读取哪些能力已开启，因此所有能力都无法使用、开启或关闭。
    .help = 请让 { -cortexkit } 自行检查。它会告诉你该怎么做。
ability_unknown = { $computer ->
        [here] 这台电脑上没有这项能力。
        [unnamed] 那台电脑上没有这项能力。
       *[other] { $computer } 上没有这项能力。
    }
    .help = 请重新查看能力列表。
ability_version_revoked = 发布者撤回了这项能力的这个版本。
    .help = 请移除这项能力，或安装修复后的版本。
address_invalid = 这不是单个完整的邮箱地址。
    .help = 请只输入一个邮箱地址，例如 billing@example.com。
address_taken = 另一个 Fonso 已经在使用这个邮箱地址。
    .help = 请输入另一个邮箱地址，或先为那个 Fonso 关闭这项能力。
nothing_to_pick = { $computer ->
        [here] 这台电脑上没有可以为这项能力选择的内容。
        [unnamed] 那台电脑上没有可以为这项能力选择的内容。
       *[other] { $computer } 上没有可以为这项能力选择的内容。
    }
    .help = 请先添加一些内容，例如日历，然后重试。
platform_unlisted = { $computer ->
        [here] 发布者没有为这台电脑的系统提供这项能力。
        [unnamed] 发布者没有为那台电脑的系统提供这项能力。
       *[other] 发布者没有为 { $computer } 的系统提供这项能力。
    }
    .help = 请在支持这项能力的电脑上使用它。
reach_unenforceable = { $computer ->
        [here] “{ -browser-and-computer-use }”无法确保这项能力在这台电脑上只使用允许的应用和网站，因此它保持关闭。
        [unnamed] “{ -browser-and-computer-use }”无法确保这项能力在那台电脑上只使用允许的应用和网站，因此它保持关闭。
       *[other] “{ -browser-and-computer-use }”无法确保这项能力在 { $computer } 上只使用允许的应用和网站，因此它保持关闭。
    }
    .help = 请在另一台电脑上使用这项能力。
mail_may_still_finish = 你关闭或撤销的内容已不再有效。Apple Mail 最多还会发送一封之前已收到的邮件，或把它存为草稿。
records_not_moved = { $computer ->
        [here] 这台电脑上的近期操作记录无法读取或移动。因此不会从备份中恢复任何内容，一切保持原样。
        [unnamed] 你的一台电脑上的近期操作记录无法读取或移动。因此不会从备份中恢复任何内容，一切保持原样。
       *[other] { $computer } 上的近期操作记录无法读取或移动。因此不会从备份中恢复任何内容，一切保持原样。
    }
    .help = 请检查磁盘是否已满，重新启动“{ -browser-and-computer-use }”，然后重试。
store_setup_needed = { $store ->
        [calendar] “{ -browser-and-computer-use }”还没有获准读取你的日历。
        [contacts] “{ -browser-and-computer-use }”还没有获准读取你的联系人。
        [mail] “{ -browser-and-computer-use }”还没有获准读取你的邮件。
        [messages] “{ -browser-and-computer-use }”还没有获准读取你在“信息”应用中的聊天。
        [notes] “{ -browser-and-computer-use }”还没有获准读取你在“备忘录”应用中的备忘录。
        [reminders] “{ -browser-and-computer-use }”还没有获准读取你的提醒事项。
       *[other] “{ -browser-and-computer-use }”还没有获准读取这些内容。
    }
    .help = { $computer ->
        [here] 请直接在这台电脑上允许，然后重试。
        [unnamed] 请直接在那台电脑上允许，然后重试。
       *[other] 请直接在 { $computer } 上允许，然后重试。
    }
store_setup_declined = { $store ->
        [calendar] “{ -browser-and-computer-use }”没有获准访问你的日历。
        [contacts] “{ -browser-and-computer-use }”没有获准访问你的联系人。
        [mail] “{ -browser-and-computer-use }”没有获准访问你的邮件。
        [messages] “{ -browser-and-computer-use }”没有获准访问你在“信息”应用中的聊天。
        [notes] “{ -browser-and-computer-use }”没有获准访问你在“备忘录”应用中的备忘录。
        [reminders] “{ -browser-and-computer-use }”没有获准访问你的提醒事项。
       *[other] “{ -browser-and-computer-use }”没有获准访问这些内容。
    }
    .help = { $computer ->
        [here] 请在这台电脑的系统设置中允许，然后重试。
        [unnamed] 请在那台电脑的系统设置中允许，然后重试。
       *[other] 请在 { $computer } 的系统设置中允许，然后重试。
    }
store_slow = { $store ->
        [calendar] 读取你的日历花的时间太长。
        [contacts] 读取你的联系人花的时间太长。
        [mail] 读取你的邮件花的时间太长。
        [messages] 读取你在“信息”应用中的聊天花的时间太长。
        [notes] 读取你在“备忘录”应用中的备忘录花的时间太长。
        [reminders] 读取你的提醒事项花的时间太长。
       *[other] 读取这些内容花的时间太长。
    }
    .help = 请稍后重试。
store_unsupported = { $computer ->
        [here] { $store ->
            [calendar] 这台电脑的系统不支持读取你的日历。
            [contacts] 这台电脑的系统不支持读取你的联系人。
            [mail] 这台电脑的系统不支持读取你的邮件。
            [messages] 这台电脑的系统不支持读取你在“信息”应用中的聊天。
            [notes] 这台电脑的系统不支持读取你在“备忘录”应用中的备忘录。
            [reminders] 这台电脑的系统不支持读取你的提醒事项。
           *[other] 这台电脑的系统不支持读取这些内容。
        }
        [unnamed] { $store ->
            [calendar] 那台电脑的系统不支持读取你的日历。
            [contacts] 那台电脑的系统不支持读取你的联系人。
            [mail] 那台电脑的系统不支持读取你的邮件。
            [messages] 那台电脑的系统不支持读取你在“信息”应用中的聊天。
            [notes] 那台电脑的系统不支持读取你在“备忘录”应用中的备忘录。
            [reminders] 那台电脑的系统不支持读取你的提醒事项。
           *[other] 那台电脑的系统不支持读取这些内容。
        }
       *[other] { $store ->
            [calendar] { $computer } 的系统不支持读取你的日历。
            [contacts] { $computer } 的系统不支持读取你的联系人。
            [mail] { $computer } 的系统不支持读取你的邮件。
            [messages] { $computer } 的系统不支持读取你在“信息”应用中的聊天。
            [notes] { $computer } 的系统不支持读取你在“备忘录”应用中的备忘录。
            [reminders] { $computer } 的系统不支持读取你的提醒事项。
           *[other] { $computer } 的系统不支持读取这些内容。
        }
    }
    .help = 更新系统可能会有帮助。如果没有帮助，请使用另一台电脑。
store_format_unknown = { $store ->
        [calendar] 无法读取你的日历，因为当前版本的“{ -browser-and-computer-use }”不认识它们的保存格式。
        [contacts] 无法读取你的联系人，因为当前版本的“{ -browser-and-computer-use }”不认识它们的保存格式。
        [mail] 无法读取你的邮件，因为当前版本的“{ -browser-and-computer-use }”不认识它们的保存格式。
        [messages] 无法读取你在“信息”应用中的聊天，因为当前版本的“{ -browser-and-computer-use }”不认识它们的保存格式。
        [notes] 无法读取你在“备忘录”应用中的备忘录，因为当前版本的“{ -browser-and-computer-use }”不认识它们的保存格式。
        [reminders] 无法读取你的提醒事项，因为当前版本的“{ -browser-and-computer-use }”不认识它们的保存格式。
       *[other] 无法读取这些内容，因为当前版本的“{ -browser-and-computer-use }”不认识它们的保存格式。
    }
    .help = 请更新“{ -browser-and-computer-use }”。
store_failed = { $store ->
        [calendar] 目前无法读取你的日历。
        [contacts] 目前无法读取你的联系人。
        [mail] 目前无法读取你的邮件。
        [messages] 目前无法读取你在“信息”应用中的聊天。
        [notes] 目前无法读取你在“备忘录”应用中的备忘录。
        [reminders] 目前无法读取你的提醒事项。
       *[other] 目前无法读取这些内容。
    }
    .help = 请稍后重试。如果一直这样，请检查保存这些内容的应用是否还能正常使用。
reader_unverified = { $store ->
        [calendar] 无法读取你的日历，因为“{ -browser-and-computer-use }”附带的一个程序与正在运行的版本不配套。
        [contacts] 无法读取你的联系人，因为“{ -browser-and-computer-use }”附带的一个程序与正在运行的版本不配套。
        [mail] 无法读取你的邮件，因为“{ -browser-and-computer-use }”附带的一个程序与正在运行的版本不配套。
        [messages] 无法读取你在“信息”应用中的聊天，因为“{ -browser-and-computer-use }”附带的一个程序与正在运行的版本不配套。
        [notes] 无法读取你在“备忘录”应用中的备忘录，因为“{ -browser-and-computer-use }”附带的一个程序与正在运行的版本不配套。
        [reminders] 无法读取你的提醒事项，因为“{ -browser-and-computer-use }”附带的一个程序与正在运行的版本不配套。
       *[other] 无法读取这些内容，因为“{ -browser-and-computer-use }”附带的一个程序与正在运行的版本不配套。
    }
    .help = 请更新“{ -browser-and-computer-use }”，或重新安装它。
mail_missing = { $computer ->
        [here] 这台电脑上的 Apple Mail 中没有邮件。
        [unnamed] 那台电脑上的 Apple Mail 中没有邮件。
       *[other] { $computer } 上的 Apple Mail 中没有邮件。
    }
    .help = { $computer ->
        [here] 请在这台电脑上打开 Apple Mail，添加邮箱账户，等邮件出现后重试。
        [unnamed] 请在那台电脑上打开 Apple Mail，添加邮箱账户，等邮件出现后重试。
       *[other] 请在 { $computer } 上打开 Apple Mail，添加邮箱账户，等邮件出现后重试。
    }
messages_missing = { $computer ->
        [here] 这台电脑上的“信息”应用中没有聊天。
        [unnamed] 那台电脑上的“信息”应用中没有聊天。
       *[other] { $computer } 上的“信息”应用中没有聊天。
    }
    .help = { $computer ->
        [here] 请在这台电脑上打开“信息”应用并登录，等聊天出现后重试。
        [unnamed] 请在那台电脑上打开“信息”应用并登录，等聊天出现后重试。
       *[other] 请在 { $computer } 上打开“信息”应用并登录，等聊天出现后重试。
    }
calendar_missing = { $computer ->
        [here] 这台电脑上没有可以读取的日历。
        [unnamed] 那台电脑上没有可以读取的日历。
       *[other] { $computer } 上没有可以读取的日历。
    }
    .help = 请安装 GNOME Calendar 或 Evolution，添加一个日历，然后重试。
reminders_missing = { $computer ->
        [here] 这台电脑上没有可以读取的任务列表。
        [unnamed] 那台电脑上没有可以读取的任务列表。
       *[other] { $computer } 上没有可以读取的任务列表。
    }
    .help = 请安装 Evolution，添加一个任务列表，然后重试。
contacts_missing = { $computer ->
        [here] 这台电脑上没有可以读取的通讯录。
        [unnamed] 那台电脑上没有可以读取的通讯录。
       *[other] { $computer } 上没有可以读取的通讯录。
    }
    .help = 请安装 GNOME Contacts 或 Evolution，添加一个通讯录，然后重试。
check_declined = 对“请验证身份”的回答是“否”，或者验证失败的次数太多。
    .help = 如果你仍想开启这项能力，请重试。
check_not_completed = “请验证身份”被关闭了，或者没有人及时回答。
    .help = 请重试并回答问题。
check_unavailable = { $computer ->
        [here] 目前无法在这台电脑上显示“请验证身份”。
        [unnamed] 目前无法在那台电脑上显示“请验证身份”。
       *[other] 目前无法在 { $computer } 上显示“请验证身份”。
    }
    .help = { $computer ->
        [here] 如果这台电脑的屏幕已锁定，请先解锁，然后重试。
        [unnamed] 如果那台电脑的屏幕已锁定，请先解锁，然后重试。
       *[other] 如果 { $computer } 的屏幕已锁定，请先解锁，然后重试。
    }
check_failed = 由于我们的错误，未能显示“请验证身份”。
    .help = 请重试。如果一直这样，请查看有没有新版本。
deny_needs_your_device = 你已在多台电脑上禁止这样做，因此不能直接解除这项禁止。
    .help = 请选择“再次允许”，并验证身份。
email_permissions_unavailable = 你为发送邮件允许或禁止的内容目前无法读取，也无法更改。
    .help = { $computer ->
        [here] 请检查这台电脑的磁盘是否已满。然后重试。
        [unnamed] 请检查那台电脑的磁盘是否已满。然后重试。
       *[other] 请检查 { $computer } 的磁盘是否已满。然后重试。
    }
permission_gone = 这项权限已经不存在，或者它只在一台电脑上有效。
    .help = 请重新查看你的权限。
permission_not_removed = 撤销未能保存，因此这项权限可能仍然有效。
    .help = { $computer ->
        [here] 请检查这台电脑的磁盘是否已满，然后重试。如果不起作用，请到 cortexkit.io/support 寻求帮助。
        [unnamed] 请检查那台电脑的磁盘是否已满，然后重试。如果不起作用，请到 cortexkit.io/support 寻求帮助。
       *[other] 请检查 { $computer } 的磁盘是否已满，然后重试。如果不起作用，请到 cortexkit.io/support 寻求帮助。
    }
shared_permission_unusable = { $computer ->
        [here] 你的电脑之间共享这项权限，但这台电脑无法使用它。
        [unnamed] 你的电脑之间共享这项权限，但那台电脑无法使用它。
       *[other] 你的电脑之间共享这项权限，但 { $computer } 无法使用它。
    }
    .help = { $computer ->
        [here] 请检查这台电脑是否仍与你的其他电脑相连。
        [unnamed] 请检查那台电脑是否仍与你的其他电脑相连。
       *[other] 请检查 { $computer } 是否仍与你的其他电脑相连。
    }
data_newer = { $computer ->
        [here] “{ -browser-and-computer-use }”在这台电脑上的数据是由更新版本保存的，正在运行的版本无法打开这些数据。
        [unnamed] “{ -browser-and-computer-use }”在那台电脑上的数据是由更新版本保存的，正在运行的版本无法打开这些数据。
       *[other] “{ -browser-and-computer-use }”在 { $computer } 上的数据是由更新版本保存的，正在运行的版本无法打开这些数据。
    }
    .help = 请更新“{ -browser-and-computer-use }”。
data_unreadable = { $computer ->
        [here] “{ -browser-and-computer-use }”无法读取它在这台电脑上的部分数据，例如权限。因此，它会拒绝你的 Fonso 的一些请求。你设置的禁止仍然有效。
        [unnamed] “{ -browser-and-computer-use }”无法读取它在那台电脑上的部分数据，例如权限。因此，它会拒绝你的 Fonso 的一些请求。你设置的禁止仍然有效。
       *[other] “{ -browser-and-computer-use }”无法读取它在 { $computer } 上的部分数据，例如权限。因此，它会拒绝你的 Fonso 的一些请求。你设置的禁止仍然有效。
    }
    .help = 请从备份中恢复“{ -browser-and-computer-use }”。
data_folder_open = { $computer ->
        [here] 这台电脑上的其他账户可以读取“{ -browser-and-computer-use }”保存的内容。
        [unnamed] 那台电脑上的其他账户可以读取“{ -browser-and-computer-use }”保存的内容。
       *[other] { $computer } 上的其他账户可以读取“{ -browser-and-computer-use }”保存的内容。
    }
    .help = 请让 { -cortexkit } 自行检查。它可以阻止这种情况继续发生。
permission_folder_unsafe = { $computer ->
        [here] 你已保存的权限目前不生效，因为这台电脑上的其他账户可以更改它们。
        [unnamed] 你已保存的权限目前不生效，因为那台电脑上的其他账户可以更改它们。
       *[other] 你已保存的权限目前不生效，因为 { $computer } 上的其他账户可以更改它们。
    }
    .help = { $folder ->
        [missing] 请确保只有你自己的账户可以更改保存这些权限的文件夹，然后重新启动“{ -browser-and-computer-use }”。
       *[other] 请确保只有你自己的账户可以更改 { $folder }，然后重新启动“{ -browser-and-computer-use }”。
    }
fonso_browser_moved = { $computer ->
        [here] 你的 Fonso 无法在这台电脑上打开自己的浏览器，因为浏览器的文件夹被移动过，或是从备份中恢复的。
        [unnamed] 你的 Fonso 无法在那台电脑上打开自己的浏览器，因为浏览器的文件夹被移动过，或是从备份中恢复的。
       *[other] 你的 Fonso 无法在 { $computer } 上打开自己的浏览器，因为浏览器的文件夹被移动过，或是从备份中恢复的。
    }
    .help = 请让一个 Fonso 使用它的浏览器。随后你会收到一张批准卡片，可以在上面确认文件夹是正确的。
calendar_reader_missing = { $computer ->
        [here] 这台电脑上缺少“{ -browser-and-computer-use }”的一个组件，因此你的 Fonso 无法读取你的日历、提醒事项和联系人。
        [unnamed] 那台电脑上缺少“{ -browser-and-computer-use }”的一个组件，因此你的 Fonso 无法读取你的日历、提醒事项和联系人。
       *[other] { $computer } 上缺少“{ -browser-and-computer-use }”的一个组件，因此你的 Fonso 无法读取你的日历、提醒事项和联系人。
    }
    .help = 请重新设置“{ -browser-and-computer-use }”，这样就能补回缺少的组件。
mail_reader_missing = { $computer ->
        [here] 这台电脑上缺少“{ -browser-and-computer-use }”的一个组件，因此你的 Fonso 无法读取你的邮件和你在“信息”应用中的聊天。
        [unnamed] 那台电脑上缺少“{ -browser-and-computer-use }”的一个组件，因此你的 Fonso 无法读取你的邮件和你在“信息”应用中的聊天。
       *[other] { $computer } 上缺少“{ -browser-and-computer-use }”的一个组件，因此你的 Fonso 无法读取你的邮件和你在“信息”应用中的聊天。
    }
    .help = 请重新设置“{ -browser-and-computer-use }”，这样就能补回缺少的组件。
mail_text_may_be_left = { $computer ->
        [here] 某封邮件的文字可能还留在这台电脑的“邮件”应用中，也就是签名“Alfonso temporary text”。
        [unnamed] 某封邮件的文字可能还留在那台电脑的“邮件”应用中，也就是签名“Alfonso temporary text”。
       *[other] 某封邮件的文字可能还留在 { $computer } 的“邮件”应用中，也就是签名“Alfonso temporary text”。
    }
    .help = { $computer ->
        [here] 请在这台电脑上打开“邮件”应用。如果 Alfonso 获准控制“邮件”，它会移除这个签名。否则，请在“邮件”的设置中删除它。
        [unnamed] 请在那台电脑上打开“邮件”应用。如果 Alfonso 获准控制“邮件”，它会移除这个签名。否则，请在“邮件”的设置中删除它。
       *[other] 请在 { $computer } 上打开“邮件”应用。如果 Alfonso 获准控制“邮件”，它会移除这个签名。否则，请在“邮件”的设置中删除它。
    }
chrome_folder_open = { $computer ->
        [here] 这台电脑上的其他程序可以更改你的 Fonso 使用的 Chrome。Alfonso 只检查 Chrome 的主文件，因此未必能发现所有更改。
        [unnamed] 那台电脑上的其他程序可以更改你的 Fonso 使用的 Chrome。Alfonso 只检查 Chrome 的主文件，因此未必能发现所有更改。
       *[other] { $computer } 上的其他程序可以更改你的 Fonso 使用的 Chrome。Alfonso 只检查 Chrome 的主文件，因此未必能发现所有更改。
    }
    .help = 请为电脑的所有用户安装 Chrome，这样其他程序就无法随意更改 Chrome。
chrome_folder_not_checked = { $computer ->
        [here] 未能检查这台电脑上的其他程序能否更改你的 Fonso 使用的 Chrome。这并不表示有问题。
        [unnamed] 未能检查那台电脑上的其他程序能否更改你的 Fonso 使用的 Chrome。这并不表示有问题。
       *[other] 未能检查 { $computer } 上的其他程序能否更改你的 Fonso 使用的 Chrome。这并不表示有问题。
    }
chrome_for_everyone_not_used = { $computer ->
        [here] 这台电脑上有一个受保护、不易被其他程序改动的 Chrome，但你的 Fonso 使用的是另一个。
        [unnamed] 那台电脑上有一个受保护、不易被其他程序改动的 Chrome，但你的 Fonso 使用的是另一个。
       *[other] { $computer } 上有一个受保护、不易被其他程序改动的 Chrome，但你的 Fonso 使用的是另一个。
    }
    .help = 请选择为所有用户安装的那个 Chrome。
fonso_chrome_left_open = { $computer ->
        [here] 为某个 Fonso 打开的 Chrome 窗口可能仍在这台电脑上开着。
        [unnamed] 为某个 Fonso 打开的 Chrome 窗口可能仍在那台电脑上开着。
       *[other] 为某个 Fonso 打开的 Chrome 窗口可能仍在 { $computer } 上开着。
    }
    .help = 这个窗口里没有你的书签和登录状态。请关闭它，或重新启动“{ -browser-and-computer-use }”。
fonso_chrome_not_checked = { $computer ->
        [here] 无法得知在这台电脑上为某个 Fonso 打开的 Chrome 窗口是否仍在使用。这并不表示有问题。
        [unnamed] 无法得知在那台电脑上为某个 Fonso 打开的 Chrome 窗口是否仍在使用。这并不表示有问题。
       *[other] 无法得知在 { $computer } 上为某个 Fonso 打开的 Chrome 窗口是否仍在使用。这并不表示有问题。
    }
    .help = 如果一直这样，请重新启动“{ -browser-and-computer-use }”。

a_browser_on_this_computer = 这台电脑上的一个浏览器。
ability_all_chats = { $ability }：所有聊天
ability_with_count = { $ability }：{ $noun ->
    [noun_app] { $count } 个应用
    [noun_calendar] { $count } 个日历
    [noun_chat] { $count } 个聊天
    [noun_command] { $count } 条命令
    [noun_contact_group] { $count } 个联系人列表
    [noun_mail_command] { $count } 条邮件命令
    [noun_mailbox] { $count } 个邮箱
    [noun_note_folder] { $count } 个备忘录文件夹
    [noun_reminder_list] { $count } 个提醒事项列表
   *[noun_site] { $count } 个网站
 }
ability_with_two_counts = { $ability }：{ $noun ->
    [noun_app] { $count } 个应用
    [noun_calendar] { $count } 个日历
    [noun_chat] { $count } 个聊天
    [noun_command] { $count } 条命令
    [noun_contact_group] { $count } 个联系人列表
    [noun_mail_command] { $count } 条邮件命令
    [noun_mailbox] { $count } 个邮箱
    [noun_note_folder] { $count } 个备忘录文件夹
    [noun_reminder_list] { $count } 个提醒事项列表
   *[noun_site] { $count } 个网站
 }和 { $second_noun ->
    [noun_app] { $second_count } 个应用
    [noun_calendar] { $second_count } 个日历
    [noun_chat] { $second_count } 个聊天
    [noun_command] { $second_count } 条命令
    [noun_contact_group] { $second_count } 个联系人列表
    [noun_mail_command] { $second_count } 条邮件命令
    [noun_mailbox] { $second_count } 个邮箱
    [noun_note_folder] { $second_count } 个备忘录文件夹
    [noun_reminder_list] { $second_count } 个提醒事项列表
   *[noun_site] { $second_count } 个网站
 }
access_on_listed_sites = { $access ->
    [browse] 此卡片列出的网站：“浏览”
    [edit] 此卡片列出的网站：“编辑”
   *[full] 此卡片列出的网站：“完全访问网站”
 }
access_on_public_sites = { $access ->
    [browse] 所有公开网站：“浏览”
    [edit] 所有公开网站：“编辑”
   *[full] 所有公开网站：“完全访问网站”
 }
accessibility = 无障碍功能
account = 账户
account_without_junk = { $account ->
    [missing] { $number ->
        [missing] { $address ->
            [missing] 另一个账户 · 除垃圾邮件（Junk、Spam）和废纸篓外的所有邮箱
           *[other] 另一个账户（{ $address }）· 除垃圾邮件（Junk、Spam）和废纸篓外的所有邮箱
        }
       *[other] { $address ->
            [missing] 另一个账户 { $number } · 除垃圾邮件（Junk、Spam）和废纸篓外的所有邮箱
           *[other] 另一个账户 { $number }（{ $address }）· 除垃圾邮件（Junk、Spam）和废纸篓外的所有邮箱
        }
    }
   *[other] { $address ->
        [missing] { $account } · 除垃圾邮件（Junk、Spam）和废纸篓外的所有邮箱
       *[other] { $account }（{ $address }）· 除垃圾邮件（Junk、Spam）和废纸篓外的所有邮箱
    }
 }
added_as_a_list_item = 将作为列表项添加。
added_as_an_unticked_item = 将作为未勾选的项目添加。
all_chats = 所有聊天
all_public_websites_in_browser = { $browser ->
    [own] 所有公开网站，在 Fonso 自己的浏览器中。
   *[yours] 所有公开网站，在你的 Chrome 中。
 }
all_public_websites_permission = 所有公开网站：{ $access ->
    [browse] 浏览
    [edit] 编辑
    [full] 完全访问网站
    [read_only] 只读
    [read] 读取
    [read_and_click] 读取并使用普通链接和按钮
    [read_and_type] 读取、输入和更改表单字段
   *[read_and_change] 读取、填写表单和进行持久性更改
 }
allow = 允许
allow_ability = 允许能力“{ $ability }”吗？
allow_access_in_your_chrome = 允许在你的 Chrome 中访问吗？
allow_app_control = 允许控制应用吗？
allow_browser_access = 允许在 Fonso 的浏览器中访问吗？
allow_in_app_for_a_while = { $app ->
    [missing] 允许 { $time }：在一个名称无法读取的应用中使用你的鼠标
   *[other] 允许 { $time }：在 { $app } 中使用你的鼠标
 }
allow_mouse_and_keyboard = 允许控制鼠标和键盘吗？
allow_mouse_in_app = { $app ->
    [missing] 允许在一个名称无法读取的应用中控制鼠标 { $time } 吗？
   *[other] 允许在 { $app } 中控制鼠标 { $time } 吗？
 }
allow_on_listed_sites_for_a_while = 最多允许 { $time }：下方列出的网站
allow_on_public_sites_for_a_while = 在所有公开网站上最多允许 { $time }
allow_on_sites_for_a_while = 最多允许 { $time }，仅限以下网站（不包括子域名）：{ $sites }
allow_once = 允许一次
allow_this_call_once = 允许一次，仅限这一个操作
allow_this_takeover_once = 允许控制你的鼠标和键盘一次，仅限这一个操作
allow_until_app_closes = 在应用关闭之前允许
always_allow_app = { $app ->
    [missing] 始终允许一个名称无法读取的应用
   *[other] 始终允许 { $app }
 }
always_allow_change = { $change ->
    [reminders_complete] 始终允许将这个列表中的提醒事项标记为已完成
    [reminders_reopen] 始终允许将这个列表中的提醒事项标记为未完成
    [reminders_create] 始终允许在这个列表中创建提醒事项
    [reminders_edit] 始终允许编辑这个列表中的提醒事项
    [events_create] 始终允许在这个日历中创建日程
    [events_edit] 始终允许编辑这个日历中的日程
    [contacts_create] 始终允许在这张卡片上所示的账户或联系人列表中创建联系人
    [contacts_edit] 始终允许编辑这张卡片上所示的账户或联系人列表中的联系人
    [notes_create] 始终允许在这个文件夹中创建备忘录
    [notes_append] 始终允许向这个文件夹中的备忘录添加文字
   *[notes_edit] 始终允许替换这个文件夹中备忘录的文字
 }
always_allow_change_note = { $change ->
    [reminders_complete] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能将这个列表中的提醒事项标记为已完成，直到你在“权限”页面撤销这项权限。
    [reminders_reopen] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能将这个列表中的提醒事项标记为未完成，直到你在“权限”页面撤销这项权限。
    [reminders_create] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能在这个列表中创建提醒事项，直到你在“权限”页面撤销这项权限。
    [reminders_edit] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能编辑这个列表中的提醒事项，直到你在“权限”页面撤销这项权限。
    [events_create] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能在这个日历中创建日程，直到你在“权限”页面撤销这项权限。
    [events_edit] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能编辑这个日历中的日程，直到你在“权限”页面撤销这项权限。
    [contacts_create] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能在这张卡片上所示的账户或联系人列表中创建联系人，直到你在“权限”页面撤销这项权限。
    [contacts_edit] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能编辑这张卡片上所示的账户或联系人列表中的联系人，直到你在“权限”页面撤销这项权限。
    [notes_create] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能在这个文件夹中创建备忘录，直到你在“权限”页面撤销这项权限。
    [notes_append] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能向这个文件夹中的备忘录添加文字，直到你在“权限”页面撤销这项权限。
   *[notes_edit] “始终允许”也会批准这次更改。此后，这个 Fonso 无需询问你，就能替换这个文件夹中备忘录的文字，直到你在“权限”页面撤销这项权限。
 }
always_allow_computer = 始终允许使用整台电脑，但不包括终端
always_allow_emails_to = { $where ->
    [this_computer] { $fonso ->
        [missing] 发送邮件，并始终允许这个 Fonso 向 { $address } 发送邮件，仅限在这台电脑上
       *[other] 发送邮件，并始终允许 { $fonso } 向 { $address } 发送邮件，仅限在这台电脑上
    }
   *[unsaid] { $fonso ->
        [missing] 发送邮件，并始终允许这个 Fonso 向 { $address } 发送邮件
       *[other] 发送邮件，并始终允许 { $fonso } 向 { $address } 发送邮件
    }
 }
always_allow_on_listed_sites = { $where ->
    [this_computer] 始终允许（仅限在这台电脑上）：下方列出的网站
   *[unsaid] 始终允许：下方列出的网站
 }
always_allow_on_public_sites = { $where ->
    [this_computer] 在所有公开网站上始终允许（仅限在这台电脑上）
   *[unsaid] 在所有公开网站上始终允许
 }
always_allow_on_sites = { $where ->
    [this_computer] { $domains ->
        [missing] { $sites ->
            [missing] 在这些网站上始终允许（仅限在这台电脑上）
           *[other] 始终允许（仅限在这台电脑上），仅限以下网站（不包括子域名）：{ $sites }
        }
       *[other] { $sites ->
            [missing] 始终允许（仅限在这台电脑上），以下网站（包括所有子域名）：{ $domains }
           *[other] 始终允许（仅限在这台电脑上），以下网站（包括所有子域名）：{ $domains }；仅限以下网站（不包括子域名）：{ $sites }
        }
    }
   *[unsaid] { $domains ->
        [missing] { $sites ->
            [missing] 在这些网站上始终允许
           *[other] 始终允许，仅限以下网站（不包括子域名）：{ $sites }
        }
       *[other] { $sites ->
            [missing] 始终允许，以下网站（包括所有子域名）：{ $domains }
           *[other] 始终允许，以下网站（包括所有子域名）：{ $domains }；仅限以下网站（不包括子域名）：{ $sites }
        }
    }
 }
an_app_without_a_readable_name = 一个名称无法读取的应用
another_account = { $number ->
    [missing] 另一个账户
   *[other] 另一个账户 { $number }
 }
app = 应用
app_by_identifier = 应用 { $app }
application_changed = 这个应用已更改
apps_it_may_use = 可以使用的应用
ask_for_app = { $app ->
    [missing] 允许访问一个名称无法读取的应用吗？
   *[other] 允许访问 { $app } 吗？
 }
ask_for_more_website_access = { $browser ->
    [own] Fonso 自己的浏览器
   *[yours] 你的 Chrome
 }：{ $access ->
    [edit] { $public ->
        [none] 把权限提高到“编辑”吗？
        [browse] 要在此卡片列出的网站上把权限提高到“编辑”，或在所有公开网站上允许“浏览”吗？
       *[edit] 要在此卡片列出的网站上把权限提高到“编辑”，或在所有公开网站上允许“编辑”吗？
     }
   *[full] { $public ->
        [none] 把权限提高到“完全访问网站”，包括登录和付款表单吗？
        [browse] 要在此卡片列出的网站上把权限提高到“完全访问网站”（包括登录和付款表单），或在所有公开网站上允许“浏览”吗？
       *[edit] 要在此卡片列出的网站上把权限提高到“完全访问网站”（包括登录和付款表单），或在所有公开网站上允许“编辑”吗？
     }
 }
ask_for_mouse_and_keyboard = 允许控制你的鼠标和键盘吗？
ask_for_mouse_in_app = { $app ->
    [missing] 允许在一个名称无法读取的应用中使用你的鼠标 { $time } 吗？
   *[other] 允许在 { $app } 中使用你的鼠标 { $time } 吗？
 }
ask_for_website_access = { $browser ->
    [own] Fonso 自己的浏览器
   *[yours] 你的 Chrome
 }：{ $access ->
    [browse] { $public ->
        [none] 允许“浏览”吗？
        [browse] 要在此卡片列出的网站上允许“浏览”，或在所有公开网站上允许“浏览”吗？
       *[edit] 要在此卡片列出的网站上允许“浏览”，或在所有公开网站上允许“编辑”吗？
     }
    [edit] { $public ->
        [none] 允许“编辑”吗？
        [browse] 要在此卡片列出的网站上允许“编辑”，或在所有公开网站上允许“浏览”吗？
       *[edit] 要在此卡片列出的网站上允许“编辑”，或在所有公开网站上允许“编辑”吗？
     }
   *[full] { $public ->
        [none] 允许“完全访问网站”，包括登录和付款表单吗？
        [browse] 要在此卡片列出的网站上允许“完全访问网站”（包括登录和付款表单），或在所有公开网站上允许“浏览”吗？
       *[edit] 要在此卡片列出的网站上允许“完全访问网站”（包括登录和付款表单），或在所有公开网站上允许“编辑”吗？
     }
 }
ask_to_change_item = { $change ->
    [reminders_complete] 将这条提醒事项标记为已完成吗？
    [reminders_reopen] 将这条提醒事项标记为未完成吗？
    [reminders_create] 创建这条提醒事项吗？
    [reminders_edit] 编辑这条提醒事项吗？
    [events_create] 创建这个日程吗？
    [events_edit] 编辑这个日程吗？
    [contacts_create] 创建这个联系人吗？
    [contacts_edit] 编辑这个联系人吗？
    [notes_create] 创建这条备忘录吗？
    [notes_append] 将这段文字添加到备忘录吗？
    [notes_edit] 替换备忘录中的这段文字吗？
    [reminders_delete] 删除这条提醒事项吗？
    [events_delete] 删除这个日程吗？
    [contacts_delete] 删除这个联系人吗？
   *[notes_delete] 删除这条备忘录吗？
 }
ask_to_clear_the_record = 忘记上次打开的 Fonso 浏览器，以便打开新的浏览器吗？
ask_to_copy_login = 把你在 { $site } 的登录状态复制到 Fonso 的浏览器中吗？
ask_to_save_login = 把你在 { $site } 的登录状态保存到“{ -credential-vault }”中吗？
ask_to_send_this_email = 用 Apple Mail 发送这封邮件吗？
ask_to_send_this_reply = 用 Apple Mail 发送这封回复吗？
ask_to_use_profiles_here = 使用新位置上的 Fonso 浏览器配置文件吗？
before_clearing = 在此之前
block_email = 阻止发送邮件
block_email_anywhere = 阻止用 Apple Mail 从任何账户发送邮件
block_email_anywhere_to = 阻止用 Apple Mail 从任何账户向 { $to } 发送邮件
block_email_anywhere_to_anyone = 阻止用 Apple Mail 从任何账户向任何收件人发送邮件
block_email_anywhere_to_domain = 阻止用 Apple Mail 从任何账户向 { $domain } 域名下的任何收件人发送邮件
block_email_from_this_account = 阻止从这个账户发送邮件
browser = 浏览器
browser_checks = { $programs ->
    [none_uses_it] 没有正在运行的程序在使用 Fonso 浏览器的配置文件。
    [one_uses_it] 有一个正在运行的程序在使用 Fonso 浏览器的配置文件。
   *[not_all_checked] 未能检查所有正在运行的程序。
 }{ $lock ->
    [gone] 浏览器的锁定文件已经不在。
    [closed_program] 浏览器的锁定文件指向一个已关闭的程序。
    [other_program] 浏览器的锁定文件指向一个不是浏览器的程序。
    [running_browser] 浏览器的锁定文件指向一个正在运行的浏览器。
    [other_computer] 浏览器的锁定文件是在另一台电脑上创建的。
   *[unreadable] 无法读取浏览器的锁定文件。
 }
browser_launched = 浏览器启动时间
browser_profiles_moved = 浏览器配置文件已移动
browser_state = { $state ->
    [available] 有登录状态
    [other_keychain] 无法复制（钥匙串不同）
    [temporary] 只保存了临时登录状态
    [nothing_saved] 没有保存任何内容
    [protected_by_system] 操作系统保护着这个浏览器的数据
    [unreadable] 无法读取已保存的登录状态
    [safari] 无法从 Safari 复制
   *[not_copyable] 无法复制
 }
calendars_it_may_read = 可以读取的日历
can_read = 可以读取。
can_read_and_act = 可以读取，也可以按按钮、填写内容和输入文字。
change = 更改
change_cannot_be_undone = { $item ->
    [reminder] 这条提醒事项可能还有这里没有显示的详细信息。删除后无法在 Alfonso 中撤销。
    [event] 这个日程可能还有这里没有显示的详细信息。删除后无法在 Alfonso 中撤销。
    [contact] 这个联系人可能还有这里没有显示的详细信息。删除后无法在 Alfonso 中撤销。
   *[note] 这条备忘录可能还有这里没有显示的详细信息。删除后无法在 Alfonso 中撤销。
 }
change_item = { $change ->
    [reminders_complete] 将提醒事项标记为已完成
    [reminders_reopen] 将提醒事项标记为未完成
    [reminders_create] 创建提醒事项
    [reminders_edit] 编辑提醒事项
    [events_create] 创建日程
    [events_edit] 编辑日程
    [contacts_create] 创建联系人
    [contacts_edit] 编辑联系人
    [notes_create] 创建备忘录
    [notes_append] 向备忘录添加文字
    [notes_edit] 替换备忘录中的文字
    [reminders_delete] 删除提醒事项
    [events_delete] 删除日程
    [contacts_delete] 删除联系人
   *[notes_delete] 删除备忘录
 }
change_permission = { $change ->
    [reminders_complete] 将提醒事项标记为已完成
    [reminders_reopen] 将提醒事项标记为未完成
    [reminders_create] 创建提醒事项
    [reminders_edit] 编辑提醒事项
    [events_create] 创建日程
    [events_edit] 编辑日程
    [contacts_create] 创建联系人
    [contacts_edit] 编辑联系人
    [notes_create] 创建备忘录
    [notes_append] 向备忘录添加文字
    [notes_edit] 替换备忘录中的文字
    [reminders_delete] 删除提醒事项
    [events_delete] 删除日程
   *[contacts_delete] 删除联系人
 }
change_permission_place = { $kind ->
    [list] { $place ->
        [missing] { $account ->
            [missing] 未命名的列表
           *[other] 未命名的列表（{ $account }）
        }
       *[other] { $account ->
            [missing] 列表“{ $place }”
           *[other] 列表“{ $place }”（{ $account }）
        }
    }
    [calendar] { $place ->
        [missing] { $account ->
            [missing] 未命名的日历
           *[other] 未命名的日历（{ $account }）
        }
       *[other] { $account ->
            [missing] 日历“{ $place }”
           *[other] 日历“{ $place }”（{ $account }）
        }
    }
    [contacts] { $place ->
        [missing] { $account ->
            [missing] 未命名账户或联系人列表中的联系人
           *[other] 未命名账户或联系人列表中的联系人（{ $account }）
        }
       *[other] { $account ->
            [missing] “{ $place }”中的联系人
           *[other] “{ $place }”中的联系人（{ $account }）
        }
    }
   *[folder] { $place ->
        [missing] { $account ->
            [missing] 未命名的文件夹
           *[other] 未命名的文件夹（{ $account }）
        }
       *[other] { $account ->
            [missing] 文件夹“{ $place }”
           *[other] 文件夹“{ $place }”（{ $account }）
        }
    }
 }
chats_it_may_read = 可以读取的聊天
checked = 检查结果
checks_run_again = 以上内容会再检查一次。
choose_people_in_abilities = 如果只想选择特定的人，请改在“能力”页面开启“{ $ability }”。
chosen_mail_accounts_also_allow_writing = Fonso 还可以用你选中的每个账户，以你的名义写邮件。
clear_it = 忘记它
commands = 命令
contact_groups_it_may_read = 可以读取的联系人列表
contact_leaves_every_group = 删除后，该联系人会从所属账户及其所在的所有联系人列表中移除，而不只是从这张卡片上所示的账户或列表中移除。
copy_a_login = 复制登录状态
copy_login_from = 从 { $browser } 复制我的登录状态
covers = 适用范围
covers_every_app = 适用于所有应用，包括接管你的鼠标和键盘。
covers_every_app_but_terminals = 适用于除终端外的所有应用，包括接管你的鼠标和键盘。
create_draft_in_mail = 在“邮件”应用中创建邮件草稿
decline = 拒绝
different_apps_run_in_it = 这个程序中可以运行不同的应用。你的允许对其中每一个都有效。
domains_are = 网站（包括所有子域名）：{ $domains }
dont_allow = 不允许
dont_reply = 不发送回复
dont_send = 不发送
email = 邮件
email_already_answered = 这封邮件已经有人回复过。
email_looks_automatic = 这看起来是一封自动邮件。回复可能没有人看。
email_not_checked = Alfonso 未能检查这封邮件。它可能是伪造的，也可能已经有人回复过。
email_sender_not_proven = Alfonso 无法判断这封邮件是否真的来自这个地址。
ends_early_after_a_restart = 如果“{ -browser-and-computer-use }”重新启动，会提前结束。
export_photoshop_document = 将打开的 Photoshop 文档导出到“图片 › Alfonso”
fix_the_fonso_browser = 修复 Fonso 的浏览器
from = 复制来源
front_and_pointer_in_any_app = 在屏幕上的任何应用中：把应用切换到最前面，在其中输入文字，并移动你真正的鼠标指针。
i_sign_in_myself = 我自己登录
in_a_new_empty_window = { $system ->
    [windows] 你会在一个新的空白浏览器窗口中登录。你自己的浏览器不受影响。这次登录使用的临时文件夹只存在几分钟。在 Windows 上，除系统自带的备份外，其他备份程序在此期间可能会备份它。
   *[any] 你会在一个新的空白浏览器窗口中登录。你自己的浏览器不受影响。
 }
in_your_login_store = 在这台电脑上的“{ -credential-vault }”里。
invitees_may_be_notified = 受邀人可能会收到通知。
keep_it_locked = 保持锁定
keeps_profiles = 保留 { $count } 个浏览器配置文件。
last_browser_not_confirmed_closed = 重新启动后，CortexKit 无法确认上一个 Fonso 浏览器是否已关闭。
launched_at = { $at }
let_fonso_use_ability = 允许 { $fonso } 使用能力“{ $ability }”吗？
limit = 影响范围
location = 新位置
mail_adds_it_below = “邮件”应用会把它加在回复下方。
mail_drafts_uses_readable_accounts = Fonso 写邮件时，只能用你允许它读取邮件的账户。
mail_it_may_read = 可以读取的邮件
mailboxes_it_may_read = 可以读取的邮箱
map_place_removed = 日程地点还标在地图上。这次更改会移除地图上的标记，只保留地点文字（如果有）。
may_sign_you_out_elsewhere = 有些网站同一时间只允许一次登录。在这里登录后，你在其他浏览器中可能会退出这个网站。
may_submit_forms = Fonso 可以提交以下表单：{ WORDS($forms, -cerebellum-forms) }。
mouse_by_identifier = 在应用 { $app } 中使用你的鼠标
mouse_control_in_app = { $app ->
    [missing] 在名称无法读取的应用中控制鼠标
   *[other] 在 { $app } 中控制鼠标
 }
mouse_in_app_covers = { $app ->
    [missing] 此权限允许在接下来的 { $time } 内，在一个名称无法读取的应用中使用你的鼠标。在此期间，这个应用可能会切换到最前面。
   *[other] 此权限允许在接下来的 { $time } 内，在 { $app } 中使用你的鼠标。在此期间，这个应用可能会切换到最前面。
 }
named_access_covers = { $access ->
    [browse] 浏览：读取页面，点击普通的链接和按钮。
    [edit] 编辑：读取页面，点击普通的链接和按钮，输入文字，并更改表单中的内容。
   *[full] 完全访问网站：读取、点击、填写表单，并做出永久更改。这包括保存、发送和发布，以及提交登录表单、付款表单和浏览器无法完全检查的表单。
 }
no_alert_for_due_time = 到设定的时间，这条提醒事项不会发出通知。
no_cookie_is_read = 此后，Fonso 可以用你的身份使用这个网站。任何 Fonso 或辅助智能体都不会读取 Cookie 本身。
not_audited = 未经 CortexKit 审查。
note = 注意
note_folders_it_may_read = 可以读取的备忘录文件夹
notes_keeps_recently_deleted = “备忘录”应用会将这条备忘录在“最近删除”中最多保留 30 天。
nothing_would_be_different = { $item ->
    [reminder] 这条提醒事项不会有任何变化。
    [event] 这个日程不会有任何变化。
   *[contact] 这个联系人不会有任何变化。
 }
noun_app = 应用
noun_calendar = 日历
noun_chat = 聊天
noun_command = 命令
noun_contact_group = 联系人列表
noun_mail_command = 命令
noun_mailbox = 邮箱
noun_note_folder = 备忘录文件夹
noun_reminder_list = 提醒事项列表
noun_site = 网站
number_of_profiles = { $count }
only_fonso_profiles = 只影响 Fonso 浏览器的配置文件，不影响你自己的浏览器。
only_over_https = 仅限通过标准端口（443）的加密连接（HTTPS）。
opened_after_sign_in = 登录后打开的页面
organizer_turn_on_read_only = 这只允许 Fonso 读取。进行更改需要另外设置。
original_email = 原邮件
other_browsers = 其他浏览器
other_programs_can_change_it = 其他程序可以更改这个应用的文件。
permission_catching_up = 这台电脑正在检查是否有变化，在此期间此权限暂停生效。
photoshop_commands = Photoshop 命令
photoshop_export_location = 将打开的 Photoshop 文档以图片形式保存到“图片 › Alfonso”。
photoshop_permission_prompt = macOS 会询问一次是否允许“{ -browser-and-computer-use }”控制 Photoshop。
privacy = 隐私
profiles_affected = 受影响的配置文件
public_sites_ask_again = 对于浏览器识别为保存、发送、发布或提交表单的操作，Fonso 需要另外获得批准。
publisher = 发布者
publisher_and_version = { $publisher } · 版本 { $version }
reading_and_acting_in_app = 在这个应用中读取和操作。
reminder_lists_it_may_read = 可以读取的提醒事项列表
reply = 发送回复
reply_to_this_email = 回复这封邮件吗？
save_a_login = 保存登录状态
see_photoshop_documents = 查看在 Photoshop 中打开的文档名称
send = 发送
send_email = 发送邮件
send_email_from_this_account = 从这个账户发送邮件
send_email_from_to = 从 { $from } 向 { $to } 发送邮件
send_email_from_to_anyone = 从 { $from } 向任何收件人发送邮件
send_email_from_to_domain = 从 { $from } 向 { $domain } 域名下的任何收件人发送邮件
send_email_in_mail = 用“邮件”应用发送邮件
send_email_with_apple_mail = 用 Apple Mail 发送邮件
shows_your_own_network = 这个页面还会显示你自己网络中的内容。如果你允许访问，Fonso 也会看到这些内容。
sign_in_page = 登录页面
signature_has_changed = 自你允许这个应用以来，它的数字签名已经改变。它可能不是你当时允许的那个应用。
site = 网站
site_can_save_by_itself = Fonso 点击或输入时，网站可能会保存更改。这些限制只约束 Fonso 的操作，不约束网站如何响应。
site_with_subdomains_in_browser = { $browser ->
    [own] { $site }（包括所有子域名），在 Fonso 自己的浏览器中。
   *[yours] { $site }（包括所有子域名），在你的 Chrome 中。
 }
site_without_subdomains_in_browser = { $browser ->
    [own] { $site }（不包括子域名），在 Fonso 自己的浏览器中。
   *[yours] { $site }（不包括子域名），在你的 Chrome 中。
 }
sites_are = 网站（不包括子域名）：{ $sites }
sites_it_may_open = 可以打开的网站
storage = 保存位置
subdomains_only_over_https = 对于包括子域名的网站：仅限通过标准端口（443）的加密连接（HTTPS）。
switches_accessibility_on = 这也会开启桌面的无障碍功能。没有它，Fonso 就看不到你的应用。
terminal_runs_commands = { $fonso ->
    [missing] 在终端中，这个 Fonso 可以用你的身份运行任何命令。
   *[other] 在终端中，{ $fonso } 可以用你的身份运行任何命令。
 }
the_ability = { $ability }
the_fonso_browser_profile = Fonso 浏览器的配置文件
the_fonso_browser_profiles = Fonso 浏览器的配置文件
these_sites = { $sites }
time_not_recorded = 时间没有记录
to_stop = 如何停止
touch_mouse_or_keyboard = 移动鼠标或按任意键。
unknown = 未知
use_app_for_a_while = { $app ->
    [missing] 允许 { $time }：一个名称无法读取的应用
   *[other] 允许 { $time }：{ $app }
 }
use_computer_for_a_while = 允许使用整台电脑 { $time }
use_them_here = 在新位置使用
warning = 警告
website_permission = { $reach ->
    [exact] { $site }
   *[with_subdomains] { $site }（包括所有子域名）
 }：{ $access ->
    [browse] 浏览
    [edit] 编辑
    [full] 完全访问网站
    [read_only] 只读
    [read] 读取
    [read_and_click] 读取并使用普通链接和按钮
    [read_and_type] 读取、输入和更改表单字段
   *[read_and_change] 读取、填写表单和进行持久性更改
 }
what_access_covers = { $access ->
    [browse] 读取页面，点击普通的链接和按钮。
    [edit] 读取页面，点击普通的链接和按钮，输入文字，并更改表单中的内容。
   *[full] 读取、点击、填写表单，并做出永久更改。这包括保存、发送和发布，以及提交登录表单、付款表单和浏览器无法完全检查的表单。
 }
whole_computer = 整台电脑
whole_computer_with_mouse = 整台电脑，包括你的鼠标和键盘
why = 原因
writing_in_apple_mail = 在 Apple Mail 中写邮件
your_chrome = 你的 Chrome
your_mouse_and_keyboard = 你的鼠标和键盘
your_own_chrome = 你自己的 Chrome，其中有你的登录状态
your_own_network = 你自己的网络
card_site_question = { $access ->
    [browse] { $fonso ->
        [missing] 允许这个 Fonso 浏览 { $sites } 吗？
       *[other] 允许 { $fonso } 浏览 { $sites } 吗？
     }
    [edit] { $fonso ->
        [missing] 允许这个 Fonso 在 { $sites } 上输入内容吗？
       *[other] 允许 { $fonso } 在 { $sites } 上输入内容吗？
     }
   *[full] { $fonso ->
        [missing] 允许这个 Fonso 在 { $sites } 上做任何事吗？
       *[other] 允许 { $fonso } 在 { $sites } 上做任何事吗？
     }
 }
card_site_question_count = { $access ->
    [browse] { $fonso ->
        [missing] 允许这个 Fonso 浏览这 { $count } 个网站吗？
       *[other] 允许 { $fonso } 浏览这 { $count } 个网站吗？
     }
    [edit] { $fonso ->
        [missing] 允许这个 Fonso 在这 { $count } 个网站上输入内容吗？
       *[other] 允许 { $fonso } 在这 { $count } 个网站上输入内容吗？
     }
   *[full] { $fonso ->
        [missing] 允许这个 Fonso 在这 { $count } 个网站上做任何事吗？
       *[other] 允许 { $fonso } 在这 { $count } 个网站上做任何事吗？
     }
 }
card_site_question_this = { $access ->
    [browse] { $fonso ->
        [missing] 允许这个 Fonso 浏览这个网站吗？
       *[other] 允许 { $fonso } 浏览这个网站吗？
     }
    [edit] { $fonso ->
        [missing] 允许这个 Fonso 在这个网站上输入内容吗？
       *[other] 允许 { $fonso } 在这个网站上输入内容吗？
     }
   *[full] { $fonso ->
        [missing] 允许这个 Fonso 在这个网站上做任何事吗？
       *[other] 允许 { $fonso } 在这个网站上做任何事吗？
     }
 }
card_sites = 网站
card_site_own_browser = Fonso 会使用自己的浏览器。
card_site_chrome = Fonso 会使用你的 Chrome，并沿用你的登录状态。
card_site_browse_already = 此前，Fonso 在那里只能浏览。
card_site_browse = 允许后，它可以读取页面，并使用普通的链接和按钮。
card_site_browse_can_save = 在有些网站上，仅仅点击一下就可能保存内容。
card_site_edit = 允许后，Fonso 可以阅读页面、点击和填写输入框。只有浏览器识别出表单时，Fonso 才会在提交前再次征求你的同意。
card_site_edit_if_allowed = 允许后，Fonso 可以阅读页面、点击和填写输入框。只有浏览器识别出表单时，Fonso 才会在提交前再次征求你的同意。
card_site_local_network = 页面还会显示你自己网络中的内容。{ $fonso ->
    [missing] 这个 Fonso 也会看到这些内容。
   *[other] { $fonso } 也会看到这些内容。
 }
card_site_edit_can_save = 在有些网站上，仅仅点击或输入就可能保存内容。
card_site_full = 允许后，你在那里能做的事，Fonso 都能做，包括登录、付款、发送和发布。
card_allow_for_minutes = 允许 { $time }
card_allow_always = { $where ->
    [this_computer] 始终允许（仅限在这台电脑上）
   *[unsaid] 始终允许
 }
card_site_subdomains = { $sites ->
    [one] 也适用于这个网站的所有子域名。
   *[several] 也适用于这些网站的所有子域名。
 }
card_site_subdomains_some = 也适用于以下网站的所有子域名：{ $sites }。
card_site_subdomains_of_domains = 也适用于 { $domains } 及其所有子域名。
card_allow_public_for_minutes = 在所有公开网站上允许 { $time }
card_allow_public_always = { $where ->
    [this_computer] 在所有公开网站上始终允许（仅限在这台电脑上）
   *[unsaid] 在所有公开网站上始终允许
 }
card_site_public_type_not_send = 在那些网站上，Fonso 可以输入内容，但不能发送。
card_site_public_chat_exception = 在 Slack、Discord 和 Telegram 中，Fonso 输入内容前仍会先问你。
card_chat_write_as_you = Fonso 可以在那里以你的名义给任何人写消息，也包括你的其他 Fonso。
card_app_question = { $app ->
    [missing] { $fonso ->
        [missing] 允许这个 Fonso 使用一个名称无法读取的应用吗？
       *[other] 允许 { $fonso } 使用一个名称无法读取的应用吗？
     }
   *[other] { $fonso ->
        [missing] 允许这个 Fonso 使用 { $app } 吗？
       *[other] 允许 { $fonso } 使用 { $app } 吗？
     }
 }
card_app_signature_changed = 你上次允许使用这个应用后，它的数字签名变了。现在的应用可能不是原来的那个。
card_app_access = Fonso 可以读取这个应用中的内容，并在其中操作。
card_app_access_named = { $fonso ->
    [missing] 这个 Fonso
   *[other] { $fonso }
 } 可以读取这个应用中的内容，并在其中操作。
card_terminal_access = 在终端中，Fonso 可以用你在这台电脑上的账户权限运行任何命令。
card_app_files_can_change = 其他程序可以更改这个应用的文件，所以应用一关闭，授权就会失效。
card_shared_runtime = { $app ->
    [missing] 这个应用里可以运行其他应用。你的授权对它们全都有效。
   *[other] { $app } 中可以运行其他应用。你的授权对它们全都有效。
 }
card_allow_once = 允许一次
card_allow_until_closed = 允许到应用关闭为止
card_mouse_keyboard_question = { $fonso ->
    [missing] 允许这个 Fonso 使用你的鼠标和键盘吗？
   *[other] 允许 { $fonso } 使用你的鼠标和键盘吗？
 }
card_mouse_keyboard_access = Fonso 可以把任何应用切换到最前面、输入文字，并移动你的鼠标指针。
card_mouse_app_question = { $app ->
    [missing] { $fonso ->
        [missing] 允许这个 Fonso 在一个名称无法读取的应用中使用你的鼠标 { $time } 吗？
       *[other] 允许 { $fonso } 在一个名称无法读取的应用中使用你的鼠标 { $time } 吗？
     }
   *[other] { $fonso ->
        [missing] 允许这个 Fonso 在 { $app } 中使用你的鼠标 { $time } 吗？
       *[other] 允许 { $fonso } 在 { $app } 中使用你的鼠标 { $time } 吗？
     }
 }
card_mouse_app_front = { $app ->
    [missing] 这个应用可能会切换到最前面。
   *[other] { $app } 可能会切换到最前面。
 }
card_mouse_stop = 要让 Fonso 停下，请移动鼠标或按任意键。
card_computer_for_minutes = 允许使用整台电脑 { $time }
card_computer_for_minutes_detail = Fonso 可以使用所有应用，也能控制你的鼠标和键盘。
card_computer_always = 始终允许使用整台电脑，但不包括终端
card_computer_always_detail = Fonso 可以使用其他所有应用，也能控制你的鼠标和键盘。
card_computer_always_with_exceptions = 始终允许使用整台电脑，但有例外
card_computer_always_exceptions_detail = Fonso 可以使用所有应用，也能控制你的鼠标和键盘。每次使用终端、Slack、Discord 或 Telegram 前，Fonso 都会先征求你的同意。
card_login_capture_question = 把你在 { $site } 的登录状态保存到“{ -credential-vault }”中吗？
card_login_new_window = 由你自己在一个新的浏览器窗口中登录。
card_login_may_sign_out = 之后，有些网站会让你在其他浏览器中退出登录。
card_login_windows_backup = 在 Windows 上，登录用的临时文件夹只保留几分钟。Windows 自带的备份会跳过它，其他备份程序则可能在这几分钟内把文件夹连同里面的登录状态一起备份。
card_login_copy_question = 把你在 { $site } 的登录状态复制到 Fonso 的浏览器中吗？
card_login_copy_access = { $fonso ->
    [missing] 之后，这个 Fonso 可以用你的身份使用这个网站，但无法读取 Cookie 本身。
   *[other] 之后，{ $fonso } 可以用你的身份使用这个网站，但无法读取 Cookie 本身。
 }
card_browser_forget_question = 把上次打开的 Fonso 浏览器视为已关闭，以便打开新的浏览器吗？
card_browser_forget_recheck = 重新启动后，CortexKit 无法确认上一个浏览器是否已关闭。CortexKit 会在把它视为已关闭之前再检查一次。
card_browser_started = 启动时间
card_browser_profiles_question = 使用新位置上的 Fonso 浏览器配置文件吗？
card_browser_profiles_kept = 保留 { $count } 个浏览器配置文件。
