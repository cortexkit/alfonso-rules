sample = { $place ->
        [here] 请在这台电脑上启动它。
       *[other] 请在 { $place } 上启动它。
    }
    .help = { $computer ->
        [unnamed] 一台电脑在等待。
       *[other] { $computer } 在等待。
    }
