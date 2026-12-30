account_deleted = Bu CortexKit hesabı artık yok.
account_deletion_pending = Bu hesap silinmeyi bekliyor.
    .help = Devam etmeden önce silme isteğine bakın.
account_key_mismatch = { $computer ->
        [here] Bu bilgisayar hesabın imza anahtarını tanımıyor.
        [unnamed] Bir bilgisayar hesabın imza anahtarını tanımıyor.
       *[other] { $computer } bilgisayarı hesabın imza anahtarını tanımıyor.
    }
    .help = { $computer ->
        [here] Bu hiçbir zaman kendi kendine olmaz. Bu bilgisayarda oturum açmayın ve cortexkit.io/support adresinden yardım isteyin.
        [unnamed] Bu hiçbir zaman kendi kendine olmaz. O bilgisayarda oturum açmayın ve cortexkit.io/support adresinden yardım isteyin.
       *[other] Bu hiçbir zaman kendi kendine olmaz. { $computer } bilgisayarında oturum açmayın ve cortexkit.io/support adresinden yardım isteyin.
    }
account_key_unproven = { $computer ->
        [here] Bu bilgisayar, bir yanıtın gerçekten CortexKit’ten geldiğini doğrulayamadı.
        [unnamed] O bilgisayar, bir yanıtın gerçekten CortexKit’ten geldiğini doğrulayamadı.
       *[other] { $computer } bilgisayarı, bir yanıtın gerçekten CortexKit’ten geldiğini doğrulayamadı.
    }
    .help = Yeniden deneyin. Bunun nedeni bir şirket ağı olabilir. Yine olursa başka bir ağ kullanın.
account_mismatch = Açılan oturum, beklenen hesaba ait değil.
    .help = Hesabı kontrol edip yeniden oturum açın.
address_has_account = Bu adresin zaten bir CortexKit hesabı var.
    .help = Daha önce nasıl oturum açtıysanız yine öyle açın.
already_waiting = { $computer ->
        [here] Bu bilgisayarın başka bir isteği hâlâ açık.
        [unnamed] O bilgisayarın başka bir isteği hâlâ açık.
       *[other] { $computer } bilgisayarının başka bir isteği hâlâ açık.
    }
    .help = Yeni bir istek başlatmadan önce ona bakın.
binding_pending = GitHub bağlantısı henüz onaylanmadı.
    .help = Bir dakika sonra yeniden bakın.
connected_devices_refused = { $computer ->
        [here] { -connected-devices } bu bilgisayarı eklemeyi reddetti.
        [unnamed] { -connected-devices } o bilgisayarı eklemeyi reddetti.
       *[other] { -connected-devices }, { $computer } bilgisayarını eklemeyi reddetti.
    }
    .help = { $computer ->
        [here] Nedenini görmek için bir terminalde yeniden oturum açın.
        [unnamed] Nedenini görmek için o bilgisayardaki bir terminalde yeniden oturum açın.
       *[other] Nedenini görmek için { $computer } bilgisayarındaki bir terminalde yeniden oturum açın.
    }
connected_devices_unavailable = { -connected-devices } hazır değil veya yanıt vermedi.
    .help = Biraz bekleyin ve bağlantıyı yeniden kontrol edin. Sorun sürerse CortexKit kendini denetlesin.
credential_limit = Bu hesap GitHub bağlantısı sınırına ulaştı.
    .help = Hangi bağlantıları hâlâ kullandığınıza bakın.
enroll_limit = Yeni bir bağlı bilgisayar veya telefon için yer kalmadı.
    .help = Artık kullanmadığınız bir bilgisayarı veya telefonu kaldırın, ardından yeniden oturum açın.
enrollment_cancelled = { $computer ->
        [here] Bu bilgisayarı ekleme isteği iptal edildi.
        [unnamed] Bir bilgisayarı ekleme isteği iptal edildi.
       *[other] { $computer } bilgisayarını ekleme isteği iptal edildi.
    }
    .help = Yeni bir istek başlatmak için yeniden oturum açın.
enrollment_cancelled_wait = { $computer ->
        [here] Bu bilgisayarı ekleme isteği iptal edildi.
        [unnamed] Bir bilgisayarı ekleme isteği iptal edildi.
       *[other] { $computer } bilgisayarını ekleme isteği iptal edildi.
    }
    .help = İptalin üzerinden 24 saat geçtikten sonra yeniden oturum açın.
enrollment_cooldown = Önceki bir istek iptal edildi veya reddedildi.
    .help = Hesaba katılmak için yeni bir istek göndermeden önce bekleyin.
enrollment_missing = { $computer ->
        [here] Bu bilgisayarın isteği artık hesapta yok.
        [unnamed] O bilgisayarın isteği artık hesapta yok.
       *[other] { $computer } bilgisayarının isteği artık hesapta yok.
    }
    .help = Yeni bir istek başlatmak için yeniden oturum açın.
github_not_linked = CortexKit hesabınız GitHub ile bağlantılı değil.
    .help = Önce hesabınızı GitHub ile bağlayın.
github_unavailable = GitHub şu anda kullanılamıyor.
    .help = Bir dakika sonra yeniden bakın.
installation_not_authorized = GitHub hesabınız bu kuruluşu yönetemiyor.
    .help = Bağlantıyı kurması için kuruluşun sahiplerinden birine başvurun.
invalid_machine_name = { $computer ->
        [here] Bu bilgisayarın adı hesabınızda kullanılamıyor.
        [unnamed] O bilgisayarın adı hesabınızda kullanılamıyor.
       *[other] { $computer } bilgisayarının adı hesabınızda kullanılamıyor.
    }
    .help = Bilgisayarın adını sistem ayarlarında değiştirin, ardından yeniden oturum açın.
key_limit = CortexKit hesabınızda yeni bir bilgisayar için yer kalmadı.
    .help = Artık kullanmadığınız bir bilgisayarı hesabınızdan kaldırın, ardından yeniden oturum açın.
key_retired = { $computer ->
        [here] Hesap, bu bilgisayarın eski anahtarını artık kabul etmiyor.
        [unnamed] Hesap, o bilgisayarın eski anahtarını artık kabul etmiyor.
       *[other] Hesap, { $computer } bilgisayarının eski anahtarını artık kabul etmiyor.
    }
    .help = Bilgisayar hesaptan kaldırılmış veya hesap sıfırlanmış olabilir. Yeni bir anahtar almak için yeniden oturum açın.
missing_machine_name = { $computer ->
        [here] Bu bilgisayarın adı yok.
        [unnamed] Bir bilgisayarın adı yok.
       *[other] { $computer } bilgisayarının sistem ayarlarında bir ad yazmıyor.
    }
    .help = Sistem ayarlarında bilgisayara bir ad verin, ardından yeniden oturum açın.
nothing_to_resume = Devam edilecek kayıtlı bir istek yok.
    .help = Oturum açmaya baştan başlayın.
pair_reply_unconfirmed = { $computer ->
        [here] Bu bilgisayarı ekleme isteği yerine ulaşmış olabilir.
        [unnamed] Bir bilgisayarı ekleme isteği yerine ulaşmış olabilir.
       *[other] { $computer } bilgisayarını ekleme isteği yerine ulaşmış olabilir.
    }
    .help = Ne olduğunu görmek için kayıtlı isteğe devam edin.
pair_request_held = { $computer ->
        [here] Bu bilgisayarı ekleme isteğiniz kaydedildi, ama henüz tamamlanamıyor.
        [unnamed] Bir bilgisayarı ekleme isteğiniz kaydedildi, ama henüz tamamlanamıyor.
       *[other] { $computer } bilgisayarını ekleme isteğiniz kaydedildi, ama henüz tamamlanamıyor.
    }
    .help = Devam etmeden önce isteğe bakın. İstek çoktan yerine getirilmiş olabilir.
rate_limited = Hesap hizmetine çok fazla istek geliyor.
    .help = Devam etmeden önce biraz bekleyin.
shared_permissions_declined = { $computer ->
        [here] Bu bilgisayardaki sohbetlerin, projelerin, kayıtlı anahtarların ve izinlerin korunması onaylanmadığı için bilgisayar hesabınıza bağlanmadı.
        [unnamed] O bilgisayardaki sohbetlerin, projelerin, kayıtlı anahtarların ve izinlerin korunması onaylanmadığı için bilgisayar hesabınıza bağlanmadı.
       *[other] { $computer } bilgisayarındaki sohbetlerin, projelerin, kayıtlı anahtarların ve izinlerin korunması onaylanmadığı için bilgisayar hesabınıza bağlanmadı.
    }
    .help = Hiçbir şey silinmedi. Bilgisayarı bağlamak için yeniden oturum açın.
signin_context_required = Bu oturum çok eski veya bilgisayar eklemeye yetmiyor.
    .help = Yeniden oturum açın.
too_many_waiting = Hesabınıza katılmayı bekleyen çok fazla cihaz var.
    .help = Diğer bilgisayarlarınızdan birinde, bekleyen bir isteği onaylayın veya iptal edin.
unsupported_method = { $computer ->
        [here] E-postayla gelen giriş kodu, bu bilgisayarı eklemek için tek başına yetmiyor.
        [unnamed] E-postayla gelen giriş kodu, bir bilgisayarı eklemek için tek başına yetmiyor.
       *[other] E-postayla gelen giriş kodu, { $computer } bilgisayarını eklemek için tek başına yetmiyor.
    }
    .help = GitHub, Google, Apple veya hesabınıza bağlı bir geçiş anahtarı kullanın.
vault_key_gone = { $computer ->
        [here] Bu bilgisayarın hesap anahtarı artık kasada yok.
        [unnamed] O bilgisayarın hesap anahtarı artık kasada yok.
       *[other] { $computer } bilgisayarının hesap anahtarı artık kasada yok.
    }
    .help = Yeniden oturum açın.
