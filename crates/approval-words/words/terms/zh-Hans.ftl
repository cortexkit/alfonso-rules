# The device by itself, before a mark or at the end. A space stands between “iPhone” and a Chinese word after it,
# but none after “手机”, so each word that can follow has a form of its own below.
-this-device = { $word ->
    [android_phone] 这部手机
    [iphone] 这部 iPhone
    [ipad] 这台 iPad
   *[computer] 这台电脑
}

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
-check-method = { $word ->
    [fingerprint] 用指纹验证
    [face] 用面容验证
    [screen_lock] 用锁屏密码验证
    [face_id] 用 Face ID 验证
    [touch_id] 用 Touch ID 验证
    [windows_hello] 用 Windows Hello 验证
    [password] 用密码验证
   *[then_verify] 然后验证身份
}

-unnamed-service = 未命名的服务

-safety-level = { $word ->
    [open] 开放
    [balanced] 均衡
    [careful] 谨慎
    [locked] 锁定
   *[custom] 自定义
}
