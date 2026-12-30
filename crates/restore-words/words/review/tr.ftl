brought_back = { $computer ->
     [here] Bu bilgisayar geri yüklendi
     [unnamed] Bu bilgisayar geri yüklendi
    *[other] { $computer } bilgisayarı geri yüklendi
    }
choose = Bilgisayarın otomasyonları kapalı. Bunları yeniden açıp açmayacağınızı seçin.
off = Bilgisayarın otomasyonları kapalı.
zero = Yeniden açılacak otomasyon yok.
can_go_on_label = Devam edebilecek otomasyonlar
reminders_label = Kontrol edilecek hatırlatmalar
switch_back_on = { NUMBER($count) } otomasyonu yeniden aç
keep_all_off = Tümünü kapalı tut
done = Bitti
advice = Yeniden açarsanız şu andan itibaren devam ederler. Kaçırılan çalıştırmalar tekrarlanmaz. Otomasyonları daha sonra tek tek de açabilirsiniz.

changed = Son baktığınızdan beri durum değişti. Yeniden kontrol edin.
checking = Seçiminiz kontrol ediliyor.
confirmed_on = Seçim kaydedildi: Yeniden aç.
confirmed_off = Seçim kaydedildi: Tümünü kapalı tut.
unconfirmed = Hangi seçimin kaydedildiği doğrulanamadı.
check_again = Yeniden kontrol et
not_sent = Seçiminiz gönderilmedi.
refused = Bilgisayar seçiminizi kabul etmedi.

can_go_on_title = Devam edebilir
can_go_on_intro = { $computer ->
     [here] Bu bilgisayar geri yüklendiğinden beri kapalılar. Yeniden açarsanız şu andan itibaren devam ederler.
     [unnamed] Bu bilgisayar geri yüklendiğinden beri kapalılar. Yeniden açarsanız şu andan itibaren devam ederler.
    *[other] { $computer } bilgisayarı geri yüklendiğinden beri kapalılar. Yeniden açarsanız şu andan itibaren devam ederler.
    }
some_not_listed = { $count ->
     [1] Bu otomasyon burada gösterilemiyor. Düğme onu da yeniden açar.
    *[other] Burada { NUMBER($count) } otomasyondan yalnızca { NUMBER($shown) } tanesi gösterilebiliyor. Düğme { NUMBER($count) } otomasyonun tümünü yeniden açar.
    }
row_off = { $computer ->
     [here] Bu bilgisayar geri yüklendiğinden beri kapalı
     [unnamed] Bu bilgisayar geri yüklendiğinden beri kapalı
    *[other] { $computer } bilgisayarı geri yüklendiğinden beri kapalı
    }

reminders_intro = { $computer ->
     [here] Bu bilgisayar geri yüklenmeden önce gönderilmeleri gerekiyordu. Kendiliğinden tekrar gelmezler.
     [unnamed] Bu bilgisayar geri yüklenmeden önce gönderilmeleri gerekiyordu. Kendiliğinden tekrar gelmezler.
    *[other] { $computer } bilgisayarı geri yüklenmeden önce gönderilmeleri gerekiyordu. Kendiliğinden tekrar gelmezler.
    }
incomplete = Bu liste eksik.
reminder_named = { $agent } için hatırlatma · { $moment }
reminder = Hatırlatma · { $moment }
not_started = Yedekte başladığına dair kayıt yok. Eski bilgisayar hatırlatmayı daha sonra göndermiş olabilir.
started_unknown = Başladı, ancak yedekte sonuç yok. Hatırlatmayı zaten almış olabilirsiniz.
outcome_unknown = Yedek bu hatırlatmaya ne olduğunu göstermiyor.
