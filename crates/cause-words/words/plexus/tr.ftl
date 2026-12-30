certificate_expired = { $services ->
        [missing] Bu hizmetin sertifikasının süresi dolmuş veya henüz başlamamış.
        [one] { $services } hizmetine ulaşılamıyor. Bir sertifikanın süresi dolmuş veya henüz başlamamış.
       *[other] Bir sertifikanın süresi dolduğu veya henüz başlamadığı için şu hizmetlere ulaşılamıyor: { $services }.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın tarihinin ve saatinin doğru olduğunu kontrol edin.
        [unnamed] O bilgisayarın tarihinin ve saatinin doğru olduğunu kontrol edin.
       *[other] { $computer } bilgisayarının tarihinin ve saatinin doğru olduğunu kontrol edin.
    }
certificate_untrusted = { $services ->
        [missing] Bu hizmetin sertifikasına güvenilmediği için bağlantı kurulamıyor.
        [one] Bir sertifikaya güvenilmediği için { $services } hizmetine ulaşılamıyor.
       *[other] Bir sertifikaya güvenilmediği için şu hizmetlere ulaşılamıyor: { $services }.
    }
    .help = { $computer ->
        [here] Ağınız veya bir antivirüs programı bağlantıların içine bakıyorsa bu bilgisayarın onun sertifikasına da güvenmesi gerekir.
        [unnamed] Ağınız veya bir antivirüs programı bağlantıların içine bakıyorsa o bilgisayarın onun sertifikasına da güvenmesi gerekir.
       *[other] Ağınız veya bir antivirüs programı bağlantıların içine bakıyorsa { $computer } bilgisayarının onun sertifikasına da güvenmesi gerekir.
    }
certificate_wrong_host = { $services ->
        [missing] Bu hizmetin yerine başka bir sunucu yanıt verdi.
        [one] Başka bir sunucu yanıt verdiği için { $services } hizmetine ulaşılamıyor.
       *[other] Başka bir sunucu yanıt verdiği için şu hizmetlere ulaşılamıyor: { $services }.
    }
    .help = Adresi kontrol edin veya ağınızı yöneten kişiye sorun.
proxy_refused = { $services ->
        [missing] Ağınızın proxy sunucusu bu bağlantıya izin vermiyor.
        [one] Ağınızın proxy sunucusu { $services } bağlantılarına izin vermiyor.
       *[other] Ağınızın proxy sunucusu şu hizmetlere bağlanmaya izin vermiyor: { $services }.
    }
    .help = Ağınızı yöneten kişiden buna izin vermesini isteyin.
proxy_sign_in = { $services ->
        [missing] Ağınızın proxy sunucusu oturum açılmasını istiyor, bu yüzden bağlantı kurulamıyor.
        [one] Ağınızın proxy sunucusu oturum açılmasını istiyor, bu yüzden { $services } hizmetine ulaşılamıyor.
       *[other] Ağınızın proxy sunucusu oturum açılmasını istiyor, bu yüzden şu hizmetlere ulaşılamıyor: { $services }.
    }
    .help = Ağınızı yöneten kişiden, { -cortexkit } bağlantılarını oturum açılmadan geçirmesini isteyin.
proxy_unreachable = { $services ->
        [missing] Ağınızın proxy sunucusu yanıt vermiyor, bu yüzden bağlantı kurulamıyor.
        [one] Ağınızın proxy sunucusu yanıt vermiyor, bu yüzden { $services } hizmetine ulaşılamıyor.
       *[other] Ağınızın proxy sunucusu yanıt vermiyor, bu yüzden şu hizmetlere ulaşılamıyor: { $services }.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın ağ ayarlarındaki proxy adresini kontrol edin veya ağınızı yöneten kişiye sorun.
        [unnamed] O bilgisayarın ağ ayarlarındaki proxy adresini kontrol edin veya ağınızı yöneten kişiye sorun.
       *[other] { $computer } bilgisayarının ağ ayarlarındaki proxy adresini kontrol edin veya ağınızı yöneten kişiye sorun.
    }
sign_in_elsewhere = { $services ->
        [missing] Bu oturum, şu anda ulaşılamayan başka bir bilgisayarınızda saklanıyor.
        [one] { $services } oturumu, şu anda ulaşılamayan başka bir bilgisayarınızda saklanıyor.
       *[other] Şu hizmetlerin oturumları, şu anda ulaşılamayan başka bir bilgisayarınızda saklanıyor: { $services }.
    }
    .help = O bilgisayar açıldığında yeniden çalışır.

asks_each_time = { $tool ->
        [missing] Bu araç bir şeyleri silebilir veya bozabilir, bu yüzden her seferinde size soruyor.
       *[other] { $tool } aracı bir şeyleri silebilir veya bozabilir, bu yüzden her seferinde size soruyor.
    }
busy = { -service-connections } şu anda çok meşgul.
    .help = Biraz sonra yeniden deneyin.
catching_up = { $computer ->
        [here] Bu bilgisayar, diğer bilgisayarlarınızdaki izinleri hâlâ alıyor.
        [unnamed] O bilgisayar, diğer bilgisayarlarınızdaki izinleri hâlâ alıyor.
       *[other] { $computer }, diğer bilgisayarlarınızdaki izinleri hâlâ alıyor.
    }
    .help = Birkaç dakika sonra yeniden deneyin.
changed_meanwhile = Bu arada bir şeyler değişti, bu yüzden hiçbir şey yapılmadı.
    .help = Yeniden bakıp baştan karar verin.
check_not_completed = Siz olduğunuz doğrulanmadığı için hiçbir şey değiştirilmedi.
connection_gone = Bu bağlantı artık yok.
destination_unusable = { $kind ->
        [email] Bu, burada kullanılabilecek bir e-posta adresi veya alan adı değil.
        [web_host] Bu, burada kullanılabilecek bir web sitesi adresi değil.
       *[other] Bu burada kullanılamaz.
    }
device_unknown = { $computer ->
        [here] Bu bilgisayar cihazınızı henüz tanımıyor.
        [unnamed] O bilgisayar cihazınızı henüz tanımıyor.
       *[other] { $computer } cihazınızı henüz tanımıyor.
    }
    .help = Birkaç dakika sonra yeniden deneyin. İkisinin de çevrim içi olması gerekiyor.
email_allowed_on_card = E-posta göndermeye buradan izin verilemez.
    .help = Bir e-postanın onay kartında izin verin veya burada yasaklayın.
fonso_gone = { $fonso ->
        [missing] Bu Fonso artık yok.
        [unnamed] Bu Fonso artık yok.
       *[other] { $fonso } artık yok.
    }
fonsos_unavailable = { -fonsos-and-projects } yanıt vermiyor, bu yüzden Fonso listeniz gösterilemiyor.
    .help = Biraz sonra yeniden deneyin.
forbidden_everywhere = { $target ->
        [missing] Bunu tüm bilgisayarlarınızda yasakladınız.
       *[other] Bunu tüm bilgisayarlarınızda yasakladınız: { $target }.
    }
    .help = Önce bu yasağı kaldırın.
forbidden_here = { $target ->
        [missing] Bunu yasakladınız.
       *[other] Bunu yasakladınız: { $target }.
    }
    .help = Önce bu yasağı kaldırın.
keys_not_allowed = { -service-connections } bölümünün kasadaki anahtarlarınızı görme izni yok.
    .help = { -service-connections } bölümünün izinlerine bakın.
key_gone = Seçtiğiniz anahtar artık yok.
    .help = Başka bir anahtar seçin veya bunu yeniden kaydedin.
keys_unavailable = { -credential-vault } yanıt vermiyor, bu yüzden anahtarlarınız okunamıyor.
    .help = Biraz sonra yeniden deneyin.
local_program_changed = Siz baktıktan sonra bu programın ayarları değişti.
    .help = İzin vermeden önce yeniden bakın.
limited_to_assigned_mail = Bu Fonso yalnızca ona atadığınız e-postaları okuyabilir.
local_program_gone = Bu program artık ayarlarda yok.
local_programs_failed = { $computer ->
        [here] { -cortexkit } içindeki bir hata yüzünden bu bilgisayarda araç sunan programlar gösterilemiyor.
        [unnamed] { -cortexkit } içindeki bir hata yüzünden o bilgisayarda araç sunan programlar gösterilemiyor.
       *[other] { -cortexkit } içindeki bir hata yüzünden { $computer } bilgisayarında araç sunan programlar gösterilemiyor.
    }
    .help = Daha yeni bir sürüm olup olmadığına bakın.
local_programs_unavailable = { $computer ->
        [here] { -cortexkit }, bu bilgisayarda araç sunan programları başlatan parçaya ulaşamıyor.
        [unnamed] { -cortexkit }, o bilgisayarda araç sunan programları başlatan parçaya ulaşamıyor.
       *[other] { -cortexkit }, { $computer } bilgisayarında araç sunan programları başlatan parçaya ulaşamıyor.
    }
    .help = Biraz sonra yeniden deneyin.
only_on_this_computer = { $computer ->
        [here] Bu yalnızca bu bilgisayardaki Alfonso uygulamasında yapılabilir.
        [unnamed] Bu yalnızca o bilgisayardaki Alfonso uygulamasında yapılabilir.
       *[other] Bu yalnızca { $computer } bilgisayarındaki Alfonso uygulamasında yapılabilir.
    }
permission_outdated = Onayladığınız şey artık güncel değil, bu yüzden hiçbir şeye izin verilmedi.
    .help = Yeniden açıp bir kez daha onaylayın.
plugin_gone = { $plugin ->
        [missing] Bu eklenti artık yüklü değil.
       *[other] { $plugin } eklentisi artık yüklü değil.
    }
public_mail_domain = { $domain } üzerinde herkes bir adres alabilir, bu yüzden tamamına izin verilemez.
    .help = Bunun yerine tek tek adreslere izin verin.
server_already_added = Bu sunucu zaten ekli.
server_name_taken = Eklediğiniz başka bir sunucu bu adı taşıyor.
    .help = Başka bir ad seçin.
shared_permissions_wait = { -connected-devices } son başlatmadan beri yanıt vermediği için birden fazla bilgisayarda geçerli olmak üzere verdiğiniz izinler şu anda bu bilgisayarda geçerli değil.
shared_permissions_full = Tüm bilgisayarlarınızda geçerli olan bir izin için daha yer yok.
    .help = Artık ihtiyaç duymadığınız izinleri geri alın.
too_many_rules = Bu hizmet için gösterilebilecek olandan fazla kural var.
    .help = Artık ihtiyaç duymadığınız kuralları kaldırın.
tool_changed = Hizmet bu arada { $tool } aracını değiştirdi.
    .help = İzin vermeden önce yeniden bakın.
tool_gone = Hizmet artık { $tool } aracını sunmuyor.
tool_off = { $tool ->
        [missing] Bu araç kapalı, bu yüzden izin verilecek bir şey yok.
       *[other] { $tool } aracı kapalı, bu yüzden izin verilecek bir şey yok.
    }
    .help = Önce aracı açın.
tool_returns_secrets = { $tool } aracı parola veya anahtar verdiği için ona izin verilemez.

plugin_conflicts = { $other ->
        [missing] { $name ->
                [missing] Bu eklentinin kullandığı bir ad zaten alınmış.
               *[other] Bu eklentinin kullandığı ad zaten alınmış: { $name }.
            }
       *[other] { $name ->
                [missing] { $other } eklentisi, bir araç için aynı adı zaten kullanıyor.
               *[other] { $other } eklentisi { $name } adını zaten kullanıyor.
            }
    }
    .help = { $other ->
        [missing] Adı yalnızca eklentinin yayıncısı değiştirebilir.
       *[other] Önce { $other } eklentisini kaldırın.
    }
plugin_damaged = Bu eklentinin dosyaları, yayıncısının imzaladığı dosyalar değil, bu yüzden eklenti yüklenmiyor.
    .help = Daha sonra yeniden deneyin.
plugin_invalid = Bu eklentide yalnızca yayıncısının düzeltebileceği bir hata var.
plugin_review_slow = Bu eklentiyi kontrol etmek çok uzun sürdü.
    .help = Yeniden deneyin.
plugin_unreadable = Bu eklentinin dosyaları okunamadı.
    .help = Biraz sonra yeniden deneyin.
sign_in_only_cortexkit = Bu tür bir oturumu şimdilik yalnızca { -cortexkit } eklentileri kullanabilir.
too_many_fonsos = Fonso sayınız, tek bir soruda listelenebilecek olandan fazla.
    .help = Artık ihtiyaç duymadığınız Fonsoları emekli edin.
too_many_plugins = Bir kerede yüklenemeyecek kadar çok eklenti seçildi.
    .help = Daha az eklenti seçin.

answer_not_passed_on = { $computer ->
        [here] { -connected-devices } bir saatten uzun süredir bilgi iletmediği için diğer bilgisayarlarınız bu bilgisayarda hangi izinlerin geçerli olduğunu göremiyor.
        [unnamed] { -connected-devices } bir saatten uzun süredir bilgi iletmediği için diğer bilgisayarlarınız o bilgisayarda hangi izinlerin geçerli olduğunu göremiyor.
       *[other] { -connected-devices } bir saatten uzun süredir bilgi iletmediği için diğer bilgisayarlarınız { $computer } bilgisayarında hangi izinlerin geçerli olduğunu göremiyor.
    }
    .help = { -connected-devices } bölümünün çalışıp çalışmadığına bakın.
bot_app_inactive = GitHub botu { $bot } henüz kullanılamıyor, çünkü oturumu etkin değil.
    .help = Botun GitHub uygulaması silindiyse Fonso için yeni bir bot ekleyin.
bot_has_several_apps = { $fonso ->
        [unnamed] GitHub botu { $bot } henüz kullanılamıyor. Aynı Fonso için birden fazla yeni bot var, oysa her Fonso yalnızca bir bot kullanabilir.
       *[other] GitHub botu { $bot } henüz kullanılamıyor. { $fonso } için birden fazla yeni bot var, oysa her Fonso yalnızca bir bot kullanabilir.
    }
    .help = İstemediğiniz botları silin.
bot_has_several_owners = { $fonso ->
        [unnamed] Bir Fonso için kullanılan GitHub botunun birden fazla sahibin depolarında izinleri var ({ $owners }), bu yüzden botta hiçbir şey değişmiyor.
       *[other] { $fonso } için kullanılan GitHub botunun birden fazla sahibin depolarında izinleri var ({ $owners }), bu yüzden botta hiçbir şey değişmiyor.
    }
    .help = Artık doğru olmayan izinleri geri alın. O zamana kadar bot şu anki izinlerini korur.
bot_home_unknown = { $computer ->
        [here] En az bir GitHub botu bu bilgisayardan yazamıyor, çünkü { -cortexkit } bota sahip Fonsonun hangi bilgisayarda olduğunu bilmiyor. Geçen süre: { $for }.
        [unnamed] En az bir GitHub botu o bilgisayardan yazamıyor, çünkü { -cortexkit } bota sahip Fonsonun hangi bilgisayarda olduğunu bilmiyor. Geçen süre: { $for }.
       *[other] En az bir GitHub botu { $computer } bilgisayarından yazamıyor, çünkü { -cortexkit } bota sahip Fonsonun hangi bilgisayarda olduğunu bilmiyor. Geçen süre: { $for }.
    }
    .help = Bu genellikle kendiliğinden düzelir. Düzelmezse { -cortexkit } hizmetini yeniden başlatın.
bot_identity_taken = { $computer ->
        [here] GitHub botu { $bot } kullanılamıyor, çünkü bu bilgisayarda aynı kimliğe sahip bir bot zaten var.
        [unnamed] GitHub botu { $bot } kullanılamıyor, çünkü o bilgisayarda aynı kimliğe sahip bir bot zaten var.
       *[other] GitHub botu { $bot } kullanılamıyor, çünkü { $computer } bilgisayarında aynı kimliğe sahip bir bot zaten var.
    }
    .help = İstemediğiniz botu silin.
bot_is_second = { $fonso ->
        [unnamed] GitHub botu { $bot } kullanılamıyor. Aynı Fonso için zaten { $other } var ve her Fonso yalnızca bir bot kullanabilir.
       *[other] GitHub botu { $bot } kullanılamıyor. { $fonso } için zaten { $other } var ve her Fonso yalnızca bir bot kullanabilir.
    }
    .help = İstemediğiniz botu silin.
bot_permissions_waiting = { $computer ->
        [here] GitHub botlarına verilen yeni izinler bu bilgisayarda henüz geçerli değil.
        [unnamed] GitHub botlarına verilen yeni izinler o bilgisayarda henüz geçerli değil.
       *[other] GitHub botlarına verilen yeni izinler { $computer } bilgisayarında henüz geçerli değil.
    }
    .help = Sorun sürerse { -cortexkit } kendini denetlesin. Daha önce verdiğiniz izinler geçerliliğini korur.
bus_unreachable = { -service-connections }, { -message-bus } bölümüne ulaşamıyor. Geçen süre: { $for }. Fonso bildirimleri gecikecek.
    .help = Sorun sürerse { -cortexkit } kendini denetlesin.
denial_not_passed_on = Koyduğunuz bir yasak diğer bilgisayarlarınızda henüz geçerli olmayabilir, çünkü { -connected-devices } bunu iletmedi.
    .help = { -connected-devices } bölümünün çalışıp çalışmadığına bakın. Yasak iletilene kadar bunu doğrudan diğer bilgisayarlarda yasaklayın.
fault_recovered = { -service-connections } bir hatayla karşılaştı ve bunu kendisi düzeltti.
github_app_sign_in = { -cortexkit } için kullanılan GitHub uygulaması artık bağlı değil, bu yüzden GitHub bildirimleri gelmiyor.
    .help = GitHub bağlantısını yeniden kurun.
github_key_sign_in = { $repositories ->
        [missing] GitHub, kayıtlı anahtarı artık kabul etmiyor, bu yüzden hiçbir Fonso başarısız bir derlemenin günlüğünü okuyamıyor.
        [one] GitHub, kayıtlı anahtarı artık kabul etmiyor, bu yüzden { $repositories } deposundan haber alınamıyor.
       *[other] GitHub, kayıtlı anahtarı artık kabul etmiyor, bu yüzden şu depolardan haber alınamıyor: { $repositories }.
    }
    .help = Yeni bir anahtar kaydedin.
hub_unreachable = { $computer ->
        [here] GitHub bildirimleri bu bilgisayara ulaşamıyor. Geçen süre: { $for }. Bildirimler daha sonra gelecek.
        [unnamed] GitHub bildirimleri o bilgisayara ulaşamıyor. Geçen süre: { $for }. Bildirimler daha sonra gelecek.
       *[other] GitHub bildirimleri { $computer } bilgisayarına ulaşamıyor. Geçen süre: { $for }. Bildirimler daha sonra gelecek.
    }
    .help = Sorun sürerse { -cortexkit } kendini denetlesin.
newer_version_for_denial = { $computer ->
        [here] Başka bir bilgisayarda koyduğunuz bir yasak bu bilgisayarda okunamıyor, bu yüzden burada geçerli değil.
        [unnamed] Koyduğunuz bir yasak bir bilgisayarda okunamıyor, bu yüzden orada geçerli değil.
       *[other] Başka bir bilgisayarda koyduğunuz bir yasak { $computer } bilgisayarında okunamıyor, bu yüzden orada geçerli değil.
    }
    .help = { -service-connections } bölümünü güncelleyin.
newer_version_for_device = { $computer ->
        [here] Cihazlarınızdan veya bilgisayarlarınızdan biri bu bilgisayarda doğrulanamıyor.
        [unnamed] Cihazlarınızdan veya bilgisayarlarınızdan biri o bilgisayarda doğrulanamıyor.
       *[other] Cihazlarınızdan veya bilgisayarlarınızdan biri { $computer } bilgisayarında doğrulanamıyor.
    }
    .help = { $computer ->
        [here] { -service-connections } bölümünü güncelleyin. O zamana kadar, söz konusu cihazla onayladığınız yeni izinler burada geçerli olmaz. Önceki izinler geçerliliğini korur.
        [unnamed] { -service-connections } bölümünü güncelleyin. O zamana kadar, söz konusu cihazla onayladığınız yeni izinler orada geçerli olmaz. Önceki izinler geçerliliğini korur.
       *[other] { -service-connections } bölümünü güncelleyin. O zamana kadar, söz konusu cihazla onayladığınız yeni izinler orada geçerli olmaz. Önceki izinler geçerliliğini korur.
    }
not_watching = Hiçbir bilgisayarınız GitHub üzerindeki değişiklikleri izlemiyor, bu yüzden oradan bildirim gelmiyor.
    .help = Bu durum bir dakikadan uzun sürerse GitHub üzerindeki değişiklikleri izleyecek bilgisayarı seçin ve komutu o bilgisayarın kendisinde çalıştırın.
notices_failing = Fonso bildirimleri şu anda iletilemiyor. Otomatik olarak yeniden denenecek.
notices_skipped = { $count ->
        [one] Bir bildirim iletilemediği için atlandı.
       *[other] { $count } bildirim iletilemediği için atlandı.
    }
notices_stopped = Fonso bildirimleri artık iletilmiyor.
    .help = { -service-connections } bölümünü yeniden başlatın.
reading_fails = { $subject ->
        [builds] { $repositories ->
                [one] { $repositories } deposunun derlemeleri GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor.
               *[other] Şu depoların derlemeleri GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor: { $repositories }.
            }
        [issues] { $repositories ->
                [one] { $repositories } deposunun “issue” kayıtları GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor.
               *[other] Şu depoların “issue” kayıtları GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor: { $repositories }.
            }
        [pull_requests] { $repositories ->
                [one] { $repositories } deposunun “pull request” kayıtları GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor.
               *[other] Şu depoların “pull request” kayıtları GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor: { $repositories }.
            }
        [releases] { $repositories ->
                [one] { $repositories } deposunun yayımlanan sürümleri GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor.
               *[other] Şu depoların yayımlanan sürümleri GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor: { $repositories }.
            }
       *[other] { $repositories ->
                [one] { $repositories } deposunun bazı bilgileri GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor.
               *[other] Şu depoların bazı bilgileri GitHub üzerinde okunamıyor, bu yüzden bunlarla ilgili bildirim gelmiyor: { $repositories }.
            }
    }
    .help = Her saat yeniden denenir. Sorun sürerse kayıtlı anahtarın GitHub üzerinde bir izni eksik olabilir.
relay_not_for_account = Hesabınız GitHub bildirimlerini { -cortexkit } üzerinden almıyor.
    .help = GitHub bağlantısını yeniden kurun.
relay_replaced = GitHub bildirimlerini artık başka bir bilgisayarınız alıyor.
relay_sign_in = { -cortexkit }, GitHub bildirimleri için açılan oturumu artık kabul etmiyor.
    .help = GitHub bağlantısını yeniden kurun.
relay_silent = GitHub bildirimleri şu anda hemen gelmiyor. Bunun yerine birkaç dakikada bir kontrol ediliyor.
relay_unreachable = GitHub bildirimleri şu anda alınamıyor.
    .help = Otomatik olarak yeniden denenecek. Bildirimler en fazla 7 gün bekler. Daha sonra kaybolur.
removal_not_passed_on = Geri aldığınız bir izin diğer bilgisayarlarınızda hâlâ geçerli olabilir, çünkü { -connected-devices } bunu bir saatten uzun süredir iletmedi.
    .help = { -connected-devices } bölümünün çalışıp çalışmadığına bakın. Bu iletilene kadar izni doğrudan diğer bilgisayarlarda geri alın.
repositories_unknown = { $repositories ->
        [one] “GitHub Actions” bağlantısı kaldırıldığı için { $repositories } deposu izlenemiyor.
       *[other] “GitHub Actions” bağlantısı kaldırıldığı için şu depolar izlenemiyor: { $repositories }.
    }
    .help = Kayıtlı GitHub anahtarını kaldırıp yeniden kaydedin.
repositories_unreadable = { $repositories ->
        [one] Kayıtlı GitHub anahtarı { $repositories } deposunu okuyamıyor, bu yüzden oradan bildirim gelmiyor.
       *[other] Kayıtlı GitHub anahtarı şu depoları okuyamıyor, bu yüzden oralardan bildirim gelmiyor: { $repositories }.
    }
    .help = Bu anahtara GitHub üzerinde erişim verin veya başka bir anahtar kaydedin.
service_changed_tools = { $affects ->
        [notices] { $service }, { -service-connections } için gerekli bir şeyi değiştirdi, bu yüzden oradan gelen bazı bildirimler ulaşmıyor.
        [code_search] { $service }, { -service-connections } için gerekli bir şeyi değiştirdi, bu yüzden herkese açık kodda arama çalışmıyor.
       *[other] { $service }, { -service-connections } için gerekli bir şeyi değiştirdi, bu yüzden onunla web araması çalışmıyor.
    }
    .help = { -service-connections } bölümünü güncelleyin.
service_lost_tools = { $affects ->
        [notices] { $service }, { -service-connections } için gerekli bir şeyi şu anda sunmuyor, bu yüzden oradan gelen bazı bildirimler ulaşmıyor.
        [code_search] { $service }, { -service-connections } için gerekli bir şeyi şu anda sunmuyor, bu yüzden herkese açık kodda arama çalışmıyor.
       *[other] { $service }, { -service-connections } için gerekli bir şeyi şu anda sunmuyor, bu yüzden onunla web araması çalışmıyor.
    }
sign_in_broken = { $services ->
        [one] { $services } oturumu veya anahtarı artık çalışmıyor.
       *[other] Şu hizmetlerin oturumları veya anahtarları artık çalışmıyor: { $services }.
    }
    .help = Yeniden oturum açın veya anahtarı yeniden kaydedin.
starting = { -service-connections } başlatılıyor.
vault_too_old = { -credential-vault }, bu { -service-connections } sürümü için çok eski, bu yüzden GitHub botları çalışmıyor.
    .help = { -credential-vault } bölümünü güncelleyin.
watched_elsewhere = { $watcher ->
        [missing] GitHub üzerindeki değişiklikleri başka bir bilgisayarınız izliyor.
        [unnamed] GitHub üzerindeki değişiklikleri başka bir bilgisayarınız izliyor.
       *[other] GitHub üzerindeki değişiklikleri tüm bilgisayarlarınız için { $watcher } izliyor.
    }
watching_not_allowed = GitHub henüz izlenmiyor, çünkü { -fonsos-and-projects } buna izin vermedi.
    .help = Bu genellikle bir dakikadan kısa sürer.
watching_stalled = GitHub ve diğer hizmetler bir süredir kontrol edilmiyor. Geçen süre: { $for }.
    .help = Sorun sürerse { -cortexkit } kendini denetlesin.
watching_stopped = GitHub ve diğer hizmetler artık izlenmiyor.
    .help = { -service-connections } bölümünü yeniden başlatın.
watching_through_app = { $watched ->
        [missing] GitHub, { -cortexkit } uygulaması üzerinden izleniyor.
       *[other] { $repositories ->
                [missing] GitHub, { -cortexkit } uygulaması üzerinden izleniyor.
               *[other] { $repositories } depodan { $watched } tanesi, { -cortexkit } için kullanılan GitHub uygulaması üzerinden izleniyor.
            }
    }

add_local_servers = { $servers ->
        [one] { $computer ->
                [here] { $servers } eski bilgisayarınızda çalışıyordu, ama bu bilgisayarda henüz başlayamıyor.
                [unnamed] { $servers } eski bilgisayarınızda çalışıyordu, ama o bilgisayarda henüz başlayamıyor.
               *[other] { $servers } eski bilgisayarınızda çalışıyordu, ama { $computer } bilgisayarında henüz başlayamıyor.
            }
       *[other] { $computer ->
                [here] Şu programlar eski bilgisayarınızda çalışıyordu, ama bu bilgisayarda henüz başlayamıyor: { $servers }.
                [unnamed] Şu programlar eski bilgisayarınızda çalışıyordu, ama o bilgisayarda henüz başlayamıyor: { $servers }.
               *[other] Şu programlar eski bilgisayarınızda çalışıyordu, ama { $computer } bilgisayarında henüz başlayamıyor: { $servers }.
            }
    }
    .help = { $servers ->
        [one] Programı aynı adla, MCP sunucusu olarak yeniden ekleyin.
       *[other] Programları aynı adlarla, MCP sunucusu olarak yeniden ekleyin.
    }

catalog_unreadable = Hizmetlerin kayıtlı olduğu dosyalar okunamadığı için { -service-connections } başlayamıyor.
    .help = { -cortexkit } bu dosyaları yeniden yerine koysun.
list_damaged = Geri alınan izinlerin listesi ({ $files }) bozulduğu için { -service-connections } başlayamıyor.
    .help = { $files ->
        [one] Bozuk dosyayı { $folder } klasöründen çıkarıp { -service-connections } bölümünü yeniden başlatın. Daha eski bir veritabanını geri yüklediyseniz hemen ardından izinlerinizi gözden geçirin. Geri aldığınız bazı izinler yeniden geçerli olabilir.
       *[other] Bozuk dosyaları { $folder } klasöründen çıkarıp { -service-connections } bölümünü yeniden başlatın. Daha eski bir veritabanını geri yüklediyseniz hemen ardından izinlerinizi gözden geçirin. Geri aldığınız bazı izinler yeniden geçerli olabilir.
    }

damaged_backup = Bu yedekteki bir dosya bozuk, bu yüzden { -service-connections } hiçbir şeyi geri yüklemedi.
    .help = Burada hiçbir şey değişmedi. Başka bir yedek seçin.
tool_on_plugin = { $plugin } üzerinde { $tool }
allow_tool_once = { $tool } aracının { $plugin } üzerinde, gösterilen bilgilerle bir kez çalışmasına izin verilsin mi?
allow_tool_once_cut = { $tool } aracının { $plugin } üzerinde bir kez çalışmasına izin verilsin mi? Gönderilecek bilgilerin tamamı burada gösterilmiyor, çünkü çok uzun.
secret_is_hidden = Parolaya veya anahtara benzeyen bir bilgi de gönderilecek. Bu bilgi yalnızca burada gizlendi.
reads_only = Bu araç, { $plugin } verilerini yalnızca okur ve hiçbir şeyi değiştirmez.
changes_data = Bu araç, { $plugin } verilerini değiştirir.
can_delete_data = Bu araç, { $plugin } verilerini silebilir veya üzerlerine yazabilir. Bu, geri alınamayabilir.
may_change_data = { $plugin }, bu aracın verileri değiştirip değiştirmediğini belirtmiyor.
service_asks_too = { $plugin }, bu isteğe yanıt vermeden önce sizden onay istiyor.
action = İşlem
use_plugin_for = { $tool } için “{ $plugin }” kullanma
effect = Etkisi
effect_reads = Yalnızca okur
effect_changes = Verileri değiştirir
effect_deletes = Verileri silebilir
effect_unknown = Bilinmiyor
allow_once = Bir kez izin ver
do_not_allow = İzin verme
always_allow_this = { $where ->
        [missing] { $fonso } için bu araca her zaman izin ver
       *[this_computer] { $fonso } için bu araca bu bilgisayarda her zaman izin ver
    }
always_allow_this_fonso = { $where ->
        [missing] Bu Fonso için bu araca her zaman izin ver
       *[this_computer] Bu Fonso için bu araca bu bilgisayarda her zaman izin ver
    }
always_allow_this_fonsos_emails = { $where ->
        [missing] Bu Fonso için { $address } adresine e-posta göndermeye her zaman izin ver
       *[this_computer] Bu Fonso için { $address } adresine e-posta göndermeye bu bilgisayarda her zaman izin ver
    }
will_send = Gönderilecek bilgiler
what_it_sends = Gönderdiği bilgiler
tool_in_plugin = { $plugin } içinde { $tool }
preview_is_cut = Burada tamamı gösterilmiyor, yalnızca ilk { $shown } var (toplam { $total }). Tamamı gönderilir.
unseen_characters = Görünmeyen karakterler \u202e gibi kodlarla gösterilir.
sends_nothing = (hiçbir şey gönderilmez)

send_email_with = { $plugin } ile e-posta gönderme
send_this_email_with = Bu e-posta { $plugin } ile gönderilsin mi?
send = Gönder
do_not_send = Gönderme
always_allow_emails = { $where ->
        [missing] { $fonso } için { $address } adresine e-posta göndermeye her zaman izin ver
       *[this_computer] { $fonso } için { $address } adresine e-posta göndermeye bu bilgisayarda her zaman izin ver
    }
signature = İmza
none_added = Eklenmedi
email = E-posta

needs_more_access = { $plugin } için daha fazla erişim gerekiyor
needs_permission_at = { $plugin } için { $service } üzerinde izin gerekiyor
needs_another_permission = { $plugin } için bir izin daha gerekiyor
wants_to_use_tool = { $fonso }, { $plugin } içindeki “{ $tool }” aracını kullanmak istiyor.
a_fonso_wants_tool = Bir Fonso, { $plugin } içindeki “{ $tool }” aracını kullanmak istiyor.
a_fonso_wants_plugin = Bir Fonso, { $plugin } eklentisini kullanmak istiyor.
sign_in_lacks_it = Açılmış olan oturum buna henüz izin vermiyor.
your_sign_in_lacks_it = { $service } oturumunuz buna henüz izin vermiyor.
signed_in_without = { $missing ->
        [one] { $service } üzerinde oturum açtınız, ama orada şu henüz işaretli değil: { $missing }.
       *[other] { $service } üzerinde oturum açtınız, ama orada şunlar henüz işaretli değil: { $missing }.
    }
signed_in_without_permissions = { $how ->
        [tick] { $permissions ->
                [one] { $service } üzerinde oturum açtınız, ama orada şu izin henüz işaretli değil: { WORDS($permissions, -plexus-permission) }.
               *[other] { $service } üzerinde oturum açtınız, ama orada şu izinler henüz işaretli değil: { WORDS($permissions, -plexus-permission) }.
            }
       *[allow] { $permissions ->
                [one] { $service } üzerinde oturum açtınız, ama orada şu izin henüz verilmedi: { WORDS($permissions, -plexus-permission) }.
               *[other] { $service } üzerinde oturum açtınız, ama orada şu izinler henüz verilmedi: { WORDS($permissions, -plexus-permission) }.
            }
    }
you_decide_there = Kararı { $service } sayfasında siz verirsiniz. İzin yalnızca orada eklenir.
missing = Eksik olan
missing_permissions = { WORDS($permissions, -plexus-permission) }
and_more = ve { $count } tane daha
counts_for = Kimler için geçerli
every_fonso_with = { $plugin } eklentisini kullanabilen tüm Fonsolar
on_that_page = O sayfada yapılacaklar
tick_each_box = Her iznin kutusunu işaretleyin; { $service } kutuları sizin yerinize işaretlemeyebilir
choose_allow = Orada onaylayın
tick_the_missing = { $count ->
        [1] Eksik izni işaretleyin; { $service } bunu sizin yerinize yapmayabilir
       *[other] Eksik { $count } izni işaretleyin; { $service } bunu sizin yerinize yapmayabilir
    }
tick_again = “{ $missing }” kutusunu işaretleyin. Daha önce izin verdiklerinizi de yeniden işaretleyin. Sayfa bunları hatırlamayabilir.
tick_all_again = Eksik olanları işaretleyin. Daha önce izin verdiklerinizi de yeniden işaretleyin. Sayfa bunları hatırlamayabilir.
also_waiting = Bekleyen diğer Fonsolar
waiting_fonsos = { $fonsos }
waiting_count = { $count } Fonso
add_permission = İzin ekle…
add_access = Erişim ekle…
not_now = Şimdi değil
do_not_ask_again = Bir daha sorma
after_do_not_ask = “Bir daha sorma” tüm Fonsolar için geçerlidir. Bu izni gerektiren araçlar, siz eklentinin sayfasında soruları yeniden açana kadar Fonsoların araç listesinde yer almaz.

calls_service = Bağlandığı yer: { $host }
sign_in_with = { $how ->
       *[oauth] Hizmetin kendi sayfasında oturum açarsınız
        [api_key] Sizin bir API anahtarınız gerekiyor
        [none] Oturum açmak gerekmiyor
    }
server_tools_ask_first = Araçları, siz bağlandıktan sonra listelenir. Hizmet bir aracı yalnızca okuyan araç olarak işaretlemediyse o araç önce size sorar.
server_tools_with_exceptions = Araçları, siz bağlandıktan sonra listelenir. Verileri değiştiren araçlar önce size sorar. Hizmet hiçbir şeyi silmediklerini ve hiçbir şeyin üzerine yazmadıklarını belirtiyorsa şu araçlar sormaz: { $tools }.
sign_in_access = Oturumun izinleri: { WORDS($permissions, -plexus-permission) }
sign_in_access_names = Oturumun izinleri: { $names }
already_installed = { $plugin }: zaten yüklü, değişmiyor.
no_service_connection = Hiçbir hizmete bağlantı eklemez.
skill_has_scripts = “{ $skill }” becerisinde betik dosyaları var. Bunlar kendiliğinden çalışmaz, ama bir Fonso bunları çalıştırabilir.
skills_have_scripts = Şu becerilerde betik dosyaları var: { $skills }. Bunlar kendiliğinden çalışmaz, ama bir Fonso bunları çalıştırabilir.
which_fonsos_may_use = { $plugins ->
        [one] Hangi Fonsolar { $plugins } eklentisini kullanabilsin?
       *[other] Hangi Fonsolar şu eklentileri kullanabilsin: { $plugins }?
    }
which_fonsos_after_update = { $plugins ->
        [one] Bu güncellemeden sonra hangi Fonsolar { $plugins } eklentisini kullanabilsin? Seçmediğiniz Fonsoların erişimi sona erer.
       *[other] Bu güncellemeden sonra hangi Fonsolar şu eklentileri kullanabilsin: { $plugins }? Seçmediğiniz Fonsoların erişimi sona erer.
    }
more_fonsos_may_use = Başka Fonsolara da { $plugin } erişimi verilsin mi?
keep_their_access = Buna zaten erişimi olan Fonsolar erişimini korur.

# --- Rows on the page of the permissions

row_can_use_plugin = { $plugin } eklentisini kullanabilir.
row_tool = { $plugin }: { $tool }
row_all_tools = { $plugin }: Tüm araçlar
row_may_use_tool = { $who }, size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
row_may_use_tool_for = { $place ->
        [subdomains] { $who }, hedef { $address } veya onun alt alan adlarından biri ise size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
        [everyone_at] { $who }, hedef { $address } alan adındaki herhangi bir e-posta adresi ise size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
       *[exact] { $who }, hedef { $address } ise size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
    }
row_may_use_all = { $who }, size sormadan { $plugin } içindeki tüm araçları kullanabilir
row_may_use_all_for = { $place ->
        [subdomains] { $who }, hedef { $address } veya onun alt alan adlarından biri ise size sormadan { $plugin } içindeki tüm araçları kullanabilir
        [everyone_at] { $who }, hedef { $address } alan adındaki herhangi bir e-posta adresi ise size sormadan { $plugin } içindeki tüm araçları kullanabilir
       *[exact] { $who }, hedef { $address } ise size sormadan { $plugin } içindeki tüm araçları kullanabilir
    }
row_may_do = { $address ->
        [missing] { $who }, size sormadan şunu yapabilir: “{ $what }”
       *[other] { $place ->
                [missing] { $who }, size sormadan şunu yapabilir: “{ $what }”
                [subdomains] { $who }, hedef { $address } veya onun alt alan adlarından biri ise size sormadan şunu yapabilir: “{ $what }”
                [everyone_at] { $who }, hedef { $address } alan adındaki herhangi bir e-posta adresi ise size sormadan şunu yapabilir: “{ $what }”
               *[exact] { $who }, hedef { $address } ise size sormadan şunu yapabilir: “{ $what }”
            }
    }
row_may_not_use_tool = { $who } şunu kullanamaz: { $plugin } içindeki “{ $tool }” aracı
row_may_not_use_tool_for = { $place ->
        [subdomains] { $who }, hedef { $address } veya onun alt alan adlarından biri ise şunu kullanamaz: { $plugin } içindeki “{ $tool }” aracı
        [everyone_at] { $who }, hedef { $address } alan adındaki herhangi bir e-posta adresi ise şunu kullanamaz: { $plugin } içindeki “{ $tool }” aracı
       *[exact] { $who }, hedef { $address } ise şunu kullanamaz: { $plugin } içindeki “{ $tool }” aracı
    }
row_may_not_use_all = { $who }, { $plugin } içindeki hiçbir aracı kullanamaz
row_may_not_use_all_for = { $place ->
        [subdomains] { $who }, hedef { $address } veya onun alt alan adlarından biri ise { $plugin } içindeki hiçbir aracı kullanamaz
        [everyone_at] { $who }, hedef { $address } alan adındaki herhangi bir e-posta adresi ise { $plugin } içindeki hiçbir aracı kullanamaz
       *[exact] { $who }, hedef { $address } ise { $plugin } içindeki hiçbir aracı kullanamaz
    }
row_may_not_do = { $address ->
        [missing] { $who } şunu yapamaz: “{ $what }”
       *[other] { $place ->
                [missing] { $who } şunu yapamaz: “{ $what }”
                [subdomains] { $who }, hedef { $address } veya onun alt alan adlarından biri ise şunu yapamaz: “{ $what }”
                [everyone_at] { $who }, hedef { $address } alan adındaki herhangi bir e-posta adresi ise şunu yapamaz: “{ $what }”
               *[exact] { $who }, hedef { $address } ise şunu yapamaz: “{ $what }”
            }
    }
row_may_use_tool_any = Tüm Fonsolar, size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
row_may_use_tool_for_any = { $place ->
        [subdomains] Tüm Fonsolar, hedef { $address } veya onun alt alan adlarından biri ise size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
        [everyone_at] Tüm Fonsolar, hedef { $address } alan adındaki herhangi bir e-posta adresi ise size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
       *[exact] Tüm Fonsolar, hedef { $address } ise size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
    }
row_may_use_all_any = Tüm Fonsolar, size sormadan { $plugin } içindeki tüm araçları kullanabilir
row_may_use_all_for_any = { $place ->
        [subdomains] Tüm Fonsolar, hedef { $address } veya onun alt alan adlarından biri ise size sormadan { $plugin } içindeki tüm araçları kullanabilir
        [everyone_at] Tüm Fonsolar, hedef { $address } alan adındaki herhangi bir e-posta adresi ise size sormadan { $plugin } içindeki tüm araçları kullanabilir
       *[exact] Tüm Fonsolar, hedef { $address } ise size sormadan { $plugin } içindeki tüm araçları kullanabilir
    }
row_may_do_any = { $address ->
        [missing] Tüm Fonsolar, size sormadan şunu yapabilir: “{ $what }”
       *[other] { $place ->
                [missing] Tüm Fonsolar, size sormadan şunu yapabilir: “{ $what }”
                [subdomains] Tüm Fonsolar, hedef { $address } veya onun alt alan adlarından biri ise size sormadan şunu yapabilir: “{ $what }”
                [everyone_at] Tüm Fonsolar, hedef { $address } alan adındaki herhangi bir e-posta adresi ise size sormadan şunu yapabilir: “{ $what }”
               *[exact] Tüm Fonsolar, hedef { $address } ise size sormadan şunu yapabilir: “{ $what }”
            }
    }
row_may_not_use_tool_any = Hiçbir Fonso, { $plugin } içindeki “{ $tool }” aracını kullanamaz
row_may_not_use_tool_for_any = { $place ->
        [subdomains] Hiçbir Fonso, hedef { $address } veya onun alt alan adlarından biri ise { $plugin } içindeki “{ $tool }” aracını kullanamaz
        [everyone_at] Hiçbir Fonso, hedef { $address } alan adındaki herhangi bir e-posta adresi ise { $plugin } içindeki “{ $tool }” aracını kullanamaz
       *[exact] Hiçbir Fonso, hedef { $address } ise { $plugin } içindeki “{ $tool }” aracını kullanamaz
    }
row_may_not_use_all_any = Hiçbir Fonso, { $plugin } içindeki hiçbir aracı kullanamaz
row_may_not_use_all_for_any = { $place ->
        [subdomains] Hiçbir Fonso, hedef { $address } veya onun alt alan adlarından biri ise { $plugin } içindeki hiçbir aracı kullanamaz
        [everyone_at] Hiçbir Fonso, hedef { $address } alan adındaki herhangi bir e-posta adresi ise { $plugin } içindeki hiçbir aracı kullanamaz
       *[exact] Hiçbir Fonso, hedef { $address } ise { $plugin } içindeki hiçbir aracı kullanamaz
    }
row_may_not_do_any = { $address ->
        [missing] Hiçbir Fonso şunu yapamaz: “{ $what }”
       *[other] { $place ->
                [missing] Hiçbir Fonso şunu yapamaz: “{ $what }”
                [subdomains] Hiçbir Fonso, hedef { $address } veya onun alt alan adlarından biri ise şunu yapamaz: “{ $what }”
                [everyone_at] Hiçbir Fonso, hedef { $address } alan adındaki herhangi bir e-posta adresi ise şunu yapamaz: “{ $what }”
               *[exact] Hiçbir Fonso, hedef { $address } ise şunu yapamaz: “{ $what }”
            }
    }
row_may_use_tool_no_fonso = Fonso olmadan yapılan araç çağrıları, size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
row_may_use_tool_for_no_fonso = { $place ->
        [subdomains] Fonso olmadan yapılan araç çağrıları, hedef { $address } veya onun alt alan adlarından biri ise size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
        [everyone_at] Fonso olmadan yapılan araç çağrıları, hedef { $address } alan adındaki herhangi bir e-posta adresi ise size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
       *[exact] Fonso olmadan yapılan araç çağrıları, hedef { $address } ise size sormadan { $plugin } içindeki “{ $tool }” aracını kullanabilir
    }
row_may_use_all_no_fonso = Fonso olmadan yapılan araç çağrıları, size sormadan { $plugin } içindeki tüm araçları kullanabilir
row_may_use_all_for_no_fonso = { $place ->
        [subdomains] Fonso olmadan yapılan araç çağrıları, hedef { $address } veya onun alt alan adlarından biri ise size sormadan { $plugin } içindeki tüm araçları kullanabilir
        [everyone_at] Fonso olmadan yapılan araç çağrıları, hedef { $address } alan adındaki herhangi bir e-posta adresi ise size sormadan { $plugin } içindeki tüm araçları kullanabilir
       *[exact] Fonso olmadan yapılan araç çağrıları, hedef { $address } ise size sormadan { $plugin } içindeki tüm araçları kullanabilir
    }
row_may_do_no_fonso = { $address ->
        [missing] Fonso olmadan yapılan araç çağrıları, size sormadan şunu yapabilir: “{ $what }”
       *[other] { $place ->
                [missing] Fonso olmadan yapılan araç çağrıları, size sormadan şunu yapabilir: “{ $what }”
                [subdomains] Fonso olmadan yapılan araç çağrıları, hedef { $address } veya onun alt alan adlarından biri ise size sormadan şunu yapabilir: “{ $what }”
                [everyone_at] Fonso olmadan yapılan araç çağrıları, hedef { $address } alan adındaki herhangi bir e-posta adresi ise size sormadan şunu yapabilir: “{ $what }”
               *[exact] Fonso olmadan yapılan araç çağrıları, hedef { $address } ise size sormadan şunu yapabilir: “{ $what }”
            }
    }
row_may_not_use_tool_no_fonso = Fonso olmadan yapılan araç çağrıları şunu kullanamaz: { $plugin } içindeki “{ $tool }” aracı
row_may_not_use_tool_for_no_fonso = { $place ->
        [subdomains] Fonso olmadan yapılan araç çağrıları, hedef { $address } veya onun alt alan adlarından biri ise şunu kullanamaz: { $plugin } içindeki “{ $tool }” aracı
        [everyone_at] Fonso olmadan yapılan araç çağrıları, hedef { $address } alan adındaki herhangi bir e-posta adresi ise şunu kullanamaz: { $plugin } içindeki “{ $tool }” aracı
       *[exact] Fonso olmadan yapılan araç çağrıları, hedef { $address } ise şunu kullanamaz: { $plugin } içindeki “{ $tool }” aracı
    }
row_may_not_use_all_no_fonso = Fonso olmadan yapılan araç çağrıları, { $plugin } içindeki hiçbir aracı kullanamaz
row_may_not_use_all_for_no_fonso = { $place ->
        [subdomains] Fonso olmadan yapılan araç çağrıları, hedef { $address } veya onun alt alan adlarından biri ise { $plugin } içindeki hiçbir aracı kullanamaz
        [everyone_at] Fonso olmadan yapılan araç çağrıları, hedef { $address } alan adındaki herhangi bir e-posta adresi ise { $plugin } içindeki hiçbir aracı kullanamaz
       *[exact] Fonso olmadan yapılan araç çağrıları, hedef { $address } ise { $plugin } içindeki hiçbir aracı kullanamaz
    }
row_may_not_do_no_fonso = { $address ->
        [missing] Fonso olmadan yapılan araç çağrıları şunu yapamaz: “{ $what }”
       *[other] { $place ->
                [missing] Fonso olmadan yapılan araç çağrıları şunu yapamaz: “{ $what }”
                [subdomains] Fonso olmadan yapılan araç çağrıları, hedef { $address } veya onun alt alan adlarından biri ise şunu yapamaz: “{ $what }”
                [everyone_at] Fonso olmadan yapılan araç çağrıları, hedef { $address } alan adındaki herhangi bir e-posta adresi ise şunu yapamaz: “{ $what }”
               *[exact] Fonso olmadan yapılan araç çağrıları, hedef { $address } ise şunu yapamaz: “{ $what }”
            }
    }
row_may_email = { $place ->
        [exact] { $address ->
                [missing] { $who }, size sormadan { $from } adresinden burada belirtilmeyen bir adrese e-posta gönderebilir
               *[other] { $who }, size sormadan { $from } adresinden { $address } adresine e-posta gönderebilir
            }
        [everyone_at] { $address ->
                [missing] { $who }, size sormadan { $from } adresinden burada belirtilmeyen bir alan adındaki herkese e-posta gönderebilir
               *[other] { $who }, size sormadan { $from } adresinden { $address } alan adındaki herkese e-posta gönderebilir
            }
       *[anyone] { $who }, size sormadan { $from } adresinden herkese e-posta gönderebilir
    }
row_may_not_email = { $place ->
        [exact] { $address ->
                [missing] { $who }, { $from } adresinden burada belirtilmeyen bir adrese e-posta gönderemez
               *[other] { $who }, { $from } adresinden { $address } adresine e-posta gönderemez
            }
        [everyone_at] { $address ->
                [missing] { $who }, { $from } adresinden burada belirtilmeyen bir alan adındaki hiç kimseye e-posta gönderemez
               *[other] { $who }, { $from } adresinden { $address } alan adındaki hiç kimseye e-posta gönderemez
            }
       *[anyone] { $who }, { $from } adresinden hiç kimseye e-posta gönderemez
    }
row_connections = “{ $label }” bağlantıları
row_label_use = { $connections } bağlantıda { $actions } işlemi kullanabilir.
row_label_check = { $connections } bağlantıda değişiklik olup olmadığını kontrol edebilir.
row_label_events = { $connections } bağlantıda neler olduğunu okuyabilir.
row_web_search = Web araması
row_code_search = GitHub kod araması
row_can_search_web = Web’de arama yapabilir.
row_can_search_code = GitHub üzerindeki herkese açık kodlarda arama yapabilir.
row_paired_search_web = Web’de arama yapabilir
row_paired_search_code = Herkese açık kodlarda arama yapabilir
row_paired_read = { $plugin } verilerini okuyabilir
row_paired_change = { $plugin } içinde değişiklik yapabilir
row_paired_never_search_web = Web’de hiçbir zaman arama yapamaz
row_paired_never_search_code = Herkese açık kodlarda hiçbir zaman arama yapamaz
row_paired_never_read = { $plugin } verilerini hiçbir zaman okuyamaz
row_paired_never_change = { $plugin } içinde hiçbir zaman değişiklik yapamaz
row_bot_speak_heading = { $bot } olarak yazmak
row_bot_speak = { $bot }, “issue” ve “pull request” kayıtlarına yorum yapabilir, inceleme ve tepki ekleyebilir, bunları düzenleyebilir, kapatabilir ve yeniden açabilir. Şu anda hiçbir deposu yok.
row_bot_speak_on_heading = { $repositories ->
        [one] { $repositories } deposunda { $bot } olarak yazmak
       *[other] Şu depolarda { $bot } olarak yazmak: { $repositories }
    }
row_bot_speak_on = { $repositories ->
        [one] { $bot }, { $repositories } deposundaki “issue” ve “pull request” kayıtlarına yorum yapabilir, inceleme ve tepki ekleyebilir, bunları düzenleyebilir, kapatabilir ve yeniden açabilir.
       *[other] { $bot }, şu depolardaki “issue” ve “pull request” kayıtlarına yorum yapabilir, inceleme ve tepki ekleyebilir, bunları düzenleyebilir, kapatabilir ve yeniden açabilir: { $repositories }.
    }
row_bot_issues_heading = { $bot } olarak “issue” oluşturmak
row_bot_issues = { $bot } yeni “issue” kayıtları açabilir. Şu anda hiçbir deposu yok.
row_bot_issues_on = { $repositories ->
        [one] { $bot }, { $repositories } deposunda yeni “issue” kayıtları açabilir.
       *[other] { $bot } şu depolarda yeni “issue” kayıtları açabilir: { $repositories }.
    }
row_bot_pull_requests_heading = { $bot } olarak “pull request” oluşturmak
row_bot_pull_requests = { $bot } yeni “pull request” kayıtları açabilir. Şu anda hiçbir deposu yok.
row_bot_pull_requests_on = { $repositories ->
        [one] { $bot }, { $repositories } deposunda yeni “pull request” kayıtları açabilir.
       *[other] { $bot } şu depolarda yeni “pull request” kayıtları açabilir: { $repositories }.
    }
row_bot_default = { $bot } olarak “issue” kayıtlarını ve yorumları okuyabilir, tepki ekleyebilir
row_catching_up = { $computer ->
        [here] Henüz geçerli değil: Bu bilgisayar, diğer bilgisayarlarınızdaki izinleri hâlâ alıyor. Bu tamamlanana kadar size sorulur.
        [unnamed] Henüz geçerli değil: O bilgisayar, diğer bilgisayarlarınızdaki izinleri hâlâ alıyor. Bu tamamlanana kadar size sorulur.
       *[other] Henüz geçerli değil: { $computer }, diğer bilgisayarlarınızdaki izinleri hâlâ alıyor. Bu tamamlanana kadar size sorulur.
    }
fonso_not_made_here = { $computer ->
        [here] Şu anda bu bilgisayarda yaşayan bir Fonso bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
        [unnamed] Şu anda o bilgisayarda yaşayan bir Fonso bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
       *[other] Şu anda { $computer } bilgisayarında yaşayan bir Fonso bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
    }
    .help = Yedeği başka bir bilgisayara geri yükleyin veya önce bu Fonso’yu başka bir bilgisayara taşıyın.
mail_limits_unknown = { -service-connections } yeni başladı ve bu Fonso’nun hangi e-postaları kullanabileceğini henüz bilmiyor.
    .help = Biraz sonra yeniden deneyin.

ask_let_use_plugin = { $fonso } için { $plugin } eklentisini kullanma izni vermek
    .alone = { $fonso }, { $plugin } eklentisini kullanabilsin mi?
ask_stop_plugin = { $fonso } için { $plugin } eklentisinin kullanımına son vermek
    .alone = { $fonso } için { $plugin } eklentisinin kullanımına son verilsin mi?
ask_let_use_tool = { $fonso } için { $plugin } içindeki “{ $tool }” aracını size sormadan kullanma izni vermek
    .alone = { $fonso }, { $plugin } içindeki “{ $tool }” aracını size sormadan kullanabilsin mi?
ask_let_email = { $fonso } için { $plugin } ile { $address } adresine size sormadan e-posta gönderme izni vermek
    .alone = { $fonso }, { $plugin } ile { $address } adresine size sormadan e-posta gönderebilsin mi?
ask_let_all_use_tool = { $plugin } eklentisini kullanan tüm Fonsolara “{ $tool }” aracını size sormadan çalıştırma izni vermek
    .alone = { $plugin } eklentisini kullanan tüm Fonsolar “{ $tool }” aracını size sormadan çalıştırabilsin mi?
ask_let_all_read = { $plugin } eklentisini kullanan tüm Fonsolara onunla size sormadan okuma izni vermek. Değişiklikler yine önce size sorulur
    .alone = { $plugin } eklentisini kullanan tüm Fonsolar onunla size sormadan okuma yapabilsin mi? Değişiklikler yine önce size sorulur.
ask_unblock_tool = { $plugin } içindeki “{ $tool }” aracının engelini kaldırmak. Ona her zaman izin vermeyi seçmediyseniz önce size sorar
    .alone = { $plugin } içindeki “{ $tool }” aracının engeli kaldırılsın mı? Ona her zaman izin vermeyi seçmediyseniz önce size sorar.
ask_add_server = “{ $plugin }” MCP sunucusunu ({ $place }) eklemek. Henüz hiçbir Fonso onu kullanamaz
    .alone = “{ $plugin }” MCP sunucusu ({ $place }) eklensin mi? Henüz hiçbir Fonso onu kullanamaz.
ask_add_server_for = “{ $plugin }” MCP sunucusunu ({ $place }) { $fonsos } için eklemek
    .alone = “{ $plugin }” MCP sunucusu ({ $place }) { $fonsos } için eklensin mi?
ask_let_use_program = { $fonsos } için yerel “{ $plugin }” programını ({ $command }) kullanma izni vermek
    .alone = { $fonsos } için yerel “{ $plugin }” programını ({ $command }) kullanma izni verilsin mi?
ask_accept_program = yerel “{ $plugin }” programının değişmiş hâlini ({ $command }) kabul etmek
    .alone = Yerel “{ $plugin }” programının değişmiş hâli ({ $command }) kabul edilsin mi?
ask_accept_program_for = yerel “{ $plugin }” programının değişmiş hâlini ({ $command }) { $fonsos } için kabul etmek
    .alone = Yerel “{ $plugin }” programının değişmiş hâli ({ $command }) { $fonsos } için kabul edilsin mi?
ask_accept_program_and_tools = yerel “{ $plugin }” programının değişmiş hâlini ({ $command }) kabul etmek ve { $count } aracı onaylamak
    .alone = Yerel “{ $plugin }” programının değişmiş hâli ({ $command }) kabul edilsin ve { $count } araç onaylansın mı?
ask_approve_tools = { $tools ->
        [one] “{ $plugin }” içindeki “{ $tools }” aracını onaylamak
       *[other] “{ $plugin }” içindeki şu araçları onaylamak: { $tools }
    }
    .alone = { $tools ->
        [one] “{ $plugin }” içindeki “{ $tools }” aracı onaylansın mı?
       *[other] “{ $plugin }” içindeki şu araçlar onaylansın mı: { $tools }?
    }
ask_turn_on_tool = { $plugin } içindeki “{ $tool }” aracını yeniden açmak
    .alone = { $plugin } içindeki “{ $tool }” aracı yeniden açılsın mı?
ask_mark_read = { $plugin } içindeki “{ $tool }” aracını yalnızca okuyan bir araç olarak işaretlemek. Bundan sonra önce size sormaz
    .alone = { $plugin } içindeki “{ $tool }” aracı yalnızca okuyan bir araç olarak işaretlensin mi? Bundan sonra önce size sormaz.
ask_turn_on_and_mark_read = { $plugin } içindeki “{ $tool }” aracını yeniden açmak ve yalnızca okuyan bir araç olarak işaretlemek
    .alone = { $plugin } içindeki “{ $tool }” aracı yeniden açılsın ve yalnızca okuyan bir araç olarak işaretlensin mi?
ask_remove_server = “{ $plugin }” MCP sunucusunu ve onun için verilen tüm izinleri kaldırmak
    .alone = “{ $plugin }” MCP sunucusu ve onun için verilen tüm izinler kaldırılsın mı?
ask_take_back_tool = { $fonso } için { $plugin } içindeki “{ $tool }” aracını size sormadan kullanma iznini geri almak
    .alone = { $fonso } için { $plugin } içindeki “{ $tool }” aracını size sormadan kullanma izni geri alınsın mı?
ask_take_back_email = { $fonso } için { $address } adresine size sormadan e-posta gönderme iznini geri almak
    .alone = { $fonso } için { $address } adresine size sormadan e-posta gönderme izni geri alınsın mı?
ask_lift_deny = { $fonso } için { $plugin } içindeki “{ $tool }” aracını kullanmaya yeniden izin vermek. Bunu yasaklamıştınız
    .alone = { $fonso }, { $plugin } içindeki “{ $tool }” aracını yeniden kullanabilsin mi? Bunu yasaklamıştınız.
ask_lift_deny_email = { $fonso } için { $address } adresine e-posta göndermeye yeniden izin vermek. Bunu yasaklamıştınız
    .alone = { $fonso }, { $address } adresine yeniden e-posta gönderebilsin mi? Bunu yasaklamıştınız.
ask_remove_unreadable = { -service-connections } tarafından okunamayan bir izni kaldırmak
    .alone = { -service-connections } tarafından okunamayan bir izin kaldırılsın mı?
