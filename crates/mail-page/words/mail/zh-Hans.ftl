a_computer = 另一台电脑
a_computer_first = 另一台电脑
a_fonso = 另一个 Fonso
a_fonso_first = 另一个 Fonso

mail = 邮件
addresses = { $count } 个地址
none_assigned = 未分配地址
only_assigned = 仅限“邮件”页面上的地址

told = { $fonso } 会收到这些地址的新邮件通知，也能阅读这些邮件。
assign_address = 分配地址…
assign_address_title = 分配地址
reading = 正在读取地址…
read_failed = 现在无法读取地址。
try_again = 再试一次
not_checked_since = 自 { $at } 起未再检查
at_most_addresses = 最多 { $count } 个地址。

rule_all = 所有新邮件
rule_from = 来自 { $from }
rule_subject = 主题包含“{ $subject }”
rule_both = 来自 { $from }，主题包含“{ $subject }”
last_checked = 上次检查：{ $at }
less_often = 这个收件箱邮件多的时候，Alfonso 会隔更久再查。

unknown = 现在无法检查这个地址。
starting = 检查尚未开始。
mail_closed = { $computer } 上的“邮件”应用已关闭。请在那台电脑上打开“邮件”，让它收取新邮件。
sign_in_again = Google 要求你在 { $computer } 上重新登录。
mail_lost_account = { $computer } 上的“邮件”应用不再提供这个地址。请在“邮件”应用中检查账户。
gmail_gone = Gmail 已断开连接。
limit_reached = 已达到 Google 的每日限额。
limit_reached_today = 已达到 Google 的每日限额。Alfonso 会在今天 { $time } 再次检查。
limit_reached_tomorrow = 已达到 Google 的每日限额。Alfonso 会在明天 { $time } 再次检查。
limit_reached_later = 已达到 Google 的每日限额。Alfonso 会在 { $at } 再次检查。
cant_reach = Alfonso 无法连接到 { $computer } 查看邮件。
not_answering = { $computer } 没有响应。Alfonso 要通过这台电脑检查发往这个地址的邮件。
missed = Alfonso 可能漏掉了一些邮件。
missed_between = 从 { $from } 到 { $to }，Alfonso 可能漏掉了一些邮件。
elsewhere_now_gmail = { $fonso } 现在改在 { $works } 上工作。这些邮件只在 { $computer } 上的 Gmail 中。
elsewhere_now_apple = { $fonso } 现在改在 { $works } 上工作。这些邮件只在 { $computer } 上的“邮件”应用中。
not_allowed = { $computer } 上的 macOS 尚未允许读取邮件。请在那台电脑上的 Alfonso 中开启邮件读取权限。
not_allowed_here = macOS 尚未允许读取这台电脑上的邮件。
denied_here = macOS 不允许读取。请在“系统设置” → “隐私与安全” → “自动化”中，开启“{ -browser-and-computer-use }”下的“邮件”。
too_old = 请更新 { $computer } 上的 CortexKit，让 Alfonso 能检查发往这个地址的邮件。
clock_wrong = { $computer } 的时间不对。请校准时钟，让 Alfonso 能检查这些邮件。

pending = 等待确认。
pending_off = 尚未完成。请给以下电脑开机：{ $computers }。
pending_update = 尚未完成。请更新 { $computers } 上的 CortexKit。
pending_confirmation = 等待中。{ $computers } 很快就会确认。

limit_unreachable = Alfonso 无法连接到 { $computers }。在访问限制得到确认之前，{ $fonso } 仍可能读取那里的整个邮箱。
limit_update = { $computers } 上的 CortexKit 需要更新。在访问限制得到确认之前，{ $fonso } 仍可能读取那里的整个邮箱。
limit_confirmation = { $computers } 尚未确认访问限制。在确认之前，{ $fonso } 仍可能读取那里的整个邮箱。

sign_in = 登录…
connect_gmail_again = 重新连接 Gmail…
open_gmail = 打开 Gmail
checked = 我已检查
open_mail = 打开“邮件”
turn_on = 开启…
open_system_settings = 打开“系统设置”…

search = 搜索地址
no_match = 没有匹配的地址
reading_addresses = 正在读取地址…
has_it = 已分配给 { $fonso }
gets_it_now = { $fonso } 目前接收新邮件通知
use_gmail = 请使用 Gmail 中的那个
use_home = 请使用 { $computer } 上的那个
twice = { $computer } 上的“邮件”中有两个账户使用此地址
elsewhere_gmail = { $fonso } 在 { $works } 上工作。这些邮件只在 { $computer } 上的 Gmail 中。
elsewhere_apple = { $fonso } 在 { $works } 上工作。这些邮件只在 { $computer } 上的“邮件”应用中。
pick_mail_closed = { $computer } 上的“邮件”应用已关闭
pick_not_readable = 无法读取这个地址
pick_unreachable = 无法连接到 { $computer }
pick_too_old = 请更新 { $computer } 上的 CortexKit
pick_not_yet = 以后的版本会支持
pick_unknown = 无法检查这个地址
account_on = { $account } · { $computer }

pick_not_answering = { $computers } 没有响应，所以列表中没有那里的地址。
pick_closed_there = { $computers } 上的“邮件”应用已关闭，所以列表中没有那里的地址。请在相应的电脑上打开“邮件”。
pick_not_allowed_there = { $computers } 上的 macOS 尚未允许读取邮件。请在相应电脑上的 Alfonso 中开启邮件读取权限。
pick_incomplete = Alfonso 未能检查 { $computers } 上的地址。
twice_two = { $computer } 上的“邮件”应用中有两个名为“{ $name }”的账户使用这个地址。请在“邮件”应用中为其中一个改名，然后在这里选择它。
twice_many = { $computer } 上的“邮件”应用中有 { $count } 个名为“{ $name }”的账户使用这个地址。请在“邮件”应用中为其中一个改名，然后在这里选择它。
twice_other = { $computer } 上的“邮件”应用中有多个账户使用这个地址。请在“邮件”应用中为其中一个改名，然后在这里选择它。
home_unknown = Alfonso 不知道 { $fonso } 在哪台电脑上工作，因此现在无法分配地址。
connect_account = 连接邮箱账户…
add_there = 如果使用 Apple Mail，请在 { $computer } 上的“邮件”应用中添加账户。

assign_to = 分配给 { $fonso }
receiving = 邮件规则
what_counts = 哪些邮件算在内？
from = 发件人
subject = 主题包含
add_address = 添加地址
add_rule = 添加规则
remove_rule = 移除这条规则，{ $field }
remove_address = 移除 { $address }
invalid_from = 请只输入一个邮箱地址，最多 100 个字符。
at_most_characters = 最多 { $count } 个字符。
refused_from = “发件人”中有一个地址未被接受。

means_all = Alfonso 找到发往这个地址的新邮件时，{ $fonso } 会收到通知，也可以阅读这些邮件。不包括附件。
means_subject = Alfonso 找到发往这个地址且主题包含“{ $subject }”的新邮件时，{ $fonso } 会收到通知，也可以阅读这些邮件。发往这个地址的其他邮件不在这条规则的通知和读取范围内。不包括附件。
means_from = Alfonso 找到由 { $from } 发往这个地址的新邮件时，{ $fonso } 会收到通知，也可以阅读这些邮件。发往这个地址的其他邮件不在这条规则的通知和读取范围内。不包括附件。
means_both = Alfonso 找到由 { $from } 发往这个地址、主题包含“{ $subject }”的新邮件时，{ $fonso } 会收到通知，也可以阅读这些邮件。发往这个地址的其他邮件不在这条规则的通知和读取范围内。不包括附件。
only_while_open = 只有 { $computer } 上的“邮件”应用打开时，Alfonso 才会检查，因此可能漏掉一些邮件。

moves_from = { $owner ->
    [unnamed] 目前，另一个 Fonso 会收到这些邮件的通知。重新分配地址后，那个 Fonso 不会再收到通知，也不能再打开这些邮件。聊天中已有的内容会保留。
   *[other] 目前，{ $owner } 会收到这些邮件的通知。重新分配地址后，{ $owner } 不会再收到通知，也不能再打开这些邮件。聊天中已有的内容会保留。
}
limits_gmail = 这会限制 { $fonso } 的 Gmail 工具：在所有账户中都只能访问已分配的邮件。
limits_apple = 这会限制 { $fonso } 的 Apple Mail 工具：在所有账户中都只能访问已分配的邮件。
limits_both = 这会限制 { $fonso } 的 Gmail 和 Apple Mail 工具：在所有账户中都只能访问已分配的邮件。
limits_not = 这项限制不影响浏览器、文件、命令或你自己添加的服务器。{ $fonso } 的聊天中已有的邮件会保留。
limit_starts_today = 限制从今天 { $time } 开始生效。
limit_starts_tomorrow = 限制从明天 { $time } 开始生效。
limit_starts_later = 限制从 { $at } 开始生效。
also_on = 这也会更改 { $computers } 上的访问权限。
wider = 放宽后的规则适用于保存之后收到的邮件。

assign = 分配
limit_and_assign = 限制访问并分配
move_to = 重新分配给 { $fonso }
save = 保存
scroll_to_assign = 向下滚动以分配
scroll_to_move = 向下滚动以重新分配
scroll_to_save = 向下滚动以保存
verify = 请验证身份
unassign_ask = 解除分配…

unassign_title = 要解除 { $address } 的分配吗？
unassign_text = 解除后，{ $fonso } 不会再收到这个地址的邮件通知，也不能再打开这些邮件。聊天中已有的内容会保留。Fonso 访问整个邮箱的权限不会自动恢复。
hears_later = { $computer } 恢复连接后才会得知这项更改。
unassign = 解除分配
cancel = 取消

changing = 正在等待更改完成…
uncertain = 这项更改可能没有成功。Alfonso 正在检查。
result_unknown = Alfonso 无法确定这项更改是否成功。
check_again = 重新检查
taken = 这个地址现已分配给 { $fonso }。
changed = 有内容发生了变化。请先查看，再重试。
review_ended = 耗时过长，因此没有任何更改。请核对后重试。
not_verified = 未能验证你的身份。未做任何更改。
refused_unreachable = Alfonso 无法连接到 { $computer }。
cant_reach_others = { $computer } 目前无法连接到你的其他电脑，因此未做任何更改。请稍后再试一次。
refused_too_old = 请更新 { $computer } 上的 CortexKit，然后再进行这项更改。如果你已不再拥有那台电脑，请在“电脑”页面中移除它。
refused = 未能完成更改。
address_changed = 你编辑时，这个地址发生了变化。
assignment_changed = 你编辑时，这项分配发生了变化。
assignment_ended = 你编辑时，这项分配已结束。

help_recipient = 这个地址必须出现在“收件人”或“抄送”中。
help_from = “发件人”一栏的信息来自邮件本身，不能证明邮件是谁写的。
help_subject = Alfonso 按主题规则筛选邮件时只看主题，不看正文。
help_quotes = 邮件可能引用较早的邮件。{ $fonso } 也会看到这些引用内容。
help_moved = 移入收件箱的邮件可能算作新邮件。在 Alfonso 检查之前被移走的邮件可能会被漏掉。
help_google = Google 并不会提供所有邮件。
help_tools = 这些规则适用于 Alfonso 自己的邮件工具，不适用于浏览器、文件、命令或你自己添加的服务器。
