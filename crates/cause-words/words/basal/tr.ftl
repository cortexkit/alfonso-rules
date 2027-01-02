agent_archived = Bu otomasyonun sahibi olan Fonso arşivlenmiş.
    .help = Otomasyonlarını değiştirmeden önce Fonso arşivden çıkarılmalı.
agent_moved = Fonso başka bir bilgisayara taşındı.
    .help = Bu otomasyonu o bilgisayarda yönetin.
agent_moving = Fonso başka bir bilgisayara taşınıyor.
    .help = Taşınma sırasında yeni çalıştırma başlamaz. Sonrasında bazı otomasyonlar için onayınız gerekebilir.
agent_rests = { $computer ->
        [here] Bu bilgisayar hesabınızdan kaldırıldı. Bu yüzden bu Fonso şimdilik burada çalışmıyor.
        [unnamed] O bilgisayar hesabınızdan kaldırıldı. Bu yüzden bu Fonso şimdilik orada çalışmıyor.
       *[other] { $computer } hesabınızdan kaldırıldı. Bu yüzden bu Fonso şimdilik orada çalışmıyor.
    }
    .help = Orada yeniden çalışmasına izin verdiğinizde otomasyonları kendiliğinden devam eder.
agent_rests_other = { $computer ->
        [here] Bu Fonso şimdilik bu bilgisayarda çalışmıyor.
        [unnamed] Bu Fonso şimdilik o bilgisayarda çalışmıyor.
       *[other] Bu Fonso şimdilik { $computer } bilgisayarında çalışmıyor.
    }
agent_retired = Bu otomasyona gereken Fonso emekli edilmiş.
    .help = Bir Fonso ile konuşup otomasyonu emekli Fonso olmadan kurmasını isteyin.
approval_declined = Bu otomasyonu çalıştırma isteğini reddettiniz.
    .help = Fikriniz değiştiyse Fonso ile konuşup yeni bir sürüm yüklemesini isteyin.
approval_expired = Onay isteği cevaplanmadan sona erdi.
    .help = Yeni bir istek almak için Fonso ile konuşup otomasyonu yeniden yüklemesini isteyin.
bus_unreachable = { $duration ->
        [missing] { -automations } olay alamıyor.
       *[other] { -automations } olay alamıyor. Geçen süre: { $duration }.
    }
    .help = Denemeye devam ediyor. Bazı olaylar geç gelebilir veya artık işe yaramayacak kadar eski olabilir.
computer_replaced = Bu bilgisayarın yerini başka bir bilgisayar aldığı için bu otomasyon duraklatıldı.
event_reader_retrying = { -automations } yeniden olay almaya çalışıyor. Bazı otomasyonlar geç başlayabilir.
    .help = Bazı olaylar geldiğinde artık işe yaramayacak kadar eski olabilir.
flow_change_unknown = { -automations } değişikliğin yapılıp yapılmadığını doğrulayamadı.
    .help = Yeniden denemeden önce otomasyona bakın.
flow_needs_reconcile = Bu otomasyonun bir adımının tamamlanıp tamamlanmadığı bilinmiyor.
    .help = Adımı tekrarlamadan önce ne yaptığına bakın.
flow_not_found = Bu otomasyon bulunamadı.
    .help = Listeyi yenileyin.
flow_read_failed = { -automations } istenen bilgileri okuyamadı.
    .help = Biraz sonra yeniden deneyin.
flow_removed = Bu otomasyon kaldırıldı.
key_not_granted = Bu otomasyona, gereken bir anahtarı kullanma izni verilmedi.
    .help = Anahtarı ekleyin, sonra Fonso ile konuşup otomasyonun yeni bir sürümünü yüklemesini isteyin.
managed_copy = Bu otomasyonu otomasyon listesinden kaldıramazsınız.
    .help = Onu kurulduğu yerde değiştirin.
module_not_running = { $computer ->
        [here] { $module } bu bilgisayarda çalışmıyor.
        [unnamed] { $module } o bilgisayarda çalışmıyor.
       *[other] { $module }, { $computer } bilgisayarında çalışmıyor.
    }
    .help = { $computer ->
        [here] Burada yüklü olup olmadığına bakın.
        [unnamed] O bilgisayarda yüklü olup olmadığına bakın.
       *[other] { $computer } bilgisayarında yüklü olup olmadığına bakın.
    }
move_check_pending = Bu otomasyonun yeni bilgisayardaki kontrolü tamamlanamadı.
    .help = Kontrol yeniden denenecek.
move_install_failed = Bu otomasyon yeni bilgisayara yüklenemedi.
    .help = { -automations } bir saat içinde yeniden deneyecek.
move_not_checked = Bu otomasyon yeni bilgisayarda henüz kontrol edilmedi.
move_package_missing = { $computer ->
        [here] Bu otomasyona gereken paketin onaylanmış bir sürümü bu bilgisayarda yok.
        [unnamed] Bu otomasyona gereken paketin onaylanmış bir sürümü o bilgisayarda yok.
       *[other] Bu otomasyona gereken paketin onaylanmış bir sürümü { $computer } bilgisayarında yok.
    }
    .help = { $computer ->
        [here] Paketi bu bilgisayara yükleyin.
        [unnamed] Paketi o bilgisayara yükleyin.
       *[other] Paketi { $computer } bilgisayarına yükleyin.
    }
move_reason_unknown = Bu otomasyonun taşındıktan sonra neden hâlâ beklediği anlaşılamadı.
    .help = Biraz sonra yeniden deneyin.
move_settings_invalid = Bu otomasyonun ayarları yeni bilgisayarda çalışmıyor.
    .help = Fonso ile konuşup otomasyonu başka ayarlarla başlatmasını isteyin.
move_version_mismatch = { $computer ->
        [here] Paketin aynı sürümü bu bilgisayarda farklı talimatlar içeriyor.
        [unnamed] Paketin aynı sürümü o bilgisayarda farklı talimatlar içeriyor.
       *[other] Paketin aynı sürümü { $computer } bilgisayarında farklı talimatlar içeriyor.
    }
    .help = Paketi güncelleyin.
permission_lost = Bu otomasyon, gereken izinlerden birini kaybetti.
    .help = İzinlerini kontrol edin. İzinleri geri verdiğiniz hâlde duraklatılmış kalırsa “Devam et” düğmesini seçin.
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] Bu bilgisayar, otomasyon izinleriyle ilgili bir isteği reddetti.
           *[other] Bu bilgisayar, otomasyon izinleriyle ilgili { $count } isteği reddetti.
        }
        [unnamed] { $count ->
            [missing] Bir bilgisayar, otomasyon izinleriyle ilgili bir isteği reddetti.
           *[other] Bir bilgisayar, otomasyon izinleriyle ilgili { $count } isteği reddetti.
        }
       *[other] { $count ->
            [missing] { $computer } bilgisayarı, otomasyon izinleriyle ilgili bir isteği reddetti.
           *[other] { $computer } bilgisayarı, otomasyon izinleriyle ilgili { $count } isteği reddetti.
        }
    }
    .help = Bu izinlere ihtiyaç duyan otomasyonlar çalışmayabilir.
persona_off = Bu otomasyonun geldiği persona kapalı.
    .help = Personayı yeniden açın.
persona_unknown = Bu pakette o persona için otomasyon yok.
    .help = Listeyi yenileyin.
rate_paused = Bu otomasyon, sınırına tekrar tekrar ulaştığı için duraklatıldı.
    .help = Siz yeniden açana kadar duraklatılmış kalır.
restarting_after_error = { -automations } bir hatadan sonra durdu, yeniden başlatılması gerekiyor.
    .help = CortexKit onu yeniden başlatmayı deneyecek. Sorun sürerse CortexKit kendini denetlesin.
restore_automations_paused = { $count ->
        [one] Geri yüklemeden sonra bir otomasyon duraklatılmış durumda. Böylece önce ona bakabilirsiniz.
       *[other] Geri yüklemeden sonra { $count } otomasyon duraklatılmış durumda. Böylece önce onlara bakabilirsiniz.
    }
    .help = { $count ->
        [one] Siz yeniden açana kadar duraklatılmış kalır.
       *[other] Siz yeniden açana kadar duraklatılmış kalırlar.
    }
restore_reminders_due = { $count ->
        [one] Geri yüklemeden önce bir hatırlatmanın zamanı gelmişti, ama size hiç ulaşmamış olabilir.
       *[other] Geri yüklemeden önce { $count } hatırlatmanın zamanı gelmişti, ama size hiç ulaşmamış olabilirler.
    }
    .help = { $count ->
        [one] Onu yeniden istemeden önce size ulaşıp ulaşmadığına bakın.
       *[other] Birini yeniden istemeden önce hangilerinin size ulaştığına bakın.
    }
restore_reminders_unfinished = { $count ->
        [one] Yedeğe göre bir hatırlatma başlamış, ama tamamlanıp tamamlanmadığı belli değil. Size hiç ulaşmamış olabilir.
       *[other] Yedeğe göre { $count } hatırlatma başlamış, ama tamamlanıp tamamlanmadıkları belli değil. Size hiç ulaşmamış olabilirler.
    }
    .help = { $count ->
        [one] Onu yeniden istemeden önce size ulaşıp ulaşmadığına bakın.
       *[other] Birini yeniden istemeden önce hangilerinin size ulaştığına bakın.
    }
restore_changed = Son baktığınızdan beri bir değişiklik oldu. Tekrar kontrol edin.
restore_folder_needed = Geri yüklenen bilgisayarda proje klasörünü yeniden seçin.
restore_not_verified = Geri yüklenen bilgisayar bu otomasyonu doğrulayamadı.
restore_package_unconfirmed = Geri yüklenen bilgisayar aynı pakete sahip olduğunu doğrulayamadı.
restore_permission_needed = Bu otomasyon için geri yüklenen bilgisayarda izin gerekiyor.
restore_reminder_missed = Bu hatırlatma kontrol edilecekler listesinde. Tekrar çalışmayacak.
restore_time_ended = Bu otomasyonun bitiş tarihi geçti.
restore_undo_pending = Geri alma işlemi tamamlanmadı.
    .help = Aynı geri yüklemeyi bir kez daha geri alın.
restore_home_unconfirmed = { -automations } bu Fonsonun verilerinin ve sohbetlerinin bu bilgisayarda tutulduğunu doğrulayamıyor. Bu yüzden otomasyon kapalı kalıyor.
restore_kind_stays_off = Bu türdeki otomasyonlar, başka bir bilgisayara geri yüklendikten sonra kapalı kalır.
    .help = Burada çalışması gerekiyorsa devam ettirin.
restore_schedule_unreadable = Bu otomasyonun kayıtlı zamanlaması okunamıyor. Bu yüzden otomasyon kapalı kalıyor.
    .help = Otomasyonu kaldırıp yeniden kurun.
restore_waits_for_package = { $computer ->
        [here] Bu otomasyonun paketi bu bilgisayara yüklenip onaylandığında otomasyon kendiliğinden devam eder.
        [unnamed] Bu otomasyonun paketi o bilgisayara yüklenip onaylandığında otomasyon kendiliğinden devam eder.
       *[other] Bu otomasyonun paketi { $computer } bilgisayarına yüklenip onaylandığında otomasyon kendiliğinden devam eder.
    }
restore_package_approval_required = Otomasyonu devam ettirebilmek için paketin bu sürümünü bu bilgisayarda yeniden onaylamanız gerekiyor.
restore_review_not_ready = İncelenecek otomasyonların listesi henüz hazır değil.
    .help = Biraz sonra yeniden deneyin.
returned_without_data = Bu Fonso başka bir bilgisayardaydı. Geri döndüğünde oradaki güncel verileri yanında getirmedi. Bu otomasyon orada çalışmış olabilir.
    .help = Burada çalışması gerekiyorsa devam ettirin.
restore_stage_failed = Yedekten alınan kopya hazırlanamadı. Önceden var olan hiçbir şey değişmedi.
    .help = Diskin çalıştığından ve boş yeri olduğundan emin olun, sonra yeniden deneyin.
restore_swap_failed = { -automations } geri yüklenen verilerin taşınmasını tamamlayamadı.
    .help = Geri yüklemeyi geri alın. Gerekirse geri alma işlemini tekrarlayabilirsiniz.
run_cancelled = Çalıştırma iptal edildi. Bazı adımlar tamamlanmış olabilir.
run_engine_mismatch = Otomasyonu çalıştıran program değiştiği için bu çalıştırma devam edemiyor.
run_failed = Çalıştırma başarısız oldu. Bazı adımlar tamamlanmış olabilir.
run_log_damaged = Yarım kalan çalıştırmaların kaydı bozulduğu için { -automations } başlatılamıyor.
    .help = CortexKit kendini denetlesin. Kurtarmak için ne yapabileceğinizi size söyler.
start_failed = { -automations } başlatılamadı.
    .help = CortexKit onu yeniden başlatmayı deneyecek. Sorun sürerse CortexKit kendini denetlesin.
starting = { -automations } başlatılıyor.
stopping = { -automations } kapanıyor.
template_copies_allowed = Fonsolar artık bu otomasyonun kopyalarını kendileri başlatabilir.
template_copies_in_all = Toplamda en fazla { $after } kopya çalışabilir. Önceki sınır: { $before }.
template_copies_no_total_limit = Toplam kopya sayısında artık sınır yok. Önceki sınır: { $before }.
template_copies_per_fonso = Bir Fonsonun bu otomasyondan en fazla { $after } kopyası olabilir. Önceki sınır: { $before }.
template_due_date_not_shown = Bu otomasyonu bekleyen pano maddelerinde artık otomasyonun planlanan çalışma zamanı bitiş tarihi olarak gösterilmez.
template_due_date_shown = Bu otomasyonu bekleyen pano maddelerinde artık otomasyonun planlanan çalışma zamanı bitiş tarihi olarak gösterilir.
template_no_longer_copied = Bu otomasyon artık Fonsoların kendi başlattığı kopyalar hâlinde çalışmaz.
template_rule_changed = Şablonun bir kuralı değişti ve eskisinden fazlasına izin veriyor olabilir.
template_setting_wider = “{ $setting }” ayarı artık eskisinden fazlasına izin veriyor.
waiting_for_card = Bu otomasyon onayınızı bekliyor.
    .help = Onay isteğine bakın.
waiting_for_key = Bu otomasyona gereken bir anahtar henüz onaylanmadı.
    .help = Anahtarı eklemeniz gerekip gerekmediğine bakın.
worker_missing = Otomasyonlarınızı çalıştıran program bulunamıyor.
    .help = Programı yeniden yükleyin.
worker_needs_native_program = { -automations } çalışamıyor, çünkü Arm işlemcili bir bilgisayarda CortexKit yazılımının x64 sürümü yüklü.
    .help = O bilgisayara CortexKit yazılımının Arm64 sürümünü yükleyin.
worker_start_failed = Otomasyonlarınızı çalıştıran program başlatılamadı.
    .help = CortexKit onu yeniden başlatmayı deneyecek. Sorun sürerse CortexKit kendini denetlesin.
automation_skipped_by_undo = Bu otomasyonun zamanı, geri yüklenen veriler kullanılırken geldi. Zaten çalışmış olabilir, bu yüzden yeniden çalıştırılmadı.
reminder_skipped_by_undo = Bu hatırlatmanın zamanı, geri yüklenen veriler kullanılırken geldi. Zaten gönderilmiş olabilir, bu yüzden yeniden gönderilmedi.
reminder_missed_by_restore = Bu hatırlatmanın gönderim zamanı, geri yüklenen otomasyonlar daha çalışmaya başlayamadan geldi. Daha önce gönderilmiş olabileceği için yeniden gönderilmedi.
