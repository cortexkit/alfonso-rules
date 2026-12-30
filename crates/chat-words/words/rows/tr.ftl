copy_card = Kopyala
approval_closed = Bu onay isteği artık beklemiyor.
ask_unavailable = Soru açılamıyor.
mark_message = Mesaj
mark_rooms = Odalar
mark_worker = İş teslim edildi
mark_worker_asks = Yardımcı ajan soruyor
mark_sidekick = Sidekick
mark_approval = Onay
mark_automation = Otomasyon
mark_ask = Size sorulan soru
mark_command = Komut
mark_notice = Duyuru
mark_mail = Yeni e-posta
delivery_woken = { $clock ->
    [missing] Uyandırıldı
   *[other] Uyandırıldı: { $clock }
}
delivery_arrived = { $clock ->
    [missing] Geldi
   *[other] Geldi: { $clock }
}
delivery_with_result = { $clock ->
    [missing] Bir sonuçla birlikte geldi
   *[other] Bir sonuçla birlikte geldi: { $clock }
}
event_asked = Soruldu: { $clock }
event_posted = Yazıldı: { $clock }
event_delivered = Teslim edildi: { $clock }
event_answered = Cevaplandı: { $clock }
event_requested = İstendi: { $clock }
event_sent = Gönderildi: { $clock }
message_changed_by = Değiştiren: { $modules }
notice_excerpt = Sohbette duyurunun yalnızca başı var.
notice_others = { $count ->
    [one] Bununla birlikte { $count } öğe daha geldi; ikisi de gösteriliyor.
   *[other] Bununla birlikte { $count } öğe daha geldi; hepsi gösteriliyor.
}
command_running = { $time ->
    [missing] Hâlâ çalışıyor
   *[other] Hâlâ çalışıyor · { $time } geçti
}
command_watch_matched = { $time ->
    [missing] Beklenen metin geldi · Hâlâ çalışıyor
   *[other] Beklenen metin geldi · Hâlâ çalışıyor · { $time } geçti
}
command_killed = { $time ->
    [missing] Zorla durduruldu
   *[other] { $time } sonra zorla durduruldu
}
command_timed_out = { $time ->
    [missing] Süresi dolunca durduruldu
   *[other] Süresi dolunca durduruldu · { $time } sürdü
}
command_failed = { $time ->
    [missing] Başarısız oldu
   *[other] Başarısız oldu · { $time } sürdü
}
command_ended = { $time ->
    [missing] Sona erdi
   *[other] Sona erdi · { $time } sürdü
}
command_exit = { $time ->
    [missing] Çıkış kodu: { $code }
   *[other] Çıkış kodu: { $code } · { $time } sürdü
}
command_output_cut = Kayıtta çıktının yalnızca son bölümü var.
woke_line = { $agent } uyandırıldı: { $clock }
call_stopped = Durduruldu
call_refused = Reddedildi
call_not_run = Çalıştırılmadı
call_no_answer = Yanıt yok
call_failed = Başarısız oldu
thinking = Düşünüyor
writing = Yazıyor
working = Çalışıyor
stretch_more = ve { NUMBER($count) } tür iş daha
ask_present_person = Size soruyor
ask_past_person = Size sordu
ask_stub_person = Size sordu: { $question }
ask_stub_fonso = { $recipient ->
    [missing] Başka bir Fonsoya sordu: { $question }
   *[other] { $recipient } adlı Fonsoya sordu: { $question }
}
stretch_arrived = { NUMBER($count) } öğe geldi
stretch_thought = Düşündü
