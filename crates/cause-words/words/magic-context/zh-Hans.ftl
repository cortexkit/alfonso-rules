memories_unreadable = 目前无法读取记忆。
    .help = 请稍后重试。如果一直这样，请让 { -cortexkit } 自行检查。
chats_unreadable = 目前无法读取这个聊天的信息。
    .help = 请稍后重试。如果一直这样，请让 { -cortexkit } 自行检查。
search_unreadable = 目前无法搜索这个聊天中的消息。
    .help = 请稍后重试。如果一直这样，请让 { -cortexkit } 自行检查。
messages_lost = 这个聊天中的部分较早消息无法搜索，因为它们保存的副本无法读取。
chat_ready_with_next_message = 聊天中有了下一条消息之后，这里才会显示内容。
    .help = 在聊天中发送一条消息，就能看到这里的内容。
chat_not_started = 聊天中有了下一条回复之后，这里才会显示内容。
    .help = 在聊天中发送一条消息，就能看到这里的内容。
project_without_chats = { $project ->
        [missing] 这个项目中还没有聊天使用过“{ -context-and-memory-manager }”。
        [unnamed] 这个项目中还没有聊天使用过“{ -context-and-memory-manager }”。
       *[other] { $project } 中还没有聊天使用过“{ -context-and-memory-manager }”。
    }
memory_gone = 这条记忆已经不存在了。
summary_gone = 这份摘要已经不存在了。
chat_unknown = “{ -context-and-memory-manager }”中没有这个聊天的记录。
    .help = 聊天本身不受影响。
chat_not_unique = 两个聊天的 ID 相同，因此都无法显示。这是我们的问题，你这边无法解决。
    .help = 你的聊天不受影响。
head_changed_meanwhile = 这个聊天的上下文在此期间发生了变化。
    .help = 请重新打开它，查看最新的内容。
answer_too_large = 内容太大，无法显示。
chat_being_deleted = 正在删除这个聊天。
function_unknown = 当前运行的“{ -context-and-memory-manager }”版本还不支持这项功能。
    .help = 请更新“{ -context-and-memory-manager }”。
store_unreadable = { $computer ->
        [here] “{ -context-and-memory-manager }”无法读取备份中属于它的数据，因此这台电脑上原有的数据保持不变。
        [unnamed] “{ -context-and-memory-manager }”无法读取备份中属于它的数据，因此那台电脑上原有的数据保持不变。
       *[other] “{ -context-and-memory-manager }”无法读取备份中属于它的数据，因此 { $computer } 上原有的数据保持不变。
    }
    .help = 请换一个备份再试。
kept_not_written = { $computer ->
        [here] “{ -context-and-memory-manager }”无法把你在这台电脑上新增的内容加入备份，因此这台电脑上原有的数据保持不变。
        [unnamed] “{ -context-and-memory-manager }”无法把你在那台电脑上新增的内容加入备份，因此那台电脑上原有的数据保持不变。
       *[other] “{ -context-and-memory-manager }”无法把你在 { $computer } 上新增的内容加入备份，因此 { $computer } 上原有的数据保持不变。
    }
    .help = 请再试一次。如果一直这样，请让 { -cortexkit } 自行检查。
fonso_not_made_here = { $computer ->
        [here] 有一个 Fonso 现在在这台电脑上，如果恢复这个备份，它会丢失较新的数据，因此未作任何更改。
        [unnamed] 有一个 Fonso 现在在那台电脑上，如果恢复这个备份，它会丢失较新的数据，因此未作任何更改。
       *[other] 有一个 Fonso 现在在 { $computer } 上，如果恢复这个备份，它会丢失较新的数据，因此未作任何更改。
    }
    .help = 请在另一台电脑上恢复这个备份，或先把这个 Fonso 迁移到另一台电脑。
summary_without_model = 目前没有 AI 模型可以为这个聊天生成摘要。
summary_approval_changed = 检查你的支出限额之后，为这个聊天生成摘要所用的价格或账户发生了变化。
    .help = 生成下一份摘要之前会重新检查限额。
summary_totals_missing = 未能检查你其他电脑上的支出，因此这个聊天的摘要正在等待生成。
    .help = 每隔几分钟会重试一次。
database_damaged = { $computer ->
        [here] “{ -context-and-memory-manager }”的一个数据库已损坏，因此这台电脑上的聊天无法继续。
        [unnamed] “{ -context-and-memory-manager }”的一个数据库已损坏，因此那台电脑上的聊天无法继续。
       *[other] “{ -context-and-memory-manager }”的一个数据库已损坏，因此 { $computer } 上的聊天无法继续。
    }
    .help = 请选择一份备份。如果你没有备份，请发送一份诊断报告。请不要删除这个文件，因为里面的内容可能还能恢复。
database_missing = { $computer ->
        [here] 找不到保存你的记忆、笔记和摘要的数据库（mc.db），因此这台电脑上的聊天无法继续。
        [unnamed] 找不到保存你的记忆、笔记和摘要的数据库（mc.db），因此那台电脑上的聊天无法继续。
       *[other] 找不到保存你的记忆、笔记和摘要的数据库（mc.db），因此 { $computer } 上的聊天无法继续。
    }
    .help = 如果你移动过这个文件，请把它放回原处。否则，请选择一份备份。如果你没有备份，请发送一份诊断报告。
