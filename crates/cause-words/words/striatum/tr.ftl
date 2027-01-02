account_check_pending = { -ai-model-routing } hesaplarınızın kontrolünü henüz bitirmedi.
    .help = { $delay ->
        [missing] Biraz sonra yeniden deneyin.
       *[other] { $delay } sonra yeniden deneyin.
    }
account_choice_changed = Bu sohbet için yapılan hesap seçimi artık geçerli değil.
    .help = İsteği gönderen programın yeniden bir hesap seçmesi gerekiyor.
account_lists_differ = Hem { -ai-model-routing } ayarlarında hem de bunu çalıştıran program için izin verilmiş bir hesap yok.
    .help = İki yerde de aynı hesaba izin verin.
account_paused = Bunun için kullanılacak hesap kısa bir süreliğine duraklatıldı.
    .help = { $delay ->
        [missing] Daha sonra yeniden deneyin.
       *[other] { $delay } sonra yeniden deneyin.
    }
account_unavailable = Hesaplarınızdan hiçbiri, seçilen modelle bunun için kullanılamıyor.
    .help = Başka bir model seçin veya bu modeli kullanabilen bir hesap ekleyin.
admission_conflict = Bir hesap seçilirken bir şeyler ters gitti. Bu bizim hatamız, sizin değil.
    .help = Aynı şey yeniden olursa nedeninin bulunabilmesi için bir tanılama raporu gönderin.
caller_not_allowed = Hesaplarınızdan hiçbirinin bunun için kullanılmasına izin yok.
    .help = Yeniden oturum açmak bunu değiştirmez. Başka bir model seçin. Aynı şey yeniden olursa nedeninin bulunabilmesi için bir tanılama raporu gönderin.
catalog_not_confirmed = İlk model listesi henüz gelmedi, bu yüzden model sunulmuyor.
    .help = { $computer ->
        [here] Bu bilgisayarın internet bağlantısını kontrol edin. Liste ardından otomatik olarak yüklenir.
        [unnamed] O bilgisayarın internet bağlantısını kontrol edin. Liste ardından otomatik olarak yüklenir.
       *[other] { $computer } bilgisayarının internet bağlantısını kontrol edin. Liste ardından otomatik olarak yüklenir.
    }
catalog_reloading = { -ai-model-routing } yeni bir model listesi yüklüyor.
    .help = Biraz sonra yeniden deneyin.
catalog_unreachable = { -model-catalog } yanıt vermiyor, bu yüzden { -ai-model-routing } model listesini kontrol edemiyor.
    .help = { $computer ->
        [here] Biraz sonra yeniden deneyin. Sorun sürerse bu bilgisayarda { -model-catalog } bölümünü yeniden başlatın.
        [unnamed] Biraz sonra yeniden deneyin. Sorun sürerse o bilgisayarda { -model-catalog } bölümünü yeniden başlatın.
       *[other] Biraz sonra yeniden deneyin. Sorun sürerse { $computer } bilgisayarında { -model-catalog } bölümünü yeniden başlatın.
    }
catalog_unreadable = Model listesinin hâlâ geçerli olup olmadığı şu anda kontrol edilemiyor, bu yüzden liste kullanılmıyor.
    .help = { $computer ->
        [here] Bir dakika sonra yeniden deneyin. Sorun sürerse bu bilgisayarda { -model-catalog } bölümünün durumuna bakın.
        [unnamed] Bir dakika sonra yeniden deneyin. Sorun sürerse o bilgisayarda { -model-catalog } bölümünün durumuna bakın.
       *[other] Bir dakika sonra yeniden deneyin. Sorun sürerse { $computer } bilgisayarında { -model-catalog } bölümünün durumuna bakın.
    }
catalog_withdrawn = Model listesi güvenlik nedeniyle geri çekildi, bu yüzden model sunulmuyor. Düzeltilmiş liste çıkınca otomatik olarak yüklenir.
    .help = Sorun sürerse güncelleme olup olmadığına bakın.
concurrent_limit = Aynı anda çok fazla istek işleniyor, bu yüzden bu istek başlayamadı.
    .help = { $delay ->
        [missing] İsteklerden biri bitince yeniden deneyin.
       *[other] { $delay } sonra yeniden deneyin.
    }
credit_exhausted = { $company ->
        [missing] Kredi bunun için yeterli değil.
       *[other] { $company } hesabınızdaki kredi bunun için yeterli değil.
    }
    .help = { $company ->
        [missing] Kredi yükleyin veya başka bir model seçin.
       *[other] Oradan kredi yükleyin veya başka bir model seçin.
    }
current_speed_unavailable = Buna aynı hızda devam edilemiyor, çünkü hesaplarınızdan hiçbiri artık bu hızı sunmuyor.
    .help = Yeniden deneyin veya başka bir hız seçin.
effort_unavailable = { $provider ->
        [missing] Seçilen modelde, bu model için ayarlanan düşünme düzeyi yok.
       *[other] Seçilen { $provider } modelinde, bu model için ayarlanan düşünme düzeyi yok.
    }
    .help = Başka bir düşünme düzeyi veya başka bir model seçin.
engine_unavailable = { $kind ->
        [missing] Resim, video ve konuşma modellerinizden hiçbiri şu anda bunu yapamıyor.
        [transcribe] Modellerinizden hiçbiri şu anda bir kaydı metne dönüştüremiyor.
        [stream_transcribe] Modellerinizden hiçbiri şu anda konuşmayı anında metne dönüştüremiyor.
        [synthesize] Modellerinizden hiçbiri şu anda metin seslendiremiyor.
        [image] Modellerinizden hiçbiri şu anda resim oluşturamıyor.
        [video] Modellerinizden hiçbiri şu anda video oluşturamıyor.
        [realtime] Modellerinizden hiçbiri şu anda sesli arama yapamıyor.
       *[other] Resim, video ve konuşma modellerinizden hiçbiri şu anda bunu yapamıyor.
    }
history_access = { -ai-model-routing } başlatılamıyor, çünkü geçmiş dosyası okunamadı.
    .help = Dosyanın ve klasörünün açılabildiğini kontrol edin.
history_check_due = { -ai-model-routing } bir sonraki başlatılışında geçmiş dosyasını denetleyecek.
history_copy_found = { -ai-model-routing } için ikinci bir geçmiş dosyası bulundu.
    .help = Bu, yeni bir geçmişin kullanılmaya başlandığı anlamına gelmez.
history_repair_pending = { -ai-model-routing } bir sonraki başlatılışında boş bir geçmişle başlayacak.
    .help = Hiçbir şeyi onarmanız gerekmiyor.
keys_withheld = { $category ->
        [llm-gateway] { -ai-model-routing } bölümünün, istekleri birçok yapay zekâ sağlayıcısına ileten OpenRouter gibi hizmetler için hangi anahtarların kayıtlı olduğunu görme izni yok.
        [media-provider] { -ai-model-routing } bölümünün resim, video ve konuşma için hangi anahtarların kayıtlı olduğunu görme izni yok.
       *[other] { -ai-model-routing } bölümünün, Anthropic gibi yapay zekâ sağlayıcıları için hangi anahtarların kayıtlı olduğunu görme izni yok.
    }
    .help = { $computer ->
        [here] Buna bu bilgisayarda, { -ai-model-routing } ayarlarında izin verin.
        [unnamed] Buna o bilgisayarda, { -ai-model-routing } ayarlarında izin verin.
       *[other] Buna { $computer } bilgisayarında, { -ai-model-routing } ayarlarında izin verin.
    }
loading_data = { -ai-model-routing } hâlâ başlatılıyor ve verilerini yüklüyor.
    .help = Biraz sonra yeniden deneyin.
loading_settings = { -ai-model-routing } hâlâ başlatılıyor ve ayarlarını yüklüyor.
    .help = Biraz sonra yeniden deneyin.
login_check_failed = { -ai-model-routing } bölümünde bir hata oluştu, bu yüzden oturumlar ve anahtarlar okunamıyor.
    .help = { -ai-model-routing } bölümünü yeniden başlatın.
login_needed = Seçilen model için kullanılabilecek bir oturum veya anahtar yok.
    .help = Birini ekleyin veya oturumunuzun açık olduğu bir model seçin.
login_without_provider = Oturumlarınızdan veya anahtarlarınızdan birinin hangi sağlayıcıya ait olduğu belli değil. Bu yüzden o kayıt üzerinden model sunulmuyor.
logins_loading = { -ai-model-routing } oturumları ve anahtarları hâlâ yüklüyor.
    .help = Biraz sonra yeniden deneyin.
logins_missing = { -ai-model-routing } kullanabileceği bir oturum veya anahtar bulamadı.
    .help = Bir yapay zekâ sağlayıcısında oturum açın veya bir anahtar kaydedin.
logins_refresh_delayed = { -ai-model-routing }, oturumlarınız ve anahtarlarınızla ilgili yeni bilgi bekliyor ve o zamana kadar daha eski bir liste kullanıyor.
    .help = Otomatik olarak yeniden denenecek.
logins_stale = { -ai-model-routing } elindeki oturum ve anahtar listesini kullanamıyor, çünkü bu liste güncel değil.
    .help = { $computer ->
        [here] Biraz sonra yeniden deneyin. Sorun sürerse { -credential-vault } bölümünün bu bilgisayarda çalıştığından ve kilidinin açık olduğundan emin olun.
        [unnamed] Biraz sonra yeniden deneyin. Sorun sürerse { -credential-vault } bölümünün o bilgisayarda çalıştığından ve kilidinin açık olduğundan emin olun.
       *[other] Biraz sonra yeniden deneyin. Sorun sürerse { -credential-vault } bölümünün { $computer } bilgisayarında çalıştığından ve kilidinin açık olduğundan emin olun.
    }
logins_unreadable = { -ai-model-routing }, { -credential-vault } bölümündeki kayıtların hepsini okuyamadı.
    .help = Okunabilenler kullanılmaya devam edebilir.
model_choice_disabled = Ayarlarınızda, seçilebilecek hiçbir modele izin verilmiyor.
    .help = Hangi modellere izin verildiğine { -ai-model-routing } ayarlarından bakın.
model_choice_invalid = { $field ->
        [missing] Bunun için seçilen model kullanılamıyor.
        [pin] Bunun için seçilen adda bir model yok.
        [pin_slot] Bunun için yapılan model seçimi kullanılamıyor.
       *[other] Bunun için seçilen model kullanılamıyor.
    }
    .help = { $field ->
        [missing] Başka bir model seçin.
        [pin] Başka bir model seçin.
        [pin_slot] { -ai-model-routing } ayarlarında yeniden bir model seçin.
       *[other] Başka bir model seçin.
    }
model_list_pending = { $module ->
        [missing] Model listesi henüz hazır değil.
       *[other] { $module } model listesini hâlâ hazırlıyor.
    }
    .help = Bir iki dakika sonra yeniden deneyin.
model_missing = { $provider ->
        [missing] Seçilen model, model listesinde yok.
       *[other] Seçilen { $provider } modeli, model listesinde yok.
    }
    .help = Başka bir model seçin.
model_not_in_plan = { $provider ->
        [missing] Hesabınız seçilen modeli kullanamıyor.
       *[other] { $provider } hesabınız seçilen modeli kullanamıyor.
    }
    .help = Başka bir model seçin veya bu modeli kullanabilen bir hesap ekleyin.
model_paused = { $provider ->
        [missing] Bunun için kullanılacak model hata verdi, bu yüzden bir süreliğine duraklatıldı.
       *[other] Bunun için kullanılacak { $provider } modeli hata verdi, bu yüzden bir süreliğine duraklatıldı.
    }
    .help = { $delay ->
        [missing] Daha sonra yeniden deneyin veya başka bir model seçin.
       *[other] { $delay } sonra yeniden deneyin veya başka bir model seçin.
    }
model_retired = { $company ->
        [missing] Seçilen model artık sunulmuyor.
       *[other] { $company } seçilen modeli artık sunmuyor.
    }
    .help = Başka bir model seçin.
no_matching_login = { $provider ->
        [missing] Oturumlarınızdan ve anahtarlarınızdan hiçbiri seçilen programla çalışmıyor.
       *[other] { $provider } için olan oturumlarınızdan ve anahtarlarınızdan hiçbiri seçilen programla çalışmıyor.
    }
    .help = Başka bir oturum veya anahtar ekleyin ya da başka bir program seçin.
no_suitable_model = Bunu yapabilecek modellerden hiçbiri şu anda kullanılamıyor.
    .help = { -ai-model-routing } ayarlarında daha fazla modele izin verin veya başka bir hesapta oturum açın.
paid_use_not_allowed = { $provider ->
        [missing] Bunu yapabilecek bir model, her kullanımı ücretli olan bir anahtar gerektiriyor. Anahtarın otomatik olarak kullanılmasına izin vermediniz, bu yüzden hiç para harcanmadı.
       *[other] Bunu yapabilecek bir model, her kullanımı ücretli olan { $provider } anahtarınızı gerektiriyor. Anahtarın otomatik olarak kullanılmasına izin vermediniz, bu yüzden hiç para harcanmadı.
    }
    .help = İsterseniz buna { -ai-model-routing } ayarlarında izin verin.
prices_pending = Modellerin fiyatları henüz yüklenmedi, bu yüzden yeni bir şey başlatılamıyor.
    .help = Biraz sonra yeniden deneyin.
program_disabled = { $computer ->
        [here] Bunun için gereken program bu bilgisayarda kapalı.
        [unnamed] Bunun için gereken program o bilgisayarda kapalı.
       *[other] Bunun için gereken program { $computer } bilgisayarında kapalı.
    }
    .help = { $module ->
        [missing] Programı açın veya başka bir program seçin.
       *[other] Programı { $module } ayarlarından açın veya başka bir program seçin.
    }
program_missing = { $computer ->
        [here] Bunun için gereken program bu bilgisayarda yüklü değil.
        [unnamed] Bunun için gereken program o bilgisayarda yüklü değil.
       *[other] Bunun için gereken program { $computer } bilgisayarında yüklü değil.
    }
    .help = Programı yükleyin veya başka bir program seçin.
project_provider_not_allowed = { $provider ->
        [missing] Bu projenin ayarları, bu görev için bu model seçimine izin vermiyor.
       *[other] Bu proje, bu görevde { $provider } kullanılmasına izin vermiyor.
    }
    .help = Projenin ayarlarında hangi sağlayıcılara izin verildiğine bakın.
project_provider_rule_unusable = { -ai-model-routing } bu projenin izin verilen sağlayıcılar listesini kullanamıyor.
    .help = Projenin ayarlarındaki listeye bakın ve düzeltin.
prompt_too_large = Bu istek, şu anda kullanılabilen modellerin okuyabileceğinden daha uzun.
    .help = Daha uzun metinleri okuyabilen bir model seçin. Mesajınız uzunsa kısaltmak da işe yarayabilir.
provider_verification_required = { $company ->
        [missing] Bu modelin sağlayıcısı önce hesabınızı doğrulamanızı istiyor.
       *[other] { $company } önce hesabınızı doğrulamanızı istiyor.
    }
    .help = { $company ->
        [missing] Oturumlarınızda ve anahtarlarınızda bu hesabı açın ve sağlayıcının yönergelerini izleyin. Ardından yeniden deneyin.
       *[other] Oturumlarınızda ve anahtarlarınızda { $company } hesabınızı açın ve sağlayıcının yönergelerini izleyin. Ardından yeniden deneyin.
    }
quality_unavailable = Şu anda kullanılabilen modellerden hiçbiri bunun için yeterince iyi değil.
    .help = { -ai-model-routing } ayarlarında daha fazla modele izin verin veya başka bir hesapta oturum açın.
quota_exhausted = { $provider ->
        [missing] Bir hesap kullanım sınırına ulaştı.
       *[other] Bir { $provider } hesabı kullanım sınırına ulaştı.
    }
    .help = { $when ->
        [missing] Sınırın sıfırlanmasını bekleyin veya başka bir model seçin.
       *[other] Bilinen bir sonraki sıfırlama: { $when }. O zamana kadar başka bir model seçebilirsiniz.
    }
quota_reserved = { $provider ->
        [missing] Aboneliğinizden kalan miktar başka işlere ayrılıyor, bu yüzden bunun için kullanılmadı. Bu sizin yaptığınız bir ayar.
       *[other] { $provider } aboneliğinizden kalan miktar başka işlere ayrılıyor, bu yüzden bunun için kullanılmadı. Bu sizin yaptığınız bir ayar.
    }
    .help = Sınırın sıfırlanmasını bekleyin, başka bir model seçin veya { -ai-model-routing } ayarlarında ayrılan payı azaltın.
quota_unknown = Aboneliğinizden ne kadar kaldığı bilinmiyor, bu yüzden abonelik şu anda kullanılmıyor.
    .help = Birkaç dakika sonra yeniden deneyin. Sorun sürerse { -usage-limits } bölümünde aboneliğinize bakın.
requested_speed_unavailable = Hesaplarınızdan hiçbiri seçilen modeli seçilen hızda kullanamıyor.
    .help = Başka bir hız seçin.
required_feature_missing = Şu anda kullanılabilen modellerden hiçbirinde bunun için gereken her şey yok.
    .help = { -ai-model-routing } ayarlarında daha fazla modele izin verin veya başka bir hesapta oturum açın.
reset_in_progress = { $provider ->
        [missing] Bu modelin sınırı doldu, bu yüzden şu anda bir sıfırlama hakkı kullanılıyor.
       *[other] { $provider } aboneliğinizde bu modelin sınırı doldu, bu yüzden şu anda bir sıfırlama hakkı kullanılıyor.
    }
    .help = Sınırlar bununla sıfırdan başlar. Biraz sonra yeniden deneyin.
runner_unavailable = { $computer ->
        [here] Bu bilgisayarda izin verilen programlardan hiçbiri bunu yapamıyor.
        [unnamed] O bilgisayarda izin verilen programlardan hiçbiri bunu yapamıyor.
       *[other] { $computer } bilgisayarında izin verilen programlardan hiçbiri bunu yapamıyor.
    }
    .help = { -model-runner } bölümünün çalıştığını kontrol edin ve { -ai-model-routing } ayarlarında hangi programlara izin verildiğine bakın.
runner_update_needed = Bu modeli çalıştıran program, harcama denetimi için çok eski, bu yüzden hiçbir şey gönderilmedi.
    .help = Güncelleme olup olmadığına bakın.
settings_check_failed = { -ai-model-routing } ayarlarından biri geçerli değil.
    .help = Bu komut hangisi olduğunu gösterir.
settings_invalid = { $previous ->
        [kept] { -ai-model-routing } ayarlarında yapılan son değişiklikte bir hata var, bu yüzden değişiklik geçerli değil. Her şey önceki ayarlarla, eskisi gibi çalışıyor.
       *[other] { -ai-model-routing } ayarlarında bir hata var, bu yüzden bu bölüm başlatılamıyor.
    }
    .help = Neyin yanlış olduğuna bakın ve düzeltin.
settings_not_delivered = { $previous ->
        [kept] { -ai-model-routing } ayarlarında yapılan son değişiklik henüz ulaşmadı, bu yüzden şimdilik geçerli değil. Her şey önceki ayarlarla, eskisi gibi çalışıyor.
       *[other] { -ai-model-routing } kendi ayarlarını henüz almadı, bu yüzden başlatılamıyor.
    }
    .help = { $previous ->
        [kept] Sorun sürerse ayarların neden ulaşmadığına bakın.
       *[other] Biraz sonra yeniden deneyin. Sorun sürerse ayarların neden ulaşmadığına bakın.
    }
settings_unreadable = { -ai-model-routing } kendi ayar dosyasını okuyamadı.
    .help = Dosyanın yerinde olduğunu ve açılabildiğini kontrol edin. { -ai-model-routing } zaten çalışıyorsa son geçerli ayarlarla devam eder.
spending_approval_pending = Bu istek için daha fazla harcama yapma izni gerekiyordu.
    .help = Onay isteğinin hâlâ cevabınızı bekleyip beklemediğine bakın.
spending_check_refused = Harcama denetimi bu isteğe izin vermedi.
    .help = Harcama ayarlarını kontrol edin.
spending_declined = Bu istek için harcama yapılmasına izin vermediniz.
spending_limit = { $until ->
        [missing] Bir harcama sınırı bu isteği engelliyor.
       *[other] Bir harcama sınırı bu isteği engelliyor. Sonraki dönemin başlangıcı: { $until }.
    }
    .help = Sınıra bakın veya sonraki harcama dönemini bekleyin.
spending_placement_changed = Harcama sınırı kontrol edildikten sonra fiyat veya anahtar değişti, bu yüzden hiçbir şey gönderilmedi.
    .help = Mesajınızı yeniden gönderin. Sınır yeniden kontrol edilecek.
spending_totals_unavailable = Diğer bilgisayarlardaki harcamalar kontrol edilemedi.
    .help = O bilgisayarların bağlantısını kontrol edin.
spending_tracker_update_needed = { -spending-tracker } bu isteği kontrol edemeyecek kadar eski, bu yüzden hiçbir şey gönderilmedi.
    .help = Güncelleme olup olmadığına bakın.
task_missing = { -ai-model-routing } bunun ne için olduğunu bilmiyor, bu yüzden bir model seçmedi. Bu bizim hatamız, sizin değil.
    .help = Biraz sonra yeniden deneyin. Sorun sürerse nedeninin bulunabilmesi için bir tanılama raporu gönderin.
task_not_allowed = Bir { -cortexkit } bölümü, kendisine ait olmayan bir iş için model istedi, bu yüzden ona model verilmedi. Bu bizim hatamız, sizin değil.
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
unrelated_journal = { $file ->
        [history] { -ai-model-routing } geçmişi denetlenemedi, çünkü başka bir veritabanından kalan bir dosya buna engel oluyor.
        [store] { -ai-model-routing } veritabanı denetlenemedi, çünkü başka bir veritabanından kalan bir dosya buna engel oluyor.
       *[other] { -ai-model-routing } veritabanlarından biri denetlenemedi, çünkü başka bir veritabanından kalan bir dosya buna engel oluyor.
    }
    .help = { -ai-model-routing } bir sonraki başlatılışında bu dosyayı kendiliğinden kenara taşır.
usage_check_failed = { -ai-model-routing } bölümünde bir hata oluştu, bu yüzden kullanım sınırları okunamıyor.
    .help = { -ai-model-routing } bölümünü yeniden başlatın.
usage_stale = { -ai-model-routing }, 15 dakikadan uzun süredir { -usage-limits } bölümünden yeni sayı almadı.
    .help = Model seçilmeye devam ediyor, ama bir sınırdan ne kadar kaldığı bilinmeyebilir.
usage_unreachable = { -ai-model-routing }, { -usage-limits } bölümünden en son sayıları alamadı.
    .help = Otomatik olarak yeniden denenecek.
