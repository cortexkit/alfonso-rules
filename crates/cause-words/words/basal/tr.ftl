agent_archived = Bu otomasyonun sahibi olan Fonso arşivlenmiş.
    .help = Otomasyonlarını değiştirmeden önce Fonso arşivden çıkarılmalı.
agent_moved = Fonso başka bir bilgisayara taşındı.
    .help = Bu otomasyonu o bilgisayarda yönetin.
agent_moving = Fonso başka bir bilgisayara taşınıyor.
    .help = Taşınma bitince yeniden deneyin.
agent_retired = Bu otomasyona gereken Fonso emekli edilmiş.
approval_declined = Bu otomasyonu çalıştırma isteğini reddettiniz.
    .help = Fikriniz değiştiyse Fonso ile konuşup yeni bir sürüm yüklemesini isteyin.
approval_expired = Onay isteği cevaplanmadan sona erdi.
    .help = Yeni bir istek almak için Fonso ile konuşup otomasyonu yeniden yüklemesini isteyin.
bus_unreachable = { $duration ->
        [missing] { -automations } olay alamıyor.
       *[other] { -automations } olay alamıyor. Geçen süre: { $duration }.
    }
event_reader_retrying = { -automations } yeniden olay almaya çalışıyor. Bazı otomasyonlar geç başlayabilir.
flow_change_unknown = { -automations } değişikliğin yapılıp yapılmadığını doğrulayamadı.
    .help = Yeniden denemeden önce otomasyona bakın.
flow_needs_reconcile = Bu otomasyonun bir adımının tamamlanıp tamamlanmadığı bilinmiyor.
    .help = Adımı tekrarlamadan önce isteğe bakın.
flow_not_found = Bu otomasyon bulunamadı.
flow_read_failed = { -automations } istenen bilgileri okuyamadı.
flow_removed = Bu otomasyon kaldırıldı.
key_not_granted = Bu otomasyona, gereken bir anahtarı kullanma izni verilmedi.
    .help = Anahtarı ekleyin, sonra Fonso ile konuşup otomasyonun yeni bir sürümünü yüklemesini isteyin.
managed_copy = Bu otomasyonu otomasyon listesinden kaldıramazsınız.
module_not_running = { $computer ->
        [here] { $module } bu bilgisayarda çalışmıyor.
       *[other] { $module }, { $computer } bilgisayarında çalışmıyor.
    }
    .help = { $computer ->
        [here] Burada yüklü olup olmadığına bakın.
       *[other] { $computer } bilgisayarında yüklü olup olmadığına bakın.
    }
move_check_pending = Bu otomasyonun yeni bilgisayardaki kontrolü tamamlanamadı.
    .help = Kontrol yeniden denenecek.
move_install_failed = Bu otomasyon yeni bilgisayara yüklenemedi.
    .help = { -automations } bir saat içinde yeniden deneyecek.
move_not_checked = Bu otomasyon yeni bilgisayarda henüz kontrol edilmedi.
move_package_missing = { $computer ->
        [here] Bu otomasyona gereken paketin onaylanmış bir sürümü bu bilgisayarda yok.
       *[other] Bu otomasyona gereken paketin onaylanmış bir sürümü { $computer } bilgisayarında yok.
    }
    .help = { $computer ->
        [here] Paketi bu bilgisayara yükleyin.
       *[other] Paketi { $computer } bilgisayarına yükleyin.
    }
move_reason_unknown = Bu otomasyonun taşındıktan sonra neden hâlâ beklediği anlaşılamadı.
move_settings_invalid = Bu otomasyonun ayarları yeni bilgisayarda çalışmıyor.
    .help = Fonso ile konuşup otomasyonu başka ayarlarla başlatmasını isteyin.
move_version_mismatch = { $computer ->
        [here] Paketin aynı sürümü bu bilgisayarda farklı talimatlar içeriyor.
       *[other] Paketin aynı sürümü { $computer } bilgisayarında farklı talimatlar içeriyor.
    }
    .help = Paketi güncelleyin.
permission_lost = Bu otomasyon, gereken izinlerden birini kaybetti.
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] Bu bilgisayar, otomasyon izinleriyle ilgili bir isteği reddetti.
           *[other] Bu bilgisayar, otomasyon izinleriyle ilgili { $count } isteği reddetti.
        }
       *[other] { $count ->
            [missing] { $computer } bilgisayarı, otomasyon izinleriyle ilgili bir isteği reddetti.
           *[other] { $computer } bilgisayarı, otomasyon izinleriyle ilgili { $count } isteği reddetti.
        }
    }
persona_off = Bu otomasyonun geldiği persona kapalı.
persona_unknown = Bu pakette o persona için otomasyon yok.
rate_paused = Bu otomasyon, sınırına tekrar tekrar ulaştığı için duraklatıldı.
restarting_after_error = { -automations } bir hatadan sonra durdu, yeniden başlatılması gerekiyor.
run_cancelled = Çalıştırma iptal edildi. Bazı adımlar tamamlanmış olabilir.
run_engine_mismatch = Otomasyonu çalıştıran program değiştiği için bu çalıştırma devam edemiyor.
run_failed = Çalıştırma başarısız oldu. Bazı adımlar tamamlanmış olabilir.
run_log_damaged = Yarım kalan çalıştırmaların kaydı bozulduğu için { -automations } başlatılamıyor.
start_failed = { -automations } başlatılamadı.
starting = { -automations } başlatılıyor.
stopping = { -automations } kapanıyor.
waiting_for_card = Bu otomasyon onayınızı bekliyor.
    .help = Onay isteğine bakın.
waiting_for_key = Bu otomasyona gereken bir anahtar henüz onaylanmadı.
worker_missing = Otomasyonlarınızı çalıştıran program bulunamıyor.
    .help = Programı yeniden yükleyin.
worker_start_failed = Otomasyonlarınızı çalıştıran program başlatılamadı.
