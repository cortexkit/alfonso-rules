cannot_read_data = { -model-catalog } kendi verilerini açmaya yetkili değil, bu yüzden model sunamıyor.
    .help = Kullanıcı hesabınızın bu dosyaları açıp değiştirebildiğini kontrol edin. Ardından { -model-catalog } bölümünü yeniden başlatın.
catalog_installing = Katalog kontrol edilip yükleniyor. Bu iş bitene kadar { -model-catalog } model sunamaz.
    .help = 15 dakikadan uzun sürerse { -model-catalog } bölümünü yeniden başlatın.
catalog_problem = { -model-catalog } kataloğunda bir sorun buldu. Otomatik olarak kontrol etmeye devam ediyor.
    .help = Sorun sürerse { -model-catalog } bölümünü yeniden başlatın.
catalog_rechecking = Katalog yeniden kontrol ediliyor. Modellerinizi kullanmaya devam edebilirsiniz.
    .help = 15 dakikadan uzun sürerse { -model-catalog } bölümünü yeniden başlatın.
catalog_reloaded = { -model-catalog } kendi verilerinde bir hata buldu ve kataloğu yeniden yükledi.
    .help = Kendi verdiğiniz puanlarda eksik olup olmadığına bakın.
catalog_trust_problem = { -model-catalog } kataloğa hâlâ güvenilip güvenilemeyeceğini kontrol edemedi. Otomatik olarak denemeye devam ediyor.
    .help = Sorun sürerse { -model-catalog } bölümünü yeniden başlatın.
catalog_update_slow = Katalog güncellemesi her zamankinden uzun sürüyor. Modellerinizi kullanmaya devam edebilirsiniz.
    .help = 15 dakikadan uzun sürerse { -model-catalog } bölümünü yeniden başlatın.
catalog_update_unusable = { -model-catalog } en son katalog güncellemesini kullanamadı. Otomatik olarak denemeye devam ediyor.
    .help = Bir günden uzun sürerse daha yeni bir sürüm olup olmadığına bakın.
catalog_withdrawn = Bu katalog güvenlik nedeniyle geri çekildi, bu yüzden model sunulmuyor. Düzeltilmiş katalog çıkınca otomatik olarak yüklenir.
checking = { -model-catalog } yeni model ve fiyat olup olmadığına bakıyor. Mevcut modellerinizi kullanmaya devam edebilirsiniz.
checks_stopped = { -model-catalog } artık yeni model ve fiyat olup olmadığına bakmıyor. Mevcut modellerinizi kullanmaya devam edebilirsiniz.
    .help = { -model-catalog } bölümünü yeniden başlatın.
clock_behind = { $computer ->
        [here] Bu bilgisayarın saati { $behind } geri kalmış, bu yüzden yeni fiyatlar burada geç uygulanabilir.
        [unnamed] Bir bilgisayarın saati { $behind } geri kalmış, bu yüzden yeni fiyatlar orada geç uygulanabilir.
       *[other] { $computer } bilgisayarının saati { $behind } geri kalmış, bu yüzden yeni fiyatlar orada geç uygulanabilir.
    }
    .help = Saati ayarlayın.
clock_or_certificate_date = { $computer ->
        [here] { -model-catalog } bağlanamıyor. Bu bilgisayarın tarihi veya saati yanlış olabilir.
        [unnamed] { -model-catalog } bağlanamıyor. O bilgisayarın tarihi veya saati yanlış olabilir.
       *[other] { -model-catalog } bağlanamıyor. { $computer } bilgisayarının tarihi veya saati yanlış olabilir.
    }
    .help = Tarihi ve saati ayarlayın. Ardından bağlantı otomatik olarak kurulur.
connection_not_secure = { -model-catalog } güvenli bir bağlantı kuramıyor.
    .help = Bu ağın bir oturum açma sayfası varsa onu tarayıcınızda açın. Şirket ağındaysanız bilgi işlem ekibiniz yardımcı olabilir.
could_not_start = { -model-catalog } başlatılamadı, bu yüzden model sunamıyor.
    .help = { -model-catalog } bölümünü yeniden başlatın.
data_damaged = { -model-catalog } verileri bozulmuş olabilir.
    .help = Bir yedeği geri yükleyin veya boş verilerle başlayın. Katalog otomatik olarak yeniden yüklenir. Yedekten yalnızca kendi puanlarınız, işaretleriniz ve düzeltmeleriniz gelir.
data_damaged_closed = { -model-catalog } verileri bozulmuş, bu yüzden model sunulamıyor.
    .help = Bir yedeği geri yükleyin veya boş verilerle başlayın. Katalog otomatik olarak yeniden yüklenir. Yedekten yalnızca kendi puanlarınız, işaretleriniz ve düzeltmeleriniz gelir.
data_from_newer_version = { -model-catalog } sürümü verilerinden daha eski, bu yüzden model sunamıyor.
    .help = En yeni sürümü yükleyin.
data_wont_open = { -model-catalog } şu anda verilerini açamıyor, bu yüzden model sunamıyor. Otomatik olarak denemeye devam ediyor.
    .help = Sorun sürerse diskte boş yer olup olmadığına bakın veya bilgisayarı yeniden başlatın.
disk_full = Diskte yeni modeller ve fiyatlar için yeterli yer yok.
    .help = Biraz yer açın. Ardından otomatik olarak yeniden denenecek.
disk_full_closed = Disk dolu, bu yüzden { -model-catalog } başlayamıyor ve model sunamıyor.
    .help = Biraz yer açın. Bir dakika içinde otomatik olarak başlar.
file_not_saved = { -model-catalog } dosyalarından birini kaydedemiyor. Otomatik olarak denemeye devam ediyor.
    .help = Kullanıcı hesabınızın veri klasöründeki dosyaları değiştirebildiğini kontrol edin.
first_catalog_loading = Katalog ilk kez yükleniyor. Modeller genellikle bir dakika içinde hazır olur.
news_delayed = Modeller ve fiyatlarla ilgili yenilikler şu anda diğer CortexKit bölümlerine biraz geç ulaşabilir.
own_entries_not_backed_up = Kendi puanlarınız, işaretleriniz ve düzeltmeleriniz şu anda yedeklenmiyor olabilir.
    .help = Diskte boş yer olduğunu ve kullanıcı hesabınızın { -model-catalog } dosyalarını değiştirebildiğini kontrol edin. Ardından { -model-catalog } bölümünü yeniden başlatın.
price_history_delayed = Güncel modeller ve fiyatlar burada, ancak fiyat geçmişi henüz gelmedi. { -model-catalog } otomatik olarak denemeye devam ediyor.
proxy_unreachable = { -model-catalog } bu ağın proxy sunucusundan geçemiyor.
    .help = Ayarlardaki proxy adresini kontrol edin. Şirket ağındaysanız bilgi işlem ekibiniz yardımcı olabilir.
restore_needs_update = Yedekteki veriler daha yeni bir { -model-catalog } sürümünden geliyor, bu sürüm onları kullanamıyor. Önceki verileriniz geri getiriliyor.
    .help = En yeni sürümü yükleyin, ardından geri yüklemeyi yeniden deneyin.
restore_not_confirmed = { -model-catalog } yedekteki verileri kullanmaya başladı, ama geri yüklemeyi tamamlayamıyor. Otomatik olarak denemeye devam ediyor.
    .help = Kullanıcı hesabınızın { -model-catalog } dosyalarını değiştirebildiğini kontrol edin.
restore_unreadable = { -model-catalog } yedekteki verileri kullanamıyor. Önceki verileriniz geri getiriliyor.
server_answer_unusable = { -model-catalog } sunucudan işe yarar bir yanıt alamıyor. Otomatik olarak denemeye devam ediyor.
    .help = Bu ağın bir oturum açma sayfası varsa onu tarayıcınızda açın. Yoksa beklemeniz yeterli.
server_unreachable = { -model-catalog } sunucuya ulaşamıyor. Otomatik olarak denemeye devam ediyor.
    .help = İnternet bağlantınızı kontrol edin. Başka web siteleri açılıyorsa beklemeniz yeterli.
starting = { -model-catalog } başlatılıyor. Modeller birazdan hazır olur.
vault_locked = { -credential-vault } kilitli, bu yüzden { -model-catalog } kataloğunu denetleyemiyor ve hiçbir model sunmuyor.
    .help = { $computer ->
        [here] Bu bilgisayarda oturum açın veya kasanın kilidini açın. Modeller ardından kendiliğinden geri gelir.
        [unnamed] O bilgisayarda oturum açın veya kasanın kilidini açın. Modeller ardından kendiliğinden geri gelir.
       *[other] { $computer } bilgisayarında oturum açın veya kasanın kilidini açın. Modeller ardından kendiliğinden geri gelir.
    }
vault_not_answering = { -model-catalog }, { -credential-vault } bölümünü bekliyor. Kasa yanıt verene kadar hiçbir model sunmuyor.
    .help = Sorun sürerse { -credential-vault } bölümünü veya bilgisayarı yeniden başlatın.
