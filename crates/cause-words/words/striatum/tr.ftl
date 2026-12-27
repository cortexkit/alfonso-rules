catalog_not_confirmed = Model listesi kontrol edilip yükleniyor. Bu iş bitene kadar { -model-catalog } model sunamaz.
    .help = { $computer ->
        [here] Bir dakika sonra yeniden deneyin. 15 dakikadan uzun sürerse bu bilgisayarda { -model-catalog } bölümünü yeniden başlatın.
        [unnamed] Bir dakika sonra yeniden deneyin. 15 dakikadan uzun sürerse o bilgisayarda { -model-catalog } bölümünü yeniden başlatın.
       *[other] Bir dakika sonra yeniden deneyin. 15 dakikadan uzun sürerse { $computer } bilgisayarında { -model-catalog } bölümünü yeniden başlatın.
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
        [here] Birkaç dakika sonra yeniden deneyin. Sorun sürerse bu bilgisayarda { -model-catalog } bölümünü yeniden başlatın.
        [unnamed] Birkaç dakika sonra yeniden deneyin. Sorun sürerse o bilgisayarda { -model-catalog } bölümünü yeniden başlatın.
       *[other] Birkaç dakika sonra yeniden deneyin. Sorun sürerse { $computer } bilgisayarında { -model-catalog } bölümünü yeniden başlatın.
    }
catalog_withdrawn = Model listesi güvenlik nedeniyle geri çekildi, bu yüzden model sunulmuyor. Düzeltilmiş liste çıkınca otomatik olarak yüklenir.
    .help = { -model-catalog } bölümünün daha yeni bir sürümü olup olmadığına bakın.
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
logins_loading = { -ai-model-routing } oturumları ve anahtarları hâlâ yüklüyor.
    .help = Biraz sonra yeniden deneyin.
logins_missing = { -ai-model-routing } kullanabileceği bir oturum veya anahtar bulamadı.
    .help = Bir yapay zekâ sağlayıcısında oturum açın veya bir anahtar kaydedin.
logins_stale = { -ai-model-routing } elindeki oturum ve anahtar listesini kullanamıyor, çünkü bu liste güncel değil.
    .help = { $computer ->
        [here] Biraz sonra yeniden deneyin. Sorun sürerse { -credential-vault } bölümünün bu bilgisayarda çalıştığından emin olun.
        [unnamed] Biraz sonra yeniden deneyin. Sorun sürerse { -credential-vault } bölümünün o bilgisayarda çalıştığından emin olun.
       *[other] Biraz sonra yeniden deneyin. Sorun sürerse { -credential-vault } bölümünün { $computer } bilgisayarında çalıştığından emin olun.
    }
prices_pending = Modellerin fiyatları henüz yüklenmedi, bu yüzden yeni bir şey başlatılamıyor.
    .help = Biraz sonra yeniden deneyin.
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
spending_approval_pending = Bu istek, daha fazla harcama yapma izni bekliyor.
    .help = Bekleyen onay isteğine bakın.
spending_check_refused = Harcama denetimi bu isteğe izin vermedi.
    .help = Harcama ayarlarını kontrol edin.
spending_limit = { $until ->
        [missing] Bir harcama sınırı bu isteği engelliyor.
       *[other] Bir harcama sınırı bu isteği engelliyor. Sonraki dönemin başlangıcı: { $until }.
    }
    .help = Sınıra bakın veya sonraki harcama dönemini bekleyin.
spending_totals_unavailable = Diğer bilgisayarlardaki harcamalar kontrol edilemedi.
    .help = O bilgisayarların bağlantısını kontrol edin.
