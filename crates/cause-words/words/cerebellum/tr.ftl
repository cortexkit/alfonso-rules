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
        [here] Bilgisayarlarınızın ortak izinleri, geri aldığınız her şeyin bilgisi buraya ulaşana kadar bu bilgisayarda geçerli değil. Bu yüzden Fonsolarınız yeniden soruyor.
        [unnamed] Bilgisayarlarınızın ortak izinleri, geri aldığınız her şeyin bilgisi oraya ulaşana kadar bilgisayarlardan birinde geçerli değil. Bu yüzden Fonsolarınız yeniden soruyor.
       *[other] Bilgisayarlarınızın ortak izinleri, geri aldığınız her şeyin bilgisi oraya ulaşana kadar { $computer } bilgisayarında geçerli değil. Bu yüzden Fonsolarınız yeniden soruyor.
    }
    .help = { $computer ->
        [here] Sorun sürerse bu bilgisayarın çevrim içi olup olmadığına bakın.
        [unnamed] Sorun sürerse o bilgisayarın çevrim içi olup olmadığına bakın.
       *[other] Sorun sürerse { $computer } bilgisayarının çevrim içi olup olmadığına bakın.
    }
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
store_setup_needed = { $store ->
        [calendar] { -browser-and-computer-use } için takvimlerinizi okuma izni henüz verilmedi.
        [contacts] { -browser-and-computer-use } için kişilerinizi okuma izni henüz verilmedi.
        [mail] { -browser-and-computer-use } için e-postalarınızı okuma izni henüz verilmedi.
        [messages] { -browser-and-computer-use } için “Mesajlar” uygulamasındaki sohbetlerinizi okuma izni henüz verilmedi.
        [reminders] { -browser-and-computer-use } için hatırlatmalarınızı okuma izni henüz verilmedi.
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
        [reminders] { -browser-and-computer-use } bölümünün hatırlatmalarınızı okumasına izin verilmedi.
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
        [reminders] Hatırlatmalarınızı okumak çok uzun sürdü.
       *[other] Bu verileri okumak çok uzun sürdü.
    }
    .help = Biraz sonra yeniden deneyin.
store_unsupported = { $computer ->
        [here] { $store ->
            [calendar] Takvimleriniz bu bilgisayarın sistemiyle okunamıyor.
            [contacts] Kişileriniz bu bilgisayarın sistemiyle okunamıyor.
            [mail] E-postalarınız bu bilgisayarın sistemiyle okunamıyor.
            [messages] “Mesajlar” uygulamasındaki sohbetleriniz bu bilgisayarın sistemiyle okunamıyor.
            [reminders] Hatırlatmalarınız bu bilgisayarın sistemiyle okunamıyor.
           *[other] Bu veriler bu bilgisayarın sistemiyle okunamıyor.
        }
        [unnamed] { $store ->
            [calendar] Takvimleriniz o bilgisayarın sistemiyle okunamıyor.
            [contacts] Kişileriniz o bilgisayarın sistemiyle okunamıyor.
            [mail] E-postalarınız o bilgisayarın sistemiyle okunamıyor.
            [messages] “Mesajlar” uygulamasındaki sohbetleriniz o bilgisayarın sistemiyle okunamıyor.
            [reminders] Hatırlatmalarınız o bilgisayarın sistemiyle okunamıyor.
           *[other] Bu veriler o bilgisayarın sistemiyle okunamıyor.
        }
       *[other] { $store ->
            [calendar] Takvimleriniz { $computer } bilgisayarının sistemiyle okunamıyor.
            [contacts] Kişileriniz { $computer } bilgisayarının sistemiyle okunamıyor.
            [mail] E-postalarınız { $computer } bilgisayarının sistemiyle okunamıyor.
            [messages] “Mesajlar” uygulamasındaki sohbetleriniz { $computer } bilgisayarının sistemiyle okunamıyor.
            [reminders] Hatırlatmalarınız { $computer } bilgisayarının sistemiyle okunamıyor.
           *[other] Bu veriler { $computer } bilgisayarının sistemiyle okunamıyor.
        }
    }
    .help = Sistemi güncellemek işe yarayabilir. Yaramazsa başka bir bilgisayar kullanın.
store_format_unknown = { $store ->
        [calendar] Takvimleriniz okunamıyor, çünkü bu { -browser-and-computer-use } sürümü takvimlerinizin nasıl kaydedildiğini bilmiyor.
        [contacts] Kişileriniz okunamıyor, çünkü bu { -browser-and-computer-use } sürümü kişilerinizin nasıl kaydedildiğini bilmiyor.
        [mail] E-postalarınız okunamıyor, çünkü bu { -browser-and-computer-use } sürümü e-postalarınızın nasıl kaydedildiğini bilmiyor.
        [messages] “Mesajlar” uygulamasındaki sohbetleriniz okunamıyor, çünkü bu { -browser-and-computer-use } sürümü bu sohbetlerin nasıl kaydedildiğini bilmiyor.
        [reminders] Hatırlatmalarınız okunamıyor, çünkü bu { -browser-and-computer-use } sürümü hatırlatmalarınızın nasıl kaydedildiğini bilmiyor.
       *[other] Bu veriler okunamıyor, çünkü bu { -browser-and-computer-use } sürümü bunların nasıl kaydedildiğini bilmiyor.
    }
    .help = { -browser-and-computer-use } bölümünü güncelleyin.
store_failed = { $store ->
        [calendar] Takvimleriniz şu anda okunamıyor.
        [contacts] Kişileriniz şu anda okunamıyor.
        [mail] E-postalarınız şu anda okunamıyor.
        [messages] “Mesajlar” uygulamasındaki sohbetleriniz şu anda okunamıyor.
        [reminders] Hatırlatmalarınız şu anda okunamıyor.
       *[other] Bu veriler şu anda okunamıyor.
    }
    .help = Biraz sonra yeniden deneyin. Sorun sürerse bu verilerin bulunduğu uygulamanın çalışıp çalışmadığına bakın.
reader_unverified = { $store ->
        [calendar] Takvimleriniz okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
        [contacts] Kişileriniz okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
        [mail] E-postalarınız okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
        [messages] “Mesajlar” uygulamasındaki sohbetleriniz okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
        [reminders] Hatırlatmalarınız okunamıyor, çünkü { -browser-and-computer-use } bölümünün bir parçası bu sürüme ait değil.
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
        [here] Bu bilgisayarda { -browser-and-computer-use } bölümünün bir parçası eksik, bu yüzden Fonsolarınız takvimlerinizi, hatırlatmalarınızı ve kişilerinizi okuyamıyor.
        [unnamed] O bilgisayarda { -browser-and-computer-use } bölümünün bir parçası eksik, bu yüzden Fonsolarınız takvimlerinizi, hatırlatmalarınızı ve kişilerinizi okuyamıyor.
       *[other] { $computer } bilgisayarında { -browser-and-computer-use } bölümünün bir parçası eksik, bu yüzden Fonsolarınız takvimlerinizi, hatırlatmalarınızı ve kişilerinizi okuyamıyor.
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
