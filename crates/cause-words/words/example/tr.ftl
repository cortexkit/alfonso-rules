answered_slowly = { $fonso }, { $project } içindeki bir yanıt için { $took } harcadı. { $project } büyük.
backup_away = { $computer ->
        [unnamed] Bilgisayarlarınızdan birine ulaşılamıyor.
       *[other] { $computer } bilgisayarına ulaşılamıyor.
    }
    .help = { $since ->
        [missing] Bilgisayarı açın.
       *[other] Bilgisayarı açın. En son şu gün oradaydı: { DAY($since) }, saat { $since }.
    }
files_changed = { $files ->
        [one] { $files } değişti.
       *[other] Şunlar değişti: { $files }.
    }
no_space = Diskte { $free } boş yer var, { $needed } gerekiyor.
    .help = Diskte yer açın.
refused = { $why ->
        [missing] { $company } reddetti: “{ $said }”
        [too_long] Metin { $model } için çok uzun. { $company } şöyle diyor: “{ $said }”
        [too_many] { $model } için çok fazla istek vardı. { $company } şöyle diyor: “{ $said }”
       *[other] { $company }, { $model } kullanımını reddetti: “{ $said }”
    }
spent = { $amount } tutarındaki sınır doldu.
    .help = Yeniden başlamasına kalan süre: { LEFT($ends) }.
    .short = Sınır doldu
two_keys_stored = { $count ->
        [missing] { $provider } için birkaç anahtar kayıtlı
        [2] { $provider } için iki anahtar kayıtlı
        [one] { $provider } için bir anahtar fazla kayıtlı
       *[other] { $provider } için { $count } anahtar kayıtlı
    } ve { $module } hangisinin kime ait olduğunu bilmiyor.
    .help = Kullanmadığınızı kaldırın.
    .short = Birkaç anahtar, tek sağlayıcı
wrong_setting = { $file } dosyasındaki bir ayarı { $program } tanımıyor.
    .help = Sorunun nerede olduğuna CortexKit baksın.

# Approval card phrases.
about_report = Rapor hakkında
allow_once = Bir kez izin ver
allow_over_limit = Sınırın { $amount } üzerine çıkmaya izin ver
allow_settings_change = { $count ->
    [1] { $plugin } için bir ayarın değiştirilmesine izin vermek
   *[other] { $plugin } için { $count } ayarın değiştirilmesine izin vermek
}
    .alone = { $count ->
        [1] { $plugin } için bir ayarın değiştirilmesine izin verilsin mi?
       *[other] { $plugin } için { $count } ayarın değiştirilmesine izin verilsin mi?
    }
always_allow_recipient = { $where ->
    [this_computer] Bu bilgisayarda { $recipient } adresine e-posta göndermeye her zaman izin ver
   *[signed_computers] { $recipient } adresine e-posta göndermeye her zaman izin ver
}
amount = { $amount }
calendar_heading = Takvimler
calendar_noun = takvim
card_count = { $count } takvim
card_ignored_optional = Devam edin.
card_names = { $names }
card_optional = { $folder ->
    [missing] Devam edin.
   *[other] { $folder } klasöründe devam edin.
}
card_quote = Şunu diyor: “{ $quote }”.
card_set = { WORDS($permissions, -example-permission) }
card_system = { $computer ->
        [here] bir mesaj göndermek
        [unnamed] bilgisayarlarınızdan birinde bir mesaj göndermek
       *[other] { $computer } bilgisayarında bir mesaj göndermek
    }
    .alone = { $computer ->
        [here] Bir mesaj gönderilsin mi?
        [unnamed] Bilgisayarlarınızdan birinde bir mesaj gönderilsin mi?
       *[other] { $computer } bilgisayarında bir mesaj gönderilsin mi?
    }
card_time = { $at }
choose_calendars = Takvim seçin
confirm_amount_over_limit = Günlük sınırın { $amount } üzerine çıkmayı onaylıyor musunuz?
daily = Günlük
daily_limit = Günlük sınır
dont_send = Gönderme
dry_run = Deneme çalıştırması
enter_one_use_password = Tek kullanımlık parola girin
hourly = Saatlik
interval = Aralık
may_send_more_mail = Bu rapor daha fazla e-posta gönderebilir.
not_now = Şimdi değil
over_daily_limit = Günlük sınır { $amount } aşılsın mı?
password_opens_for_this_command = Parola yalnızca bu komut için açılır.
report_interval = Rapor artık { $interval } arayla çalışır.
run_over_daily_limit = Bu çalıştırmanın bugünkü sınırı { $amount } aşmasına izin verilsin mi?
send = Gönder
send_email = E-posta gönder
send_one_email = { $recipient } adresine bir e-posta gönder
sudo_password = Sudo parolası
total_with_run = Bu çalıştırma dahil toplam
update_report = { $report } güncellensin mi?
version = Sürüm { $number }
wants_to_send_email = { $sender }, { $plugin } ile bir e-posta göndermek istiyor.
which_calendars_to_read = { $agent } hangi takvimleri okuyabilir?
