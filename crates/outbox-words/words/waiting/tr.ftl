post_sending = Gönderiliyor…

cant_reach = { $computer ->
     [here] Bu bilgisayara ulaşılamıyor
     [unnamed] O bilgisayara ulaşılamıyor
    *[other] { $computer } bilgisayarına ulaşılamıyor
}

post_cant_reach_text = { $computer ->
     [here] Alfonso bu bilgisayardaki bir hizmete bağlanamıyor. Denemeye devam ediyor.
     [unnamed] { WORDS($device, -this-device-first) } şu anda o bilgisayara bağlanamıyor. Denemeye devam ediyor, bağlanınca mesaj gönderilecek.
    *[other] { WORDS($device, -this-device-first) } şu anda { $computer } bilgisayarına bağlanamıyor. Denemeye devam ediyor, bağlanınca mesaj gönderilecek.
}

post_offline = İnternet bağlantısı yok

post_offline_text = { WORDS($device, -this-device-first) } çevrimdışı. İnternet bağlantısı gelince mesaj gönderilecek.

post_not_ready = { $computer ->
     [here] Bu bilgisayar hazır değil
     [unnamed] O bilgisayar hazır değil
    *[other] { $computer } hazır değil
}

post_not_ready_text = { $computer ->
     [here] Bu bilgisayardaki bir hizmet başlatılıyor veya meşgul. Hizmet hazır olunca mesaj gönderilecek.
     [unnamed] O bilgisayardaki bir hizmet başlatılıyor veya meşgul. Hizmet hazır olunca mesaj gönderilecek.
    *[other] { $computer } bilgisayarındaki bir hizmet başlatılıyor veya meşgul. Hizmet hazır olunca mesaj gönderilecek.
}

post_sends_when_it_can = { $reason } Mesaj ilk fırsatta gönderilecek.

post_computer_restored = { $computer ->
     [here] Bu bilgisayar yedekten geri yükleniyor
     [unnamed] O bilgisayar yedekten geri yükleniyor
    *[other] { $computer } yedekten geri yükleniyor
}

post_computer_restored_text = Geri yükleme bitince mesajınız gönderilecek.

post_dropped = Henüz doğrulanmadı

post_dropped_text = Mesaj çoktan ulaşmış olabilir. { WORDS($device, -this-device-first) } denemeye devam ediyor. Mesaj Fonsoya iki kez ulaşmaz.

post_dropped_room = Mesaj çoktan ulaşmış olabilir. { WORDS($device, -this-device-first) } denemeye devam ediyor. Mesaj odada iki kez görünmez.

post_waiting_fonso = Fonso bekleniyor

post_place_text = { WORDS($device, -this-device-first) }, { $recipient } hangi bilgisayarda diye bakıyor.

post_move_text = { $recipient } başka bir bilgisayara taşınıyor. Taşınma bitince mesajınız gönderilecek.

post_agree = { $recipient } artık başka bir bilgisayarda

post_agree_text = { $computer ->
     [here] Bu mesaj başka bir bilgisayara gidecekti. { $recipient } için bu bilgisayara gönderilsin mi?
     [unnamed] Bu mesaj başka bir bilgisayara gidecekti. { $recipient } şimdi hangi bilgisayardaysa mesaj oraya gönderilsin mi?
    *[other] Bu mesaj başka bir bilgisayara gidecekti. { $recipient } için { $computer } bilgisayarına gönderilsin mi?
}

post_waiting_account = Bir hesap bekleniyor

post_waiting_models = Model listesi bekleniyor

post_keeps_trying = { $reason } Denemelerin biteceği zaman: { $time }.

post_sends_at = { $reason } Sonraki deneme: { $time }.

short_limit = Kullanım sınırına ulaşıldı.
short_busy = Hesap meşgul.
short_no_account = Henüz boşta hesap yok.

post_limit = Fonsonun kullandığı hesap, kullanım sınırına ulaştı.

post_busy_account = Fonsonun kullandığı hesap başka yanıtlarla meşgul.

post_no_account_now = Bu mesajı alabilecek bir hesap henüz yok.

post_busy = { $computer ->
     [here] Bu bilgisayardaki bir hizmet başlatılıyor veya meşgul.
     [unnamed] O bilgisayardaki bir hizmet başlatılıyor veya meşgul.
    *[other] { $computer } bilgisayarındaki bir hizmet başlatılıyor veya meşgul.
}

post_models_withdrawn = CortexKit, elindeki model listesine artık güvenmiyor.

post_models_unchecked = { $computer ->
     [here] Bu bilgisayar şu anda model listesini kontrol edemiyor.
     [unnamed] O bilgisayar şu anda model listesini kontrol edemiyor.
    *[other] { $computer } şu anda model listesini kontrol edemiyor.
}

post_models_changed = Model listesi az önce değişti.

post_models_other = Model listesi şu anda kullanılamıyor.

post_files = Dosyalar gönderiliyor…

post_storage = { WORDS($device, -this-device-first) } şu anda hiçbir şey kaydedemiyor

post_storage_text = Mesaj kaydedilmeden gönderilemez.

post_restarting = Fonsoyu çalıştıran program yeniden başlatılıyor. Mesajınız programın hazır olmasını bekliyor.

post_vault = { $computer ->
     [here] Bu bilgisayardaki { -credential-vault } bölümüne şu anda ulaşılamıyor.
     [unnamed] O bilgisayardaki { -credential-vault } bölümüne şu anda ulaşılamıyor.
    *[other] { $computer } bilgisayarındaki { -credential-vault } bölümüne şu anda ulaşılamıyor.
}

post_waiting_asleep = Bu mesaj, { $recipient } uyanana kadar bekleyecek.

post_vault_blocked = { $computer ->
     [here] Bu bilgisayardaki { -credential-vault } kilitli veya hâlâ başlatılıyor.
     [unnamed] O bilgisayardaki { -credential-vault } kilitli veya hâlâ başlatılıyor.
    *[other] { $computer } bilgisayarındaki { -credential-vault } kilitli veya hâlâ başlatılıyor.
}

post_restore_wait = { $reason } Sohbet geri gelince mesajınız gönderilecek.

post_reply_wait = { $reason } Yanıt devam edince mesajınız gönderilecek.

post_spend_check = Bekliyor: harcamalarınız şu anda kontrol edilemiyor.

post_hub = Paylaşılan odanın bilgisayarı bekleniyor

post_taken_waits = { $computer ->
     [here] Mesaj şu anda bu bilgisayarda. { $recipient } mesajı ilk fırsatta alacak.
     [unnamed] Mesaj şu anda o bilgisayarda. { $recipient } mesajı ilk fırsatta alacak.
    *[other] Mesaj şu anda { $computer } bilgisayarında. { $recipient } mesajı ilk fırsatta alacak.
}

details_paused = Duraklatıldı
