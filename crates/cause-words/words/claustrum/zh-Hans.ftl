account_changed = 新的登录属于另一个账户、组织、工作区或另一个人。
    .help = 请看看要保留哪个登录。目前没有替换任何内容。
account_deletion_requested = 有人请求删除你的账户。
    .help = 如果不是你本人，请立即停止删除。
account_device_requested = 有一台新设备想加入你的账户。
    .help = 如果你不认识它，请取消这个请求。
account_link_requested = 有人请求把另一个账户关联到你的账户。
    .help = 如果不是你本人，请取消这个请求。
account_removal_requested = 有人请求从你的账户中移除一台设备。
    .help = 如果不是你本人，请取消这个请求。
approval_declined = 你拒绝了确认。
approval_unavailable = 保险库没有得到确认。
    .help = 请先查看更改是否已生效，再决定是否重试。
bus_unreachable = 你的电脑之间目前无法同步更改。
    .help = 更改可能要更久才能传到你的其他电脑。
claude_ended = 有一个 Claude 登录已失效。
    .help = 要继续使用，请重新登录。
claude_ending = 有一个 Claude 登录即将过期。
    .help = 要继续使用，请重新登录。
earlier_recovery_key = 以前的一个恢复密钥又开始使用了。
    .help = 请查看哪个恢复密钥能打开这个保险库。较新的那个可能已经无效。
empty_vault_key_missing = 找不到这个保险库的密钥。
    .help = 你还没有在这个保险库中保存任何内容。请用一个新的保险库重新开始。
grant_revocations_pending = “{ -credential-vault }”正在检查它关闭期间被撤销的权限。
    .help = 一些已经授予的权限需要等待。如果一直这样，请让 CortexKit 自行检查。
key_file_missing = 保险库的密钥文件缺失，或打不开这个保险库。
    .help = 请把原来的密钥文件放回去。
key_file_recoverable = 保险库的密钥文件缺失，或打不开这个保险库。
    .help = 请把原来的密钥文件放回去，或使用你的恢复密钥。
key_missing_recoverable = { $computer ->
        [here] 这台电脑找不到能打开保险库的密钥。
        [unnamed] 那台电脑找不到能打开保险库的密钥。
       *[other] { $computer } 找不到能打开保险库的密钥。
    }
    .help = 请用你的恢复密钥打开保险库。
key_missing_without_recovery = { $computer ->
        [here] 这台电脑打不开保险库，而且没有恢复密钥。
        [unnamed] 那台电脑打不开保险库，而且没有恢复密钥。
       *[other] { $computer } 打不开保险库，而且没有恢复密钥。
    }
    .help = 没有原来的密钥，就无法打开已保存的内容。
key_source_unreadable = 保险库读不出它的密钥保存在哪里。
    .help = 请发送一份诊断报告，以便修复。
key_store_unavailable = { $computer ->
        [here] 这台电脑的密码存储已锁定或没有响应。
        [unnamed] 那台电脑的密码存储已锁定或没有响应。
       *[other] { $computer } 的密码存储已锁定或没有响应。
    }
    .help = 请将它解锁，让保险库能够读取自己的密钥。
needs_recovery_key = 保险库需要这份备份的恢复密钥。
    .help = 请输入创建这份备份时你持有的恢复密钥。
needs_sign_in = 有一个已保存的密钥或登录需要处理。
    .help = 请查看要更换哪个密钥，或要重新登录哪个账户。
password_needed = 需要保险库的密码。
    .help = 请输入保险库的密码，而不是恢复文件的密码。
recovery_busy = 保险库正忙于另一项恢复。
    .help = 请等它完成。
recovery_change_unfinished = 更换恢复密钥的过程没有完成。
    .help = 在依靠恢复密钥之前，请先检查它。
recovery_file_invalid = 保险库读不了这个恢复文件。
    .help = 请选择原来的恢复文件。
recovery_input_invalid = 保险库未能打开恢复数据。
    .help = 请检查你的恢复词、文件密码或通行密钥。文件也可能已被改动。
recovery_key_absent = 这个保险库没有恢复密钥。
    .help = 请先创建一个，以备将来恢复保险库时使用。
recovery_key_elsewhere = 另一台电脑有一个恢复密钥，这个保险库还没有使用。
    .help = { $computer ->
        [here] 请在这里也使用同一个恢复密钥。
        [unnamed] 请在这个保险库中也使用同一个恢复密钥。
       *[other] 请在 { $computer } 上也使用同一个恢复密钥。
    }
recovery_key_unreadable = 保险库读不出它保存的恢复密钥。
    .help = 在依靠恢复密钥之前，请先检查它。
recovery_key_wrong = 这个恢复密钥打不开这份备份。
    .help = 请输入创建这份备份时你持有的恢复密钥。它可能比你现在用的更旧。
recovery_write_failed = 保险库未能完成恢复数据的检查或保存。
    .help = 请检查磁盘空间和文件夹权限，然后重新启动“{ -credential-vault }”。
renewal_delayed = 有一个登录的续期时间过长。
    .help = 请重新启动“{ -credential-vault }”，看看是否需要重新登录。
renewal_failing = 保险库已经一天多无法为一个登录续期。
    .help = 如果这个登录不能用了，请重新登录。
renewal_interrupted = “{ -credential-vault }”在为一个登录续期时停止了。
    .help = 请重新登录。服务可能已经替换了旧的登录。
restore_chat_key_conflict = 一些较早的聊天可能无法打开，因为有 { $count } 个用来打开它们的密钥未能从备份中恢复。
    .help = 请保留备份。缺少的密钥可能在别处都找不到。
restore_not_accepted = 保险库未能从备份中恢复 { $count } 项已保存的内容。
    .help = 请保留备份。如果某项服务无法再使用，请检查它的设置，或前往 cortexkit.io/support 寻求帮助。
restore_sign_in_again = 为安全起见，备份中有 { $count } 个登录未能恢复，因为备份之后它们可能已失效或有了变化。
    .help = 请查看你的登录和密钥中缺少哪些服务，并重新登录这些服务。
restore_unreadable = 保险库无法读取备份中 { $count } 项保存的内容。它跳过了这些内容，并继续处理其余内容。
    .help = 请保留备份。如果缺少你需要的内容，请前往 cortexkit.io/support 寻求帮助。
saved_account_unknown = 保险库无法判断已保存的登录信息属于哪个账户。
    .help = 替换之前请先确认。目前没有替换任何内容。
saved_item_unreadable = 保险库读不出一项已保存的内容。
    .help = 请查看需要更换哪一项。
secret_key_placeholder = 这看起来像示例文字，而不是密钥。
    .help = 请粘贴服务提供的密钥。
secret_key_too_short = 这个密钥太短了。
    .help = 请粘贴服务提供的完整密钥。
secret_key_unsendable = 密钥中有一个无法发送给服务的字符。
    .help = 请重新复制密钥，并检查有没有多余的字符。
shared_login_update_needed = { $computer ->
        [here] 这台电脑上缺少一些共享的登录，或它们不是最新的。
        [unnamed] 那台电脑上缺少一些共享的登录，或它们不是最新的。
       *[other] { $computer } 上缺少一些共享的登录，或它们不是最新的。
    }
    .help = { $computer ->
        [here] 请更新这台电脑上的 CortexKit。
        [unnamed] 请更新那台电脑上的 CortexKit。
       *[other] 请更新 { $computer } 上的 CortexKit。
    }
store_damaged = 保险库的数据已损坏。
    .help = 在更改任何内容之前，请先发送一份诊断报告。恢复密钥无法修复损坏的数据。
store_newer = 这些数据是由更新版本的“{ -credential-vault }”保存的。
    .help = 请更新 CortexKit 后再打开。
store_not_private = { $computer ->
        [here] 这台电脑上的其他账户可以访问保险库的某些文件。
        [unnamed] 那台电脑上的其他账户可以访问保险库的某些文件。
       *[other] { $computer } 上的其他账户可以访问保险库的某些文件。
    }
    .help = 请确保只有你自己的用户账户可以打开保险库的文件夹及其中的文件。
store_unreadable = 保险库读不出自己的数据。
    .help = 请检查磁盘是否已满，然后重新启动“{ -credential-vault }”。
sync_failed = 已保存的密钥没有与另一台电脑同步。
    .help = 请查看同步状态，了解原因。
sync_item_unreadable = { $computer ->
        [here] 有一个已保存的密钥在这里打不开，因此这台电脑没有发送更改。
        [unnamed] 有一个已保存的密钥在那台电脑上打不开，因此那里没有发送更改。
       *[other] 有一个已保存的密钥在 { $computer } 上打不开，因此那里没有发送更改。
    }
    .help = 请查看同步状态，找出问题。
sync_key_unverified = 保险库无法验证与另一台电脑同步所用的密钥。
    .help = 请更新两台电脑上的 CortexKit。
sync_too_many_keys = { $computer ->
        [here] 这台电脑保存的密钥太多，无法同步。
        [unnamed] 那台电脑保存的密钥太多，无法同步。
       *[other] { $computer } 保存的密钥太多，无法同步。
    }
    .help = 请看看哪些密钥已经不需要了。
sync_update_needed = 这个保险库读不了在另一台电脑上做的一项更改。
    .help = { $computer ->
        [here] 请更新这台电脑上的 CortexKit。
        [unnamed] 请更新这个保险库所在电脑上的 CortexKit。
       *[other] 请更新 { $computer } 上的 CortexKit。
    }
vault_folder_moved = 只有文件夹在原来的位置时，保险库的密钥才有效。
    .help = 请把文件夹放回原来的位置。快捷方式不起作用。
vault_folder_moved_recoverable = 只有文件夹在原来的位置时，保险库的密钥才有效。
    .help = 请把文件夹放回原来的位置，或使用你的恢复密钥。
vault_in_roaming_folder = 保险库仍在 Windows 的 Roaming 文件夹中。
    .help = 请先把它移到 Local 文件夹，再启动“{ -credential-vault }”。
vault_locked = 保险库已锁定。
    .help = { $computer ->
        [here] 请在这台电脑上查看保险库的状态。
        [unnamed] 请在那台电脑上查看保险库的状态。
       *[other] 请在 { $computer } 上查看保险库的状态。
    }
vault_stalled = “{ -credential-vault }”不再检查自己的状态。
    .help = 请重新启动“{ -credential-vault }”。
writer_changed = 另一个程序接管了保险库的数据。这个保险库不再保存更改。
    .help = 请重新启动“{ -credential-vault }”。
