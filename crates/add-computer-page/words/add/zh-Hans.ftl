title_start = 添加电脑
title_add = 要将“{ $name }”添加到你的电脑中吗？
title_connect = 要将“{ $name }”与你的电脑连接吗？
title_adding = 正在添加“{ $name }”…
title_connecting = 正在连接“{ $name }”…
title_added = “{ $name }”已添加
title_can_connect = “{ $name }”现在可以连接了
title_removing = 正在移除“{ $name }”…
title_removed = “{ $name }”已移除
title_remove = 要移除“{ $name }”吗？

point_camera = 将相机对准新电脑上的代码。
camera_forbidden = Alfonso 没有使用相机的权限。请在“设置”中允许使用相机，或输入代码。
type_digits = 输入新电脑上显示的 12 位数字。
looking = 正在查找电脑…

same_network = 仅当它是你的电脑，并且你正在设置它时才添加。它与{ WORDS($device, -add-this-device) }在同一网络中。
other_network = 它与{ WORDS($device, -add-this-device) }不在同一网络中。
seen_near = 根据 CortexKit 的判断，这台电脑在 { $place } 附近。仅当你正在亲自设置它时才添加。如果这个代码是别人发给你的，请不要添加。
seen_in = CortexKit 显示它在这个国家或地区：{ $country }。仅当你正在亲自设置它时才添加。如果这个代码是别人发给你的，请不要添加。
only_yourself = 仅当你正在亲自设置它时才添加。如果这个代码是别人发给你的，请不要添加。
connect_seen_near = 根据 CortexKit 的判断，这台电脑在 { $place } 附近。仅当你正在亲自设置它时才连接。如果这个代码是别人发给你的，请不要连接。
connect_seen_in = CortexKit 显示它在这个国家或地区：{ $country }。仅当你正在亲自设置它时才连接。如果这个代码是别人发给你的，请不要连接。
connect_only_yourself = 仅当你正在亲自设置它时才连接。如果这个代码是别人发给你的，请不要连接。
place = { $city }，{ $country }

heading = 它将与以下设备协同工作
this_device = { WORDS($device, -add-this-device) }
on_now = 已开机
when_on_again = 再次开机时
connected = 已连接
connects_when_on = 再次开机时连接
lets_in_at = 将在 { $time } 接受它
asks_there = 会先询问那边的人
didnt_take = 未接受它
needs_update = 需要先更新

later_ones = 新电脑也会连接到你以后添加的电脑。
gives = 添加或连接后，新电脑可以使用你的登录状态、已保存的密钥和 Fonso。{ WORDS($device, -add-this-device) }可以使用新电脑并回答它的问题。新电脑上的 Alfonso 会显示你的 Fonso。
first = 这是{ WORDS($device, -add-this-device) }的第一台电脑。{ WORDS($device, -add-this-device) }可以立即使用它并回答它的问题。
first_later = 这是{ WORDS($device, -add-this-device) }的第一台电脑。{ WORDS($device, -add-this-device) }可以在十分钟后使用它并回答它的问题。在此之前，你仍可以移除它。
first_later_only = 这是{ WORDS($device, -add-this-device) }的第一台电脑。{ WORDS($device, -add-this-device) }可以在十分钟后使用它并回答它的问题。
only_this = { WORDS($device, -add-this-device) }可以立即使用它并回答它的问题。
only_this_later = { WORDS($device, -add-this-device) }可以在十分钟后使用它并回答它的问题。在此之前，你仍可以移除它。
only_this_later_only = { WORDS($device, -add-this-device) }可以在十分钟后使用它并回答它的问题。
not_connected_with = 不会与 { $computer } 连接。你可以稍后在那台电脑上连接。
not_connected_with_several = 不会与 { $computers } 连接。你可以稍后分别在这些电脑上连接。
replaces = 它将替换之前的条目“{ $old }”。
same_name = 你的另一台电脑也叫这个名字。
let_in_later = 你的其他电脑会在十分钟后接受它。在此之前，你仍可以移除它。
let_in_later_only = 你的其他电脑会在十分钟后接受它。

almost_done = 即将完成。{ WORDS($device, -add-this-device) }还需要连接到 CortexKit。
press_continue = 现在请在“{ $name }”上按“继续”。之后它就会与你的电脑协同工作。
press_continue_only = 现在请在“{ $name }”上按“继续”。
works_from = 它将从 { $time } 起与你的其他电脑协同工作。在此之前，你仍可以移除它。
works_from_only = 它将从 { $time } 起与你的其他电脑协同工作。
this_works_from = { WORDS($device, -add-this-device) }从 { $time } 起可以使用它。在此之前，你仍可以移除它。
this_works_from_only = { WORDS($device, -add-this-device) }从 { $time } 起可以使用它。
nothing_happened = 你的电脑上什么也没发生。

not_taken = { $computer } 未接受“{ $name }”。
not_taken_removed = { $computer } 未接受“{ $name }”：有人在那边移除了它。
not_taken_paired = { $computer } 未接受“{ $name }”：两台电脑已互相配对。
not_taken_late = { $computer } 未接受“{ $name }”：用时太长。

no_match = 代码不匹配。请使用新电脑现在显示的代码。
code_over = 新电脑现在显示的不是这个代码。
code_over_typed = 新电脑现在显示的不是这个代码。请核对并输入新电脑屏幕上的代码。
code_over_scanned = 新电脑现在显示的不是这个代码。请扫描新电脑屏幕上的代码。
no_code = 这不是用于添加电脑的代码。请使用新电脑显示的代码。
other_use = 这个代码用于其他用途。请使用新电脑显示的代码。
this_computer = 你输入的是这台电脑的代码。请使用新电脑显示的代码。
no_answer = 新电脑没有回应。请使用它现在显示的代码。
too_many_wrong = 不匹配的代码过多。
too_often = 短时间内尝试次数过多。
busy = CortexKit 目前无法添加电脑。
not_reached = { WORDS($device, -add-this-device) }无法连接到 CortexKit。
three_far = 过去 24 小时内，你已从其他网络添加了三台电脑。
try_at = 请在 { $time } 再试一次。
try_tomorrow = 请在明天 { $time } 再试一次。
try_later = 请稍后再试一次。
or_same_network = 或者在同一网络中重试。
update_here = 请更新{ WORDS($device, -add-this-device) }上的 Alfonso，然后使用新电脑显示的代码。
update_there = 新电脑需要更新版本的 CortexKit。
full = 你的账户中的电脑数量已达上限。请先移除一台。
elsewhere = “{ $name }”属于另一个账户。请先将它从那个账户中移除。
elsewhere_unnamed = 新电脑属于另一个账户。请先将它从那个账户中移除。
in_account = “{ $name }”已在你的账户中。
in_account_unnamed = 新电脑已在你的账户中。
key_retired = 无法以这种方式添加“{ $name }”。请在那台电脑上重新开始。
key_retired_unnamed = 无法以这种方式添加新电脑。请在新电脑上重新开始。
deleting = 你的账户正在被删除。请先停止删除。
signed_out = 请先登录，然后再次使用这个代码。
no_key = { WORDS($device, -add-this-device) }暂时还不能为你的账户批准任何操作。
switched_off = 你的账户还不能用代码添加电脑。请改为在新电脑上登录。
refused = CortexKit 拒绝了这个操作。请使用新的代码重新开始。
account_not_accepted = “{ $name }”未接受这个账户。请在那台电脑上重新开始。
storage = “{ $name }”无法保存。请查看它的磁盘是否已满。
not_stored_here = { WORDS($device, -add-this-device) }无法保存。请查看是否还有可用空间。
no_screen_lock = { $secured ->
    [passcode] { WORDS($device, -add-this-device) }没有设定锁屏密码，因此无法验证你的身份。请先在“设置”中设定。
    [screen_lock] { WORDS($device, -add-this-device) }没有设定锁屏密码，因此无法验证你的身份。请先在“设置”中设定。
   *[password] { WORDS($device, -add-this-device) }没有设定密码，因此无法验证你的身份。请先设定。
}
too_long = 用时太长。新电脑已显示新代码。
not_added = “{ $name }”未添加。
use_new_code = 请使用新的代码重新开始。
not_confirmed = “{ $name }”未添加。它没有及时确认。
not_confirmed_connect = “{ $name }”未连接。它没有及时确认。
added_unknown = 无法确定“{ $name }”是否已添加。请查看你的电脑列表。
connected_unknown = 无法确定“{ $name }”是否可以连接。请查看你的电脑列表。
removed_unknown = 无法确定“{ $name }”是否已移除。请查看你的电脑列表。
joined = “{ $name }”现已在你的账户中。请在你的电脑列表中移除它。
not_removed_yet = { WORDS($device, -add-this-device) }还没有移除新电脑。你可以再试一次。
maybe_removed = 还无法确定新电脑是否已被移除。你可以再试一次。

button_type_instead = 改为输入代码
button_type = 输入代码
button_settings = 打开“设置”
button_continue = 继续
button_cancel = 取消
button_add = { $check_by ->
    [icon] 添加
    [then_verify] 添加，随后请验证身份
   *[other] 添加，{ WORDS($check_by, -check-method) }
}
button_connect = { $check_by ->
    [icon] 连接
    [then_verify] 连接，随后请验证身份
   *[other] 连接，{ WORDS($check_by, -check-method) }
}
button_add_anyway = 仍要添加
button_connect_anyway = 仍要连接
button_add_again = { $check_by ->
    [icon] 再按一次以添加
    [then_verify] 再按一次以添加，随后请验证身份
   *[other] 再按一次以添加，{ WORDS($check_by, -check-method) }
}
button_connect_again = { $check_by ->
    [icon] 再按一次以连接
    [then_verify] 再按一次以连接，随后请验证身份
   *[other] 再按一次以连接，{ WORDS($check_by, -check-method) }
}
button_dont_add = 不添加
button_not_now = 暂不
button_close = 关闭
button_done = 完成
button_remove = 移除
button_open = 打开“{ $name }”
button_scan_again = 重新扫描
button_type_again = 重新输入
button_computers = 打开电脑列表
button_sign_in = 登录

press_there = 在那台电脑上按“继续”

notice_title = 已添加一台电脑
notice_text = “{ $name }”已在你的账户中。有人在“{ $by }”上同意添加这台电脑。
notice_text_only = “{ $name }”已在你的账户中。
notice_remove = 不是我：移除它

not_listed = 无法确定“{ $name }”目前的状态。请查看你的电脑列表。
sign_in_first = 请先登录。
not_now = CortexKit 目前无法执行这个操作。请稍后再试一次。

before_text = 如果你要添加的电脑上还没有 Alfonso，请先在电脑上设置 Alfonso。设置时，电脑会显示一个二维码和对应的 12 位数字。如果电脑上已经有 Alfonso，请在电脑上打开 Alfonso 的“电脑”页面，再点击“添加手机”。
before_computers = 电脑
before_add_phone = 添加手机
before_button = 扫描二维码或输入数字
