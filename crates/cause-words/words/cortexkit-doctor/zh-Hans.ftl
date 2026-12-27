not_checked_elsewhere = { $module ->
        [missing] { -cortexkit } 某个部分的数据库在另一个文件夹中，因此没有检查。
       *[other] “{ $module }”的数据库在另一个文件夹中，因此没有检查。
    }
    .help = 请先停止 { -cortexkit }，把它移回这个部分自己的文件夹，再启动 { -cortexkit }。在此之前，{ -cortexkit } 无法检查它；如果更新需要先保存它的副本，更新也会停止。
not_checked_in_use = { $module ->
        [missing] { -cortexkit } 某个部分的数据库当时正在使用，因此没有检查。
       *[other] “{ $module }”的数据库当时正在使用，因此没有检查。
    }
    .help = 这个部分运行时，这很正常。要检查数据库，{ -cortexkit } 需要让这个部分停止一段时间。它会先询问你。
not_checked_maybe_in_use = { $module ->
        [missing] { -cortexkit } 某个部分的数据库当时可能正在使用，因此没有检查。
       *[other] “{ $module }”的数据库当时可能正在使用，因此没有检查。
    }
    .help = 要检查数据库，{ -cortexkit } 需要让这个部分停止一段时间。它会先询问你。
not_checked_needs_start = { $module ->
        [missing] { -cortexkit } 某个部分的数据库要等那个部分再启动一次之后才能检查。
       *[other] “{ $module }”要再启动一次，之后才能检查其数据库。
    }
    .help = 请启动这个部分。之后要检查数据库，{ -cortexkit } 需要让它停止一段时间。它会先询问你。
not_checked_network_disk = { $module ->
        [missing] { -cortexkit } 某个部分的数据库在网络磁盘上，因此无法检查。
       *[other] “{ $module }”的数据库在网络磁盘上，因此无法检查。
    }
    .help = { $computer ->
        [here] { -cortexkit } 的文件夹应该放在这台电脑自己的磁盘上。
        [unnamed] { -cortexkit } 的文件夹应该放在那台电脑自己的磁盘上。
       *[other] { -cortexkit } 的文件夹应该放在 { $computer } 自己的磁盘上。
    }
not_checked_unreadable = { $module ->
        [missing] 未能检查 { -cortexkit } 某个部分的数据库。这并不表示它有问题。
       *[other] 未能检查“{ $module }”的数据库。这并不表示它有问题。
    }
    .help = 请让 { -cortexkit } 再次自行检查。如果不起作用，请发送一份诊断报告，以便找出原因。
