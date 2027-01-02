account_changed = 新的登录属于另一个账户、组织、工作区或另一个人。
    .help = 请看看要保留哪个登录。目前没有替换任何内容。
account_deletion_requested = 有人请求删除你的账户。
    .help = 如果不是你本人，请立即停止删除。
account_device_requested = 有一台新设备想加入你的账户。
    .help = 如果你不认识它，请取消这个请求。
account_link_requested = 有人请求把另一个账户关联到你的账户。
    .help = 如果不是你本人，请取消这个请求。
account_password_missing = { $computer ->
        [here] 你在这台电脑上的用户账户没有密码，因此保险库无法确认是不是你本人。
        [unnamed] 你在那台电脑上的用户账户没有密码，因此保险库无法确认是不是你本人。
       *[other] 你在 { $computer } 上的用户账户没有密码，因此保险库无法确认是不是你本人。
    }
    .help = 请为这个用户账户设置密码，然后重试。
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
connected_devices_update_needed = { $computer ->
        [here] 对你所有电脑有效的权限已暂停，因为这台电脑上的“{ -connected-devices }”版本过旧。
        [unnamed] 对你所有电脑有效的权限已暂停，因为那台电脑上的“{ -connected-devices }”版本过旧。
       *[other] 对你所有电脑有效的权限已暂停，因为 { $computer } 上的“{ -connected-devices }”版本过旧。
    }
    .help = { $computer ->
        [here] 请更新这台电脑上的 CortexKit。
        [unnamed] 请更新那台电脑上的 CortexKit。
       *[other] 请更新 { $computer } 上的 CortexKit。
    }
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
key_name_not_current = 帮助保险库重新找到自身密钥的记录不是最新的。
    .help = 请重新启动“{ -credential-vault }”。如果一直这样，请重新启动电脑。
key_name_unreadable = 保险库无法检查用来重新找到自身密钥的记录。
    .help = 请不要删除这条记录。请让 CortexKit 自行检查，看看该怎么做。
key_source_not_this_computer = { $computer ->
        [here] 标明保险库密钥保存在哪里的记录不属于这台电脑。
        [unnamed] 标明保险库密钥保存在哪里的记录不属于那台电脑。
       *[other] 标明保险库密钥保存在哪里的记录不属于 { $computer }。
    }
    .help = 请不要删除这条记录。请查看保险库密钥的状态，了解下一步。
key_source_unreadable = 保险库读不出它的密钥保存在哪里。
    .help = 请发送一份诊断报告，以便修复。
key_store_unavailable = { $computer ->
        [here] 这台电脑的密码存储已锁定或没有响应。
        [unnamed] 那台电脑的密码存储已锁定或没有响应。
       *[other] { $computer } 的密码存储已锁定或没有响应。
    }
    .help = 请将它解锁，让保险库能够读取自己的密钥。
restore_no_recovery_key = 这份备份中的保险库从未有过恢复密钥，因此谁也无法打开它的副本。你的其他数据仍然可以恢复。
    .help = 请在这台电脑上重新登录，并重新保存你的密钥和密码。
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
recovery_key_changed = { $computer ->
        [here] 这台电脑上的恢复密钥在请求尚未结束时发生了变化。
        [unnamed] 那台电脑上的恢复密钥在请求尚未结束时发生了变化。
       *[other] { $computer } 上的恢复密钥在请求尚未结束时发生了变化。
    }
    .help = 请查看保险库的状态，了解现在保存的是哪个恢复密钥。
recovery_key_differs_from_fleet = { $computer ->
        [here] 这台电脑上的恢复密钥与你其他电脑上的不同。
        [unnamed] 你的一台电脑上的恢复密钥与其他电脑上的不同。
       *[other] { $computer } 上的恢复密钥与你其他电脑上的不同。
    }
    .help = 请在所有电脑上使用同一个恢复密钥。你在云端的备份可能仍然需要被替换的那个密钥。
recovery_key_earlier = 这份备份中的登录和密钥只能用你以前的恢复密钥打开。
    .help = { $needs_key_id ->
        [missing] 请另外输入你以前的恢复密钥所对应的恢复词。输入错误的密钥不会改变任何内容，你可以再输入另一个。
       *[other] 请另外输入你以前的恢复密钥所对应的恢复词。如果你记下了密钥 ID，请查找 { $needs_key_id }。输入错误的密钥不会改变任何内容，你可以再输入另一个。
    }
recovery_key_elsewhere = 另一台电脑有一个恢复密钥，这个保险库还没有使用。
    .help = { $computer ->
        [here] 请在这里也使用同一个恢复密钥。
        [unnamed] 请在这个保险库中也使用同一个恢复密钥。
       *[other] 请在 { $computer } 上也使用同一个恢复密钥。
    }
recovery_key_exists = { $computer ->
        [here] 这台电脑已经有另一个恢复密钥。
        [unnamed] 那台电脑已经有另一个恢复密钥。
       *[other] { $computer } 已经有另一个恢复密钥。
    }
    .help = 只有在确实想替换时才替换它。你在云端的备份可能仍然需要它。
recovery_key_unreadable = 保险库读不出它保存的恢复密钥。
    .help = 在依靠恢复密钥之前，请先检查它。
recovery_key_wrong = 这个恢复密钥打不开这份备份。
    .help = 请输入创建这份备份时你持有的恢复密钥。它可能比你现在用的更旧。
recovery_lock_mismatch = { $computer ->
        [here] 你的云备份中有一条记录与它注明的恢复密钥不符，因此这台电脑无法使用该密钥。这台电脑上没有任何变化。
        [unnamed] 你的云备份中有一条记录与它注明的恢复密钥不符，因此那台电脑无法使用该密钥。那台电脑上没有任何变化。
       *[other] 你的云备份中有一条记录与它注明的恢复密钥不符，因此 { $computer } 无法使用该密钥。那台电脑上没有任何变化。
    }
    .help = 如果这种情况持续存在，请检查备份中有没有你不认识的电脑。
recovery_lock_needs_person = { $computer ->
        [here] 你账户的恢复密钥还不能打开云备份中这台电脑的登录和密钥。
        [unnamed] 你账户的恢复密钥还不能打开云备份中那台电脑的登录和密钥。
       *[other] 你账户的恢复密钥还不能打开云备份中 { $computer } 的登录和密钥。
    }
    .help = 如果这个恢复密钥是你的，可以请求保险库接受它，然后验证身份。你不需要输入恢复词。
recovery_lock_wrong_entry = { $own_words ->
        [open] 云备份中与你的恢复密钥关联的那条记录不属于你。可能有人控制了你的某台电脑。{ $computer ->
                [here] 你仍然可以用那 24 个词打开这台电脑的备份。
                [unnamed] 你仍然可以用那 24 个词打开那台电脑的备份。
               *[other] 你仍然可以用那 24 个词打开 { $computer } 的备份。
            }
        [missing] 云备份中与你的恢复密钥关联的那条记录不属于你。可能有人控制了你的某台电脑。
       *[other] 云备份中与你的恢复密钥关联的那条记录不属于你。可能有人控制了你的某台电脑。
    }
    .help = 请检查备份中的电脑，并移除你不认识的电脑。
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
restore_earlier_recovery_key = 这份备份中的登录和密钥没有恢复，因为它们只能用你以前的恢复密钥打开。
    .help = { $needs_key_id ->
        [missing] 请用这份备份再恢复一次，并另外输入你以前的恢复密钥所对应的恢复词。
       *[other] 请用这份备份再恢复一次，并另外输入你以前的恢复密钥所对应的恢复词。如果你记下了密钥 ID，请查找 { $needs_key_id }。
    }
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
        [unnamed] 请更新保险库所在电脑上的 CortexKit。
       *[other] 请更新 { $computer } 上的 CortexKit。
    }
transfer_approval_invalid = 另一台电脑上的保险库无法验证这次批准。
    .help = 请确认你用来批准的设备仍与那台电脑连接，然后重试。
transfer_approvals_unavailable = 另一台电脑上的保险库无法确定能否在那里请求批准。
    .help = 请在那台电脑上检查 Alfonso，然后重试。
transfer_binding_changed = 与另一台电脑的连接已无法验证。
    .help = 重试之前，请先在“{ -connected-devices }”中查看另一台电脑。
transfer_capacity = 另一台电脑上的保险库目前无法再接收请求。
    .help = 请等它尚未结束的请求结束后再试。
transfer_clock = 两台电脑的时钟可能不一致。
    .help = 请检查两台电脑的日期和时间，然后重试。
transfer_computer_removed = { $computer ->
        [here] 这台电脑已从你的账户中移除。
        [unnamed] 那台电脑已从你的账户中移除。
       *[other] { $computer } 已从你的账户中移除。
    }
    .help = { $computer ->
        [here] 请在这台电脑上重新登录你的账户，然后重试。
        [unnamed] 请在那台电脑上重新登录你的账户，然后重试。
       *[other] 请在那台电脑上重新登录你的账户，然后重试。
    }
transfer_expired = 批准这个请求的时间已过。
    .help = 如果你仍然需要恢复密钥，请重新请求。
transfer_key_unavailable = 另一台电脑无法提供所请求的恢复密钥。
    .help = 重试之前，请先检查那台电脑上的恢复密钥。
transfer_name_unusable = 保险库无法使用另一台电脑发来的电脑名称。
    .help = 请检查“{ -connected-devices }”中的名称，然后重试。
transfer_no_reader = 目前没有人能在另一台电脑上批准这个请求。
    .help = 请在那里打开 Alfonso，并在它要求时登录，或者使用与那台电脑配对的手机。Alfonso 可能需要更新。
transfer_process_changed = 另一台电脑上的保险库在请求期间重新启动了。
    .help = 请等它运行后再试。
transfer_receiver_busy = { $computer ->
        [here] 另一台电脑上已经有一个来自这台电脑的请求，尚未结束。
        [unnamed] 另一台电脑上已经有一个来自同一台电脑的请求，尚未结束。
       *[other] 另一台电脑上已经有一个来自 { $computer } 的请求，尚未结束。
    }
    .help = 请等那个请求结束后再试，或在那里拒绝它。
transfer_reply_invalid = 保险库无法验证另一台电脑的回应。
    .help = 请确认两台电脑上的 Alfonso 都是最新版本，然后重试。
transfer_request_conflict = 关于这个请求，另一台电脑上的保险库记录的信息不同。
    .help = 重试之前，请先查看保险库的状态。
transfer_request_unknown = 另一台电脑上的保险库没有找到这个请求。
    .help = 重试之前，请先查看保险库的状态。
transfer_sender_changed = 与另一台电脑的连接在请求期间发生了变化。比如，那台电脑可能重启了。
    .help = 请等那台电脑重新连接后再试。如果这种情况再次发生，请在“{ -connected-devices }”中查看那台电脑。
transfer_sender_unavailable = 另一台电脑上的保险库没有回应。
    .help = 请确认那台电脑在线，并且它的保险库已打开，然后重试。
transfer_version = 另一台电脑上的“{ -credential-vault }”不支持这个请求。
    .help = 请在那台电脑上更新它。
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
vault_update_needed = 另一台电脑上的“{ -credential-vault }”不支持这个请求。
    .help = 请在那台电脑上更新它。
writer_changed = 另一个程序接管了保险库的数据。这个保险库不再保存更改。
    .help = 请重新启动“{ -credential-vault }”。
