stop_title = 无法发送

stop_not_reached = { $recipient ->
     [unnamed] 未送达{ $recipient }
    *[other] 未送达 { $recipient }
}

stop_not_reached_sender_unknown = 未送达聊天

stop_not_reached_room = { $room ->
     [missing] 未送达聊天室
    *[other] 未送达 { $room }
}

stop_maybe = 可能没有送达

stop_maybe_text = { $computer ->
     [here] 这台电脑可能已收到这条消息。电脑确认送达后，这条记录就不再显示在这里。
     [unnamed] 那台电脑可能已收到这条消息。电脑确认送达后，这条记录就不再显示在这里。
    *[other] { $computer } 可能已收到这条消息。电脑确认送达后，这条记录就不再显示在这里。
}

stop_busy_account = 这个 Fonso 的账户当时正忙着处理其他回复。

stop_no_account_now = 当时没有账户可以处理这条消息。

stop_busy = { $computer ->
     [here] 这台电脑上有一项服务当时正在启动或正忙。
     [unnamed] 那台电脑上有一项服务当时正在启动或正忙。
    *[other] { $computer } 上有一项服务当时正在启动或正忙。
}

stop_models_unchecked = { $computer ->
     [here] 这台电脑未能检查 AI 模型列表。
     [unnamed] 那台电脑未能检查 AI 模型列表。
    *[other] { $computer } 未能检查 AI 模型列表。
}

stop_models_changed = 消息发出前，AI 模型列表已更改。

stop_until = { $reason }你可以在 { $time } 之后再次发送。

stop_taken_back = 已撤回

stop_taken_back_text = { $recipient ->
     [unnamed] 这条消息不会送达{ $recipient }。文字和文件仍在这里。
    *[other] 这条消息不会送达 { $recipient }。文字和文件仍在这里。
}

stop_too_long = { $device ->
     [android_phone] 这部手机一周都未能发送这条消息，现在已停止尝试。你可以再次发送。
     [iphone] 这部 iPhone 一周都未能发送这条消息，现在已停止尝试。你可以再次发送。
     [ipad] 这台 iPad 一周都未能发送这条消息，现在已停止尝试。你可以再次发送。
    *[computer] 这台电脑一周都未能发送这条消息，现在已停止尝试。你可以再次发送。
}

stop_moved = { $device ->
     [android_phone] { $recipient ->
             [unnamed] { $recipient }已迁移到这部手机无法连接的另一台电脑。
            *[other] { $recipient } 已迁移到这部手机无法连接的另一台电脑。
        }
     [iphone] { $recipient ->
             [unnamed] { $recipient }已迁移到这部 iPhone 无法连接的另一台电脑。
            *[other] { $recipient } 已迁移到这部 iPhone 无法连接的另一台电脑。
        }
     [ipad] { $recipient ->
             [unnamed] { $recipient }已迁移到这台 iPad 无法连接的另一台电脑。
            *[other] { $recipient } 已迁移到这台 iPad 无法连接的另一台电脑。
        }
    *[computer] { $recipient ->
             [unnamed] { $recipient }已迁移到这台电脑无法连接的另一台电脑。
            *[other] { $recipient } 已迁移到这台电脑无法连接的另一台电脑。
        }
}

stop_not_there = { $computer ->
     [here] { $recipient ->
             [unnamed] { $recipient }已不在这台电脑上。
            *[other] { $recipient } 已不在这台电脑上。
        }
     [unnamed] { $recipient ->
             [unnamed] { $recipient }已不在那台电脑上。
            *[other] { $recipient } 已不在那台电脑上。
        }
    *[other] { $recipient ->
             [unnamed] { $recipient }已不在 { $computer } 上。
            *[other] { $recipient } 已不在 { $computer } 上。
        }
}

stop_not_paired = 电脑已解除配对

stop_not_paired_text = { $device ->
     [android_phone] 这条消息要发往的电脑已不再与这部手机配对。请编辑这条消息后再次发送，或删除消息。
     [iphone] 这条消息要发往的电脑已不再与这部 iPhone 配对。请编辑这条消息后再次发送，或删除消息。
     [ipad] 这条消息要发往的电脑已不再与这台 iPad 配对。请编辑这条消息后再次发送，或删除消息。
    *[computer] 这条消息要发往的电脑已不再与这台电脑配对。请编辑这条消息后再次发送，或删除消息。
}

stop_not_running = { $recipient ->
     [unnamed] { $recipient }已不再运行。
    *[other] { $recipient } 已不再运行。
}

stop_paused = { $recipient ->
     [unnamed] { $recipient }已暂停。
    *[other] { $recipient } 已暂停。
}

stop_spending_placement_changed = 先前核对支出时用的是另一个密钥或不同的费用。请再次发送这条消息，核对当前费用。

stop_spend_check_unavailable = 无法检查你的支出，因此没有发送。

stop_no_program = { $program ->
     [missing] { $computer ->
             [here] 这台电脑未安装这段聊天所需的程序。请先安装，然后再次发送。
             [unnamed] 那台电脑未安装这段聊天所需的程序。请先安装，然后再次发送。
            *[other] { $computer } 未安装这段聊天所需的程序。请先安装，然后再次发送。
        }
    *[other] { $computer ->
             [here] 这台电脑未安装 { $program }。请先安装，然后再次发送。
             [unnamed] 那台电脑未安装 { $program }。请先安装，然后再次发送。
            *[other] { $computer } 未安装 { $program }。请先安装，然后再次发送。
        }
}

stop_program_switched_off = { $program ->
     [missing] { $computer ->
             [here] 这段聊天的程序已在这台电脑上关闭。请先开启，然后再次发送。
             [unnamed] 这段聊天的程序已在那台电脑上关闭。请先开启，然后再次发送。
            *[other] 这段聊天的程序已在 { $computer } 上关闭。请先开启，然后再次发送。
        }
    *[other] { $computer ->
             [here] { $program } 已在这台电脑上关闭。请先开启，然后再次发送。
             [unnamed] { $program } 已在那台电脑上关闭。请先开启，然后再次发送。
            *[other] { $program } 已在 { $computer } 上关闭。请先开启，然后再次发送。
        }
}

stop_program_broken = { $program ->
     [missing] { $computer ->
             [here] 这段聊天的程序无法在这台电脑上运行。请先修复，然后再次发送。
             [unnamed] 这段聊天的程序无法在那台电脑上运行。请先修复，然后再次发送。
            *[other] 这段聊天的程序无法在 { $computer } 上运行。请先修复，然后再次发送。
        }
    *[other] { $computer ->
             [here] { $program } 无法在这台电脑上运行。请先修复，然后再次发送。
             [unnamed] { $program } 无法在那台电脑上运行。请先修复，然后再次发送。
            *[other] { $program } 无法在 { $computer } 上运行。请先修复，然后再次发送。
        }
}

stop_no_folder = { $path ->
     [missing] 这段聊天的文件夹已不存在。请将文件夹放回原处，然后再次发送。
    *[other] 这段聊天使用的文件夹 { $path } 已不存在。请将文件夹放回原处，然后再次发送。
}

stop_vault = { $computer ->
     [here] 未能及时连接这台电脑上的“{ -credential-vault }”。
     [unnamed] 未能及时连接那台电脑上的“{ -credential-vault }”。
    *[other] 未能及时连接 { $computer } 上的“{ -credential-vault }”。
}

stop_restarted = { $recipient ->
     [unnamed] { $recipient }当时正在重新启动，没能及时恢复。
    *[other] { $recipient } 当时正在重新启动，没能及时恢复。
}

stop_host_file = 这个 Fonso 的程序无法读取这条消息中的一个文件。

stop_host_setup = 这个 Fonso 的程序没有正确设置。

stop_host_version = 这个 Fonso 的程序版本不受支持。

stop_host_policy = 这个 Fonso 的程序设有规则，不允许这条消息通过。

stop_host_other = { $recipient ->
     [unnamed] 运行{ $recipient }的程序拒绝了这条消息。
    *[other] 运行 { $recipient } 的程序拒绝了这条消息。
}

stop_archived = { $recipient ->
     [unnamed] { $recipient }已归档。
    *[other] { $recipient } 已归档。
}

stop_released = 这段聊天正在结束，不再接收新消息。

stop_released_at = 这段聊天正在结束，不再接收新消息。删除时间：{ $time }。

stop_not_allowed = { $computer ->
     [here] 这台电脑不允许 Alfonso 向这个 Fonso 发送消息。
     [unnamed] { $device ->
             [android_phone]那台电脑不允许这部手机向这个 Fonso 发送消息。
             [iphone]那台电脑不允许这部 iPhone 向这个 Fonso 发送消息。
             [ipad]那台电脑不允许这台 iPad 向这个 Fonso 发送消息。
            *[computer]那台电脑不允许这台电脑向这个 Fonso 发送消息。
        }
    *[other] { $device ->
             [android_phone] { $computer } 不允许这部手机向这个 Fonso 发送消息。
             [iphone] { $computer } 不允许这部 iPhone 向这个 Fonso 发送消息。
             [ipad] { $computer } 不允许这台 iPad 向这个 Fonso 发送消息。
            *[computer] { $computer } 不允许这台电脑向这个 Fonso 发送消息。
        }
}

stop_not_allowed_room = 你没有权限在这里这样做。

stop_runner = 这个 Fonso 的程序拒绝了这条消息。

stop_invalid = { $computer ->
     [here] 这台电脑无法接受这条消息的文字或附件。
     [unnamed] 那台电脑无法接受这条消息的文字或附件。
    *[other] { $computer } 无法接受这条消息的文字或附件。
}

stop_too_large = 消息太大

stop_too_large_text = 这条消息太大，无法发送。请缩短文字或移除一个附件。

message_too_long = { $computer ->
     [here] 太长：文字大小为 { $size }，这台电脑最多接收 { $most }。请将文字存为文件，再添加为附件。
     [unnamed] 太长：文字大小为 { $size }，那台电脑最多接收 { $most }。请将文字存为文件，再添加为附件。
    *[other] 太长：文字大小为 { $size }，{ $computer } 最多接收 { $most }。请将文字存为文件，再添加为附件。
}

stop_conflict = { $computer ->
     [here] 这台电脑拒绝了这条消息，因为它已收到同一条消息，但文字或附件不同。请编辑后作为新消息发送。
     [unnamed] 那台电脑拒绝了这条消息，因为它已收到同一条消息，但文字或附件不同。请编辑后作为新消息发送。
    *[other] { $computer } 拒绝了这条消息，因为它已收到同一条消息，但文字或附件不同。请编辑后作为新消息发送。
}

stop_files = 附件未被接受

stop_files_text = { $computer ->
     [here] 这台电脑拒收了一个附件。
     [unnamed] 那台电脑拒收了一个附件。
    *[other] { $computer } 拒收了一个附件。
}

stop_file_too_large = 文件太大

stop_file_too_large_text = 有一个附件太大。

stop_file_too_large_limit = { $computer ->
     [here] 这台电脑接收的文件最大为 { $size }。
     [unnamed] 那台电脑接收的文件最大为 { $size }。
    *[other] { $computer } 接收的文件最大为 { $size }。
}

stop_file_no_space = { $computer ->
     [here] 这台电脑上的剩余空间放不下这个文件。
     [unnamed] 那台电脑上的剩余空间放不下这个文件。
    *[other] { $computer } 上的剩余空间放不下这个文件。
}

stop_file_not_taken = 模型无法读取这种文件，这段聊天也没有可存放它的项目文件夹。

stop_file_damaged = 多次收到的文件都已损坏。请重新添加后再发送。

stop_file_lost = { $computer ->
     [here] 消息送达时，这台电脑上已经没有这个文件。请再次发送这条消息。
     [unnamed] 消息送达时，那台电脑上已经没有这个文件。请再次发送这条消息。
    *[other] 消息送达时，{ $computer } 上已经没有这个文件。请再次发送这条消息。
}

stop_file_not_permitted = { $computer ->
     [here] 这台电脑无权在项目文件夹中保存文件。请先为这个项目允许此操作。
     [unnamed] 那台电脑无权在项目文件夹中保存文件。请先为这个项目允许此操作。
    *[other] { $computer } 无权在项目文件夹中保存文件。请先为这个项目允许此操作。
}

stop_file_folder_changed = 这个项目现在使用另一个文件夹。请重新添加文件后再发送。

stop_file_folder_unsafe = { $computer ->
     [here] 这台电脑不会在项目文件夹中保存文件，因为这个文件夹不安全。
     [unnamed] 那台电脑不会在项目文件夹中保存文件，因为这个文件夹不安全。
    *[other] { $computer } 不会在项目文件夹中保存文件，因为这个文件夹不安全。
}

stop_file_gone = 附件已丢失

stop_file_gone_text = { $device ->
     [android_phone] 这个文件已不在这部手机上。请重新添加后再发送。
     [iphone] 这个文件已不在这部 iPhone 上。请重新添加后再发送。
     [ipad] 这个文件已不在这台 iPad 上。请重新添加后再发送。
    *[computer] 这个文件已不在这台电脑上。请重新添加后再发送。
}

stop_too_many_files = 文件太多

stop_too_many_files_text = 这条消息中的照片或文件太多，超出了这个模型的上限。请移除一些，然后再次发送。

stop_files_too_large = 文件太大

stop_files_too_large_text = 这些文件合计太大。请移除一些，然后再次发送。

stop_files_too_large_limit = 这些文件合计最大为 { $size }。请移除一些，然后再次发送。

stop_room_closed = { $room ->
     [missing] 聊天室已关闭。
    *[other] 聊天室 { $room } 已关闭。
}

stop_not_in_room = { $room ->
     [missing] 你已不在这个聊天室中。
    *[other] 你已不在聊天室 { $room } 中。
}

stop_unknown = { $computer ->
     [here] 这台电脑拒绝了这条消息。
     [unnamed] 那台电脑拒绝了这条消息。
    *[other] { $computer } 拒绝了这条消息。
}

stop_model_gone = { $model ->
     [missing] 这个 Fonso 的模型已不可用。请选择其他模型，然后再次发送。
    *[other] { $computer ->
             [here] { $model } 在这台电脑上已不可用。请选择其他模型，然后再次发送。
             [unnamed] { $model } 在那台电脑上已不可用。请选择其他模型，然后再次发送。
            *[other] { $model } 在 { $computer } 上已不可用。请选择其他模型，然后再次发送。
        }
}

stop_model_no_sign_in = { $provider ->
     [missing] { $computer ->
             [here] 这个 Fonso 的模型已经没有可用的密钥或登录。请在这台电脑上添加一个，或选择其他模型，然后再次发送。
             [unnamed] 这个 Fonso 的模型已经没有可用的密钥或登录。请在那台电脑上添加一个，或选择其他模型，然后再次发送。
            *[other] 这个 Fonso 的模型已经没有可用的密钥或登录。请在 { $computer } 上添加一个，或选择其他模型，然后再次发送。
        }
    *[other] { $computer ->
             [here] 这台电脑上已经没有 { $provider } 的密钥或登录。请在这台电脑上添加一个，或选择其他模型，然后再次发送。
             [unnamed] 那台电脑上已经没有 { $provider } 的密钥或登录。请在那台电脑上添加一个，或选择其他模型，然后再次发送。
            *[other] { $computer } 上已经没有 { $provider } 的密钥或登录。请在那台电脑上添加一个，或选择其他模型，然后再次发送。
        }
}
