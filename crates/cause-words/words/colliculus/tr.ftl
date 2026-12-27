account_not_confirmed = Bunun için kullanılacak hesap zamanında doğrulanamadı.
    .help = Yeniden deneyin.
app_request_unusable = Uygulama, { -voice-and-media } bölümünün bu sürümünün yapamadığı bir şey istedi.
    .help = { -cortexkit } yazılımını ve uygulamayı güncelleyin.
bus_unreachable = { -voice-and-media }, { -message-bus } bölümüne ulaşamıyor.
    .help = Her şey çalışmaya devam eder, yalnızca harcamalar daha geç görünebilir.
call_dropped = { $company ->
        [missing] Bu aramanın bağlantısı koptu.
       *[other] Bu aramanın { $company } ile bağlantısı koptu.
    }
    .help = Yeniden arayın.
call_model_needs_app_update = Uygulamanın bu sürümü seçilen arama modelini kullanamıyor.
    .help = Uygulamayı güncelleyin veya başka bir arama modeli seçin.
call_model_needs_update = { -cortexkit } yazılımının bu sürümü seçilen arama modelini kullanamadığı için aramalar kapalı.
    .help = { -cortexkit } yazılımını güncelleyin veya varsayılan arama modelini seçin.
call_model_not_ready = Seçilen arama modeli henüz hazır değil.
    .help = Bu genellikle bir dakikadan kısa sürer.
call_over = Bu arama sona ermiş.
calls_full = Aynı anda çok fazla arama ve dikte sürüyor.
    .help = Birini bitirip yeniden deneyin.
certificate_untrusted = { $company ->
        [missing] Bu sağlayıcının sertifikasına güvenilemediği için güvenli bir bağlantı kurulamıyor.
       *[other] { $company } sertifikasına güvenilemediği için güvenli bir bağlantı kurulamıyor.
    }
    .help = Bilgisayarın tarihini ve saatini kontrol edin. Ağınız veya bir antivirüs programı bağlantıların içine bakıyorsa onun sertifikası, bilgisayarın güvendiği sertifikalar arasında olmalı.
engine_switched_off = { $model ->
        [missing] Yanıtları okunamadığı için bir model en fazla bir günlüğüne kapatıldı.
       *[other] Yanıtları okunamadığı için { $model } en fazla bir günlüğüne kapatıldı.
    }
    .help = O zamana kadar başka bir model seçin.
file_kind_unusable = Bu model bu tür bir dosyayı kullanamıyor.
    .help = Başka bir model seçin veya dosyayı başka bir biçimde kaydedin.
fonso_cannot_take_calls = { $fonso ->
        [missing] Bu Fonso henüz arama kabul edemiyor.
       *[other] { $fonso } henüz arama kabul edemiyor.
    }
fonso_has_no_chat = { $fonso ->
        [missing] { $computer ->
            [here] Bu Fonso için burada arama yapılabilecek bir sohbet yok.
            [unnamed] Bu Fonso için o bilgisayarda arama yapılabilecek bir sohbet yok.
           *[other] Bu Fonso için { $computer } bilgisayarında arama yapılabilecek bir sohbet yok.
        }
       *[other] { $computer ->
            [here] { $fonso } için burada arama yapılabilecek bir sohbet yok.
            [unnamed] { $fonso } için o bilgisayarda arama yapılabilecek bir sohbet yok.
           *[other] { $fonso } için { $computer } bilgisayarında arama yapılabilecek bir sohbet yok.
        }
    }
fonso_not_ready_for_call = { $fonso ->
        [missing] Bu Fonso şu anda arama kabul edemiyor.
       *[other] { $fonso } şu anda arama kabul edemiyor.
    }
    .help = Biraz sonra yeniden deneyin.
internal_fault = { -voice-and-media }, kendi içindeki bir hata yüzünden bunu yapamadı.
    .help = Aynı şey yeniden olursa { -cortexkit } kendini denetlesin.
key_not_for_this = { $provider ->
        [missing] Kayıtlı anahtar bunun için kullanılamıyor.
       *[other] { $provider } için kayıtlı anahtar burada kullanılamıyor.
    }
    .help = Yeni bir anahtar kaydedin veya başka bir sağlayıcının modelini seçin.
key_refused = { $company ->
        [missing] Sağlayıcı, kayıtlı anahtarı kabul etmiyor.
       *[other] { $company } kayıtlı anahtarı kabul etmiyor.
    }
    .help = Yeni bir anahtar kaydedin.
key_spending_limit_reached = Bu anahtarın harcama sınırı doldu.
    .help = { $resets_at ->
        [missing] Sınırı yükseltin, sonraki dönemi bekleyin veya başka bir sağlayıcının modelini seçin.
       *[other] Sınırı yükseltin, başka bir sağlayıcının modelini seçin veya sınırın yeniden başlamasını bekleyin: { $resets_at }.
    }
keys_unreadable = Kayıtlı anahtarlar şu anda okunamıyor.
    .help = Kasa kilitliyse kilidini açın.
language_unknown_to_model = Bu model bu dili bilmiyor.
    .help = Başka bir model seçin.
local_engine_busy = { -local-ai-engine } şu anda çok meşgul, bunu yapamıyor.
    .help = Birkaç dakika sonra yeniden deneyin.
local_engine_unavailable = { -local-ai-engine } şu anda bunu metne dönüştüremiyor.
    .help = Çalışıp çalışmadığına bakın veya sesli mesajlar için çevrim içi bir hizmet kullanın.
model_list_unchecked = Model listesinin hâlâ geçerli olup olmadığı şu anda kontrol edilemiyor, bu yüzden liste kullanılmıyor.
    .help = Birkaç dakika sonra yeniden deneyin.
model_list_withdrawn = Model listesi güvenliğiniz için geri çekildi, artık kullanılmıyor.
    .help = { -model-catalog } bölümünü güncelleyin.
no_model_available = Şu anda bunu yapabilecek bir model yok.
    .help = Daha sonra yeniden deneyin veya başka bir model seçin.
no_words_found = Kayıtta konuşma bulunamadı.
    .help = Mikrofona daha yakından konuşup yeniden deneyin.
not_allowed_here = Bu uygulamanın bunu yapma izni yok.
out_of_time = Bu iş, izin verilen süreden uzun sürdü.
part_unavailable = { -cortexkit } içindeki başka bir bölüm şu anda yanıt vermiyor.
    .help = Biraz sonra yeniden deneyin.
provider_answer_unusable = { $company ->
        [missing] Sağlayıcı işe yarar bir sonuç göndermedi.
       *[other] { $company } işe yarar bir sonuç göndermedi.
    }
    .help = Bunun için ücret alınmış olabilir. Başka bir model seçebilirsiniz.
provider_credit_used_up = { $company ->
        [missing] Sağlayıcıdaki hesapta kredi kalmadı veya bir ödeme başarısız oldu.
       *[other] { $company } hesabında kredi kalmadı veya bir ödeme başarısız oldu.
    }
    .help = Oradaki hesaba kredi ekleyin veya başka bir sağlayıcının modelini seçin.
provider_limit_reached = { $company ->
        [missing] Sağlayıcı şimdilik bu hesaptan yeni istek kabul etmiyor.
       *[other] { $company } şimdilik bu hesaptan yeni istek kabul etmiyor.
    }
    .help = Birkaç dakika sonra yeniden deneyin.
provider_refused = { $company ->
        [missing] Sağlayıcı bunu reddetti.
       *[other] { $company } bunu reddetti.
    }
    .help = İsteğinizi değiştirin veya başka bir model seçin.
provider_too_slow = { $company ->
        [missing] Sağlayıcı çok geç kaldığı için bu iş durduruldu.
       *[other] { $company } çok geç kaldığı için bu iş durduruldu.
    }
    .help = Bunun için ücret alınmış olabilir.
provider_unavailable = { $company ->
        [missing] Sağlayıcıya ulaşılamıyor veya sağlayıcı şu anda sorun yaşıyor.
       *[other] { $company } hizmetine ulaşılamıyor veya hizmet şu anda sorun yaşıyor.
    }
    .help = Birkaç dakika sonra yeniden deneyin veya başka bir sağlayıcının modelini seçin.
proxy_refused = { $company ->
        [missing] Ağınızın proxy sunucusu bu bağlantıya izin vermiyor.
       *[other] Ağınızın proxy sunucusu { $company } bağlantılarına izin vermiyor.
    }
    .help = Ağınızı yöneten kişiden buna izin vermesini isteyin.
proxy_sign_in = { $company ->
        [missing] Ağınızın proxy sunucusu oturum açılmasını istiyor, bu yüzden bağlantı kurulamıyor.
       *[other] Ağınızın proxy sunucusu oturum açılmasını istiyor, bu yüzden { $company } hizmetine ulaşılamıyor.
    }
    .help = Ağınızı yöneten kişiden, { -cortexkit } bağlantılarını oturum açılmadan geçirmesini isteyin.
proxy_unreachable = { $company ->
        [missing] Ağınızın proxy sunucusu yanıt vermiyor, bu yüzden bağlantı kurulamıyor.
       *[other] Ağınızın proxy sunucusu yanıt vermiyor, bu yüzden { $company } hizmetine ulaşılamıyor.
    }
    .help = Bilgisayarın ağ ayarlarındaki proxy adresini kontrol edin veya ağınızı yöneten kişiye sorun.
restarted = { -voice-and-media }, bu iş tamamlanmadan önce durdu veya yeniden başladı.
result_gone = Bu sonuç artık saklanmıyor.
    .help = Sonuçlar bir gün saklanır.
routing_unavailable = { -ai-model-routing } yanıt vermiyor, bu yüzden model seçilemedi.
    .help = Biraz sonra yeniden deneyin.
speech_model_missing = { $model ->
        [missing] Sesli mesajları metne dönüştüren model artık yüklü değil.
       *[other] Sesli mesajları metne dönüştüren { $model } modeli artık yüklü değil.
    }
    .help = Modeli yeniden indirin veya başka birini seçin.
spending_approval_open = Bu, harcama sınırlarınızdan birini aşıyor ve onayınızı bekliyor.
    .help = Önce soruyu cevaplayın, sonra yeniden isteyin.
spending_limit_reached = Harcama sınırlarınızdan biri doldu.
    .help = { $resets_at ->
        [missing] Sınırı yükseltin veya sonraki dönemi bekleyin.
       *[other] Sınırı yükseltin veya yeniden başlamasını bekleyin: { $resets_at }.
    }
spending_not_checked = Harcama sınırlarınız kontrol edilemedi.
    .help = Biraz sonra yeniden deneyin.
spending_refused = { -spending-tracker } buna izin vermedi.
    .help = Harcama sınırlarınızı kontrol edin.
spending_total_unknown = Diğer bilgisayarlarınızın ne kadar harcadığı şu anda bilinmiyor, bu yüzden sınırınız kontrol edilemiyor.
    .help = Diğer bilgisayarlarınız bağlandığında yeniden deneyin.
spending_unsettled = { -spending-tracker } şimdiye kadarki harcamalarınızı hâlâ topluyor, bu yüzden sınırlarınız henüz kontrol edilemiyor.
    .help = Biraz sonra yeniden deneyin.
starting = { -voice-and-media } başlatılıyor.
    .help = Biraz sonra yeniden deneyin.
stays_on_devices = { $kind ->
        [missing] Gizlilik ayarlarınız gereği bu, kendi cihazlarınızda kalıyor.
        [voice_message] Gizlilik ayarlarınız gereği sesli mesajlar kendi cihazlarınızda kalıyor.
        [dictation] Gizlilik ayarlarınız gereği dikteler kendi cihazlarınızda kalıyor.
        [speech] Gizlilik ayarlarınız gereği sesli okunacak metinler kendi cihazlarınızda kalıyor.
        [image] Gizlilik ayarlarınız gereği resim istekleriniz kendi cihazlarınızda kalıyor.
        [video] Gizlilik ayarlarınız gereği video istekleriniz kendi cihazlarınızda kalıyor.
       *[other] Gizlilik ayarlarınız gereği bu, kendi cihazlarınızda kalıyor.
    }
    .help = Bunun için çevrim içi bir hizmet kullanmak isterseniz bu ayarı değiştirin.
too_large_for_model = Bu, model için çok büyük veya çok uzun.
    .help = Başka bir model seçin veya içeriği parçalara bölün.
too_many_waiting = Bekleyen çok fazla istek var.
    .help = Birkaç dakika sonra yeniden deneyin.
upload_incomplete = Kayıt veya dosya eksik ulaştı.
    .help = Yeniden gönderin.
