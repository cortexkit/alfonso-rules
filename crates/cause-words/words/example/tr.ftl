answered_slowly = { $fonso }, { $project } içindeki bir yanıt için { $took } harcadı. { $project } büyük.
backup_away = { $computer ->
        [unnamed] Bilgisayarlarınızdan birine ulaşılamıyor.
       *[other] { $computer } bilgisayarına ulaşılamıyor.
    }
    .help = { $since ->
        [missing] Bilgisayarı açın.
       *[other] Bilgisayarı açın. En son şu gün oradaydı: { DAY($since) }, saat { $since }.
    }
files_changed = { $files ->
        [one] { $files } değişti.
       *[other] Şunlar değişti: { $files }.
    }
no_space = Diskte { $free } boş yer var, { $needed } gerekiyor.
    .help = Diskte yer açın.
refused = { $why ->
        [missing] { $company } reddetti: “{ $said }”
        [too_long] Metin { $model } için çok uzun. { $company } şöyle diyor: “{ $said }”
        [too_many] { $model } için çok fazla istek vardı. { $company } şöyle diyor: “{ $said }”
       *[other] { $company }, { $model } kullanımını reddetti: “{ $said }”
    }
spent = { $amount } tutarındaki sınır doldu.
    .help = Yeniden başlamasına kalan süre: { LEFT($ends) }.
    .short = Sınır doldu
two_keys_stored = { $count ->
        [missing] { $provider } için birkaç anahtar kayıtlı
        [2] { $provider } için iki anahtar kayıtlı
        [one] { $provider } için bir anahtar fazla kayıtlı
       *[other] { $provider } için { $count } anahtar kayıtlı
    } ve { $module } hangisinin kime ait olduğunu bilmiyor.
    .help = Kullanmadığınızı kaldırın.
    .short = Birkaç anahtar, tek sağlayıcı
wrong_setting = { $file } dosyasındaki bir ayarı { $program } tanımıyor.
    .help = Sorunun nerede olduğuna CortexKit baksın.
