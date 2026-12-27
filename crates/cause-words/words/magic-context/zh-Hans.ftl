memories_unreadable = 目前无法读取记忆。
    .help = 请稍后重试。如果一直这样，请让 { -cortexkit } 自行检查。
chats_unreadable = 目前无法读取这个聊天的信息。
    .help = 请稍后重试。如果一直这样，请让 { -cortexkit } 自行检查。
search_unreadable = 目前无法搜索这个聊天中的消息。
    .help = 请稍后重试。如果一直这样，请让 { -cortexkit } 自行检查。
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
store_unreadable = “{ -context-and-memory-manager }”无法读取备份中属于它的数据，因此这台电脑上原有的数据保持不变。
    .help = 请换一个备份再试。
kept_not_written = “{ -context-and-memory-manager }”无法把你在这台电脑上新增的内容加入备份，因此这台电脑上原有的数据保持不变。
    .help = 请再试一次。如果一直这样，请让 { -cortexkit } 自行检查。
