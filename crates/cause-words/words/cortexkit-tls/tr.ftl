certificate_expired = { $host ->
        [missing] Bir sunucunun sertifikasının süresi dolmuş veya henüz başlamamış.
       *[other] { $host } sertifikasının süresi dolmuş veya henüz başlamamış.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın tarihinin ve saatinin doğru olduğunu kontrol edin. Doğruysa sunucuyu yöneten kişinin sertifikayı değiştirmesi gerekir.
        [unnamed] O bilgisayarın tarihinin ve saatinin doğru olduğunu kontrol edin. Doğruysa sunucuyu yöneten kişinin sertifikayı değiştirmesi gerekir.
       *[other] { $computer } bilgisayarının tarihinin ve saatinin doğru olduğunu kontrol edin. Doğruysa sunucuyu yöneten kişinin sertifikayı değiştirmesi gerekir.
    }
certificate_not_trusted = { $host ->
        [missing] Bir sunucunun sertifikasına güvenilmediği için bağlantı kurulamıyor.
       *[other] { $host } sertifikasına güvenilmediği için bağlantı kurulamıyor.
    }
    .help = { $computer ->
        [here] Ağınız veya bir antivirüs programı bağlantıların içine bakıyorsa bu bilgisayarın onun sertifikasına da güvenmesi gerekir. Bunu ağınızı yöneten kişi ayarlayabilir.
        [unnamed] Ağınız veya bir antivirüs programı bağlantıların içine bakıyorsa o bilgisayarın onun sertifikasına da güvenmesi gerekir. Bunu ağınızı yöneten kişi ayarlayabilir.
       *[other] Ağınız veya bir antivirüs programı bağlantıların içine bakıyorsa { $computer } bilgisayarının onun sertifikasına da güvenmesi gerekir. Bunu ağınızı yöneten kişi ayarlayabilir.
    }
certificate_wrong_address = { $host ->
        [missing] Bir sunucunun sertifikası başka bir adres için verilmiş.
       *[other] { $host } sertifikası başka bir adres için verilmiş.
    }
    .help = Adresi kontrol edin. Doğruysa sunucuyu yöneten kişinin sertifikayı düzeltmesi gerekir.
no_secure_connection = { $host ->
        [missing] Güvenli bir bağlantı kurulamadı.
       *[other] { $host } ile güvenli bir bağlantı kurulamadı.
    }
    .help = İnternet bağlantısını kontrol edin, sonra yeniden deneyin.
proxy_needs_sign_in = { $host ->
        [missing] Ağınızın proxy sunucusu oturum açılmasını istiyor, bu yüzden bağlantı kurulamıyor.
       *[other] { $host } proxy sunucusu oturum açılmasını istiyor, bu yüzden bağlantı kurulamıyor.
    }
    .help = Proxy ayarlarındaki adı ve parolayı kontrol edin veya ağınızı yöneten kişiye sorun.
proxy_not_usable = { $host ->
        [missing] { -cortexkit }, kayıtlı proxy ayarını kullanamıyor.
       *[other] { -cortexkit }, { $host } proxy sunucusu için kayıtlı ayarı kullanamıyor.
    }
    .help = Proxy ayarlarını kontrol edin veya ağınızı yöneten kişiye sorun.
proxy_refused = { $host ->
        [missing] Ağınızın proxy sunucusu bu bağlantıya izin vermiyor.
       *[other] { $host } proxy sunucusu bu bağlantıya izin vermiyor.
    }
    .help = Ağınızı yöneten kişiden buna izin vermesini isteyin.
proxy_unreachable = { $host ->
        [missing] Ağınızın proxy sunucusu yanıt vermiyor, bu yüzden bağlantı kurulamıyor.
       *[other] { $host } proxy sunucusu yanıt vermiyor, bu yüzden bağlantı kurulamıyor.
    }
    .help = Proxy ayarlarındaki adresi kontrol edin veya ağınızı yöneten kişiye sorun.
