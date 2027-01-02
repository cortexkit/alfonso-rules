answer_empty = 回答是空的。
    .help = 请写点内容，或选择其中一个回答。
answer_without_pictures = 这个问题的回答不能附带图片。
    .help = 请去掉图片后发送。
app_mixes_up_skills = 有两项技能同名，这个应用分不清你指的是哪一项。
    .help = 请更新应用。
app_repeated_wrongly = 应用把这项请求发送了两次，但内容不同。
    .help = 请重试。
app_too_old_for_change = 这个应用太旧，无法进行这项更改。
    .help = 请更新应用，然后重试。
asker_gone = 提出这个问题的工作已结束，因此你的回答无法送达。
    .help = 如果仍然重要，请在聊天中告诉 Fonso。
automation_being_set_up = 这个自动化仍在设置中。
    .help = 请稍后再看。
automation_change_open = 你的更改已保存，但自动化还没有设置好。
    .help = 请稍后再看。
automation_conflict = { $automations ->
        [missing] 有一个自动化已暂停，因为它的两个版本互相矛盾。
       *[other] { $automations } 已暂停，因为有两个版本互相矛盾。
    }
automation_needs_own_change = 这个自动化不能和其他更改一起开启。
    .help = 请先开启它，再更改其他内容。
automation_not_installed = { $computer ->
        [here] 这台电脑上没有安装这个自动化。
        [unnamed] 那台电脑上没有安装这个自动化。
       *[other] { $computer } 上没有安装这个自动化。
    }
    .help = 请先安装它。
automation_not_possible_here = { $computer ->
        [here] 这个自动化无法在这台电脑上运行，因为缺少它需要的东西。
        [unnamed] 这个自动化无法在那台电脑上运行，因为缺少它需要的东西。
       *[other] 这个自动化无法在 { $computer } 上运行，因为缺少它需要的东西。
    }
automation_refused = 这个自动化未能开启。
background_work_failing = “{ -agent-coordination }”在后台的一些定期工作总是失败。它会自动重试。
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。
bus_unreachable = “{ -agent-coordination }”连接不上“{ -message-bus }”，因此应用和你的其他电脑显示的内容可能不是最新的。
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。
change_not_confirmed = 对“请验证身份”的回答是“否”。
change_not_made = 连接不上 { -cortexkit } 的某个部分，因此没有做任何更改。
    .help = 请重试。
change_unknown = 目前还不知道这项更改是否已生效。
    .help = 重试之前，请先等一分钟再看一次。
chat_already_here = 其中一个聊天之前已经导入过。
    .help = 请不要选它，然后重试。
chat_module_unusable = “{ $module }”有权查看你的聊天，但在这个聊天中无法查看，因此聊天没有开始。
    .help = 请更新“{ $module }”，或将它关闭。
chat_moving = 聊天正在迁移到另一台电脑或另一个程序。
    .help = 请在完成后重试。
chat_program_not_running = { $program ->
        [missing] 聊天程序没有响应。
       *[other] { $program } 没有响应。
    }
    .help = 请检查程序是否正在运行，然后重试。
chat_program_too_old = { $program ->
        [missing] 聊天程序需要更新才能使用新文件夹。
       *[other] { $program } 需要更新才能使用新文件夹。
    }
    .help = 请安装更新，然后重试。
chat_state_unreadable = 发给某个 Fonso 的消息正在等待，因为它的程序没有说明自己是否忙碌。这些消息会保留。
chat_was_replaced = 这个 Fonso 已转到另一个聊天中继续，因此没有做任何更改。
    .help = 请重试。
computer_starts_nothing = { $computer ->
        [here] 你的另一台电脑已取代了这台电脑，因此这里不会启动任何内容。
        [unnamed] 你的另一台电脑已取代了那台电脑，因此那里不会启动任何内容。
       *[other] 你的另一台电脑已取代了 { $computer }，因此那里不会启动任何内容。
    }
    .help = { $computer ->
        [here] 请在接替原电脑的那台电脑上使用你的 Fonso，或把这台电脑作为一台新电脑保留下来。
        [unnamed] 请在接替原电脑的那台电脑上使用你的 Fonso，或把被取代的电脑作为一台新电脑保留下来。
       *[other] 请在接替原电脑的那台电脑上使用你的 Fonso，或把 { $computer } 作为一台新电脑保留下来。
    }
confirmation_not_ready = 目前还无法显示“请验证身份”。
    .help = 请稍后重试。
data_check_unfinished = “{ -agent-coordination }”未能完成对自身数据的检查。这并不表示数据有问题。
delivery_not_possible = 无法以这种方式把它提供给 Fonso。
    .help = 请选择另一种方式。
file_changed_meanwhile = 打开这个文件时，它发生了变化。
    .help = 请重新打开。
file_not_picture = 回答只能附带图片。
    .help = 请选择 PNG、JPEG、GIF 或 WebP 图片。
file_too_large = 这个文件超过了 { $most }。
    .help = 请选择小一些的文件。
finished_work_waiting = 已完成的任务正在等待记录。任务的结果会保留。
first_message_unknown = 目前还不知道你的第一条消息是否已送达。
    .help = 重新发送之前，请先等一分钟，看看快速聊天是否已经出现。
folder_not_approved = { $folder ->
        [missing] 这个文件夹还没有获准用于这个项目。
       *[other] 文件夹 { $folder } 还没有获准用于这个项目。
    }
    .help = 请在项目中批准它，或选择另一个文件夹。
folder_not_found = { $folder ->
        [missing] 没有这个文件夹。
       *[other] { $folder } 处没有文件夹。
    }
    .help = 请选择另一个文件夹。
folder_not_readable = { $folder ->
        [missing] 无法打开这个文件夹。
       *[other] 无法打开文件夹 { $folder }。
    }
    .help = { $computer ->
        [here] 如果这台电脑询问是否允许 { -cortexkit } 打开它，请允许。然后重试。
        [unnamed] 如果那台电脑询问是否允许 { -cortexkit } 打开它，请在那里允许。然后重试。
       *[other] 如果 { $computer } 询问是否允许 { -cortexkit } 打开它，请在那里允许。然后重试。
    }
folder_too_broad = 这是你的整个磁盘或整个个人文件夹。
    .help = 请选择其中的一个文件夹。
fonso_admission_wait = { $reason ->
        [computer_replaced] 另一台电脑已接手。现在消息会在那里得到回复。
        [residence_pending] 复制或恢复数据后，{ -cortexkit } 仍需检查这个 Fonso 在哪里工作。
        [replacement_summary_pending] 原来的电脑已重新投入使用。{ -cortexkit } 正在检查哪些工作被中断了。
        [folder_not_approved] 恢复后，项目文件夹仍需批准。
        [restored_chat_pending] { -cortexkit } 正在与运行这个聊天的程序核对恢复的聊天。
        [restored_chat_missing] 这个 Fonso 无法回复，因为恢复后缺少它的聊天。
       *[other] 这个 Fonso 还无法接收消息。
    }
    .help = { $reason ->
        [computer_replaced] 请在接手的那台电脑上继续。
        [residence_pending] 请确保电脑在线。如果检查一直没有完成，请检查是否有更新。
        [replacement_summary_pending] 检查完成之前，消息会一直等待。
        [folder_not_approved] 请批准项目文件夹，或选择它现在的位置。
        [restored_chat_pending] 检查完成之前，消息会一直等待。
        [restored_chat_missing] 请恢复包含这个聊天的备份，或招募一个新的 Fonso 来接手工作。
       *[other] 请在这个 Fonso 所在的电脑上查看它的状态。
    }
fonso_archived = { $fonso ->
        [unnamed] 这个 Fonso 已归档。
       *[other] { $fonso } 已归档。
    }
    .help = 请先恢复这个 Fonso。
fonso_data_moving = 这个 Fonso 正在迁移到另一台电脑。
    .help = 请几秒钟后重试。
fonso_gone = { $computer ->
        [here] 这个 Fonso 已不在这台电脑上。
        [unnamed] 这个 Fonso 已不在那台电脑上。
       *[other] 这个 Fonso 已不在 { $computer } 上。
    }
fonso_has_reports = 还有其他 Fonso 向这个 Fonso 汇报。
    .help = 请先让它们改向别的 Fonso 汇报。
fonso_moved_away = 这个 Fonso 已迁移到另一台电脑。
    .help = 请在那台电脑上更改。
fonso_moving = { $fonso ->
        [unnamed] 这个 Fonso 正在迁移到另一台电脑。
       *[other] { $fonso } 正在迁移到另一台电脑。
    }
    .help = 请在迁移完成后再更改。
fonso_on_other_computer = { $on ->
        [missing] { $fonso ->
                [unnamed] 这个 Fonso 在另一台电脑上运行。
               *[other] { $fonso } 在另一台电脑上运行。
            }
        [unnamed] { $fonso ->
                [unnamed] 这个 Fonso 在另一台电脑上运行。
               *[other] { $fonso } 在另一台电脑上运行。
            }
       *[other] { $fonso ->
                [unnamed] 这个 Fonso 在 { $on } 上运行。
               *[other] { $fonso } 在 { $on } 上运行。
            }
    }
    .help = 请在那里更改它的设置。
fonso_still_starting = { $fonso ->
        [unnamed] 这个 Fonso 仍在准备中。
       *[other] { $fonso } 仍在准备中。
    }
    .help = 请在它开始工作后重试。
form_incomplete = 这份表单中有些回答缺失或不合适。
    .help = 请再检查一遍。
health_outdated = “{ -agent-coordination }”的状态已有一段时间没有更新，因此可能已不准确。
hire_chat_not_started = 聊天未能开始。
    .help = { $again ->
        [by_itself] 系统会自动再次尝试启动聊天。
       *[other] 请让这个 Fonso 退休，然后重新聘用一个。
    }
hire_choices_open = 这张卡片上还有选项没有选好。
    .help = 请先选好，再批准聘用。
hire_first_message_unsent = 聊天已开始，但第一条消息未能发送。
    .help = { $again ->
        [by_itself] 系统会自动再次尝试发送第一条消息。
       *[other] 请让这个 Fonso 退休，然后重新聘用一个。
    }
hire_folder_left_project = 这个 Fonso 开始工作的文件夹已不属于它的项目。
    .help = { $again ->
        [by_itself] 请把文件夹重新添加到项目中，之后系统会自动再次尝试启动这个 Fonso。
       *[other] 请把文件夹重新添加到项目中。然后让这个 Fonso 退休，再重新聘用一个。
    }
hire_folder_missing = 这个 Fonso 开始工作的文件夹已经不在了。
    .help = { $again ->
        [by_itself] 请把文件夹放回原处，之后系统会自动再次尝试启动这个 Fonso。
       *[other] 请让这个 Fonso 退休，然后用另一个文件夹重新聘用一个。
    }
hire_folder_not_approved = 这个 Fonso 开始工作的文件夹还没有获准用于它的项目。
    .help = { $again ->
        [by_itself] 请在项目中批准文件夹，之后系统会自动再次尝试启动这个 Fonso。
       *[other] 请在项目中批准文件夹。然后让这个 Fonso 退休，再重新聘用一个。
    }
hire_install_changed = 这个角色设定要安装的内容有变化，因此没有聘用任何 Fonso。
    .help = { $by ->
        [missing] 请让提议者重新提议，以便查看新的内容。
        [unnamed] 请让提议者重新提议，以便查看新的内容。
       *[other] 请让 { $by } 重新提议，以便查看新的内容。
    }
hire_install_expired = 这项聘用等待太久，因此没有聘用任何 Fonso。
    .help = { $by ->
        [missing] 请让提议者重新提议。
        [unnamed] 请让提议者重新提议。
       *[other] 请让 { $by } 重新提议。
    }
hire_install_refused = 这个角色设定未能安装，因此没有聘用任何 Fonso。
hire_model_not_offered = { $computer ->
        [here] 这个 Fonso 的模型在这台电脑上已不可用。
        [unnamed] 这个 Fonso 的模型在那台电脑上已不可用。
       *[other] 这个 Fonso 的模型在 { $computer } 上已不可用。
    }
    .help = { $again ->
        [by_itself] 它会自动重试。如果这个模型不会再恢复，请让这个 Fonso 退休，然后用另一个模型重新聘用一个。
       *[other] 请让这个 Fonso 退休，然后用另一个模型重新聘用一个。
    }
hire_own_folder_unavailable = 无法打开这个 Fonso 自己的文件夹。
    .help = { $again ->
        [by_itself] 请检查磁盘是否正常，以及是否还有空间。系统会自动再次尝试启动这个 Fonso。
       *[other] 请检查磁盘是否正常，以及是否还有空间。然后让这个 Fonso 退休，再重新聘用一个。
    }
hire_persona_changed = 提议聘用之后，这个角色设定有变化，因此没有聘用任何 Fonso。
    .help = { $by ->
        [missing] 请让提议者重新提议，以便查看新版本。
        [unnamed] 请让提议者重新提议，以便查看新版本。
       *[other] 请让 { $by } 重新提议，以便查看新版本。
    }
hire_persona_not_allowed = 不能用这个角色设定聘用 Fonso。
    .help = 请选择 { -cortexkit } 提供的角色设定。
hire_persona_not_ready = 这个 Fonso 的角色设定还没有准备好。
    .help = { $again ->
        [by_itself] 它会自动重试。
       *[other] 请让这个 Fonso 退休，然后重新聘用一个。
    }
hire_place_not_possible = 不能在这里聘用这样的 Fonso。
    .help = 请选择另一个项目或工作区。
hire_program_busy = { $program ->
        [missing] 这个 Fonso 用来聊天的程序正忙。
       *[other] 这个 Fonso 用来聊天的程序 { $program } 正忙。
    }
    .help = { $again ->
        [by_itself] 它会自动重试。
       *[other] 请让这个 Fonso 退休，然后重新聘用一个。
    }
hire_program_too_old = { $program ->
        [missing] 这个 Fonso 用来聊天的程序无法开始新聊天。
       *[other] 这个 Fonso 用来聊天的程序 { $program } 无法开始新聊天。
    }
    .help = { $again ->
        [by_itself] 请安装更新，之后它会自动重试。
       *[other] 请安装更新。然后让这个 Fonso 退休，再重新聘用一个。
    }
hire_program_unreachable = { $program ->
        [missing] 这个 Fonso 用来聊天的程序没有回应。
       *[other] 这个 Fonso 用来聊天的程序 { $program } 没有回应。
    }
    .help = { $again ->
        [by_itself] 请检查这个程序是否正在运行。系统会自动再次尝试启动这个 Fonso。
       *[other] 请让这个 Fonso 退休，然后重新聘用一个。
    }
hire_proposal_closed = 这项提议已不再开放。
hire_publisher_unconfirmed = 这个角色设定带有某个发布者的技能，而你还没有确认这个发布者，因此没有聘用任何 Fonso。
    .help = 请先自己安装这个角色设定，以便查看这些技能。
hire_workspace_folder_elsewhere = { $computer ->
        [here] 工作区的文件夹不在这台电脑上。
        [unnamed] 工作区的文件夹不在那台电脑上。
       *[other] 工作区的文件夹不在 { $computer } 上。
    }
    .help = { $computer ->
        [here] { $again ->
                [by_itself] 请选择这台电脑上的文件夹，之后系统会自动再次尝试启动这个 Fonso。
               *[other] 请选择这台电脑上的文件夹。然后让这个 Fonso 退休，再重新聘用一个。
            }
        [unnamed] { $again ->
                [by_itself] 请选择那台电脑上的文件夹，之后系统会自动再次尝试启动这个 Fonso。
               *[other] 请选择那台电脑上的文件夹。然后让这个 Fonso 退休，再重新聘用一个。
            }
       *[other] { $again ->
                [by_itself] 请选择 { $computer } 上的文件夹，之后系统会自动再次尝试启动这个 Fonso。
               *[other] 请选择 { $computer } 上的文件夹。然后让这个 Fonso 退休，再重新聘用一个。
            }
    }
hire_workspace_folder_not_approved = 工作区的文件夹还没有获得批准。
    .help = { $again ->
        [by_itself] 请在工作区中批准它，之后会自动重试。
       *[other] 请在工作区中批准它。然后让这个 Fonso 退休，再重新聘用一个。
    }
hire_workspace_without_folder = 工作区还没有文件夹。
    .help = { $again ->
        [by_itself] 请为工作区选择一个文件夹，之后系统会自动再次尝试启动这个 Fonso。
       *[other] 请为工作区选择一个文件夹。然后让这个 Fonso 退休，再重新聘用一个。
    }
import_cannot_repeat = 重试无法解决这个聊天的导入问题。
    .help = 请为它开始一次新的导入。
import_chat_too_new = 这个聊天来自其程序的一个较新版本，{ -cortexkit } 还无法读取。
    .help = 请更新 { -cortexkit }，然后重试。
import_chat_unreadable = 这个聊天未能转换，因此没有为它创建任何内容。
import_copy_changed = 这个聊天在检查之后有变化，因此导入停止了。
    .help = 请为它开始一次新的导入。
import_gone = 这次导入已不存在。
    .help = 请重新查看你的导入。
import_main_fonso_gone = 这个聊天原本要向一个 Fonso 汇报，而那个 Fonso 已经退休。
    .help = 请重新导入这个聊天。
import_model_not_usable = { $model ->
        [missing] 运行这个聊天的程序无法在这里使用聊天的模型。
       *[other] 运行这个聊天的程序无法在这里使用 { $model }。
    }
    .help = 请选择另一个模型，或重试。
import_not_enough_space = 可用空间不足，无法转换这个聊天。
    .help = 请腾出一些空间，然后重试。
import_not_stopped = 这个聊天的导入没有停止，因此没有可重试的内容。
import_old_folder = 这个聊天还无法在新文件夹中开始，因为它的程序仍在寻找旧文件夹。
    .help = 请更新 { -cortexkit }，然后重试。
import_persona_missing = { $computer ->
        [here] 这台电脑上没有安装这个 Fonso 的角色设定。
        [unnamed] 那台电脑上没有安装这个 Fonso 的角色设定。
       *[other] { $computer } 上没有安装这个 Fonso 的角色设定。
    }
    .help = 请安装它，然后重试。Fonso 和聊天会保持原样。
import_persona_needs_choices = 这个 Fonso 的角色设定需要你选择一些选项，因此还没有为这个聊天创建任何内容。
    .help = 请先自己安装这个角色设定，然后重试。
import_persona_not_installed = 这个 Fonso 的角色设定未能安装，因此还没有为这个聊天创建任何内容。
    .help = 请检查网络连接，然后重试。
import_persona_refused = { -cortexkit } 的某个部分拒绝了这个 Fonso 的角色设定，因此还没有为这个聊天创建任何内容。
    .help = 请重试。如果导入再次停止，请更新 { -cortexkit }。
import_program_missing = { $program ->
        [missing] { $computer ->
            [here] 这台电脑上没有安装这个聊天原来使用的程序。
            [unnamed] 那台电脑上没有安装这个聊天原来使用的程序。
           *[other] { $computer } 上没有安装这个聊天原来使用的程序。
        }
       *[other] { $computer ->
            [here] 这台电脑上没有安装 { $program }，而这个聊天原来使用的就是这个程序。
            [unnamed] 那台电脑上没有安装 { $program }，而这个聊天原来使用的就是这个程序。
           *[other] { $computer } 上没有安装 { $program }，而这个聊天原来使用的就是这个程序。
        }
    }
    .help = 请安装它，然后重试。
import_project_memories_stopped = 这个项目的记忆和笔记未能导入。
import_publisher_unconfirmed = 这个 Fonso 的角色设定带有某个发布者的技能，而你还没有确认这个发布者，因此还没有为这个聊天创建任何内容。
    .help = 请先自己安装这个角色设定，以便查看这些技能。然后重试。
import_running = 已有一次导入正在进行。
    .help = 请等它完成，然后重试。
import_stopped = 这个聊天的导入停止了。
import_stopped_early = 还没有为这个聊天创建 Fonso，导入就停止了。
    .help = 请重试。
import_stopped_for_good = 这个聊天的 Fonso 创建之后，导入停止了，而且无法继续。
    .help = 请让那个 Fonso 退休，然后重新导入这个聊天。
import_summaries_stopped = 复制这个聊天的摘要时，导入停止了。
    .help = 请重试。导入会用同一个 Fonso 从停下的地方接着进行。
import_undo_history_stopped = 复制这个聊天的撤销历史记录时，导入停止了。
    .help = 请重试。导入会用同一个 Fonso 从停下的地方接着进行。
import_waits_for_main_fonso = 这个聊天正在等待负责该项目的 Fonso，而这个 Fonso 的导入已停止。
    .help = 请先重试这个 Fonso 的导入。
internal_fault = “{ -agent-coordination }”内部出了错，目前有些事情做不了。
    .help = 请重新启动“{ -agent-coordination }”。
item_not_available = { $computer ->
        [here] 目前这台电脑上没有任何部分提供它。
        [unnamed] 目前那台电脑上没有任何部分提供它。
       *[other] 目前 { $computer } 上没有任何部分提供它。
    }
meeting_not_started = 这场会议还没有开始。
    .help = 到场的成员足够多时，会议会自动开始。
messages_waiting = 发给你的 Fonso 的重要消息等待时间比平时长。这些消息会保留。
model_not_offered = { $computer ->
        [here] { $model } 在这里不可用。
        [unnamed] { $model } 在那台电脑上不可用。
       *[other] { $model } 在 { $computer } 上不可用。
    }
    .help = 请选择另一个模型。
move_part_missing = { $problem ->
        [switched_off] 在这个 Fonso 要迁移到的电脑上，“{ $module }”已关闭，而这个 Fonso 需要它。
        [too_old] 在这个 Fonso 要迁移到的电脑上，“{ $module }”版本太旧，而这个 Fonso 需要它。
        [not_running] 在这个 Fonso 要迁移到的电脑上，“{ $module }”没有运行，而这个 Fonso 需要它。
        [not_installed] 在这个 Fonso 要迁移到的电脑上，“{ $module }”没有安装，而这个 Fonso 需要它。
       *[other] 在这个 Fonso 要迁移到的电脑上，“{ $module }”无法使用，而这个 Fonso 需要它。
    }
    .help = { $problem ->
        [switched_off] 请在那台电脑上开启它，然后重新迁移这个 Fonso。
        [too_old] 请在那台电脑上更新它，然后重新迁移这个 Fonso。
        [not_running] 请在那台电脑上启动它，然后重新迁移这个 Fonso。
        [not_installed] 请在那台电脑上安装它，然后重新迁移这个 Fonso。
       *[other] 请在那台电脑上检查它，然后重新迁移这个 Fonso。
    }
needed_by_persona = 这个 Fonso 的角色设定需要它，因此它保持开启。
no_account_usable = 没有账户可用于这个任务的模型。
    .help = 请检查你的登录。
no_model_available = 当时没有模型可用于这个任务。
    .help = 请让给出这个任务的 Fonso 过一段时间重新开始它。
no_model_fits = 你允许的模型都无法完成这个任务。
    .help = 请允许更多模型，或登录另一个账户。
no_model_free = 能完成这个任务的模型目前都在忙，或限额已用完。
    .help = 请让给出这个任务的 Fonso 过一段时间重新开始它。
no_program_fits = { $computer ->
        [here] 这台电脑上没有程序能运行这个任务。
        [unnamed] 那台电脑上没有程序能运行这个任务。
       *[other] { $computer } 上没有程序能运行这个任务。
    }
    .help = 请检查“{ -model-runner }”是否正在运行，或安装另一个智能体程序。
no_program_for_messages = 发给某个 Fonso 的消息未能送达，因为没有程序来接收它们。这些消息会保留，一有程序可用就会送出。
older_messages_cannot_move_now = { $fonso ->
        [unnamed] 这个 Fonso 的聊天目前无法换到另一个程序。
       *[other] { $fonso } 的聊天目前无法换到另一个程序。
    }
    .help = 请稍后重试。
older_messages_damaged = { $fonso ->
        [unnamed] 这个 Fonso 的一部分旧消息缺失或损坏，因此聊天无法换到另一个程序。这个 Fonso 仍在当前程序中工作。
       *[other] { $fonso } 的一部分旧消息缺失或损坏，因此聊天无法换到另一个程序。{ $fonso } 仍在当前程序中工作。
    }
older_messages_need_summary = { $fonso ->
        [unnamed] 这个 Fonso 的一部分旧消息要等到聊天记录有了新的摘要，才能带到另一个程序。
       *[other] { $fonso } 的一部分旧消息要等到聊天记录有了新的摘要，才能带到另一个程序。
    }
    .help = 系统会自动生成摘要。请稍后重试。
older_messages_need_update = { $fonso ->
        [unnamed] 这个 Fonso 的旧消息目前还不能带到另一个程序。
       *[other] { $fonso } 的旧消息目前还不能带到另一个程序。
    }
    .help = 请更新 { -cortexkit }，然后重试。
older_messages_not_readable_there = { $fonso ->
        [unnamed] { $program } 读不了这个 Fonso 的旧消息，因此旧消息在那里会缺失。
       *[other] { $program } 读不了 { $fonso } 的旧消息，因此旧消息在那里会缺失。
    }
    .help = 请选择另一个程序。
older_messages_not_ready = { $fonso ->
        [unnamed] 这个 Fonso 的旧消息本来会留在原处，因此没有开始更换程序。
       *[other] { $fonso } 的旧消息本来会留在原处，因此没有开始更换程序。
    }
    .help = 请稍后重试。
only_from_your_apps = 只有你本人才能做这件事，而且要在你自己已登录的应用中进行。
other_computers_too_old = 你的电脑还不是都能做到这一点。
    .help = 请在其他电脑上更新 { -cortexkit }。
own_store_damaged = “{ -agent-coordination }”的数据库已损坏，因此它只读取，不做任何更改。
    .help = 请让 { -cortexkit } 自行检查，看看哪里出了问题。
own_store_in_use = “{ -agent-coordination }”正在等待另一个程序释放它的数据库。通常用不了一分钟。
own_store_unreadable = “{ -agent-coordination }”未能读取自己的数据库。
    .help = 请检查磁盘是否正常，以及是否还有空间。
permission_answers_slow = 你对权限问题的回答正在处理，但比平时慢。这些回答都没有丢失。
persona_base_not_possible = 你自己的角色设定不能以它为基础。
    .help = 请选择另一个作为基础。
persona_edited_meanwhile = 你打开之后，这个角色设定又有了更改。
    .help = 请打开最新版本，然后再更改。
persona_in_move = { $fonsos ->
        [missing] 使用这个角色设定的 Fonso 正在迁移到另一台电脑。
       *[other] 使用这个角色设定的以下 Fonso 正在迁移到另一台电脑：{ $fonsos }。
    }
    .help = 请在迁移完成后重试。
persona_in_use = { $fonsos ->
        [missing] 这个角色设定仍在使用中。
       *[other] 以下 Fonso 仍在使用这个角色设定：{ $fonsos }。
    }
    .help = { $fonsos ->
        [missing] 请先在使用它的地方选择另一个角色设定。
       *[other] 请先让 Fonso 换用另一个角色设定。
    }
persona_name_taken = 你已经有一个同名的角色设定。
    .help = 请选择另一个名称。
persona_needed_for_sessions = 快速聊天使用这个角色设定，如果做这项更改，将无法开始新的快速聊天。
    .help = 请先为快速聊天选择另一个角色设定。
persona_not_installed = { $computer ->
        [here] 这台电脑上没有安装这个角色设定。
        [unnamed] 那台电脑上没有安装这个角色设定。
       *[other] { $computer } 上没有安装这个角色设定。
    }
    .help = 请安装它，或选择另一个。
persona_not_taken_yet = 新的角色设定已保存，但聊天还没有使用它。
    .help = 请再选择一次以重试。
persona_only_for_fonsos = 这个角色设定只适用于 Fonso，不适用于快速聊天。
    .help = 请选择另一个角色设定。
persona_option_fixed = 在你自己的角色设定中，这个选项不能更改。
persona_option_taken = 作为基础的角色设定中已有一个同名选项。
    .help = 请给你的选项换个名称。
persona_part_missing = { $computer ->
        [here] 这个角色设定需要的某个东西在这台电脑上不可用。
        [unnamed] 这个角色设定需要的某个东西在那台电脑上不可用。
       *[other] 这个角色设定需要的某个东西在 { $computer } 上不可用。
    }
    .help = 请选择另一个角色设定，或安装缺少的内容。
persona_text_has_errors = 这个角色设定的指令中有错误。
    .help = 请更正错误，然后重新保存。
persona_too_many_layers = 这个角色设定叠加在太多其他角色设定之上。
    .help = 请选择一个更接近最初版本的作为基础。
plan_being_reviewed = 这项计划正在重新审阅。
    .help = 请等新版本出来后再回答。
plugins_unread = 未能检查这个 Fonso 的插件。
    .help = 请重试。
program_already_used = { $fonso ->
        [unnamed] 这个 Fonso 已经在 { $program } 中运行。
       *[other] { $fonso } 已经在 { $program } 中运行。
    }
program_cannot_host = { $program } 无法运行这个 Fonso 的聊天。
    .help = 请选择另一个程序。
program_change_gone = 这次更换已不存在。
program_change_needs_part = { $module ->
        [missing] { -cortexkit } 的某个部分没有运行，因此无法开始更换程序。
       *[other] “{ $module }”没有运行，因此无法开始更换程序。
    }
    .help = { $module ->
        [missing] 请等所有部分都运行后重试。
       *[other] 请等“{ $module }”运行后重试。
    }
program_change_past_stop = 现在停止这次更换已经太晚了。它要么完成，要么 Fonso 会自动回到原来的程序。
program_change_running = { $fonso ->
        [unnamed] 这个 Fonso 已经在更换程序。
       *[other] { $fonso } 已经在更换程序。
    }
program_change_unchecked = { $fonso ->
        [unnamed] 未能检查这个 Fonso 的记忆能否一起带过去。
       *[other] 未能检查 { $fonso } 的记忆能否一起带过去。
    }
    .help = 请稍后重试。
program_keeps_model = 运行这个聊天的程序无法更换正在进行的聊天的模型。
    .help = 请安装更新，或用另一个模型开始新聊天。
program_not_ready = { $program } 目前无法开始聊天。
    .help = 请稍后重试，或选择另一个程序。
project_folder_changing = 这个项目的文件夹正在移动，因此目前不会在其中开始新的工作。
    .help = 请稍后重试。
project_folder_not_here = { $folder ->
        [missing] { $computer ->
                [here] 这个项目的文件夹不在这台电脑上。
                [unnamed] 这个项目的文件夹不在那台电脑上。
               *[other] 这个项目的文件夹不在 { $computer } 上。
            }
       *[other] { $computer ->
                [here] 这个项目的文件夹 { $folder } 不在这台电脑上。
                [unnamed] 这个项目的文件夹 { $folder } 不在那台电脑上。
               *[other] 这个项目的文件夹 { $folder } 不在 { $computer } 上。
            }
    }
    .help = { $computer ->
        [here] 请选择这台电脑上的文件夹，或选择另一台电脑。
        [unnamed] 请选择那台电脑上的文件夹，或选择另一台电脑。
       *[other] 请选择 { $computer } 上的文件夹，或选择另一台电脑。
    }
project_gets_fonso = 其中一个项目已经在准备一个 Fonso。
    .help = 请等它准备好后重试。
project_has_fonso = { $fonso ->
        [missing] 这个项目已经有负责人。
        [unnamed] 这个项目已经有负责人。
       *[other] 这个项目已经有负责人：{ $fonso }。
    }
    .help = { $fonso ->
        [missing] 聘用新的 Fonso 时，请让它向项目负责人汇报。
        [unnamed] 聘用新的 Fonso 时，请让它向项目负责人汇报。
       *[other] 聘用新的 Fonso 时，请让它向 { $fonso } 汇报。
    }
project_has_unfinished_hire = { $fonso ->
        [unnamed] 这个项目有一项未完成的聘用：一个 Fonso。
       *[other] 这个项目有一项未完成的聘用： { $fonso }。
    }
    .help = { $fonso ->
        [unnamed] 请让那个 Fonso 退休，然后重新聘用。
       *[other] 请让 { $fonso } 退休，然后重新聘用。
    }
project_unknown_here = { $computer ->
        [here] 这台电脑上没有这个项目的记录。
        [unnamed] 那台电脑上没有这个项目的记录。
       *[other] { $computer } 上没有这个项目的记录。
    }
    .help = 如果你刚刚创建了它，请稍后重试。
project_without_folder = 这个项目或工作区还没有文件夹。
    .help = 请先为它选择一个文件夹。
project_without_fonso = 这个项目还没有负责人，新的 Fonso 没有可以汇报的对象。
    .help = 请先聘用项目负责人。
projects_unreadable = 目前无法读取你的项目，因此没有开始任何工作。
    .help = 请稍后重试。
purpose_missing = 请说明这个 Fonso 负责什么。
purpose_too_long = { $most ->
        [missing] 你写的这个 Fonso 的职责太长。
       *[other] 你写的这个 Fonso 的职责太长。最多可以写 { $most } 个字符。
    }
question_answered = 这个问题已经有回答了。
question_changed = 你回答的时候，这个问题有了变化。
    .help = 请重新看一遍，再回答。
question_closed = 这个问题已经关闭。
question_gone = 这个问题已不存在。
question_not_saved = 未能保存。
    .help = 请重试。
question_not_yours = 这个问题不是问你的。
question_waits_for_fonso = { $fonso ->
        [missing] 这个问题是问另一个 Fonso 的。
        [unnamed] 这个问题是问另一个 Fonso 的。
       *[other] 这个问题是问 { $fonso } 的。
    }
    .help = { $fonso ->
        [missing] 那个 Fonso 可以回答，也可以把问题转给你。
        [unnamed] 那个 Fonso 可以回答，也可以把问题转给你。
       *[other] { $fonso } 可以回答，也可以把问题转给你。
    }
reason_missing = 请说明为什么不修正。
records_not_readable_now = “{ -agent-coordination }”目前无法访问自己的记录。
    .help = 请稍后重试。
records_skipped = “{ -agent-coordination }”跳过了一些无法读取的消息。
release_details_wrong = 这次发布的信息中有一项无法使用。
    .help = 请检查这些信息，然后重试。
release_has_local_skills = 这个角色设定使用了只有这台电脑上才有的技能文件夹，因此无法发布。
    .help = 请先发布这些技能，或将它们从角色设定中移除。

release_needs_catalog_base = 这个角色设定无法发布，因为它所基于的角色设定不在目录中。
    .help = 请先选择目录中的角色设定作为基础。
release_not_written = 未能写入这次发布的文件夹。
    .help = 请检查可用空间是否足够，然后重试。
release_running = 这次发布已经在准备中。
    .help = 请等它完成。
release_version_taken = 这个版本已经发布过了。
    .help = 请选择更高的版本号。
release_without_changes = 自上次发布以来，这个角色设定没有任何变化。
reports_in_a_circle = 这样一来，这些 Fonso 会互相汇报。
    .help = 请选择另一个汇报对象。
reports_to_needs_update = 要让一个 Fonso 向另一个 Fonso 汇报，需要较新版本的 { -cortexkit }。
    .help = 请更新 { -cortexkit }，或在聘用时不选汇报对象。
reports_to_not_possible = 你选择的 Fonso 不能作为汇报对象。
    .help = 请选择同一工作区中的另一个 Fonso。
request_slow = 发给“{ -agent-coordination }”的一项请求耗时比平时长得多。
restore_cut_off = 恢复过程中途停止了，因此你的 Fonso 还没有回来。
    .help = { $computer ->
        [here] 请撤销这次恢复，然后重新开始。这台电脑上原有的数据仍然还在。
        [unnamed] 请撤销这次恢复，然后重新开始。那台电脑上原有的数据仍然还在。
       *[other] 请撤销这次恢复，然后重新开始。{ $computer } 上原有的数据仍然还在。
    }
fonso_not_made_here = { $fonsos ->
        [missing] { $computer ->
                [here] 有一个 Fonso 现在在这台电脑上，如果恢复这个备份，它会丢失较新的数据，因此未作任何更改。
                [unnamed] 有一个 Fonso 现在在那台电脑上，如果恢复这个备份，它会丢失较新的数据，因此未作任何更改。
               *[other] 有一个 Fonso 现在在 { $computer } 上，如果恢复这个备份，它会丢失较新的数据，因此未作任何更改。
            }
       *[other] { $computer ->
                [here] 以下 Fonso 现在在这台电脑上，如果恢复这个备份，会丢失较新的数据，因此未作任何更改：{ $fonsos }。
                [unnamed] 以下 Fonso 现在在那台电脑上，如果恢复这个备份，会丢失较新的数据，因此未作任何更改：{ $fonsos }。
               *[other] 以下 Fonso 现在在 { $computer } 上，如果恢复这个备份，会丢失较新的数据，因此未作任何更改：{ $fonsos }。
            }
    }
    .help = { $fonsos ->
        [missing] 请在另一台电脑上恢复这个备份，或先把这个 Fonso 迁移到另一台电脑。
       *[other] 请在另一台电脑上恢复这个备份，或先把这些 Fonso 迁移到另一台电脑。
    }
review_gone = 这次审阅已不存在。
review_note_too_long = 这条批注太长。
    .help = 请缩短它，或分成两条写。
room_being_created = 这个聊天室仍在创建中。
    .help = 请稍后重试。
room_being_repaired = 这个聊天室已经在修复中。
    .help = 完成后你会收到提示。
room_busy = 这个聊天室现在很忙。
    .help = 请稍后重试。
room_by_invitation = 只有受到邀请才能进入这个聊天室。
    .help = 请让已在聊天室中的成员邀请你。
room_cannot_be_repaired = 无法安全地修复这个聊天室。
    .help = 请创建一个新的聊天室来继续。
room_change_unsaved = 无法确定对聊天室的这项更改是否已保存。
    .help = 重试之前，请先查看聊天室。
room_closed = 这个聊天室已关闭。
    .help = 请创建一个新的聊天室来继续。
room_damaged = 这个聊天室已损坏。
    .help = 请修复它，然后重试。
room_entered_already = 你已经在这个聊天室中。
room_fonso_already_in = { $fonso ->
        [missing] 这个 Fonso 已经在这个聊天室中。
        [unnamed] 这个 Fonso 已经在这个聊天室中。
       *[other] { $fonso } 已经在这个聊天室中。
    }
room_fonso_has_no_chat = { $fonso ->
        [missing] 这个 Fonso 没有正在运行的聊天。
        [unnamed] 这个 Fonso 没有正在运行的聊天。
       *[other] { $fonso } 没有正在运行的聊天。
    }
    .help = 请启动聊天，然后重新邀请这个 Fonso。
room_fonso_not_in = { $fonso ->
        [missing] 这个 Fonso 已不在这个聊天室中。
        [unnamed] 这个 Fonso 已不在这个聊天室中。
       *[other] { $fonso } 已不在这个聊天室中。
    }
room_fonso_place_unknown = { $fonso ->
        [missing] 目前连接不上这个 Fonso。
        [unnamed] 目前连接不上这个 Fonso。
       *[other] 目前连接不上 { $fonso }。
    }
    .help = 请一分钟后重试。
room_gone = 这个聊天室已不存在。
room_member_stays = { $who ->
        [you] 你不能把自己移出聊天室。请改为离开聊天室。
        [person] 只能把 Fonso 移出聊天室。
       *[other] 主持聊天室的 Fonso 不能被移出聊天室。
    }
room_members_only_here = 你只能更改自己参加的会议的成员。
    .help = 请先加入会议。
room_messages_stuck = 聊天室中的消息目前无法送达你的 Fonso。这些消息会保留。
room_not_damaged = 这个聊天室没有损坏，因此不需要修复。
room_not_member = 你不在这个聊天室中。
room_only_on_this_computer = { $computer ->
        [here] { $fonso ->
                [missing] 这个聊天室只在这台电脑上，而这个 Fonso 在另一台电脑上。
                [unnamed] 这个聊天室只在这台电脑上，而这个 Fonso 在另一台电脑上。
               *[other] 这个聊天室只在这台电脑上，而 { $fonso } 在另一台电脑上。
            }
        [unnamed] { $fonso ->
                [missing] 这个聊天室只在那台电脑上，而这个 Fonso 在另一台电脑上。
                [unnamed] 这个聊天室只在那台电脑上，而这个 Fonso 在另一台电脑上。
               *[other] 这个聊天室只在那台电脑上，而 { $fonso } 在另一台电脑上。
            }
       *[other] { $fonso ->
                [missing] 这个聊天室只在 { $computer } 上，而这个 Fonso 在另一台电脑上。
                [unnamed] 这个聊天室只在 { $computer } 上，而这个 Fonso 在另一台电脑上。
               *[other] 这个聊天室只在 { $computer } 上，而 { $fonso } 在另一台电脑上。
            }
    }
    .help = 请为双方创建一个新的聊天室。
room_post_too_long = 这条消息太长。
    .help = 请缩短它，或把文字作为文件附上。
room_posts_too_fast = 短时间内消息太多。
    .help = 请稍后重试。
room_repair_unsaved = 修复未能开始，没有任何变化。
    .help = 请重试。
room_summary_too_long = 摘要太长。
    .help = 请缩短它，然后重新关闭聊天室。
room_title_missing = 聊天室需要一个标题。
room_title_too_long = 聊天室的标题最多可以有 { $most } 个字符。
rooms_not_connected = 你的电脑之间没有连接，因此目前无法创建聊天室。
    .help = 请稍后重试。
service_reconnecting = { -cortexkit } 已更新，“{ -agent-coordination }”正在重新连接。这可能需要一点时间。
session_cannot_go_on = 这个快速聊天无法继续，因为它的角色设定文件已经不在了。
    .help = 请开始一个新的快速聊天。
session_deleted_later = 运行这个聊天的程序一有回应，聊天就会被删除。
    .help = 你不需要再次删除。
session_gone = 这个快速聊天已不存在。
session_starts_with_text = 快速聊天的第一条消息必须是文字。
    .help = 请在下一条消息中发送文件。
settings_changed_meanwhile = 你打开这些设置之后，它们有了变化。
    .help = 请重新查看，然后再更改。
shared_rooms_unreachable = 共享聊天室目前连接不上你的其他电脑。消息会等到连接恢复。
skill_unreadable = 目前无法读取这项技能。
    .help = 请重试。
spending_not_checked = { -cortexkit } 目前无法检查你的支出限额，因此没有启动任何内容。
    .help = 请过几分钟再试。
spending_unsettled = “{ -spending-tracker }”还在统计你到目前为止的支出，因此没有启动任何内容。
    .help = 请过一分钟再试。
starts_failed = “{ -agent-coordination }”多次未能正常启动，因此它只读取，不做任何更改。
    .help = 请安装更新的版本，或让 { -cortexkit } 自行检查。
switch_check_stalled = 对这个 Fonso 的记忆的检查一小时内没有完成，因此没有任何变化。
    .help = 请过一段时间再试。
switch_not_enough_space = { $needed ->
        [missing] { $computer ->
            [here] 这台电脑没有足够的可用磁盘空间来更换程序。没有移动任何内容。
            [unnamed] 那台电脑没有足够的可用磁盘空间来更换程序。没有移动任何内容。
           *[other] { $computer } 没有足够的可用磁盘空间来更换程序。没有移动任何内容。
        }
       *[other] { $free ->
            [missing] { $computer ->
                [here] 这台电脑没有足够的可用磁盘空间来更换程序。没有移动任何内容。
                [unnamed] 那台电脑没有足够的可用磁盘空间来更换程序。没有移动任何内容。
               *[other] { $computer } 没有足够的可用磁盘空间来更换程序。没有移动任何内容。
            }
           *[other] { $computer ->
                [here] 更换程序需要 { $needed } 的可用磁盘空间，而这台电脑只有 { $free }。没有移动任何内容。
                [unnamed] 更换程序需要 { $needed } 的可用磁盘空间，而那台电脑只有 { $free }。没有移动任何内容。
               *[other] 更换程序需要 { $needed } 的可用磁盘空间，而 { $computer } 只有 { $free }。没有移动任何内容。
            }
        }
    }
    .help = 请腾出一些空间，然后重试。
switch_part_not_understood = “{ $module }”的回应，当前运行的 { -cortexkit } 版本读不了。
    .help = 请更新 { -cortexkit }，然后重试。
switch_part_refused = “{ $module }”拒绝了更换程序过程中的一个步骤。
switch_part_silent = “{ $module }”十分钟没有回应，因此更换程序的过程停止了。
    .help = 请检查“{ $module }”是否正在运行，然后重试。
switch_saving_stalled = 保存这个 Fonso 的旧消息时，一小时没有进展，因此没有任何变化。
    .help = 请过一段时间再试。
switch_stopped = 更换程序的过程在完成之前停止了。
    .help = 请过一段时间再试。
switch_summary_spend_limit = { $resets ->
        [missing] 需要先为 Fonso 的聊天生成摘要，但已达到支出限额。没有移动任何内容。
       *[other] 需要先为 Fonso 的聊天生成摘要，但已达到支出限额。没有移动任何内容。限额将在 { $resets } 重置。
    }
    .help = 请先提高限额或等待限额重置，然后再重新发起更换。
switch_summary_stalled = 总结这个聊天时，一小时没有进展，因此没有任何变化。
    .help = 请过一段时间再试。
switch_turn_paused = 这个 Fonso 的回复还没写完，目前已暂停。
    .help = 请停止那条回复，然后重试。
switch_turn_too_long = 这个 Fonso 在 15 分钟后仍在回复，因此没有任何变化。
    .help = 请等它回复完后重试。
switch_turn_waits_for_limit = 这个 Fonso 的一条回复还没写完，正在等待账户的限额重置。
    .help = 请停止那条回复，然后重试。
switch_turn_waits_for_sign_in = 这个 Fonso 的一条回复还没写完，正在等待你重新登录。
    .help = 请重新登录，或停止那条回复。然后重试。
switch_turn_waits_for_spending = 这个 Fonso 的一条回复还没写完，正在等待你对支出限额作出决定。
    .help = 请作出决定，或停止那条回复。然后重试。
task_cost_declined = 你没有批准下一步的开支，因此任务已停止。
task_goes_on_without_extra_cost = 已达到支出限额，任务正在使用不产生额外费用的模型继续执行。你无需采取任何操作。
task_waits_for_model = { $waits_for ->
    [missing] 任务正在等待模型。
    [paid_choice] 任务正在等你决定是否允许使用按次收费的密钥。
    [concurrency_full] 该模型同时执行的任务数已达到账户上限，因此这项任务正在等待。
    [routing_outage] “{ -ai-model-routing }”没有响应，因此任务正在等待。
   *[other] 任务正在等待模型。
}

work_waits_for_paid_choice = 有工作正在等你决定是否允许使用按次收费的密钥。
work_waits_for_paid_choice_more = 能完成这项工作的唯一模型需要使用一把按次收费的密钥。请在“登录与密钥”页面决定是否允许 Fonso 使用这把密钥。未经你同意，这项工作将继续等待。

task_account_used_up = 这个任务所用账户的限额已用完。
    .help = 限额重置后，或换用另一个模型，它就可以接着进行。
task_changed_at_start = 为这个任务选择模型时，任务被更改了，因此没有开始。
    .help = 请让给出这个任务的 Fonso 重新开始它。
task_cost_changed = 这个任务可能的费用在批准之后有了变化，因此任务在下一步之前停止了。
    .help = 请让给出这个任务的 Fonso 重新开始它。届时会重新检查费用。
task_ended_without_result = 这个任务因出错而结束，没有交付任何结果。
task_failed = 这个任务因出错而结束。
task_files_not_copied = 这个任务的文件未能复制。
task_folder_failed = 未能为这个任务准备项目的副本。
task_folder_unsaved = 一个已完成任务的文件夹未能保存。它仍留在原处。
    .help = 请检查磁盘是否还有空间。
task_never_answered = 这个任务已开始，但一直没有回应。
    .help = 请让给出这个任务的 Fonso 重新开始它。
task_never_started = 这个任务的指令没有送达，因此它一直没有开始。
    .help = 请让给出这个任务的 Fonso 重新开始它。
task_next_message_lost = 这个任务的后续指令没有送达，因此它没有继续。
    .help = 请让给出这个任务的 Fonso 重新开始它。它会接着做已保存的工作。
task_program_too_old = 运行这个任务的程序做不到任务需要的事情。
    .help = 请更新 { -cortexkit }，然后让给出这个任务的 Fonso 重新开始任务。
task_program_unreachable = 连接不上运行这个任务的程序。
    .help = 请检查程序是否正在运行，然后让给出这个任务的 Fonso 重新开始任务。
task_refused_by_program = 运行这个任务的程序拒绝了它。
task_refused_by_provider = { $company ->
        [missing] 这个模型的规则阻止了这个任务。
       *[other] { $company } 的规则阻止了这个任务。
    }
    .help = 请换一种说法，或换用另一个模型。
task_run_failed = 模型处理这个任务时出错并停止了。
task_stayed_paused = 这个任务暂停之后没有再继续。
    .help = 请让给出这个任务的 Fonso 重新开始它。
task_stopped_from_outside = 停止这个任务的不是它的 Fonso，而是其他原因，例如重新启动。
    .help = 请让给出这个任务的 Fonso 重新开始它。
task_went_on_elsewhere = 这个任务所用账户的限额已用完，因此工作换用另一个模型接着进行。
time_already_over = 这个时间已经过去了。
    .help = 请选择更晚的时间。
too_many_chats = 一次最多可以导入 { $most } 个聊天。
    .help = 请分成小批导入。
too_many_skills_at_hand = 一个 Fonso 最多可以固定 { $most } 项技能。
    .help = 请让其中一些改为需要时再搜索。
tools_with_same_name = { $tool ->
        [missing] 有两个工具同名，因此不能同时开启。
       *[other] 有两个工具都叫 { $tool }，因此不能同时开启。
    }
    .help = 请关闭其中一个。
turn_failed = 上一条回复因出错而结束。
    .help = 请再写一条消息来继续。
turn_running = 正在生成回复。
    .help = 请等回复结束后重试。
updates_waiting = “{ -agent-coordination }”的更新传得很慢，因此应用和你的其他电脑在一段时间内显示的内容可能不是最新的。
upload_damaged = 这个文件没有完整送达。
    .help = 请重新附上。
upload_gone = 这个文件已经不在了。
    .help = 请重新附上。
wake_fonsos = { $count ->
        [1] 恢复之后，有 1 个 Fonso 处于休眠中，这样它就不会直接接着做旧的工作。
       *[other] 恢复之后，有 { $count } 个 Fonso 处于休眠中，这样它们就不会直接接着做旧的工作。
    }
    .help = 想让哪个 Fonso 重新工作，就请唤醒它。
wakeups_stuck = 自动化目前无法唤醒你的 Fonso。唤醒请求会保留。
work_records_differ = “{ -agent-coordination }”中有关进行中工作的记录与已保存的内容不一致。
work_running = { $count ->
        [0] 这个文件夹中仍有任务正在进行。
       *[other] 这个文件夹中仍有 { $count } 个任务正在进行。
    }
    .help = 请等工作完成后重试。
worker_ended = 这个任务已经结束。
worker_gone = { $computer ->
        [here] 这个任务已不在这台电脑上。
        [unnamed] 这个任务已不在那台电脑上。
       *[other] 这个任务已不在 { $computer } 上。
    }
worker_part_of_plan = 这个任务是一项更大计划中的一步。
    .help = { $fonso ->
        [missing] 给出这个任务的 Fonso 可以暂停或停止整个计划。
        [unnamed] 给出这个任务的 Fonso 可以暂停或停止整个计划。
       *[other] { $fonso } 可以暂停或停止整个计划。
    }
worker_waits_for_fonso = { $fonso ->
        [missing] 只有给出这个任务的 Fonso 才能重新开始它。
        [unnamed] 只有给出这个任务的 Fonso 才能重新开始它。
       *[other] 只有 { $fonso } 才能重新开始这个任务。
    }
    .help = 请在聊天中向 Fonso 提出。
worker_without_pause = 这种任务无法暂停。
    .help = 请让它完成，或将它停止。
allow = 允许
allow_module = 要允许“{ $module }”访问你在 { $on } 上的聊天吗？
allow_module_more = 要允许“{ $module }”对你在 { $on } 上的聊天执行更多操作吗？
change_given_up = { $fonso } 继续使用 { $from }
change_not_possible = 已放弃从 { $from } 更换到 { $to }。{ $why ->
        [unknown_chat] “{ -context-and-memory-manager }”不认识这个 Fonso 的聊天，因此无法带上它的记忆。
        [memory_moving] 这个 Fonso 的记忆已经在迁移中。
        [memory_moved] 这个 Fonso 的记忆已经迁移到别处。
        [busy] 这个 Fonso 的聊天当时正忙于另一项工作。请过一段时间再试。
        [needs_an_answer] 这个 Fonso 要先在聊天中回复一次，才能带上它的记忆。请给它发一条消息，然后重试。
        [memory_behind] 这个 Fonso 最新的消息还没有进入它的记忆。请过几分钟再试。
        [summaries_off] 这个 Fonso 的聊天关闭了摘要，因此无法带上它的记忆。
        [other_change_open] 这个 Fonso 的聊天已有另一项更改尚未完成。
        [no_cut] 目前无法安全地拆分这个 Fonso 的历史记录。请等它下一次回复后重试。
        [no_history] 这个 Fonso 的聊天还没有历史记录，因此没有内容可带。
        [memory_not_ready] 这个 Fonso 的记忆在 15 分钟内没有准备好。请过一段时间再试。
        [memory_refused] “{ -context-and-memory-manager }”在这个 Fonso 的记忆中发现了目前还不能带走的内容。
        [older_messages_differ] 这个 Fonso 的旧消息列表与上次更换时的不一致。在更新之前，重试没有用。
        [older_messages_not_saved] { $from } 还不能为 { $to } 保存这个 Fonso 的旧消息。
        [older_messages_not_read] { $to } 还不能读取这个 Fonso 的旧消息。请更新 { -cortexkit }，然后重试。
        [not_enough_space] { $computer ->
            [here] 这台电脑没有足够的可用磁盘空间。请腾出一些空间，然后重试。
            [unnamed] 你的一台电脑没有足够的可用磁盘空间。请腾出一些空间，然后重试。
           *[other] { $computer } 没有足够的可用磁盘空间。请腾出一些空间，然后重试。
        }
        [memory_left_behind] { $to } 没有收到这个 Fonso 的记忆。请重试。如果又停在这里，{ $from } 需要更新。
        [spending_limit] 需要先为 Fonso 的聊天生成摘要，但已达到支出限额。请提高限额，或在限额重置后重试。
       *[other] 没有迁移任何内容。这个 Fonso 的页面上有更多说明。
    }
change_part_failed = { $how ->
        [refused] “{ $module }”拒绝了更换到 { $to } 过程中的一个步骤，因此没有迁移任何内容。
        [silent] “{ $module }”十分钟没有回应，因此放弃了更换到 { $to }，没有迁移任何内容。
       *[not_understood] “{ $module }”的回应，当前运行的 { -cortexkit } 版本读不了，因此放弃了更换到 { $to }，没有迁移任何内容。
    }
change_stalled = { $step ->
        [summary] 总结历史记录时，一小时没有进展，因此放弃了更换到 { $to }。
        [check] 对记忆的检查一小时内没有完成，因此放弃了更换到 { $to }。
       *[saving] 保存旧消息时，一小时没有进展，因此放弃了更换到 { $to }。
    }请过一段时间再试。
change_stuck = { $fonso } 更换到 { $to } 时中途停止了
change_stuck_more = 在更换完成之前，消息会一直等待。请打开 { $fonso } 的页面查看停止的原因，并在那里重试。
change_turn_paused = { $why ->
        [limit] 有一条没写完的回复正在等待账户的限额重置，而更换程序只能在回复结束后开始。请停止那条回复，然后重试。
        [spending] 有一条没写完的回复正在等待你对支出限额作出决定，而更换程序只能在回复结束后开始。请作出决定，或停止那条回复，然后重试。
        [sign_in] 有一条没写完的回复正在等待你重新登录，而更换程序只能在回复结束后开始。请重新登录，或停止那条回复，然后重试。
       *[other] 有一条回复已暂停，而更换程序只能在回复结束后开始。请停止那条回复，然后重试。
    }
change_turn_too_long = 15 分钟后仍在回复，因此放弃了更换到 { $to }。请等回复结束后重试。
change_waits = { $to } 还没有为 { $fonso } 准备好
change_waits_more = 聊天已保存。{ $to } 一有回应，更换就会自动继续。你不需要做任何事。
chat_module_gone = { $how ->
        [removed] { $computer ->
            [here] “{ $module }”已从这台电脑上移除
            [unnamed] “{ $module }”已从那台电脑上移除
           *[other] “{ $module }”已从 { $computer } 上移除
        }
       *[stopped] { $computer ->
            [here] “{ $module }”已在这台电脑上关闭
            [unnamed] “{ $module }”已在那台电脑上关闭
           *[other] “{ $module }”已在 { $computer } 上关闭
        }
    }
chat_module_gone_more = 你的聊天会继续，但不再使用这个程序。原本由它检查或更改的内容，现在会原样发给模型。
chat_module_gone_needed = { $how ->
        [removed] { $computer ->
            [here] “{ $module }”已从这台电脑上移除
            [unnamed] “{ $module }”已从那台电脑上移除
           *[other] “{ $module }”已从 { $computer } 上移除
        }
       *[stopped] { $computer ->
            [here] “{ $module }”已在这台电脑上关闭
            [unnamed] “{ $module }”已在那台电脑上关闭
           *[other] “{ $module }”已在 { $computer } 上关闭
        }
    }
chat_module_gone_needed_more = { $fonsos ->
        [missing] 有一个 Fonso 需要这个程序，在程序恢复之前，无法使用由它检查的工具。
        [1] { $fonsos } 需要这个程序，在程序恢复之前，无法使用由它检查的工具。
       *[other] 以下 Fonso 需要这个程序，在程序恢复之前，无法使用由它检查的工具：{ $fonsos }。
    }你的其他聊天会在没有这个程序的情况下继续。
do_not_allow = 不允许
fonso_admission_wait_notice = { $computer ->
        [here] 以下 Fonso 目前无法在这台电脑上接收消息：{ $fonsos }
        [unnamed] 以下 Fonso 目前无法在你的其中一台电脑上接收消息：{ $fonsos }
       *[other] 以下 Fonso 目前无法在 { $computer } 上接收消息：{ $fonsos }
    }
fonso_admission_wait_notice_more = { $reason ->
        [computer_replaced] 该电脑已被另一台电脑取代。现在消息会在另一台电脑上得到回复。
        [residence_pending] 该电脑的数据经过复制或恢复，{ -cortexkit } 仍需确认哪些 Fonso 在其上工作。在此之前，消息会一直等待。请确保该电脑在线。如果一直这样，请检查是否有更新。
        [replacement_summary_pending] 该电脑曾被另一台电脑取代，现在已重新投入使用。{ -cortexkit } 仍在检查哪些工作被中断了，在此期间消息会等待。
        [folder_not_approved] 数据来自备份，项目文件夹在该电脑上尚未获得批准。请批准这个文件夹，或选择它现在的位置。在此之前，消息会一直等待。
        [restored_chat_pending] { -cortexkit } 正在与运行这个聊天的程序核对恢复的聊天，在此期间消息会等待。
       *[restored_chat_missing] 该电脑上没有这个聊天。没有它，谁都无法回复。请恢复包含这个聊天的备份，或招募一个新的 Fonso 来接手工作。
    }
fonso_chat_missing = 备份中没有 { $fonso } 的聊天。
fonso_chat_missing_more = 看板、任务和消息都在这里，但没有聊天就无法回复。请恢复另一个包含该聊天的备份，或者招募一个新的 Fonso 来接手工作。
fonso_chat_takes_no_changes = { $fonso } 无法再接收新的指令和工具
fonso_chat_takes_no_changes_more = CortexKit 更改了一项设置，但聊天一旦开始，这项设置就无法再更改。{ $fonso } 仍会照常工作。要让新设置生效，请为这个 Fonso 更换程序。更换后会开始新的聊天，原有的历史记录会保留。
fonso_chat_not_started = { $fonso } 的聊天没有开始
fonso_chat_not_started_more = 等待中的消息会保留。一小时内会再试一次；如果你更改模型或项目文件夹，会立即重试。
fonso_chat_refuses_messages = { $fonso } 的聊天拒收消息
fonso_chat_refuses_messages_more = { $waiting ->
        [1] 等待中的消息会保留。
       *[other] 等待中的 { $waiting } 条消息都会保留。
    }运行这个聊天的程序重新启动后，或你更改 { $fonso } 的设置后，会再次尝试发送。
fonso_files_kept = { $computer ->
        [here] { $fonso } 自己的文件仍在这台电脑上
        [unnamed] { $fonso } 自己的文件仍在一台电脑上
       *[other] { $fonso } 自己的文件仍在 { $computer } 上
    }
fonso_files_kept_more = { $fonso } 已退休，但它的文件没有删除。文件在 { $folder } 中。请复制你想保留的内容，然后就可以删除这个文件夹。
fonso_files_stayed = { $computer ->
        [here] { $fonso } 自己的文件留在了这台电脑上
        [unnamed] { $fonso } 自己的文件留在了原来的电脑上
       *[other] { $fonso } 自己的文件留在了 { $computer } 上
    }
fonso_files_stayed_more = 它们在 { $folder } 中。请把需要的文件复制到新电脑上，并在那里问 { $fonso } 它在哪个文件夹中工作。
fonso_files_left_more = 所有文件仍在 { $folder } 中。{ $count ->
        [1] 跳过的文件：{ $files }
       *[other] 跳过了 { $count } 个文件：{ $files }
    }
fonso_files_not_archived = { $how ->
        [all] 归档中没有包含 { $fonso } 自己的文件
       *[some] 归档中缺少 { $fonso } 自己的部分文件
    }
fonso_files_not_archived_more = 文件仍在 { $folder } 中。归档不会删除这些文件。
fonso_files_not_written = { $computer ->
        [here] 无法将 { $fonso } 自己的部分文件写入这台电脑
        [unnamed] 无法将 { $fonso } 自己的部分文件写入新电脑
       *[other] 无法将 { $fonso } 自己的部分文件写入 { $computer }
    }
fonso_files_not_written_more = 所有文件仍在 { $fonso } 原来所在的电脑上。{ $count ->
        [1] 跳过的文件：{ $files }
       *[other] 跳过了 { $count } 个文件：{ $files }
    }
fonso_files_stayed_some = { $computer ->
        [here] { $fonso } 自己的部分文件留在了这台电脑上
        [unnamed] { $fonso } 自己的部分文件留在了原来的电脑上
       *[other] { $fonso } 自己的部分文件留在了 { $computer } 上
    }
fonso_folder_not_approved = { $fonso } 正在等你批准它的文件夹
fonso_folder_not_approved_more = { $waiting ->
        [1] 等待中的消息会保留。
       *[other] 等待中的 { $waiting } 条消息都会保留。
    }你在项目中批准这个文件夹后，消息会立即全部送出。
fonso_gets_no_messages = { $fonso } 收不到消息
fonso_gets_no_messages_more = 运行这个聊天的程序一直拒收消息。{ $waiting ->
        [1] 等待中的消息会保留，系统会再次尝试发送。
       *[other] 等待中的 { $waiting } 条消息都会保留，系统会再次尝试发送。
    }
fonso_messages_on_hold = 发给 { $fonso } 的消息已暂缓
fonso_messages_on_hold_more = 运行这个聊天的程序拒收了这些消息，重试没有用。{ $waiting ->
        [1] 等待中的消息会保留。
       *[other] 等待中的 { $waiting } 条消息都会保留。
    }聊天重新设置后，消息会全部送出，例如在 { $fonso } 更换程序时。
fonso_needs_sign_in = { $fonso } 需要你登录
fonso_needs_sign_in_more = { $computer ->
        [here] 模型来自 { $company }，而这台电脑上没有登录 { $company }。
        [unnamed] 模型来自 { $company }，而那台电脑上没有登录 { $company }。
       *[other] 模型来自 { $company }，而 { $computer } 上没有登录 { $company }。
    }请登录，或换用另一个模型。在此之前，消息会一直等待。
fonso_needs_spending_check = { $fonso } 正在等待重新检查费用
fonso_needs_spending_check_more = 之前批准的费用范围已无法涵盖这项工作，因此没有送出任何内容。如需继续，请给 { $fonso } 发消息。届时会重新检查费用。
fonso_runs_again = { $fonso } 已恢复运行，等待中的消息正在送出
fonso_turns_fail = { $fonso } 无法回复：最近 { $count } 次回复都因出错而结束
fonso_turns_fail_more = 开始时间：{ $since }。在回复恢复正常之前，消息会一直等待。
fonso_waits_for_answer = { $fonso } 在等你回答，已等待 { $waited }
fonso_waits_for_module = { $fonso } 正在等待“{ $module }”，而你没有允许它用于这些聊天
fonso_waits_for_module_more = 请在那里允许它，或让 { $fonso } 换用另一个角色设定。
fonso_without_account = { $fonso } 无法运行，因为没有空闲的账户可用于它的模型
fonso_without_account_more = 消息会保留。一有账户空闲，或你换了另一个模型，消息就会送出。
fonsos_reported_elsewhere = { $computer ->
        [here] 这台电脑上的多个 Fonso 同时被记录为在另一台电脑上运行
        [unnamed] 一台电脑上的多个 Fonso 同时被记录为在另一台电脑上运行
       *[other] { $computer } 上的多个 Fonso 同时被记录为在另一台电脑上运行
    }
fonsos_reported_elsewhere_more = 这不是正常的迁移，因此没有结束它们的任何聊天。请在每个 Fonso 的页面上查看它在哪里运行。如果确实有 Fonso 迁移了，请在迁移完成后重新启动“{ -agent-coordination }”。
fonsos_without_chat = 以下 Fonso 无法回复，因为它们是在那之后加入的：{ $fonsos }。请让它们退休，然后重新聘用。
hire_again_approve = 角色设定要安装的内容已更改，仍要聘用 { $name } 吗？
hire_changed = 角色设定要安装的内容在你第一次批准后有变化，因此这次聘用正在等待新的批准。
hire_fonso = 要聘用名为 { $name } 的新 Fonso 吗？
hire_lives_on = 新的 Fonso 会在 { $on } 上运行，也就是提议聘用它的 Fonso 所在的电脑。
hire_model = 模型：{ $model }。
hire_persona = 角色设定：{ $persona }。
hire_program = 程序：{ $program }。
hire_purpose = 用途：
hire_starts_in = 它从文件夹 { $folder } 开始工作。
hire_tag = 标签：{ $tag }。
hire_workspace_head = 要聘用名为 { $name } 的新工作区负责人吗？
hook_answer_add = 可以读取模型的回复，并添加文字。
hook_answer_read = 可以读取模型的回复。
hook_call_ask = 可以在工具调用运行之前询问你。
hook_call_change = 可以在工具调用运行之前更改它。
hook_call_stop = 可以在工具调用开始前阻止它。
hook_message_add = 可以读取你的消息，并添加文字。
hook_message_change = 可以读取你的消息，并在模型看到之前更改它们。
hook_message_read = 可以读取你的消息。
hook_new = 新增：
hook_only_count = 仅限 { $count } 个工具。
hook_only_tools = 仅限 { $tools }。
hook_result_add = 可以读取工具返回的结果，并添加文字。
hook_result_change = 可以读取工具返回的结果，并在模型或程序看到之前更改它们。
hook_result_read = 可以读取工具返回的结果。
hook_tools = { $what ->
        [call_stop] 它可以停止的工具调用
        [call_ask] 它可以在执行前向你询问的工具调用
        [call_change] 它可以更改的工具调用
        [result_change] 它可以读取并更改结果的工具
        [result_add] 它可以读取结果并添加文字的工具
       *[result_read] 它可以读取结果的工具
    }
hook_until_removed = 这项权限适用于你在 { $on } 上的所有 Fonso，以及它们分派的工作，直到你在“权限”页面撤销为止。
hook_waits_calls = 如果这个程序没有运行，这些工具调用就不会运行。
hook_waits_messages = 如果这个程序没有运行，你的消息就无法发送。
hook_waits_results = 如果这个程序没有运行，模型就收不到这些工具返回的结果。
import_brought_nothing = { $chats ->
        [0] 你的项目的记忆和笔记未能导入
        [1] 聊天未能导入
       *[other] { $chats } 个聊天都没有导入
    }
import_brought_nothing_more = { $again ->
        [yes] 请在导入页面查看停止的原因，然后重试。
       *[no] 请在导入页面查看停止的原因。
    }
import_finished = { $computer ->
        [here] { $chats ->
            [0] 你的项目的记忆和笔记已在这里
            [1] 聊天已在这里
           *[other] { $chats } 个聊天已全部在这里
        }
        [unnamed] { $chats ->
            [0] 你的项目的记忆和笔记已导入
            [1] 聊天已导入
           *[other] { $chats } 个聊天已全部导入
        }
       *[other] { $chats ->
            [0] 你的项目的记忆和笔记已在 { $computer } 上
            [1] 聊天已在 { $computer } 上
           *[other] { $chats } 个聊天已全部在 { $computer } 上
        }
    }
import_finished_in_part = { $chats } 个聊天中，已导入 { $ready } 个
import_finished_in_part_more = { $again ->
        [yes] 请在导入页面查看其余聊天停止的原因，然后重试。
       *[no] 请在导入页面查看其余聊天停止的原因。
    }
import_finished_more = 这些项目中的每个 Fonso 都可以使用这些记忆和笔记。
import_long_chats = 较长的聊天可能需要几分钟才能显示全部消息。
import_projects_failed = { $projects ->
        [1] 有一个项目的记忆和笔记未能导入。
       *[other] 有 { $projects } 个项目的记忆和笔记未能导入。
    }
import_projects_in_part = { $projects } 个项目中，已导入 { $ready } 个项目的记忆和笔记
import_projects_missing = { $computer ->
        [here] { $chats ->
            [1] 聊天已在这里，但有些内容没有导入
           *[other] { $chats } 个聊天已全部在这里，但有些内容没有导入
        }
        [unnamed] { $chats ->
            [1] 聊天已导入，但有些内容没有导入
           *[other] { $chats } 个聊天已全部导入，但有些内容没有导入
        }
       *[other] { $chats ->
            [1] 聊天已在 { $computer } 上，但有些内容没有导入
           *[other] { $chats } 个聊天已全部在 { $computer } 上，但有些内容没有导入
        }
    }
import_see_why = { $again ->
        [yes] 请在导入页面查看原因，并在那里重试。
       *[no] 请在导入页面查看原因。
    }
install_persona = 角色设定 { $name } { $version }：
install_persona_needed = 角色设定 { $name } { $version }，另一个角色设定以它为基础：
install_role = 辅助智能体角色 { $name } { $version }：
install_skill = 技能 { $name } { $version }：
message_delivered_late = 你发给 { $fonso } 的消息其实已送达
message_delivered_late_more = { $computer ->
        [here] { $to ->
            [missing] 另一台电脑及时收到了消息，但这台电脑现在才得知。
            [unnamed] 另一台电脑及时收到了消息，但这台电脑现在才得知。
           *[other] { $to } 及时收到了消息，但这台电脑现在才得知。
        }
        [unnamed] { $to ->
            [missing] 另一台电脑及时收到了消息，但转发消息的电脑现在才得知。
            [unnamed] 另一台电脑及时收到了消息，但转发消息的电脑现在才得知。
           *[other] { $to } 及时收到了消息，但转发消息的电脑现在才得知。
        }
       *[other] { $to ->
            [missing] 另一台电脑及时收到了消息，但 { $computer } 现在才得知。
            [unnamed] 另一台电脑及时收到了消息，但 { $computer } 现在才得知。
           *[other] { $to } 及时收到了消息，但 { $computer } 现在才得知。
        }
    }请不要再次发送。
message_not_delivered = 你的消息未能送达 { $fonso }
message_not_delivered_file = { $to ->
        [missing] { $fonso } 在另一台电脑上运行，而带文件的消息还无法转发到那里。
        [unnamed] { $fonso } 在另一台电脑上运行，而带文件的消息还无法转发到那里。
       *[other] { $fonso } 在 { $to } 上运行，而带文件的消息还无法转发到那里。
    }请改为在 Alfonso 中打开与 { $fonso } 的聊天，再发送。
message_not_delivered_long = { $to ->
        [missing] { $fonso } 在另一台电脑上运行，而你的消息太长，无法转发到那里。
        [unnamed] { $fonso } 在另一台电脑上运行，而你的消息太长，无法转发到那里。
       *[other] { $fonso } 在 { $to } 上运行，而你的消息太长，无法转发到那里。
    }请把它拆开，或在 Alfonso 中打开与 { $fonso } 的聊天，再发送。
message_not_delivered_offline = { $to ->
        [missing] { $fonso } 在另一台电脑上运行，而已有 { $waited } 无法连接到那台电脑。
        [unnamed] { $fonso } 在另一台电脑上运行，而已有 { $waited } 无法连接到那台电脑。
       *[other] { $fonso } 在 { $to } 上运行，而已有 { $waited } 无法连接到那台电脑。
    }{ $to ->
        [missing] 等那台电脑开机后，请重新发送你的消息。
        [unnamed] 等那台电脑开机后，请重新发送你的消息。
       *[other] 等 { $to } 开机后，请重新发送你的消息。
    }
module = 模块
module_as_before_until_answer = 在你回答之前，“{ $module }”只会做你之前允许的事。
module_unused_until_answer = 在你回答之前，“{ $module }”不会用于任何聊天。
move_unconfirmed = { $to ->
        [missing] { $fonso } 迁移到另一台电脑的过程尚未完成
        [unnamed] { $fonso } 迁移到另一台电脑的过程尚未完成
       *[other] { $fonso } 迁移到 { $to } 的过程尚未完成
    }
move_unconfirmed_more = 这个 Fonso 已在那里运行，但那台电脑还没有确认已收到全部数据。{ $computer ->
        [here] 这里的副本会保持原样。
        [unnamed] 原来电脑上的副本会保持原样。
       *[other] { $computer } 上的副本会保持原样。
    }
program = 程序
program_takes_no_messages = 消息无法送达“{ $module }”
program_takes_no_messages_more = 以下 Fonso 已有 { $stuck } 没有收到消息：{ $fonsos }。这些消息正在等待，恢复正常后就会送达。
project_folder_gone = 部分聊天失去了所属项目的文件夹
project_folder_gone_more = 文件夹 { $folder } 已从它的项目中移除，也没有其他文件夹取代它。在那里工作的 Fonso 和快速聊天正在等待。要让它们继续，请把这个文件夹重新添加到项目中。
records_set_back = { -cortexkit } 的记录停留在较早的时间
records_set_back_more = { $from } 至 { $to } 之间的记录缺失：消息可能丢失或送达两次，已完成的工作可能显示为未完成，你回答过的问题也会重新打开。
retire_fonso = 要让聘用的 Fonso { $fonso } 退休吗？
retire_means = 退休是永久的。这个 Fonso 的聊天会被删除，它的工作会停止，它的问题会关闭，因此请先保存聊天中你还需要的内容。
room_copy_removed = { $computer ->
        [here] 聊天室“{ $room }”在这台电脑上的副本无法重建，已被移除
        [unnamed] 聊天室“{ $room }”在那台电脑上的副本无法重建，已被移除
       *[other] 聊天室“{ $room }”在 { $computer } 上的副本无法重建，已被移除
    }
room_flows_again = 消息又能正常送达了。
room_gets_nothing = { $computer ->
        [here] 聊天室“{ $room }”不再收到你其他电脑发来的消息
        [unnamed] 一台电脑上的聊天室“{ $room }”不再收到其他电脑发来的消息
       *[other] { $computer } 上的聊天室“{ $room }”不再收到你其他电脑发来的消息
    }
room_holds_posts = 聊天室“{ $room }”有消息暂缓发送
room_holds_posts_more = 十分钟以来，一直无法确定部分成员在哪台电脑上。一旦确定，消息就会送出。
room_only_here = { $computer ->
        [here] 聊天室“{ $room }”现在只在这台电脑上，历史记录完整保留
        [unnamed] 聊天室“{ $room }”现在只在一台电脑上，历史记录完整保留
       *[other] 聊天室“{ $room }”现在只在 { $computer } 上，历史记录完整保留
    }
room_only_here_more = 聊天室中的新消息不再送达你的其他电脑。
room_partly_rebuilt = { $computer ->
        [here] 聊天室“{ $room }”在这台电脑上的副本只重建了一部分
        [unnamed] 聊天室“{ $room }”在一台电脑上的副本只重建了一部分
       *[other] 聊天室“{ $room }”在 { $computer } 上的副本只重建了一部分
    }
room_partly_rebuilt_more = { $before ->
        [missing] 已恢复 { $back } 条消息。
       *[other] { $before } 条消息中已恢复 { $back } 条。
    }{ $computer ->
        [here] 其余消息在这台电脑上已无法读取。
        [unnamed] 其余消息在那台电脑上已无法读取。
       *[other] 其余消息在 { $computer } 上已无法读取。
    }
room_paused_damaged = 聊天室“{ $room }”已暂停
room_paused_damaged_more = 来自另一台电脑的一条消息已损坏，它之后的消息正在等待。
room_posts_carried = { $computer ->
        [here] 原本只在这台电脑上的消息，现在你的其他电脑上也有了。
        [unnamed] 原本只在那台电脑上的消息，现在你的其他电脑上也有了。
       *[other] 原本只在 { $computer } 上的消息，现在你的其他电脑上也有了。
    }
room_rebuilt = { $computer ->
        [here] 聊天室“{ $room }”在这台电脑上的副本已重建
        [unnamed] 聊天室“{ $room }”在那台电脑上的副本已重建
       *[other] 聊天室“{ $room }”在 { $computer } 上的副本已重建
    }
room_rebuilt_more = 你的电脑之间共享的消息都在其中。
room_still_damaged = { $computer ->
        [here] 聊天室“{ $room }”在这台电脑上的副本仍然损坏
        [unnamed] 聊天室“{ $room }”在一台电脑上的副本仍然损坏
       *[other] 聊天室“{ $room }”在 { $computer } 上的副本仍然损坏
    }
room_still_damaged_more = { $computer ->
        [here] 这里的消息没有变化。
        [unnamed] 那里的消息没有变化。
       *[other] { $computer } 上的消息没有变化。
    }
room_why = { $why ->
        [incomplete] 其他电脑上已没有重建所需的全部消息。
        [gap] 共享的历史记录有缺口，或两台电脑上同一个聊天室的版本不同。
        [unreadable] 共享历史记录中的一条消息无法打开或保存。
       *[not_received] 收到的共享历史记录不完整或无法读取。
    }
rooms_not_allowed = { $computer ->
        [here] 这台电脑没有进入共享聊天室的权限
        [unnamed] 你的一台电脑没有进入共享聊天室的权限
       *[other] { $computer } 没有进入共享聊天室的权限
    }
rooms_not_allowed_more = 它的共享聊天室收不到其他电脑发来的消息。
rooms_paused_identity = { $computer ->
        [here] 共享聊天室在这台电脑上已暂停
        [unnamed] 共享聊天室在一台电脑上已暂停
       *[other] 共享聊天室在 { $computer } 上已暂停
    }
rooms_paused_identity_more = { $computer ->
        [here] 聊天室记录的这台电脑的身份与它现在的不同。
        [unnamed] 聊天室记录的那台电脑的身份与它现在的不同。
       *[other] 聊天室记录的 { $computer } 的身份与它现在的不同。
    }
rooms_stuck = { $computer ->
        [here] 共享聊天室中的消息无法从这台电脑发出
        [unnamed] 共享聊天室中的消息无法从你的一台电脑发出
       *[other] 共享聊天室中的消息无法从 { $computer } 发出
    }
rooms_stuck_more = 下一条要发出的消息是由另一台电脑写的。
runs_scripts = 可以运行这些脚本：{ $scripts }
spend_limit_too_little_left = { $period ->
        [day] 每日支出限额为 { $limit }，剩余额度可能不够支付下一步
        [month] 每月支出限额为 { $limit }，剩余额度可能不够支付下一步
       *[other] 每个周期的支出限额为 { $limit }，剩余额度可能不够支付下一步
    }
spend_limit_too_little_left_more = { $covers ->
        [everything] 这项限额统计所有付费工作。
        [fonso] { $name ->
            [missing] 这项限额统计你的一个 Fonso 的支出。
           *[other] 这项限额统计 Fonso { $name } 的支出。
        }
        [project] { $name ->
            [missing] 这项限额统计你的一个项目的支出。
           *[other] 这项限额统计项目 { $name } 的支出。
        }
        [sign_in] { $name ->
            [missing] 这项限额统计通过你的一个登录产生的支出。
           *[other] 这项限额统计通过登录 { $name } 产生的支出。
        }
       *[other] 这项限额统计你的一部分付费工作。
    }剩余 { $left }。已使用或为进行中的工作预留 { $used }。其他工作完成后、你提高限额后，或限额重置后，工作会自动继续。重置时间：{ $resets }。
spend_limit_used_up = { $period ->
        [day] 支出限额已用完：每天 { $limit }
        [month] 支出限额已用完：每月 { $limit }
       *[other] 支出限额已用完：每个周期 { $limit }
    }
spend_limit_used_up_more = { $covers ->
        [everything] 这项限额统计所有付费工作。
        [fonso] { $name ->
            [missing] 这项限额统计你的一个 Fonso 的支出。
           *[other] 这项限额统计 Fonso { $name } 的支出。
        }
        [project] { $name ->
            [missing] 这项限额统计你的一个项目的支出。
           *[other] 这项限额统计项目 { $name } 的支出。
        }
        [sign_in] { $name ->
            [missing] 这项限额统计通过你的一个登录产生的支出。
           *[other] 这项限额统计通过登录 { $name } 产生的支出。
        }
       *[other] 这项限额统计你的一部分付费工作。
    }已使用或为进行中的工作预留 { $used }。在限额重置或你提高限额之前，付费工作会被拒绝。重置时间：{ $resets }。
turn_too_long = 上一次请求约有 { $requested } 个 token，超过了模型能接收的 { $window } 个。
turn_too_long_unknown = 上一次请求超过了模型能接收的长度。
work_stuck = { $kind ->
        [worker] { $fonso } 的一个辅助智能体卡住了
        [research] { $fonso } 的一项研究卡住了
        [review] { $fonso } 的一次多模型审阅卡住了
       *[other] { $fonso } 的一项工作卡住了
    }
work_stuck_more = 已有 { $stuck } 没有进展，{ $fonso } 在两次提醒后仍没有解决。请就此询问 { $fonso }。
work_waits_for_any_room = 工作正在等待空闲的模型
work_waits_for_any_room_more = { $count ->
        [1] 有一个任务正在等待。
       *[other] 有 { $count } 个任务正在等待。
    }开始等待的时间：{ $since }。这项工作可用的模型都在忙，或限额已用完。下次尝试：{ $next }。工作会自动继续。
work_waits_for_room = 工作正在等待 { $model } 空出来
work_waits_for_room_more = { $count ->
        [1] 有一个任务正在等待。
       *[other] 有 { $count } 个任务正在等待。
    }开始等待的时间：{ $since }。下次尝试：{ $next }。工作会自动继续。
worker_folder_not_joined = 一个编程辅助智能体的文件夹没有连接到移动后的项目
worker_folder_not_joined_more = 所有文件仍在 { $folder } 中。系统每分钟会自动重试一次。如果想自己修复，请在终端中打开项目的新文件夹，然后运行：git worktree repair
hook_removed_both = 从现在起，你的 Fonso 的工具调用在运行前不再经过它的检查，看到的消息和工具结果也不再经过它的更改。
hook_removed_changes = 从现在起，你的 Fonso 看到的消息和工具结果不再经过它的更改。
hook_removed_checks = 从现在起，你的 Fonso 的工具调用在运行前不再经过它的检查。
module_answer_faulty = “{ $module }”正在运行，但它对自己在聊天中做什么的说明有误。换一个版本可能会解决这个问题。
module_chats_go_on = 你的聊天会继续，但不使用这个程序。
module_chats_wait = 新聊天会等待，直到情况改变，或者你关闭这个程序，或在“权限”页面撤销它的权限。已经在运行的聊天会照常继续。
module_denied = 不允许“{ $module }”在你的聊天中运行。
module_denied_more = 不允许“{ $module }”在你的聊天中执行超出你之前允许范围的操作。
module_needs_newer = { $programs ->
        [broca] “{ $module }”需要“{ -model-runner }”做不到的功能。更新“{ -model-runner }”或这个程序可能会解决这个问题。
        [thalamus] “{ $module }”需要“{ -third-party-harnesses }”做不到的功能。更新“{ -third-party-harnesses }”或这个程序可能会解决这个问题。
       *[both] “{ $module }”需要“{ -model-runner }”和“{ -third-party-harnesses }”做不到的功能。更新这两者或这个程序可能会解决这个问题。
    }
module_not_answering = “{ $module }”正在运行，但上次有聊天询问它做什么时，它没有回答。
module_not_supported = { $programs ->
        [broca] “{ -model-runner }”无法使用“{ $module }”这类程序。更新“{ -model-runner }”可能会解决这个问题。
        [thalamus] “{ -third-party-harnesses }”无法使用“{ $module }”这类程序。更新“{ -third-party-harnesses }”可能会解决这个问题。
       *[both] “{ -model-runner }”和“{ -third-party-harnesses }”无法使用“{ $module }”这类程序。更新这两者可能会解决这个问题。
    }
module_program_too_old = { $programs ->
        [broca] “{ $module }”在聊天中的功能需要更新版本的“{ -model-runner }”。
        [thalamus] “{ $module }”在聊天中的功能需要更新版本的“{ -third-party-harnesses }”。
       *[both] “{ $module }”在聊天中的功能需要更新版本的“{ -model-runner }”和“{ -third-party-harnesses }”。
    }
module_refused_to_say = “{ $module }”正在运行，但拒绝说明它在聊天中做什么。
your_chats = 你的聊天

fonso_persona_missing = { $computer ->
        [here] { $fonso } 的角色设定已不在这台电脑上。
        [unnamed] { $fonso } 的角色设定已不在它所在的电脑上。
       *[other] { $fonso } 的角色设定已不在 { $computer } 上。
    }
fonso_persona_missing_more = { $fonso } 会继续使用现有的指令和工具工作。如需更改，请从目录重新安装该角色设定，或在 { $fonso } 的页面上选择其他角色设定。
fonso_newest_chat = { $state ->
        [goes_on] { $fonso } 已在最新的聊天中继续工作。
        [not_yet] { $fonso } 还不能在最新的聊天中继续工作。
        [not_found] 尚未找到 { $fonso } 最新的聊天。
        [not_known] { $fonso } 还不能继续工作。
       *[newer_gone] { $fonso } 留在当前的聊天中。
    }
fonso_newest_chat_more = { $state ->
        [goes_on] { -cortexkit } 回到较早的状态后，只能看到 { $fonso } 之前的一个聊天。现在已找到最新的聊天，{ $fonso } 已在那里继续工作。
        [not_yet] { -cortexkit } 回到了较早的状态。{ $fonso } 需要回到最新的聊天，但管理该聊天的程序暂时还不能恢复它。发给 { $fonso } 的消息仍在等待送达，{ -cortexkit } 会继续尝试。
        [not_found] { -cortexkit } 回到了较早的状态，目前只能看到 { $fonso } 之前一个已经结束的聊天。发给 { $fonso } 的消息仍在等待送达，{ -cortexkit } 每小时会再找一次。如果 { $fonso } 曾在你的另一台电脑上工作，请打开那台电脑。
        [not_known] { -cortexkit } 回到较早的状态后，需要先确认 { $fonso } 的哪个聊天是最新的。能提供这个信息的程序还没回应。发给 { $fonso } 的消息仍在等待送达，{ -cortexkit } 会继续查询。
       *[newer_gone] 你选择了较新的聊天，但这个聊天已经不存在了。{ $fonso } 会在当前的聊天中继续工作。
    }
