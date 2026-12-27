account_not_enabled = { -remote-builds } bu hesapta kullanılamıyor.
    .help = Erişimi olan bir hesapla oturum açın.
account_unavailable = Hesap hizmeti { -remote-builds } için oturumunuzu doğrulayamadı.
    .help = Ağ bağlantısını kontrol edin. { -remote-builds } denemeye devam edecek.
build_service_unavailable = Derleme hizmeti kullanılamıyor. Yeni derlemeler başlayamıyor.
    .help = Ağ bağlantısını kontrol edin. { -remote-builds } hesabınızı kontrol etmek için yeniden deneyecek. Bu kontrol, çalışmakta olan derlemeleri durdurmaz.
checking_sign_in = { -remote-builds } oturumunuzu kontrol ediyor.
    .help = Bu kontrol, çalışmakta olan derlemeleri durdurmaz.
clock_behind = { $computer ->
        [here] Bu bilgisayarın saati geri kaldığı için yeni derlemeler başlayamıyor.
        [unnamed] Bir bilgisayarın saati geri kaldığı için orada yeni derlemeler başlayamıyor.
       *[other] { $computer } bilgisayarının saati geri kaldığı için orada yeni derlemeler başlayamıyor.
    }
    .help = Tarihi ve saati düzeltin.
job_records_kept = Ana dosya bulunamadığı için { -remote-builds } yeni bir derleme geçmişi başlattı.
    .help = Kalan dosyalar raporda gösterilen klasörde. Eski kayıtlara ihtiyacınız varsa bu dosyaları saklayın.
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
    .help = Dosyaları saklayın ve destek ekibine bir tanılama raporu gönderin.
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
vault_locked = Kasa kilitliyken yeni derlemeler başlayamaz.
    .help = Kasanın kilidini açın.
