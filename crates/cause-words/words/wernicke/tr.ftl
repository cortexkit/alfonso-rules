switch_on_bots = { $count ->
        [0] Yedeğinizden geri yüklenen botlar kapalı.
       *[other] Yedeğinizden geri yüklenen { $count } bot kapalı.
    }
    .help = Bir botu açmak için Fonsosunun ayrıntılarında “Bot bağlantıları” sayfasını açın. Önce eski bilgisayarın bu botu artık kullanmadığından emin olun.

allow_to_ask = { $handle ->
        [missing] “{ $name }”
       *[other] “@{ $handle } ({ $name })”
    } adlı { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } kullanıcısına artık { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonsoyla
           *[other] “{ $fonso_id }” ID’li Fonsoyla
        }
        *[other] { $fonso } adlı Fonsoyla
    } yazışma izni vermek
    .alone = { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } kullanıcısı { $handle ->
        [missing] “{ $name }”
       *[other] “@{ $handle } ({ $name })”
    } artık { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonsoyla
           *[other] “{ $fonso_id }” ID’li Fonsoyla
        }
        *[other] { $fonso } adlı Fonsoyla
    } yazışabilsin mi?

allow_to_ask_all = { $handle ->
        [missing] “{ $name }”
       *[other] “@{ $handle } ({ $name })”
    } adlı { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } kullanıcısına artık tüm Fonsolarınızla yazışma izni vermek
    .alone = { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } kullanıcısı { $handle ->
        [missing] “{ $name }”
       *[other] “@{ $handle } ({ $name })”
    } artık tüm Fonsolarınızla yazışabilsin mi?

connect_bot = { $bot ->
        [missing] yeni bir { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } botunu
       *[other] “{ $bot }” adlı { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } botunu
    } { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonsoya
           *[other] “{ $fonso_id }” ID’li Fonsoya
        }
       *[other] { $fonso } adlı Fonsoya
    } bağlamak
    .alone = { $bot ->
        [missing] Yeni bir { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } botu
       *[other] “{ $bot }” adlı { $service ->
            [telegram] Telegram
            [discord] Discord
           *[slack] Slack
        } botu
    } { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonsoya
           *[other] “{ $fonso_id }” ID’li Fonsoya
        }
       *[other] { $fonso } adlı Fonsoya
    } bağlansın mı?

connect_slack_workspace = Slack çalışma alanınızı { -chat-bots } bölümüne bağlamak
    .alone = Slack çalışma alanınız { -chat-bots } bölümüne bağlansın mı?

make_chat_code = kendi { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } hesabınızı { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonsonun
           *[other] “{ $fonso_id }” ID’li Fonsonun
        }
       *[other] { $fonso } adlı Fonsonun
    } “{ $bot }” adlı botuna bağlamak
    .alone = Kendi { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } hesabınız { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonsonun
           *[other] “{ $fonso_id }” ID’li Fonsonun
        }
       *[other] { $fonso } adlı Fonsonun
    } “{ $bot }” adlı botuna bağlansın mı?

set_up_slack_bot = { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonso
           *[other] “{ $fonso_id }” ID’li Fonso
        }
       *[other] { $fonso } adlı Fonso
    } için Slack botunu kurmak
    .alone = { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonso
           *[other] “{ $fonso_id }” ID’li Fonso
        }
       *[other] { $fonso } adlı Fonso
    } için Slack botu kurulsun mu?

switch_on_bot = { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonsonun
           *[other] “{ $fonso_id }” ID’li Fonsonun
        }
       *[other] { $fonso } adlı Fonsonun
    } “{ $bot }” adlı { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } botunu açmak
    .alone = { $fonso ->
        [missing] { $fonso_id ->
            [missing] bir Fonsonun
           *[other] “{ $fonso_id }” ID’li Fonsonun
        }
       *[other] { $fonso } adlı Fonsonun
    } “{ $bot }” adlı { $service ->
        [telegram] Telegram
        [discord] Discord
       *[slack] Slack
    } botu açılsın mı?
