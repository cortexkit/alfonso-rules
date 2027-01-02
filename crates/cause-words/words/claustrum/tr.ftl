account_changed = Yeni oturum başka bir hesaba, kuruluşa, çalışma alanına veya kişiye ait.
    .help = Hangi oturumu tutmak istediğinize bakın. Hiçbir şey değiştirilmedi.
account_deletion_requested = Biri hesabınızın silinmesini istedi.
    .help = Bu siz değilseniz isteği hemen iptal edin.
account_device_requested = Yeni bir cihaz hesabınıza katılmak istiyor.
    .help = Cihazı tanımıyorsanız isteği durdurun.
account_link_requested = Biri hesabınıza başka bir hesap bağlamak istedi.
    .help = Bu siz değilseniz isteği durdurun.
account_password_missing = { $computer ->
        [here] Bu bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden kasa siz olduğunuzu doğrulayamıyor.
        [unnamed] O bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden kasa siz olduğunuzu doğrulayamıyor.
       *[other] { $computer } bilgisayarındaki kullanıcı hesabınızın parolası yok, bu yüzden kasa siz olduğunuzu doğrulayamıyor.
    }
    .help = Kullanıcı hesabı için bir parola belirleyin, sonra yeniden deneyin.
account_removal_requested = Biri hesabınızdan bir cihazı kaldırmak istedi.
    .help = Bu siz değilseniz isteği durdurun.
approval_declined = Onaylamayı reddettiniz.
approval_unavailable = Kasa onay alamadı.
    .help = Yeniden denemeden önce değişikliğin yapılıp yapılmadığına bakın.
bus_unreachable = Bilgisayarlarınız şu anda değişiklikleri birbirine iletemiyor.
    .help = Değişiklikler diğer bilgisayarlarınıza daha geç ulaşabilir.
claude_ended = Bir Claude oturumu sona erdi.
    .help = Kullanmaya devam etmek için yeniden oturum açın.
claude_ending = Bir Claude oturumu yakında sona erecek.
    .help = Kullanmaya devam etmek için yeniden oturum açın.
connected_devices_update_needed = { $computer ->
        [here] Tüm bilgisayarlarınızda geçerli olan izinler duraklatıldı, çünkü bu bilgisayardaki { -connected-devices } sürümü çok eski.
        [unnamed] Tüm bilgisayarlarınızda geçerli olan izinler duraklatıldı, çünkü o bilgisayardaki { -connected-devices } sürümü çok eski.
       *[other] Tüm bilgisayarlarınızda geçerli olan izinler duraklatıldı, çünkü { $computer } bilgisayarındaki { -connected-devices } sürümü çok eski.
    }
    .help = { $computer ->
        [here] Bu bilgisayarda CortexKit yazılımını güncelleyin.
        [unnamed] O bilgisayarda CortexKit yazılımını güncelleyin.
       *[other] { $computer } bilgisayarında CortexKit yazılımını güncelleyin.
    }
earlier_recovery_key = Önceki bir kurtarma anahtarı yeniden kullanılıyor.
    .help = Bu kasayı hangi kurtarma anahtarının açtığına bakın. Daha yeni olan artık çalışmıyor olabilir.
empty_vault_key_missing = Bu kasanın anahtarı bulunamıyor.
    .help = Bu kasaya hiçbir şey kaydetmediniz. Yeni bir kasayla baştan başlayın.
grant_revocations_pending = { -credential-vault }, kapalıyken geri alınan izinleri kontrol ediyor.
    .help = Daha önce verilmiş bazı izinlerin bu sırada beklemesi gerekiyor. Sorun sürerse CortexKit kendini denetlesin.
key_file_missing = Kasanın anahtar dosyası bulunamıyor veya bu kasayı açmıyor.
    .help = Asıl anahtar dosyasını yerine geri koyun.
key_file_recoverable = Kasanın anahtar dosyası bulunamıyor veya bu kasayı açmıyor.
    .help = Asıl anahtar dosyasını yerine geri koyun veya kurtarma anahtarınızı kullanın.
key_missing_recoverable = { $computer ->
        [here] Bu bilgisayar kasayı açan bir anahtar bulamıyor.
        [unnamed] Bir bilgisayar kasayı açan bir anahtar bulamıyor.
       *[other] { $computer } bilgisayarı kasayı açan bir anahtar bulamıyor.
    }
    .help = Kasayı kurtarma anahtarınızla açın.
key_missing_without_recovery = { $computer ->
        [here] Bu bilgisayar kasayı açamıyor ve kurtarma anahtarı da yok.
        [unnamed] Bir bilgisayar kasayı açamıyor ve kurtarma anahtarı da yok.
       *[other] { $computer } bilgisayarı kasayı açamıyor ve kurtarma anahtarı da yok.
    }
    .help = Asıl anahtar olmadan kayıtlı öğeler açılamaz.
key_name_not_current = Kasanın kendi anahtarını yeniden bulmasına yardımcı olan kayıt güncel değil.
    .help = { -credential-vault } bölümünü yeniden başlatın. Sorun sürerse bilgisayarı yeniden başlatın.
key_name_unreadable = Kasa, kendi anahtarını yeniden bulmasına yardımcı olan kaydı kontrol edemiyor.
    .help = Kaydı silmeyin. Ne yapmanız gerektiğini görmek için CortexKit kendini denetlesin.
key_source_not_this_computer = { $computer ->
        [here] Kasanın anahtarının nerede saklandığını gösteren kayıt bu bilgisayara ait değil.
        [unnamed] Kasanın anahtarının nerede saklandığını gösteren kayıt o bilgisayara ait değil.
       *[other] Kasanın anahtarının nerede saklandığını gösteren kayıt { $computer } bilgisayarına ait değil.
    }
    .help = Kaydı silmeyin. Sonraki adımı görmek için kasa anahtarının durumuna bakın.
key_source_unreadable = Kasa, anahtarının nerede saklandığını gösteren kaydı okuyamıyor.
    .help = Kaydın onarılabilmesi için bir tanılama raporu gönderin.
key_store_unavailable = { $computer ->
        [here] Bu bilgisayarın parola deposu kilitli veya yanıt vermiyor.
        [unnamed] Bir bilgisayarın parola deposu kilitli veya yanıt vermiyor.
       *[other] { $computer } bilgisayarının parola deposu kilitli veya yanıt vermiyor.
    }
    .help = Kasanın kendi anahtarını okuyabilmesi için parola deposunun kilidini açın.
restore_no_recovery_key = Bu yedekteki kasanın hiç kurtarma anahtarı olmamış. Bu yüzden kasanın kopyasını kimse açamaz. Diğer verileriniz yine de geri yüklenebilir.
    .help = Bu bilgisayarda yeniden oturum açın ve anahtarlarınızla parolalarınızı yeniden kaydedin.
needs_recovery_key = Kasa, bu yedeğin kurtarma anahtarını istiyor.
    .help = Yedek alındığında kullandığınız kurtarma anahtarını girin.
needs_sign_in = Kayıtlı bir anahtarla veya oturumla ilgilenmeniz gerekiyor.
    .help = Hangi anahtarı değiştirmeniz veya hangi hesapta yeniden oturum açmanız gerektiğine bakın.
password_needed = Kasa için parola gerekiyor.
    .help = Kurtarma dosyasının parolasını değil, kasanın parolasını girin.
recovery_busy = Kasa şu anda başka bir kurtarmayla meşgul.
    .help = Bitmesini bekleyin.
recovery_change_unfinished = Kurtarma anahtarının değiştirilmesi tamamlanmadı.
    .help = Kurtarma anahtarına güvenmeden önce onu kontrol edin.
recovery_file_invalid = Kasa bu kurtarma dosyasını okuyamıyor.
    .help = Asıl kurtarma dosyasını seçin.
recovery_input_invalid = Kasa kurtarma verilerini açamadı.
    .help = Kurtarma kelimelerinizi, dosyanın parolasını veya geçiş anahtarını kontrol edin. Dosya da değişmiş olabilir.
recovery_key_absent = Bu kasanın kurtarma anahtarı yok.
    .help = Kasayı geri yüklemeniz gerekmeden bir tane oluşturun.
recovery_key_changed = { $computer ->
        [here] Bu bilgisayardaki kurtarma anahtarı istek açıkken değişti.
        [unnamed] O bilgisayardaki kurtarma anahtarı istek açıkken değişti.
       *[other] { $computer } bilgisayarındaki kurtarma anahtarı istek açıkken değişti.
    }
    .help = Şimdi hangi kurtarma anahtarının saklandığını görmek için kasanın durumuna bakın.
recovery_key_differs_from_fleet = { $computer ->
        [here] Bu bilgisayardaki kurtarma anahtarı, diğer bilgisayarlarınızdakinden farklı.
        [unnamed] Bilgisayarlarınızdan birindeki kurtarma anahtarı, diğerlerindekinden farklı.
       *[other] { $computer } bilgisayarındaki kurtarma anahtarı, diğer bilgisayarlarınızdakinden farklı.
    }
    .help = Hepsinde aynı kurtarma anahtarını kullanın. Buluttaki yedekleriniz için değiştirdiğiniz anahtara hâlâ ihtiyaç olabilir.
recovery_key_earlier = Bu yedekteki oturumlar ve anahtarlar yalnızca daha önceki bir kurtarma anahtarınızla açılabilir.
    .help = { $needs_key_id ->
        [missing] Daha önceki bir kurtarma anahtarınızın kurtarma kelimelerini de girin. Yanlış bir anahtar hiçbir şeyi değiştirmez ve başka bir anahtar girebilirsiniz.
       *[other] Daha önceki bir kurtarma anahtarınızın kurtarma kelimelerini de girin. Anahtar kimliklerini not ettiyseniz { $needs_key_id } kimliğini arayın. Yanlış bir anahtar hiçbir şeyi değiştirmez ve başka bir anahtar girebilirsiniz.
    }
recovery_key_elsewhere = Başka bir bilgisayarda, bu kasanın henüz kullanmadığı bir kurtarma anahtarı var.
    .help = { $computer ->
        [here] Aynı kurtarma anahtarını burada da kullanın.
        [unnamed] Aynı kurtarma anahtarını bu kasa için de kullanın.
       *[other] Aynı kurtarma anahtarını { $computer } bilgisayarında da kullanın.
    }
recovery_key_exists = { $computer ->
        [here] Bu bilgisayarda zaten farklı bir kurtarma anahtarı var.
        [unnamed] O bilgisayarda zaten farklı bir kurtarma anahtarı var.
       *[other] { $computer } bilgisayarında zaten farklı bir kurtarma anahtarı var.
    }
    .help = Bu anahtarı yalnızca gerçekten istiyorsanız değiştirin. Buluttaki yedekleriniz için ona hâlâ ihtiyaç olabilir.
recovery_key_unreadable = Kasa, kayıtlı kurtarma anahtarını okuyamıyor.
    .help = Kurtarma anahtarına güvenmeden önce onu kontrol edin.
recovery_key_wrong = Bu kurtarma anahtarı yedeği açmıyor.
    .help = Bu yedek alındığında kullandığınız anahtarı girin. Şimdi kullandığınızdan daha eski olabilir.
recovery_lock_mismatch = { $computer ->
        [here] Bulut yedeğinizdeki kayıt, belirttiği kurtarma anahtarıyla eşleşmiyor. Bu yüzden bu bilgisayar o anahtarı kullanamıyor. Bu bilgisayarda hiçbir şey değişmiyor.
        [unnamed] Bulut yedeğinizdeki kayıt, belirttiği kurtarma anahtarıyla eşleşmiyor. Bu yüzden o bilgisayar o anahtarı kullanamıyor. O bilgisayarda hiçbir şey değişmiyor.
       *[other] Bulut yedeğinizdeki kayıt, belirttiği kurtarma anahtarıyla eşleşmiyor. Bu yüzden { $computer } bilgisayarı o anahtarı kullanamıyor. O bilgisayarda hiçbir şey değişmiyor.
    }
    .help = Bu durum devam ederse yedeğinizde tanımadığınız bir bilgisayar olup olmadığına bakın.
recovery_lock_needs_person = { $computer ->
        [here] Bu bilgisayarın bulut yedeğindeki oturumlar ve anahtarlar, hesabınızın kurtarma anahtarıyla henüz açılamıyor.
        [unnamed] O bilgisayarın bulut yedeğindeki oturumlar ve anahtarlar, hesabınızın kurtarma anahtarıyla henüz açılamıyor.
       *[other] Bulut yedeğinde { $computer } bilgisayarına ait oturumlar ve anahtarlar, hesabınızın kurtarma anahtarıyla henüz açılamıyor.
    }
    .help = Bu kurtarma anahtarı size aitse kasadan anahtarı kabul etmesini isteyin ve kimliğinizi doğrulayın. Bunun için kurtarma kelimeleriniz gerekmez.
recovery_lock_wrong_entry = { $own_words ->
        [open] Bulut yedeğindeki kurtarma anahtarı kaydı size ait değil. Biri bilgisayarlarınızdan birinin denetimini ele geçirmiş olabilir. { $computer ->
                [here] 24 kelimenizle bu bilgisayarın yedeğini hâlâ açabilirsiniz.
                [unnamed] 24 kelimenizle o bilgisayarın yedeğini hâlâ açabilirsiniz.
               *[other] 24 kelimenizle { $computer } bilgisayarının yedeğini hâlâ açabilirsiniz.
            }
        [missing] Bulut yedeğindeki kurtarma anahtarı kaydı size ait değil. Biri bilgisayarlarınızdan birinin denetimini ele geçirmiş olabilir.
       *[other] Bulut yedeğindeki kurtarma anahtarı kaydı size ait değil. Biri bilgisayarlarınızdan birinin denetimini ele geçirmiş olabilir.
    }
    .help = Yedeğinizdeki bilgisayarlara bakın ve tanımadıklarınızı kaldırın.
recovery_write_failed = Kasa, kurtarma verilerini kontrol etmeyi veya kaydetmeyi tamamlayamadı.
    .help = Diskteki boş yeri ve klasör izinlerini kontrol edin, ardından { -credential-vault } bölümünü yeniden başlatın.
renewal_delayed = Bir oturumun yenilenmesi çok uzun sürüyor.
    .help = Yeniden oturum açmanız gerekip gerekmediğini görmek için { -credential-vault } bölümünü yeniden başlatın.
renewal_failing = Kasa bir oturumu bir günden uzun süredir yenileyemiyor.
    .help = Oturum artık çalışmıyorsa yeniden oturum açın.
renewal_interrupted = { -credential-vault } bir oturumu yenilerken durdu.
    .help = Yeniden oturum açın. Hizmet eski oturumu çoktan yenisiyle değiştirmiş olabilir.
restore_chat_key_conflict = { $count ->
        [one] Bazı eski sohbetler açılmayabilir, çünkü anahtarlarından biri yedekten alınamadı.
       *[other] Bazı eski sohbetler açılmayabilir, çünkü anahtarlarından { $count } tanesi yedekten alınamadı.
    }
    .help = Yedeği saklayın. Eksik olanlar başka hiçbir yerde olmayabilir.
restore_earlier_recovery_key = Bu yedekteki oturumlar ve anahtarlar geri yüklenmedi. Bunlar yalnızca daha önceki bir kurtarma anahtarınızla açılabilir.
    .help = { $needs_key_id ->
        [missing] Bu yedeği bir kez daha geri yükleyin ve daha önceki bir kurtarma anahtarınızın kurtarma kelimelerini de girin.
       *[other] Bu yedeği bir kez daha geri yükleyin ve daha önceki bir kurtarma anahtarınızın kurtarma kelimelerini de girin. Anahtar kimliklerini not ettiyseniz { $needs_key_id } kimliğini arayın.
    }
restore_not_accepted = { $count ->
        [one] Kasa, yedekteki kayıtlı bir öğeyi alamadı.
       *[other] Kasa, yedekteki { $count } kayıtlı öğeyi alamadı.
    }
    .help = Yedeği saklayın. Bir hizmet artık çalışmıyorsa ayarlarına bakın veya cortexkit.io/support adresinden yardım isteyin.
restore_sign_in_again = { $count ->
        [one] Yedekteki bir oturum güvenli bir şekilde alınamadı, çünkü o zamandan beri sona ermiş veya değişmiş olabilir.
       *[other] Yedekteki { $count } oturum güvenli bir şekilde alınamadı, çünkü o zamandan beri sona ermiş veya değişmiş olabilirler.
    }
    .help = Oturumlarınızda ve anahtarlarınızda hangi hizmetlerin eksik olduğuna bakın ve onlarda yeniden oturum açın.
restore_unreadable = { $count ->
        [one] Kasa, yedekteki kayıtlı bir öğeyi okuyamadı. Onu atlayıp diğerleriyle devam etti.
       *[other] Kasa, yedekteki { $count } kayıtlı öğeyi okuyamadı. Onları atlayıp diğerleriyle devam etti.
    }
    .help = Yedeği saklayın. İhtiyacınız olan bir şey eksikse cortexkit.io/support adresinden yardım isteyin.
saved_account_unknown = Kasa, kayıtlı oturumun hangi hesaba ait olduğunu anlayamıyor.
    .help = Yerine yenisini koymadan önce kontrol edin. Hiçbir şey değiştirilmedi.
saved_item_unreadable = Kasa, kayıtlı bir öğeyi okuyamıyor.
    .help = Hangi öğeyi değiştirmeniz gerektiğine bakın.
secret_key_placeholder = Bu, anahtardan çok örnek bir metne benziyor.
    .help = Hizmetten aldığınız anahtarı yapıştırın.
secret_key_too_short = Bu anahtar çok kısa.
    .help = Hizmetten aldığınız anahtarın tamamını yapıştırın.
secret_key_unsendable = Anahtarda, hizmete gönderilemeyen bir karakter var.
    .help = Anahtarı yeniden kopyalayın ve fazladan karakter olup olmadığına bakın.
shared_login_update_needed = { $computer ->
        [here] Paylaşılan bazı oturumlar bu bilgisayarda eksik veya güncel değil.
        [unnamed] Paylaşılan bazı oturumlar bir bilgisayarda eksik veya güncel değil.
       *[other] Paylaşılan bazı oturumlar { $computer } bilgisayarında eksik veya güncel değil.
    }
    .help = { $computer ->
        [here] Bu bilgisayarda CortexKit yazılımını güncelleyin.
        [unnamed] O bilgisayarda CortexKit yazılımını güncelleyin.
       *[other] { $computer } bilgisayarında CortexKit yazılımını güncelleyin.
    }
store_damaged = Kasanın verileri bozulmuş.
    .help = Hiçbir şeyi değiştirmeden önce bir tanılama raporu gönderin. Kurtarma anahtarı bozulmuş verileri onaramaz.
store_newer = Bu veriler daha yeni bir { -credential-vault } sürümüyle kaydedilmiş.
    .help = Açmak için CortexKit yazılımını güncelleyin.
store_not_private = { $computer ->
        [here] Bu bilgisayardaki başka hesaplar bazı kasa dosyalarına erişebiliyor.
        [unnamed] O bilgisayardaki başka hesaplar bazı kasa dosyalarına erişebiliyor.
       *[other] { $computer } bilgisayarındaki başka hesaplar bazı kasa dosyalarına erişebiliyor.
    }
    .help = Kasanın klasörünü ve dosyalarını yalnızca kendi kullanıcı hesabınızın açabildiğinden emin olun.
store_unreadable = Kasa kendi verilerini okuyamıyor.
    .help = Diskin dolu olup olmadığına bakın, ardından { -credential-vault } bölümünü yeniden başlatın.
sync_failed = Kayıtlı anahtarlar başka bir bilgisayarla eşitlenmiyor.
    .help = Nedenini görmek için eşitleme durumuna bakın.
sync_item_unreadable = { $computer ->
        [here] Kayıtlı bir anahtar burada açılamıyor, bu yüzden bu bilgisayar değişiklik göndermiyor.
        [unnamed] Kayıtlı bir anahtar bir bilgisayarda açılamıyor, bu yüzden oradan değişiklik gönderilmiyor.
       *[other] Kayıtlı bir anahtar { $computer } bilgisayarında açılamıyor, bu yüzden oradan değişiklik gönderilmiyor.
    }
    .help = Sorunu görmek için eşitleme durumuna bakın.
sync_key_unverified = Kasa, başka bir bilgisayarla eşitlemede kullanılan anahtarı doğrulayamıyor.
    .help = CortexKit yazılımını her iki bilgisayarda da güncelleyin.
sync_too_many_keys = { $computer ->
        [here] Bu bilgisayarda eşitlenemeyecek kadar çok kayıtlı anahtar var.
        [unnamed] Bir bilgisayarda eşitlenemeyecek kadar çok kayıtlı anahtar var.
       *[other] { $computer } bilgisayarında eşitlenemeyecek kadar çok kayıtlı anahtar var.
    }
    .help = Hangi anahtarlara artık ihtiyacınız olmadığına bakın.
sync_update_needed = Bu kasa, başka bir bilgisayarda yapılan bir değişikliği okuyamıyor.
    .help = { $computer ->
        [here] Bu bilgisayarda CortexKit yazılımını güncelleyin.
        [unnamed] Kasanın bulunduğu bilgisayarda CortexKit yazılımını güncelleyin.
       *[other] { $computer } bilgisayarında CortexKit yazılımını güncelleyin.
    }
transfer_approval_invalid = Diğer bilgisayardaki kasa onayı doğrulayamadı.
    .help = Onay verdiğiniz cihazın orada hâlâ bağlı olduğunu kontrol edin, ardından yeniden deneyin.
transfer_approvals_unavailable = Diğer bilgisayardaki kasa, orada onay isteyip isteyemeyeceğini kontrol edemedi.
    .help = O bilgisayardaki Alfonso uygulamasını kontrol edin, ardından yeniden deneyin.
transfer_binding_changed = Diğer bilgisayarla olan bağlantı artık doğrulanamıyor.
    .help = Yeniden denemeden önce { -connected-devices } bölümünde diğer bilgisayara bakın.
transfer_capacity = Diğer bilgisayardaki kasa şu anda başka istek alamıyor.
    .help = Açık istekler bitince yeniden deneyin.
transfer_clock = İki bilgisayarın saati aynı zamanı göstermiyor olabilir.
    .help = Her iki bilgisayarda da tarihi ve saati kontrol edin, ardından yeniden deneyin.
transfer_computer_removed = { $computer ->
        [here] Bu bilgisayar hesabınızdan kaldırıldı.
        [unnamed] O bilgisayar hesabınızdan kaldırıldı.
       *[other] { $computer } bilgisayarı hesabınızdan kaldırıldı.
    }
    .help = { $computer ->
        [here] Bu bilgisayarda hesabınızla yeniden oturum açın, ardından yeniden deneyin.
        [unnamed] O bilgisayarda hesabınızla yeniden oturum açın, ardından yeniden deneyin.
       *[other] O bilgisayarda hesabınızla yeniden oturum açın, ardından yeniden deneyin.
    }
transfer_expired = İsteği onaylama süresi doldu.
    .help = Kurtarma anahtarına hâlâ ihtiyacınız varsa yeniden isteyin.
transfer_key_unavailable = Diğer bilgisayar, istenen kurtarma anahtarını paylaşamıyor.
    .help = Yeniden denemeden önce o bilgisayardaki kurtarma anahtarını kontrol edin.
transfer_name_unusable = Kasa, diğer bilgisayarın gönderdiği bilgisayar adlarını kullanamadı.
    .help = { -connected-devices } bölümündeki adları kontrol edin, ardından yeniden deneyin.
transfer_no_reader = Şu anda diğer bilgisayarda bunu onaylayabilecek kimse yok.
    .help = Orada Alfonso uygulamasını açın ve isterse oturum açın ya da o bilgisayarla eşleştirilmiş bir telefon kullanın. Alfonso uygulamasını güncellemeniz gerekebilir.
transfer_process_changed = Diğer bilgisayardaki kasa istek sırasında yeniden başladı.
    .help = Kasa çalışmaya başlayınca yeniden deneyin.
transfer_receiver_busy = { $computer ->
        [here] Diğer bilgisayarda bu bilgisayardan gelen açık bir istek zaten var.
        [unnamed] Diğer bilgisayarda aynı bilgisayardan gelen açık bir istek zaten var.
       *[other] Diğer bilgisayarda { $computer } bilgisayarından gelen açık bir istek zaten var.
    }
    .help = O istek kapanınca yeniden deneyin veya isteği orada reddedin.
transfer_reply_invalid = Kasa, diğer bilgisayardan gelen yanıtı doğrulayamadı.
    .help = Alfonso uygulamasının her iki bilgisayarda da güncel olduğunu kontrol edin, ardından yeniden deneyin.
transfer_request_conflict = Diğer bilgisayardaki kasada bu istek için farklı bilgiler var.
    .help = Yeniden denemeden önce kasanın durumuna bakın.
transfer_request_unknown = Diğer bilgisayardaki kasa isteği bulamadı.
    .help = Yeniden denemeden önce kasanın durumuna bakın.
transfer_sender_changed = İstek sırasında diğer bilgisayarla bağlantı değişti. Örneğin, o bilgisayar yeniden başlatılmış olabilir.
    .help = O bilgisayar bağlanınca yeniden deneyin. Yine olursa { -connected-devices } bölümünde o bilgisayara bakın.
transfer_sender_unavailable = Diğer bilgisayardaki kasa yanıt vermedi.
    .help = O bilgisayarın çevrimiçi olduğundan ve kasasının açık olduğundan emin olun, ardından yeniden deneyin.
transfer_version = Diğer bilgisayardaki { -credential-vault } bu isteği desteklemiyor.
    .help = { -credential-vault } bölümünü o bilgisayarda güncelleyin.
vault_folder_moved = Kasanın anahtarı yalnızca klasör ilk yerindeyken çalışır.
    .help = Klasörü ilk yerine geri taşıyın. Kısayol işe yaramaz.
vault_folder_moved_recoverable = Kasanın anahtarı yalnızca klasör ilk yerindeyken çalışır.
    .help = Klasörü ilk yerine geri taşıyın veya kurtarma anahtarınızı kullanın.
vault_in_roaming_folder = Kasa hâlâ Windows sisteminin Roaming klasöründe.
    .help = { -credential-vault } bölümünü başlatmadan önce kasayı Local klasörüne taşıyın.
vault_locked = Kasa kilitli.
    .help = { $computer ->
        [here] Bu bilgisayarda kasanın durumuna bakın.
        [unnamed] O bilgisayarda kasanın durumuna bakın.
       *[other] { $computer } bilgisayarında kasanın durumuna bakın.
    }
vault_stalled = { -credential-vault } kendi durumunu kontrol etmeyi bıraktı.
    .help = { -credential-vault } bölümünü yeniden başlatın.
vault_update_needed = Diğer bilgisayardaki { -credential-vault } bu isteği desteklemiyor.
    .help = { -credential-vault } bölümünü o bilgisayarda güncelleyin.
writer_changed = Kasanın verilerini başka bir program devraldı. Bu kasa artık değişiklikleri kaydetmiyor.
    .help = { -credential-vault } bölümünü yeniden başlatın.
