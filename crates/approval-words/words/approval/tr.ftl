act_decline = Reddet
approval_access_added = Erişim eklendi
approval_allowed = İzin verildi
approval_already = Zaten cevaplandı: “{ $choice }”
approval_always_allowed = Her zaman için izin verildi
approval_asked_on = { $home ->
    [unnamed] Bilgisayarda soruldu
   *[other] { $home } bilgisayarında soruldu
}
approval_away = { $home ->
    [unnamed] Bilgisayar yeniden yanıt verir vermez bu onay isteği açılır.
   *[other] { $home } yeniden yanıt verir vermez bu onay isteği açılır.
}
approval_by_fonso = Bir Fonso cevapladı: “{ $choice }”
approval_continue = Hemen devam edebilmesi için { COUNTDOWN($until) } içinde cevaplayın
approval_declined = Reddedildi
approval_elsewhere = Bunu başka bir cihazda cevaplayın.
approval_end_unknown = İstek hâlâ açık. { WORDS($device, -this-device-first) } isteğin ne zamana kadar açık kalacağını bilmiyor.
approval_everywhere = Tüm bilgisayarlarda
approval_expired = Süresi doldu
approval_expired_unanswered = Cevaplanmadan süresi doldu
approval_expires_in = Süresi { COUNTDOWN($until) } sonra doluyor
approval_filed_by = Gönderen: { $part }
approval_fonso_allowed = Bir Fonso izin verdi
approval_fonso_decides = Buna bir Fonso karar verecek. Sizin bir şey yapmanız gerekmiyor.
approval_fonso_declined = Bir Fonso reddetti
approval_gone = Bu onay isteği bulunamıyor
approval_gone_from = { $home ->
    [unnamed] İstek artık bilgisayarda yok. Cevaplanmış, geri çekilmiş veya süresi dolmuş olabilir.
   *[other] İstek artık { $home } bilgisayarında yok. Cevaplanmış, geri çekilmiş veya süresi dolmuş olabilir.
}
approval_informs = Burada cevaplanacak bir şey yok. Ne yapmanız gerektiği aşağıdaki ayrıntılarda yazıyor.
approval_needed = Onay gerekiyor
approval_not_built = Alfonso uygulamasının bu sürümünde bu tür isteklere izin verilemiyor. Yine de reddedebilirsiniz.
approval_not_known = { $home ->
    [unnamed] Buna izin verilip verilmediği bilinmiyor. Bilgisayara bakın.
   *[other] Buna izin verilip verilmediği bilinmiyor. { $home } bilgisayarına bakın.
}
approval_on = { $home ->
    [unnamed] Bilgisayarda
   *[other] { $home } bilgisayarında
}
approval_only_no = Bu istek yalnızca reddedilebilir.
approval_open_newer = Daha yeni olanı aç
approval_open_permissions = İzinler sayfasını aç
approval_opening = Onay isteği açılıyor
approval_other_device = Başka bir cihazda cevaplandı: “{ $choice }”
approval_other_device_allowed = Başka bir cihazda izin verildi
approval_other_device_declined = Başka bir cihazda reddedildi
approval_person_stopped = Bunu siz durdurdunuz
approval_recorded = Onay kaydedildi
approval_replaced = Bu isteğin yerini daha yeni bir istek aldı
approval_sending = Cevabınız gönderiliyor…
approval_sign_in_on = { $home ->
    [unnamed] Bilgisayarda oturum açın
   *[other] { $home } bilgisayarında oturum açın
}
approval_silence = Cevaplamazsanız: “{ $choice }”
approval_trial = Denemenin sonucu
approval_unclear = Zaten cevaplandı: bu uygulamanın adını bilmediği bir seçenek
approval_unsure = Cevabınızın ulaşıp ulaşmadığı kontrol ediliyor…
approval_verifying = Siz olduğunuzu doğrulamanız bekleniyor…
approval_withdrawn = Siz cevaplamadan geri çekildi
approval_worker_title = Yardımcı ajanın görevi: “{ $text }”
approval_you_allowed = İzin verdiniz
approval_you_chose = Seçiminiz: “{ $choice }”
approval_you_declined = Reddettiniz
cant_reach = { $home ->
    [unnamed] Bilgisayara ulaşılamıyor
   *[other] { $home } bilgisayarına ulaşılamıyor
}
capabilities_title = Neler yapabilir
check_line = { $who } · “{ $choice }” · { $place }
check_line_nobody = “{ $choice }” · { $place }
check_on = { $home ->
    [unnamed] bilgisayarda
   *[other] { $home } bilgisayarında
}
check_title = Siz olduğunuzu doğrulayın
choice_always = Her zaman izin ver
choice_for_now = İzin ver
choice_then_a_tap = O andan sonra bunun gibi gündelik izinler için bir dokunuş yeter.
choice_unreadable = Alfonso uygulamasının bu sürümü bu seçeneği okuyamıyor.
comparison_rest = Geri kalan her şey { $version } sürümüyle aynı.
comparison_rest_quoted = Geri kalan her şey “{ $version }” sürümüyle aynı.
comparison_title = Neler değişti
details = Ayrıntılar
entry_added = Eklendi
entry_changed = Değişti
entry_removed = Kaldırıldı
escape_keeps_running = İzin verirseniz arka planda çalışmaya devam eder.
escape_lookalikes = Altı çizili karakterler başka karakterlere benzeyebilir. “Bir kez çalıştır” düğmesine dokunmadan önce onları kontrol edin.
escape_lookalikes_always = Altı çizili karakterler başka karakterlere benzeyebilir. “Bir kez çalıştır” düğmesine veya “Her zaman” ile başlayan düğmeye dokunmadan önce onları kontrol edin.
escape_lookalikes_only = Altı çizili karakterler başka karakterlere benzeyebilir.
escape_title = Bir komut korumalı alanın dışında çalıştırılsın mı?
escape_warning = Korumalı alanın dışında, kimlik bilgilerinize ve dosyalarınıza tam erişimle çalışır.
field_cleared = Yazdıklarınız bu ekrandan silindi, bu yüzden yeniden yazın.
field_sealed = { $home ->
    [unnamed] Yazdıklarınız { WORDS($device, -this-device-on) } şifrelenir. Onları yalnızca { WORDS($device, -the-computer-inside) } { $requester } açabilir.
   *[other] Yazdıklarınız { WORDS($device, -this-device-on) } şifrelenir. Onları yalnızca { $home } bilgisayarındaki { $requester } açabilir.
}
field_sealed_nobody = { $home ->
    [unnamed] Yazdıklarınız { WORDS($device, -this-device-on) } şifrelenir. Onları yalnızca { WORDS($device, -the-computer) } açabilir.
   *[other] Yazdıklarınız { WORDS($device, -this-device-on) } şifrelenir. Onları yalnızca { $home } açabilir.
}
field_too_long = Bu istek için çok uzun.
field_type_first = Önce metni yazın.
field_type_here = Buraya yazın
install_you_allow = Verilecek izinler
line_changed = İstek değişti. Yeniden gözden geçirin.
line_choice_gone = Siz seçim yaparken bu istek değişti. “{ $choice }” artık yok, diğer seçimleriniz duruyor.
line_choices_gone = Siz seçim yaparken bu istek değişti. { $choices } artık yok, diğer seçimleriniz duruyor.
line_choices_gone_unnamed = { $count ->
    [one] Siz seçim yaparken bu istek değişti. Seçtiklerinizden biri artık yok, diğerleri duruyor.
   *[other] Siz seçim yaparken bu istek değişti. Seçtiklerinizden { $count } tanesi artık yok, diğerleri duruyor.
}
line_confirmation_now_needed = Hiçbir şey onaylanmadı. Bu istek için artık siz olduğunuzu doğrulamanız gerekiyor.
line_key_gone = { $device ->
    [android_phone] Android bu telefonun onay anahtarını sildi. Bunun nedeni, örneğin ekran kilidinin değişmesi olabilir. Telefonu onay vermek için yeniden ayarlayın.
   *[other] { WORDS($device, -this-device-first) } onay anahtarını artık kullanamıyor. Onay vermek için yeniden ayarlayın.
}
line_no_check = { WORDS($device, -this-device-first) } siz olduğunuzu doğrulayamadı. Yeniden deneyin.
line_no_finger = { WORDS($device, -this-device-of-first) } siz olduğunuzu doğrulaması için parmak iziniz veya yüzünüz gerekiyor. Yalnızca { WORDS($device, -screen-lock) } yetmez. Parmak izinizi veya yüzünüzü { WORDS($device, -device-settings) } kaydedin.
line_no_screen_lock = { WORDS($device, -this-device-on-first) } { WORDS($device, -screen-lock) } yok, bu yüzden siz olduğunuz doğrulanamıyor. { WORDS($device, -device-settings-first) } bir { WORDS($device, -screen-lock) } ayarlayın.
line_no_sensor = { WORDS($device, -this-device-first) } siz olduğunuzu doğrulayamıyor. Bunun için parmak iziniz veya yüzünüz gerekiyor, ama cihazda ikisi için de sensör yok. Başka bir cihazda onaylayın.

line_no_sensor_delete = { WORDS($device, -this-device-first) } siz olduğunuzu doğrulayamıyor. Bunun için parmak iziniz veya yüzünüz gerekiyor, ama cihazda ikisi için de sensör yok. Silmek için başka bir cihaz kullanın.
line_not_answered = İstek cevaplanmadı. Yeniden deneyin.
line_not_offered = Bu seçenek artık sunulmuyor. Kartı yeniden açın.
line_not_sent = { $home ->
    [unnamed] Hiçbir şey gönderilmedi. Bilgisayara ulaşılamadı.
   *[other] Hiçbir şey gönderilmedi. { $home } bilgisayarına ulaşılamadı.
}
line_nothing_approved = Hiçbir şey onaylanmadı. Siz olduğunuzu doğrulama işlemi tamamlanmadı.
line_phone_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) }, o bilgisayardaki onay isteklerini cevaplayamıyor.
   *[other] { WORDS($device, -this-device-first) }, { $home } bilgisayarındaki onay isteklerini cevaplayamıyor.
}
line_replaced = Bu istek, siz kartı açtıktan sonra değişti. Yeniden bakın.
line_wrong_choices = Bu seçim gönderilemedi. Kartı kontrol edip yeniden seçin.
media_allow_once = Bir kez onayla
media_deny = Reddet
name_alone = { $text }
no_not_read_yet = { $home ->
    [unnamed] İstek bilgisayarda kontrol ediliyor…
   *[other] İstek { $home } bilgisayarında kontrol ediliyor…
}
no_too_old = { $home ->
    [unnamed] Bunu burada onaylamak için bilgisayarda CortexKit yazılımını güncelleyin.
   *[other] Bunu burada onaylamak için { $home } bilgisayarında CortexKit yazılımını güncelleyin.
}
offer_armed = İzin vermek için yeniden dokunun
offer_armed_danger = Bu çok daha geniş erişime izin vermek için yeniden dokunun
offer_armed_decline = Bunu seçmek için yeniden dokunun
offer_checks = Onaylamak için siz olduğunuzu doğrulayın
offer_danger = Tehlikeli seçenekler
offer_danger_explained = Bunlar, bu isteğin kapsamından çok daha fazlasına izin verir.
only_app_not_proven = { WORDS($device, -this-device-first) } resmî Alfonso uygulamasını çalıştırdığını kanıtlayamıyor, bu yüzden bu komutun çalışması buradan onaylanamıyor. Yine de reddedebilirsiniz.
only_hidden = Bu istekte { WORDS($device, -this-device-of) } gösteremediği karakterler var, bu yüzden isteğe buradan izin verilemiyor. Yine de reddedebilirsiniz.
only_input = Bunun için bir şey yazılması gerekiyor ve Alfonso uygulamasının bu sürümü bunu henüz yapamıyor. Yine de reddedebilirsiniz.
only_no_computer = { WORDS($device, -this-device-first) } bu isteğin hangi bilgisayarla ilgili olduğunu bilmiyor, bu yüzden isteğe buradan izin verilemiyor. Yine de reddedebilirsiniz.
only_unanswerable = Alfonso uygulamasının bu sürümü bu isteği okuyamıyor, bu yüzden istek burada cevaplanamıyor.
only_unreadable = { $asker ->
    [worker] { $fonso ->
        [unnamed] Alfonso uygulamasının bu sürümü, bir Fonsonun yardımcı ajanının ne istediğini okuyamıyor, bu yüzden isteğe burada izin verilemiyor. Yine de reddedebilirsiniz.
       *[other] Alfonso uygulamasının bu sürümü, { $fonso } için çalışan bir yardımcı ajanın ne istediğini okuyamıyor, bu yüzden isteğe burada izin verilemiyor. Yine de reddedebilirsiniz.
    }
   *[other] { $fonso ->
        [unnamed] Alfonso uygulamasının bu sürümü, bir Fonsonun ne istediğini okuyamıyor, bu yüzden isteğe burada izin verilemiyor. Yine de reddedebilirsiniz.
       *[other] Alfonso uygulamasının bu sürümü, { $fonso } adlı Fonsonun ne istediğini okuyamıyor, bu yüzden isteğe burada izin verilemiyor. Yine de reddedebilirsiniz.
    }
    [program] Alfonso uygulamasının bu sürümü, { $program } programının ne istediğini okuyamıyor, bu yüzden isteğe burada izin verilemiyor. Yine de reddedebilirsiniz.
    [quick] Alfonso uygulamasının bu sürümü, bir hızlı sohbetin ne istediğini okuyamıyor, bu yüzden isteğe burada izin verilemiyor. Yine de reddedebilirsiniz.
    [nobody] Alfonso uygulamasının bu sürümü bu isteği okuyamıyor, bu yüzden isteğe burada izin verilemiyor. Yine de reddedebilirsiniz.
}
outcome_chat_ended = Onaylandı, ama yapılmadı: Fonsonun sohbeti bundan önce sona erdi.
outcome_done = Yapıldı
outcome_newer = Onaylandı. Sonrasında ne olduğunu görmek için uygulamayı güncelleyin.
outcome_not_done = Onaylandı, ama yapılmadı.
outcome_not_recorded = Onaylandı, ama yapılmadı: bilgisayar izni kaydedemedi.
outcome_refused = Onaylandı, ama yapılmadı: tam başlayacakken reddedildi.
outcome_settings_allowed = Bilgisayar, herhangi bir şeyi değiştirmeden önce onayı kontrol eder.
outcome_target_gone = Onaylandı, ama yapılmadı: ilgili olduğu şey artık yok.
outcome_unknown = Onaylandı, sonucu bilinmiyor
outcome_vault_access_allowed = Bu erişimi artık kullanabilir.
outcome_vault_access_new_plugin = Eklenti artık oturum açabilir.
outcome_waiting = Fonsonun bu izni kullanması bekleniyor.
parts = { $first } · { $second }
pick_at_least = En az { $minimum } tane seçin
pick_between = En az { $minimum }, en fazla { $maximum } tane seçin
pick_exactly = { $count } tane seçin
pick_first_in = Önce “{ $section }” bölümünde seçim yapın.
pick_first_known = { $what ->
    [one_mailbox] Önce bir posta kutusu seçin.
    [some_mailboxes] Önce en az bir posta kutusu seçin.
    [one_calendar] Önce bir takvim seçin.
   *[some_calendars] Önce en az bir takvim seçin.
}
pick_first_one = Önce bir { $noun } seçin.
pick_first_some = Önce en az bir { $noun } seçin.
pick_more = Listede olmayan { $count } öğe daha var. Yalnızca grubun tamamına izin verirseniz kapsama girer.
pick_more_mailboxes = { $count ->
    [one] Listede olmayan 1 posta kutusu daha var. Bu kutu yalnızca hesabın tamamı için izin verirseniz dahil edilir.
   *[other] Listede olmayan { $count } posta kutusu daha var. Bu kutular yalnızca hesabın tamamı için izin verirseniz dahil edilir.
}
pick_no_new = { $thing } içine sonradan eklenenler artık dahil edilmez.
pick_no_new_mailboxes = { $account } hesabına sonradan eklenen posta kutuları artık dahil edilmez.
pick_no_new_mailboxes_nor_more = { $count ->
    [one] Bu izin artık { $account } hesabına sonradan eklenen posta kutularını da listede olmayan 1 posta kutusunu da kapsamaz.
   *[other] Bu izin artık { $account } hesabına sonradan eklenen posta kutularını da listede olmayan { $count } posta kutusunu da kapsamaz.
}
pick_no_new_nor_more = { $count ->
    [one] Bu izin artık { $thing } içine sonradan eklenenleri de listede olmayan 1 öğeyi de kapsamaz.
   *[other] Bu izin artık { $thing } içine sonradan eklenenleri de listede olmayan { $count } öğeyi de kapsamaz.
}
pick_none = Hiçbirini seçmeyin
pick_one_or_two = 1 veya 2 tane seçin
pick_stays_out = Siz işaretlemedikçe dahil edilmez
pick_too_many = Tek tek en fazla { $maximum } tane işaretlenebilir.
pick_up_to = En fazla { $maximum } tane seçin
programs_ask = Her zaman bu programların bu projede korumalı alanın dışında çalışmasına izin verilsin mi?
programs_ask_worktrees = Her zaman bu programların bu projede ve projenin diğer çalışma kopyalarında korumalı alanın dışında çalışmasına izin verilsin mi?
programs_from_now_on = Bundan böyle
programs_hidden = Bu programların veya klasörlerin dosya yollarında { WORDS($device, -this-device-of) } gösteremediği karakterler var, bu yüzden onlara buradan izin verilemiyor.
programs_not_plain = Bu programların veya klasörlerin dosya yolları doğrulanabilecek biçimde yazılmamış, bu yüzden onlara buradan izin verilemiyor.
programs_programs = Programlar
programs_project = Proje
programs_warning = Fonso bu programlarla her türlü kodu çalıştırabilir: programların seçenekleriyle veya projenin derleme dosyalarıyla. Bu kod, sizin erişebildiğiniz her şeye erişir.
programs_worktrees = Bu projenin diğer çalışma kopyalarında da
quick_project = “{ $project }” projesinde
quoted = “{ $text }”
request_also_covers = Bu istek şunları da kapsıyor

request_covers = Bu istek şunları kapsıyor

send_answer_again = Cevabı yeniden gönder
settings_expired = Bu istek cevaplanmadan sona erdi
settings_keep = Onaylı ayarları koru
settings_leave = Yeni ayarları kullanma
settings_still_wait = Değişiklikler hâlâ bekliyor, onlar için yeni bir istek gelecek.
settings_undo = { $count ->
    [one] Değişikliği geri al
   *[other] Değişiklikleri geri al
}
sign_in_button_there = Oturum açma düğmesini oradaki Alfonso uygulamasında, bu kartta bulabilirsiniz.
source_in = Kaynak kod ({ $programming_language })
text_changed = Metin değişti. Yeniden okuyun.
text_not_opened = Metin açılamadı.
text_opening = Açılıyor…
text_scroll = İzin vermek için sona kadar kaydırın
text_shown_here = { $label } · Yalnızca burada gösteriliyor
ticks_not_read = Seçtiklerinizi onaylarsanız hangi izinlerin verileceği okunamadı. Yeniden deneyin.
ticks_reading = Seçtiklerinizi onaylarsanız hangi izinlerin verileceği okunuyor…
ticks_to_the_end = Seçtiklerinizi onaylarsanız hangi izinlerin verileceğini görmek için sona kadar kaydırın.
try_again = Yeniden dene
vault_asking = { $home ->
    [unnamed] Bilgisayardaki kasaya soruluyor…
   *[other] { $home } bilgisayarındaki kasaya soruluyor…
}
vault_can_close = Bu sayfayı kapatabilirsiniz.
vault_maybe = Buna zaten izin verilmiş olabilir. Hâlâ gerekiyorsa size yeniden sorulur. İzinler sayfasına bakın.
vault_not_heard = { $asker ->
    [worker] { $fonso ->
        [unnamed] Buna izin verildi, ama bir Fonsonun yardımcı ajanının bundan henüz haberi olmayabilir. İzinler sayfasına bakın.
       *[other] Buna izin verildi, ama { $fonso } için çalışan bir yardımcı ajanın bundan henüz haberi olmayabilir. İzinler sayfasına bakın.
    }
   *[other] { $fonso ->
        [unnamed] Buna izin verildi, ama bir Fonsonun bundan henüz haberi olmayabilir. İzinler sayfasına bakın.
       *[other] Buna izin verildi, ama { $fonso } adlı Fonsonun bundan henüz haberi olmayabilir. İzinler sayfasına bakın.
    }
    [program] Buna izin verildi, ama { $program } programının bundan henüz haberi olmayabilir. İzinler sayfasına bakın.
    [quick] Buna izin verildi, ama bir hızlı sohbetin bundan henüz haberi olmayabilir. İzinler sayfasına bakın.
    [nobody] Buna izin verildi, ama Fonsonun bundan henüz haberi olmayabilir. İzinler sayfasına bakın.
}
vault_telling = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir Fonsonun yardımcı ajanına haber veriliyor…
       *[other] { $fonso } için çalışan bir yardımcı ajana haber veriliyor…
    }
   *[other] { $fonso ->
        [unnamed] Bir Fonsoya haber veriliyor…
       *[other] { $fonso } adlı Fonsoya haber veriliyor…
    }
    [program] { $program } programına haber veriliyor…
    [quick] Bir hızlı sohbete haber veriliyor…
    [nobody] Fonsoya haber veriliyor…
}
vault_unsure = { $home ->
    [unnamed] Bilgisayar buna zaten izin vermiş olabilir. Aynı cevap yeniden gönderiliyor ve yalnızca bir kez sayılıyor.
   *[other] { $home } buna zaten izin vermiş olabilir. Aynı cevap yeniden gönderiliyor ve yalnızca bir kez sayılıyor.
}
who_asks = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir yardımcı ajan onay istiyor
       *[other] { $fonso } için çalışan bir yardımcı ajan onay istiyor
    }
   *[other] { $fonso ->
        [unnamed] Bir Fonso onay istiyor
       *[other] { $fonso } onay istiyor
    }
    [program] { $program } onay istiyor
    [quick] Bir hızlı sohbet onay istiyor
    [nobody] Onay gerekiyor
}
why_in_words = { $fonso ->
    [unnamed] Fonso nedenini şöyle açıklıyor
   *[other] { $fonso } nedenini şöyle açıklıyor
}
check_requester = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir Fonsonun yardımcı ajanı
       *[other] { $fonso } için çalışan bir yardımcı ajan
    }
   *[other] { $fonso ->
        [unnamed] Bir Fonso
       *[other] { $fonso }
    }
    [program] { $program }
    [quick] Hızlı sohbet
}
