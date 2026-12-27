approvals_unavailable = { -approvals } kullanılamıyor, bu yüzden onay gerektiren ücretli işler başlayamıyor.
    .help = Biraz sonra yeniden deneyin.
breakdown_unavailable = Bu kategori bu raporda kullanılamıyor.
    .help = Başka bir kategori seçin.
breakdowns_incompatible = Bu kategoriler aynı raporda birlikte kullanılamıyor.
    .help = Başka bir kategori birleşimi seçin.
call_not_found = Bu istek { -spending-tracker } kayıtlarında bulunamadı.
combined_read_unavailable = { -spending-tracker } tüm bilgisayarlarınızın verilerini bir araya getiremedi.
    .help = Tek bir bilgisayar seçin veya daha sonra yeniden deneyin.
filter_empty = Filtrelerden birinde hiçbir değer seçili değil.
    .help = Bir değer seçin veya filtreyi kaldırın.
freshness_unknown = { -spending-tracker }, kayıtlarının ne kadar güncel olduğunu kontrol edemedi.
    .help = Sorun sürerse CortexKit kendini denetlesin.
history_not_supported = { -spending-tracker } bölümünün bu sürümü o programın önbellek geçmişini gösteremiyor.
hour_offset_unsupported = Saatlik veriler yalnızca UTC ile aradaki fark tüm dönem boyunca tam saat olduğunda gösterilebiliyor.
    .help = Günlük verileri seçin veya UTC kullanın.
invalid_date_range = Raporun başlangıç tarihi bitiş tarihinden önce olmalı.
limits_not_updated = { -spending-tracker } toplamları güncelleyemedi. Harcamalar bir sınırı aşabilir.
limits_use_utc = { $computer ->
        [here] Bu bilgisayarın saat dilimi bilinmiyor. Günlük ve aylık harcama sınırları UTC saatiyle gece yarısı yeniden başlıyor.
        [unnamed] Bir bilgisayarın saat dilimi bilinmiyor. Günlük ve aylık harcama sınırları orada UTC saatiyle gece yarısı yeniden başlıyor.
       *[other] { $computer } bilgisayarının saat dilimi bilinmiyor. Günlük ve aylık harcama sınırları orada UTC saatiyle gece yarısı yeniden başlıyor.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın saat dilimini kontrol edin.
        [unnamed] O bilgisayarın saat dilimini kontrol edin.
       *[other] { $computer } bilgisayarının saat dilimini kontrol edin.
    }
period_too_long = Seçilen dönem bu rapor için çok uzun.
    .help = Daha kısa bir dönem seçin.
recording_failed = { $program ->
        [missing] { $module ->
            [missing] { -spending-tracker } yeni istekleri kaydederken sorun yaşadı.
           *[other] { -spending-tracker }, { $module } bölümünden gelen yeni istekleri kaydederken sorun yaşadı.
        }
       *[other] { $module ->
            [missing] { -spending-tracker }, { $program } programından gelen yeni istekleri kaydederken sorun yaşadı.
           *[other] { -spending-tracker }, { $module } içindeki { $program } programından gelen yeni istekleri kaydederken sorun yaşadı.
        }
    }
    .help = Ayrıntıları görmek için { -spending-tracker } bölümünün durumuna bakın.
records_late = { $program ->
        [missing] { $module ->
            [missing] { -spending-tracker } bir süredir yeni veri almadı. Denemeye devam ediyor.
           *[other] { -spending-tracker }, { $module } bölümünden bir süredir yeni veri almadı. Denemeye devam ediyor.
        }
       *[other] { $module ->
            [missing] { -spending-tracker }, { $program } programından bir süredir yeni veri almadı. Denemeye devam ediyor.
           *[other] { -spending-tracker }, { $module } içindeki { $program } programından bir süredir yeni veri almadı. Denemeye devam ediyor.
        }
    }
records_skipped = { $program ->
        [missing] { $module ->
            [missing] { -spending-tracker } bazı yeni kayıtları okuyamadı. Harcamalar eksik olabilir.
           *[other] { -spending-tracker }, { $module } bölümünden gelen bazı yeni kayıtları okuyamadı. Harcamalar eksik olabilir.
        }
       *[other] { $module ->
            [missing] { -spending-tracker }, { $program } programından gelen bazı yeni kayıtları okuyamadı. Harcamalar eksik olabilir.
           *[other] { -spending-tracker }, { $module } içindeki { $program } programından gelen bazı yeni kayıtları okuyamadı. Harcamalar eksik olabilir.
        }
    }
    .help = CortexKit güncellemesi olup olmadığına bakın.
reply_too_large = Sonuç tek bir yanıtta gönderilemeyecek kadar büyük.
    .help = Tek seferde daha az veri isteyin.
run_not_found = Bu çalıştırma bulunamadı.
    .help = Çalıştığı bilgisayar artık listede olmayabilir.
settings_not_applied = { -spending-tracker } yeni ayarları uygulayamadı. Önceki ayarlar geçerli kalıyor.
    .help = Harcama ayarlarınızı kontrol edin.
shared_totals_unavailable = { $computer ->
        [here] Bu bilgisayar, harcama toplamlarını diğer bilgisayarlarınızla paylaşamadı. Harcama sınırı olan yeni ücretli işlere izin vermeyecek.
        [unnamed] Bir bilgisayar, harcama toplamlarını diğer bilgisayarlarınızla paylaşamadı. Harcama sınırı olan yeni ücretli işlere izin vermeyecek.
       *[other] { $computer } bilgisayarı, harcama toplamlarını diğer bilgisayarlarınızla paylaşamadı. Harcama sınırı olan yeni ücretli işlere izin vermeyecek.
    }
    .help = Ana bilgisayarla bağlantıyı kontrol edin. Sınırı olan ücretli işler, harcama toplamları güncel olduğunda yeniden yapılabilir.
shared_totals_unreadable = { $computer ->
        [here] Bu bilgisayar, başka bir bilgisayarın harcama toplamlarını okuyamadı. Harcama sınırı olan yeni ücretli işlere izin vermeyecek.
        [unnamed] Bir bilgisayar, başka bir bilgisayarın harcama toplamlarını okuyamadı. Harcama sınırı olan yeni ücretli işlere izin vermeyecek.
       *[other] { $computer } bilgisayarı, başka bir bilgisayarın harcama toplamlarını okuyamadı. Harcama sınırı olan yeni ücretli işlere izin vermeyecek.
    }
    .help = Tüm bilgisayarlarınızda CortexKit güncellemesi olup olmadığına bakın.
spending_history_here = { $computer ->
        [here] Bu bilgisayarda zaten harcama kayıtları var. Bunlar korundu, yedektekiler eklenmedi.
        [unnamed] O bilgisayarda zaten harcama kayıtları var. Bunlar korundu, yedektekiler eklenmedi.
       *[other] { $computer } bilgisayarında zaten harcama kayıtları var. Bunlar korundu, yedektekiler eklenmedi.
    }
    .help = Yedektekileri, henüz harcama kaydı olmayan bir bilgisayara geri yükleyin.
step_position_expired = Kayıtlı konum artık canlı geçmişte yok.
    .help = Adımları yeniden yükleyin.
unknown_time_zone = { -spending-tracker } bu saat dilimini tanımıyor.
    .help = Başka bir saat dilimi seçin.
