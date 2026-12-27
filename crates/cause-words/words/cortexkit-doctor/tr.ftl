not_checked_elsewhere = { $module ->
        [missing] Bir { -cortexkit } bölümünün veritabanı başka bir klasörde olduğu için denetlenmedi.
       *[other] { $module } veritabanı başka bir klasörde olduğu için denetlenmedi.
    }
    .help = { -cortexkit } hizmetini durdurun, veritabanını bölümün kendi klasörüne geri taşıyın ve { -cortexkit } hizmetini yeniden başlatın. O zamana kadar { -cortexkit } onu denetleyemez ve önce bir kopyasını kaydetmesi gereken bir güncelleme durur.
not_checked_in_use = { $module ->
        [missing] Bir { -cortexkit } bölümünün veritabanı o sırada kullanıldığı için denetlenmedi.
       *[other] { $module } veritabanı o sırada kullanıldığı için denetlenmedi.
    }
    .help = Bölüm çalışırken bu normaldir. Veritabanını denetlemek için { -cortexkit } bu bölümü bir süreliğine durdurmak zorunda. Bunu yapmadan önce size sorar.
not_checked_maybe_in_use = { $module ->
        [missing] Bir { -cortexkit } bölümünün veritabanı o sırada kullanılıyor olabileceği için denetlenmedi.
       *[other] { $module } veritabanı o sırada kullanılıyor olabileceği için denetlenmedi.
    }
    .help = Veritabanını denetlemek için { -cortexkit } bu bölümü bir süreliğine durdurmak zorunda. Bunu yapmadan önce size sorar.
not_checked_needs_start = { $module ->
        [missing] Bir { -cortexkit } bölümünün veritabanı, ancak o bölüm bir kez daha başladıktan sonra denetlenebilir.
       *[other] { $module } veritabanı, ancak bu bölüm bir kez daha başladıktan sonra denetlenebilir.
    }
    .help = Bölümü başlatın. Ardından { -cortexkit }, veritabanını denetlemek için bu bölümü bir süreliğine durdurmak zorunda. Bunu yapmadan önce size sorar.
not_checked_network_disk = { $module ->
        [missing] Bir { -cortexkit } bölümünün veritabanı bir ağ diskinde olduğu için denetlenemiyor.
       *[other] { $module } veritabanı bir ağ diskinde olduğu için denetlenemiyor.
    }
    .help = { $computer ->
        [here] { -cortexkit } klasörü bu bilgisayarın kendi diskinde olmalı.
        [unnamed] { -cortexkit } klasörü o bilgisayarın kendi diskinde olmalı.
       *[other] { -cortexkit } klasörü { $computer } bilgisayarının kendi diskinde olmalı.
    }
not_checked_unreadable = { $module ->
        [missing] Bir { -cortexkit } bölümünün veritabanı denetlenemedi. Bu, veritabanında bir sorun olduğu anlamına gelmez.
       *[other] { $module } veritabanı denetlenemedi. Bu, veritabanında bir sorun olduğu anlamına gelmez.
    }
    .help = { -cortexkit } kendini bir kez daha denetlesin. Bu işe yaramazsa nedeninin bulunabilmesi için bir tanılama raporu gönderin.
