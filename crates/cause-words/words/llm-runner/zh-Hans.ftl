plan_used_up = { $window ->
        [missing] { $provider ->
                [missing] 你的订阅限额已用完。
               *[other] 你的 { $provider } 订阅限额暂时用完了。
            }
        [five_hour] { $provider ->
                [missing] 你的订阅五小时限额已用完。
               *[other] 你的 { $provider } 订阅五小时限额已用完。
            }
        [seven_day] { $provider ->
                [missing] 你的订阅每周限额已用完。
               *[other] 你的 { $provider } 订阅每周限额已用完。
            }
        [monthly] { $provider ->
                [missing] 你的订阅每月限额已用完。
               *[other] 你的 { $provider } 订阅每月限额已用完。
            }
       *[other] { $provider ->
                [missing] 你的订阅限额已用完。
               *[other] 你的 { $provider } 订阅限额暂时用完了。
            }
    }
    .help = { $until ->
        [missing] 请等待限额重置，或选择其他订阅中的模型。
       *[other] 限额将在 { $until } 恢复。在此之前，你可以选择其他订阅中的模型。
    }
waits_for_plan = { $provider ->
        [missing] 你的订阅限额已用完。限额重置后会自动继续。
       *[other] 你的 { $provider } 订阅限额已用完。限额重置后会自动继续。
    }
    .help = { $until ->
        [missing] 你也可以选择其他订阅中的模型。
       *[other] 限额将在 { $until } 重置。你也可以选择其他订阅中的模型。
    }
sign_in_ended = { $provider ->
        [missing] 这个模型的登录已失效。
       *[other] 你的 { $provider } 登录已失效。
    }
    .help = 请重新登录。
waits_for_sign_in = { $provider ->
        [missing] 这个模型的登录已失效。你重新登录后会自动继续。
       *[other] 你的 { $provider } 登录已失效。你重新登录后会自动继续。
    }
key_refused = { $company ->
        [missing] 这个模型的密钥不被接受。
       *[other] { $company } 不接受你的密钥。
    }
    .help = 请保存一个新密钥。
no_sign_in = 没有 { $provider } 的登录或密钥。
    .help = 请添加一个，或选择已有登录的模型。
credit_used_up = { $company ->
        [missing] 这个密钥的余额已用完。
       *[other] 你在 { $company } 的余额已用完。
    }
    .help = { $company ->
        [missing] 请充值，或选择另一个模型。
       *[other] 请在那里充值，或选择另一个模型。
    }
access_ended = { $company ->
        [missing] 这个账户不能再使用这个模型了。
       *[other] { $company } 已终止这个账户的使用权限。
    }
    .help = { $company ->
        [missing] 只有这个模型的提供商才能更改。在此之前，请选择另一个模型。
       *[other] 只有 { $company } 才能更改。在此之前，请选择另一个模型。
    }
places_taken = 这个模型同时在写的回复太多，因此这条回复未能开始。
    .help = 请等其中一条完成后重试。
waits_for_place = 这个模型同时在写的回复太多。有空位后会自动继续。
no_account_yet = 未能及时为这条回复找到账户。
    .help = 请稍后重试。
waits_for_account = 目前还没有空闲的账户。有空闲账户后会自动继续。
no_account_fits = { $provider ->
        [missing] 你的账户都不能使用这个模型。
       *[other] 你的 { $provider } 账户都不能使用这个模型。
    }
    .help = 请选择另一个模型，或添加可以使用它的账户。
spending_limit = 你的支出限额已用完。
    .help = { $until ->
        [missing] 请提高限额，或等待限额重置。
       *[other] 请提高限额，或等待限额重置（{ $until }）。
    }
spending_approval_pending = 正在等待你回答有关支出限额的问题。
spending_placement_changed = 检查支出限额之后，价格或密钥发生了变化，因此没有发送。
    .help = 请重新发送消息。系统会重新检查限额。
spending_check_away = 这需要花钱，而“{ -spending-tracker }”没有回应，因此还没有发送。它会自动重试。

model_missing = { $computer ->
        [here] { $model } 在这里不可用。
        [unnamed] { $model } 在那台电脑上不可用。
       *[other] { $model } 在 { $computer } 上不可用。
    }
    .help = 请选择另一个模型。
model_retired = { $company ->
        [missing] { $model } 已不再提供。
       *[other] { $company } 不再提供 { $model }。
    }
    .help = 请选择另一个模型。
model_list_waits = 目前无法检查模型列表，因此不会开始新的回复。恢复正常后会自动继续。
model_list_changed = 写这条回复时，模型列表被替换了，因此回复中断了。
    .help = 请重新提问。
spending_unsettled = “{ -spending-tracker }”还在统计你到目前为止的支出，所以暂时无法检查你的限额。
    .help = 请过一分钟再试。
replaced_send_unproven = 无法确定模型是否收到了第一条消息。系统不会自动重新发送这条消息。
    .help = 请查看聊天。如果没有回复，请重新发送消息。
selection_changed = 发送前模型又变了。消息未发送。
    .help = 请重新发送消息，以使用当前选择的模型。
speed_not_available = { $model ->
        [missing] 这个模型无法以你选择的速度运行。
       *[other] { $model } 无法以你选择的速度运行。
    }
    .help = 请选择另一个速度。
effort_not_available = { $model ->
        [missing] 这个模型没有你选择的思考强度。
       *[other] { $model } 没有你选择的思考强度。
    }
    .help = 请选择另一个思考强度。
provider_busy = { $company ->
        [missing] 这个模型的提供商目前收到的请求太多。
       *[other] { $company } 目前收到的请求太多。
    }
    .help = 请几分钟后重试，或选择另一个模型。
provider_has_a_fault = { $company ->
        [missing] 这个模型的提供商出了问题。
       *[other] { $company } 出了问题。
    }
    .help = 请稍后重试，或选择另一个模型。
provider_silent = { $company ->
        [missing] 这个模型太久没有回应。
       *[other] { $company } 太久没有回应。
    }
    .help = 请重试，或选择另一个模型。
provider_unreachable = { $company ->
        [missing] 连接不上这个模型的提供商。
       *[other] 连接不上 { $company }。
    }
    .help = { $computer ->
        [here] 请检查这台电脑的网络连接。
        [unnamed] 请检查那台电脑的网络连接。
       *[other] 请检查 { $computer } 的网络连接。
    }
no_network = { $computer ->
        [here] 这台电脑没有连接互联网。恢复连接后会自动继续。
        [unnamed] 那台电脑没有连接互联网。恢复连接后会自动继续。
       *[other] { $computer } 没有连接互联网。恢复连接后会自动继续。
    }
provider_refused = { $company ->
        [missing] 这个模型的提供商拒绝了请求。
       *[other] { $company } 拒绝了请求。
    }
    .help = 请重试，或选择另一个模型。
content_refused = { $about ->
        [missing] { $company ->
                [missing] 这个模型的规则阻止了回复。
               *[other] { $company } 的规则阻止了回复。
            }
        [security] { $company ->
                [missing] 这个模型有关计算机安全的规则阻止了回复。
               *[other] { $company } 有关计算机安全的规则阻止了回复。
            }
        [biology] { $company ->
                [missing] 这个模型有关生物学的规则阻止了回复。
               *[other] { $company } 有关生物学的规则阻止了回复。
            }
       *[other] { $company ->
                [missing] 这个模型的规则阻止了回复。
               *[other] { $company } 的规则阻止了回复。
            }
    }
    .help = 请换一种说法，或选择另一个模型。

chat_too_long = { $model ->
        [missing] 这个聊天对模型来说太长了。
       *[other] 这个聊天对 { $model } 来说太长了。
    }
    .help = 请选择能阅读更多内容的模型，或开始新的聊天。
chat_at_its_ceiling = 这个聊天已达到为它设定的长度。
    .help = 请开始新的聊天。
answer_too_long = 回复达到了长度上限，因此中断了。
    .help = 请让它接着写。
too_much_attached = { $limit ->
        [missing] 一次请求中的图片或文件太多。
       *[other] 一次请求中的图片或文件太多。模型一次最多接受 { $limit } 个。
    }
    .help = 请少发送一些，或开始新的聊天。
file_kind_not_read = { $kind ->
        [missing] 这个模型读不了这种文件。
        [picture] 这个模型看不了图片。
        [pdf] 这个模型读不了 PDF。
        [sound] 这个模型听不了录音。
        [video] 这个模型看不了视频。
       *[other] 这个模型读不了这种文件。
    }
    .help = 请选择另一个模型，或不带这个文件发送消息。
file_too_large = { $limit ->
        [missing] { $size ->
                [missing] 这个文件太大。
               *[other] 这个文件太大。它的大小是 { $size }。
            }
       *[other] { $size ->
                [missing] 这个文件太大。最多可发送 { $limit }。
               *[other] 这个文件太大。它的大小是 { $size }，最多可发送 { $limit }。
            }
    }
    .help = 请发送小一些的文件。
file_unreadable = 这个聊天中的一个文件已无法读取。
    .help = 请重新发送这个文件。
message_too_long = { $limit ->
        [missing] 这条消息太长。
       *[other] 这条消息太长。最多可发送 { $limit }。
    }
    .help = 请发送短一些的消息，或把文字放进文件。

chat_moving = 这个聊天正在迁移。
    .help = 请在迁移完成后重新发送消息。
chat_elsewhere = { $place ->
        [missing] 这个聊天现在在你的另一台电脑上。
        [unnamed] 这个聊天现在在你的另一台电脑上。
       *[other] 这个聊天现在在 { $place } 上。
    }
chat_switched = { $program ->
        [missing] 这个聊天现在在另一个程序中。
       *[other] 这个聊天现在在 { $program } 中。
    }
    .help = 请重新打开它，查看最新消息。
chat_deleted = 这个聊天已不再保留。
message_expired = 这条消息等待的时间超过了允许的时间，因此没有发送。
chat_on_hold = 这个聊天已暂停。你的消息会等到暂停结束。
chat_at_work = 这个聊天正在写回复。你要做的事只能在它空闲时进行。
    .help = 请等待回复，或停止回复。
chat_without_fonso = { $computer ->
        [here] 在这台电脑上，没有谁在负责这个聊天。
        [unnamed] 在那台电脑上，没有谁在负责这个聊天。
       *[other] 在 { $computer } 上，没有谁在负责这个聊天。
    }
    .help = 请先把它交给一个 Fonso。
folder_missing = 找不到项目的文件夹：{ $folder }。
    .help = 请把它放回原处，连接它所在的磁盘，或选择另一个文件夹。
message_withdrawn = 这条消息在被读取之前已撤回。
message_already_started = 现在更改这条消息已经太晚了。它已得到回复，或正在途中。
message_not_delivered = { $program ->
        [missing] 这条消息没有送达模型。
       *[other] 这条消息没有送达 { $program }。
    }
    .help = 请重新发送。
message_uncertain = 无法确定这条消息是否已送达。它不会自动重新发送。
    .help = 重新发送之前，请先查看聊天。

program_not_there = { $computer ->
        [here] 这个聊天使用 { $program }，但这台电脑上没有安装它。
        [unnamed] 这个聊天使用 { $program }，但那台电脑上没有安装它。
       *[other] 这个聊天使用 { $program }，但 { $computer } 上没有安装它。
    }
    .help = 请安装它，然后重新发送消息。
program_off = 这个聊天使用 { $program }，但它已关闭。
    .help = 请开启它，然后重新发送消息。
program_not_allowed = 你公司的规定不允许这个聊天使用 { $program }。
    .help = 请询问管理电脑的人，或在另一个程序中开始聊天。
program_broken = 这个聊天使用 { $program }，但它无法启动。
    .help = 请让 { -cortexkit } 自行检查。它会告诉你哪里出了问题。
program_starting = { $program ->
        [missing] 这个聊天使用的程序正在启动。启动后会自动继续。
       *[other] { $program } 正在启动。启动后会自动继续。
    }
program_ended = { $program ->
        [missing] 回复写到一半时，这个聊天使用的程序退出了。
       *[other] 回复写到一半时，{ $program } 退出了。
    }
    .help = 请先查看已有的内容，再让它接着写。
part_not_answering = “{ $part }”没有回应，而这个聊天需要它。
    .help = 请稍后重试。如果一直这样，请让 { -cortexkit } 自行检查。
part_refused = “{ $part }”拒绝了这个聊天需要的某项请求。
    .help = 请稍后重试。如果一直这样，请让 { -cortexkit } 自行检查。
memory_unavailable = 未能为回复准备好这个聊天之前的消息，因此回复中断了。
    .help = 请稍后重试。如果一直这样，请让 { -cortexkit } 自行检查。
restarting = { -cortexkit } 正在重新启动。启动后会自动继续。
cut_by_restart = 重新启动打断了这条回复，它没能接着写下去。
    .help = 请先查看已有的内容，再让它接着写。
repeats_itself = { $tool ->
        [missing] 模型一再重复同一个步骤，因此回复已停止。
       *[other] 模型一再以同样的方式使用 { $tool }，因此回复已停止。
    }
    .help = 请换一种说法告诉它你想要什么。
steps_used_up = { $limit ->
        [missing] 回复已达到为它设定的步骤数。
       *[other] 回复已达到为它设定的 { $limit } 个步骤。
    }
    .help = 请让它接着写。
time_used_up = 为这条回复设定的时间已用完。
    .help = 请让它接着写。
stop_not_finished = { $chats ->
        [missing] 还没有全部停止。
       *[other] 还有 { $chats } 个聊天未能停止。
    }
    .help = 请再停止一次。
stop_too_old = 你按下“停止”之后，又有新的内容开始了，它仍在进行。
    .help = 如果也要结束它，请再按一次“停止”。
work_ended = 它所属的工作已结束，因此它也结束了。
tool_not_run = { $tool ->
        [missing] 工具没有被使用。
       *[other] { $tool } 没有被使用。
    }
tool_uncertain = { $tool ->
        [missing] 无法确定工具是否完成了工作。
       *[other] 无法确定 { $tool } 是否完成了工作。
    }
    .help = 再做一次之前，请先查看结果。
newer_part_needed = { $part ->
        [missing] { -cortexkit } 的某个部分版本太旧，无法这样做。
       *[other] “{ $part }”的版本太旧，无法这样做。
    }
    .help = 请安装更新。
runner_fault = { -cortexkit } 内部出了错。
    .help = 请重试。如果再次出现，请让 { -cortexkit } 自行检查。
