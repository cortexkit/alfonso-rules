account_not_enabled = { -remote-builds } bu hesapta kullanılamıyor.
    .help = Erişimi olan bir hesapla oturum açın.
account_permission_missing = { -remote-builds }’in { -cortexkit } hesabınızı kullanma izni yok.
    .help = { -remote-builds } kurulumunu kontrol edin.
account_unavailable = Hesap hizmeti { -remote-builds } için oturumunuzu doğrulayamadı.
    .help = Ağ bağlantısını kontrol edin. { -remote-builds } denemeye devam edecek.
build_service_unavailable = Derleme hizmeti kullanılamıyor, bu yüzden hesabınız kontrol edilemedi. Kontrolün başarısız olması, çalışmakta olan derlemeleri durdurmaz.
    .help = Ağ bağlantısını kontrol edin. { -remote-builds } denemeye devam edecek.
checking_sign_in = { -remote-builds } oturumunuzu kontrol ediyor. Bu kontrol, çalışmakta olan derlemeleri durdurmaz.
clock_behind = { $computer ->
        [here] Bu bilgisayarın saati geri kaldığı için yeni derlemeler başlayamıyor.
        [unnamed] Bir bilgisayarın saati geri kaldığı için orada yeni derlemeler başlayamıyor.
       *[other] { $computer } bilgisayarının saati geri kaldığı için orada yeni derlemeler başlayamıyor.
    }
    .help = Tarihi ve saati düzeltin.
job_records_kept = Ana dosya bulunamadığı için { -remote-builds } yeni bir derleme geçmişi başlattı.
    .help = { $folder ->
        [missing] Kalan dosyalar, { -remote-builds } veri klasörünün içinde ayrı bir klasörde duruyor. Eski kayıtlara ihtiyacınız varsa bu dosyaları saklayın.
       *[other] Kalan dosyalar, { -remote-builds } veri klasörünün içindeki { $folder } klasöründe duruyor. Eski kayıtlara ihtiyacınız varsa bu dosyaları saklayın.
    }
job_store_missing = Derleme geçmişinin ana dosyası bulunamıyor.
    .help = { -remote-builds } bir sonraki başlangıcında kalan dosyaları ayrı bir klasöre kaydedip yeni bir geçmiş başlatacak. Önceki derlemeler yeni geçmişte yer almayacak.
job_store_newer = Derleme geçmişi daha yeni bir { -remote-builds } sürümüyle yazılmış. Bu sürüm onu açamıyor.
    .help = { -remote-builds } bölümünü güncelleyin.
job_store_not_created = { $computer ->
        [here] Bu bilgisayarda henüz kontrol edilecek bir derleme geçmişi yok.
        [unnamed] O bilgisayarda henüz kontrol edilecek bir derleme geçmişi yok.
       *[other] { $computer } bilgisayarında henüz kontrol edilecek bir derleme geçmişi yok.
    }
job_store_unreadable = { -remote-builds }, derleme geçmişini okuyamadığı için başlayamıyor.
    .help = Dosyaları saklayın. Bir tanılama raporu hazırlayın ve paylaşmadan önce gözden geçirin.
low_disk_space = { $computer ->
        [here] Bu bilgisayarda derleme dosyaları için yalnızca { $free } boş yer var. Büyük dosyalar gönderilemeyebilir.
        [unnamed] Bir bilgisayarda derleme dosyaları için yalnızca { $free } boş yer var. Büyük dosyalar gönderilemeyebilir.
       *[other] { $computer } bilgisayarında derleme dosyaları için yalnızca { $free } boş yer var. Büyük dosyalar gönderilemeyebilir.
    }
    .help = En az { $minimum } boş yer kalacak şekilde yer açın.
module_not_ready = { -remote-builds } derleme başlatmaya hazır değil.
    .help = Biraz bekleyin. Sorun sürerse { -remote-builds } bölümünü yeniden başlatın.
sign_in_required = Derleme başlatmak için { -cortexkit } hesabınızda oturum açmanız gerekiyor.
    .help = Yeni derlemeler başlatmak için oturum açın.
sign_in_unconfirmed = { -remote-builds } oturumunuzu doğrulayamadı.
    .help = Ağ bağlantısını kontrol edin ve { -cortexkit } hesabınızda oturumunuzun açık olduğundan emin olun.
update_required = Derleme sunucuları bu { -remote-builds } sürümünü artık kabul etmiyor.
    .help = { -remote-builds } bölümünü güncelleyin.
vault_locked = Kasa hesap anahtarını açamadığı için yeni derlemeler başlayamıyor.
    .help = { $computer ->
        [here] Bu bilgisayarda kasanın durumuna bakın.
        [unnamed] O bilgisayarda kasanın durumuna bakın.
       *[other] { $computer } bilgisayarında kasanın durumuna bakın.
    }
