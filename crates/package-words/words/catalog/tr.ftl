quoted = “{ $text }”

beside = { $left } · { $right }

comma = { $left }, { $right }

cat_a_fonso = Bir Fonso

cat_a_fonso_inside = bir Fonso

cat_a_package = Bir paket

cat_a_project = Bir proje

cat_action_tools = Değiştirme araçları

cat_another_service = başka bir hizmet

cat_came_by_itself = Otomatik güncellendi: { DAY($date) }

cat_can_label = Yapabildikleri

cat_certified = Doğrulanmış CortexKit sürümü

cat_changes_label = Değiştirme

cat_check_incomplete = Son güncelleme kontrolünde paketlerin hepsine bakılmadı.

cat_check_invalid = Bir paket kaynağından gelen güncelleme listesi doğrulanamadı.

cat_check_no_registry = Bir yayıncı için paket kaynağı ayarlanmamış.

cat_check_other = Bir paket kaynağı okunamadı.

cat_check_toomany = Bir paket kaynağında, bilgisayarın bakabileceğinden daha fazla sürüm var.

cat_check_unreachable = Bir paket kaynağına ulaşılamadı.

cat_checking = Kontrol ediliyor…

cat_checksum = Sağlama toplamı

cat_chosen_unknown = Hangi sürümün seçili olduğu bilinmiyor

cat_computer_by_key = Bilgisayar · Anahtar { $key }

cat_computer_not_yet = { $computer ->
    [unnamed] Bilgisayar henüz yanıt vermedi.
   *[other] { $computer } henüz yanıt vermedi.
}

cat_computer_partial = Bilgisayarlardan gelen sonuçlar eksik.

cat_computer_refused = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) }, o bilgisayarda nelerin yüklü olduğunu göremiyor.
   *[other] { WORDS($device, -this-device-first) }, { $computer } bilgisayarında nelerin yüklü olduğunu göremiyor.
}

cat_computer_silent = { $computer ->
    [unnamed] Bilgisayar yanıt vermiyor.
   *[other] { $computer } yanıt vermiyor.
}

cat_computer_silent_at = { $computer ->
    [unnamed] Bilgisayar yanıt vermiyor. Şu zamanki durum gösteriliyor: { $time }.
   *[other] { $computer } yanıt vermiyor. Şu zamanki durum gösteriliyor: { $time }.
}

cat_computer_stale = Bazı bilgisayarların önceki sonuçları gösteriliyor.

cat_earlier_results = Bilgisayarlardan gelen önceki sonuçlar gösteriliyor.

cat_filter_abilities = Yetenekler

cat_filter_all = Tümü

cat_filter_flows = Otomasyonlar

cat_filter_memory_packs = Bellek paketleri

cat_filter_personas = Personalar

cat_filter_plugins = Eklentiler

cat_filter_skills = Beceriler

cat_here_label = Burada

cat_how_by_itself = Otomatik güncellenebilir

cat_kind_ability = Yetenek

cat_kind_flow = Otomasyon

cat_kind_memory_pack = Bellek paketi

cat_kind_package = Paket

cat_kind_persona = Persona

cat_kind_plugin = Eklenti

cat_kind_skill = Beceri

cat_label_publisher = Yayıncı

cat_latest_version = En yeni sürüm

cat_no_button_no_answer = Şu anda hiçbir bilgisayar yanıt vermiyor.

cat_no_button_no_computer = Paket yüklemek için bir bilgisayar ekleyin.

cat_no_button_not_listed = Bu paket artık katalogda yok.

cat_no_button_not_phone = Bilgisayarınızda CortexKit yazılımını güncelleyin. { WORDS($device, -this-device-first) } ancak o zaman paket yükleyebilir.

cat_no_button_not_understood = Bunu buradan yüklemek için Alfonso uygulamasını güncelleyin.

cat_no_button_old = Katalog yeniden okununca bu paketi yükleyebilirsiniz.

cat_no_button_unclear = Bilgisayarın yanıtı eksik, bu yüzden şu anda buradan hiçbir şey yüklenemez.

cat_no_match = Katalogda “{ $query }” ile eşleşen bir şey yok.

cat_not_found = Katalogda “{ $name }” yok.

cat_no_packages = Gösterilecek paket yok.

cat_not_in_use = Yüklü · Kullanılmıyor

cat_not_installed = Yüklü değil

cat_not_selected = Seçili değil

cat_on_computers = Bilgisayarlarınızda

cat_only_dependency = Yalnızca başka paketler gerektirdiği için burada

cat_package_unavailable = Paketin ayrıntıları gösterilemiyor.

cat_personal_on = { $computer ->
    [unnamed] O bilgisayarda kişisel kullanım
   *[other] { $computer } bilgisayarında kişisel kullanım
}

cat_personal_unknown = Bir bilgisayarda kişisel kullanım

cat_platform_other = Diğer

cat_public_partial = Katalog sonuçları eksik.

cat_public_reading = Katalog okunuyor…

cat_public_stale = Katalog yenilenemedi. Önceki sonuçlar gösteriliyor.

cat_public_unreachable = Kataloğa şu anda ulaşılamıyor.

cat_publisher_warning = Bu bir CortexKit paketi değil. Paketi { $publisher } yayınladı, tanıtımını da kendisi yazdı. CortexKit bu paketi incelemedi.

cat_read_tools = Okuma araçları

cat_reads_label = Okuma

cat_reason_access = Yeni erişim için onayınız gerekiyor

cat_reason_choices = Seçim yapmak gerekiyor

cat_reason_connection = Yeni bir bağlantı gerekiyor

cat_reason_incomplete = İnceleme tamamlanmadı

cat_reason_major = Büyük sürüm değişikliği

cat_reason_person = Bir kişi karar vermeli

cat_reason_publisher = Yayıncının onaylanması gerekiyor

cat_reason_removes = Bir paketi kaldırıyor

cat_reason_too_new = Şu zamandan sonra otomatik güncellenebilir: { $time }

cat_reason_tried = Zaten denendi

cat_removal_pending = Kaldırılmayı bekliyor

cat_remove_ability = Bu yeteneği bir bilgisayardaki Alfonso uygulamasından kaldırın.

cat_remove_on_computer = Bir bilgisayardaki Alfonso uygulamasında kaldırın.

cat_remove_persona = Bu personayı kaldırmadan önce şu Fonsolar için bilgisayardaki Alfonso uygulamasından başka bir persona seçin: { $people }.

cat_repository = Depo

cat_review_install = Yüklemeyi incele…

cat_review_on = { $computer ->
    [unnamed] O bilgisayarda incele…
   *[other] { $computer } bilgisayarında incele…
}

cat_review_update = Güncellemeyi incele…

cat_role = Rol

cat_role_base = Temel bellek

cat_role_fonsos = Fonsolar için

cat_role_other = Bu uygulama, paketin rolünü bilmiyor.

cat_role_project = Projeler için

cat_row_changes = Değiştirme: { NUMBER($count) }

cat_row_reads = Okuma: { NUMBER($count) }

cat_search = Katalogda ara

cat_section_find = Eklenti bulun

cat_section_in_use = Kullanılıyor

cat_selected = Seçili

cat_selected_versions = Seçili: { $version }

cat_selection_unknown = Seçim durumu bildirilmedi

cat_show_all = Tümünü göster ({ NUMBER($count) })

cat_state_needs_approval = Onay gerekiyor

cat_state_not_available = Kullanılamıyor

cat_state_not_ready = Henüz hazır değil

cat_state_offline = Çevrimdışı

cat_state_ready = Kullanıma hazır

cat_state_unknown = Durumu bilinmiyor

cat_switch_access = CortexKit güncellemeleri erişimi genişletebilir. Diğer yayıncıların güncellemeleri erişimi genişletemez ve o bilgisayarda önceden onay ister.

cat_switch_checking = Ayar kontrol ediliyor…

cat_switch_elsewhere = Değiştirilmedi. Bu ayarı önce başka bir cihaz değiştirdi.

cat_switch_not_changed = Değiştirilmedi.

cat_switch_not_ready = Değiştirilmedi. Bilgisayarlar henüz birbirine bağlı değil. Biraz sonra yeniden deneyin.

cat_switch_not_verified = Değiştirilmedi. Siz olduğunuzu doğrulama işlemi tamamlanmadı.

cat_switch_scope = Tüm bilgisayarlar için geçerlidir. Güncellemeler, yayınlandıktan 24 saat sonra yüklenebilir.

cat_switch_title = Otomatik paket güncellemeleri

cat_switch_unavailable = Ayar okunamıyor

cat_switch_unconfirmed = Ayarın değişip değişmediğini doğrulayamadık.

cat_there_at = Şu zamanki durum gösteriliyor: { $time }

cat_title = Katalog

cat_tools_from_server = Araçları kendi sunucusundan gelir

cat_tools_later = İşlemler, bağlantı kurduğunuzda listelenir.

cat_topic_ai_models = Yapay zekâ modelleri

cat_topic_browser = Tarayıcı ve masaüstü

cat_topic_calendar = Takvim

cat_topic_code = Kod

cat_topic_communication = Mesajlar ve e-posta

cat_topic_data = Veriler

cat_topic_design = Tasarım

cat_topic_documents = Belgeler ve dosyalar

cat_topic_finance = Para

cat_topic_infrastructure = Sunucular ve bulut

cat_topic_lifestyle = Günlük yaşam

cat_topic_media = Fotoğraf, video ve müzik

cat_topic_meetings = Toplantılar

cat_topic_observability = İzleme

cat_topic_other = Diğer

cat_topic_sales = Satış ve pazarlama

cat_topic_search = Arama ve araştırma

cat_topic_tasks = Görevler ve projeler

cat_trouble_chosen = Oradaki seçim bu arada değişti. Bir sonraki deneme yeni seçim için yapılacak.

cat_trouble_other = Bu paket orada henüz hazır değil. Otomatik olarak yeniden denenecek.

cat_trouble_other_package = { $package } paketi o bilgisayarda henüz hazır değil. Bilgisayar otomatik olarak yeniden deneyecek.

cat_trouble_publisher = Yayıncı orada henüz onaylanmadı.

cat_trouble_refused = { $service } bu paketi kabul etmedi. Otomatik olarak yeniden denenecek.

cat_trouble_refused_package = { $service } bölümü { $package } paketini kabul etmedi. Bilgisayar otomatik olarak yeniden deneyecek.

cat_trouble_refused_unknown = Bir hizmet bu paketi kabul etmedi. Otomatik olarak yeniden denenecek.

cat_trouble_refused_unknown_package = Bir hizmet { $package } paketini kabul etmedi. Bilgisayar otomatik olarak yeniden deneyecek.

cat_trouble_registry = Paket kaynağı zamanında yanıt vermedi. Otomatik olarak yeniden denenecek.

cat_trouble_silent = { $service } bu paketle ilgili yanıt vermedi. Otomatik olarak yeniden denenecek.

cat_trouble_silent_package = { $service } bölümü { $package } paketiyle ilgili soruya yanıt vermedi. Bilgisayar otomatik olarak yeniden deneyecek.

cat_trouble_silent_unknown = Bir hizmet bu paketle ilgili yanıt vermedi. Otomatik olarak yeniden denenecek.

cat_trouble_silent_unknown_package = Bir hizmet { $package } paketiyle ilgili soruya yanıt vermedi. Bilgisayar otomatik olarak yeniden deneyecek.

cat_trouble_unclear = { $service } kullanılamayan bir yanıt verdi. Otomatik olarak yeniden denenecek.

cat_trouble_unclear_package = { $service } bölümünün { $package } paketiyle ilgili yanıtı kullanılamadı. Bilgisayar otomatik olarak yeniden deneyecek.

cat_trouble_unclear_unknown = Bir hizmet kullanılamayan bir yanıt verdi. Otomatik olarak yeniden denenecek.

cat_trouble_unclear_unknown_package = Bir hizmetin { $package } paketiyle ilgili yanıtı kullanılamadı. Bilgisayar otomatik olarak yeniden deneyecek.

cat_turn_on_for = Bir Fonso için aç…

cat_turn_on_title = Bir Fonso için aç

cat_update_available = Güncelleme var

cat_update_unknown = Daha yeni bir sürüm olup olmadığı bilinmiyor

cat_update_version = Güncelleme var · { $version }

cat_use_unknown = Kullanımı bilinmiyor

cat_used_at_least = En azından { $fonso } kullanıyor

cat_used_at_least_fonsos = { $count ->
    [one] En az { NUMBER($count) } Fonso kullanıyor
   *[other] En az { NUMBER($count) } Fonso kullanıyor
}

cat_used_at_least_fonsos_and_projects = { $projects ->
    [one] En az { NUMBER($fonsos) } Fonso ve { NUMBER($projects) } proje kullanıyor
   *[other] En az { NUMBER($fonsos) } Fonso ve { NUMBER($projects) } proje kullanıyor
}

cat_used_at_least_name_and_projects = { $count ->
    [one] En azından { $fonso } ve { NUMBER($count) } proje kullanıyor
   *[other] En azından { $fonso } ve { NUMBER($count) } proje kullanıyor
}

cat_used_at_least_one_fonso_and_projects = { $count ->
    [one] En az 1 Fonso ve { NUMBER($count) } proje kullanıyor
   *[other] En az 1 Fonso ve { NUMBER($count) } proje kullanıyor
}

cat_used_at_least_projects = { $count ->
    [one] En az { NUMBER($count) } proje kullanıyor
   *[other] En az { NUMBER($count) } proje kullanıyor
}

cat_used_by = { $fonso } kullanıyor

cat_used_by_fonsos = { $count ->
    [one] { NUMBER($count) } Fonso kullanıyor
   *[other] { NUMBER($count) } Fonso kullanıyor
}

cat_used_by_fonsos_and_projects = { $projects ->
    [one] { NUMBER($fonsos) } Fonso ve { NUMBER($projects) } proje kullanıyor
   *[other] { NUMBER($fonsos) } Fonso ve { NUMBER($projects) } proje kullanıyor
}

cat_used_by_name_and_projects = { $count ->
    [one] { $fonso } ve { NUMBER($count) } proje kullanıyor
   *[other] { $fonso } ve { NUMBER($count) } proje kullanıyor
}

cat_used_by_one_fonso_and_projects = { $count ->
    [one] 1 Fonso ve { NUMBER($count) } proje kullanıyor
   *[other] 1 Fonso ve { NUMBER($count) } proje kullanıyor
}

cat_used_by_projects = { $count ->
    [one] { NUMBER($count) } proje kullanıyor
   *[other] { NUMBER($count) } proje kullanıyor
}

cat_version_label = Sürüm { $version }

cat_version_published = { $version }, yayın tarihi: { DAY($date) }

cat_waiting_for_services = { $services } bekleniyor

cat_works_on = Uyumlu sistemler
