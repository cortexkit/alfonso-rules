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
store_damaged = { $computer ->
        [here] Bu bilgisayardaki harcama kayıtları bozulmuş.
        [unnamed] O bilgisayardaki harcama kayıtları bozulmuş.
       *[other] { $computer } bilgisayarındaki harcama kayıtları bozulmuş.
    }
    .help = { -spending-tracker } bölümünü durdurun, “{ $folder }” klasörünü başka bir yere taşıyın ve geri yüklemeyi yeniden başlatın. Eski klasör olduğu gibi kalır.
unknown_time_zone = { -spending-tracker } bu saat dilimini tanımıyor.
    .help = Başka bir saat dilimi seçin.

### Phrases: the texts of the cards that ask whether money may be spent

add_with_reservation = Önceden ayrılan tutarla birlikte bu, güncel toplamı { $amount } artırır.
allow_from_total = { $total } olan toplamı en fazla { $extra } aşmasına izin ver
allow_once = Bir kez izin ver
allow_over_limit = Sınırı en fazla { $extra } aşmasına izin ver
allow_run = En fazla { $extra } ek harcamaya izin ver
allow_search = “Bir kez izin ver” bu aramayı başlatır.
already_counted = { $period ->
        [day] Bugünkü toplam, ayrılan tutarlar dahil, şimdiden { $total } oldu.
       *[month] Bu ayki toplam, ayrılan tutarlar dahil, şimdiden { $total } oldu.
    }
amount = { $amount }
approval_ceiling = { $period ->
        [day] Bu onayla bugün izin verilen en yüksek toplam
       *[month] Bu onayla bu ay izin verilen en yüksek toplam
    }
ask_once = Bir kez izin verilsin mi?
blocked_at = Sınır dolu olduğu sürece harcama engellenmiş olarak kalır.
blocked_media = Onay verilmezse medya isteği engellenmiş olarak kalır.
blocked_over = Sınırı aştığı sürece harcama engellenmiş olarak kalır.
blocked_request = Onay verilmezse istek engellenmiş olarak kalır.
blocked_step = Onay verilmezse adım engellenmiş olarak kalır.
cost = Maliyet
daily_limit = Günlük sınır
deny = İzin verme
estimated_request = İsteğin tahmini maliyeti
estimated_step = Adımın tahmini maliyeti
exceeds_allowance = Bu, bir medya bütçesini aşar.
exceeds_limit = Bu, bir harcama sınırını aşar.
extra_run = Yalnızca bu çalıştırma için ek harcama
extra_step = Yalnızca bu adım için ek harcama
images = { $count } resim
limit_amount = { $period ->
        [day] { $scope ->
            [overall] Günlük sınırınız { $limit }.
            [sign_in] Bu bağlı hesabın günlük sınırı { $limit }.
            [project] Bu projenin günlük sınırı { $limit }.
           *[alfonso] Bu Fonsonun günlük sınırı { $limit }.
        }
       *[month] { $scope ->
            [overall] Aylık sınırınız { $limit }.
            [sign_in] Bu bağlı hesabın aylık sınırı { $limit }.
            [project] Bu projenin aylık sınırı { $limit }.
           *[alfonso] Bu Fonsonun aylık sınırı { $limit }.
        }
    }
limit_balance = Sınır { $limit }; hesaba katılan { $counted }; kalan { $left }
limit_remaining = { $period ->
        [day] { $scope ->
            [overall] { $limit } olan günlük sınırınızdan, ayrılan tutarlar düşüldükten sonra { $left } kalıyor.
            [sign_in] Bu bağlı hesabın { $limit } olan günlük sınırından, ayrılan tutarlar düşüldükten sonra { $left } kalıyor.
            [project] Bu projenin { $limit } olan günlük sınırından, ayrılan tutarlar düşüldükten sonra { $left } kalıyor.
           *[alfonso] Bu Fonsonun { $limit } olan günlük sınırından, ayrılan tutarlar düşüldükten sonra { $left } kalıyor.
        }
       *[month] { $scope ->
            [overall] { $limit } olan aylık sınırınızdan, ayrılan tutarlar düşüldükten sonra { $left } kalıyor.
            [sign_in] Bu bağlı hesabın { $limit } olan aylık sınırından, ayrılan tutarlar düşüldükten sonra { $left } kalıyor.
            [project] Bu projenin { $limit } olan aylık sınırından, ayrılan tutarlar düşüldükten sonra { $left } kalıyor.
           *[alfonso] Bu Fonsonun { $limit } olan aylık sınırından, ayrılan tutarlar düşüldükten sonra { $left } kalıyor.
        }
    }
limit_used = { $period ->
        [day] { $scope ->
            [overall] { $limit } olan günlük sınırınız doldu.
            [sign_in] Bu bağlı hesabın { $limit } olan günlük sınırı doldu.
            [project] Bu projenin { $limit } olan günlük sınırı doldu.
           *[alfonso] Bu Fonsonun { $limit } olan günlük sınırı doldu.
        }
       *[month] { $scope ->
            [overall] { $limit } olan aylık sınırınız doldu.
            [sign_in] Bu bağlı hesabın { $limit } olan aylık sınırı doldu.
            [project] Bu projenin { $limit } olan aylık sınırı doldu.
           *[alfonso] Bu Fonsonun { $limit } olan aylık sınırı doldu.
        }
    }
make_for = “{ $output }” { $amount } karşılığında oluşturulsun mu?
make_images = { $count } resim oluşturulsun mu?
make_music = { $count } müzik parçası oluşturulsun mu?
make_output = “{ $output }” oluşturulsun mu?
make_speech = Metin seslendirilsin mi?
make_transcript = Kayıtta söylenenler yazıya dökülsün mü?
make_videos = { $count } video oluşturulsun mu?
media_allowance = { $kind ->
        [media] { $media_scope ->
            [overall] Genel medya bütçesi
            [project] Projenin medya bütçesi
            [alfonso] Fonsonun medya bütçesi
           *[workspace] Çalışma alanının medya bütçesi
        }
        [image] { $media_scope ->
            [overall] Genel resim bütçesi
            [project] Projenin resim bütçesi
            [alfonso] Fonsonun resim bütçesi
           *[workspace] Çalışma alanının resim bütçesi
        }
        [video] { $media_scope ->
            [overall] Genel video bütçesi
            [project] Projenin video bütçesi
            [alfonso] Fonsonun video bütçesi
           *[workspace] Çalışma alanının video bütçesi
        }
        [speech] { $media_scope ->
            [overall] Genel seslendirme bütçesi
            [project] Projenin seslendirme bütçesi
            [alfonso] Fonsonun seslendirme bütçesi
           *[workspace] Çalışma alanının seslendirme bütçesi
        }
        [transcription] { $media_scope ->
            [overall] Genel yazıya dökme bütçesi
            [project] Projenin yazıya dökme bütçesi
            [alfonso] Fonsonun yazıya dökme bütçesi
           *[workspace] Çalışma alanının yazıya dökme bütçesi
        }
       *[music] { $media_scope ->
            [overall] Genel müzik bütçesi
            [project] Projenin müzik bütçesi
            [alfonso] Fonsonun müzik bütçesi
           *[workspace] Çalışma alanının müzik bütçesi
        }
    }
media_balance = Sınır { $limit }; kalan { $left }
media_cost = Tahmini { $estimate }; bunun için { $reserve } ayrılacak
media_length = { $duration }
media_limit = { $period ->
        [day] { $scope ->
            [overall] Genel günlük sınır
            [sign_in] Bağlı hesabın günlük sınırı
            [project] Projenin günlük sınırı
           *[alfonso] Fonsonun günlük sınırı
        }
       *[month] { $scope ->
            [overall] Genel aylık sınır
            [sign_in] Bağlı hesabın aylık sınırı
            [project] Projenin aylık sınırı
           *[alfonso] Fonsonun aylık sınırı
        }
    }
media_reservation = Tahmini maliyet: { $estimate }. Bunun için { $reserve } ayrılacak.
media_size = { $width } × { $height }
media_title = Medya harcamasına izin verilsin mi?
model = Model
monthly_limit = Aylık sınır
music_pieces = { $count } müzik parçası
need_approval = Onay neden gerekiyor
no_allowance = Medya bütçesi belirlenmemiş.
not_known = Bilinmiyor
other_limit = { $period ->
        [day] { $scope ->
            [overall] Genel günlük sınır
            [sign_in] Bağlı hesabın günlük sınırı
            [project] Projenin günlük sınırı
           *[alfonso] Fonsonun günlük sınırı
        }
       *[month] { $scope ->
            [overall] Genel aylık sınır
            [sign_in] Bağlı hesabın aylık sınırı
            [project] Projenin aylık sınırı
           *[alfonso] Fonsonun aylık sınırı
        }
    }
output = Oluşturulacak içerik
paid_month = Bu ay ödenen
paid_today = Bugün ödenen
pending_price = Tahmini, kesin fiyatı bekleniyor
price = Fiyat
price_unknown = Bu isteğin fiyatı bilinmiyor.
provider = Sağlayıcı
request_cost = Bu isteğin maliyeti { $amount } olabilir.
request_title = Bu istek bir harcama sınırını aşabilsin mi?
reserved = Ayrılan tutar
restored_reservation = Bu iş için önceden ayrılan tutar da hesaba katıldığında güncel toplam { $amount } artar.
resume_search = Fonso artık beklemiyorsa arama, Fonso ona geri döndüğünde yapılır.
rule_asks = Bir medya kuralı onay gerektiriyor.
run_above_limit = { $period ->
        [day] Bu çalıştırma bugün sınırı en fazla { $extra } aşabilsin mi?
       *[month] Bu çalıştırma bu ay sınırı en fazla { $extra } aşabilsin mi?
    }
run_above_total = { $period ->
        [day] Bu çalıştırma bugün { $total } olan güncel toplamı en fazla { $extra } aşabilsin mi?
       *[month] Bu çalıştırma bu ay { $total } olan güncel toplamı en fazla { $extra } aşabilsin mi?
    }
run_from_total = Bu çalıştırma, { $total } olan toplamı en fazla { $extra } aşabilsin mi?
run_over_limit = Bu çalıştırma, sınırı en fazla { $extra } aşabilsin mi?
run_title = Bu çalıştırma için en fazla { $extra } ek harcamaya izin verilsin mi?
search_resume = Aksi hâlde o programın aynı aramaya geri dönmesi gerekir.
search_waiting = Aramayı isteyen program hâlâ bekliyorsa “Bir kez izin ver” bu aramayı başlatır.
speech_clips = { $count } seslendirme
spending_limit = Harcama sınırı
spoken_characters = { $count } karakterlik metin
step_above_limit = { $period ->
        [day] Bugün sınırı { $extra } aşacak olsa da yalnızca bu adıma izin verilsin mi?
       *[month] Bu ay sınırı { $extra } aşacak olsa da yalnızca bu adıma izin verilsin mi?
    }
step_above_total = { $period ->
        [day] Bugün { $total } olan güncel toplamı { $extra } aşacak olsa da yalnızca bu adıma izin verilsin mi?
       *[month] Bu ay { $total } olan güncel toplamı { $extra } aşacak olsa da yalnızca bu adıma izin verilsin mi?
    }
step_cost = Sonraki adımın maliyeti { $amount } olabilir.
step_from_total = Bu adım, { $total } olan toplamı en fazla { $extra } aşabilsin mi?
step_over_limit = Bu adım, sınırı en fazla { $extra } aşabilsin mi?
step_title = Bu adım için { $extra } ek harcamaya izin verilsin mi?
tracker = { -spending-tracker }
transcripts = { $count } yazılı döküm
videos = { $count } video
