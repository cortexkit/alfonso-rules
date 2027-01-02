title = 机器人关联
not_linked = 尚未连接
below = 机器人有自己的名字。使用插件时，{ $fonso } 以你的名义工作。
silent_chats = 现在无法读取 Slack、Discord 和 Telegram。
silent_one = 现在无法读取 { $place }。
newer = 这里有些内容需要较新版本的 Alfonso 才能显示。

offer_github = { $fonso } 可以在那里用自己的名字写内容。
offer_github_as_you = 以你的身份写内容
offer_slack = 在你的工作区有人提及机器人时，{ $fonso } 会回复
offer_discord = 在服务器上有人提及机器人时，{ $fonso } 会回复
offer_telegram = 你给机器人发消息时，{ $fonso } 会回复
set_up_there = { $computer ->
    [unnamed] 请在这个 Fonso 所在的电脑上，用 Alfonso 设置。
   *[other] 请在 { $computer } 上，用 Alfonso 设置。
}
vault_silent = “{ -credential-vault }”现在没有回应。

writes_as = 以 { $login } 的身份在 { $count } 个仓库中写内容
writes_unheard = 以 { $login } 的身份写内容，但还收不到新评论的通知
waits_for_answer = 机器人在等你答复
being_set_up = 正在设置机器人
unfinished = 机器人还未设置完成
nowhere_to_write = { $login } 还不能在任何地方写内容
switched_off = 机器人已关闭
moves = 机器人正随 { $fonso } 一起迁移
needs_newer = 需要较新版本的 Alfonso 才能显示机器人的状态

in_workspace = { $fonso } 在“{ $workspace }”工作区
in_your_workspace = { $fonso } 在你的工作区
on_servers = 在 { $count } 个服务器上
connected = 已连接
only_you = { $bot } · 只有你可以给它发消息
you_and = { $bot } · 你和另外 { $count } 人可以给它发消息
nobody = { $bot } · 还没有人可以给它发消息
others = { $bot } · { $count } 人可以给它发消息

starting = 正在连接
reconnecting = 与 { $service } 的连接断开了，正在重新连接。
service_unreachable = 现在无法连接到 { $service }。一旦可以连接，机器人会自行连接。
bot_vault_silent = “{ -credential-vault }”现在没有回应。一旦它有回应，机器人会自行连接。
connected_elsewhere = 另一个程序正在使用同一个令牌。那个程序结束后，机器人会自行连接。
not_in_a_server = 它还不在任何服务器上
approval_in_slack = 还需要在 Slack 中安装机器人
message_content_off = Discord 还不让它读取消息。请在机器人的页面上打开“Message Content Intent”。
create_unknown = Slack 可能已经创建了这个应用。请在 Slack 中找到它并在那里删除，然后移除这个机器人，再重新连接。
token_refused = { $service } 不再接受它的令牌。请移除这个机器人，再重新连接。
token_missing = 它的令牌已不在你的保险库中。请移除这个机器人，再重新连接。
fonso_gone = 它的 Fonso 已不在这里。
app_deleted = 机器人的应用已在 Slack 中被删除。请移除这个机器人，再重新连接。
bot_stopped = 这个机器人已停止运行。如果它没有自行恢复运行，请移除这个机器人，再重新连接。
off_since_restore = 从备份恢复后一直关闭
came_back = 这个机器人是从你的备份中恢复的，目前已关闭。开启它之前，请确保旧电脑不再使用这个机器人。

show_its_you = 确认你的账户
people_wait = { $count } 人在等你同意
answer_waits = 在等你答复
bots_off = { $count ->
    [1] 这个 Fonso 在 { $service } 上的机器人已关闭
   *[other] { $count } 个机器人已关闭
}

who_can_write = 谁可以在 { $service } 上给 { $fonso } 发消息
nobody_yet = 还没有人可以在那里给 { $fonso } 发消息。
only_you_ask = 不论这里给谁开了权限，目前只有你能向 { $fonso } 提出请求。
name_you = { $name }（你）
unnamed_you = 你
unnamed_person = 名字无法显示的人
unnamed_person_within = 名字无法显示的人
somebody_on = { $service } 上的一位用户
handle_and_name = { $handle } · { $name }
counts_as_yours = { $fonso } 会把你在那里写的内容当作你安排的工作。你只能在 Alfonso 中批准请求。
sees_its_you = { $fonso } 看得出那些消息是你发的。
allowed_since = 自 { DAY($at) } 起可发消息
allowed = 可发消息
allowed_all_since = 自 { DAY($at) } 起可给你的所有 Fonso 发消息
allowed_all = 可给你的所有 Fonso 发消息
wrote_today = 今天给 { $fonso } 发了消息，正等你同意
wrote_yesterday = 昨天给 { $fonso } 发了消息，正等你同意
wrote_on = 在 { DAY($at) } 给 { $fonso } 发了消息，正等你同意
wrote = 给 { $fonso } 发了消息，正等你同意
ignored = 已忽略
other_workspace = 来自另一家公司的 Slack 工作区
name_is_free = 任何人都可以用这个名字。
ignored_people = 已忽略 { $count } 人
everybody_else = { $fonso } 会用英语告诉其他所有人，只有你允许的人才能向它提出请求。需要你批准的请求只能在 Alfonso 中答复，不能在 { $service } 上答复。

request_comes = 请求马上就到。
go_on_there = { $computer ->
    [unnamed] 请在这个 Fonso 所在的电脑上，用 Alfonso 继续。
   *[other] 请在 { $computer } 上，用 Alfonso 继续。
}
choose_there = { $computer ->
    [unnamed] 请在这个 Fonso 所在的电脑上，用 Alfonso 选择仓库。
   *[other] 请在 { $computer } 上，用 Alfonso 选择仓库。
}
refused_declined = { $repository }：你没有允许。
refused_other_fonso = { $repository }：已归另一个 Fonso 使用。
refused_expired = { $repository }：没有人及时答复请求。
refused_for_good = { $repository }：无法再允许。
refused_now = { $repository }：现在无法允许。

connect_open = 连接…
connect = 连接
open_github = 在 GitHub 上打开
open_service = 打开 { $service }
open_botfather = 打开 BotFather
choose_server = 选择服务器
go_on_in_slack = 在 Slack 中继续
show_request = 显示请求
go_on = 继续…
choose_repositories = 选择仓库…
switch_on = 开启
this_is_me = 是我的账户
not_me_open = 不是我的账户…
not_me = 不是我的账户
allow_for = 允许给 { $fonso } 发消息
allow_for_all = 允许给我在 { $service } 上的所有 Fonso 发消息
ignore = 忽略
remove = 移除
remove_open = 移除…
remove_bot_open = 移除这个机器人…
stop_open = 停止设置…
stop = 停止设置
give_open = 交给另一个 Fonso…
give_to = 交给 { $other }
cancel = 取消
verify = 请验证身份

connect_title = 连接 { $service }
make_telegram = 在 Telegram 中创建机器人
make_telegram_how = 在那里给 BotFather 发送“/newbot”，并给机器人起个名字。它会回复一个令牌。
make_discord = 在 Discord 上创建机器人
make_discord_how = 点按“New Application”，并起个名字。在“Bot”中打开“Message Content Intent”，然后点按“Reset Token”。
make_slack = 在 Slack 中创建应用
make_slack_how = 那里的内容都已填好。点按“Create”，然后点按“Install to Workspace”。
easier_on_a_computer = 在电脑上操作会更方便。
paste_token = 粘贴令牌
paste_token_how = 它保存在你的保险库中，任何 Fonso 都无法读取。
paste_tokens = 粘贴三个令牌
paste_tokens_how = 它们保存在你的保险库中，任何 Fonso 都无法读取。
user_token = 用户令牌
user_token_where = 在“OAuth & Permissions”中，名为“User OAuth Token”。以 xoxp- 开头。
bot_token = 机器人令牌
bot_token_where = 在“OAuth & Permissions”中，名为“Bot User OAuth Token”。以 xoxb- 开头。
app_token = 应用令牌
app_token_where = 这个令牌要你自己创建：在“Basic Information”中找到“App-Level Tokens”，点按“Generate Token and Scopes”，并添加“connections:write”。以 xapp- 开头。
choose_server_how = 有人在该服务器上提及机器人时，{ $fonso } 会回复。
own_bot = 在“{ $workspace }”工作区给 { $fonso } 配置专用机器人
own_bot_unnamed = 在你的工作区给 { $fonso } 配置专用机器人
show_me = 确认你的账户
show_me_telegram = Alfonso 会在 Telegram 中打开与 { $fonso } 的聊天。点按“Start”后，{ $fonso } 就会知道哪些消息是你发的。
show_me_code = 请在 { $service } 上用私信把这个代码发给 { $fonso }。
code_until = 剩余有效时间：{ COUNTDOWN($until) }
now_you = 从现在起，这个账户会被识别为你的账户：{ $who }
workspace_refused = Slack 不再接受你的工作区的令牌。请粘贴新的令牌。

remove_bot_title = 移除 { $fonso } 在 { $service } 上的机器人？
remove_from_slack = 机器人会从 Slack 中移除，令牌也会被删除。那里的人将无法再给 { $fonso } 发消息。
remove_from_other = 机器人的令牌会从你所有的电脑上删除。那里的人将无法再给 { $fonso } 发消息。机器人本身会保留在 { $service } 上，直到你在该服务中将它删除。
remove_unclear = 那里的人将无法再给 { $fonso } 发消息。如果 Slack 已经创建了应用，它会留在那里，直到你删除它。
remove_restored_slack = { $computer ->
    [here] 这个机器人只会从这台电脑上移除。如果旧电脑仍在使用它，机器人就会继续从那里回复。
    [unnamed] 这个机器人只会从这个 Fonso 所在的电脑上移除。如果旧电脑仍在使用它，机器人就会继续从那里回复。
   *[other] 这个机器人只会从 { $computer } 上移除。如果旧电脑仍在使用它，机器人就会继续从那里回复。
}
remove_restored_other = { $computer ->
    [here] 这个机器人只会从这台电脑上移除。如果旧电脑仍在使用它，机器人就会继续从那里回复。机器人的令牌会保留在“登录与密钥”中。
    [unnamed] 这个机器人只会从这个 Fonso 所在的电脑上移除。如果旧电脑仍在使用它，机器人就会继续从那里回复。机器人的令牌会保留在“登录与密钥”中。
   *[other] 这个机器人只会从 { $computer } 上移除。如果旧电脑仍在使用它，机器人就会继续从那里回复。机器人的令牌会保留在“登录与密钥”中。
}
stop_title = 停止设置 { $fonso } 在 { $service } 上的机器人？
stop_in_slack = 机器人会从 Slack 中移除，令牌也会被删除。
stop_in_other = 机器人的令牌会从你所有的电脑上删除。机器人本身会保留在 { $service } 上，直到你在该服务中将它删除。
not_me_title = 这个 { $service } 账户不是你的吗？
not_me_text = 在你重新确认自己的账户前，你在 { $service } 上的 Fonso 都不会再把消息认作是你发的。已经开始的 Fonso 任务会继续进行。
allow_all_title = 允许此人给你在 { $service } 上的所有 Fonso 发消息？
allow_all_text = { $who } 将能给你在 { $service } 上有机器人的所有 Fonso 安排工作，也包括以后才在该服务上有机器人的 Fonso。
remove_of_all_title = 不再允许 { $who } 给 { $fonso } 发消息？
remove_of_all_text = { $who } 仍可给你已在 { $service } 上有机器人的其他 Fonso 发消息，但不能给以后才在该服务上有机器人的 Fonso 发消息。
give_title = 把 { $fonso } 在 { $service } 上的机器人交给 { $other }？
give_text = 原本只获准给 { $fonso } 发消息的人，需要你重新授权才能给 { $other } 发消息。

not_sent = 请求没有传到电脑，所以没有任何变化。
no_answer = 没有收到答复。现在的情况如下。
started_goes_on = 已经开始的 Fonso 任务会继续进行。
erase_pending = 无法再给 { $fonso } 发消息。已保存的有关 { $who } 的信息会尽快删除。
erase_pending_all = 无法再给你在 { $service } 上的 Fonso 发消息。已保存的有关 { $who } 的信息会尽快删除。
bot_gone_token_left = 机器人已移除。它的令牌仍在“登录与密钥”中。
token_stays = 未被接受的令牌仍在“登录与密钥”中。
token_may_stay = 未被接受的令牌可能仍在“登录与密钥”中。

this_bot_goes = 这也会移除 { $service } 上名为 { $bot } 的机器人。
bot_of_goes = 这也会移除 { $fonso } 在 { $service } 上的机器人。
a_bot_goes = 这也会移除 { $service } 上的一个机器人。
bot_may_stop = { $service } 上的某个机器人可能正在使用这个密钥。如果是这样，它会继续运行，但下次启动时就无法工作了。
no_new_bots = 你的 Fonso 在 Slack 上已有的机器人会继续运行。你需要再次保存一个密钥，才能连接新的机器人。
bot_then = { $fonso } 将无法再在那里查看或回复消息。要再次连接机器人，请在 { $fonso } 的详细信息中打开“机器人关联”。
this_bot_uses = { $service } 上的 { $bot } 正在使用这个密钥。
bot_of_uses = { $fonso } 在 { $service } 上的机器人正在使用这个密钥。
a_bot_uses = { $service } 上的一个机器人正在使用这个密钥。
off_bot_then = 从备份恢复后，这个机器人在你的新电脑上一直关闭，但你的旧电脑可能仍在使用它。如果删除这个密钥，下次在旧电脑上启动这个机器人时，它也无法工作。

only_paired = { $computer ->
    [unnamed] 只能在已与那台电脑配对的设备上更改。
   *[other] 只能在已与 { $computer } 配对的设备上更改。
}
not_verified = 未能验证你的身份。未做任何更改。
bad_request = 操作没有成功，未做任何更改。Alfonso 或 CortexKit 可能需要更新。
gone = 它已经不在那里了。
fonso_unknown = { $computer ->
    [unnamed] 这个 Fonso 不在那台电脑上。未做任何更改。
   *[other] 这个 Fonso 不在 { $computer } 上。未做任何更改。
}
connected_already = 它已经连接，或者正在连接。
new_token_refused = { $service } 没有接受这个令牌。请重新复制并粘贴。
new_tokens_refused = { $service } 没有接受这些令牌。请重新复制并粘贴。
new_token_missing = 令牌已不在你的保险库中。请重新粘贴。
new_tokens_missing = 这些令牌已不在你的保险库中。请重新粘贴。
press_vault_silent = “{ -credential-vault }”现在没有回应。请稍后再试。
press_unreachable = 现在无法连接到 { $service }。请稍后再试。
one_fonso_per_app = 在 Slack 上，每个 Fonso 都有自己的机器人，因此这个机器人不能交给别的 Fonso。
no_workspace = 你的工作区还没有连接。请先连接工作区。
bot_is_off = 这个机器人已关闭。请先开启它。
person_changed = 你查看之后，名字变了。请再看一次。
owner_is_for_all = 你在 { $service } 上的所有 Fonso 都会把这个账户识别为你的账户。如果这不是你的账户，请点按“不是我的账户…”。
store_damaged = { $computer ->
    [unnamed] “{ -chat-bots }”无法在那台电脑上读取或保存数据。未做任何更改。
   *[other] “{ -chat-bots }”无法在 { $computer } 上读取或保存数据。未做任何更改。
}
did_not_work = 操作没有成功。现在的情况如下。

stay_behind = { $computer ->
    [unnamed] { $fonso } 在 { $services } 上的机器人不会一起迁移。迁移后，请在另一台电脑上重新连接。
   *[other] { $fonso } 在 { $services } 上的机器人不会一起迁移。迁移后，请在 { $computer } 上重新连接。
}
