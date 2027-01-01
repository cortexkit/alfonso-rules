module_name = { $module ->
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
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[core] { -cortexkit }
}
chat_kind = { $chat_kind ->
    [thinking] Düşünceler
    [commentary] Çalışma notları
    [shell] Komutlar
    [edits] Düzenlemeler
    [reads] Okuma ve arama
    [workers] Yardımcı ajanlar
    [sent] Diğer Fonsolara giden mesajlar
    [arrivals] Başkalarından gelenler
    [rides] Sonuçla birlikte gelenler
    [housekeeping] Düzen işleri
   *[other_tools] Diğer araçlar
}
chat_short_thinking = Her düşünceden üç satır
chat_short_commentary = Tek satır
chat_short_shell = Çıktıları olmadan
chat_short_messages = Her biri tek satır
chat_short_rides = Araç çağrısında bir işaret
chat_stretches = { $stretches ->
    [hidden] Gizli
    [collapsed] Her biri tek satır
    [older] En yenisi açık, eskiler tek satır
   *[open] Hepsi açık
}
chat_level = { $level ->
    [conversation] Konuşma
    [activity] Etkinlik
    [work] Çalışma
   *[everything] Her şey
}
chat_level_conversation = Yalnızca mesajlar. { $agent } çalışırken tek bir satır ne yaptığını söyler.
chat_level_activity = Mesajlar, aralarında da yapılan işler için birer satır. Satıra basınca açılır.
chat_level_work = En son iş açık görünür. Araç çağrıları tek tek gösterilir; düşünceler ve bağlamdan çıkarılacakları belirten işaret de görünür. Eski işler birer satırdır.
chat_level_work_no_drops = En son iş açık görünür. Araç çağrıları tek tek gösterilir, düşünceler de görünür. Eski işler birer satırdır.
chat_level_everything = Düzen işleri dahil bütün araç çağrıları, bütün düşünceler, süreler, token maliyetleri ve gelen her şeyin tamamı.
chat_width = { $width ->
    [focused] Odaklı
    [comfortable] Rahat
   *[wide] Geniş
}
chat_not_readable = Bu sohbet uygulamada gösterilemiyor.
chat_looking = Bu sohbet aranıyor…
chat_unsupported = Uygulama bu sohbeti bulunduğu sunucudan okuyamıyor.
chat_not_kept = Bu sohbet artık saklanmıyor.
chat_archived = { $agent } arşivlenmiş.
chat_unlocking = Yeniden başlatıldıktan sonra bu sohbetin kilidi henüz açılmadı. Otomatik olarak yeniden denenecek.
chat_not_backed_up = { $computer ->
     [here] Bu sohbetin mesajları bu bilgisayarda yok, yedekte de bulunmuyor.
     [unnamed] Bu sohbetin mesajları o bilgisayarda yok, yedekte de bulunmuyor.
    *[other] Bu sohbetin mesajları { $computer } bilgisayarında yok, yedekte de bulunmuyor.
}
chat_restoring = Bu sohbet yedekten geri yükleniyor.
chat_restore_folder = { $computer ->
     [here] { $path ->
            [missing] Bu sohbet, klasörü bu bilgisayarda seçilince geri gelecek.
           *[other] Bu sohbet, klasörü bu bilgisayarda seçilince geri gelecek. Önceki klasör: { $path }.
        }
     [unnamed] { $path ->
             [missing] O bilgisayarda klasörü seçilince bu sohbet geri gelecek.
            *[other] O bilgisayarda klasörü seçilince bu sohbet geri gelecek. Önceki klasör: { $path }.
        }
    *[other] { $path ->
             [missing] { $computer } bilgisayarında klasörü seçilince bu sohbet geri gelecek.
            *[other] { $computer } bilgisayarında klasörü seçilince bu sohbet geri gelecek. Önceki klasör: { $path }.
        }
}
chat_restore_in_use = { $computer ->
     [here] Yedeğin alındığı bilgisayar bu sohbeti hâlâ kullanıyor. Orada { -cortexkit } durduktan birkaç dakika sonra sohbet buraya geri gelecek.
     [unnamed] Yedeğin alındığı bilgisayar bu sohbeti hâlâ kullanıyor. Orada { -cortexkit } durduktan birkaç dakika sonra sohbet geri gelecek.
    *[other] Yedeğin alındığı bilgisayar bu sohbeti hâlâ kullanıyor. Orada { -cortexkit } durduktan birkaç dakika sonra sohbet { $computer } bilgisayarına geri gelecek.
}
chat_restore_retrying = Bu sohbet henüz yedekten geri yüklenemedi. { -cortexkit } denemeye devam ediyor.
chat_restore_needs_owner = { $computer ->
     [here] Bu sohbet burada okunabiliyor, ama kullandığı hesabı bu bilgisayarda henüz kimse üstlenmedi.
     [unnamed] Bu sohbet burada okunabiliyor, ama kullandığı hesabı o bilgisayarda henüz kimse üstlenmedi.
    *[other] Bu sohbet burada okunabiliyor, ama kullandığı hesabı { $computer } bilgisayarında henüz kimse üstlenmedi.
}
host_note_interrupted = Önceki yanıtı durdurdunuz.
host_note_tool_interrupted = Yanıtı bir araç çağrısı sırasında durdurdunuz.
host_note_continued_after_interruption = Yanıt yarıda kesildi, bu yüzden Fonsodan devam etmesi istendi.
host_note_continued_after_restart = Fonsoyu çalıştıran program yeniden başladı, bu yüzden Fonsodan devam etmesi istendi.
host_note_continued_after_output_limit = Yanıt uzunluk sınırına ulaştı, bu yüzden Fonsodan devam etmesi istendi.
host_note_answer_check = Fonso size henüz yanıt vermediği için ona bir hatırlatma gönderildi.
explanation_runner = Fonsonun modelini çalıştıran program
explanation_plugin = oturum açma eklentisi
explanation_host = Fonsoyu çalıştıran program
explanation_provider = modelin sağlayıcısı
explanation_other = { $source }
message_error_retry = Modelin sağlayıcısı şu anda yanıt veremedi ({ NUMBER($status) }). Mesajı yeniden göndermek işe yarayabilir.
message_error_refused = { $status ->
    [missing] Modelin sağlayıcısı bu isteği reddetti.
   *[other] Modelin sağlayıcısı bu isteği reddetti ({ NUMBER($status) }).
}
message_error_auth = Modelin sağlayıcısı yeniden oturum açılmasını istiyor.
message_error_length = Yanıt, modelin yanıt uzunluğu sınırına ulaştı ve durdu.
message_error_unknown = Yanıt başarısız oldu.
reply_was_stopped = Yanıt tamamlanmadan durduruldu.
voice_call_title = Arama · { $duration }
voice_call_opens = { $began ->
    [missing] Konuşmanın tamamını oku
   *[other] { $began } · Konuşmanın tamamını oku
}
voice_call_not_kept = { $began ->
    [missing] Bu aramada söylenenler saklanmadı.
   *[other] { $began } · Bu aramada söylenenler saklanmadı.
}
voice_call_heading = { $camera ->
    [on] { $began ->
        [missing] { $duration } · Kamera açık
       *[other] { $began } · { $duration } · Kamera açık
    }
   *[other] { $began ->
        [missing] { $duration }
       *[other] { $began } · { $duration }
    }
}
voice_call_start_missing = Bu aramanın başı burada yok. Uzun aramaların yalnızca son bölümü saklanır.
run_spending_unchecked = Durdu: harcamalarınız kontrol edilemedi.
run_spending_paused = Duraklatıldı: bir harcama sınırına ulaşıldı.
run_account_limit = { $time ->
    [missing] Duraklatıldı: hesapta kullanım sınırına ulaşıldı.
   *[other] Duraklatıldı: hesapta kullanım sınırına ulaşıldı. Sonraki deneme: { $time }.
}
fonso_paused = { $time ->
    [missing] Duraklatıldı
   *[other] Duraklatıldı, sonraki deneme: { $time }
}
run_sending_again_after = Henüz yanıt yok. Yeniden gönderebileceğiniz en erken zaman: { $time }.
run_wait_approval = Onayınız bekleniyor.
run_wait_answer = Cevabınız bekleniyor.
run_wait_person = Sizi bekliyor.
run_wait_until = Şu zamana kadar bekliyor: { $time }.
run_wait_unknown = Bekliyor.
run_wait_summary = Bağlamı özetlenirken bekliyor.
run_wait_context_room = Bağlamında yer açılmasını bekliyor.
run_step_limit = Fonso adım sınırına ulaştı, bu yüzden yanıt burada sona erdi.
run_context_full = Fonsonun bağlamı doldu, bu yüzden yanıt burada sona erdi.
run_runner_crash = Fonsonun modelini çalıştıran program bu yanıt sırasında yeniden başladı, bu yüzden yanıt tamamlanmadı.
run_interrupted = Yanıt tamamlanmadan yarıda kesildi.
run_no_account_yet = Henüz yanıt yok: bu yanıt için hiçbir hesap kullanılamadı.
run_concurrency_full = { $time ->
    [missing] Henüz yanıt yok: bu Fonsonun kullandığı model hesabı başka yanıtlarla meşgul.
   *[other] Henüz yanıt yok: bu Fonsonun kullandığı model hesabı başka yanıtlarla meşgul. Hesap şu zamanda yeniden kontrol edilecek: { $time }.
}
run_no_vault = Yanıt gelmedi: Fonsonun bilgisayarındaki { -credential-vault } bölümüne ulaşılamadı.
run_no_account = Yanıt gelmedi: Fonsonun hesaplarından hiçbiri bu yanıt için kullanılamıyor.
run_out_of_credit = Yanıt gelmedi: Fonsonun kullandığı hesapta kredi kalmadı.
run_attachment_limit = Yanıt durdu: eklerden biri bu modelin kabul edebileceği sınırı aşıyor.
run_tls_untrusted = Yanıt gelmedi: modelin sağlayıcısıyla kurulan bağlantıya güvenilmiyor. Bağlantıyı bir şirket ağı veya antivirüs programı inceliyor olabilir.
run_tls_expired = Yanıt gelmedi: modelin sağlayıcısına bağlanmak için kullanılan sertifikanın süresi dolmuş. Fonsonun bilgisayarındaki tarihi ve saati kontrol edin.
run_tls_wrong_host = Yanıt gelmedi: modelin sağlayıcısı yerine başka bir sistem karşılık verdi. Fonsonun bilgisayarındaki ağı kontrol edin. Örneğin ağ, oturum açmanızı istiyor olabilir.
run_proxy_unreachable = Yanıt gelmedi: Fonsonun bilgisayarının kullandığı proxy sunucusu yanıt vermiyor. O bilgisayarın ağını veya proxy ayarlarını kontrol edin.
run_proxy_refused = Yanıt gelmedi: Fonsonun bilgisayarının kullandığı proxy sunucusu, modelin sağlayıcısına ulaşılmasına izin vermiyor. O ağı yöneten kişi izin verebilir.
run_proxy_sign_in = Yanıt gelmedi: Fonsonun bilgisayarının kullandığı proxy sunucusu oturum açılmasını istiyor. Giriş bilgilerini o bilgisayarın proxy ayarlarına ekleyin.
run_reasoning_deadline = Yanıt durdu: model süre sınırına ulaştı.
run_not_checked = Yanıt gelmedi: { -cortexkit } bölümlerinden biri mesajınızı kontrol edemedi.
run_scope_ended = Bu sohbetin { -cortexkit } ile bağlantısı sona erdiği için yanıt durdu. Devam etmek için bir mesaj gönderin.
run_output_limit = Yanıt durdu: model üst üste üç kez yanıt uzunluğu sınırına ulaştı.
run_tool_loop = Yanıt durdu: Fonso aynı işlemi aynı sonuçla tekrarlayıp duruyordu.
run_provider_refused = Modelin sağlayıcısı isteği reddetti.
run_temporary_failure = Geçici bir hata yanıtı durdurdu.
run_provider_auth = Modelin sağlayıcısı yeniden oturum açmanızı istiyor.
run_provider_unavailable = { $time ->
    [missing] Modelin sağlayıcısı şu anda kullanılamıyor.
   *[other] Modelin sağlayıcısı şu zamana kadar kullanılamıyor: { $time }.
}
run_context_overflow = Yanıt, Fonsonun bağlamına sığmadı.
run_compaction_failed = Fonso bağlamında yer açamadı, bu yüzden yanıt hiç başlamadı.
run_plain_failure = Yanıt bir hata yüzünden durdu.
wait_key_refused = Sağlayıcı anahtarı reddetti. Anahtarı “Oturumlar ve anahtarlar” sayfasında kontrol edin.
wait_sign_in = { $account ->
    [missing] Modelin sağlayıcısında oturum açmanız bekleniyor.
   *[other] “{ $account }” hesabıyla oturum açmanız bekleniyor.
}
wait_account = { $time ->
    [missing] Fonsonun kullandığı hesap bekleniyor.
   *[other] Fonsonun kullandığı hesap bekleniyor. Şu zamanda yeniden denenecek: { $time }.
}
wait_concurrency = { $time ->
    [missing] Fonsonun kullandığı hesap bekleniyor. Hesap başka yanıtlarla meşgul.
   *[other] Fonsonun kullandığı hesap bekleniyor. Hesap başka yanıtlarla meşgul. Şu zamanda yeniden denenecek: { $time }.
}
wait_retry = { $time ->
    [missing] Yeniden denemek için bekliyor.
   *[other] Yeniden denemek için şu zamana kadar bekliyor: { $time }.
}
wait_restart = Fonsonun modelini çalıştıran programın yeniden başlaması bekleniyor.
wait_account_search = Fonsonun hesaplarından biri bekleniyor…
wait_network = Fonsonun bilgisayarında şu anda internet yok. Yanıt kendiliğinden devam edecek.
wait_vault = Fonsonun bilgisayarındaki { -credential-vault } bölümüne şu anda ulaşılamıyor. Yanıt kendiliğinden devam edecek.
wait_compaction = Fonsonun bağlamında yer açılıyor…
wait_context_room = Fonsonun bağlamında yer açılması bekleniyor…
wait_automatic = { $time ->
    [missing] Fonso bekliyor ve kendiliğinden devam edecek.
   *[other] Fonso bekliyor ve şu zamanda kendiliğinden devam edecek: { $time }.
}
run_sending_again = Mesajı yeniden göndermek işe yarayabilir.
run_gives_up = Denemelerin biteceği zaman: { $time }.
computer_this_start = Bu bilgisayar
computer_other_start = Diğer bilgisayar
computer_this_within = bu bilgisayar
computer_other_within = diğer bilgisayar
model_list_withdrawn = { -cortexkit }, elindeki model listesine artık güvenmiyor.
model_list_waiting = { $computer } şu anda model listesini kontrol edemiyor.
model_list_not_sent = { $computer } model listesini kontrol edemedi.
model_list_changed_before_send = Model listesi değişti, bu yüzden bu mesaj gönderilmedi.
model_list_run_stopped = Yanıt durdu: { -cortexkit }, elindeki model listesine artık güvenmiyor.
model_list_run_unchecked = Yanıt durdu. { $computer } model listesini kontrol edemedi.
model_list_run_replaced = Model listesi değiştiği için yanıt durdu. Devam etmek için bir mesaj gönderin.
choose_model = Model seç…
model_gone_sign_in_fonso = { $model_gone_form ->
    [part] bu Fonsonun modeli için artık bir anahtar veya oturum yok
    [no_answer] Yanıt gelmedi: bu Fonsonun modeli için artık bir anahtar veya oturum yok.
   *[sentence] Bu Fonsonun modeli için artık bir anahtar veya oturum yok.
}
model_gone_unknown_fonso = { $model_gone_form ->
    [part] bu Fonsonun modeli artık kullanılamıyor
    [no_answer] Yanıt gelmedi: bu Fonsonun modeli artık kullanılamıyor.
   *[sentence] Bu Fonsonun modeli artık kullanılamıyor.
}
model_gone_sign_in_session = { $model_gone_form ->
    [part] bu sohbetin modeli için artık bir anahtar veya oturum yok
    [no_answer] Yanıt gelmedi: bu sohbetin modeli için artık bir anahtar veya oturum yok.
   *[sentence] Bu sohbetin modeli için artık bir anahtar veya oturum yok.
}
model_gone_unknown_session = { $model_gone_form ->
    [part] bu sohbetin modeli artık kullanılamıyor
    [no_answer] Yanıt gelmedi: bu sohbetin modeli artık kullanılamıyor.
   *[sentence] Bu sohbetin modeli artık kullanılamıyor.
}
model_gone_sign_in_provider = { $model_gone_form ->
    [part] { $computer ->
        [missing] { $provider } için artık bir anahtar veya oturum yok
       *[other] { $provider } için { $computer } üzerinde artık bir anahtar veya oturum yok
    }
    [no_answer] { $computer ->
        [missing] Yanıt gelmedi: { $provider } için artık bir anahtar veya oturum yok.
       *[other] Yanıt gelmedi: { $provider } için { $computer } üzerinde artık bir anahtar veya oturum yok.
    }
   *[sentence] { $computer ->
        [missing] { $provider } için artık bir anahtar veya oturum yok.
       *[other] { $provider } için { $computer } üzerinde artık bir anahtar veya oturum yok.
    }
}
model_gone_unknown_model = { $model_gone_form ->
    [part] { $computer ->
        [missing] { $model } artık kullanılamıyor
       *[other] { $model } artık { $computer } üzerinde kullanılamıyor
    }
    [no_answer] { $computer ->
        [missing] Yanıt gelmedi: { $model } artık kullanılamıyor.
       *[other] Yanıt gelmedi: { $model } artık { $computer } üzerinde kullanılamıyor.
    }
   *[sentence] { $computer ->
        [missing] { $model } artık kullanılamıyor.
       *[other] { $model } artık { $computer } üzerinde kullanılamıyor.
    }
}
spend_agent_daily_reached = Duraklatıldı: Fonso, { $limit } tutarındaki günlük harcama sınırına ulaştı.
spend_agent_daily_short = Duraklatıldı: Fonsonun sonraki adımının maliyeti, { $limit } tutarındaki günlük harcama sınırından kalan tutarı aşabilir.
spend_agent_monthly_reached = Duraklatıldı: Fonso, { $limit } tutarındaki aylık harcama sınırına ulaştı.
spend_agent_monthly_short = Duraklatıldı: Fonsonun sonraki adımının maliyeti, { $limit } tutarındaki aylık harcama sınırından kalan tutarı aşabilir.
spend_project_daily_reached = Duraklatıldı: proje, { $limit } tutarındaki günlük harcama sınırına ulaştı.
spend_project_daily_short = Duraklatıldı: sonraki adımın maliyeti, projenin { $limit } tutarındaki günlük harcama sınırından kalan tutarı aşabilir.
spend_project_monthly_reached = Duraklatıldı: proje, { $limit } tutarındaki aylık harcama sınırına ulaştı.
spend_project_monthly_short = Duraklatıldı: sonraki adımın maliyeti, projenin { $limit } tutarındaki aylık harcama sınırından kalan tutarı aşabilir.
spend_sign_in_daily_reached = Duraklatıldı: Fonsonun kullandığı oturum, { $limit } tutarındaki günlük harcama sınırına ulaştı.
spend_sign_in_daily_short = Duraklatıldı: sonraki adımın maliyeti, Fonsonun kullandığı oturumun { $limit } tutarındaki günlük harcama sınırından kalan tutarı aşabilir.
spend_sign_in_monthly_reached = Duraklatıldı: Fonsonun kullandığı oturum, { $limit } tutarındaki aylık harcama sınırına ulaştı.
spend_sign_in_monthly_short = Duraklatıldı: sonraki adımın maliyeti, Fonsonun kullandığı oturumun { $limit } tutarındaki aylık harcama sınırından kalan tutarı aşabilir.
spend_named_sign_in_daily_reached = Duraklatıldı: “{ $name }” oturumu, { $limit } tutarındaki günlük harcama sınırına ulaştı.
spend_named_sign_in_daily_short = Duraklatıldı: sonraki adımın maliyeti, “{ $name }” oturumunun { $limit } tutarındaki günlük harcama sınırından kalan tutarı aşabilir.
spend_named_sign_in_monthly_reached = Duraklatıldı: “{ $name }” oturumu, { $limit } tutarındaki aylık harcama sınırına ulaştı.
spend_named_sign_in_monthly_short = Duraklatıldı: sonraki adımın maliyeti, “{ $name }” oturumunun { $limit } tutarındaki aylık harcama sınırından kalan tutarı aşabilir.
spend_overall_daily_reached = Duraklatıldı: { $limit } tutarındaki günlük harcama sınırınıza ulaşıldı.
spend_overall_daily_short = Duraklatıldı: sonraki adımın maliyeti, { $limit } tutarındaki günlük harcama sınırınızdan kalan tutarı aşabilir.
spend_overall_monthly_reached = Duraklatıldı: { $limit } tutarındaki aylık harcama sınırınıza ulaşıldı.
spend_overall_monthly_short = Duraklatıldı: sonraki adımın maliyeti, { $limit } tutarındaki aylık harcama sınırınızdan kalan tutarı aşabilir.
spend_counted_today = { $held ->
    [no] Bugün hesaba katılan tutar: { $total }.
    [unreported] Bugün harcanan veya ayrılan tutarların toplamı: { $total }.
   *[tiny] Bugün hesaba katılan tutar: { $total }. Bunun 1 sentten azı süren işler için ayrıldı.
}
spend_counted_month = { $held ->
    [no] Bu ay hesaba katılan tutar: { $total }.
    [unreported] Bu ay harcanan veya ayrılan tutarların toplamı: { $total }.
   *[tiny] Bu ay hesaba katılan tutar: { $total }. Bunun 1 sentten azı süren işler için ayrıldı.
}
spend_counted_today_reserved = Bugün hesaba katılan tutar: { $total }. Bunun { $reserved } kadarı süren işler için ayrıldı.
spend_counted_month_reserved = Bu ay hesaba katılan tutar: { $total }. Bunun { $reserved } kadarı süren işler için ayrıldı.
spend_reset_today = Sınır sıfırlandı: { $clock }.
spend_reset_past = Sınır sıfırlandı: { $reset_day } { $clock }.
spend_reset_soon = Sınır bir dakika içinde sıfırlanacak.
spend_reset_minutes = Sınır { NUMBER($minutes) } dk sonra sıfırlanacak.
spend_reset_hours = { $minutes ->
    [0] Sınır { NUMBER($hours) } sa sonra sıfırlanacak: { $clock }.
   *[other] Sınır { NUMBER($hours) } sa { NUMBER($minutes) } dk sonra sıfırlanacak: { $clock }.
}
spend_reset_days = Sınır { $days } gün sonra sıfırlanacak: { $reset_day } { $clock }.
spend_resume_room = İş, harcama sınırında yer açılınca devam edecek.
spend_resume_card = İş, siz kartı onaylayınca veya harcama sınırında yer açılınca devam edecek.
spend_pause_offline = { $card ->
    [shown] Duraklatıldı: { -cortexkit }, diğer bilgisayarlarınızın ne kadar harcadığını göremiyor. Bu bilgisayarlar yeniden bağlanana kadar ücret gerektiren işlerin durmasını seçtiniz. İş, bilgisayarlar yeniden bağlandığında kendiliğinden ya da siz kartı onayladığınızda devam edecek.
   *[other] Duraklatıldı: { -cortexkit }, diğer bilgisayarlarınızın ne kadar harcadığını göremiyor. Bu bilgisayarlar yeniden bağlanana kadar ücret gerektiren işlerin durmasını seçtiniz. Bilgisayarlar yeniden bağlandığında iş kendiliğinden devam edecek.
}
spend_pause_unknown = { $card ->
    [shown] Duraklatıldı: bir harcama sınırı bu işi şimdilik bekletiyor. İş kendiliğinden veya siz kartı onaylayınca devam edecek.
   *[other] Duraklatıldı: bir harcama sınırı bu işi şimdilik bekletiyor. İş kendiliğinden devam edecek.
}
spend_worker = Duraklatıldı: harcama sınırı
spend_voice_limit = Kayıt metne dönüştürülemedi: bir harcama sınırına ulaşıldı.
spend_voice_card = Kayıt metne dönüştürülemedi: bir harcama sınırına ulaşıldı. Kartı onaylayın, sonra yeniden deneyin.
spend_voice_offline = Kayıt metne dönüştürülemedi: diğer bilgisayarlarınızın ne kadar harcadığı şu anda kontrol edilemiyor.
spend_voice_unknown = Kayıt metne dönüştürülemedi: bir harcama sınırı şimdilik buna izin vermiyor.
spend_voice_declined = Metne dönüştürme ücretini onaylamadığınız için kayıt metne dönüştürülmedi.
spend_voice_key = Kayıt metne dönüştürülemedi: bunun ücretini karşılayacak anahtar harcama sınırına ulaştı.
spend_dictation_limit = Dikte durdu: bir harcama sınırına ulaşıldı.
spend_dictation_offline = Dikte durdu: diğer bilgisayarlarınızın ne kadar harcadığı şu anda kontrol edilemiyor.
spend_dictation_unknown = Dikte durdu: bir harcama sınırı şimdilik buna izin vermiyor.
spend_dictation_declined = Dikte için harcama yapılmasına izin vermediğinizden dikte durdu.
spend_send_changed = Harcama kontrolü başka bir anahtar veya tutar için yapılmıştı. Güncel tutarın kontrol edilmesi için mesajı yeniden gönderin.
spend_send_declined = Bu mesajı göndermek için harcama yapılmasına izin vermediğinizden mesaj gönderilmedi.
spend_send_limit = Mesaj gönderilmedi: bir harcama sınırına ulaşıldı.
spend_send_offline = Mesaj gönderilmedi: diğer bilgisayarlarınızın ne kadar harcadığı şu anda kontrol edilemiyor.
spend_run_changed = Yanıt gelmedi: harcama kontrolü başka bir anahtar veya tutar için yapılmıştı. Güncel tutarın kontrol edilmesi için yeni bir mesaj gönderin.
spend_run_declined = Sonraki adım için harcama yapılmasına izin vermediğinizden yanıt burada durdu.
spend_run_limit = Yanıt burada sona erdi: bir harcama sınırına ulaşıldı.
spend_run_offline = Yanıt burada sona erdi: diğer bilgisayarlarınızın ne kadar harcadığı şu anda kontrol edilemiyor.
account_limit = { $window ->
    [five_hour] Yanıt gelmedi: Fonsonun kullandığı hesap 5 saatlik sınırına ulaştı.
    [seven_day] Yanıt gelmedi: Fonsonun kullandığı hesap haftalık sınırına ulaştı.
    [monthly] Yanıt gelmedi: Fonsonun kullandığı hesap aylık sınırına ulaştı.
    [credit] Yanıt gelmedi: Fonsonun kullandığı hesapta kredi kalmadı.
   *[other] Yanıt gelmedi: Fonsonun kullandığı hesap kullanım sınırına ulaştı.
}
pool_reset_today = Bir hesabın sıradaki sınır sıfırlaması gerçekleşti: { $clock }.
pool_reset_past = Bir hesabın sıradaki sınır sıfırlaması gerçekleşti: { $reset_day } { $clock }.
pool_reset_soon = Bir hesabın sıradaki sınır sıfırlamasına bir dakikadan az kaldı.
pool_reset_minutes = Bir hesabın sıradaki sınır sıfırlamasına { NUMBER($minutes) } dk kaldı.
pool_reset_hours = { $minutes ->
    [0] Bir hesabın sıradaki sınır sıfırlamasına { NUMBER($hours) } sa kaldı: { $clock }.
   *[other] Bir hesabın sıradaki sınır sıfırlamasına { NUMBER($hours) } sa { NUMBER($minutes) } dk kaldı: { $clock }.
}
pool_reset_days = Bir hesabın sıradaki sınır sıfırlamasına { $days } gün kaldı: { $reset_day } { $clock }.

account_reset_today = Sınır sıfırlandı: { $clock }.
account_reset_past = Sınır sıfırlandı: { $reset_day } { $clock }.
account_reset_soon = Sınır bir dakika içinde sıfırlanacak.
account_reset_minutes = Sınır { NUMBER($minutes) } dk sonra sıfırlanacak.
account_reset_hours = { $minutes ->
    [0] Sınır { NUMBER($hours) } sa sonra sıfırlanacak: { $clock }.
   *[other] Sınır { NUMBER($hours) } sa { NUMBER($minutes) } dk sonra sıfırlanacak: { $clock }.
}
account_reset_days = Sınır { $days } gün sonra sıfırlanacak: { $reset_day } { $clock }.
retry_now = Şimdi yeniden deneniyor…
retry_after = { $attempt ->
    [missing] { $span } sonra yeniden denenecek.
   *[other] { $span } sonra yeniden denenecek. { NUMBER($attempt) }. deneme.
}
spend_check_unsent = Harcamalarınız kontrol edilemediği için bu mesaj gönderilmedi.
spend_check_wait = { $time ->
    [missing] Bekliyor: harcamalarınız şu anda kontrol edilemiyor.
   *[other] Bekliyor: harcamalarınız şu anda kontrol edilemiyor. Denemelerin biteceği zaman: { $time }.
}
spending_unsettled_wait = Bekliyor: önceki harcamaların toplamı hâlâ hesaplanıyor.
spend_check_attention = { -spending-tracker } bölümünü kontrol etmeniz gerekebilir. Bu bölüm kapatılırsa işler harcama sınırı olmadan devam eder.
send_folder_gone = { $path ->
    [missing] Bu sohbetin klasörü artık yerinde değil. Klasörü yerine koyun, sonra mesajı yeniden gönderin.
   *[other] Bu sohbetin çalıştığı klasör artık yerinde değil: { $path }. Klasörü yerine koyun, sonra mesajı yeniden gönderin.
}
send_waits_for_wake = Bu mesaj, { $agent } uyanana kadar bekleyecek.
send_waits_for_runner = Fonsonun modelini çalıştıran program yeniden başlıyor. Program hazır olunca Fonso mesajınızı ele alacak.
send_waits_for_vault = Fonsonun bilgisayarındaki { -credential-vault } bölümüne şu anda ulaşılamıyor. Kasaya yeniden ulaşılınca Fonso mesajınızı ele alacak.
send_hold_line = { $until ->
    [vault] { -credential-vault } bekleniyor
    [restore] Bu sohbetin geri gelmesi bekleniyor
   *[other] Önceki yanıt bekleniyor
}
send_hold_vault = { $computer ->
     [here] Kasa, Fonsonun bilgisayarında kilitli veya hâlâ başlatılıyor. Kasa açılınca mesajınız kendiliğinden gönderilecek.
     [unnamed] O bilgisayardaki { -credential-vault } kilitli veya hâlâ başlatılıyor. Kasa hazır olunca mesajınız gönderilecek.
    *[other] { $computer } bilgisayarındaki { -credential-vault } kilitli veya hâlâ başlatılıyor. Kasa hazır olunca mesajınız gönderilecek.
}
send_hold_auth = { $hold_form ->
    [part] bu Fonsonun son yanıtı, oturumu veya anahtarı yeniden çalışana kadar duraklatıldı
   *[sentence] { $fonso ->
             [missing] Bu Fonsonun son yanıtı, oturumu veya anahtarı yeniden çalışana kadar duraklatıldı.
            *[other] { $fonso } adlı Fonsonun son yanıtı, oturumu veya anahtarı yeniden çalışana kadar duraklatıldı.
        }
}
send_hold_account = { $hold_form ->
    [part] bu Fonsonun son yanıtı, bir model hesabında yer açılana kadar duraklatıldı
   *[sentence] { $fonso ->
             [missing] Bu Fonsonun son yanıtı, bir model hesabında yer açılana kadar duraklatıldı.
            *[other] { $fonso } adlı Fonsonun son yanıtı, bir model hesabında yer açılana kadar duraklatıldı.
        }
}
send_hold_spending = { $hold_form ->
    [part] bir harcama sınırı bu Fonsonun son yanıtını duraklattı
   *[sentence] { $fonso ->
             [missing] Bir harcama sınırı bu Fonsonun son yanıtını duraklattı.
            *[other] Bir harcama sınırı { $fonso } adlı Fonsonun son yanıtını duraklattı.
        }
}
send_hold_spend_check = { $hold_form ->
    [part] bu Fonsonun son yanıtı, harcamalarınız kontrol edilebilene kadar bekliyor
   *[sentence] Bu Fonsonun son yanıtı, harcamalarınız kontrol edilebilene kadar bekliyor.
}
send_hold_spending_unsettled = { $hold_form ->
    [part] bu Fonsonun son yanıtı, önceki harcamaların toplamı hesaplanana kadar bekliyor
   *[sentence] Bu Fonsonun son yanıtı, önceki harcamaların toplamı hesaplanana kadar bekliyor.
}
send_hold_tool = { $hold_form ->
    [part] bu Fonsonun son yanıtı bir onay bekliyor
   *[sentence] { $fonso ->
             [missing] Bu Fonsonun son yanıtı bir onay bekliyor.
            *[other] { $fonso } adlı Fonsonun son yanıtı bir onay bekliyor.
        }
}
send_hold_restart = { $hold_form ->
    [part] bu Fonsonun modelini çalıştıran program yeniden başladığında son yanıt devam edecek
   *[sentence] { $fonso ->
             [missing] Bu Fonsonun modelini çalıştıran program yeniden başladığında son yanıt devam edecek.
            *[other] { $fonso } adlı Fonsonun modelini çalıştıran program yeniden başladığında son yanıt devam edecek.
        }
}
send_hold_unknown = { $hold_form ->
    [part] bu Fonsonun son yanıtı duraklatıldı
   *[sentence] { $fonso ->
             [missing] Bu Fonsonun son yanıtı duraklatıldı.
            *[other] { $fonso } adlı Fonsonun son yanıtı duraklatıldı.
        }
}
read_refused_permission = { $item ->
    [missing] Bu bilgisayar, uygulamanın bu sohbeti okumasına izin vermedi.
   *[other] Bu bilgisayar, uygulamanın şunu okumasına izin vermedi: { $item }.
}
read_refused_unsupported = { $item ->
    [missing] Bu bilgisayardaki { $service } bu sohbeti henüz sunamıyor.
   *[other] Bu bilgisayardaki { $service } şunu henüz sunamıyor: { $item }.
}
read_refused_gone = { $item ->
    [missing] Bu sohbet artık { $service } içinde yok.
   *[other] Artık { $service } içinde yok: { $item }.
}
read_refused_busy = { $service } şu anda meşgul. Uygulama yeniden deneyecek.
read_refused_other = { $item ->
    [missing] { $service } bu sohbeti getiremedi.
   *[other] { $service } şunu getiremedi: { $item }.
}
ask_recipient_asked = { $recipient ->
    [missing] Başka bir Fonsoya sordu
   *[other] { $recipient } adlı Fonsoya sordu
}
ask_recipient_waits = { $recipient ->
    [missing] Diğer Fonsonun cevabı bekleniyor
   *[other] { $recipient } adlı Fonsonun cevabı bekleniyor
}
ask_recipient_answered = { $recipient ->
    [missing] { $option ->
        [missing] Diğer Fonso cevapladı
       *[other] Diğer Fonso cevapladı · { $option }
    }
   *[other] { $option ->
        [missing] { $recipient } cevapladı
       *[other] { $recipient } cevapladı · { $option }
    }
}
ask_person_answered = { $option ->
    [missing] Cevapladınız
   *[other] Cevapladınız · { $option }
}
ask_not_yours = { $recipient ->
    [missing] { $asker } bunu size değil, başka bir Fonsoya sordu. Cevabı o Fonso verecek.
   *[other] { $asker } bunu size değil, { $recipient } adlı Fonsoya sordu. Cevabı { $recipient } verecek.
}
ask_checking = Kontrol ediliyor…
ask_not_filed = Bu soru kaydedilmedi.
ask_open = Cevabınız bekleniyor
ask_pruned = Kapandı
ask_dismissed = Cevapsız kapatıldı
ask_cancelled = İptal edildi
ask_form_default = Cevap yok · önerilen cevaplarla devam etti
ask_question_default = { $option ->
    [missing] Cevap yok · devam etti
   *[other] Cevap yok · şununla devam etti: { $option }
}
context_unreadable = bu uygulamanın okuyamadığı bir { -context-and-memory-manager } yanıtı: { $error }
step_no_reply_saved = Kaydedilmiş yanıt yok
step_no_reply_saved_detail = Fonsoyu çalıştıran program bu adım için bir yanıt kaydetmedi. Bu yüzden modeli çalıştıran program bu boş kaydı yazdı.
step_written_by_runner = Modeli çalıştıran program yazdı
step_written_by_runner_detail = Bu boş kaydı modeli çalıştıran program yazdı. Nedeni: { $code }.
step_failed_no_reply = Başarısız oldu, yanıt yok
step_error_retry = Başarısız oldu: modelin sağlayıcısı şu anda yanıt veremedi ({ NUMBER($status) }). Mesajı yeniden göndermek işe yarayabilir.
step_error_refused = { $status ->
    [missing] Başarısız oldu: modelin sağlayıcısı bu isteği reddetti.
   *[other] Başarısız oldu: modelin sağlayıcısı bu isteği reddetti ({ NUMBER($status) }).
}
step_error_auth = Başarısız oldu: modelin sağlayıcısı yeniden oturum açılmasını istiyor.
step_error_stopped = Başarısız oldu: yanıt tamamlanmadan durduruldu.
step_error_length = Başarısız oldu: yanıt, modelin yanıt uzunluğu sınırına ulaştı ve durdu.
step_error_unknown = Başarısız oldu. Nedeni bilinmiyor.
full_call_unreadable = Araç çağrısının tamamı okunamadı.
full_call_missing = Fonsoyu çalıştıran programdan gelen yanıtta araç çağrısının tamamı yoktu.
full_message_missing = Fonsoyu çalıştıran programdan gelen yanıtta bu mesaj yoktu.
decimal_with_point = Virgül yerine nokta kullanın: { $number }
file_text = Metin dosyası
file_markdown = Markdown dosyası
file_pdf = PDF
file_image = Resim
file_unknown = Dosya
spoken_on = { $action }: { $target }
spoken_about = { $action }: { $target }
open_conversation = { $peer ->
    [missing] Yazışmayı aç
   *[other] { $peer } ile yazışmayı aç
}
open_room = { $room ->
    [missing] Odayı { NUMBER($sequence) } numaralı mesajda aç
   *[other] #{ $room } odasını { NUMBER($sequence) } numaralı mesajda aç
}
open_worker = Yardımcı ajanın penceresini aç
open_command_report = Komut raporunu oku
open_ask = Soruyu aç
open_approval = Onay isteğini aç
open_notice = Duyuruyu oku
model_fallback_label = { $requested } yerine { $answering } yanıtladı
model_fallback_unspecified = { $requested } yerine { $answering } yanıtladı.
model_fallback_this = { $cyber ->
    [reported] { $requested } bu isteği siber güvenlik gerekçesiyle reddettikten sonra { $answering } yanıtladı.
   *[other] { $requested } bu isteği reddettikten sonra { $answering } yanıtladı.
}
model_fallback_earlier = { $cyber ->
    [reported] { $requested } önceki bir isteği siber güvenlik gerekçesiyle reddettikten sonra { $answering } yanıtladı.
   *[other] { $requested } önceki bir isteği reddettikten sonra { $answering } yanıtladı.
}
