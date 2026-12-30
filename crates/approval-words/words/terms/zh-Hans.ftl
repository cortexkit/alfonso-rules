# With “can’t” behind it, as the subject of a sentence or before “识别的”.
-this-device-cannot = { $word ->
    [android_phone] 这部手机无法
    [iphone] 这部 iPhone 无法
    [ipad] 这台 iPad 无法
   *[computer] 这台电脑无法
}

# With “on” behind it. The word 在 stands before the term.
-this-device-on = { $word ->
    [android_phone] 这部手机上
    [iphone] 这部 iPhone 上
    [ipad] 这台 iPad 上
   *[computer] 这台电脑上
}

# What belongs to the device: its key, its clock, its pairing.
-this-device-of = { $word ->
    [android_phone] 这部手机的
    [iphone] 这部 iPhone 的
    [ipad] 这台 iPad 的
   *[computer] 这台电脑的
}

# “Paired with this device”.
-paired-with-this-device = { $word ->
    [android_phone] 与这部手机配对
    [iphone] 与这部 iPhone 配对
    [ipad] 与这台 iPad 配对
   *[computer] 与这台电脑配对
}

-screen-lock = { $word ->
    [android_phone] 锁屏密码
    [iphone] 锁屏密码
    [ipad] 锁屏密码
   *[computer] 密码
}

# Stands after 在.
-device-settings = { $word ->
    [android_phone] 手机设置
    [iphone] “设置”
    [ipad] “设置”
   *[computer] 电脑设置
}

# The second half of a button, after what is allowed and a comma: “允许一次，用 Face ID 验证”.

-unnamed-service = 未命名的服务

-safety-level = { $word ->
    [open] 开放
    [balanced] 均衡
    [careful] 谨慎
    [locked] 锁定
   *[custom] 自定义
}
