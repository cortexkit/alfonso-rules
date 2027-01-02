account_changed = { $computer ->
        [here] Bu bilgisayar artık yedeklerinin bulunduğu hesapta değil. Bu yüzden yedek almayı bıraktı. Daha önce alınan yedekler o hesapta kalır.
        [unnamed] O bilgisayar artık yedeklerinin bulunduğu hesapta değil. Bu yüzden yedek almayı bıraktı. Daha önce alınan yedekler o hesapta kalır.
       *[other] { $computer } bilgisayarı artık yedeklerinin bulunduğu hesapta değil. Bu yüzden yedek almayı bıraktı. Daha önce alınan yedekler o hesapta kalır.
    }
    .short = Yedekleme durdu: hesaptan ayrıldı
    .help = Bilgisayarın şu anda bulunduğu hesapta yedeklemeyi açın. Hiçbir hesapta değilse önce bir hesaba ekleyin.

account_gone = { $computer ->
        [here] Yedekleme hesabı ve buluttaki kopyaları silindi. Bu bilgisayar artık yedek almıyor.
        [unnamed] Yedekleme hesabı ve buluttaki kopyaları silindi. O bilgisayar artık yedek almıyor.
       *[other] Yedekleme hesabı ve buluttaki kopyaları silindi. { $computer } bilgisayarı artık yedek almıyor.
    }
    .short = Yedekleme hesabı ve buluttaki kopyalar silindi
    .help = Asıl dosyalarınızı silmeyin. Yeni değişiklikleri korumak için yedeklemeyi yeniden kurun.

account_not_confirmed = { $computer ->
        [here] Bu bilgisayar yedeklerinin bulunduğu hesaba geri döndü, ama henüz yedek almasına izin yok.
        [unnamed] O bilgisayar yedeklerinin bulunduğu hesaba geri döndü, ama henüz yedek almasına izin yok.
       *[other] { $computer } bilgisayarı yedeklerinin bulunduğu hesaba geri döndü, ama henüz yedek almasına izin yok.
    }
    .short = Yedeklemeye henüz izin yok
    .help = Bilgisayar onay bekliyorsa aynı hesaptaki başka bir bilgisayardan veya bir telefondan onaylayın.

account_removal_unclear = Bu yedekteki birden fazla bilgisayar, hesabınızdan kaldırılan bir bilgisayarla eşleşiyor.
    .help = Bilgisayarlarınıza bakın ve doğru olanı yedekten kaldırın.

archive_cleanup_pending = Arşivle ilgili bir iş yarıda kaldı. Bilgisayar sonrasındaki temizliği henüz bitirmedi.
    .short = Arşiv temizliği bitmedi
    .help = Bilgisayar yeniden deneyecek. Arşiv dosyalarını silmeyin, yerlerini değiştirmeyin.

archive_in_use = Arşiv kullanımda.
    .help = Diğer işin bitmesini bekleyin.

archive_not_found = Arşive erişilemiyor.
    .help = Arşiv dosyasının hâlâ bilgisayarda olup olmadığını kontrol edin.

archive_protection_unavailable = Bu arşiv için istenen koruma kullanılamıyor.

archive_ticket_unknown = Bu arşivin parolasını yeniden doğrulamak gerekiyor.
    .help = Parolayı yeniden girin.

archive_unreadable = Arşiv açılamadı.
    .help = Dosyayı silmeyin. Doğru hesabı veya parolayı kullandığınızı kontrol edin.

backup_cleanup_halted = Yedeklenen verileri korumak için otomatik temizlik durdu. Bulut depolama alanı dolabilir.
    .short = Otomatik yedek temizliği durdu
    .help = Kullanılabilir alanı kontrol edin ve hiçbir şeyi silmeden önce destek ekibiyle iletişime geçin.

backup_exclusion_refused = Bilgisayar, yedeğe nelerin alınmayacağını belirleyen bir kuralı uygulayamadı.
    .short = Bir yedekleme kuralı uygulanamadı
    .help = Etkilenen veriler için yedekleme kurallarını kontrol edin.

backup_files_left_out = { $computer ->
        [here] Bazı dosyalar yedeğe alınmadı. En güncel içerikleri yalnızca bu bilgisayarda olabilir.
        [unnamed] Bazı dosyalar yedeğe alınmadı. En güncel içerikleri yalnızca o bilgisayarda olabilir.
       *[other] Bazı dosyalar yedeğe alınmadı. En güncel içerikleri yalnızca { $computer } bilgisayarında olabilir.
    }
    .short = Bazı dosyalar yedeklenmedi
    .help = Asıl dosyaları silmeden önce etkilenen dosyaları kontrol edin.

backup_journal_large = Bu yedekteki dosya ve değişiklik listesi boyut sınırına yaklaşıyor.
    .short = Yedek listesi boyut sınırına yaklaşıyor
    .help = Daha fazla klasör eklemeden önce yedekleme seçimini kontrol edin.

backup_list_rejected = { -cortexkit } bölümlerinden biri kullanılamayan bir yedek listesi verdi. Son değişiklikler yedekte olmayabilir.
    .short = Bir yedek listesi kullanılamadı
    .help = Bu yedeğe güvenmeden önce ilgili bölümü ve yedek listesini kontrol edin.

backup_list_write_failed = Bilgisayar yedek listesini kaydedemedi.
    .help = Sürücüde boş alan olduğunu ve sürücüye yazılabildiğini kontrol edin.

backup_not_ready = Yedeğin bir kısmı hazır değildi.
    .help = Bu yedeğe güvenmeden önce hangi verilerin yedeklendiğini kontrol edin.

backup_project_over_limit = Yedek, alabileceği parça sayısı sınırına ulaştı. Bazı proje dosyaları yedekte olmayabilir veya eski olabilir.
    .short = Proje yedeği sınırına ulaştı
    .help = Asıl dosyaları silmeyin. Sonraki yedekten önce seçilen dosya sayısını azaltın.

backup_project_skipped = Bir proje klasörü bu yedeğe alınamadı.
    .short = Bir proje klasörü yedeklenmedi
    .help = Klasörün erişilebilir olduğunu ve bilgisayarın yedek listesini okuyabildiğini kontrol edin.

backup_retired_cache_kept = { -backup-and-restore } eski bir önbelleği kaldıramadı.
    .short = Eski bir önbellek kaldırılamadı
    .help = Herhangi bir şeyi taşımadan önce uyarının ayrıntılarından önbelleğin konumunu kontrol edin.

backup_source_missing = { $computer ->
        [here] Daha önce yedeklenen veriler bu bilgisayarda bulunamadı.
        [unnamed] Daha önce yedeklenen veriler o bilgisayarda bulunamadı.
       *[other] Daha önce yedeklenen veriler { $computer } bilgisayarında bulunamadı.
    }
    .short = Yedeklenecek veriler bulunamadı
    .help = Dosyaların taşınıp taşınmadığını veya sürücünün bağlantısının kesilip kesilmediğini kontrol edin.

backup_verification_failed = Buluttaki yedek kontrolünde bir sorun bulundu. Bazı dosyalar bu yedekten geri yüklenemeyebilir.
    .short = Buluttaki yedekte bir sorun bulundu
    .help = Asıl dosyaları ve önceki yedekleri silmeyin. Bu yedeğe güvenmeden önce başka bir geri yükleme noktasını kontrol edin.

backup_verification_inconclusive = Son yedek kontrolünde verilerin sağlam olup olmadığı belirlenemedi.
    .short = Son yedek kontrolü kesin sonuç vermedi
    .help = Diğer kopyalarınızı silmeyin. Buluta erişebildiğinizde yedeği yeniden kontrol edin.

backup_verification_unknown = Son yedek kontrolünün sonucu okunamadı.
    .short = Yedek kontrolü sonucu okunamadı
    .help = Asıl dosyaları silmeyin ve yedeği yeniden kontrol edin.

busy = Bilgisayar şu anda bu yedekleme isteğini yerine getiremiyor.
    .help = Başka bir işin sürüp sürmediğini kontrol edin. Sorun devam ederse hizmeti kontrol edin.

caller_forbidden = Bu uygulamanın bunu yapmasına izin verilmiyor.

capture_halted = { $computer ->
        [here] Bu bilgisayar yeni yedek almayı durdurdu.
        [unnamed] O bilgisayar yeni yedek almayı durdurdu.
       *[other] { $computer } bilgisayarı yeni yedek almayı durdurdu.
    }
    .help = Bekleyen yüklemeleri ve başarısız yedeklemeleri kontrol edin. Yeni bir yedekleme başlatmadan önce sorunu giderin.

capture_repeated_failures = { $failures ->
        [missing] { $first_failure ->
            [missing] Üst üste birkaç deneme başarısız olunca otomatik yedekleme durdu.
           *[other] Üst üste birkaç deneme başarısız olunca otomatik yedekleme durdu. İlk başarısız deneme: { $first_failure }.
        }
        [0] { $first_failure ->
            [missing] Üst üste birkaç deneme başarısız olunca otomatik yedekleme durdu.
           *[other] Üst üste birkaç deneme başarısız olunca otomatik yedekleme durdu. İlk başarısız deneme: { $first_failure }.
        }
        [1] { $first_failure ->
            [missing] Bir deneme başarısız olunca otomatik yedekleme durdu.
           *[other] Bir deneme başarısız olunca otomatik yedekleme durdu. İlk başarısız deneme: { $first_failure }.
        }
       *[other] { $first_failure ->
            [missing] Üst üste { $failures } deneme başarısız olunca otomatik yedekleme durdu.
           *[other] Üst üste { $failures } deneme başarısız olunca otomatik yedekleme durdu. İlk başarısız deneme: { $first_failure }.
        }
    }
    .short = Hatalar nedeniyle otomatik yedekleme durdu
    .help = Son yedekleme hatasını kontrol edin. Sorunu giderin ve çözümü sınamak için bir yedekleme başlatın.

capture_waiting_for_uploads = { $waiting ->
        [missing] { $computer ->
            [here] Önceki yedekler buluta yüklenmeyi beklediği için bu bilgisayar yeni yedek almayı durdurdu.
            [unnamed] Önceki yedekler buluta yüklenmeyi beklediği için o bilgisayar yeni yedek almayı durdurdu.
           *[other] Önceki yedekler buluta yüklenmeyi beklediği için { $computer } bilgisayarı yeni yedek almayı durdurdu.
        }
        [0] { $computer ->
            [here] Önceki yedekler buluta yüklenmeyi beklediği için bu bilgisayar yeni yedek almayı durdurdu.
            [unnamed] Önceki yedekler buluta yüklenmeyi beklediği için o bilgisayar yeni yedek almayı durdurdu.
           *[other] Önceki yedekler buluta yüklenmeyi beklediği için { $computer } bilgisayarı yeni yedek almayı durdurdu.
        }
        [1] { $computer ->
            [here] Önceki bir yedek buluta yüklenmeyi beklediği için bu bilgisayar yeni yedek almayı durdurdu.
            [unnamed] Önceki bir yedek buluta yüklenmeyi beklediği için o bilgisayar yeni yedek almayı durdurdu.
           *[other] Önceki bir yedek buluta yüklenmeyi beklediği için { $computer } bilgisayarı yeni yedek almayı durdurdu.
        }
       *[other] { $computer ->
            [here] Önceki { $waiting } yedek buluta yüklenmeyi beklediği için bu bilgisayar yeni yedek almayı durdurdu.
            [unnamed] Önceki { $waiting } yedek buluta yüklenmeyi beklediği için o bilgisayar yeni yedek almayı durdurdu.
           *[other] Önceki { $waiting } yedek buluta yüklenmeyi beklediği için { $computer } bilgisayarı yeni yedek almayı durdurdu.
        }
    }
    .short = Bekleyen yüklemeler yeni yedekleri engelliyor
    .help = Bağlantıyı ve depolama sınırını kontrol edin. Yükleme kuyruğunda yer açılınca otomatik yedekleme devam edebilir.

clock_wrong = Bilgisayarın saati yanlış olduğu için buluta yedekleme yapılamıyor.
    .short = Yanlış saat buluta yedeklemeyi engelliyor
    .help = Otomatik tarih ve saati açın.

cloud_purged = { $computer ->
        [here] Buluttaki bu yedekler silindi. Bu bilgisayarda kalan dosyalar tam bir yedek oluşturmuyor.
        [unnamed] Buluttaki bu yedekler silindi. O bilgisayarda kalan dosyalar tam bir yedek oluşturmuyor.
       *[other] Buluttaki bu yedekler silindi. { $computer } bilgisayarında kalan dosyalar tam bir yedek oluşturmuyor.
    }
    .short = Buluttaki yedekler silindi, diskte tam yedek yok
    .help = Asıl dosyalarınızı ve dışa aktardığınız kopyaları silmeyin.

cloud_read_error = Bilgisayar buluttaki yedeğin bir kısmını okuyamadı. Bu tek başına yedeğin hasarlı olduğu anlamına gelmez.
    .short = Buluttaki yedeğin bir kısmı okunamadı
    .help = Bağlantıyı ve yedeğe erişimi kontrol edin.

cloud_unavailable = Yedekleme hizmetine ulaşılamadı veya hizmet yanıt veremedi.

cloud_unreachable = Bilgisayar yedekleme hizmetine ulaşamadı.

control_chain_full = Bu hesabın değişiklik listesi dolu olduğu için başka bir bilgisayar eklenemiyor. Yedeğiniz bundan etkilenmez.
    .help = Hesabınızın e-posta adresinden help@cortexkit.io adresine yazıp listede daha fazla yer isteyin.

export_cloud_not_configured = { $computer ->
        [here] Bu bilgisayar buluttaki yedekleri dışa aktaracak şekilde ayarlanmamış.
        [unnamed] O bilgisayar buluttaki yedekleri dışa aktaracak şekilde ayarlanmamış.
       *[other] { $computer } bilgisayarı buluttaki yedekleri dışa aktaracak şekilde ayarlanmamış.
    }

export_failed = Dışa aktarma başarısız oldu. Hedefteki dosyalar eksik olabilir.
    .short = Dışa aktarma başarısız, dosyalar eksik olabilir
    .help = Asıl yedeği silmeyin. Yeniden dışa aktarmadan önce hedefi kontrol edin.

export_incomplete = Dışa aktarılan yedekte bazı dosyalar eksik.
    .help = Bu kopyaya güvenmeyin. Asıl yedeği silmeyin.

internal_error = { -backup-and-restore } bölümünde bir hata oluştu.

interrupted_by_restart = Yeniden başlatma nedeniyle iş yarıda kaldı.
    .help = Yeniden denemeden önce hedefte hangi dosyaların bulunduğunu kontrol edin.

invalid_request = Yedekleme isteği kullanılamadı.

job_cancelled = İş iptal edildi.

key_change_needs_person = Anahtarlar değişene kadar, kaldırılan bilgisayar yeni yedeklere ulaşırsa bunları hâlâ okuyabilir.
    .short = Yedek anahtarlarını değiştirmek için işlem gerekiyor
    .help = { $computer_name ->
        [missing] Anahtar değişikliğini tamamlamak için o bilgisayarı yedeklemeden yeniden kaldırın.
       *[other] Anahtar değişikliğini tamamlamak için { $computer_name } bilgisayarını yedeklemeden yeniden kaldırın.
    }

key_change_owed = Anahtarlar değişene kadar, kaldırılan bilgisayar yeni yedeklere ulaşırsa bunları hâlâ okuyabilir.
    .short = Yedek anahtarlarının değişmesi bekleniyor
    .help = Kalan bilgisayarlar anahtar değişikliğini otomatik olarak tamamlamayı deneyecek.

keys_missing = { $computer ->
        [here] Kasa bu bilgisayarın yedek anahtarlarını bulamadı. Bu, buluttaki kopyaların silindiği anlamına gelmez.
        [unnamed] Kasa o bilgisayarın yedek anahtarlarını bulamadı. Bu, buluttaki kopyaların silindiği anlamına gelmez.
       *[other] Kasa { $computer } bilgisayarının yedek anahtarlarını bulamadı. Bu, buluttaki kopyaların silindiği anlamına gelmez.
    }
    .short = Yedek anahtarları bulunamadı
    .help = Anahtarlar hâlâ bulunamıyorsa yedeklemeye dahil başka bir bilgisayarı veya kurtarma anahtarınızı kullanın. Yedeği silmeyin.

keys_out_of_date = { $computer ->
        [here] Bu bilgisayarın yeni yedek almak için güncel anahtarlara ihtiyacı var. Eksik anahtarları gerektiren yedekleri açamıyor.
        [unnamed] O bilgisayarın yeni yedek almak için güncel anahtarlara ihtiyacı var. Eksik anahtarları gerektiren yedekleri açamıyor.
       *[other] { $computer } bilgisayarının yeni yedek almak için güncel anahtarlara ihtiyacı var. Eksik anahtarları gerektiren yedekleri açamıyor.
    }
    .short = Yeni yedekler için güncel anahtarlar gerekiyor
    .help = Güncel anahtarlara sahip başka bir eşleştirilmiş bilgisayarı ağa bağlayın. Bilgisayarlar anahtarları otomatik olarak ister.

keys_unavailable = Bilgisayar yedek anahtarlarını kasadan alamadı. Bu anahtarları gerektiren işler beklemek zorunda.
    .short = Kasadan yedek anahtarları bekleniyor
    .help = Kasanın çalıştığını ve kilidinin açık olduğunu kontrol edin. Bilgisayar otomatik olarak yeniden kontrol eder.

keystore_unreadable = { $computer ->
        [here] Bu bilgisayar yedekleme ayarlarını okuyamıyor. Buluttaki kopyalara başka bir bilgisayardan hâlâ erişilebiliyor olabilir.
        [unnamed] O bilgisayar yedekleme ayarlarını okuyamıyor. Buluttaki kopyalara başka bir bilgisayardan hâlâ erişilebiliyor olabilir.
       *[other] { $computer } bilgisayarı yedekleme ayarlarını okuyamıyor. Buluttaki kopyalara başka bir bilgisayardan hâlâ erişilebiliyor olabilir.
    }
    .short = Yedekleme ayarları okunamadı
    .help = Yedek dosyalarını silmeyin. Bilgisayarın diskini okuyabildiğini kontrol edin.

keystore_vault_conflict = { $computer ->
        [here] Kasadaki anahtarlar bu bilgisayarın yedekleme ayarlarıyla eşleşmiyor. Birlikte kullanılamıyorlar.
        [unnamed] Kasadaki anahtarlar o bilgisayarın yedekleme ayarlarıyla eşleşmiyor. Birlikte kullanılamıyorlar.
       *[other] Kasadaki anahtarlar { $computer } bilgisayarının yedekleme ayarlarıyla eşleşmiyor. Birlikte kullanılamıyorlar.
    }
    .short = Kasadaki anahtarlar yedekleme ayarlarıyla eşleşmiyor
    .help = İki kopyayı da silmeyin. Kasanın veya yedekleme ayarlarının başka bir bilgisayardan geri yüklenip yüklenmediğini kontrol edin.

local_read_error = Bilgisayar, kendi diskindeki bazı yedek dosyalarını okuyamadı.
    .short = Diskteki bazı yedek dosyaları okunamadı
    .help = Sürücüyü kontrol edin ve asıl dosyaları silmeyin.

network_metered = Bu bağlantı, kullanılan veri miktarına göre ücretlendiriliyor olabilir. Bu yüzden otomatik yüklemeler bekliyor.
    .short = Veri kullanımı ücretli olabilir, yüklemeler bekliyor
    .help = Başka bir ağ kullanın veya veri miktarına göre ücretlendirilebilen ağlarda yüklemeye izin verin.

no_backup = Bu hesabın bulutta yedeği yok.
    .help = Yedeğini istediğiniz hesaba giriş yaptığınızdan emin olun.

not_enough_disk_space = { $computer ->
        [here] Bu bilgisayarda yedek almak için yeterli boş alan yok.
        [unnamed] O bilgisayarda yedek almak için yeterli boş alan yok.
       *[other] { $computer } bilgisayarında yedek almak için yeterli boş alan yok.
    }
    .short = Yedek almak için yeterli alan yok
    .help = { $free ->
        [missing] { $needed ->
            [missing] Diskte yer açın. Otomatik yedekleme yeniden denenecek.
           *[other] Yedek için yaklaşık { $needed } gerekiyor. Diskte yer açın. Otomatik yedekleme yeniden denenecek.
        }
       *[other] { $needed ->
            [missing] { $free } boş alan var. Diskte yer açın. Otomatik yedekleme yeniden denenecek.
           *[other] { $free } boş alan var. Yedek için yaklaşık { $needed } gerekiyor. Diskte yer açın. Otomatik yedekleme yeniden denenecek.
        }
    }

not_enrolled = { $computer ->
        [here] Bu bilgisayar istenen yedeklemeye dahil değil.
        [unnamed] O bilgisayar istenen yedeklemeye dahil değil.
       *[other] { $computer } bilgisayarı istenen yedeklemeye dahil değil.
    }
    .help = Hangi hesabı ve bilgisayarı seçtiğinizi kontrol edin.

not_in_backup = { $computer ->
        [here] Bu bilgisayar yedeklemelerinizden kaldırıldı.
        [unnamed] O bilgisayar yedeklemelerinizden kaldırıldı.
       *[other] { $computer } bilgisayarı yedeklemelerinizden kaldırıldı.
    }

object_corrupt = Yedeğin bir kısmı hasarlı veya beklenen verilerle eşleşmiyor.
    .short = Yedeğin bir kısmı hasarlı veya veriler eşleşmiyor
    .help = Asıl dosyaları silmeyin ve başka bir geri yükleme noktası deneyin.

objects_unavailable = Bu yedek için gereken verilerin bir kısmına erişilemiyor.
    .short = Bazı yedek verilerine erişilemiyor
    .help = Asıl dosyaları silmeyin ve başka bir geri yükleme noktası deneyin.

operator_carrier_required = Bu isteği yalnızca güvenilen bir uygulama yapabilir.

operator_declined = İstek onaylanmadı.

operator_presence_unavailable = Bilgisayar, siz olduğunuzu doğrulayamadı.
    .help = Bilgisayardaki kimlik doğrulama isteğine yanıt verebildiğinizi kontrol edin.

publish_cloud_not_configured = { $computer ->
        [here] Bu bilgisayar buluta yedekleme için ayarlanmamış.
        [unnamed] O bilgisayar buluta yedekleme için ayarlanmamış.
       *[other] { $computer } bilgisayarı buluta yedekleme için ayarlanmamış.
    }

publish_cloud_purged = { $computer ->
        [here] Buluttaki yedekler silindi. Bu bilgisayar artık onlara yeni veri ekleyemiyor.
        [unnamed] Buluttaki yedekler silindi. O bilgisayar artık onlara yeni veri ekleyemiyor.
       *[other] Buluttaki yedekler silindi. { $computer } bilgisayarı artık onlara yeni veri ekleyemiyor.
    }
    .short = Buluttaki yedekler silindi, artık ekleme yapılamıyor
    .help = Asıl dosyalarınızı silmeyin ve yedeklemeyi yeniden kurun.

publish_device_not_enrolled = { $computer ->
        [here] Bu bilgisayar artık buluta yedeklenen bilgisayarlar listesinde değil.
        [unnamed] O bilgisayar artık buluta yedeklenen bilgisayarlar listesinde değil.
       *[other] { $computer } bilgisayarı artık buluta yedeklenen bilgisayarlar listesinde değil.
    }

publish_stale = { $computer ->
        [here] { $last_upload ->
            [missing] Bu bilgisayar yakın zamanda buluta yedekleme yapıldığını doğrulamadı. Son değişiklikler yalnızca bu bilgisayarda olabilir.
           *[other] Bu bilgisayar yakın zamanda buluta yedekleme yapıldığını doğrulamadı. Son değişiklikler yalnızca bu bilgisayarda olabilir. Doğrulanan son tam yükleme: { $last_upload }.
        }
        [unnamed] { $last_upload ->
            [missing] O bilgisayar yakın zamanda buluta yedekleme yapıldığını doğrulamadı. Son değişiklikler yalnızca o bilgisayarda olabilir.
           *[other] O bilgisayar yakın zamanda buluta yedekleme yapıldığını doğrulamadı. Son değişiklikler yalnızca o bilgisayarda olabilir. Doğrulanan son tam yükleme: { $last_upload }.
        }
       *[other] { $last_upload ->
            [missing] { $computer } bilgisayarı yakın zamanda buluta yedekleme yapıldığını doğrulamadı. Son değişiklikler yalnızca o bilgisayarda olabilir.
           *[other] { $computer } bilgisayarı yakın zamanda buluta yedekleme yapıldığını doğrulamadı. Son değişiklikler yalnızca o bilgisayarda olabilir. Doğrulanan son tam yükleme: { $last_upload }.
        }
    }
    .short = Yakın tarihli bir bulut yedeği doğrulanmadı
    .help = Bağlantıyı, duraklatılan yüklemeleri ve buluttaki boş depolama alanını kontrol edin.

publish_storage_ceiling_exceeded = Bu yükleme bulut depolama sınırını aşar. Bu yeni yedek bulutta yok.
    .short = Bulut depolama sınırı bu yedeğin yüklenmesini engelledi
    .help = { $computer ->
        [here] Sınırı yükseltin veya bulut depolama alanında yer açın. Bu bilgisayardaki dosyaları silmeyin.
        [unnamed] Sınırı yükseltin veya bulut depolama alanında yer açın. O bilgisayardaki dosyaları silmeyin.
       *[other] Sınırı yükseltin veya bulut depolama alanında yer açın. { $computer } bilgisayarındaki dosyaları silmeyin.
    }

quota_above_account_limit = { $maximum ->
        [missing] Yeni depolama sınırı, şu anda hesap başına izin verilen en yüksek sınırı aşıyor.
       *[other] Bir hesap şu anda en fazla { $maximum } depolama alanı kullanabilir. Yeni depolama sınırı bunun üzerinde.
    }
    .help = Daha düşük bir sınır seçin. Daha fazlasına ihtiyacınız varsa help@cortexkit.io adresine yazın.

quota_below_used = Yeni depolama sınırı, hâlihazırda kullanılan alanın altında.

recovery_lock_wrong = Bulut yedeğindeki kurtarma anahtarı kaydı size ait değil. Biri bilgisayarlarınızdan birinin denetimini ele geçirmiş olabilir.
    .help = Yedeğinizdeki bilgisayarlara bakın ve tanımadıklarınızı kaldırın.

recovery_key_none = Bu bilgisayarda kurtarma anahtarı yok. Bilgisayar kaybolursa oturumları ve kayıtlı anahtarları yedekten geri getirilemez.
    .help = Kurtarma anahtarınızı başka bir bilgisayardan alın veya buraya girin.

recovery_key_wrong = Kurtarma anahtarı bu yedeği açmadı.
    .help = Anahtarın bu yedeğe ait olduğunu kontrol edin.

restore_database_check_problem = Bir veri tabanı hasarlıydı veya kontrol edilemedi.
    .help = Asıl veriyi silmeyin ve geri yükleme sonucunu kontrol edin.

restore_database_damaged_as_is = { $module ->
        [missing] Bir veri tabanı olduğu gibi geri yüklendi. Yedeklenirken zaten hasarlıydı.
       *[other] { $module } bölümünün veri tabanı olduğu gibi geri yüklendi. Yedeklenirken zaten hasarlıydı.
    }
    .short = Hasarlı veri tabanı olduğu gibi geri yüklendi
    .help = Geri yüklenen verileri kontrol etmeden diğer kopyaları silmeyin.

restore_database_unchecked = { $module ->
        [missing] Bir veri tabanı geri yüklenmedi. Hasarlı olup olmadığı kontrol edilemedi.
       *[other] { $module } bölümünün veri tabanı geri yüklenmedi. Hasarlı olup olmadığı kontrol edilemedi.
    }
    .short = Kontrol edilemeyen veri tabanı geri yüklenmedi
    .help = Asıl veriyi silmeyin ve başka bir geri yükleme noktasını kontrol edin.

restore_database_unchecked_as_is = { $module ->
        [missing] Bir veri tabanı geri yüklendi, ancak hasarlı olup olmadığı kontrol edilemedi.
       *[other] { $module } bölümünün veri tabanı geri yüklendi, ancak hasarlı olup olmadığı kontrol edilemedi.
    }
    .short = Kontrol edilemeyen veri tabanı geri yüklendi
    .help = Diğer kopyaları silmeden önce geri yüklenen verileri kontrol edin.

restore_failed = Geri yükleme başarısız oldu. Bazı dosyalar hedefe yerleştirilmiş olabilir.
    .short = Geri yükleme başarısız, bazı dosyalar hedefte olabilir
    .help = Yeniden denemeden önce hedefi kontrol edin. Asıl dosyaları ve geri getirilen kopyaları silmeyin.

restore_from_another_machine = Bu yedek başka bir bilgisayarda alındı.

restore_installing = Geri yükleme dosyaları hedefe yerleştiriyor ve artık iptal edilemiyor.
    .short = Dosyalar yerleştiriliyor, geri yükleme iptal edilemez
    .help = Dosyaları kontrol etmeden önce geri yüklemenin bitmesini bekleyin.

restore_journal_failed = Bilgisayar, geri yüklemenin hangi adımlarının tamamlandığını kaydedemedi.
    .short = Bitirilen geri yükleme adımları kaydedilemedi
    .help = Hedefi kontrol edin. Hangi dosyaların tam olduğunu bilene kadar eski ve yeni kopyaları silmeyin.

restore_origin_unknown = Bu yedeği hangi bilgisayarın aldığı belirlenemedi.
    .short = Yedeği alan bilgisayar bilinmiyor

restore_paths_unmatched = Seçtiğiniz hiçbir şey bu yedekteki içerikle eşleşmiyor.
    .help = Yedeğin tarihini kontrol edin ve dosyaları yeniden seçin.

restore_pin_failed = Bilgisayar bu yedeği geri yükleme için erişilebilir durumda tutamadı.
    .short = Yedek geri yükleme için erişilebilir tutulamadı
    .help = Geri yükleme noktasının hâlâ var olduğunu ve buluta erişebildiğinizi kontrol edin.

restore_plan_changed = Dosyalar artık geri yükleme önizlemesiyle eşleşmiyor.
    .help = Değişiklikleri yeniden gözden geçirin.

restore_point_changed = Seçilen geri yükleme noktası değişti.
    .help = Yeniden seçim yapmadan önce güncel listeye bakın.

restore_point_deleted = Bu geri yükleme noktası silindi.
    .help = Başka bir geri yükleme noktası seçin.

restore_point_holds_last_copy = Bu geri yükleme noktası, bazı verilerin son yedeğini koruyor.
    .short = Geri yükleme noktası son yedeği koruyor
    .help = Neleri sileceğinize karar vermeden önce hangi kopyaları koruduğunu kontrol edin.

restore_point_in_use = Bu geri yükleme noktası kullanımda.
    .help = Diğer işin bitmesini bekleyin.

restore_point_is_newest = En yeni geri yükleme noktası silinmeye karşı korunuyor.

restore_prepared_content_changed = Geri yükleme için ayrılan dosyalar hedefe yerleştirilmeden önce değişti.
    .short = Dosyalar yerleştirilmeden önce değişti
    .help = Yeni bir geri yükleme başlatmadan önce hedefi kontrol edin.

restore_prepared_expectation_missing = Bilgisayarda, geri yükleme için ayrılan dosyaları kontrol etmeye yetecek bilgi yok.
    .short = Geri yükleme dosyalarını kontrol etmek için bilgi eksik
    .help = Asıl dosyaları silmeyin ve geri yükleme noktasını yeniden seçin.

restore_recovery_pending = Bilgisayar önceki bir geri yüklemeyi güvenle tamamlayamıyor veya geri alamıyor.
    .short = Önceki geri yükleme güvenle tamamlanamıyor veya geri alınamıyor
    .help = Hiçbir kopyayı silmeyin. Herhangi bir dosyayı değiştirmeden önce önceki geri yüklemeden gelen dosyaları kontrol edin.

restore_target_unsafe = Seçilen hedefe geri yükleme yapmak güvenli değil.
    .help = Başka bir klasör seçin.

restored_database_damaged = { $module ->
        [missing] Bir veri tabanı geri yüklenmedi. Yedeklenirken zaten hasarlıydı.
       *[other] { $module } bölümünün veri tabanı geri yüklenmedi. Yedeklenirken zaten hasarlıydı.
    }
    .short = Hasarlı veri tabanı geri yüklenmedi
    .help = Asıl veriyi silmeyin ve başka bir geri yükleme noktası deneyin.

store_damaged = “Yedekleme ve Geri Yükleme” veritabanı hasarlı. Bu yüzden yeni yedekler alınmıyor veya başarısız olabilir. Bulutta bulunan yedekler güvende.
    .short = Yedekleme veritabanı hasarlı
    .help = Onarılabilir.

target_in_use = Başka bir program geri yükleme hedefini kullanıyor.
    .help = Programı kapatın veya başka bir klasör seçin.

target_unsupported_reparse_point = Geri yükleme hedefinde güvenle kullanılamayan bir bağlantı var.
    .short = Geri yükleme hedefindeki bağlantı güvenle kullanılamıyor
    .help = Bağlantı içermeyen bir klasör seçin.

unknown_job = Bilgisayarda bu işe ait bir kayıt yok.

update_required = Devam etmek için güncelleme gerekiyor.
    .help = Güncelleme olup olmadığını kontrol edin.

upload_paused_by_person = Yedeklemeler duraklatıldığı için yükleme durdu.
    .help = Yedeklemeyi sürdürün veya duraklamanın bitmesini bekleyin.

upload_stepped_aside = Yükleme geçici olarak durdu. Bu, buluttaki mevcut yedekleri silmez.
    .short = Yükleme geçici olarak durdu
    .help = Yüklemelerin duraklatılıp duraklatılmadığını veya bilgisayarın bu ağı veri miktarına göre ücretli sayıp saymadığını kontrol edin. Yüklemeyi durduran durum sona erdiğinde yükleme devam edebilir.

upload_yielded = Başka bir istek tamamlanana kadar yükleme duraklatıldı.
    .help = Yükleme otomatik olarak devam edecek.

waiting_backup_not_uploaded = { $computer ->
        [here] Önceki bir yedek bu bilgisayarda yüklenmeyi bekliyor. O yedek yüklenmeden proje yedeklemesi ilerleyemez.
        [unnamed] Önceki bir yedek o bilgisayarda yüklenmeyi bekliyor. O yedek yüklenmeden proje yedeklemesi ilerleyemez.
       *[other] Önceki bir yedek { $computer } bilgisayarında yüklenmeyi bekliyor. O yedek yüklenmeden proje yedeklemesi ilerleyemez.
    }
    .short = Önceki yedeğin önce yüklenmesi gerekiyor
    .help = Önceki yüklemeyi neyin beklettiğini kontrol edin.
