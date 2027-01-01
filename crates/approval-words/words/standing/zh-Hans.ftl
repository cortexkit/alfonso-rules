settings_waits = { $home ->
    [unnamed] 那台电脑会询问一次有关{ WORDS($device, -this-device-of) }问题
   *[other] { $home } 会询问一次有关{ WORDS($device, -this-device-of) }问题
}
settings_waits_then = { $home ->
    [unnamed] 请先在这里回答，然后在那台电脑上允许来自{ WORDS($device, -this-device-of) }批准。这样，你在这里的回答才会生效。
   *[other] 请先在这里回答，然后在 { $home } 上允许来自{ WORDS($device, -this-device-of) }批准。这样，你在这里的回答才会生效。
}
settings_not_listed = { $home ->
    [unnamed] { WORDS($device, -this-device-cannot) }在那台电脑上批准
   *[other] { WORDS($device, -this-device-cannot) }在 { $home } 上批准
}
settings_not_listed_there = { $home ->
    [unnamed] 那台电脑不接受来自{ WORDS($device, -this-device-of) }回答。请直接在那台电脑上批准或还原此更改。
   *[other] { $home } 不接受来自{ WORDS($device, -this-device-of) }回答。请直接在 { $home } 上批准或还原此更改。
}
settings_open_computer = { $home ->
    [unnamed] 那台电脑上的{ WORDS($device, -this-device) }
   *[other] { $home } 上的{ WORDS($device, -this-device) }
}
verify_there = { $home ->
    [unnamed] 请在那台电脑上确认
   *[other] 请在 { $home } 上确认
}
verify_waits = { $home ->
    [unnamed] 那台电脑尚未允许来自{ WORDS($device, -this-device-of) }批准，因此在这里同意不会生效。
   *[other] { $home } 尚未允许来自{ WORDS($device, -this-device-of) }批准，因此在这里同意不会生效。
}
verify_not_listed = { $home ->
    [unnamed] 那台电脑不接受来自{ WORDS($device, -this-device-of) }批准，因此在这里同意不会生效。
   *[other] { $home } 不接受来自{ WORDS($device, -this-device-of) }批准，因此在这里同意不会生效。
}
computer_not_listed = { $home ->
    [unnamed] 那台电脑不接受来自{ WORDS($device, -this-device-of) }批准
   *[other] { $home } 不接受来自{ WORDS($device, -this-device-of) }批准
}
computer_not_listed_then = { $home ->
    [unnamed] 请直接在那台电脑上确认设置更改和“请验证身份”的请求。如果你再次询问，那台电脑会在下一次收到来自{ WORDS($device, -this-device-of) }批准后再询问一次。
   *[other] 请直接在 { $home } 上确认设置更改和“请验证身份”的请求。如果你再次询问，{ $home } 会在下一次收到来自{ WORDS($device, -this-device-of) }批准后再询问一次。
}
ask_again = 再次询问
ask_again_refused = { $home ->
    [unnamed] 操作未成功。那台电脑上没有任何更改。
   *[other] 操作未成功。{ $home } 上没有任何更改。
}
ask_again_unknown = 不清楚操作是否成功。

vault_waits = { $home ->
    [unnamed] 你还不能在{ WORDS($device, -this-device-on) }使用这个保险库里的机密信息。请在保险库所在的电脑上打开 Alfonso 的“电脑”页面，允许{ WORDS($device, -this-device) }使用保险库，或在那台电脑上运行下面的命令。
   *[other] 你还不能在{ WORDS($device, -this-device-on) }使用 { $home } 上保险库里的机密信息。请在 { $home } 上打开 Alfonso 的“电脑”页面，允许{ WORDS($device, -this-device) }使用保险库，或在 { $home } 上运行下面的命令。
}
