removal_refused = { $computer ->
        [here] Geri aldığınız bir izin bu bilgisayarda hâlâ geçerli, çünkü geri alma işlemi kaydedilemedi.
        [unnamed] Geri aldığınız bir izin o bilgisayarda hâlâ geçerli, çünkü geri alma işlemi kaydedilemedi.
       *[other] Geri aldığınız bir izin { $computer } bilgisayarında hâlâ geçerli, çünkü geri alma işlemi kaydedilemedi.
    }
    .help = { $computer ->
        [here] { -browser-and-computer-use } bölümünü şimdilik kapatın, böylece izni hiçbir şey kullanamaz. Ardından cortexkit.io/support adresinden yardım isteyin.
        [unnamed] { -browser-and-computer-use } bölümünü o bilgisayarda şimdilik kapatın, böylece izni hiçbir şey kullanamaz. Ardından cortexkit.io/support adresinden yardım isteyin.
       *[other] { -browser-and-computer-use } bölümünü { $computer } bilgisayarında şimdilik kapatın, böylece izni hiçbir şey kullanamaz. Ardından cortexkit.io/support adresinden yardım isteyin.
    }
shared_change_not_saved = { $computer ->
        [here] Bilgisayarlarınızın ortak izinlerindeki bir değişiklik kaydedilemedi, bu yüzden bu bilgisayarda hâlâ eski izinler geçerli.
        [unnamed] Bilgisayarlarınızın ortak izinlerindeki bir değişiklik kaydedilemedi, bu yüzden bilgisayarlardan birinde hâlâ eski izinler geçerli.
       *[other] Bilgisayarlarınızın ortak izinlerindeki bir değişiklik kaydedilemedi, bu yüzden { $computer } bilgisayarında hâlâ eski izinler geçerli.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın diskinin dolu olup olmadığına bakın.
        [unnamed] O bilgisayarın diskinin dolu olup olmadığına bakın.
       *[other] { $computer } bilgisayarının diskinin dolu olup olmadığına bakın.
    }
removal_unfinished = { $computer ->
        [here] Geri aldığınız bir izin bu bilgisayarda hâlâ geçerli olabilir, çünkü geri alma işlemi henüz tamamlanmadı. Onay kartlarında verdiğiniz izinler de bunun bitmesini bekliyor.
        [unnamed] Geri aldığınız bir izin o bilgisayarda hâlâ geçerli olabilir, çünkü geri alma işlemi henüz tamamlanmadı. Onay kartlarında verdiğiniz izinler de bunun bitmesini bekliyor.
       *[other] Geri aldığınız bir izin { $computer } bilgisayarında hâlâ geçerli olabilir, çünkü geri alma işlemi henüz tamamlanmadı. Onay kartlarında verdiğiniz izinler de bunun bitmesini bekliyor.
    }
    .help = { $computer ->
        [here] Bu bitene kadar { -browser-and-computer-use } bölümünü kapatın. Birkaç dakikadan uzun sürerse { -connected-devices } bölümünü yeniden başlatın.
        [unnamed] Bu bitene kadar { -browser-and-computer-use } bölümünü o bilgisayarda kapatın. Birkaç dakikadan uzun sürerse { -connected-devices } bölümünü yeniden başlatın.
       *[other] Bu bitene kadar { -browser-and-computer-use } bölümünü { $computer } bilgisayarında kapatın. Birkaç dakikadan uzun sürerse { -connected-devices } bölümünü yeniden başlatın.
    }
deny_unread = { $computer ->
        [here] Birden fazla bilgisayar için koyduğunuz bir yasak bu bilgisayarda geçerli değil, çünkü bu { -browser-and-computer-use } sürümü yasağı okuyamıyor.
        [unnamed] Birden fazla bilgisayar için koyduğunuz bir yasak bilgisayarlardan birinde geçerli değil, çünkü bu { -browser-and-computer-use } sürümü yasağı okuyamıyor.
       *[other] Birden fazla bilgisayar için koyduğunuz bir yasak { $computer } bilgisayarında geçerli değil, çünkü bu { -browser-and-computer-use } sürümü yasağı okuyamıyor.
    }
    .help = { $computer ->
        [here] { -browser-and-computer-use } bölümünü güncelleyin. Fonsolarınızın bunu yapmasını istemiyorsanız o zamana kadar bölümü kapalı tutun.
        [unnamed] { -browser-and-computer-use } bölümünü güncelleyin. Fonsolarınızın bunu yapmasını istemiyorsanız o zamana kadar bölümü orada kapalı tutun.
       *[other] { -browser-and-computer-use } bölümünü güncelleyin. Fonsolarınızın bunu yapmasını istemiyorsanız o zamana kadar bölümü { $computer } bilgisayarında kapalı tutun.
    }
deny_of_another_group = { $computer ->
        [here] Birden fazla bilgisayar için koyduğunuz bir yasak bu bilgisayarda artık geçerli değil, çünkü bu bilgisayar artık o bilgisayar grubunda değil.
        [unnamed] Birden fazla bilgisayar için koyduğunuz bir yasak bilgisayarlardan birinde artık geçerli değil, çünkü o bilgisayar artık grupta değil.
       *[other] Birden fazla bilgisayar için koyduğunuz bir yasak { $computer } bilgisayarında artık geçerli değil, çünkü { $computer } artık o bilgisayar grubunda değil.
    }
    .help = { $computer ->
        [here] Hâlâ istiyorsanız Fonsolarınızın Apple Mail ile e-posta yazma ve gönderme yeteneğini bu bilgisayarda kapatın.
        [unnamed] Hâlâ istiyorsanız Fonsolarınızın Apple Mail ile e-posta yazma ve gönderme yeteneğini o bilgisayarda kapatın.
       *[other] Hâlâ istiyorsanız Fonsolarınızın Apple Mail ile e-posta yazma ve gönderme yeteneğini { $computer } bilgisayarında kapatın.
    }
deny_without_effect = { $computer ->
        [here] Birden fazla bilgisayar için koyduğunuz bir yasak bu bilgisayarda ya hiç geçerli değil ya da yalnızca kısmen geçerli.
        [unnamed] Birden fazla bilgisayar için koyduğunuz bir yasak bilgisayarlardan birinde ya hiç geçerli değil ya da yalnızca kısmen geçerli.
       *[other] Birden fazla bilgisayar için koyduğunuz bir yasak { $computer } bilgisayarında ya hiç geçerli değil ya da yalnızca kısmen geçerli.
    }
    .help = { $computer ->
        [here] Birden fazla bilgisayar için yalnızca Apple Mail ile e-posta göndermeyi, onu da tüm e-posta hesapları için birden yasaklayabilirsiniz. Diğer her şey için bu bilgisayarda izni geri alın veya yeteneği kapatın.
        [unnamed] Birden fazla bilgisayar için yalnızca Apple Mail ile e-posta göndermeyi, onu da tüm e-posta hesapları için birden yasaklayabilirsiniz. Diğer her şey için o bilgisayarda izni geri alın veya yeteneği kapatın.
       *[other] Birden fazla bilgisayar için yalnızca Apple Mail ile e-posta göndermeyi, onu da tüm e-posta hesapları için birden yasaklayabilirsiniz. Diğer her şey için { $computer } bilgisayarında izni geri alın veya yeteneği kapatın.
    }
permissions_were_open = { $computer ->
        [here] Bu bilgisayardaki başka hesaplar kayıtlı izinlerinizi değiştirebiliyordu. Artık değiştiremiyorlar.
        [unnamed] O bilgisayardaki başka hesaplar kayıtlı izinlerinizi değiştirebiliyordu. Artık değiştiremiyorlar.
       *[other] { $computer } bilgisayarındaki başka hesaplar kayıtlı izinlerinizi değiştirebiliyordu. Artık değiştiremiyorlar.
    }
    .help = İzinlerinizi gözden geçirin, çünkü başka bir hesap onları değiştirmiş olabilir.
signer_unread = { $computer ->
        [here] Telefonlarınızdan veya bilgisayarlarınızdan biriyle bir şeye izin verir, bir şeyi yasaklar veya bir izni geri alırsanız bunlar bu bilgisayarda henüz geçerli olmayabilir, çünkü bu { -browser-and-computer-use } sürümü onları doğrulayamıyor.
        [unnamed] Telefonlarınızdan veya bilgisayarlarınızdan biriyle bir şeye izin verir, bir şeyi yasaklar veya bir izni geri alırsanız bunlar bilgisayarlarınızdan birinde henüz geçerli olmayabilir, çünkü bu { -browser-and-computer-use } sürümü onları doğrulayamıyor.
       *[other] Telefonlarınızdan veya bilgisayarlarınızdan biriyle bir şeye izin verir, bir şeyi yasaklar veya bir izni geri alırsanız bunlar { $computer } bilgisayarında henüz geçerli olmayabilir, çünkü bu { -browser-and-computer-use } sürümü onları doğrulayamıyor.
    }
    .help = { $computer ->
        [here] { -browser-and-computer-use } bölümünü güncelleyin. O zamana kadar izinleri doğrudan bu bilgisayarda verin veya geri alın.
        [unnamed] { -browser-and-computer-use } bölümünü güncelleyin. O zamana kadar izinleri doğrudan o bilgisayarda verin veya geri alın.
       *[other] { -browser-and-computer-use } bölümünü güncelleyin. O zamana kadar izinleri doğrudan { $computer } bilgisayarında verin veya geri alın.
    }
connected_devices_silent = { $computer ->
        [here] { -connected-devices } yanıt vermiyor, bu yüzden diğer cihazlarınızda neye izin verdiğiniz, neyi yasakladığınız ve hangi izni geri aldığınız bu bilgisayara ulaşmıyor.
        [unnamed] { -connected-devices } yanıt vermiyor, bu yüzden diğer cihazlarınızda neye izin verdiğiniz, neyi yasakladığınız ve hangi izni geri aldığınız o bilgisayara ulaşmıyor.
       *[other] { -connected-devices } yanıt vermiyor, bu yüzden diğer cihazlarınızda neye izin verdiğiniz, neyi yasakladığınız ve hangi izni geri aldığınız { $computer } bilgisayarına ulaşmıyor.
    }
    .help = { $computer ->
        [here] Yanıt gelene kadar izinleri doğrudan bu bilgisayarda verin veya geri alın. Sorun sürerse { -connected-devices } bölümünü yeniden başlatın.
        [unnamed] Yanıt gelene kadar izinleri doğrudan o bilgisayarda verin veya geri alın. Sorun sürerse { -connected-devices } bölümünü yeniden başlatın.
       *[other] Yanıt gelene kadar izinleri doğrudan { $computer } bilgisayarında verin veya geri alın. Sorun sürerse { -connected-devices } bölümünü yeniden başlatın.
    }
permission_dated_ahead = { $computer ->
        [here] İzin verme, yasaklama veya izni geri alma kararlarınızdan biri bu bilgisayarda henüz geçerli değil, çünkü tarihi gelecekte görünüyor.
        [unnamed] İzin verme, yasaklama veya izni geri alma kararlarınızdan biri o bilgisayarda henüz geçerli değil, çünkü tarihi gelecekte görünüyor.
       *[other] İzin verme, yasaklama veya izni geri alma kararlarınızdan biri { $computer } bilgisayarında henüz geçerli değil, çünkü tarihi gelecekte görünüyor.
    }
    .help = Bilgisayarlarınızın ve telefonlarınızın saatlerinin doğru olduğunu kontrol edin.
message_service_unreachable = { -browser-and-computer-use } şu anda diğer { -cortexkit } bölümlerinden haber alamıyor, bu yüzden geri aldığınız bir izin bir süre daha geçerli kalabilir.
    .help = { $computer ->
        [here] Sorun sürerse bu bilgisayarı yeniden başlatın.
        [unnamed] Sorun sürerse o bilgisayarı yeniden başlatın.
       *[other] Sorun sürerse { $computer } bilgisayarını yeniden başlatın.
    }
permission_files_unsafe = { $computer ->
        [here] Kayıtlı izinleriniz şu anda geçerli değil, çünkü bu bilgisayardaki başka hesaplar onları değiştirebilir.
        [unnamed] Kayıtlı izinleriniz şu anda geçerli değil, çünkü o bilgisayardaki başka hesaplar onları değiştirebilir.
       *[other] Kayıtlı izinleriniz şu anda geçerli değil, çünkü { $computer } bilgisayarındaki başka hesaplar onları değiştirebilir.
    }
    .help = { -cortexkit } kendini denetlesin. Ne yapmanız gerektiğini size söyler.
permissions_unreadable = Kayıtlı izinleriniz okunamıyor, bu yüzden Fonsolarınız daha önce izin verdiğiniz şeyleri yeniden soruyor.
    .help = { -cortexkit } kendini denetlesin. Ne yapmanız gerektiğini size söyler.
removal_newer = { $computer ->
        [here] Onay kartlarında verdiğiniz izinler bu bilgisayarda geçerli değil, çünkü bu { -browser-and-computer-use } sürümü geri aldığınız bir izni okuyamıyor.
        [unnamed] Onay kartlarında verdiğiniz izinler o bilgisayarda geçerli değil, çünkü bu { -browser-and-computer-use } sürümü geri aldığınız bir izni okuyamıyor.
       *[other] Onay kartlarında verdiğiniz izinler { $computer } bilgisayarında geçerli değil, çünkü bu { -browser-and-computer-use } sürümü geri aldığınız bir izni okuyamıyor.
    }
    .help = { -browser-and-computer-use } bölümünü güncelleyin.
removal_not_saved = Onay kartlarında verdiğiniz izinler şimdilik geçerli değil, çünkü izin geri alma işlemlerinizden biri kaydedilemedi.
    .help = { $computer ->
        [here] Bu bilgisayarın diskinin dolu olup olmadığına bakın.
        [unnamed] O bilgisayarın diskinin dolu olup olmadığına bakın.
       *[other] { $computer } bilgisayarının diskinin dolu olup olmadığına bakın.
    }
removals_unreachable = Onay kartlarında verdiğiniz izinler şimdilik geçerli değil, çünkü { -browser-and-computer-use } hangi izinleri geri aldığınızı öğrenemiyor.
    .help = { $computer ->
        [here] Sorun sürerse bu bilgisayarı yeniden başlatın.
        [unnamed] Sorun sürerse o bilgisayarı yeniden başlatın.
       *[other] Sorun sürerse { $computer } bilgisayarını yeniden başlatın.
    }
removals_still_checked = Onay kartlarında verdiğiniz izinler şimdilik geçerli değil, çünkü { -browser-and-computer-use } hangi izinleri geri aldığınızı hâlâ kontrol ediyor.
    .help = { $computer ->
        [here] Sorun sürerse bu bilgisayarı yeniden başlatın.
        [unnamed] Sorun sürerse o bilgisayarı yeniden başlatın.
       *[other] Sorun sürerse { $computer } bilgisayarını yeniden başlatın.
    }
permission_change_interrupted = İzinlerinizdeki bir değişiklik yarıda kaldı, bu yüzden şimdilik web siteleri ve uygulamalar için izin veremiyor veya verdiğiniz izinleri geri alamıyorsunuz.
    .help = Değişikliğin tamamlanması için { -browser-and-computer-use } bölümünü yeniden başlatın. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
shared_permissions_unreadable = { $computer ->
        [here] Bilgisayarlarınızın ortak izinleri okunamıyor, bu yüzden bu bilgisayarda hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
        [unnamed] Bilgisayarlarınızın ortak izinleri okunamıyor, bu yüzden bilgisayarlardan birinde hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
       *[other] Bilgisayarlarınızın ortak izinleri okunamıyor, bu yüzden { $computer } bilgisayarında hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
    }
    .help = { -browser-and-computer-use } bölümünü yeniden başlatın. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
shared_permissions_newer = { $computer ->
        [here] Bilgisayarlarınızın ortak izinlerini daha yeni bir { -browser-and-computer-use } sürümü kaydetmiş, bu yüzden bu bilgisayarda hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
        [unnamed] Bilgisayarlarınızın ortak izinlerini daha yeni bir { -browser-and-computer-use } sürümü kaydetmiş, bu yüzden bilgisayarlardan birinde hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
       *[other] Bilgisayarlarınızın ortak izinlerini daha yeni bir { -browser-and-computer-use } sürümü kaydetmiş, bu yüzden { $computer } bilgisayarında hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
    }
    .help = { -browser-and-computer-use } bölümünü güncelleyin.
shared_permissions_not_opened = { $computer ->
        [here] Bilgisayarlarınızın ortak izinleri kaydedilemedi, bu yüzden bu bilgisayarda hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
        [unnamed] Bilgisayarlarınızın ortak izinleri kaydedilemedi, bu yüzden bilgisayarlardan birinde hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
       *[other] Bilgisayarlarınızın ortak izinleri kaydedilemedi, bu yüzden { $computer } bilgisayarında hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın diskinin dolu olup olmadığına bakın. Otomatik olarak yeniden denenecek.
        [unnamed] O bilgisayarın diskinin dolu olup olmadığına bakın. Otomatik olarak yeniden denenecek.
       *[other] { $computer } bilgisayarının diskinin dolu olup olmadığına bakın. Otomatik olarak yeniden denenecek.
    }
shared_permissions_missing = { $computer ->
        [here] Bilgisayarlarınızın ortak izinleri bu bilgisayarda bulunamıyor, bu yüzden burada hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
        [unnamed] Bilgisayarlarınızın ortak izinleri bilgisayarlardan birinde bulunamıyor, bu yüzden orada hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
       *[other] Bilgisayarlarınızın ortak izinleri { $computer } bilgisayarında bulunamıyor, bu yüzden orada hiçbiri geçerli değil. Bilgisayar bir Mac ise hiçbir Fonso e-posta da gönderemez. Yasakladığınız şeyler yasak kalır.
    }
    .help = Birkaç dakikadan uzun sürerse { -connected-devices } bölümünü yeniden başlatın.
shared_permissions_paused = { $computer ->
        [here] Bu bilgisayar diğer bilgisayarlarınızda yapılan bir değişikliği kaçırıp kaçırmadığını henüz bilmiyor. Bilgisayar bunu öğrenene kadar bilgisayarlarınızın ortak izinleri burada geçerli olmaz ve Fonsolar sizden yeniden izin ister.
        [unnamed] O bilgisayar diğer bilgisayarlarınızda yapılan bir değişikliği kaçırıp kaçırmadığını henüz bilmiyor. Bilgisayar bunu öğrenene kadar bilgisayarlarınızın ortak izinleri orada geçerli olmaz ve Fonsolar sizden yeniden izin ister.
       *[other] { $computer } bilgisayarı diğer bilgisayarlarınızda yapılan bir değişikliği kaçırıp kaçırmadığını henüz bilmiyor. Bilgisayar bunu öğrenene kadar bilgisayarlarınızın ortak izinleri orada geçerli olmaz ve Fonsolar sizden yeniden izin ister.
    }
    .help = Bu durum sürerse nedenini Alfonso uygulamasının “Bilgisayarlar” sayfasında görebilirsiniz.
email_still_handed_over = Onay kartlarında verdiğiniz izinler şimdilik geçerli değil, çünkü Apple Mail hâlâ bir e-postayla meşgul.
    .help = { $computer ->
        [here] Birkaç dakikadan uzun sürerse bu bilgisayarda Mail uygulamasından çıkıp yeniden açın.
        [unnamed] Birkaç dakikadan uzun sürerse o bilgisayarda Mail uygulamasından çıkıp yeniden açın.
       *[other] Birkaç dakikadan uzun sürerse { $computer } bilgisayarında Mail uygulamasından çıkıp yeniden açın.
    }
deleted_fonso_browser_left = { $computer ->
        [here] Silinmiş bir Fonso için kullanılan tarayıcı henüz kaldırılamadı, bu yüzden oradaki oturumlar hâlâ bu bilgisayarda olabilir.
        [unnamed] Silinmiş bir Fonso için kullanılan tarayıcı henüz kaldırılamadı, bu yüzden oradaki oturumlar hâlâ o bilgisayarda olabilir.
       *[other] Silinmiş bir Fonso için kullanılan tarayıcı henüz kaldırılamadı, bu yüzden oradaki oturumlar hâlâ { $computer } bilgisayarında olabilir.
    }
    .help = { $computer ->
        [here] Bu bilgisayarı yeniden başlatın. Ardından yeniden denenecek.
        [unnamed] O bilgisayarı yeniden başlatın. Ardından yeniden denenecek.
       *[other] { $computer } bilgisayarını yeniden başlatın. Ardından yeniden denenecek.
    }
mail_text_left_no_permission = Bir e-postanın metni Mail uygulamasında kalmış olabilir ve Alfonso uygulamasının onu kaldırma izni yok.
    .help = { $computer ->
        [here] Bu bilgisayardaki Mail uygulamasında “Alfonso temporary text” adlı imzayı silin.
        [unnamed] O bilgisayardaki Mail uygulamasında “Alfonso temporary text” adlı imzayı silin.
       *[other] { $computer } bilgisayarındaki Mail uygulamasında “Alfonso temporary text” adlı imzayı silin.
    }
mail_text_left = Bir e-postanın metni, Mail uygulamasında “Alfonso temporary text” adlı imza olarak kalmış olabilir.
    .help = { $computer ->
        [here] Bu bilgisayarda Mail uygulamasını açın. Alfonso ardından imzayı kaldırır.
        [unnamed] O bilgisayarda Mail uygulamasını açın. Alfonso ardından imzayı kaldırır.
       *[other] { $computer } bilgisayarında Mail uygulamasını açın. Alfonso ardından imzayı kaldırır.
    }
mail_limits_damaged = { -browser-and-computer-use }, Apple Mail erişiminin sınırlarını okuyamıyor. Fonsolar Apple Mail yeteneklerini kullanamıyor.
    .help = cortexkit.io/support adresinden yardım isteyin.
mail_limits_newer = Apple Mail erişiminin sınırlarını daha yeni bir sürüm kaydetmiş.
    .help = { -browser-and-computer-use } bölümünü güncelleyin.
service_too_old = { -cortexkit }, { -browser-and-computer-use } için çok eski, bu yüzden bazı şeyler çalışmıyor.
    .help = { -cortexkit } yazılımını güncelleyin.
settings_refused = { -browser-and-computer-use } kendi ayarlarını kullanamıyor, bu yüzden Fonsolarınızın istediği her şeyi reddediyor.
    .help = Ayarlarda neyin yanlış olduğuna bakın.
settings_missing = { -browser-and-computer-use } kendi ayarlarını henüz almadı. O zamana kadar Fonsolarınızın istediği her şeyi reddediyor.
    .help = Sorun sürerse ayarların neden eksik olduğuna bakın.
still_starting = { -browser-and-computer-use } bölümünün başlaması uzun sürüyor. Bu bitene kadar Fonsolarınızın istediği her şey reddediliyor.
    .help = Sorun sürerse kendi ayarlarını bekleyip beklemediğine bakın.
moves_unreadable = { -browser-and-computer-use }, Fonsolarınızın istediği her şeyi reddediyor, çünkü hangi Fonsoların başka bir bilgisayara taşındığını okuyamıyor.
    .help = Sorun sürerse cortexkit.io/support adresinden yardım isteyin.
activity_not_saved = Fonsolarınızın tarayıcılarda ve uygulamalarda yaptıkları günlüğe yazılamıyor. Yine de çalışmaya devam edebilirler.
    .help = { $computer ->
        [here] Bu bilgisayarın diskinin dolu olup olmadığına bakın.
        [unnamed] O bilgisayarın diskinin dolu olup olmadığına bakın.
       *[other] { $computer } bilgisayarının diskinin dolu olup olmadığına bakın.
    }
calls_not_saved = { -browser-and-computer-use }, Fonsolarınızın istediği her şeyi reddediyor, çünkü kayıt tutamıyor.
    .help = Sorun sürerse diskte yer açın ve { -browser-and-computer-use } bölümünü yeniden başlatın. Bu işe yaramazsa { -cortexkit } kendini denetlesin.
cards_newer = Fonsolarınız sizden yeni bir şey isteyemiyor, çünkü açık onay kartlarının listesini daha yeni bir { -browser-and-computer-use } sürümü kaydetmiş.
    .help = { -browser-and-computer-use } bölümünü güncelleyin.
cards_unreadable = Fonsolarınız sizden yeni bir şey isteyemiyor, çünkü açık onay kartlarının listesi okunamıyor.
    .help = { -cortexkit } kendini denetlesin. Ne yapmanız gerektiğini size söyler.
chrome_not_listened = { $computer ->
        [here] Fonsolarınız bu bilgisayardaki Chrome tarayıcınıza ulaşamıyor, çünkü Alfonso uzantısıyla bağlantı kurulamadı.
        [unnamed] Fonsolarınız o bilgisayardaki Chrome tarayıcınıza ulaşamıyor, çünkü Alfonso uzantısıyla bağlantı kurulamadı.
       *[other] Fonsolarınız { $computer } bilgisayarındaki Chrome tarayıcınıza ulaşamıyor, çünkü Alfonso uzantısıyla bağlantı kurulamadı.
    }
    .help = { $computer ->
        [here] Sorun sürerse bu bilgisayarı yeniden başlatın.
        [unnamed] Sorun sürerse o bilgisayarı yeniden başlatın.
       *[other] Sorun sürerse { $computer } bilgisayarını yeniden başlatın.
    }
private_record_unreadable = { -browser-and-computer-use }, hangi sohbetlerde e-posta gibi özel bir şey geçtiğini okuyamıyor. Şimdilik tüm sohbetler özel sayılıyor, bu yüzden bir sohbet yapay zekâ sağlayıcısına gönderilmeden önce size sorulabilir.
    .help = { -cortexkit } kendini denetlesin. Ne yapmanız gerektiğini size söyler.
computer_id_missing = { $computer ->
        [here] Bu bilgisayarın kimliği okunamıyor, bu yüzden izinler kalıcı olarak kaydedilemiyor veya geri alınamıyor.
        [unnamed] O bilgisayarın kimliği okunamıyor, bu yüzden izinler kalıcı olarak kaydedilemiyor veya geri alınamıyor.
       *[other] { $computer } bilgisayarının kimliği okunamıyor, bu yüzden izinler kalıcı olarak kaydedilemiyor veya geri alınamıyor.
    }
    .help = { $computer ->
        [here] Bu bilgisayarı yeniden başlatın. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
        [unnamed] O bilgisayarı yeniden başlatın. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
       *[other] { $computer } bilgisayarını yeniden başlatın. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
    }
shared_permissions_nearly_full = Bilgisayarlarınızın ortak izinlerindeki değişiklikler için neredeyse hiç yer kalmadı. Şimdilik her şey çalışıyor.
    .help = İzinleri geri almak yer açmaz. Yer tamamen dolmadan cortexkit.io/support adresinden yardım isteyin.
action_doesnt_end = Bir uygulamada veya tarayıcıda süren bir işlem bitmiyor, bu yüzden sonraki işlemlerin beklemesi gerekebilir.
    .help = Birkaç dakikadan uzun sürerse { -browser-and-computer-use } bölümünü yeniden başlatın.
action_takes_long = Bir Fonso bir uygulamada veya tarayıcıda alışılmadık derecede uzun süren bir işlem yapıyor, bu yüzden diğer işlemlerin beklemesi gerekebilir.
    .help = İşlem bitmezse { -browser-and-computer-use } bölümünü yeniden başlatın.
answers_slowly = { -browser-and-computer-use } şu anda yavaş yanıt veriyor, bu yüzden Fonsolarınızın beklemesi gerekebilir.
    .help = Birkaç dakikadan uzun sürerse { -browser-and-computer-use } bölümünü yeniden başlatın.
saves_slowly = { -browser-and-computer-use } çok yavaş kayıt yapabiliyor, bu yüzden Fonsolarınızın bazı işlemleri reddediliyor.
    .help = { $computer ->
        [here] Sorun sürerse diskin dolu olup olmadığına bakın ve bu bilgisayarı yeniden başlatın.
        [unnamed] Sorun sürerse diskin dolu olup olmadığına bakın ve o bilgisayarı yeniden başlatın.
       *[other] Sorun sürerse diskin dolu olup olmadığına bakın ve { $computer } bilgisayarını yeniden başlatın.
    }
abilities_being_checked = Yüklü yeteneklerin listesi şu anda kontrol ediliyor.
    .help = Biraz sonra yeniden deneyin.
ability_changed = Bu yetenek veya onun için seçebilecekleriniz bu arada değişti.
    .help = Yeteneği açmadan önce yeniden bakın.
ability_copy_invalid = Bu yetenek çalışmıyor, çünkü dosyaları eksik veya değiştirilmiş.
    .help = Yeteneği kaldırıp yeniden yükleyin.
ability_host_unavailable = Bu { -browser-and-computer-use } sürümü yalnızca yerleşik yetenekleri kullanabiliyor, sonradan yüklenenleri kullanamıyor.
    .help = Yerleşik bir yetenek kullanın veya { -browser-and-computer-use } bölümünü güncelleyin.
ability_not_installed = Bu yetenek artık yüklü değil.
    .help = Hâlâ kullanmak istiyorsanız yeniden yükleyin.
ability_permissions_newer = Hangi yeteneklerin açık olduğunu daha yeni bir { -browser-and-computer-use } sürümü kaydetmiş. Bu sürüm onu okuyamıyor.
    .help = { -browser-and-computer-use } bölümünü güncelleyin.
ability_permissions_not_saved = Değişiklik kaydedilemedi.
    .help = { $computer ->
        [here] Bu bilgisayarın diskinin dolu olup olmadığına bakın. Sonra yeteneğin açık mı kapalı mı olduğuna bakın.
        [unnamed] O bilgisayarın diskinin dolu olup olmadığına bakın. Sonra yeteneğin açık mı kapalı mı olduğuna bakın.
       *[other] { $computer } bilgisayarının diskinin dolu olup olmadığına bakın. Sonra yeteneğin açık mı kapalı mı olduğuna bakın.
    }
ability_permissions_unreadable = { -browser-and-computer-use } hangi yeteneklerin açık olduğunu okuyamıyor, bu yüzden hiçbir yetenek kullanılamıyor, açılamıyor veya kapatılamıyor.
    .help = { -cortexkit } kendini denetlesin. Ne yapmanız gerektiğini size söyler.
ability_unknown = { $computer ->
        [here] Bu bilgisayarda böyle bir yetenek yok.
        [unnamed] O bilgisayarda böyle bir yetenek yok.
       *[other] { $computer } bilgisayarında böyle bir yetenek yok.
    }
    .help = Yetenek listesine yeniden bakın.
ability_version_revoked = Yayıncı, yeteneğin bu sürümünü geri çekti.
    .help = Yeteneği kaldırın veya düzeltilmiş bir sürümünü yükleyin.
address_invalid = Bu, tek ve eksiksiz bir e-posta adresi değil.
    .help = Yalnızca bir e-posta adresi girin, örneğin billing@example.com.
address_taken = Bu adres zaten başka bir Fonso için kullanılıyor.
    .help = Başka bir adres girin veya önce diğer Fonso için bu yeteneği kapatın.
nothing_to_pick = { $computer ->
        [here] Bu bilgisayarda bu yetenek için seçebileceğiniz bir şey yok.
        [unnamed] O bilgisayarda bu yetenek için seçebileceğiniz bir şey yok.
       *[other] { $computer } bilgisayarında bu yetenek için seçebileceğiniz bir şey yok.
    }
    .help = Önce bir şey ekleyin, örneğin bir takvim. Sonra yeniden deneyin.
platform_unlisted = { $computer ->
        [here] Yayıncı bu yeteneği bu bilgisayarın sistemi için sunmuyor.
        [unnamed] Yayıncı bu yeteneği o bilgisayarın sistemi için sunmuyor.
       *[other] Yayıncı bu yeteneği { $computer } bilgisayarının sistemi için sunmuyor.
    }
    .help = Yeteneği, desteklediği bir bilgisayarda kullanın.
reach_unenforceable = { $computer ->
        [here] { -browser-and-computer-use }, bu yeteneğin bu bilgisayarda yalnızca izin verilen uygulamaları ve web sitelerini kullanmasını sağlayamıyor. Bu yüzden yetenek kapalı kalıyor.
        [unnamed] { -browser-and-computer-use }, bu yeteneğin o bilgisayarda yalnızca izin verilen uygulamaları ve web sitelerini kullanmasını sağlayamıyor. Bu yüzden yetenek kapalı kalıyor.
       *[other] { -browser-and-computer-use }, bu yeteneğin { $computer } bilgisayarında yalnızca izin verilen uygulamaları ve web sitelerini kullanmasını sağlayamıyor. Bu yüzden yetenek kapalı kalıyor.
    }
    .help = Bu yeteneği başka bir bilgisayarda kullanın.
mail_may_still_finish = Kapattığınız veya geri aldığınız şey artık geçerli değil. En fazla, Apple Mail uygulamasının zaten aldığı bir e-posta gönderilir veya taslak olarak kaydedilir.
records_not_moved = { $computer ->
        [here] Bu bilgisayardaki son işlemlerin kaydı okunamıyor veya taşınamıyor. Bu yüzden yedekten hiçbir şey geri getirilmiyor ve her şey olduğu gibi kalıyor.
        [unnamed] Bilgisayarlarınızdan birindeki son işlemlerin kaydı okunamıyor veya taşınamıyor. Bu yüzden yedekten hiçbir şey geri getirilmiyor ve her şey olduğu gibi kalıyor.
       *[other] { $computer } bilgisayarındaki son işlemlerin kaydı okunamıyor veya taşınamıyor. Bu yüzden yedekten hiçbir şey geri getirilmiyor ve her şey olduğu gibi kalıyor.
    }
    .help = Diskin dolu olmadığını kontrol edin, { -browser-and-computer-use } bölümünü yeniden başlatın ve yeniden deneyin.
store_setup_needed = { $store ->
        [calendar] { -browser-and-computer-use } için takvimlerinizi okuma izni henüz verilmedi.
        [contacts] { -browser-and-computer-use } için kişilerinizi okuma izni henüz verilmedi.
        [mail] { -browser-and-computer-use } için e-postalarınızı okuma izni henüz verilmedi.
        [messages] { -browser-and-computer-use } için “Mesajlar” uygulamasındaki sohbetlerinizi okuma izni henüz verilmedi.
        [notes] { -browser-and-computer-use } için “Notlar” uygulamasındaki notlarınızı okuma izni henüz verilmedi.
        [reminders] { -browser-and-computer-use } için anımsatıcılarınızı okuma izni henüz verilmedi.
       *[other] { -browser-and-computer-use } için bu verileri okuma izni henüz verilmedi.
    }
    .help = { $computer ->
        [here] Bu bilgisayarda izin verin, sonra yeniden deneyin.
        [unnamed] Doğrudan o bilgisayarda izin verin, sonra yeniden deneyin.
       *[other] Doğrudan { $computer } bilgisayarında izin verin, sonra yeniden deneyin.
    }
store_setup_declined = { $store ->
        [calendar] { -browser-and-computer-use } bölümünün takvimlerinizi okumasına izin verilmedi.
        [contacts] { -browser-and-computer-use } bölümünün kişilerinizi okumasına izin verilmedi.
        [mail] { -browser-and-computer-use } bölümünün e-postalarınızı okumasına izin verilmedi.
        [messages] { -browser-and-computer-use } bölümünün “Mesajlar” uygulamasındaki sohbetlerinizi okumasına izin verilmedi.
        [notes] { -browser-and-computer-use } bölümünün “Notlar” uygulamasındaki notlarınızı okumasına izin verilmedi.
        [reminders] { -browser-and-computer-use } bölümünün anımsatıcılarınızı okumasına izin verilmedi.
       *[other] { -browser-and-computer-use } bölümünün bu verileri okumasına izin verilmedi.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın sistem ayarlarında izin verin, sonra yeniden deneyin.
        [unnamed] O bilgisayarın sistem ayarlarında izin verin, sonra yeniden deneyin.
       *[other] { $computer } bilgisayarının sistem ayarlarında izin verin, sonra yeniden deneyin.
    }
store_slow = { $store ->
        [calendar] Takvimlerinizi okumak çok uzun sürdü.
        [contacts] Kişilerinizi okumak çok uzun sürdü.
        [mail] E-postalarınızı okumak çok uzun sürdü.
        [messages] “Mesajlar” uygulamasındaki sohbetlerinizi okumak çok uzun sürdü.
        [notes] “Notlar” uygulamasındaki notlarınızı okumak çok uzun sürdü.
        [reminders] Anımsatıcılarınızı okumak çok uzun sürdü.
       *[other] Bu verileri okumak çok uzun sürdü.
    }
    .help = Biraz sonra yeniden deneyin.
store_unsupported = { $computer ->
        [here] { $store ->
            [calendar] Takvimleriniz bu bilgisayarın sistemiyle okunamıyor.
            [contacts] Kişileriniz bu bilgisayarın sistemiyle okunamıyor.
            [mail] E-postalarınız bu bilgisayarın sistemiyle okunamıyor.
            [messages] “Mesajlar” uygulamasındaki sohbetleriniz bu bilgisayarın sistemiyle okunamıyor.
            [notes] “Notlar” uygulamasındaki notlarınız bu bilgisayarın sistemiyle okunamıyor.
            [reminders] Anımsatıcılarınız bu bilgisayarın sistemiyle okunamıyor.
           *[other] Bu veriler bu bilgisayarın sistemiyle okunamıyor.
        }
        [unnamed] { $store ->
            [calendar] Takvimleriniz o bilgisayarın sistemiyle okunamıyor.
            [contacts] Kişileriniz o bilgisayarın sistemiyle okunamıyor.
            [mail] E-postalarınız o bilgisayarın sistemiyle okunamıyor.
            [messages] “Mesajlar” uygulamasındaki sohbetleriniz o bilgisayarın sistemiyle okunamıyor.
            [notes] “Notlar” uygulamasındaki notlarınız o bilgisayarın sistemiyle okunamıyor.
            [reminders] Anımsatıcılarınız o bilgisayarın sistemiyle okunamıyor.
           *[other] Bu veriler o bilgisayarın sistemiyle okunamıyor.
        }
       *[other] { $store ->
            [calendar] Takvimleriniz { $computer } bilgisayarının sistemiyle okunamıyor.
            [contacts] Kişileriniz { $computer } bilgisayarının sistemiyle okunamıyor.
            [mail] E-postalarınız { $computer } bilgisayarının sistemiyle okunamıyor.
            [messages] “Mesajlar” uygulamasındaki sohbetleriniz { $computer } bilgisayarının sistemiyle okunamıyor.
            [notes] “Notlar” uygulamasındaki notlarınız { $computer } bilgisayarının sistemiyle okunamıyor.
            [reminders] Anımsatıcılarınız { $computer } bilgisayarının sistemiyle okunamıyor.
           *[other] Bu veriler { $computer } bilgisayarının sistemiyle okunamıyor.
        }
    }
    .help = Sistemi güncellemek işe yarayabilir. Yaramazsa başka bir bilgisayar kullanın.
store_format_unknown = { $store ->
        [calendar] Takvimleriniz okunamıyor, çünkü bu { -browser-and-computer-use } sürümü takvimlerinizin nasıl kaydedildiğini bilmiyor.
        [contacts] Kişileriniz okunamıyor, çünkü bu { -browser-and-computer-use } sürümü kişilerinizin nasıl kaydedildiğini bilmiyor.
        [mail] E-postalarınız okunamıyor, çünkü bu { -browser-and-computer-use } sürümü e-postalarınızın nasıl kaydedildiğini bilmiyor.
        [messages] “Mesajlar” uygulamasındaki sohbetleriniz okunamıyor, çünkü bu { -browser-and-computer-use } sürümü bu sohbetlerin nasıl kaydedildiğini bilmiyor.
        [notes] “Notlar” uygulamasındaki notlarınız okunamıyor, çünkü bu { -browser-and-computer-use } sürümü bu notların nasıl kaydedildiğini bilmiyor.
        [reminders] Anımsatıcılarınız okunamıyor, çünkü bu { -browser-and-computer-use } sürümü anımsatıcılarınızın nasıl kaydedildiğini bilmiyor.
       *[other] Bu veriler okunamıyor, çünkü bu { -browser-and-computer-use } sürümü bunların nasıl kaydedildiğini bilmiyor.
    }
    .help = { -browser-and-computer-use } bölümünü güncelleyin.
store_failed = { $store ->
        [calendar] Takvimleriniz şu anda okunamıyor.
        [contacts] Kişileriniz şu anda okunamıyor.
        [mail] E-postalarınız şu anda okunamıyor.
        [messages] “Mesajlar” uygulamasındaki sohbetleriniz şu anda okunamıyor.
        [notes] “Notlar” uygulamasındaki notlarınız şu anda okunamıyor.
        [reminders] Anımsatıcılarınız şu anda okunamıyor.
       *[other] Bu veriler şu anda okunamıyor.
    }
    .help = Biraz sonra yeniden deneyin. Sorun sürerse bu verilerin bulunduğu uygulamanın çalışıp çalışmadığına bakın.
reader_unverified = { $store ->
        [calendar] Takvimleriniz okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
        [contacts] Kişileriniz okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
        [mail] E-postalarınız okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
        [messages] “Mesajlar” uygulamasındaki sohbetleriniz okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
        [notes] “Notlar” uygulamasındaki notlarınız okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
        [reminders] Anımsatıcılarınız okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
       *[other] Bu veriler okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
    }
    .help = { -browser-and-computer-use } bölümünü güncelleyin veya yeniden yükleyin.
mail_missing = { $computer ->
        [here] Bu bilgisayardaki Apple Mail uygulamasında e-posta yok.
        [unnamed] O bilgisayardaki Apple Mail uygulamasında e-posta yok.
       *[other] { $computer } bilgisayarındaki Apple Mail uygulamasında e-posta yok.
    }
    .help = { $computer ->
        [here] Bu bilgisayarda Mail uygulamasını açın, bir e-posta hesabı ekleyin ve e-postalarınız gelene kadar bekleyin. Sonra yeniden deneyin.
        [unnamed] O bilgisayarda Mail uygulamasını açın, bir e-posta hesabı ekleyin ve e-postalarınız gelene kadar bekleyin. Sonra yeniden deneyin.
       *[other] { $computer } bilgisayarında Mail uygulamasını açın, bir e-posta hesabı ekleyin ve e-postalarınız gelene kadar bekleyin. Sonra yeniden deneyin.
    }
messages_missing = { $computer ->
        [here] Bu bilgisayardaki “Mesajlar” uygulamasında sohbet yok.
        [unnamed] O bilgisayardaki “Mesajlar” uygulamasında sohbet yok.
       *[other] { $computer } bilgisayarındaki “Mesajlar” uygulamasında sohbet yok.
    }
    .help = { $computer ->
        [here] Bu bilgisayarda “Mesajlar” uygulamasını başlatın, oturum açın ve sohbetleriniz gelene kadar bekleyin. Sonra yeniden deneyin.
        [unnamed] O bilgisayarda “Mesajlar” uygulamasını başlatın, oturum açın ve sohbetleriniz gelene kadar bekleyin. Sonra yeniden deneyin.
       *[other] { $computer } bilgisayarında “Mesajlar” uygulamasını başlatın, oturum açın ve sohbetleriniz gelene kadar bekleyin. Sonra yeniden deneyin.
    }
calendar_missing = { $computer ->
        [here] Bu bilgisayarda okunabilecek bir takvim yok.
        [unnamed] O bilgisayarda okunabilecek bir takvim yok.
       *[other] { $computer } bilgisayarında okunabilecek bir takvim yok.
    }
    .help = GNOME Calendar veya Evolution yükleyip bir takvim ekleyin. Sonra yeniden deneyin.
reminders_missing = { $computer ->
        [here] Bu bilgisayarda okunabilecek bir görev listesi yok.
        [unnamed] O bilgisayarda okunabilecek bir görev listesi yok.
       *[other] { $computer } bilgisayarında okunabilecek bir görev listesi yok.
    }
    .help = Evolution yükleyip bir görev listesi ekleyin. Sonra yeniden deneyin.
contacts_missing = { $computer ->
        [here] Bu bilgisayarda okunabilecek bir adres defteri yok.
        [unnamed] O bilgisayarda okunabilecek bir adres defteri yok.
       *[other] { $computer } bilgisayarında okunabilecek bir adres defteri yok.
    }
    .help = GNOME Contacts veya Evolution yükleyip bir adres defteri ekleyin. Sonra yeniden deneyin.
check_declined = “Siz olduğunuzu doğrulayın” sorusuna hayır cevabı verildi veya doğrulama çok fazla kez başarısız oldu.
    .help = Yeteneği hâlâ açmak istiyorsanız yeniden deneyin.
check_not_completed = “Siz olduğunuzu doğrulayın” sorusu kapatıldı veya soruya zamanında cevap verilmedi.
    .help = Yeniden deneyin ve soruyu cevaplayın.
check_unavailable = { $computer ->
        [here] “Siz olduğunuzu doğrulayın” sorusu şu anda bu bilgisayarda gösterilemiyor.
        [unnamed] “Siz olduğunuzu doğrulayın” sorusu şu anda o bilgisayarda gösterilemiyor.
       *[other] “Siz olduğunuzu doğrulayın” sorusu şu anda { $computer } bilgisayarında gösterilemiyor.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın ekranı kilitliyse kilidini açın. Sonra yeniden deneyin.
        [unnamed] O bilgisayarın ekranı kilitliyse kilidini açın. Sonra yeniden deneyin.
       *[other] { $computer } bilgisayarının ekranı kilitliyse kilidini açın. Sonra yeniden deneyin.
    }
check_failed = “Siz olduğunuzu doğrulayın” sorusu, bizden kaynaklanan bir hata yüzünden gösterilemedi.
    .help = Yeniden deneyin. Sorun sürerse daha yeni bir sürüm olup olmadığına bakın.
deny_needs_your_device = Bunu birden fazla bilgisayarınızda yasakladınız, bu yüzden yasak doğrudan kaldırılamıyor.
    .help = “Yeniden izin ver” seçeneğini seçin ve siz olduğunuzu doğrulayın.
email_permissions_unavailable = E-posta göndermek için verdiğiniz izinler ve koyduğunuz yasaklar şu anda okunamıyor ve değiştirilemiyor.
    .help = { $computer ->
        [here] Bu bilgisayarın diskinin dolu olup olmadığına bakın. Sonra yeniden deneyin.
        [unnamed] O bilgisayarın diskinin dolu olup olmadığına bakın. Sonra yeniden deneyin.
       *[other] { $computer } bilgisayarının diskinin dolu olup olmadığına bakın. Sonra yeniden deneyin.
    }
permission_gone = Bu izin artık yok veya yalnızca bir bilgisayarda geçerli.
    .help = İzinlerinize yeniden bakın.
permission_not_removed = Geri alma işlemi kaydedilemedi, bu yüzden bu izin hâlâ geçerli olabilir.
    .help = { $computer ->
        [here] Bu bilgisayarın diskinin dolu olup olmadığına bakın, sonra yeniden deneyin. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
        [unnamed] O bilgisayarın diskinin dolu olup olmadığına bakın, sonra yeniden deneyin. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
       *[other] { $computer } bilgisayarının diskinin dolu olup olmadığına bakın, sonra yeniden deneyin. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
    }
shared_permission_unusable = { $computer ->
        [here] Bu, bilgisayarlarınızın ortak izinlerinden biri, ama bu bilgisayar onu kullanamıyor.
        [unnamed] Bu, bilgisayarlarınızın ortak izinlerinden biri, ama bilgisayarlardan biri onu kullanamıyor.
       *[other] Bu, bilgisayarlarınızın ortak izinlerinden biri, ama { $computer } onu kullanamıyor.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın diğer bilgisayarlarınıza hâlâ bağlı olup olmadığına bakın.
        [unnamed] O bilgisayarın diğer bilgisayarlarınıza hâlâ bağlı olup olmadığına bakın.
       *[other] { $computer } bilgisayarının diğer bilgisayarlarınıza hâlâ bağlı olup olmadığına bakın.
    }
data_newer = { $computer ->
        [here] { -browser-and-computer-use } verilerini bu bilgisayarda daha yeni bir sürüm kaydetmiş. Bu sürüm onları açamıyor.
        [unnamed] { -browser-and-computer-use } verilerini o bilgisayarda daha yeni bir sürüm kaydetmiş. Bu sürüm onları açamıyor.
       *[other] { -browser-and-computer-use } verilerini { $computer } bilgisayarında daha yeni bir sürüm kaydetmiş. Bu sürüm onları açamıyor.
    }
    .help = { -browser-and-computer-use } bölümünü güncelleyin.
data_unreadable = { $computer ->
        [here] { -browser-and-computer-use }, bu bilgisayardaki verilerinin bir kısmını, örneğin izinleri okuyamıyor. Bu yüzden Fonsolarınızın bazı isteklerini reddediyor. Yasakladığınız şeyler yasak kalır.
        [unnamed] { -browser-and-computer-use }, o bilgisayardaki verilerinin bir kısmını, örneğin izinleri okuyamıyor. Bu yüzden Fonsolarınızın bazı isteklerini reddediyor. Yasakladığınız şeyler yasak kalır.
       *[other] { -browser-and-computer-use }, { $computer } bilgisayarındaki verilerinin bir kısmını, örneğin izinleri okuyamıyor. Bu yüzden Fonsolarınızın bazı isteklerini reddediyor. Yasakladığınız şeyler yasak kalır.
    }
    .help = { -browser-and-computer-use } bölümünü bir yedekten geri yükleyin.
data_folder_open = { $computer ->
        [here] Bu bilgisayardaki başka hesaplar { -browser-and-computer-use } tarafından kaydedilen verileri okuyabiliyor.
        [unnamed] O bilgisayardaki başka hesaplar { -browser-and-computer-use } tarafından kaydedilen verileri okuyabiliyor.
       *[other] { $computer } bilgisayarındaki başka hesaplar { -browser-and-computer-use } tarafından kaydedilen verileri okuyabiliyor.
    }
    .help = { -cortexkit } kendini denetlesin. Bunu bundan sonra engelleyebilir.
permission_folder_unsafe = { $computer ->
        [here] Kayıtlı izinleriniz şu anda geçerli değil, çünkü bu bilgisayardaki başka hesaplar onları değiştirebilir.
        [unnamed] Kayıtlı izinleriniz şu anda geçerli değil, çünkü o bilgisayardaki başka hesaplar onları değiştirebilir.
       *[other] Kayıtlı izinleriniz şu anda geçerli değil, çünkü { $computer } bilgisayarındaki başka hesaplar onları değiştirebilir.
    }
    .help = { $folder ->
        [missing] Kayıtlı oldukları klasörü yalnızca sizin hesabınızın değiştirebildiğinden emin olun. Ardından { -browser-and-computer-use } bölümünü yeniden başlatın.
       *[other] Bu klasörü yalnızca sizin hesabınızın değiştirebildiğinden emin olun: { $folder }. Ardından { -browser-and-computer-use } bölümünü yeniden başlatın.
    }
fonso_browser_moved = { $computer ->
        [here] Fonsolarınız bu bilgisayarda kendi tarayıcılarını açamıyor, çünkü tarayıcının klasörü taşınmış veya yedekten geri yüklenmiş.
        [unnamed] Fonsolarınız o bilgisayarda kendi tarayıcılarını açamıyor, çünkü tarayıcının klasörü taşınmış veya yedekten geri yüklenmiş.
       *[other] Fonsolarınız { $computer } bilgisayarında kendi tarayıcılarını açamıyor, çünkü tarayıcının klasörü taşınmış veya yedekten geri yüklenmiş.
    }
    .help = Fonsolarınızdan birine tarayıcısını kullanmasını söyleyin. Ardından gelen onay kartında klasörün doğru olduğunu belirtebilirsiniz.
calendar_reader_missing = { $computer ->
        [here] Bu bilgisayarda { -browser-and-computer-use } bölümünün bir parçası eksik, bu yüzden Fonsolarınız takvimlerinizi, anımsatıcılarınızı ve kişilerinizi okuyamıyor.
        [unnamed] O bilgisayarda { -browser-and-computer-use } bölümünün bir parçası eksik, bu yüzden Fonsolarınız takvimlerinizi, anımsatıcılarınızı ve kişilerinizi okuyamıyor.
       *[other] { $computer } bilgisayarında { -browser-and-computer-use } bölümünün bir parçası eksik, bu yüzden Fonsolarınız takvimlerinizi, anımsatıcılarınızı ve kişilerinizi okuyamıyor.
    }
    .help = { -browser-and-computer-use } kurulumunu yeniden çalıştırın. Eksik parça böylece geri gelir.
mail_reader_missing = { $computer ->
        [here] Bu bilgisayarda { -browser-and-computer-use } bölümünün bir parçası eksik, bu yüzden Fonsolarınız e-postalarınızı ve “Mesajlar” uygulamasındaki sohbetlerinizi okuyamıyor.
        [unnamed] O bilgisayarda { -browser-and-computer-use } bölümünün bir parçası eksik, bu yüzden Fonsolarınız e-postalarınızı ve “Mesajlar” uygulamasındaki sohbetlerinizi okuyamıyor.
       *[other] { $computer } bilgisayarında { -browser-and-computer-use } bölümünün bir parçası eksik, bu yüzden Fonsolarınız e-postalarınızı ve “Mesajlar” uygulamasındaki sohbetlerinizi okuyamıyor.
    }
    .help = { -browser-and-computer-use } kurulumunu yeniden çalıştırın. Eksik parça böylece geri gelir.
mail_text_may_be_left = { $computer ->
        [here] Bir e-postanın metni, bu bilgisayardaki Mail uygulamasında “Alfonso temporary text” adlı imza olarak kalmış olabilir.
        [unnamed] Bir e-postanın metni, o bilgisayardaki Mail uygulamasında “Alfonso temporary text” adlı imza olarak kalmış olabilir.
       *[other] Bir e-postanın metni, { $computer } bilgisayarındaki Mail uygulamasında “Alfonso temporary text” adlı imza olarak kalmış olabilir.
    }
    .help = { $computer ->
        [here] Bu bilgisayarda Mail uygulamasını açın. Alfonso, Mail uygulamasını denetleme izni varsa imzayı kaldırır. İzni yoksa imzayı Mail ayarlarından silin.
        [unnamed] O bilgisayarda Mail uygulamasını açın. Alfonso, Mail uygulamasını denetleme izni varsa imzayı kaldırır. İzni yoksa imzayı Mail ayarlarından silin.
       *[other] { $computer } bilgisayarında Mail uygulamasını açın. Alfonso, Mail uygulamasını denetleme izni varsa imzayı kaldırır. İzni yoksa imzayı Mail ayarlarından silin.
    }
chrome_folder_open = { $computer ->
        [here] Bu bilgisayardaki başka programlar, Fonsolarınızın kullandığı Chrome tarayıcısını değiştirebilir. Alfonso yalnızca tarayıcının ana dosyasını denetliyor, bu yüzden her değişikliği fark etmez.
        [unnamed] O bilgisayardaki başka programlar, Fonsolarınızın kullandığı Chrome tarayıcısını değiştirebilir. Alfonso yalnızca tarayıcının ana dosyasını denetliyor, bu yüzden her değişikliği fark etmez.
       *[other] { $computer } bilgisayarındaki başka programlar, Fonsolarınızın kullandığı Chrome tarayıcısını değiştirebilir. Alfonso yalnızca tarayıcının ana dosyasını denetliyor, bu yüzden her değişikliği fark etmez.
    }
    .help = Chrome tarayıcısını bilgisayarın tüm kullanıcıları için yükleyin. Böylece bu tür değişikliklere karşı korunur.
chrome_folder_not_checked = { $computer ->
        [here] Bu bilgisayardaki başka programların, Fonsolarınızın kullandığı Chrome tarayıcısını değiştirip değiştiremeyeceği denetlenemedi. Bu, bir sorun olduğu anlamına gelmez.
        [unnamed] O bilgisayardaki başka programların, Fonsolarınızın kullandığı Chrome tarayıcısını değiştirip değiştiremeyeceği denetlenemedi. Bu, bir sorun olduğu anlamına gelmez.
       *[other] { $computer } bilgisayarındaki başka programların, Fonsolarınızın kullandığı Chrome tarayıcısını değiştirip değiştiremeyeceği denetlenemedi. Bu, bir sorun olduğu anlamına gelmez.
    }
chrome_for_everyone_not_used = { $computer ->
        [here] Bu bilgisayarda değişikliklere karşı korunan bir Chrome var, ama Fonsolarınız başka birini kullanıyor.
        [unnamed] O bilgisayarda değişikliklere karşı korunan bir Chrome var, ama Fonsolarınız başka birini kullanıyor.
       *[other] { $computer } bilgisayarında değişikliklere karşı korunan bir Chrome var, ama Fonsolarınız başka birini kullanıyor.
    }
    .help = Tüm kullanıcılar için yüklenmiş olan Chrome tarayıcısını seçin.
fonso_chrome_left_open = { $computer ->
        [here] Bir Fonso için açılan bir Chrome penceresi bu bilgisayarda hâlâ açık olabilir.
        [unnamed] Bir Fonso için açılan bir Chrome penceresi o bilgisayarda hâlâ açık olabilir.
       *[other] Bir Fonso için açılan bir Chrome penceresi { $computer } bilgisayarında hâlâ açık olabilir.
    }
    .help = Bu pencerede yer imleriniz ve oturumlarınız bulunmaz. Pencereyi kapatın veya { -browser-and-computer-use } bölümünü yeniden başlatın.
fonso_chrome_not_checked = { $computer ->
        [here] Bir Fonso için bu bilgisayarda açılan bir Chrome penceresinin hâlâ kullanılıp kullanılmadığı öğrenilemedi. Bu, bir sorun olduğu anlamına gelmez.
        [unnamed] Bir Fonso için o bilgisayarda açılan bir Chrome penceresinin hâlâ kullanılıp kullanılmadığı öğrenilemedi. Bu, bir sorun olduğu anlamına gelmez.
       *[other] Bir Fonso için { $computer } bilgisayarında açılan bir Chrome penceresinin hâlâ kullanılıp kullanılmadığı öğrenilemedi. Bu, bir sorun olduğu anlamına gelmez.
    }
    .help = Sorun sürerse { -browser-and-computer-use } bölümünü yeniden başlatın.

a_browser_on_this_computer = Bu bilgisayardaki bir tarayıcı.
ability_all_chats = { $ability }: Tüm sohbetler
ability_with_count = { $ability }: { $noun ->
    [noun_app] { $count } uygulama
    [noun_calendar] { $count } takvim
    [noun_chat] { $count } sohbet
    [noun_command] { $count } komut
    [noun_contact_group] { $count } kişi listesi
    [noun_mail_command] { $count } e-posta komutu
    [noun_mailbox] { $count } posta kutusu
    [noun_note_folder] { $count } not klasörü
    [noun_reminder_list] { $count } anımsatıcı listesi
   *[noun_site] { $count } web sitesi
 }
ability_with_two_counts = { $ability }: { $noun ->
    [noun_app] { $count } uygulama
    [noun_calendar] { $count } takvim
    [noun_chat] { $count } sohbet
    [noun_command] { $count } komut
    [noun_contact_group] { $count } kişi listesi
    [noun_mail_command] { $count } e-posta komutu
    [noun_mailbox] { $count } posta kutusu
    [noun_note_folder] { $count } not klasörü
    [noun_reminder_list] { $count } anımsatıcı listesi
   *[noun_site] { $count } web sitesi
 } ve { $second_noun ->
    [noun_app] { $second_count } uygulama
    [noun_calendar] { $second_count } takvim
    [noun_chat] { $second_count } sohbet
    [noun_command] { $second_count } komut
    [noun_contact_group] { $second_count } kişi listesi
    [noun_mail_command] { $second_count } e-posta komutu
    [noun_mailbox] { $second_count } posta kutusu
    [noun_note_folder] { $second_count } not klasörü
    [noun_reminder_list] { $second_count } anımsatıcı listesi
   *[noun_site] { $second_count } web sitesi
 }
access_on_listed_sites = { $access ->
    [browse] Bu kartta adı geçen web sitelerinde: “Gezinmek”
    [edit] Bu kartta adı geçen web sitelerinde: “Düzenlemek”
   *[full] Bu kartta adı geçen web sitelerinde: “Tam site erişimi”
 }
access_on_public_sites = { $access ->
    [browse] Herkese açık tüm web sitelerinde: “Gezinmek”
    [edit] Herkese açık tüm web sitelerinde: “Düzenlemek”
   *[full] Herkese açık tüm web sitelerinde: “Tam site erişimi”
 }
accessibility = Erişilebilirlik
account = Hesap
account_without_junk = { $account ->
    [missing] { $number ->
        [missing] { $address ->
            [missing] Başka bir hesap · İstenmeyen, Spam ve Çöp Sepeti dışındaki tüm posta kutuları
           *[other] Başka bir hesap ({ $address }) · İstenmeyen, Spam ve Çöp Sepeti dışındaki tüm posta kutuları
        }
       *[other] { $address ->
            [missing] Başka hesap { $number } · İstenmeyen, Spam ve Çöp Sepeti dışındaki tüm posta kutuları
           *[other] Başka hesap { $number } ({ $address }) · İstenmeyen, Spam ve Çöp Sepeti dışındaki tüm posta kutuları
        }
    }
   *[other] { $address ->
        [missing] { $account } · İstenmeyen, Spam ve Çöp Sepeti dışındaki tüm posta kutuları
       *[other] { $account } ({ $address }) · İstenmeyen, Spam ve Çöp Sepeti dışındaki tüm posta kutuları
    }
 }
added_as_a_list_item = Liste öğesi olarak eklenir.
added_as_an_unticked_item = İşaretlenmemiş öğe olarak eklenir.
all_chats = Tüm sohbetler
all_public_websites_in_browser = { $browser ->
    [own] Herkese açık tüm web siteleri, Fonsonun kendi tarayıcısında.
   *[yours] Herkese açık tüm web siteleri, sizin Chrome tarayıcınızda.
 }
all_public_websites_permission = Herkese açık tüm web siteleri: { $access ->
    [browse] Gezinmek
    [edit] Düzenlemek
    [full] Tam site erişimi
    [read_only] Salt okuma
    [read] Okumak
    [read_and_click] Okumak ve sıradan bağlantıları ve düğmeleri kullanmak
    [read_and_type] Okumak, yazmak ve form alanlarını değiştirmek
   *[read_and_change] Okumak, formları doldurmak ve kalıcı değişiklikler yapmak
 }
allow = İzin ver
allow_ability = “{ $ability }” yeteneğine izin verilsin mi?
allow_access_in_your_chrome = Chrome tarayıcınızda erişime izin verilsin mi?
allow_app_control = Bir uygulamanın kontrol edilmesine izin verilsin mi?
allow_browser_access = Fonso tarayıcısında erişime izin verilsin mi?
allow_in_app_for_a_while = { $app ->
    [missing] { $time } boyunca farenizin kullanılmasına izin ver: adı okunamayan bir uygulama
   *[other] { $time } boyunca farenizin kullanılmasına izin ver: { $app }
 }
allow_mouse_and_keyboard = Fare ve klavye kontrolüne izin verilsin mi?
allow_mouse_in_app = { $app ->
    [missing] Adı okunamayan bir uygulamada { $time } boyunca fare kontrolüne izin verilsin mi?
   *[other] { $app } uygulamasında { $time } boyunca fare kontrolüne izin verilsin mi?
 }
allow_on_listed_sites_for_a_while = Aşağıda yazan web sitelerinde en fazla { $time } boyunca izin ver
allow_on_public_sites_for_a_while = Herkese açık tüm web sitelerinde en fazla { $time } boyunca izin ver
allow_on_sites_for_a_while = En fazla { $time } boyunca izin ver, yalnızca şu sitelerde (alt alan adları hariç): { $sites }
allow_once = Bir kez izin ver
allow_this_call_once = Bir kez izin ver, yalnızca bu tek işlem için
allow_this_takeover_once = Fare ve klavye kullanımına yalnızca bu işlem için bir kez izin ver
allow_until_app_closes = Uygulama kapanana kadar izin ver
always_allow_app = { $app ->
    [missing] Her zaman izin ver: adı okunamayan bir uygulama
   *[other] Her zaman izin ver: { $app }
 }
always_allow_change = { $change ->
    [reminders_complete] Bu listedeki anımsatıcıları tamamlandı olarak işaretlemeye her zaman izin ver
    [reminders_reopen] Bu listedeki anımsatıcıları tamamlanmadı olarak işaretlemeye her zaman izin ver
    [reminders_create] Bu listeye anımsatıcı eklemeye her zaman izin ver
    [reminders_edit] Bu listedeki anımsatıcıları düzenlemeye her zaman izin ver
    [events_create] Bu takvimde etkinlik oluşturmaya her zaman izin ver
    [events_edit] Bu takvimdeki etkinlikleri düzenlemeye her zaman izin ver
    [contacts_create] Bu kartta belirtilen hesapta veya kişi listesinde kişi eklemeye her zaman izin ver
    [contacts_edit] Bu kartta belirtilen hesapta veya kişi listesinde kişi bilgilerini düzenlemeye her zaman izin ver
    [notes_create] Bu klasörde not oluşturmaya her zaman izin ver
    [notes_append] Bu klasördeki notlara metin eklemeye her zaman izin ver
   *[notes_edit] Bu klasördeki notlarda metni yenisiyle değiştirmeye her zaman izin ver
 }
always_allow_change_note = { $change ->
    [reminders_complete] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu listedeki anımsatıcıları tamamlandı olarak işaretleyebilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
    [reminders_reopen] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu listedeki anımsatıcıları tamamlanmadı olarak işaretleyebilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
    [reminders_create] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu listeye anımsatıcı ekleyebilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
    [reminders_edit] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu listedeki anımsatıcıları düzenleyebilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
    [events_create] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu takvimde etkinlik oluşturabilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
    [events_edit] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu takvimdeki etkinlikleri düzenleyebilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
    [contacts_create] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu kartta belirtilen hesapta veya kişi listesinde kişi ekleyebilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
    [contacts_edit] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu kartta belirtilen hesapta veya kişi listesinde kişi bilgilerini düzenleyebilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
    [notes_create] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu klasörde not oluşturabilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
    [notes_append] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu klasördeki notlara metin ekleyebilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
   *[notes_edit] “Her zaman izin ver” bu değişikliği de onaylar. Bundan sonra bu Fonso, size sormadan bu klasördeki notlarda metni yenisiyle değiştirebilir. Bu izin, siz İzinler sayfasında geri alana kadar geçerlidir.
 }
always_allow_computer = Terminaller hariç bilgisayarın tamamına her zaman izin ver
always_allow_emails_to = { $where ->
    [this_computer] { $fonso ->
        [missing] Gönder ve bu Fonsonun { $address } adresine e-posta göndermesine her zaman izin ver (yalnızca bu bilgisayarda)
       *[other] Gönder ve { $fonso } adlı Fonsonun { $address } adresine e-posta göndermesine her zaman izin ver (yalnızca bu bilgisayarda)
    }
   *[unsaid] { $fonso ->
        [missing] Gönder ve bu Fonsonun { $address } adresine e-posta göndermesine her zaman izin ver
       *[other] Gönder ve { $fonso } adlı Fonsonun { $address } adresine e-posta göndermesine her zaman izin ver
    }
 }
always_allow_on_listed_sites = { $where ->
    [this_computer] Aşağıda yazan web sitelerinde her zaman izin ver (yalnızca bu bilgisayarda)
   *[unsaid] Aşağıda yazan web sitelerinde her zaman izin ver
 }
always_allow_on_public_sites = { $where ->
    [this_computer] Herkese açık tüm web sitelerinde her zaman izin ver (yalnızca bu bilgisayarda)
   *[unsaid] Herkese açık tüm web sitelerinde her zaman izin ver
 }
always_allow_on_sites = { $where ->
    [this_computer] { $domains ->
        [missing] { $sites ->
            [missing] Bu web sitelerinde her zaman izin ver (yalnızca bu bilgisayarda)
           *[other] Her zaman izin ver (yalnızca bu bilgisayarda), şu sitelerde (alt alan adları hariç): { $sites }
        }
       *[other] { $sites ->
            [missing] Her zaman izin ver (yalnızca bu bilgisayarda), şu sitelerde (tüm alt alan adları dahil): { $domains }
           *[other] Her zaman izin ver (yalnızca bu bilgisayarda), şu sitelerde (tüm alt alan adları dahil): { $domains }; yalnızca şu sitelerde (alt alan adları hariç): { $sites }
        }
    }
   *[unsaid] { $domains ->
        [missing] { $sites ->
            [missing] Bu web sitelerinde her zaman izin ver
           *[other] Her zaman izin ver, yalnızca şu sitelerde (alt alan adları hariç): { $sites }
        }
       *[other] { $sites ->
            [missing] Her zaman izin ver, şu sitelerde (tüm alt alan adları dahil): { $domains }
           *[other] Her zaman izin ver, şu sitelerde (tüm alt alan adları dahil): { $domains }; yalnızca şu sitelerde (alt alan adları hariç): { $sites }
        }
    }
 }
an_app_without_a_readable_name = Adı okunamayan bir uygulama
another_account = { $number ->
    [missing] Başka bir hesap
   *[other] Başka hesap { $number }
 }
app = Uygulama
app_by_identifier = { $app } uygulaması
application_changed = Bu uygulama değişti
apps_it_may_use = Kullanılabilecek uygulamalar
ask_for_app = { $app ->
    [missing] Adı okunamayan bir uygulamaya erişime izin verilsin mi?
   *[other] { $app } uygulamasına erişime izin verilsin mi?
 }
ask_for_more_website_access = { $browser ->
    [own] Fonsonun kendi tarayıcısı
   *[yours] Chrome tarayıcınız
 }: { $access ->
    [edit] { $public ->
        [none] İzin “Düzenlemek” düzeyine çıkarılsın mı?
        [browse] İzin bu kartta adı geçen web sitelerinde “Düzenlemek” düzeyine çıkarılsın mı ya da herkese açık tüm web sitelerinde “Gezinmek” erişimine izin verilsin mi?
       *[edit] İzin bu kartta adı geçen web sitelerinde “Düzenlemek” düzeyine çıkarılsın mı ya da herkese açık tüm web sitelerinde “Düzenlemek” erişimine izin verilsin mi?
     }
   *[full] { $public ->
        [none] İzin, oturum açma ve ödeme formları dahil “Tam site erişimi” düzeyine çıkarılsın mı?
        [browse] İzin bu kartta adı geçen web sitelerinde, oturum açma ve ödeme formları dahil “Tam site erişimi” düzeyine çıkarılsın mı ya da herkese açık tüm web sitelerinde “Gezinmek” erişimine izin verilsin mi?
       *[edit] İzin bu kartta adı geçen web sitelerinde, oturum açma ve ödeme formları dahil “Tam site erişimi” düzeyine çıkarılsın mı ya da herkese açık tüm web sitelerinde “Düzenlemek” erişimine izin verilsin mi?
     }
 }
ask_for_mouse_and_keyboard = Farenizin ve klavyenizin kontrol edilmesine izin verilsin mi?
ask_for_mouse_in_app = { $app ->
    [missing] Adı okunamayan bir uygulamada { $time } boyunca farenizin kullanılmasına izin verilsin mi?
   *[other] { $app } uygulamasında { $time } boyunca farenizin kullanılmasına izin verilsin mi?
 }
ask_for_website_access = { $browser ->
    [own] Fonsonun kendi tarayıcısı
   *[yours] Chrome tarayıcınız
 }: { $access ->
    [browse] { $public ->
        [none] “Gezinmek” erişimine izin verilsin mi?
        [browse] Bu kartta adı geçen web sitelerinde “Gezinmek” ya da herkese açık tüm web sitelerinde “Gezinmek” erişimine izin verilsin mi?
       *[edit] Bu kartta adı geçen web sitelerinde “Gezinmek” ya da herkese açık tüm web sitelerinde “Düzenlemek” erişimine izin verilsin mi?
     }
    [edit] { $public ->
        [none] “Düzenlemek” erişimine izin verilsin mi?
        [browse] Bu kartta adı geçen web sitelerinde “Düzenlemek” ya da herkese açık tüm web sitelerinde “Gezinmek” erişimine izin verilsin mi?
       *[edit] Bu kartta adı geçen web sitelerinde “Düzenlemek” ya da herkese açık tüm web sitelerinde “Düzenlemek” erişimine izin verilsin mi?
     }
   *[full] { $public ->
        [none] Oturum açma ve ödeme formları dahil “Tam site erişimi” verilsin mi?
        [browse] Bu kartta adı geçen web sitelerinde oturum açma ve ödeme formları dahil “Tam site erişimi” ya da herkese açık tüm web sitelerinde “Gezinmek” erişimi verilsin mi?
       *[edit] Bu kartta adı geçen web sitelerinde oturum açma ve ödeme formları dahil “Tam site erişimi” ya da herkese açık tüm web sitelerinde “Düzenlemek” erişimi verilsin mi?
     }
 }
ask_to_change_item = { $change ->
    [reminders_complete] Bu anımsatıcı tamamlandı olarak işaretlensin mi?
    [reminders_reopen] Bu anımsatıcı tamamlanmadı olarak işaretlensin mi?
    [reminders_create] Bu anımsatıcı eklensin mi?
    [reminders_edit] Bu anımsatıcı düzenlensin mi?
    [events_create] Bu etkinlik oluşturulsun mu?
    [events_edit] Bu etkinlik düzenlensin mi?
    [contacts_create] Bu kişi eklensin mi?
    [contacts_edit] Bu kişinin bilgileri düzenlensin mi?
    [notes_create] Bu not oluşturulsun mu?
    [notes_append] Bu metin nota eklensin mi?
    [notes_edit] Nottaki bu metin yenisiyle değiştirilsin mi?
    [reminders_delete] Bu anımsatıcı silinsin mi?
    [events_delete] Bu etkinlik silinsin mi?
    [contacts_delete] Bu kişi silinsin mi?
   *[notes_delete] Bu not silinsin mi?
 }
ask_to_clear_the_record = Yeni bir tarayıcı açılabilsin diye son Fonso tarayıcısı unutulsun mu?
ask_to_copy_login = { $site } oturumunuz Fonso tarayıcısına kopyalansın mı?
ask_to_save_login = { $site } oturumunuz { -credential-vault } bölümüne kaydedilsin mi?
ask_to_send_this_email = Bu e-posta Apple Mail ile gönderilsin mi?
ask_to_send_this_reply = Bu yanıt Apple Mail ile gönderilsin mi?
ask_to_use_profiles_here = Fonso tarayıcısının profilleri yeni yerlerinde kullanılsın mı?
before_clearing = Bundan önce
block_email = E-posta göndermeyi engellemek
block_email_anywhere = Herhangi bir hesaptan Apple Mail ile e-posta göndermeyi engellemek
block_email_anywhere_to = Herhangi bir hesaptan Apple Mail ile { $to } adresine e-posta göndermeyi engellemek
block_email_anywhere_to_anyone = Herhangi bir hesaptan Apple Mail ile herhangi bir alıcıya e-posta göndermeyi engellemek
block_email_anywhere_to_domain = Herhangi bir hesaptan Apple Mail ile { $domain } alan adındaki herhangi bir alıcıya e-posta göndermeyi engellemek
block_email_from_this_account = Bu hesaptan e-posta göndermeyi engellemek
browser = Tarayıcı
browser_checks = { $programs ->
    [none_uses_it] Çalışan hiçbir program Fonso tarayıcısının profilini kullanmıyor.
    [one_uses_it] Çalışan bir program Fonso tarayıcısının profilini kullanıyor.
   *[not_all_checked] Çalışan programların hepsi denetlenemedi.
 } { $lock ->
    [gone] Tarayıcının kilit dosyası artık yok.
    [closed_program] Tarayıcının kilit dosyası, kapanmış bir programı gösteriyor.
    [other_program] Tarayıcının kilit dosyası, tarayıcı olmayan bir programı gösteriyor.
    [running_browser] Tarayıcının kilit dosyası, çalışan bir tarayıcıyı gösteriyor.
    [other_computer] Tarayıcının kilit dosyası başka bir bilgisayarda oluşturulmuş.
   *[unreadable] Tarayıcının kilit dosyası okunamadı.
 }
browser_launched = Tarayıcının açıldığı zaman
browser_profiles_moved = Tarayıcı profilleri taşındı
browser_state = { $state ->
    [available] oturum var
    [other_keychain] kopyalanamaz (farklı anahtar zinciri)
    [temporary] yalnızca geçici bir oturum kayıtlı
    [nothing_saved] kayıtlı bir şey yok
    [protected_by_system] Bu tarayıcının verilerini işletim sistemi koruyor
    [unreadable] kayıtlı oturumlar okunamıyor
    [safari] Safari tarayıcısından kopyalanamaz
   *[not_copyable] kopyalanamaz
 }
calendars_it_may_read = Okunabilecek takvimler
can_read = Okuyabilir.
can_read_and_act = Okuyabilir, düğmelere basabilir, alanları doldurabilir ve yazı yazabilir.
change = Değişiklik
change_cannot_be_undone = { $item ->
    [reminder] Anımsatıcıda burada gösterilmeyen ayrıntılar olabilir. Silme işlemi Alfonso uygulamasında geri alınamaz.
    [event] Etkinlikte burada gösterilmeyen ayrıntılar olabilir. Silme işlemi Alfonso uygulamasında geri alınamaz.
    [contact] Kişinin burada gösterilmeyen bilgileri olabilir. Silme işlemi Alfonso uygulamasında geri alınamaz.
   *[note] Notta burada gösterilmeyen ayrıntılar olabilir. Silme işlemi Alfonso uygulamasında geri alınamaz.
 }
change_item = { $change ->
    [reminders_complete] Bir anımsatıcıyı tamamlandı olarak işaretlemek
    [reminders_reopen] Bir anımsatıcıyı tamamlanmadı olarak işaretlemek
    [reminders_create] Anımsatıcı eklemek
    [reminders_edit] Bir anımsatıcıyı düzenlemek
    [events_create] Etkinlik oluşturmak
    [events_edit] Bir etkinliği düzenlemek
    [contacts_create] Kişi eklemek
    [contacts_edit] Bir kişinin bilgilerini düzenlemek
    [notes_create] Not oluşturmak
    [notes_append] Bir nota metin eklemek
    [notes_edit] Bir nottaki metni yenisiyle değiştirmek
    [reminders_delete] Bir anımsatıcıyı silmek
    [events_delete] Bir etkinliği silmek
    [contacts_delete] Bir kişiyi silmek
   *[notes_delete] Bir notu silmek
 }
change_permission = { $change ->
    [reminders_complete] Anımsatıcıları tamamlandı olarak işaretlemek
    [reminders_reopen] Anımsatıcıları tamamlanmadı olarak işaretlemek
    [reminders_create] Anımsatıcı eklemek
    [reminders_edit] Anımsatıcıları düzenlemek
    [events_create] Etkinlik oluşturmak
    [events_edit] Etkinlikleri düzenlemek
    [contacts_create] Kişi eklemek
    [contacts_edit] Kişi bilgilerini düzenlemek
    [notes_create] Not oluşturmak
    [notes_append] Notlara metin eklemek
    [notes_edit] Notlarda metni yenisiyle değiştirmek
    [reminders_delete] Anımsatıcıları silmek
    [events_delete] Etkinlikleri silmek
   *[contacts_delete] Kişileri silmek
 }
change_permission_place = { $kind ->
    [list] { $place ->
        [missing] { $account ->
            [missing] Adsız liste
           *[other] Adsız liste ({ $account })
        }
       *[other] { $account ->
            [missing] “{ $place }” listesi
           *[other] “{ $place }” listesi ({ $account })
        }
    }
    [calendar] { $place ->
        [missing] { $account ->
            [missing] Adsız takvim
           *[other] Adsız takvim ({ $account })
        }
       *[other] { $account ->
            [missing] “{ $place }” takvimi
           *[other] “{ $place }” takvimi ({ $account })
        }
    }
    [contacts] { $place ->
        [missing] { $account ->
            [missing] Adsız bir hesap veya listedeki kişiler
           *[other] Adsız bir hesap veya listedeki kişiler ({ $account })
        }
       *[other] { $account ->
            [missing] “{ $place }” içindeki kişiler
           *[other] “{ $place }” içindeki kişiler ({ $account })
        }
    }
   *[folder] { $place ->
        [missing] { $account ->
            [missing] Adsız klasör
           *[other] Adsız klasör ({ $account })
        }
       *[other] { $account ->
            [missing] “{ $place }” klasörü
           *[other] “{ $place }” klasörü ({ $account })
        }
    }
 }
chats_it_may_read = Okunabilecek sohbetler
checked = Denetim sonucu
checks_run_again = Bunların hepsi bir kez daha denetlenir.
choose_people_in_abilities = Bunun yerine belirli kişileri seçmek için “{ $ability }” yeteneğini “Yetenekler” sayfasında açın.
chosen_mail_accounts_also_allow_writing = Seçtiğiniz her hesaptan sizin adınıza e-posta da yazabilir.
clear_it = Unut
commands = Komutlar
contact_groups_it_may_read = Okunabilecek kişi listeleri
contact_leaves_every_group = Kişi, kayıtlı olduğu hesaptan ve bulunduğu tüm kişi listelerinden silinir. Silme işlemi yalnızca bu kartta belirtilen hesapla veya listeyle sınırlı değildir.
copy_a_login = Oturum kopyalamak
copy_login_from = Oturumumu kopyala: { $browser }
covers = Kapsam
covers_every_app = Her uygulamayı kapsar. Farenizin ve klavyenizin kontrolünü ele almak da buna dahildir.
covers_every_app_but_terminals = Terminaller dışında her uygulamayı kapsar. Farenizin ve klavyenizin kontrolünü ele almak da buna dahildir.
create_draft_in_mail = Mail uygulamasında e-posta taslakları oluşturmak
decline = Reddet
different_apps_run_in_it = Bu programda farklı uygulamalar çalışabilir. İzniniz bunların hepsi için geçerli olur.
domains_are = Tüm alt alan adları dahil web siteleri: { $domains }
dont_allow = İzin verme
dont_reply = Yanıtı gönderme
dont_send = Gönderme
email = E-posta
email_already_answered = Bu e-posta zaten yanıtlanmış.
email_looks_automatic = Bu, otomatik bir e-postaya benziyor. Yanıtı belki kimse okumaz.
email_not_checked = Alfonso bu e-postayı denetleyemedi. Sahte olabilir veya zaten yanıtlanmış olabilir.
email_sender_not_proven = Alfonso, bu e-postanın gerçekten bu adresten gelip gelmediğini anlayamıyor.
ends_early_after_a_restart = { -browser-and-computer-use } bölümü yeniden başlarsa daha erken biter.
export_photoshop_document = Açık bir Photoshop belgesini Resimler › Alfonso klasörüne dışa aktarmak
fix_the_fonso_browser = Fonso tarayıcısını onarmak
from = Kopyalama kaynağı
front_and_pointer_in_any_app = Ekrandaki her uygulamada: uygulamaları öne getirmek, içlerine yazı yazmak ve gerçek fare imlecinizi hareket ettirmek.
i_sign_in_myself = Oturumu kendim açacağım
in_a_new_empty_window = { $system ->
    [windows] Oturumu yeni ve boş bir tarayıcı penceresinde açarsınız. Kendi tarayıcınıza dokunulmaz. Bu iş için birkaç dakikalığına geçici bir klasör oluşturulur. Windows’ta bu süre içinde, Windows’un kendi programı dışındaki yedekleme programları bu klasörü yedekleyebilir.
   *[any] Oturumu yeni ve boş bir tarayıcı penceresinde açarsınız. Kendi tarayıcınıza dokunulmaz.
 }
in_your_login_store = Bu bilgisayardaki { -credential-vault } içinde.
invitees_may_be_notified = Davetlilere bildirim gönderilebilir.
keep_it_locked = Kilitli kalsın
keeps_profiles = { $count ->
    [1] 1 tarayıcı profili korunur.
   *[other] { $count } tarayıcı profili korunur.
 }
last_browser_not_confirmed_closed = CortexKit, yeniden başlatmadan sonra son Fonso tarayıcısının kapanıp kapanmadığını anlayamadı.
launched_at = { $at }
let_fonso_use_ability = { $fonso } “{ $ability }” yeteneğini kullanabilsin mi?
limit = Neleri etkiler
location = Yeni konum
mail_adds_it_below = Mail bunu yanıtın altına ekler.
mail_drafts_uses_readable_accounts = E-posta yazmak için yalnızca okuma izni verdiğiniz hesapları kullanabilir.
mail_it_may_read = Okunabilecek e-postalar
mailboxes_it_may_read = Okunabilecek posta kutuları
map_place_removed = Etkinliğin konumu haritada da işaretli. Bu değişiklik haritadaki işareti kaldırır. Konum için yazılmış bir metin varsa o kalır.
may_sign_you_out_elsewhere = Bazı web siteleri aynı anda tek bir oturuma izin verir. Burada oturum açarsanız diğer tarayıcılarınızda bu web sitesindeki oturumunuz kapanabilir.
may_submit_forms = Fonso şu formları gönderebilir: { WORDS($forms, -cerebellum-forms) }.
mouse_by_identifier = Farenizi { $app } uygulamasında kullanmak
mouse_control_in_app = { $app ->
    [missing] Adı okunamayan bir uygulamada fareyi kontrol etmek
   *[other] { $app } uygulamasında fareyi kontrol etmek
 }
mouse_in_app_covers = { $app ->
    [missing] Bu izin, önümüzdeki { $time } boyunca adı okunamayan bir uygulamada farenizin kullanılmasını kapsar. Bu uygulama bu süre içinde öne gelebilir.
   *[other] Bu izin, önümüzdeki { $time } boyunca { $app } uygulamasında farenizin kullanılmasını kapsar. Bu uygulama bu süre içinde öne gelebilir.
 }
named_access_covers = { $access ->
    [browse] Gezinmek: Sayfaları okumak, sıradan bağlantılara ve düğmelere tıklamak.
    [edit] Düzenlemek: Sayfaları okumak, sıradan bağlantılara ve düğmelere tıklamak, yazı yazmak ve form alanlarını değiştirmek.
   *[full] Tam site erişimi: Okumak, tıklamak, form doldurmak ve kalıcı değişiklikler yapmak. Kaydetme, gönderme ve paylaşma da buna dahildir. Oturum açma formları, ödeme formları ve tarayıcının tam olarak denetleyemediği formlar da gönderilebilir.
 }
no_alert_for_due_time = Bu anımsatıcı için belirlenen saatte uyarı almazsınız.
no_cookie_is_read = Fonso daha sonra bu siteyi sizin kimliğinizle kullanabilir. Hiçbir Fonso veya yardımcı ajan çerezlerin kendisini okumaz.
not_audited = CortexKit tarafından incelenmedi.
note = Not
note_folders_it_may_read = Okunabilecek not klasörleri
notes_keeps_recently_deleted = “Notlar” uygulaması notu en fazla 30 gün “Son Silinenler” klasöründe tutar.
nothing_would_be_different = { $item ->
    [reminder] Bu anımsatıcıda hiçbir şey değişmez.
    [event] Bu etkinlikte hiçbir şey değişmez.
   *[contact] Bu kişinin bilgilerinde hiçbir şey değişmez.
 }
noun_app = uygulama
noun_calendar = takvim
noun_chat = sohbet
noun_command = komut
noun_contact_group = kişi listesi
noun_mail_command = komut
noun_mailbox = posta kutusu
noun_note_folder = not klasörü
noun_reminder_list = anımsatıcı listesi
noun_site = web sitesi
number_of_profiles = { $count }
only_fonso_profiles = Yalnızca Fonso tarayıcısının profillerini etkiler, kendi tarayıcılarınızı etkilemez.
only_over_https = Yalnızca standart bağlantı noktasındaki (443) şifreli bağlantılar (HTTPS) için geçerlidir.
opened_after_sign_in = Oturum açtıktan sonra açılan sayfa
organizer_turn_on_read_only = Bu, Fonsoya yalnızca okuma izni verir. Değişiklik yapmak ayrı bir ayardır.
original_email = Asıl e-posta
other_browsers = Diğer tarayıcılar
other_programs_can_change_it = Başka programlar bu uygulamanın dosyalarını değiştirebilir.
permission_catching_up = Bu bilgisayar değişiklik olup olmadığını kontrol ederken bu izin geçici olarak askıda.
photoshop_commands = Photoshop komutları
photoshop_export_location = Açık bir Photoshop belgesini Resimler › Alfonso klasörüne resim olarak kaydeder.
photoshop_permission_prompt = macOS, { -browser-and-computer-use } bölümünün Photoshop’u denetlemesine izin verip vermediğinizi bir kez sorar.
privacy = Gizlilik
profiles_affected = Etkilenen profiller
public_sites_ask_again = Tarayıcının kaydetme, gönderme, paylaşma veya form gönderme olarak tanıdığı işlemler için Fonsonun ayrıca onay alması gerekir.
publisher = Yayıncı
publisher_and_version = { $publisher } · sürüm { $version }
reading_and_acting_in_app = Bu uygulamanın içeriğini okumak ve uygulamada işlem yapmak.
reminder_lists_it_may_read = Okunabilecek anımsatıcı listeleri
reply = Yanıtı gönder
reply_to_this_email = Bu e-posta yanıtlansın mı?
save_a_login = Oturum kaydetmek
see_photoshop_documents = Photoshop’ta açık olan belgelerin adlarını görmek
send = Gönder
send_email = E-posta göndermek
send_email_from_this_account = Bu hesaptan e-posta göndermek
send_email_from_to = { $from } adresinden { $to } adresine e-posta göndermek
send_email_from_to_anyone = { $from } adresinden herhangi bir alıcıya e-posta göndermek
send_email_from_to_domain = { $from } adresinden { $domain } alan adındaki herhangi bir alıcıya e-posta göndermek
send_email_in_mail = Mail uygulamasıyla e-posta göndermek
send_email_with_apple_mail = Apple Mail ile e-posta göndermek
shows_your_own_network = Bu sayfa, kendi ağınızdan da içerik gösteriyor. İzin verirseniz Fonso onu da görür.
sign_in_page = Oturum açma sayfası
signature_has_changed = Bu uygulamanın dijital imzası, siz izin verdikten sonra değişmiş. Bu, artık izin verdiğiniz uygulama olmayabilir.
site = Web sitesi
site_can_save_by_itself = Bir web sitesi, Fonso tıkladığında veya yazdığında değişiklikleri kaydedebilir. Buradaki sınırlar Fonsonun yaptıkları için geçerlidir, web sitesinin buna nasıl karşılık verdiği için değil.
site_with_subdomains_in_browser = { $browser ->
    [own] { $site } ve alt alan adları, Fonsonun kendi tarayıcısında.
   *[yours] { $site } ve alt alan adları, sizin Chrome tarayıcınızda.
 }
site_without_subdomains_in_browser = { $browser ->
    [own] { $site } (alt alan adları hariç), Fonsonun kendi tarayıcısında.
   *[yours] { $site } (alt alan adları hariç), sizin Chrome tarayıcınızda.
 }
sites_are = Alt alan adları hariç web siteleri: { $sites }
sites_it_may_open = Açılabilecek web siteleri
storage = Kaydedildiği yer
subdomains_only_over_https = Alt alan adları dahil olan web siteleri için: yalnızca standart bağlantı noktasındaki (443) şifreli bağlantılarda (HTTPS) geçerlidir.
switches_accessibility_on = Bu, masaüstünüzün erişilebilirlik desteğini de açar. O olmadan Fonsolar uygulamalarınızı göremez.
terminal_runs_commands = { $fonso ->
    [missing] Bu Fonso bir terminalde her komutu sizin yetkilerinizle çalıştırabilir.
   *[other] { $fonso } bir terminalde her komutu sizin yetkilerinizle çalıştırabilir.
 }
the_ability = { $ability }
the_fonso_browser_profile = Fonso tarayıcısının profili
the_fonso_browser_profiles = Fonso tarayıcısının profilleri
these_sites = { $sites }
time_not_recorded = Zaman kaydedilmemiş
to_stop = Durdurmak için
touch_mouse_or_keyboard = Farenizi hareket ettirin veya bir tuşa basın.
unknown = bilinmiyor
use_app_for_a_while = { $app ->
    [missing] { $time } boyunca izin ver: adı okunamayan bir uygulama
   *[other] { $time } boyunca izin ver: { $app }
 }
use_computer_for_a_while = Bilgisayarın tamamına { $time } boyunca izin ver
use_them_here = Yeni yerlerinde kullan
warning = Uyarı
website_permission = { $reach ->
    [exact] { $site }
   *[with_subdomains] { $site } ve alt alan adları
 }: { $access ->
    [browse] Gezinmek
    [edit] Düzenlemek
    [full] Tam site erişimi
    [read_only] Salt okuma
    [read] Okumak
    [read_and_click] Okumak ve sıradan bağlantıları ve düğmeleri kullanmak
    [read_and_type] Okumak, yazmak ve form alanlarını değiştirmek
   *[read_and_change] Okumak, formları doldurmak ve kalıcı değişiklikler yapmak
 }
what_access_covers = { $access ->
    [browse] Sayfaları okumak, sıradan bağlantılara ve düğmelere tıklamak.
    [edit] Sayfaları okumak, sıradan bağlantılara ve düğmelere tıklamak, yazı yazmak ve form alanlarını değiştirmek.
   *[full] Okumak, tıklamak, form doldurmak ve kalıcı değişiklikler yapmak. Kaydetme, gönderme ve paylaşma da buna dahildir. Oturum açma formları, ödeme formları ve tarayıcının tam olarak denetleyemediği formlar da gönderilebilir.
 }
whole_computer = Bilgisayarın tamamı
whole_computer_with_mouse = Fareniz ve klavyeniz dahil bilgisayarın tamamı
why = Neden
writing_in_apple_mail = Apple Mail içinde yazmak
your_chrome = Sizin Chrome tarayıcınız
your_mouse_and_keyboard = Fareniz ve klavyeniz
your_own_chrome = Oturumlarınızın açık olduğu kendi Chrome tarayıcınız
your_own_network = Kendi ağınız
card_site_question = { $sites ->
    [one] { $access ->
        [browse] { $fonso ->
            [missing] Bu Fonso, { $sites } sitesinde gezinebilsin mi?
           *[other] { $fonso }, { $sites } sitesinde gezinebilsin mi?
         }
        [edit] { $fonso ->
            [missing] Bu Fonso, { $sites } sitesinde yazı yazabilsin mi?
           *[other] { $fonso }, { $sites } sitesinde yazı yazabilsin mi?
         }
       *[full] { $fonso ->
            [missing] Bu Fonso, { $sites } sitesinde her şeyi yapabilsin mi?
           *[other] { $fonso }, { $sites } sitesinde her şeyi yapabilsin mi?
         }
     }
   *[other] { $access ->
        [browse] { $fonso ->
            [missing] Bu Fonso, { $sites } sitelerinde gezinebilsin mi?
           *[other] { $fonso }, { $sites } sitelerinde gezinebilsin mi?
         }
        [edit] { $fonso ->
            [missing] Bu Fonso, { $sites } sitelerinde yazı yazabilsin mi?
           *[other] { $fonso }, { $sites } sitelerinde yazı yazabilsin mi?
         }
       *[full] { $fonso ->
            [missing] Bu Fonso, { $sites } sitelerinde her şeyi yapabilsin mi?
           *[other] { $fonso }, { $sites } sitelerinde her şeyi yapabilsin mi?
         }
     }
 }
card_site_question_count = { $access ->
    [browse] { $fonso ->
        [missing] Bu Fonso, bu { $count } web sitesinde gezinebilsin mi?
       *[other] { $fonso }, bu { $count } web sitesinde gezinebilsin mi?
     }
    [edit] { $fonso ->
        [missing] Bu Fonso, bu { $count } web sitesinde yazı yazabilsin mi?
       *[other] { $fonso }, bu { $count } web sitesinde yazı yazabilsin mi?
     }
   *[full] { $fonso ->
        [missing] Bu Fonso, bu { $count } web sitesinde her şeyi yapabilsin mi?
       *[other] { $fonso }, bu { $count } web sitesinde her şeyi yapabilsin mi?
     }
 }
card_site_question_this = { $access ->
    [browse] { $fonso ->
        [missing] Bu Fonso, bu web sitesinde gezinebilsin mi?
       *[other] { $fonso }, bu web sitesinde gezinebilsin mi?
     }
    [edit] { $fonso ->
        [missing] Bu Fonso, bu web sitesinde yazı yazabilsin mi?
       *[other] { $fonso }, bu web sitesinde yazı yazabilsin mi?
     }
   *[full] { $fonso ->
        [missing] Bu Fonso, bu web sitesinde her şeyi yapabilsin mi?
       *[other] { $fonso }, bu web sitesinde her şeyi yapabilsin mi?
     }
 }
card_sites = Web siteleri
card_site_own_browser = Fonso bunun için kendi tarayıcısını kullanır.
card_site_chrome = Fonso sizin Chrome tarayıcınızı ve orada açık olan oturumlarınızı kullanır.
card_site_browse_already = Şimdiye kadar orada yalnızca gezinebiliyordu.
card_site_browse = İzin verirseniz sayfaları okuyabilir, sıradan bağlantıları ve düğmeleri kullanabilir.
card_site_browse_can_save = Bazı web sitelerinde tek bir tıklama bile bir şeyin kaydedilmesine yol açabilir.
card_site_edit = İzin verirseniz okuyabilir, tıklayabilir ve alanları doldurabilir. Fonso bir formu göndermeden önce size yeniden sorar, ama yalnızca tarayıcı formu tanırsa.
card_site_edit_if_allowed = İzin verirseniz okuyabilir, tıklayabilir ve alanları doldurabilir. Fonso bir formu göndermeden önce size yeniden sorar, ama yalnızca tarayıcı formu tanırsa.
card_site_local_network = Sayfa, kendi ağınızdan da içerik gösteriyor. { $fonso ->
    [missing] Bu Fonso
   *[other] { $fonso }
 } bu içeriği de görür.
card_site_edit_can_save = Bazı web sitelerinde yalnızca tıklamak veya yazmak bile bir şeyin kaydedilmesine yol açabilir.
card_site_full = İzin verirseniz orada sizin yapabildiğiniz her şeyi yapabilir; oturum açmak, ödeme yapmak, bir şeyler göndermek ve paylaşmak da buna dahildir.
card_allow_for_minutes = { $time } boyunca izin ver
card_allow_always = { $where ->
    [this_computer] Her zaman izin ver (yalnızca bu bilgisayarda)
   *[unsaid] Her zaman izin ver
 }
card_site_subdomains = { $sites ->
    [one] Bu sitenin tüm alt alan adlarında da geçerlidir.
   *[several] Bu sitelerin tüm alt alan adlarında da geçerlidir.
 }
card_site_subdomains_some = { $sites ->
    [one] Şu sitenin tüm alt alan adlarında da geçerlidir: { $sites }.
   *[other] Şu sitelerin tüm alt alan adlarında da geçerlidir: { $sites }.
 }
card_site_subdomains_of_domains = { $domains ->
    [one] { $domains } sitesinde ve tüm alt alan adlarında da geçerlidir.
   *[other] { $domains } sitelerinde ve tüm alt alan adlarında da geçerlidir.
 }
card_allow_public_for_minutes = Herkese açık tüm web sitelerinde { $time } boyunca izin ver
card_allow_public_always = { $where ->
    [this_computer] Herkese açık tüm web sitelerinde her zaman izin ver (yalnızca bu bilgisayarda)
   *[unsaid] Herkese açık tüm web sitelerinde her zaman izin ver
 }
card_site_public_type_not_send = Fonso orada yazı yazabilir, ama bir şey gönderemez.
card_site_public_chat_exception = Fonso, Slack, Discord ve Telegram’da metin girmeden önce her seferinde sizden izin ister.
card_chat_write_as_you = Fonso orada sizin adınıza herkese yazabilir, diğer Fonsolarınıza da.
card_app_question = { $app ->
    [missing] { $fonso ->
        [missing] Bu Fonso, adı okunamayan bir uygulamayı kullanabilsin mi?
       *[other] { $fonso }, adı okunamayan bir uygulamayı kullanabilsin mi?
     }
   *[other] { $fonso ->
        [missing] Bu Fonso, { $app } uygulamasını kullanabilsin mi?
       *[other] { $fonso }, { $app } uygulamasını kullanabilsin mi?
     }
 }
card_app_signature_changed = Bu uygulamanın dijital imzası siz izin verdikten sonra değişmiş. Artık aynı uygulama olmayabilir.
card_app_access = Fonso bu uygulamanın içeriğini okuyabilir ve uygulamada işlem yapabilir.
card_app_access_named = { $fonso ->
    [missing] Bu Fonso
   *[other] { $fonso }
 } bu uygulamanın içeriğini okuyabilir ve uygulamada işlem yapabilir.
card_terminal_access = Fonso bir terminalde istediği her komutu hesabınızın yetkileriyle çalıştırabilir.
card_app_files_can_change = Başka programlar bu uygulamanın dosyalarını değiştirebilir. Bu yüzden izniniz uygulama kapanır kapanmaz sona erer.
card_shared_runtime = { $app ->
    [missing] Bu uygulamada farklı uygulamalar çalışabilir. İzniniz bunların hepsi için geçerli olur.
   *[other] { $app } içinde farklı uygulamalar çalışabilir. İzniniz bunların hepsi için geçerli olur.
 }
card_allow_once = Bir kez izin ver
card_allow_until_closed = Uygulama kapanana kadar izin ver
card_mouse_keyboard_question = { $fonso ->
    [missing] Bu Fonso farenizi ve klavyenizi kullanabilsin mi?
   *[other] { $fonso } farenizi ve klavyenizi kullanabilsin mi?
 }
card_mouse_keyboard_access = Fonso her uygulamayı öne getirebilir, yazı yazabilir ve fare imlecinizi hareket ettirebilir.
card_mouse_app_question = { $app ->
    [missing] { $fonso ->
        [missing] Bu Fonso, adı okunamayan bir uygulamada { $time } boyunca farenizi kullanabilsin mi?
       *[other] { $fonso }, adı okunamayan bir uygulamada { $time } boyunca farenizi kullanabilsin mi?
     }
   *[other] { $fonso ->
        [missing] Bu Fonso, { $app } uygulamasında { $time } boyunca farenizi kullanabilsin mi?
       *[other] { $fonso }, { $app } uygulamasında { $time } boyunca farenizi kullanabilsin mi?
     }
 }
card_mouse_app_front = { $app ->
    [missing] Bu uygulama öne gelebilir.
   *[other] { $app } öne gelebilir.
 }
card_mouse_stop = Fonsoyu durdurmak için fareyi hareket ettirin veya bir tuşa basın.
card_computer_for_minutes = Bilgisayarın tamamına { $time } boyunca izin ver
card_computer_for_minutes_detail = Her uygulamayı, ayrıca farenizi ve klavyenizi kapsar.
card_computer_always = Terminaller hariç bilgisayarın tamamına her zaman izin ver
card_computer_always_detail = Diğer her uygulamayı, ayrıca farenizi ve klavyenizi kapsar.
card_computer_always_with_exceptions = İstisnalar dışında bilgisayarın tamamını kullanmasına her zaman izin ver
card_computer_always_exceptions_detail = Her uygulamayı, ayrıca farenizi ve klavyenizi kapsar. Fonso, bir terminali, Slack, Discord veya Telegram’ı kullanmadan önce her seferinde sizden izin ister.
card_login_capture_question = { $site } oturumunuz { -credential-vault } bölümüne kaydedilsin mi?
card_login_new_window = Oturumu yeni bir tarayıcı penceresinde kendiniz açarsınız.
card_login_may_sign_out = Bazı web siteleri bundan sonra diğer tarayıcılarınızdaki oturumunuzu kapatır.
card_login_windows_backup = Windows’ta oturum açmak için kullanılan geçici klasör yalnızca birkaç dakika kalır. Windows’un kendi yedeklemesi bu klasörü atlar, ama başka yedekleme programları bu süre içinde klasörü içindeki oturumla birlikte kopyalayabilir.
card_login_copy_question = { $site } oturumunuz Fonso tarayıcısına kopyalansın mı?
card_login_copy_access = { $fonso ->
    [missing] Bu Fonso
   *[other] { $fonso }
 } bundan sonra bu web sitesini sizin kimliğinizle kullanabilir. Çerezlerin kendisini okuyamaz.
card_browser_forget_question = Yeni bir tarayıcı açılabilsin diye son Fonso tarayıcısı kapalı sayılsın mı?
card_browser_forget_recheck = CortexKit yeniden başlatmadan sonra son tarayıcının kapandığını doğrulayamadı. Tarayıcıyı kapalı saymadan önce bir kez daha denetler.
card_browser_started = Açıldığı zaman
card_browser_profiles_question = Fonso tarayıcısının profilleri yeni yerlerinde kullanılsın mı?
card_browser_profiles_kept = { $count ->
    [1] 1 tarayıcı profili korunur.
   *[other] { $count } tarayıcı profili korunur.
 }
