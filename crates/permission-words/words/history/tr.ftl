history_a_permission = Bir izin

history_a_request = Bir istek

history_alfonso_on = { $computer } bilgisayarındaki Alfonso

history_all_fonsos = Tüm Fonsolar

history_allowed = İzin verildi

history_allowed_again = Yeniden izin verildi

history_and_others = { $name } ve { NUMBER($count) } Fonso daha

history_answer = Cevap

history_answer_unknown = Ne cevap verildiği bilinmiyor

history_answered_by = Cevaplayan

history_asked_on = { $computer ->
    [unnamed] { $name }, o bilgisayarda sordu
   *[other] { $name }, { $computer } bilgisayarında sordu
}

history_by = { $fonso } tarafından

history_by_unknown = kimin cevapladığı bilinmiyor

history_by_unknown_first = Bilinmiyor

history_checking = { $computer ->
    [unnamed] O bilgisayarın yanıtı ulaşmadı. Geçmişin silinip silinmediği kontrol ediliyor…
   *[other] { $computer } bilgisayarının yanıtı ulaşmadı. Geçmişin silinip silinmediği kontrol ediliyor…
}

history_day = { DAY($time) }

history_delete_ask = { $computer ->
    [unnamed] O bilgisayardaki geçmiş silinsin mi?
   *[other] { $computer } bilgisayarındaki geçmiş silinsin mi?
}

history_delete_backups = Yeni yedekler eskilerinin yerini alana kadar bu kayıtlar yedeklerde kalır. Listede geçmişi sildiğinizi, bunu ne zaman ve hangi cihazda yaptığınızı gösteren tek bir satır kalır.

history_delete_on = { $computer ->
    [unnamed] O bilgisayardaki geçmişi sil…
   *[other] { $computer } bilgisayarındaki geçmişi sil…
}

history_delete_permissions = İzinleriniz olduğu gibi kalır.

history_delete_reason = { $computer ->
    [unnamed] O bilgisayardaki cevap geçmişinizi silmek için
   *[other] { $computer } bilgisayarındaki cevap geçmişinizi silmek için
}

history_delete_what = { $computer ->
    [unnamed] O bilgisayarda saklanan cevap listeniz silinir.
   *[other] { $computer } bilgisayarında saklanan cevap listeniz silinir.
}

history_delete_yes = { $check_by ->
    [icon] Sil
    [then_verify] Kimlik doğrulamasıyla sil
   *[other] { WORDS($check_by, -check-method-first) } sil
}

history_deleted = Silindi

history_deleting = { $computer ->
    [unnamed] O bilgisayardaki geçmiş siliniyor…
   *[other] { $computer } bilgisayarındaki geçmiş siliniyor…
}

history_device_unknown = bu uygulamanın tanımadığı bir cihaz

history_device_unknown_first = Bu uygulamanın tanımadığı bir cihaz

history_done = { $computer ->
    [unnamed] O bilgisayardaki geçmiş silindi.
   *[other] { $computer } bilgisayarındaki geçmiş silindi.
}

history_everybody = Herkes

history_for = { $fonsos } için

history_for_on = { $computer ->
    [unnamed] O bilgisayarda, { $name } için
   *[other] { $computer } bilgisayarında, { $name } için
}

history_for_worker_on = { $fonso ->
    [unnamed] { $computer ->
        [unnamed] O bilgisayarda, bir Fonsonun yardımcı ajanlarından biri için
       *[other] { $computer } bilgisayarında, bir Fonsonun yardımcı ajanlarından biri için
    }
   *[other] { $computer ->
        [unnamed] O bilgisayarda, { $fonso } adlı Fonsonun yardımcı ajanlarından biri için
       *[other] { $computer } bilgisayarında, { $fonso } adlı Fonsonun yardımcı ajanlarından biri için
    }
}

history_from = Cihaz

history_incomplete = Alfonso’nun bu sürümü bunun tamamını gösteremiyor.

history_its_answer = { $fonso ->
    [unnamed] Bir Fonsonun cevabı
   *[other] { $fonso } adlı Fonsonun cevabı
}

history_missing_before = Bu tarihten önceki cevapları burada eksik: { $date }.

history_needs_update = { $computer ->
    [unnamed] O bilgisayarın geçmiş tutması için güncellenmesi gerekiyor.
   *[other] { $computer } bilgisayarının geçmiş tutması için güncellenmesi gerekiyor.
}

history_no_check = { WORDS($device, -this-device-first) } şu anda siz olduğunuzu doğrulayamıyor. Hiçbir şey silinmedi.

history_nobody = Kimin sorduğu bilinmiyor

history_none = Bu filtreyle gösterilecek bir şey yok.

history_not_allowed = İzin verilmedi

history_not_known = { $computer ->
    [unnamed] O bilgisayarın geçmişi silip silmediği bilinmiyor. Yeniden yanıt verdiğinde kontrol edin.
   *[other] { $computer } bilgisayarının geçmişi silip silmediği bilinmiyor. Yeniden yanıt verdiğinde kontrol edin.
}

history_not_reached = { $computer ->
    [unnamed] Silinmedi. O bilgisayara ulaşılamadı.
   *[other] Silinmedi. { $computer } bilgisayarına ulaşılamadı.
}

history_not_read = { $computer ->
    [unnamed] O bilgisayarın geçmişi şu anda okunamadı.
   *[other] { $computer } bilgisayarının geçmişi şu anda okunamadı.
}

history_not_shown = { $computer ->
    [unnamed] O bilgisayarın cevapları şu anda gösterilemiyor.
   *[other] { $computer } bilgisayarının cevapları şu anda gösterilemiyor.
}

history_not_verified = { $computer ->
    [unnamed] O bilgisayardaki geçmiş silinmedi. Kimlik doğrulaması tamamlanmadı.
   *[other] { $computer } bilgisayarındaki geçmiş silinmedi. Kimlik doğrulaması tamamlanmadı.
}

history_not_whole = Liste eksik.

history_nothing = Burada henüz bir şey yok. Bir isteği cevapladığınızda burada görünür.

history_older = Daha eski cevaplar okunuyor…

history_on_the_page = İzinler sayfasında

history_page = Cevaplanan istek

history_permissions = { $fonso ->
    [unnamed] Bir Fonsonun izinleri
   *[other] { $fonso } adlı Fonsonun izinleri
}

history_part = { $module ->
    [prefrontal] { -agent-coordination }
    [broca] { -model-runner }
    [thalamus] { -third-party-harnesses }
    [insula] { -usage-limits }
    [claustrum] { -credential-vault }
    [callosum] { -connected-devices }
    [entorhinal] { -fonsos-and-projects }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [occipital] { -chat-views }
    [colliculus] { -voice-and-media }
    [engram] { -backup-and-restore }
    [motor] { -remote-builds }
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[other] { -cortexkit }
}
history_pull = Tekrar denemek için aşağı çekin.

history_reading = Geçmiş okunuyor…

history_refused = { $computer } isteği reddetti, bu yüzden oradaki geçmiş silinmedi.

history_removed = Kaldırıldı

history_revoked = Geri alındı

history_shortened = Kaydedilirken kısaltıldı.

history_show_all = Tümünü göster

history_still_reading = { $computer ->
    [unnamed] O bilgisayarın cevapları hâlâ okunuyor…
   *[other] { $computer } bilgisayarının cevapları hâlâ okunuyor…
}

history_still_there = { $computer ->
    [unnamed] O bilgisayardaki geçmiş hâlâ duruyor.
   *[other] { $computer } bilgisayarındaki geçmiş hâlâ duruyor.
}

history_this_device = { WORDS($device, -this-device) }

history_this_device_first = { WORDS($device, -this-device-first) }

history_time = { $time }

history_title = Geçmiş

history_unpaired = artık eşleştirilmemiş bir cihaz

history_unpaired_alfonso_on = { $computer } bilgisayarındaki Alfonso, artık eşleştirilmiş değil

history_unpaired_first = Artık eşleştirilmemiş bir cihaz

history_unpaired_named = { $device_name }, artık eşleştirilmiş değil

history_unreadable = { $count ->
    [one] { $computer ->
        [unnamed] O bilgisayardaki { NUMBER($count) } cevap bu sürümde gösterilemiyor.
       *[other] { $computer } bilgisayarındaki { NUMBER($count) } cevap bu sürümde gösterilemiyor.
    }
   *[other] { $computer ->
        [unnamed] O bilgisayardaki { NUMBER($count) } cevap bu sürümde gösterilemiyor.
       *[other] { $computer } bilgisayarındaki { NUMBER($count) } cevap bu sürümde gösterilemiyor.
    }
}

history_verified = Doğrulandı

history_verify = Kimlik doğrulaması

history_was_deleted = Geçmiş silindi

history_when = Ne zaman

history_worker = { $fonso ->
    [unnamed] Bilinmeyen bir Fonsonun yardımcı ajanı
   *[other] { $fonso } için çalışan yardımcı ajan
}

history_worker_asked_on = { $fonso ->
    [unnamed] { $computer ->
        [unnamed] Bir Fonsonun yardımcı ajanlarından biri o bilgisayarda sordu
       *[other] Bir Fonsonun yardımcı ajanlarından biri { $computer } bilgisayarında sordu
    }
   *[other] { $computer ->
        [unnamed] { $fonso } adlı Fonsonun yardımcı ajanlarından biri o bilgisayarda sordu
       *[other] { $fonso } adlı Fonsonun yardımcı ajanlarından biri { $computer } bilgisayarında sordu
    }
}

history_you = Siz

history_your_answer = Cevabınız

history_your_fonsos = Fonsolarınız
