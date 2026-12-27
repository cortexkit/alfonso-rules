busy = { -local-ai-engine } şu anda çok meşgul.
    .help = Biraz sonra yeniden deneyin.
could_not_start = { -local-ai-engine } başlatılamıyor.
    .help = Otomatik olarak yeniden denenecek. Bu işe yaramazsa { -cortexkit } kendini denetlesin.
data_from_newer_version = Daha yeni bir sürüm { -local-ai-engine } verilerini değiştirmiş, bu yüzden bu sürüm başlayamıyor.
    .help = { -cortexkit } yazılımını güncelleyin.
data_in_use = Verilerini başka bir program kullandığı için { -local-ai-engine } başlayamıyor.
    .help = Otomatik olarak yeniden denenecek. Sorun sürerse bilgisayarı yeniden başlatın.
data_replaced = { -local-ai-engine } veritabanı bozulmuştu, yerine yenisi konuldu.
    .help = Bir şey yapmanız gerekmiyor, indirdiğiniz modeller yeniden bulundu. Bu bir kez daha olursa diski kontrol ettirin.
data_unusable = Veritabanı kullanılamadığı için { -local-ai-engine } başlayamıyor.
    .help = Kullanıcı hesabınızın { -cortexkit } dosyalarını değiştirebildiğini ve diskin çalıştığını kontrol edin. Otomatik olarak yeniden denenecek.
disk_full = Disk dolu olduğu için { -local-ai-engine } başlayamıyor.
    .help = Biraz yer açın. Ardından otomatik olarak başlar.
download_certificate_refused = { $computer ->
        [here] Bu bilgisayarda { $model } indirilirken gelen sertifikaya güvenilmiyor.
        [unnamed] O bilgisayarda { $model } indirilirken gelen sertifikaya güvenilmiyor.
       *[other] { $computer } bilgisayarında { $model } indirilirken gelen sertifikaya güvenilmiyor.
    }
    .help = Bunun nedeni bir şirket ağı olabilir. Ağınızı yöneten kişiye sorun veya modeli başka bir ağda indirin.
download_damaged = { $model } dosyalarından biri bozuk ulaştı ve silindi.
    .help = İndirmeyi yeniden başlatın. Eksiksiz ulaşan dosyalar korunur.
download_interrupted = { -local-ai-engine } yeniden başlatıldığı için { $model } indirmesi yarıda kesildi.
    .help = İndirmeyi yeniden başlatın. Kaldığı yerden sürer.
download_lost_connection = İnternet bağlantısı sürekli koptuğu için { $model } indirmesi durdu.
    .help = Bağlantı düzelince indirmeyi yeniden başlatın. Kaldığı yerden sürer.
download_refused = { $status ->
        [missing] { $model } modelini sunan site indirmeyi reddetti.
       *[other] { $model } modelini sunan site indirmeyi reddetti ({ $status }).
    }
    .help = Daha sonra yeniden deneyin. İndirme kaldığı yerden sürer.
engine_part_missing = { $computer ->
        [here] Bu bilgisayarda { -local-ai-engine } bölümünün bir parçası eksik, bu yüzden modellerin bir kısmı veya hiçbiri çalışamıyor.
        [unnamed] O bilgisayarda { -local-ai-engine } bölümünün bir parçası eksik, bu yüzden modellerin bir kısmı veya hiçbiri çalışamıyor.
       *[other] { $computer } bilgisayarında { -local-ai-engine } bölümünün bir parçası eksik, bu yüzden modellerin bir kısmı veya hiçbiri çalışamıyor.
    }
    .help = Eksik parçayı { -cortexkit } yüklesin.
gpu_check_failed = Ekran kartı sürücüsü yanıt vermiyor, bu yüzden { -local-ai-engine } ekran kartını kullanamıyor.
    .help = Bilgisayarı yeniden başlatın. Aynı şey yeniden olursa ekran kartı sürücüsünü güncelleyin.
gpu_driver_old = NVIDIA sürücüsü { -local-ai-engine } için çok eski.
    .help = Sürücüyü güncelleyin. Gereken sürüm: { $needed } veya daha yenisi.
gpu_restart_needed = NVIDIA sürücüsü güncellendi, ama bilgisayar o zamandan beri yeniden başlatılmadı.
    .help = Bilgisayarı yeniden başlatın.
memory_full = { $model ->
        [missing] { $memory ->
                [missing] Bellekte şu anda model için yer yok.
                [graphics] Ekran kartında şu anda model için yer yok.
                [computer] { $computer ->
                        [here] Bu bilgisayarın belleğinde şu anda model için yer yok.
                        [unnamed] O bilgisayarın belleğinde şu anda model için yer yok.
                       *[other] { $computer } bilgisayarının belleğinde şu anda model için yer yok.
                    }
               *[other] Bellekte şu anda model için yer yok.
            }
       *[other] { $memory ->
                [missing] Bellekte şu anda { $model } için yer yok.
                [graphics] Ekran kartında şu anda { $model } için yer yok.
                [computer] { $computer ->
                        [here] Bu bilgisayarın belleğinde şu anda { $model } için yer yok.
                        [unnamed] O bilgisayarın belleğinde şu anda { $model } için yer yok.
                       *[other] { $computer } bilgisayarının belleğinde şu anda { $model } için yer yok.
                    }
               *[other] Bellekte şu anda { $model } için yer yok.
            }
    }
    .help = Oyun gibi çok bellek kullanan bir programı kapatıp yeniden deneyin.
model_check_failed = { $computer ->
        [here] { $model } bu bilgisayardaki bir testte yanlış sonuçlar verdi, bu yüzden burada kullanılmıyor.
        [unnamed] { $model } o bilgisayardaki bir testte yanlış sonuçlar verdi, bu yüzden orada kullanılmıyor.
       *[other] { $model }, { $computer } bilgisayarındaki bir testte yanlış sonuçlar verdi, bu yüzden orada kullanılmıyor.
    }
    .help = Modeli kaldırıp yeniden indirin. Bu işe yaramazsa başka bir model seçin.
model_downloading = { $model } hâlâ indiriliyor.
model_getting_ready = { $model ->
        [missing] Model hâlâ hazırlanıyor.
       *[other] { $model } hâlâ hazırlanıyor.
    }
    .help = { $left ->
        [missing] Biraz sonra yeniden deneyin.
       *[other] Kalan süre yaklaşık { $left }. Ardından yeniden deneyin.
    }
model_in_use = { $model } şu anda kullanılıyor.
    .help = Modelle yapılan iş bitince yeniden deneyin.
model_not_downloaded = { $computer ->
        [here] { $model } henüz bu bilgisayarda yok.
        [unnamed] { $model } henüz o bilgisayarda yok.
       *[other] { $model }, { $computer } bilgisayarında henüz yok.
    }
    .help = Önce modeli indirin.
model_paused = { $until ->
        [missing] Neural Engine üzerindeki modeller duraklatıldı.
       *[other] Neural Engine üzerindeki modeller şu zamana kadar duraklatıldı: { $until }.
    }
    .help = Bu duraklama otomatik olarak sona erer.
model_resting = { $model ->
        [missing] Model art arda iki kez çöktü, bu yüzden kısa bir süre kullanılamıyor.
       *[other] { $model } art arda iki kez çöktü, bu yüzden kısa bir süre kullanılamıyor.
    }
    .help = { $until ->
        [missing] Model on dakika sonra yeniden kullanılabilir.
       *[other] Modeli yeniden kullanabileceğiniz zaman: { $until }.
    }
model_too_big = { $memory ->
        [missing] { $model } için bellek yetmiyor.
        [graphics] { $model } için ekran kartının belleği yetmiyor.
        [computer] { $computer ->
                [here] { $model } için bu bilgisayarın belleği yetmiyor.
                [unnamed] { $model } için o bilgisayarın belleği yetmiyor.
               *[other] { $model } için { $computer } bilgisayarının belleği yetmiyor.
            }
       *[other] { $model } için bellek yetmiyor.
    }
    .help = Daha küçük bir model seçin.
model_unknown = { -local-ai-engine }, { $asked_for } adlı bir model tanımıyor.
    .help = Başka bir model seçin.
models_folder_unusable = Modellerin klasörü kullanılamadığı için { -local-ai-engine } başlayamıyor.
    .help = Sürücünün bağlı olduğunu ve kullanıcı hesabınızın klasörü değiştirebildiğini kontrol edin. Otomatik olarak yeniden denenecek.
no_model_for_task = { $task ->
        [ranking] { $computer ->
                [here] Bu bilgisayarda henüz arama sonuçlarını sıralayan bir model yok.
                [unnamed] O bilgisayarda henüz arama sonuçlarını sıralayan bir model yok.
               *[other] { $computer } bilgisayarında henüz arama sonuçlarını sıralayan bir model yok.
            }
        [search] { $computer ->
                [here] Bu bilgisayarda henüz anlama göre arama yapan bir model yok.
                [unnamed] O bilgisayarda henüz anlama göre arama yapan bir model yok.
               *[other] { $computer } bilgisayarında henüz anlama göre arama yapan bir model yok.
            }
       *[other] { $computer ->
                [here] Bu bilgisayarda henüz bunu yapabilecek bir model yok.
                [unnamed] O bilgisayarda henüz bunu yapabilecek bir model yok.
               *[other] { $computer } bilgisayarında henüz bunu yapabilecek bir model yok.
            }
    }
    .help = Önce bir model indirin.
no_room_for_model = Diskte { $model } için yeterli yer yok.
    .help = { $needed ->
        [missing] Biraz yer açıp yeniden deneyin.
       *[other] { $free ->
                [missing] Gereken yer: { $needed }. Biraz yer açıp yeniden deneyin.
               *[other] Gereken yer: { $needed }, boş yer: { $free }. Biraz yer açıp yeniden deneyin.
            }
    }
no_usable_gpu = { $computer ->
        [here] Bu bilgisayarda { -local-ai-engine } için uygun bir ekran kartı yok.
        [unnamed] O bilgisayarda { -local-ai-engine } için uygun bir ekran kartı yok.
       *[other] { $computer } bilgisayarında { -local-ai-engine } için uygun bir ekran kartı yok.
    }
    .help = NVIDIA, AMD veya Intel ekran kartı varsa en yeni sürücüsünü yükleyin.
recordings_folder_unusable = Kayıtların klasörü kullanılamadığı için { -local-ai-engine } başlayamıyor.
    .help = Kullanıcı hesabınızın { -cortexkit } dosyalarını değiştirebildiğini ve diskin çalıştığını kontrol edin. Otomatik olarak yeniden denenecek.
text_too_long = Bu metin, model için çok uzun.
    .help = Daha kısa bir metin kullanın.
took_too_long = { -local-ai-engine } zamanında yanıt vermedi.
    .help = Yeniden deneyin. Bilgisayarın işi daha azken daha hızlı yanıt verir.
work_crashed = Model bunun üzerinde çalışırken çöktü.
    .help = Yeniden deneyin. Her seferinde olursa nedeni bu metin veya kayıttır.
work_interrupted = { -local-ai-engine } bu iş bitmeden yeniden başlatıldı.
    .help = İşi yeniden başlatın.
