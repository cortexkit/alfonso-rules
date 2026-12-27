certificate_expired = { $host ->
        [missing] 某台服务器的证书已过期或尚未生效。
       *[other] { $host } 的证书已过期或尚未生效。
    }
    .help = { $computer ->
        [here] 请检查这台电脑的日期和时间是否正确。如果正确，就需要由管理服务器的人更换证书。
        [unnamed] 请检查那台电脑的日期和时间是否正确。如果正确，就需要由管理服务器的人更换证书。
       *[other] 请检查 { $computer } 的日期和时间是否正确。如果正确，就需要由管理服务器的人更换证书。
    }
certificate_not_trusted = { $host ->
        [missing] 发起连接的电脑不信任服务器的证书，因此无法连接。
       *[other] 发起连接的电脑不信任 { $host } 的证书，因此无法连接。
    }
    .help = { $computer ->
        [here] 如果你的网络或杀毒软件会查看连接内容，这台电脑也必须信任它的证书。管理你网络的人可以完成设置。
        [unnamed] 如果你的网络或杀毒软件会查看连接内容，那台电脑也必须信任它的证书。管理你网络的人可以完成设置。
       *[other] 如果你的网络或杀毒软件会查看连接内容，{ $computer } 也必须信任它的证书。管理你网络的人可以完成设置。
    }
certificate_wrong_address = { $host ->
        [missing] 某台服务器的证书是为另一个地址签发的。
       *[other] { $host } 的证书是为另一个地址签发的。
    }
    .help = 请检查地址。如果地址正确，就需要由管理服务器的人更正证书。
no_secure_connection = { $host ->
        [missing] 未能建立安全连接。
       *[other] 未能与 { $host } 建立安全连接。
    }
    .help = 请检查互联网连接，然后重试。
proxy_needs_sign_in = { $host ->
        [missing] 你网络的代理服务器要求登录，因此无法连接。
       *[other] 代理服务器 { $host } 要求登录，因此无法连接。
    }
    .help = 请检查代理设置中的用户名和密码，或询问管理你网络的人。
proxy_not_usable = { $host ->
        [missing] { -cortexkit } 无法使用已保存的代理设置。
       *[other] { -cortexkit } 无法使用为代理服务器 { $host } 保存的设置。
    }
    .help = 请检查代理设置，或询问管理你网络的人。
proxy_refused = { $host ->
        [missing] 你网络的代理服务器不让这个连接通过。
       *[other] 代理服务器 { $host } 不让这个连接通过。
    }
    .help = 请让管理你网络的人允许它。
proxy_unreachable = { $host ->
        [missing] 你网络的代理服务器没有回应，因此无法连接。
       *[other] 代理服务器 { $host } 没有回应，因此无法连接。
    }
    .help = 请检查代理设置中的地址，或询问管理你网络的人。
