plan_used_up = { $window ->
        [missing] { $provider ->
                [missing] Aboneliğinizin sınırı doldu.
               *[other] { $provider } aboneliğinizin sınırı şimdilik doldu.
            }
        [five_hour] { $provider ->
                [missing] Aboneliğinizin beş saatlik sınırı doldu.
               *[other] { $provider } aboneliğinizin beş saatlik sınırı doldu.
            }
        [seven_day] { $provider ->
                [missing] Aboneliğinizin haftalık sınırı doldu.
               *[other] { $provider } aboneliğinizin haftalık sınırı doldu.
            }
        [monthly] { $provider ->
                [missing] Aboneliğinizin aylık sınırı doldu.
               *[other] { $provider } aboneliğinizin aylık sınırı doldu.
            }
       *[other] { $provider ->
                [missing] Aboneliğinizin sınırı doldu.
               *[other] { $provider } aboneliğinizin sınırı şimdilik doldu.
            }
    }
    .help = { $until ->
        [missing] Sınırın sıfırlanmasını bekleyin veya başka bir aboneliğin modelini seçin.
       *[other] Yeniden kullanabileceğiniz zaman: { $until }. O zamana kadar başka bir aboneliğin modelini seçebilirsiniz.
    }
waits_for_plan = { $provider ->
        [missing] Aboneliğinizin sınırı doldu. Sınır sıfırlanınca bu kendiliğinden devam edecek.
       *[other] { $provider } aboneliğinizin sınırı doldu. Sınır sıfırlanınca bu kendiliğinden devam edecek.
    }
    .help = { $until ->
        [missing] Başka bir aboneliğin modelini de seçebilirsiniz.
       *[other] Sınırın sıfırlanacağı zaman: { $until }. Başka bir aboneliğin modelini de seçebilirsiniz.
    }
sign_in_ended = { $provider ->
        [missing] Bu model için açtığınız oturum sona erdi.
       *[other] { $provider } oturumunuz sona erdi.
    }
    .help = Yeniden oturum açın.
waits_for_sign_in = { $provider ->
        [missing] Bu model için açtığınız oturum sona erdi. Yeniden oturum açtığınızda bu kendiliğinden devam edecek.
       *[other] { $provider } oturumunuz sona erdi. Yeniden oturum açtığınızda bu kendiliğinden devam edecek.
    }
key_refused = { $company ->
        [missing] Bu model için kayıtlı anahtar kabul edilmiyor.
       *[other] { $company } anahtarınızı kabul etmiyor.
    }
    .help = Yeni bir anahtar kaydedin.
no_sign_in = { $provider } için bir oturum veya anahtar yok.
    .help = Birini ekleyin veya oturumunuzun açık olduğu bir model seçin.
credit_used_up = { $company ->
        [missing] Bu anahtarın kredisi bitti.
       *[other] { $company } hesabınızdaki kredi bitti.
    }
    .help = { $company ->
        [missing] Kredi yükleyin veya başka bir model seçin.
       *[other] Oradan kredi yükleyin veya başka bir model seçin.
    }
access_ended = { $company ->
        [missing] Bu hesabın artık modeli kullanma izni yok.
       *[other] { $company } bu hesabın erişimine son verdi.
    }
    .help = { $company ->
        [missing] Bunu yalnızca bu modelin sağlayıcısı değiştirebilir. O zamana kadar başka bir model seçin.
       *[other] Bunu yalnızca { $company } değiştirebilir. O zamana kadar başka bir model seçin.
    }
places_taken = Bu model aynı anda çok fazla yanıt yazıyor, bu yüzden bu yanıt başlayamadı.
    .help = Yanıtlardan biri bitince yeniden deneyin.
waits_for_place = Bu model aynı anda çok fazla yanıt yazıyor. Yer açılınca bu kendiliğinden devam edecek.
no_account_yet = Bu yanıt için zamanında bir hesap bulunamadı.
    .help = Biraz sonra yeniden deneyin.
waits_for_account = Henüz boşta bir hesap yok. Bir hesap boşalınca bu kendiliğinden devam edecek.
no_account_fits = { $provider ->
        [missing] Hesaplarınızdan hiçbiri bu modeli kullanamıyor.
       *[other] { $provider } hesaplarınızdan hiçbiri bu modeli kullanamıyor.
    }
    .help = Başka bir model seçin veya bu modeli kullanabilen bir hesap ekleyin.
spending_limit = Harcama sınırınız doldu.
    .help = { $until ->
        [missing] Sınırı yükseltin veya yeniden başlamasını bekleyin.
       *[other] Sınırı yükseltin veya yeniden başlamasını bekleyin: { $until }.
    }
spending_approval_pending = Bu, harcama sınırıyla ilgili soruya vereceğiniz cevabı bekliyor.
spending_placement_changed = Harcama sınırı kontrol edildikten sonra fiyat veya anahtar değişti, bu yüzden hiçbir şey gönderilmedi.
    .help = Mesajınızı yeniden gönderin. Sınır yeniden kontrol edilecek.
spending_check_away = Bu iş ücretli, ama { -spending-tracker } yanıt vermiyor, bu yüzden henüz hiçbir şey gönderilmedi. Otomatik olarak yeniden denenecek.

model_missing = { $computer ->
        [here] { $model } burada kullanılamıyor.
        [unnamed] { $model } o bilgisayarda kullanılamıyor.
       *[other] { $model }, { $computer } bilgisayarında kullanılamıyor.
    }
    .help = Başka bir model seçin.
model_retired = { $company ->
        [missing] { $model } artık sunulmuyor.
       *[other] { $company } artık { $model } sunmuyor.
    }
    .help = Başka bir model seçin.
model_list_waits = Model listesi şu anda kontrol edilemiyor, bu yüzden yeni bir şey başlamıyor. Kontrol yapılabildiğinde bu kendiliğinden devam edecek.
model_list_changed = Bu yanıt yazılırken model listesi değiştirildi, bu yüzden yanıt yarıda kesildi.
    .help = Yeniden sorun.
spending_unsettled = { -spending-tracker } şimdiye kadarki harcamalarınızı hâlâ topluyor, bu yüzden sınırlarınız henüz kontrol edilemiyor.
    .help = Bir dakika sonra tekrar deneyin.
replaced_send_unproven = İlk mesajın modele ulaşıp ulaşmadığı bilinmiyor. Mesaj kendiliğinden yeniden gönderilmeyecek.
    .help = Sohbeti kontrol edin. Yanıt yoksa mesajı yeniden gönderin.
selection_changed = Mesaj gönderilmeden önce model yeniden değişti. Mesaj gönderilmedi.
    .help = Şu anda seçili olan modeli kullanmak için mesajı yeniden gönderin.
speed_not_available = { $model ->
        [missing] Bu model, seçtiğiniz hızda çalışamıyor.
       *[other] { $model }, seçtiğiniz hızda çalışamıyor.
    }
    .help = Başka bir hız seçin.
effort_not_available = { $model ->
        [missing] Bu modelde, seçtiğiniz düşünme düzeyi yok.
       *[other] { $model } modelinde, seçtiğiniz düşünme düzeyi yok.
    }
    .help = Başka bir düşünme düzeyi seçin.
provider_busy = { $company ->
        [missing] Bu modelin sağlayıcısına şu anda çok fazla istek geliyor.
       *[other] { $company } şu anda çok fazla istek alıyor.
    }
    .help = Birkaç dakika sonra yeniden deneyin veya başka bir model seçin.
provider_has_a_fault = { $company ->
        [missing] Bu modelin sağlayıcısı sorun yaşıyor.
       *[other] { $company } sorun yaşıyor.
    }
    .help = Daha sonra yeniden deneyin veya başka bir model seçin.
provider_silent = { $company ->
        [missing] Modelin yanıt vermesi çok uzun sürdü.
       *[other] { $company } çok uzun süre yanıt vermedi.
    }
    .help = Yeniden deneyin veya başka bir model seçin.
provider_unreachable = { $company ->
        [missing] Bu modelin sağlayıcısına ulaşılamıyor.
       *[other] { $company } hizmetine ulaşılamıyor.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın internet bağlantısını kontrol edin.
        [unnamed] O bilgisayarın internet bağlantısını kontrol edin.
       *[other] { $computer } bilgisayarının internet bağlantısını kontrol edin.
    }
no_network = { $computer ->
        [here] Bu bilgisayarın internet bağlantısı yok. Bağlantı gelince bu kendiliğinden devam edecek.
        [unnamed] O bilgisayarın internet bağlantısı yok. Bağlantı gelince bu kendiliğinden devam edecek.
       *[other] { $computer } bilgisayarının internet bağlantısı yok. Bağlantı gelince bu kendiliğinden devam edecek.
    }
provider_refused = { $company ->
        [missing] Bu modelin sağlayıcısı isteği reddetti.
       *[other] { $company } isteği reddetti.
    }
    .help = Yeniden deneyin veya başka bir model seçin.
content_refused = { $about ->
        [missing] { $company ->
                [missing] Yanıt, bu modelin kurallarına takıldığı için durduruldu.
               *[other] { $company }, kuralları gereği yanıtı durdurdu.
            }
        [security] { $company ->
                [missing] Yanıt, bu modelin bilgisayar güvenliğiyle ilgili kurallarına takıldığı için durduruldu.
               *[other] { $company }, bilgisayar güvenliğiyle ilgili kuralları gereği yanıtı durdurdu.
            }
        [biology] { $company ->
                [missing] Yanıt, bu modelin biyolojiyle ilgili kurallarına takıldığı için durduruldu.
               *[other] { $company }, biyolojiyle ilgili kuralları gereği yanıtı durdurdu.
            }
       *[other] { $company ->
                [missing] Yanıt, bu modelin kurallarına takıldığı için durduruldu.
               *[other] { $company }, kuralları gereği yanıtı durdurdu.
            }
    }
    .help = Başka sözcüklerle anlatın veya başka bir model seçin.

chat_too_long = { $model ->
        [missing] Bu sohbet, model için çok uzun.
       *[other] Bu sohbet { $model } için çok uzun.
    }
    .help = Daha uzun sohbetleri okuyabilen bir model seçin veya yeni bir sohbet başlatın.
chat_at_its_ceiling = Bu sohbet, kendisi için belirlenen uzunluğa ulaştı.
    .help = Yeni bir sohbet başlatın.
answer_too_long = Yanıt, uzunluk sınırına ulaştığı için yarıda kesildi.
    .help = Devam etmesini isteyin.
too_much_attached = { $limit ->
        [missing] Tek bir istek için çok fazla resim veya dosya var.
        [one] Model bir seferde yalnızca bir resim veya dosya alabiliyor.
       *[other] Tek bir istek için çok fazla resim veya dosya var. Model bir seferde en fazla { $limit } tane alabiliyor.
    }
    .help = Daha az gönderin veya yeni bir sohbet başlatın.
file_kind_not_read = { $kind ->
        [missing] Bu model bu tür bir dosyayı okuyamıyor.
        [picture] Bu model resimlere bakamıyor.
        [pdf] Bu model PDF okuyamıyor.
        [sound] Bu model ses kayıtlarını dinleyemiyor.
        [video] Bu model video izleyemiyor.
       *[other] Bu model bu tür bir dosyayı okuyamıyor.
    }
    .help = Başka bir model seçin veya mesajı dosya olmadan gönderin.
file_too_large = { $limit ->
        [missing] { $size ->
                [missing] Bu dosya çok büyük.
               *[other] Bu dosya çok büyük. Boyutu: { $size }.
            }
       *[other] { $size ->
                [missing] Bu dosya çok büyük. En fazla { $limit } gönderilebilir.
               *[other] Bu dosya çok büyük. Boyutu: { $size }. En fazla { $limit } gönderilebilir.
            }
    }
    .help = Daha küçük bir dosya gönderin.
file_unreadable = Bu sohbetteki bir dosya artık okunamıyor.
    .help = Dosyayı yeniden gönderin.
message_too_long = { $limit ->
        [missing] Bu mesaj çok uzun.
       *[other] Bu mesaj çok uzun. En fazla { $limit } gönderilebilir.
    }
    .help = Daha kısa bir mesaj gönderin veya metni bir dosyaya koyun.

chat_moving = Bu sohbet şu anda taşınıyor.
    .help = Sohbet yerine ulaşınca mesajınızı yeniden gönderin.
chat_elsewhere = { $place ->
        [missing] Bu sohbet artık başka bir bilgisayarınızda sürüyor.
        [unnamed] Bu sohbet artık başka bir bilgisayarınızda sürüyor.
       *[other] Bu sohbet artık { $place } bilgisayarında sürüyor.
    }
chat_switched = { $program ->
        [missing] Bu sohbet artık başka bir programda sürüyor.
       *[other] Bu sohbet artık { $program } programında sürüyor.
    }
    .help = En yeni mesajları görmek için sohbeti yeniden açın.
chat_deleted = Bu sohbet artık saklanmıyor.
message_expired = Bu mesaj izin verilenden uzun süre bekledi, bu yüzden gönderilmedi.
chat_on_hold = Bu sohbet beklemede. Sohbet yeniden başlayana kadar mesajınız da bekleyecek.
chat_at_work = Bu sohbette şu anda bir yanıt hazırlanıyor. İstediğiniz şey ancak sohbet boştayken yapılabilir.
    .help = Yanıtı bekleyin veya durdurun.
chat_without_fonso = { $computer ->
        [here] Bu bilgisayarda bu sohbeti yürüten kimse yok.
        [unnamed] O bilgisayarda bu sohbeti yürüten kimse yok.
       *[other] { $computer } bilgisayarında bu sohbeti yürüten kimse yok.
    }
    .help = Önce sohbeti üstlenecek bir Fonso seçin.
folder_missing = Projenin klasörü yerinde yok: { $folder }.
    .help = Klasörü yerine koyun, bulunduğu sürücüyü bağlayın veya başka bir klasör seçin.
message_withdrawn = Bu mesaj okunmadan geri alındı.
message_already_started = Bu mesajı değiştirmek için artık çok geç. Mesaj yanıtlandı veya yolda.
message_not_delivered = { $program ->
        [missing] Bu mesaj modele ulaşmadı.
       *[other] Bu mesaj { $program } programına ulaşmadı.
    }
    .help = Mesajı yeniden gönderin.
message_uncertain = Bu mesajın ulaşıp ulaşmadığı kesin değil. Otomatik olarak yeniden gönderilmeyecek.
    .help = Yeniden göndermeden önce sohbete bakın.

program_not_there = { $computer ->
        [here] Bu sohbet { $program } programında yürüyor, ama program bu bilgisayarda yüklü değil.
        [unnamed] Bu sohbet { $program } programında yürüyor, ama program o bilgisayarda yüklü değil.
       *[other] Bu sohbet { $program } programında yürüyor, ama program { $computer } bilgisayarında yüklü değil.
    }
    .help = Programı yükleyin, sonra mesajınızı yeniden gönderin.
program_off = Bu sohbet { $program } programında yürüyor, ama program kapatılmış.
    .help = Programı açın, sonra mesajınızı yeniden gönderin.
program_not_allowed = Şirketinizin kuralları, bu sohbette { $program } programının çalışmasına izin vermiyor.
    .help = Bilgisayarı yöneten kişiye sorun veya başka bir programda sohbet başlatın.
program_broken = Bu sohbet { $program } programında yürüyor, ama program başlamıyor.
    .help = { -cortexkit } kendini denetlesin. Sorunun ne olduğunu size söyler.
program_starting = { $program ->
        [missing] Bu sohbetin yürüdüğü program başlatılıyor. Program açılınca bu kendiliğinden devam edecek.
       *[other] { $program } başlatılıyor. Program açılınca bu kendiliğinden devam edecek.
    }
program_ended = { $program ->
        [missing] Bu sohbetin yürüdüğü program, yanıtın ortasında kapandı.
       *[other] { $program } yanıtın ortasında kapandı.
    }
    .help = Yazılanlara bakın, sonra devam etmesini isteyin.
part_not_answering = { $part } yanıt vermiyor, ama bu sohbet için gerekli.
    .help = Biraz sonra yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
part_refused = { $part }, bu sohbet için gereken bir şeyi reddetti.
    .help = Biraz sonra yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
memory_unavailable = Bu sohbetin önceki mesajları yanıt için hazırlanamadı, bu yüzden yanıt yarıda kesildi.
    .help = Biraz sonra yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
restarting = { -cortexkit } yeniden başlatılıyor. Başlatma bitince bu kendiliğinden devam edecek.
cut_by_restart = Yeniden başlatma yüzünden bu yanıt yarıda kesildi ve sürdürülemedi.
    .help = Yazılanlara bakın, sonra devam etmesini isteyin.
repeats_itself = { $tool ->
        [missing] Model aynı adımı tekrar tekrar yaptı, bu yüzden yanıt durduruldu.
       *[other] Model { $tool } aracını tekrar tekrar aynı biçimde kullandı, bu yüzden yanıt durduruldu.
    }
    .help = Ne istediğinizi başka sözcüklerle anlatın.
steps_used_up = { $limit ->
        [missing] Yanıt, kendisi için belirlenen adım sayısına ulaştı.
        [one] Yanıt için belirlenen tek adım tamamlandı.
       *[other] Yanıt, kendisi için belirlenen { $limit } adıma ulaştı.
    }
    .help = Devam etmesini isteyin.
time_used_up = Yanıt, kendisi için belirlenen süreyi doldurdu.
    .help = Devam etmesini isteyin.
stop_not_finished = { $chats ->
        [missing] Henüz her şey durdurulamadı.
        [one] Bir sohbet henüz durdurulamadı.
       *[other] { $chats } sohbet henüz durdurulamadı.
    }
    .help = Bir kez daha durdurun.
stop_too_old = Siz “Durdur” düğmesine bastıktan sonra daha yeni bir şey başladı, o sürüyor.
    .help = Onu da durdurmak için “Durdur” düğmesine yeniden basın.
work_ended = Bunun ait olduğu iş bitti, bu yüzden bu da sona erdi.
tool_not_run = { $tool ->
        [missing] Araç kullanılmadı.
       *[other] { $tool } aracı kullanılmadı.
    }
tool_uncertain = { $tool ->
        [missing] Aracın işini yapıp yapmadığı kesin değil.
       *[other] { $tool } aracının işini yapıp yapmadığı kesin değil.
    }
    .help = Bu iş yeniden yapılmadan önce sonuca bakın.
newer_part_needed = { $part ->
        [missing] { -cortexkit } bölümlerinden biri bunun için çok eski.
       *[other] { $part } bunun için çok eski.
    }
    .help = Güncellemeleri yükleyin.
runner_fault = { -cortexkit } içinde bir şeyler ters gitti.
    .help = Yeniden deneyin. Aynı şey yeniden olursa { -cortexkit } kendini denetlesin.
