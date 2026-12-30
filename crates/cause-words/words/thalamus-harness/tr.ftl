setting_unusable = { $effect ->
        [not_started] { $setting ->
                [missing] { -third-party-harnesses } ayarlarından biri kullanılamıyor, bu yüzden ajan programlarında hiçbir sohbet başlamıyor.
               *[other] { $setting } ayarı kullanılamıyor, bu yüzden ajan programlarında hiçbir sohbet başlamıyor.
            }
        [part_left_out] { $setting ->
                [missing] { -third-party-harnesses } ayarlarından biri kullanılamıyor, bu yüzden o kısım atlanıyor.
               *[other] { $setting } ayarı kullanılamıyor, bu yüzden o kısım atlanıyor.
            }
        [defaults] { $setting ->
                [missing] { -third-party-harnesses } ayarlarından biri kullanılamıyor, bu yüzden varsayılan değer geçerli.
               *[other] { $setting } ayarı kullanılamıyor, bu yüzden varsayılan değer geçerli.
            }
       *[other] { $setting ->
                [missing] { -third-party-harnesses } ayarlarından biri kullanılamıyor.
               *[other] { $setting } ayarı kullanılamıyor.
            }
    }
    .help = Bu ayarı düzeltin.
settings_not_approved = { -third-party-harnesses } ayarları onayınızı bekliyor. O zamana kadar varsayılan değerler geçerli.
    .help = Ayarlara bakıp onaylayın.
vault_not_answering = { -third-party-harnesses }, { -credential-vault } bölümünü bekliyor, bu yüzden ajan programlarında henüz hiçbir sohbet başlamıyor.
    .help = Kasa kilitliyse kilidini açın.
data_from_much_older = Bu sohbetler, bu sürüm için çok eski bir sürümden geliyor.
    .help = Önce ikisinin arasındaki bir sürümü, sonra bu sürümü yükleyin. Sohbetleriniz korunur.
older_programs_running = Önceki bir sürümün başlattığı ajan programları hâlâ çalışıyor. İşleri bitince yeni sohbetler otomatik olarak başlayacak.
folder_closed = Sohbetlerinizin bulunduğu klasör kullanıcı hesabınızla açılamıyor: { $folder }.
    .help = Kullanıcı hesabınıza bu klasörü okuma ve değiştirme izni verin.
restore_unfinished = Sohbetlerin yedekten geri yüklenmesi yarıda kaldı. Hiçbir sohbet kaybolmadı.
    .help = Aynı geri yüklemeyi yeniden başlatın.
data_not_open = Sohbetler henüz açılmadı. Bir güncellemeden sonra bu biraz sürebilir.
start_unclear = { -third-party-harnesses } başlamıyor ve nedeni bulunamadı.
    .help = { -cortexkit } kendini denetlesin.
start_failed = { -third-party-harnesses } başlatılamadı. Otomatik olarak yeniden denenecek.
    .help = Sorun sürerse { -cortexkit } kendini denetlesin.
service_not_connected = { -third-party-harnesses } ile { -cortexkit } arasındaki bağlantı koptu. Otomatik olarak yeniden kurulacak.
service_too_old = { -cortexkit }, bu { -third-party-harnesses } sürümü için çok eski.
    .help = Güncellemeleri yükleyin.
bus_not_reachable = { -message-bus } bölümüne ulaşılamıyor. Sohbetler sürüyor, ama onlarla ilgili haberler geç gelebilir.
program_not_ready = { $program ->
        [missing] Ajan programlarından biri henüz çalışmıyor. Otomatik olarak yeniden denenecek.
       *[other] { $program } henüz çalışmıyor. Otomatik olarak yeniden denenecek.
    }
program_silent = { $program ->
        [missing] { $chats ->
                [one] Bir ajan programından bir sohbette uzun süredir ses çıkmıyor.
               *[other] Bir ajan programından { $chats } sohbette uzun süredir ses çıkmıyor.
            }
       *[other] { $chats ->
                [one] { $program } programından bir sohbette uzun süredir ses çıkmıyor.
               *[other] { $program } programından { $chats } sohbette uzun süredir ses çıkmıyor.
            }
    }
    .help = Bekleyin veya ilerlemeyeni durdurun.
effort_unavailable = { $program }, { $provider } üzerinde { $model } ile { $effort } düzeyini kullanamadı.
    .help = Başka bir düşünme düzeyi seçin.
events_not_kept = Sohbetlerle ilgili bazı haberler kaydedilemedi, bu yüzden bir liste eski bir durumu gösterebilir.
    .help = Gerçek durumu görmek için sohbeti açın.
cleanup_waits = { $program ->
        [missing] Silinen sohbetlerin bir ajan programındaki kopyaları henüz kaldırılmadı. Otomatik olarak yeniden denenecek.
       *[other] Silinen sohbetlerin { $program } programındaki kopyaları henüz kaldırılmadı. Otomatik olarak yeniden denenecek.
    }
usage_records_closed = Ajan programlarının yanıtlarının ne kadar tuttuğu şu anda kaydedilemiyor, bu yüzden { -spending-tracker } eksik gösterebilir.
    .help = Diskin dolu olup olmadığına bakın.
usage_reports_wait = Hesaplarınızla ilgili raporlar { -ai-model-routing } bölümünü bekliyor. Daha sonra otomatik olarak gönderilecek.
restored_chats_unread = { $chats ->
        [missing] Yedekten gelen bazı sohbetler okunamıyor, bu yüzden onlara yazamazsınız.
        [one] Yedekten gelen bir sohbet okunamıyor, bu yüzden ona yazamazsınız.
       *[other] Yedekten gelen { $chats } sohbet okunamıyor, bu yüzden onlara yazamazsınız.
    }
    .help = Yedekten bir kez daha geri yükleyin.
moved_chats_differ = { $chats ->
        [missing] Taşınan bazı sohbetler, gönderildiklerinden farklı ulaştı, bu yüzden kapalı kalıyor.
        [one] Taşınan bir sohbet, gönderildiğinden farklı ulaştı, bu yüzden kapalı kalıyor.
       *[other] Taşınan { $chats } sohbet, gönderildiklerinden farklı ulaştı, bu yüzden kapalı kalıyor.
    }
    .help = Geldikleri yerde hâlâ eksiksiz duruyorlar. Yeniden taşıyın.
backup_waits = { $since ->
        [missing] { $chats ->
                [missing] Bazı sohbetler bir saatten uzun süredir yedeklenmedi. Otomatik olarak yeniden denenecek.
                [one] Bir sohbet bir saatten uzun süredir yedeklenmedi. Otomatik olarak yeniden denenecek.
               *[other] { $chats } sohbet bir saatten uzun süredir yedeklenmedi. Otomatik olarak yeniden denenecek.
            }
       *[other] { $chats ->
                [missing] Bazı sohbetler şu zamandan beri yedeklenmedi: { $since }. Otomatik olarak yeniden denenecek.
                [one] Bir sohbet şu zamandan beri yedeklenmedi: { $since }. Otomatik olarak yeniden denenecek.
               *[other] { $chats } sohbet şu zamandan beri yedeklenmedi: { $since }. Otomatik olarak yeniden denenecek.
            }
    }
login_part_failed = { $company ->
        [missing] { $program } oturum açamadı.
       *[other] { $program }, { $company } hesabında oturum açamadı.
    }
    .help = Oturumunuzu kontrol edip yeniden deneyin.
extension_not_loaded = { $program ->
        [missing] { -cortexkit } bölümlerinden biri bir ajan programına yüklenemedi.
       *[other] { -cortexkit } bölümlerinden biri { $program } programına yüklenemedi.
    }
    .help = Güncellemeleri yükleyin. Sorun sürerse { -cortexkit } kendini denetlesin.
steps_refused = { $chats ->
        [missing] Bazı sohbetler art arda birkaç kez ilerleyemedi.
        [one] Bir sohbet art arda birkaç kez ilerleyemedi.
       *[other] { $chats } sohbet art arda birkaç kez ilerleyemedi.
    }
    .help = Sohbeti açın. Nedeni orada yazıyor.

program_missing = { $program } yüklü değil.
    .help = Sohbetlerde kullanmak için yükleyin.
program_missing_for_plan = { $provider ->
        [missing] Aboneliğiniz yalnızca { $program } ile çalışıyor, ama program yüklü değil.
       *[other] { $provider } aboneliğiniz yalnızca { $program } ile çalışıyor, ama program yüklü değil.
    }
    .help = { $program } programını yükleyin.
program_missing_for_chats = { $program } programında sohbetleriniz var, ama program yüklü olmadığı için onları sürdüremezsiniz.
    .help = { $program } programını yükleyin.
pi_from_npm_needed = Pi programını sizin yüklemeniz gerekiyor. { -cortexkit } bunu yapamıyor.
    .help = Programı yükleyip yeniden deneyin.
program_too_old = { $needed ->
        [missing] { $program }, { -cortexkit } için çok eski.
       *[other] { $program }, { -cortexkit } için çok eski. Gereken sürüm: { $needed } veya daha yenisi.
    }
    .help = { $program } programını güncelleyin.
program_has_fault = { $program } { $version } sürümünde bilinen bir hata var, bu yüzden kullanılmıyor.
    .help = Başka bir { $program } sürümü yükleyin.
program_does_not_start = { $program } yüklü, ama başlamıyor.
    .help = Programı yeniden yükleyin.
program_incomplete = { $program } dosyalarının bir kısmı eksik veya değiştirilmiş.
    .help = Programı yeniden yükleyin.
program_switched_off = { $program } kapatılmış.
    .help = Sohbetlerde kullanmak için açın.
program_not_for_system = { $program } programının bu tür bilgisayarlar için sürümü yok.
program_not_offered = { -cortexkit } için yüklenebilecek, test edilmiş bir { $program } sürümü yok.
    .help = Daha sonra yeniden deneyin veya { $program } programını kendiniz yükleyin.
company_forbids = Şirketinizin kuralları, { -cortexkit } yazılımının { $program } programını çalıştırmak için ihtiyaç duyduğu şeye izin vermiyor.
    .help = Bilgisayarı yöneten kişiye sorun.
machine_settings_in_way = { $program } başlatılmıyor, çünkü bilgisayarın tamamı için geçerli ayarlar programın çalışma biçimini değiştirir: { $file }.
    .help = Bu dosyayı başka bir yere taşıyın veya bilgisayarı yöneten kişiye sorun.
download_failed = { $program } indirilemedi.
    .help = { $computer ->
        [here] Bu bilgisayarın internet bağlantısını kontrol edip yeniden deneyin.
        [unnamed] O bilgisayarın internet bağlantısını kontrol edip yeniden deneyin.
       *[other] { $computer } bilgisayarının internet bağlantısını kontrol edip yeniden deneyin.
    }
download_damaged = { $program } için indirilen dosya, test edilmiş dosya değil, bu yüzden kullanılmadı.
    .help = Yeniden deneyin. Bir şirket ağındaysanız yolda bir şey dosyaları değiştiriyor olabilir.
install_took_too_long = { $program } yüklemesi çok uzun sürdüğü için durduruldu.
    .help = Diğer programları kapatıp yeniden deneyin.
install_already_running = { $program } zaten yükleniyor veya kaldırılıyor.
    .help = Bitmesini bekleyin.
install_folder_unsafe = Yüklü programların klasöründe başkaları da değişiklik yapabiliyor, bu yüzden { -cortexkit } onu kullanmıyor: { $folder }.
    .help = Klasörü değiştirme iznini sizden başka herkesten kaldırın.
install_records_damaged = Yüklü ajan programlarının kayıtları bozulmuş.
    .help = Programları yeniden yükleyin. Sohbetleriniz korunur.
program_in_use = Sohbetler { $program } programını kullandığı için program henüz kaldırılamıyor.
    .help = Sohbetlerin bitmesini bekleyin veya onları durdurun.
version_list_old = Test edilmiş ajan programları listesinin süresi doldu ve daha yenisi alınamadı. Sürenin dolduğu gün: { DAY($since) }.
    .help = İnternet bağlantısını kontrol edip yeniden deneyin.
version_list_missing = Test edilmiş ajan programlarının listesi henüz alınamadı.
    .help = İnternet bağlantısını kontrol edip yeniden deneyin.
version_list_damaged = Test edilmiş ajan programlarının listesine güvenilemiyor, bu yüzden o listeden hiçbir şey yüklenmiyor.
    .help = Daha sonra yeniden deneyin.
clock_wrong = { $computer ->
        [here] Bu bilgisayarın saati yanlış görünüyor. Gösterdiği zaman: { $shown }.
        [unnamed] Bir bilgisayarın saati yanlış görünüyor. Gösterdiği zaman: { $shown }.
       *[other] { $computer } bilgisayarının saati yanlış görünüyor. Gösterdiği zaman: { $shown }.
    }
    .help = Tarihi ve saati ayarlayın.
newer_cortexkit_needed = { $program ->
        [missing] Bunun için daha yeni bir { -cortexkit } sürümü gerekiyor.
       *[other] { $program } için daha yeni bir { -cortexkit } sürümü gerekiyor.
    }
    .help = Güncellemeleri yükleyin.
installation_damaged = { -third-party-harnesses } bölümünün bir parçası eksik veya değiştirilmiş.
    .help = Bölümü yeniden yükleyin. Sohbetleriniz korunur.
others_can_read = { $computer ->
        [here] Bu bilgisayarı kullanan başka kişiler sohbetlerinizi okuyabiliyor: { $folder }.
        [unnamed] O bilgisayarı kullanan başka kişiler sohbetlerinizi okuyabiliyor: { $folder }.
       *[other] { $computer } bilgisayarını kullanan başka kişiler sohbetlerinizi okuyabiliyor: { $folder }.
    }
    .help = Bu klasörü okuma iznini sizden başka herkesten kaldırın.
