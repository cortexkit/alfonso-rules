account_changed = { $computer ->
        [here] 这台电脑已不在原先用于备份的账户中，因此停止了备份。之前的备份仍保留在原账户中。
        [unnamed] 那台电脑已不在原先用于备份的账户中，因此停止了备份。之前的备份仍保留在原账户中。
       *[other] 电脑 { $computer } 已不在原先用于备份的账户中，因此停止了备份。之前的备份仍保留在原账户中。
    }
    .short = 备份已停止：不再属于原账户
    .help = 请在电脑当前所属的账户中开启备份。如果电脑不属于任何账户，请先将它添加到一个账户。

account_gone = { $computer ->
        [here] 备份账户及其云端副本已删除。这台电脑已停止备份。
        [unnamed] 备份账户及其云端副本已删除。那台电脑已停止备份。
       *[other] 备份账户及其云端副本已删除。电脑 { $computer } 已停止备份。
    }
    .short = 备份账户和云端副本已删除
    .help = 请勿删除原始文件。请重新设置备份，保护新的更改。

account_not_confirmed = { $computer ->
        [here] 这台电脑已回到原来的备份账户，但还没有备份权限。
        [unnamed] 那台电脑已回到原来的备份账户，但还没有备份权限。
       *[other] 电脑 { $computer } 已回到原来的备份账户，但还没有备份权限。
    }
    .short = 尚无备份权限
    .help = 如果电脑还在等待批准，请在同一账户下的另一台电脑或手机上批准。

account_removal_unclear = 这份备份中有不止一台电脑与从你账户中移除的那台电脑匹配。
    .help = 请核对你的电脑，确认后从备份中移除对应的那台。

archive_cleanup_pending = 一项归档任务中途停止，电脑还没完成清理。
    .short = 归档清理尚未完成
    .help = 电脑会重试。请勿删除或移动归档文件。

archive_in_use = 归档文件正在使用中。
    .help = 请等待另一项任务完成。

archive_not_found = 归档文件不可用。
    .help = 请检查归档文件是否仍在电脑上。

archive_protection_unavailable = 此归档文件无法使用所请求的保护方式。

archive_ticket_unknown = 需要重新确认此归档文件的密码。
    .help = 请重新输入密码。

archive_unreadable = 无法打开归档文件。
    .help = 请勿删除文件。请确认使用的是正确的账户或密码。

backup_cleanup_halted = 为保护备份数据，自动清理已停止。云端存储空间可能会用完。
    .short = 备份自动清理已停止
    .help = 请检查剩余空间，并在删除任何内容前联系支持人员。

backup_exclusion_refused = 电脑无法应用一条规定哪些内容不纳入备份的规则。
    .short = 一条备份规则无法应用
    .help = 请检查受影响数据的备份规则。

backup_files_left_out = { $computer ->
        [here] 有些文件未纳入备份。它们的最新内容可能只在这台电脑上。
        [unnamed] 有些文件未纳入备份。它们的最新内容可能只在那台电脑上。
       *[other] 有些文件未纳入备份。它们的最新内容可能只在电脑 { $computer } 上。
    }
    .short = 有些文件未备份
    .help = 删除原始文件前，请先检查受影响的文件。

backup_journal_large = 此备份的文件和更改清单快达到大小上限了。
    .short = 备份清单接近大小上限
    .help = 添加更多文件夹前，请检查选中的备份内容。

backup_list_rejected = { -cortexkit } 的一个部分提供的备份清单无法使用。备份中可能缺少最近的更改。
    .short = 一份备份清单无法使用
    .help = 请先检查受影响的部分及其备份清单，再依赖此备份。

backup_list_write_failed = 电脑无法保存备份清单。
    .help = 请检查驱动器是否还有空间、能否写入。

backup_not_ready = 备份的一部分当时尚未就绪。
    .help = 请先检查备份包含哪些数据，再依赖此备份。

backup_project_over_limit = 此备份包含的数据片段数量已达上限。有些项目文件可能未备份，或不是最新版本。
    .short = 项目备份已达数量上限
    .help = 请勿删除原始文件。下次备份前，请减少选中的内容。

backup_project_skipped = 有一个项目文件夹未能纳入此次备份。
    .short = 有一个项目文件夹未备份
    .help = 请检查能否访问该文件夹，以及电脑能否读取它的备份清单。

backup_retired_cache_kept = “{ -backup-and-restore }”无法移除旧缓存。
    .short = 无法移除旧缓存
    .help = 移动任何内容之前，请先在警告详情中查看缓存的位置。

backup_source_missing = { $computer ->
        [here] 之前备份过的数据现在在这台电脑上找不到了。
        [unnamed] 之前备份过的数据现在在那台电脑上找不到了。
       *[other] 之前备份过的数据现在在 { $computer } 上找不到了。
    }
    .short = 找不到要备份的数据
    .help = 请检查文件是否已移动，或驱动器是否已断开连接。

backup_verification_failed = 检查云端备份时发现问题。有些文件可能无法从该备份恢复。
    .short = 云端备份检查发现问题
    .help = 请勿删除原始文件或较早的备份。请先检查其他恢复点，再依赖此恢复点。

backup_verification_inconclusive = 上次备份检查未能确定数据是否完好。
    .short = 备份检查未能得出结论
    .help = 请勿删除其他副本。能访问云端后，请再次检查备份。

backup_verification_unknown = 无法读取上次备份检查的结果。
    .short = 无法读取备份检查结果
    .help = 请勿删除原始文件，并重新检查备份。

busy = 电脑暂时无法处理此备份请求。
    .help = 请检查是否有其他任务正在进行。如果问题仍然存在，请检查服务。

caller_forbidden = 此应用无权执行这项操作。

capture_halted = { $computer ->
        [here] 这台电脑已停止创建新备份。
        [unnamed] 那台电脑已停止创建新备份。
       *[other] 电脑 { $computer } 已停止创建新备份。
    }
    .help = 请检查等待上传的备份和失败的备份任务。解决问题后，再启动新的备份。

capture_repeated_failures = { $failures ->
        [missing] { $first_failure ->
            [missing] 连续多次备份失败后，自动备份已停止。
           *[other] 连续多次备份失败后，自动备份已停止。首次失败的时间：{ $first_failure }。
        }
        [0] { $first_failure ->
            [missing] 连续多次备份失败后，自动备份已停止。
           *[other] 连续多次备份失败后，自动备份已停止。首次失败的时间：{ $first_failure }。
        }
        [1] { $first_failure ->
            [missing] 一次备份失败后，自动备份已停止。
           *[other] 一次备份失败后，自动备份已停止。首次失败的时间：{ $first_failure }。
        }
       *[other] { $first_failure ->
            [missing] 连续 { $failures } 次备份失败后，自动备份已停止。
           *[other] 连续 { $failures } 次备份失败后，自动备份已停止。首次失败的时间：{ $first_failure }。
        }
    }
    .short = 自动备份因失败而停止
    .help = 请检查上一次备份错误。解决问题后，启动一次备份，确认问题是否已解决。

capture_waiting_for_uploads = { $waiting ->
        [missing] { $computer ->
            [here] 先前的备份仍在等待上传，因此这台电脑已停止创建新备份。
            [unnamed] 先前的备份仍在等待上传，因此那台电脑已停止创建新备份。
           *[other] 先前的备份仍在等待上传，因此电脑 { $computer } 已停止创建新备份。
        }
        [0] { $computer ->
            [here] 先前的备份仍在等待上传，因此这台电脑已停止创建新备份。
            [unnamed] 先前的备份仍在等待上传，因此那台电脑已停止创建新备份。
           *[other] 先前的备份仍在等待上传，因此电脑 { $computer } 已停止创建新备份。
        }
        [1] { $computer ->
            [here] 有 1 份先前的备份仍在等待上传，因此这台电脑已停止创建新备份。
            [unnamed] 有 1 份先前的备份仍在等待上传，因此那台电脑已停止创建新备份。
           *[other] 有 1 份先前的备份仍在等待上传，因此电脑 { $computer } 已停止创建新备份。
        }
       *[other] { $computer ->
            [here] 有 { $waiting } 份先前的备份仍在等待上传，因此这台电脑已停止创建新备份。
            [unnamed] 有 { $waiting } 份先前的备份仍在等待上传，因此那台电脑已停止创建新备份。
           *[other] 有 { $waiting } 份先前的备份仍在等待上传，因此电脑 { $computer } 已停止创建新备份。
        }
    }
    .short = 备份等待上传，暂不创建新备份
    .help = 请检查连接和存储上限。上传队列有空位后，自动备份就能恢复。

clock_wrong = 电脑的时钟不准，无法使用云端备份。
    .short = 时钟不准，无法使用云端备份
    .help = 请开启自动设置日期和时间。

cloud_purged = { $computer ->
        [here] 这些云端备份已删除。这台电脑上剩下的文件不构成完整备份。
        [unnamed] 这些云端备份已删除。那台电脑上剩下的文件不构成完整备份。
       *[other] 这些云端备份已删除。{ $computer } 上剩下的文件不构成完整备份。
    }
    .short = 云端备份已删除，电脑上没有完整备份
    .help = 请勿删除原始文件或导出的副本。

cloud_read_error = 电脑无法读取云端备份的一部分。仅凭这一点，不能判断备份是否损坏。
    .short = 无法读取部分云端备份
    .help = 请检查网络连接，确认能否访问备份。

cloud_unavailable = 无法连接备份服务，或备份服务未能响应。

cloud_unreachable = 电脑无法连接备份服务。

control_chain_full = 此账户的变更记录已满，无法再添加电脑。你的备份不受影响。
    .help = 请用你的账户邮箱写信至 help@cortexkit.io，申请为变更记录增加空间。

export_cloud_not_configured = { $computer ->
        [here] 这台电脑尚未设置从云端备份导出文件。
        [unnamed] 那台电脑尚未设置从云端备份导出文件。
       *[other] 电脑 { $computer } 尚未设置从云端备份导出文件。
    }

export_failed = 导出失败。目标位置的文件可能不完整。
    .short = 导出失败，文件可能不完整
    .help = 请勿删除原始备份。请先检查目标位置，再重新导出。

export_incomplete = 导出的备份缺少部分文件。
    .help = 不要依赖这份副本。请勿删除原始备份。

internal_error = “{ -backup-and-restore }”出错了。

interrupted_by_restart = 任务因重启而中断。
    .help = 重试前，请检查目标位置已有的内容。

invalid_request = 此备份请求无法使用。

job_cancelled = 任务已取消。

key_change_needs_person = 密钥更换前，已移除的电脑如果拿到新备份，仍可能读取这些备份。
    .short = 需要你操作才能完成密钥更换
    .help = { $computer_name ->
        [missing] 请再次从备份中移除那台电脑，以完成密钥更换。
       *[other] 请再次从备份中移除电脑 { $computer_name }，以完成密钥更换。
    }

key_change_owed = 密钥更换前，已移除的电脑如果拿到新备份，仍可能读取这些备份。
    .short = 备份密钥尚未更换
    .help = 其余电脑会自动尝试完成密钥更换。

keys_missing = { $computer ->
        [here] 保险库找不到这台电脑的备份密钥。这不代表云端副本已删除。
        [unnamed] 保险库找不到那台电脑的备份密钥。这不代表云端副本已删除。
       *[other] 保险库找不到电脑 { $computer } 的备份密钥。这不代表云端副本已删除。
    }
    .short = 找不到备份密钥
    .help = 如果仍找不到密钥，请使用已加入备份的另一台电脑，或使用你的恢复密钥。不要删除备份。

keys_out_of_date = { $computer ->
        [here] 这台电脑需要最新的密钥才能创建新备份。它无法打开需要缺失密钥的备份。
        [unnamed] 那台电脑需要最新的密钥才能创建新备份。它无法打开需要缺失密钥的备份。
       *[other] 电脑 { $computer } 需要最新的密钥才能创建新备份。它无法打开需要缺失密钥的备份。
    }
    .short = 新备份需要最新密钥
    .help = 请让另一台拥有最新密钥的已配对电脑上线。电脑会自动请求密钥。

keys_unavailable = 电脑无法从保险库获取备份密钥。需要这些密钥的任务只能等待。
    .short = 正在等待保险库提供备份密钥
    .help = 请检查保险库是否正在运行且已解锁。电脑会自动再次检查。

keystore_unreadable = { $computer ->
        [here] 这台电脑无法读取自己的备份设置。其他电脑可能仍能访问云端副本。
        [unnamed] 那台电脑无法读取自己的备份设置。其他电脑可能仍能访问云端副本。
       *[other] 电脑 { $computer } 无法读取自己的备份设置。其他电脑可能仍能访问云端副本。
    }
    .short = 无法读取备份设置
    .help = 请勿删除备份文件。请检查电脑能否读取自己的磁盘。

keystore_vault_conflict = { $computer ->
        [here] 保险库中的密钥与这台电脑的备份设置不匹配，两者无法一起使用。
        [unnamed] 保险库中的密钥与那台电脑的备份设置不匹配，两者无法一起使用。
       *[other] 保险库中的密钥与电脑 { $computer } 的备份设置不匹配，两者无法一起使用。
    }
    .short = 保险库密钥与备份设置不匹配
    .help = 请勿删除任何一份副本。请检查保险库或备份设置是否从另一台电脑恢复。

local_read_error = 电脑无法读取本机上的一些备份文件。
    .short = 无法读取本机上的部分备份文件
    .help = 请检查驱动器，不要删除原始文件。

network_metered = 此连接可能按使用的数据量收费，自动上传正在等待。
    .short = 连接可能按数据量收费，上传正在等待
    .help = 请切换网络，或允许在可能按数据量收费的网络上上传。

no_backup = 此账户没有云端备份。
    .help = 请确认你登录的是备份时使用的账户。

not_enough_disk_space = { $computer ->
        [here] 这台电脑的剩余空间不足，无法创建备份。
        [unnamed] 那台电脑的剩余空间不足，无法创建备份。
       *[other] 电脑 { $computer } 的剩余空间不足，无法创建备份。
    }
    .short = 空间不足，无法创建备份
    .help = { $free ->
        [missing] { $needed ->
            [missing] 请释放一些磁盘空间。自动备份会重试。
           *[other] 备份大约需要 { $needed }。请释放一些磁盘空间。自动备份会重试。
        }
       *[other] { $needed ->
            [missing] 剩余空间：{ $free }。请释放一些磁盘空间。自动备份会重试。
           *[other] 剩余空间：{ $free }。备份大约需要 { $needed }。请释放一些磁盘空间。自动备份会重试。
        }
    }

not_enrolled = { $computer ->
        [here] 这台电脑不在所请求的备份范围内。
        [unnamed] 那台电脑不在所请求的备份范围内。
       *[other] 电脑 { $computer } 不在所请求的备份范围内。
    }
    .help = 请检查选择的是哪个账户和哪台电脑。

not_in_backup = { $computer ->
        [here] 这台电脑已从你的备份中移除。
        [unnamed] 那台电脑已从你的备份中移除。
       *[other] 电脑 { $computer } 已从你的备份中移除。
    }

object_corrupt = 备份的一部分已损坏，或与预期数据不符。
    .short = 部分备份损坏或与预期不符
    .help = 请勿删除原始文件，并尝试其他恢复点。

objects_unavailable = 这份备份所需的部分数据无法访问。
    .short = 部分备份数据无法访问
    .help = 请勿删除原始文件，并尝试其他恢复点。

operator_carrier_required = 只有受信任的应用可以发出此请求。

operator_declined = 请求未获批准。

operator_presence_unavailable = 电脑无法验证你的身份。
    .help = 请确认你能在电脑上回应身份验证请求。

publish_cloud_not_configured = { $computer ->
        [here] 这台电脑尚未设置云端备份。
        [unnamed] 那台电脑尚未设置云端备份。
       *[other] 电脑 { $computer } 尚未设置云端备份。
    }

publish_cloud_purged = { $computer ->
        [here] 云端备份已删除。这台电脑无法再向其中添加内容。
        [unnamed] 云端备份已删除。那台电脑无法再向其中添加内容。
       *[other] 云端备份已删除。电脑 { $computer } 无法再向其中添加内容。
    }
    .short = 云端备份已删除，无法再添加内容
    .help = 请勿删除原始文件，并重新设置备份。

publish_device_not_enrolled = { $computer ->
        [here] 这台电脑已不在云端备份的电脑列表中。
        [unnamed] 那台电脑已不在云端备份的电脑列表中。
       *[other] 电脑 { $computer } 已不在云端备份的电脑列表中。
    }

publish_stale = { $computer ->
        [here] { $last_upload ->
            [missing] 这台电脑近期没有确认过云端备份。最近的更改可能只在这台电脑上。
           *[other] 这台电脑近期没有确认过云端备份。最近的更改可能只在这台电脑上。上次确认完整上传的时间：{ $last_upload }。
        }
        [unnamed] { $last_upload ->
            [missing] 那台电脑近期没有确认过云端备份。最近的更改可能只在那台电脑上。
           *[other] 那台电脑近期没有确认过云端备份。最近的更改可能只在那台电脑上。上次确认完整上传的时间：{ $last_upload }。
        }
       *[other] { $last_upload ->
            [missing] 电脑 { $computer } 近期没有确认过云端备份。最近的更改可能只在那台电脑上。
           *[other] 电脑 { $computer } 近期没有确认过云端备份。最近的更改可能只在那台电脑上。上次确认完整上传的时间：{ $last_upload }。
        }
    }
    .short = 近期没有确认过云端备份
    .help = 请检查网络连接、暂停的上传任务和剩余的云端存储空间。

publish_storage_ceiling_exceeded = 这次上传会超出你的云端存储上限。这份新备份不在云端。
    .short = 受存储上限限制，新备份未上传
    .help = { $computer ->
        [here] 请提高上限或释放云端存储空间。请勿删除这台电脑上的文件。
        [unnamed] 请提高上限或释放云端存储空间。请勿删除那台电脑上的文件。
       *[other] 请提高上限或释放云端存储空间。请勿删除电脑 { $computer } 上的文件。
    }

quota_above_account_limit = { $maximum ->
        [missing] 新的存储上限超过了目前每个账户可用的最大存储空间。
       *[other] 目前每个账户可用的存储空间最多为 { $maximum }。新的存储上限超过了这个容量。
    }
    .help = 请选择较低的上限。如果需要更多空间，请写信至 help@cortexkit.io。

quota_below_used = 新的存储上限低于已用空间。

recovery_lock_wrong = 云备份中与你的恢复密钥关联的那条记录不属于你。可能有人控制了你的某台电脑。
    .help = 请检查备份中的电脑，并移除你不认识的电脑。

recovery_key_none = 这台电脑没有恢复密钥。如果电脑丢失，这台电脑上的登录和已保存的密钥就无法从备份中恢复。
    .help = 请从另一台电脑获取你的恢复密钥，或在这里输入。

recovery_key_wrong = 恢复密钥未能打开此备份。
    .help = 请检查密钥是否属于这份备份。

restore_database_check_problem = 有一个数据库已损坏，或无法检查。
    .help = 请勿删除原始数据，并检查恢复结果。

restore_database_damaged_as_is = { $module ->
        [missing] 有一个数据库已按原样恢复。它在备份时就已损坏。
       *[other] “{ $module }”的数据库已按原样恢复。它在备份时就已损坏。
    }
    .short = 损坏的数据库已按原样恢复
    .help = 在检查恢复的数据前，请勿删除任何其他副本。

restore_database_unchecked = { $module ->
        [missing] 有一个数据库没有恢复。无法检查它是否损坏。
       *[other] “{ $module }”的数据库没有恢复。无法检查它是否损坏。
    }
    .short = 未能检查的数据库没有恢复
    .help = 请勿删除原始数据，并检查其他恢复点。

restore_database_unchecked_as_is = { $module ->
        [missing] 有一个数据库已恢复，但无法检查它是否损坏。
       *[other] “{ $module }”的数据库已恢复，但无法检查它是否损坏。
    }
    .short = 未能检查的数据库已恢复
    .help = 删除其他副本前，请先检查恢复的数据。

restore_failed = 恢复失败。部分文件可能已放到目标位置。
    .short = 恢复失败，部分文件可能已就位
    .help = 重试前请检查目标位置。请勿删除原始文件或任何已恢复的副本。

restore_from_another_machine = 这份备份是在另一台电脑上创建的。

restore_installing = 恢复任务正在将文件放到目标位置，已无法取消。
    .short = 正在放置文件，无法取消恢复
    .help = 请等恢复任务结束后再检查文件。

restore_journal_failed = 电脑未能记录哪些恢复步骤已完成。
    .short = 无法记录已完成的恢复步骤
    .help = 请检查目标位置。弄清哪些文件是完整的之前，请勿删除新旧副本。

restore_origin_unknown = 无法确定这份备份是在哪台电脑上创建的。
    .short = 备份来源电脑不明

restore_paths_unmatched = 所选内容在此备份中没有匹配项。
    .help = 请检查备份日期，然后重新选择文件。

restore_pin_failed = 电脑未能确保恢复时仍可使用这份备份。
    .short = 未能确保恢复时可用此备份
    .help = 请检查恢复点是否仍然存在，以及能否访问云端。

restore_plan_changed = 文件与恢复预览已不一致。
    .help = 请重新查看更改。

restore_point_changed = 所选的恢复点已发生变化。
    .help = 请查看当前列表，再重新选择。

restore_point_deleted = 此恢复点已删除。
    .help = 请选择其他恢复点。

restore_point_holds_last_copy = 此恢复点保护着部分数据的最后一份备份。
    .short = 此恢复点保护部分数据的最后备份
    .help = 决定删除哪些内容前，请先检查此恢复点保护哪些副本。

restore_point_in_use = 此恢复点正在使用中。
    .help = 请等待另一项任务完成。

restore_point_is_newest = 最新的恢复点受到保护，无法删除。

restore_prepared_content_changed = 为恢复暂存的文件在放到目标位置前发生了变化。
    .short = 文件放到目标位置前发生了变化
    .help = 请先检查目标位置，再启动新的恢复任务。

restore_prepared_expectation_missing = 电脑缺少检查为此次恢复暂存的文件所需的信息。
    .short = 缺少检查待恢复文件所需的信息
    .help = 请勿删除原始文件，并重新选择恢复点。

restore_recovery_pending = 电脑无法安全地完成或撤销先前的恢复任务。
    .short = 无法安全完成或撤销先前的恢复
    .help = 请勿删除任何副本。替换任何内容前，请检查先前恢复的文件。

restore_target_unsafe = 无法安全地将文件恢复到所选位置。
    .help = 请选择其他文件夹。

restored_database_damaged = { $module ->
        [missing] 有一个数据库没有恢复。它在备份时就已损坏。
       *[other] “{ $module }”的数据库没有恢复。它在备份时就已损坏。
    }
    .short = 损坏的数据库没有恢复
    .help = 请勿删除原始数据，并尝试其他恢复点。

store_damaged = “备份与恢复”的数据库已损坏，因此新的备份会停止或可能失败。已在云端的备份不受影响。
    .short = 备份数据库已损坏
    .help = 可以修复。

target_in_use = 另一个程序正在使用恢复的目标位置。
    .help = 请关闭该程序，或选择其他文件夹。

target_unsupported_reparse_point = 恢复的目标位置包含无法安全使用的链接。
    .short = 目标位置有无法安全使用的链接
    .help = 请选择不含链接的文件夹。

unknown_job = 电脑上找不到这项任务的记录。

update_required = 需要更新才能继续。
    .help = 请检查是否有更新。

upload_paused_by_person = 备份已暂停，上传因此停止。
    .help = 请恢复备份，或等待暂停结束。

upload_stepped_aside = 上传暂时停止。这不会删除已有的云端备份。
    .short = 上传暂时停止
    .help = 请检查上传是否已暂停，或网络是否可能按数据量收费。阻碍解除后，可以继续上传。

upload_yielded = 上传已暂停，以便另一项请求先完成。
    .help = 上传会自行恢复，无需手动操作。

waiting_backup_not_uploaded = { $computer ->
        [here] 先前的一份备份还在这台电脑上等待上传。只有它上传后，项目备份才能继续。
        [unnamed] 先前的一份备份还在那台电脑上等待上传。只有它上传后，项目备份才能继续。
       *[other] 先前的一份备份还在电脑 { $computer } 上等待上传。只有它上传后，项目备份才能继续。
    }
    .short = 须先上传先前的备份
    .help = 请检查是什么阻碍了先前备份的上传。
