question = 要从你的账户中移除 { $name } 吗？
for_whom = 适用于已丢失、卖掉或送人的电脑。
added_on = 这台电脑已添加到你的账户，有人在“{ $by }”上同意了这个操作。
added_elsewhere = 这台电脑已添加到你的账户，有人在另一台设备上同意了这个操作。

loses = 它会失去
loses_place = 在你的账户中的位置
loses_connection = 与你其他电脑和手机的连接

stays = 会留在上面的内容
stays_files = 其中的文件，以及同步到它上面的密钥和密码。请在移除后更换这些密钥和密码。
stays_backup = 如果它使用过你的云备份，可能仍能读取你的备份。

fonsos_one = { $first }。它在那台电脑上工作，以后不会再显示在这个应用中。
fonsos_two = { $first } 和 { $second }。它们在那台电脑上工作，以后不会再显示在这个应用中。
fonsos_three = { $first }、{ $second } 和 { $third }。它们在那台电脑上工作，以后不会再显示在这个应用中。
fonsos_more = { $first }、{ $second } 和另外 { NUMBER($count) } 个 Fonso。它们在那台电脑上工作，以后不会再显示在这个应用中。

lost = 如果移除，以下内容会丢失

last_approver = 移除后，你的设备都无法再批准新设备。
unreached = 你的账户没有回应，因此现在无法移除。
changed = 你的账户有变动。请重新阅读。
too_late = 用时太长，因此没有移除任何内容。你仍可以移除。
no_passcode = 这部手机没有设定锁屏密码，因此无法验证你的身份。请先在“设置”中设定。
no_screen_lock = 这部手机没有设定锁屏密码，因此无法验证你的身份。请先在“设置”中设定。
remove = 移除
keep = 保留
try_again = 再试一次
close = 关闭
done = 完成

removed_title = { $name } 已从你的账户中移除
removed_text = 它已断开与你其他设备的连接。
removed_text_later = 它已断开与你其他设备的连接。已关机的设备会在重新连接时得知。

entry_title = { $name } 的连接已移除
entry_text = 它的另一个条目可能仍在你的账户中。请在电脑上使用“ck account”查看。
gone_title = { $name } 已不在这个列表中

unknown_title = 无法确定 { $name } 是否已移除
unknown_text = 你的账户没有回应。请再试一次，不会重复移除。

refused_title = { $name } 未被移除
refused = 你的账户拒绝了这个操作。
not_allowed_title = 这部手机无法移除它
not_allowed_text = 请在你的电脑上移除手机。
too_many = 尝试次数过多。请稍后再试一次。
no_key = 这部手机暂时还不能为你的账户批准任何操作。
phone_removed = 这部手机已从你的账户中移除。

others = 其他连接
others_text = 电脑上的 Alfonso 或旧版 CortexKit 可能在你的账户中有自己的连接。只有当某个连接属于 { $name } 时才移除它。
others_remove = 移除…

keys = 更换那台电脑上的密钥和密码
keys_text = 拿到这台电脑的人可能会使用它们。请到提供它们的公司逐一更换，然后把新的保存到“登录与密钥”中。
keys_open = 打开“登录与密钥”

keys_more = 另外 { NUMBER($count) } 项
keys_incomplete = 这个列表可能不完整。也请检查你的其他电脑。
list_open = 打开列表
list_title = 需要更换的密钥和密码
list_text = 这些曾保存在 { $name } 上。拿到那台电脑的人也许能使用它们。请到提供它们的公司逐一更换，然后把新的保存到“登录与密钥”。
list_delete = 删除这个列表

row_changed = 已更换
row_open = 尚未更换

left = { $count ->
   *[other] 有 { $count } 个密钥和密码需要更换
}
left_from = { $count ->
   *[other] 曾保存在 { $name } 上。
}

kind_api_key = API 密钥
kind_sign_in = 登录
kind_fonso_key = 供 Fonso 使用的 API 密钥
kind_login = 网站登录信息
kind_password_on = { $name } 上的密码
kind_password = 一台电脑上的密码

offer = 你把这台电脑弄丢、卖掉或送人了吗？那就也从你的账户中移除它。这样会断开它与你其他设备的连接。
offer_button = 从你的账户中移除…
offer_unpaired = 不再拥有这台电脑了？
offer_unpaired_link = 从你的账户中移除…
