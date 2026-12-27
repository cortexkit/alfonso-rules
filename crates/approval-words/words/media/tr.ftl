media_a_day = Günde { $amount }
media_a_month = Ayda { $amount }
media_a_project = Bir proje
media_a_provider = { WORDS($device, -this-device-of) } tanımadığı bir sağlayıcı
media_a_sign_in = Bir oturum
media_a_workspace = Bir çalışma alanı
media_all = Üretilen tüm medya
media_ask_every_time = Her seferinde sor
media_asked_by = Neden soruluyor
media_cost = Maliyet
media_cost_short = Maliyet: { $amount }
media_default_ask = Medya bütçesi belirlenmemiş · Her seferinde sor (varsayılan)
media_estimate_short = Tahmini maliyet: { $amount } · Ayrılacak: { $reserved }
media_estimated_cost = Tahmini maliyet
media_everyone = Tüm Fonsolar
media_exceeds = { $allowances ->
    [0] { $limits ->
        [1] Bu istek bir harcama sınırını aşıyor.
       *[other] Bu istek { $limits } harcama sınırını aşıyor.
    }
    [1] { $limits ->
        [0] Bu istek bir medya bütçesini aşıyor.
        [1] Bu istek bir medya bütçesini ve bir harcama sınırını aşıyor.
       *[other] Bu istek bir medya bütçesini ve { $limits } harcama sınırını aşıyor.
    }
   *[other] { $limits ->
        [0] Bu istek { $allowances } medya bütçesini aşıyor.
        [1] Bu istek { $allowances } medya bütçesini ve bir harcama sınırını aşıyor.
       *[other] Bu istek { $allowances } medya bütçesini ve { $limits } harcama sınırını aşıyor.
    }
}
media_images = Resimler
media_left = { $amount } kaldı
media_may_cost_more = Sağlayıcı, ayrılan tutardan daha fazla ücret alabilir.
media_model = Model
media_fonso_label = { $fonso ->
    [unnamed] Bir Fonso
   *[other] { $fonso }
}
media_music = Müzik
media_one_off = Tek seferlik { $amount }
media_only_this_one = “Bir kez onayla” yalnızca bu istek için geçerlidir.
media_other = Diğer medya
media_speech = Seslendirme
media_spending_limit = Harcama sınırı
media_to_reserve = { $amount } · ayrılacak: { $reserved }
media_transcription = Yazıya dökme
media_unshown = { WORDS($device, -this-device-on-first) } gösterilemiyor
media_video = Video
media_wants = { $fonso ->
    [unnamed] Bir Fonso şunu oluşturmak istiyor: “{ $output }”
   *[other] { $fonso } şunu oluşturmak istiyor: “{ $output }”
}
media_wants_unnamed = { $fonso ->
    [unnamed] Bir Fonso medya oluşturmak istiyor
   *[other] { $fonso } medya oluşturmak istiyor
}
spending_for = { $fonso } için
