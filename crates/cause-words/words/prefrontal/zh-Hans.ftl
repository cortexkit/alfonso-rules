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
automation_conflict = 有一个自动化已暂停，因为它的两个版本互相矛盾。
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
change_unknown = 目前还不知道这项更改是否已完成。
    .help = 重试之前，请先等一分钟再看一次。
chat_already_here = 其中一个聊天之前已经导入过。
    .help = 请不要选它，然后重试。
chat_module_unusable = “{ $module }”有权查看你的聊天，但在这个聊天中无法查看，因此聊天没有开始。
    .help = 请更新“{ $module }”，或将它关闭。
chat_state_unreadable = 发给某个 Fonso 的消息正在等待，因为它的程序没有说明自己是否忙碌。这些消息会保留。
chat_was_replaced = 这个 Fonso 已转到另一个聊天中继续，因此没有做任何更改。
    .help = 请重试。
computer_starts_nothing = { $computer ->
        [here] 你的另一台电脑已取代了这台电脑，因此这里不会启动任何内容。
        [unnamed] 你的另一台电脑已取代了那台电脑，因此那里不会启动任何内容。
       *[other] 你的另一台电脑已取代了 { $computer }，因此那里不会启动任何内容。
    }
    .help = { $computer ->
        [here] 请在另一台电脑上使用你的 Fonso，或把这台电脑作为一台新电脑保留下来。
        [unnamed] 请在另一台电脑上使用你的 Fonso，或把被取代的电脑作为一台新电脑保留下来。
       *[other] 请在另一台电脑上使用你的 Fonso，或把 { $computer } 作为一台新电脑保留下来。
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
        [missing] 找不到这个文件夹。
       *[other] 找不到文件夹 { $folder }。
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
    .help = 请在那里更改。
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
        [by_itself] 它会自动重试。
       *[other] 请让这个 Fonso 退休，然后重新聘用一个。
    }
hire_choices_open = 这张卡片上还有选项没有选好。
    .help = 请先选好，再批准聘用。
hire_first_message_unsent = 聊天已开始，但第一条消息未能发送。
    .help = { $again ->
        [by_itself] 它会自动重试。
       *[other] 请让这个 Fonso 退休，然后重新聘用一个。
    }
hire_folder_left_project = 这个 Fonso 开始工作的文件夹已不属于它的项目。
    .help = { $again ->
        [by_itself] 请把文件夹重新添加到项目中，之后它会自动重试。
       *[other] 请把文件夹重新添加到项目中。然后让这个 Fonso 退休，再重新聘用一个。
    }
hire_folder_missing = 这个 Fonso 开始工作的文件夹已经不在了。
    .help = { $again ->
        [by_itself] 请把文件夹放回原处，之后它会自动重试。
       *[other] 请让这个 Fonso 退休，然后用另一个文件夹重新聘用一个。
    }
hire_folder_not_approved = 这个 Fonso 开始工作的文件夹还没有获准用于它的项目。
    .help = { $again ->
        [by_itself] 请在项目中批准文件夹，之后它会自动重试。
       *[other] 请在项目中批准文件夹。然后让这个 Fonso 退休，再重新聘用一个。
    }
hire_install_changed = 这个角色设定要安装的内容有变化，因此没有聘用任何 Fonso。
    .help = 请让提议者重新提议，以便查看新的内容。
hire_install_expired = 这项聘用等待太久，因此没有聘用任何 Fonso。
    .help = 请让提议者重新提议。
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
        [by_itself] 请检查磁盘是否正常，以及是否还有空间。它会自动重试。
       *[other] 请检查磁盘是否正常，以及是否还有空间。然后让这个 Fonso 退休，再重新聘用一个。
    }
hire_persona_changed = 提议聘用之后，这个角色设定有变化，因此没有聘用任何 Fonso。
    .help = 请让提议者重新提议，以便查看新版本。
hire_persona_not_allowed = 不能用这个角色设定聘用 Fonso。
    .help = 请选择 { -cortexkit } 提供的角色设定。
hire_persona_not_ready = 这个 Fonso 的角色设定还没有准备好。
    .help = { $again ->
        [by_itself] 它会自动重试。
       *[other] 请让这个 Fonso 退休，然后重新聘用一个。
    }
hire_place_not_possible = 不能在这里聘用这样的 Fonso。
    .help = 请选择另一个项目或工作区。
hire_program_busy = 运行这个 Fonso 的聊天的程序正忙。
    .help = { $again ->
        [by_itself] 它会自动重试。
       *[other] 请让这个 Fonso 退休，然后重新聘用一个。
    }
hire_program_too_old = 运行这个 Fonso 的聊天的程序无法开始新聊天。
    .help = { $again ->
        [by_itself] 请安装更新，之后它会自动重试。
       *[other] 请安装更新。然后让这个 Fonso 退休，再重新聘用一个。
    }
hire_program_unreachable = 运行这个 Fonso 的聊天的程序没有回应。
    .help = { $again ->
        [by_itself] 请检查这个程序是否正在运行。它会自动重试。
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
                [by_itself] 请选择这台电脑上的文件夹，之后它会自动重试。
               *[other] 请选择这台电脑上的文件夹。然后让这个 Fonso 退休，再重新聘用一个。
            }
        [unnamed] { $again ->
                [by_itself] 请选择那台电脑上的文件夹，之后它会自动重试。
               *[other] 请选择那台电脑上的文件夹。然后让这个 Fonso 退休，再重新聘用一个。
            }
       *[other] { $again ->
                [by_itself] 请选择 { $computer } 上的文件夹，之后它会自动重试。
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
        [by_itself] 请为工作区选择一个文件夹，之后它会自动重试。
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
import_not_enough_space = 可用空间不足，无法转换这个聊天。
    .help = 请腾出一些空间，然后重试。
import_not_stopped = 这个聊天的导入没有停止，因此不需要重试。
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
import_program_missing = { $computer ->
        [here] 这台电脑上没有安装这个聊天原来使用的程序。
        [unnamed] 那台电脑上没有安装这个聊天原来使用的程序。
       *[other] { $computer } 上没有安装这个聊天原来使用的程序。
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
import_waits_for_main_fonso = 这个聊天正在等待项目负责人，而负责人的导入已停止。
    .help = 请先重试负责人的导入。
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
permission_answers_slow = 你对权限问题的回答处理得很慢。这些回答不会丢失。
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
persona_needed_for_sessions = 快速聊天使用这个角色设定，做了这项更改后，它们将无法开始。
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
program_change_past_stop = 现在停止这次更换已经太晚了。它会完成，或自动恢复原状。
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
        [unnamed] 已经为这个项目聘用了一个 Fonso，但那次聘用没有完成。
       *[other] 已经为这个项目聘用了 { $fonso }，但那次聘用没有完成。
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
starts_failed = “{ -agent-coordination }”多次未能正常启动，因此它只读取，不做任何更改。
    .help = 请安装更新的版本，或让 { -cortexkit } 自行检查。
switch_check_stalled = 对这个 Fonso 的记忆的检查一小时内没有完成，因此没有任何变化。
    .help = 请过一段时间再试。
switch_part_not_understood = “{ $module }”的回应，这个版本的 { -cortexkit } 读不了。
    .help = 请更新 { -cortexkit }，然后重试。
switch_part_refused = “{ $module }”拒绝了更换程序过程中的一个步骤。
switch_part_silent = “{ $module }”十分钟没有回应，因此更换程序的过程停止了。
    .help = 请检查“{ $module }”是否正在运行，然后重试。
switch_saving_stalled = 保存这个 Fonso 的旧消息时，一小时没有进展，因此没有任何变化。
    .help = 请过一段时间再试。
switch_stopped = 更换程序的过程在完成之前停止了。
    .help = 请过一段时间再试。
switch_summary_stalled = 总结这个聊天时，一小时没有进展，因此没有任何变化。
    .help = 请过一段时间再试。
switch_turn_paused = 这个 Fonso 正在写一条回复，而这条回复已暂停。
    .help = 请停止那条回复，然后重试。
switch_turn_too_long = 这个 Fonso 在 15 分钟后仍在回复，因此没有任何变化。
    .help = 请等它回复完后重试。
switch_turn_waits_for_limit = 这个 Fonso 的一条回复还没写完，正在等待账户的限额重置。
    .help = 请停止那条回复，然后重试。
switch_turn_waits_for_sign_in = 这个 Fonso 的一条回复还没写完，正在等待你重新登录。
    .help = 请登录，或停止那条回复。然后重试。
switch_turn_waits_for_spending = 这个 Fonso 的一条回复还没写完，正在等待你对支出限额作出决定。
    .help = 请作出决定，或停止那条回复。然后重试。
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
