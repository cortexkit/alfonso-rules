a_computer = bir bilgisayar

a_computer_marked = { $mark } (adsız)

a_fonso = bir Fonso

a_fonso_first = Bir Fonso

a_service = adsız bir hizmet

a_service_first = Adsız bir hizmet

alone = { $name }

another_computer = Başka bir bilgisayar

another_computer_inside = başka bir bilgisayar

another_computer_marked = { $mark } (başka bilgisayar)

beside = { $left } · { $right }

comma = { $left }, { $right }

computer_unnamed = Adsız bilgisayar

holder_project = “{ $project }” projesindeki herkes

holder_unknown = Bilinmeyen Fonso

holder_with_workers = { $name } ve yardımcı ajanları

holder_with_workers_unknown = Bilinmeyen Fonso ve yardımcı ajanları

one_worker = { $fonso ->
    [unnamed] Bir Fonsonun yardımcı ajanlarından biri
   *[other] { $fonso } adlı Fonso’nun yardımcı ajanlarından biri
}

perm_a_project = Bir projedeki herkes

perm_again = Yeniden izin vermek…

perm_again_not = Buna yeniden izin verilemedi. Hâlâ izin verilmiyor.

perm_again_not_known = Buna yeniden izin verilip verilmediği bilinmiyor. Artık izin veriliyor olabilir. Sonucu listede göreceksiniz.

perm_again_not_reached = { $computer ->
    [unnamed] O bilgisayara ulaşılamadı. Orada buna hâlâ izin verilmiyor. Bilgisayar geri gelince yeniden deneyin.
   *[other] { $computer } bilgisayarına ulaşılamadı. Orada buna hâlâ izin verilmiyor. Bilgisayar geri gelince yeniden deneyin.
}

perm_again_pending = { $computer } bu yasağı henüz kaldırmadı. O zamana kadar buna hâlâ izin verilmiyor.

perm_all_computers = Tüm bilgisayarlarda

perm_also_allowed = Diğer bilgisayarların bildiği kadarıyla orada da izin veriliyor

perm_also_denied = Diğer bilgisayarların bildiği kadarıyla orada da izin verilmiyor

perm_also_ends = Şu izinler de sona erer:

perm_linked = Üstteki izin sona erdiğinde bu izinler de sona erer.

perm_linked_bot = Botun depoya erişimi sona erdiğinde bu izinler de sona erer.

perm_any_fonso = Herhangi bir Fonso

perm_ask_again = Buna yeniden izin verilsin mi?

perm_ask_cant_sign = Alfonso uygulamasının bu sürümü bunu onaylayamıyor. Bir bilgisayarda onaylayın.

perm_ask_changed = Bu kural bu arada değişti.

perm_ask_counts_again = Başka bir izin vermeme kararı engellemiyorsa daha önce izin verdikleriniz yeniden geçerli olur.

perm_ask_for = Kimin için: { $holder }

perm_ask_gone = Bu kural zaten kalkmış.

perm_ask_module_away = { $computer ->
    [unnamed] { $service }, o bilgisayarda yanıt vermiyor. Biraz sonra tekrar deneyin.
   *[other] { $service }, { $computer } bilgisayarında yanıt vermiyor. Biraz sonra tekrar deneyin.
}

perm_ask_must_ask = { $fonso } yeniden izin istemek zorunda kalacak.

perm_ask_must_ask_something = Bilgisayardaki bir şey yeniden izin istemek zorunda kalacak.

perm_ask_must_ask_unknown = Bir Fonso yeniden izin istemek zorunda kalacak.

perm_ask_must_ask_with_workers = { $fonso } ve yardımcı ajanları yeniden izin istemek zorunda kalacak.

perm_ask_must_ask_with_workers_unknown = Bir Fonso ve yardımcı ajanları yeniden izin istemek zorunda kalacak.

perm_ask_no_answer = { $computer ->
    [unnamed] O bilgisayara ulaşılamadı. Hiçbir şey değiştirilmedi.
   *[other] { $computer } bilgisayarına ulaşılamadı. Hiçbir şey değiştirilmedi.
}

perm_ask_not_before = Bu yasağın en erken kaldırılabileceği zaman: { $time }. Yasağı koyan cihazın saati yanlış.

perm_ask_not_ready = Bu yasak biraz sonra kaldırılabilir. Yeniden deneyin.

perm_ask_not_yet = Bu yasak henüz kaldırılamıyor. Yasağı koyan cihazın saati yanlış.

perm_ask_over = Bu soru zaten sona ermiş.

perm_ask_revoke = Bu izin geri alınsın mı?

perm_ask_will_ask = { $fonso } bir dahaki sefere size soracak.

perm_ask_will_ask_unknown = Bu kimin içinse, bir dahaki sefere size soracak.

perm_broad = Geniş erişim

perm_by_itself = Kendiliğinden sona erer

perm_changed = Bu arada bir değişiklik oldu, bu yüzden hiçbir şey yapılmadı. Yeniden bakın.

perm_checked_days = { $count ->
    [1] 1 gün önce kontrol edildi
   *[other] { NUMBER($count) } gün önce kontrol edildi
}

perm_checked_hours = { NUMBER($count) } sa önce kontrol edildi

perm_checked_minutes = { NUMBER($count) } dk önce kontrol edildi

perm_checked_now = Az önce kontrol edildi

perm_confirm = Onaylamak…

perm_confirm_all = Tümünü onaylamak…

perm_count = { $count ->
    [one] { NUMBER($count) } izin
   *[other] { NUMBER($count) } izin
}

perm_doesnt_count = Şu anda geçerli değil

perm_effect_unknown = Bu uygulama bunun neye izin verdiğini anlayamıyor

perm_elsewhere_not_known = { WORDS($device, -this-device-first) } bunun burada gösterilen bilgisayarlardan biri olup olmadığını bilmiyor.

perm_elsewhere_not_paired = O bilgisayar { WORDS($device, -this-device) } ile eşleştirilmemiş.

perm_elsewhere_not_paired_allowed = O bilgisayar { WORDS($device, -this-device) } ile eşleştirilmemiş. İzni o bilgisayarda geri alın.

perm_elsewhere_not_paired_refused = O bilgisayar { WORDS($device, -this-device) } ile eşleştirilmemiş. Bunu o bilgisayarda değiştirin.

perm_elsewhere_not_read = { WORDS($device, -this-device-first) } şu anda o bilgisayarı kontrol edemiyor.

perm_flows = Otomasyonlar

perm_heading_fonsos = Fonsolar

perm_heading_other = Diğer

perm_here_not_accepted = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } henüz o bilgisayardaki izinleri onaylamak için ayarlanmadı.
   *[other] { WORDS($device, -this-device-first) } henüz { $computer } bilgisayarındaki izinleri onaylamak için ayarlanmadı.
}

perm_installed = Yüklü eklenti

perm_intro = Fonsolarınızın size sormadan yapabilecekleri.

perm_keeps = Bu izin şu bilgisayarlarda kalır: { $computers }.

perm_latest = En geç { $time }

perm_left = { $computer ->
    [unnamed] { $other_computer ->
        [unnamed] O bilgisayarda kaldı. { $fonso } artık başka bir bilgisayarda çalışıyor.
       *[other] O bilgisayarda kaldı. { $fonso } artık { $other_computer } bilgisayarında çalışıyor.
    }
   *[other] { $other_computer ->
        [unnamed] { $computer } bilgisayarında kaldı. { $fonso } artık başka bir bilgisayarda çalışıyor.
       *[other] { $computer } bilgisayarında kaldı. { $fonso } artık { $other_computer } bilgisayarında çalışıyor.
    }
}

perm_mail_account = Hesap: { $address }

perm_mail_anyone = Herkes

perm_mail_anyone_at = Tüm { $site } adresleri

perm_mail_from = Gönderen: { $address }

perm_mail_replies = Yalnızca { $address } adresine gelen e-postalara yanıt

perm_mail_rule_id = Kural kimliği: { $id }

perm_mail_same = Başka bir kural da aynı görünüyor, ama o başka bir Google oturumunu kullanıyor.

perm_mail_sent_from = { $computer ->
    [unnamed] O bilgisayardan gönderilir
   *[other] { $computer } bilgisayarından gönderilir
}

perm_mail_sent_from_unknown = Başka bir bilgisayardan gönderilir

perm_mail_sent_from_unknown_with_id = Başka bir bilgisayardan gönderilir · { $id }

perm_mail_to = Alıcı: { $recipient }

perm_mail_unreadable = Gönderen ve alıcılar gösterilemiyor.

perm_needs_confirm = { $computer ->
    [unnamed] O bilgisayar için onayınız gerekiyor
   *[other] { $computer } bilgisayarı için onayınız gerekiyor
}

perm_no_match = “{ $query }” ile eşleşen izin yok

perm_no_matches = Eşleşen izin yok

perm_none = İzin yok.

perm_none_here = Burada listelenen izin yok.

perm_not_checked = Henüz kontrol edilmedi

perm_not_counting_yet = { $computer ->
    [unnamed] O bilgisayarda henüz geçerli değil
   *[other] { $computer } bilgisayarında henüz geçerli değil
}

perm_not_known = Bu iznin geri alınıp alınmadığı bilinmiyor. Hâlâ izin veriliyor olabilir.

perm_not_known_only = Bu iznin geri alınıp alınmadığı bilinmiyor.

perm_not_reached = { $computer ->
    [unnamed] O bilgisayara ulaşılamadı, bu yüzden orada hiçbir şey geri alınmadı.
   *[other] { $computer } bilgisayarına ulaşılamadı, bu yüzden orada hiçbir şey geri alınmadı.
}

perm_not_revoked = Bu izin geri alınamadı. Hâlâ izin veriliyor.

perm_not_revoked_only = Bu izin geri alınamadı.

perm_not_since = Son kontrol: { $time }

perm_not_verified = Hiçbir şey değiştirilmedi. Siz olduğunuzu doğrulama işlemi tamamlanmadı.

perm_note_from = İzinlerinin okunduğu zaman: { $time }.

perm_note_incomplete = { $service ->
    [unnamed] { $computer ->
        [unnamed] O bilgisayardaki adsız bir hizmetin bazı izinleri okunamadı. Okunana kadar geçerli olmazlar.
       *[other] { $computer } bilgisayarındaki adsız bir hizmetin bazı izinleri okunamadı. Okunana kadar geçerli olmazlar.
    }
   *[other] { $computer ->
        [unnamed] O bilgisayardaki { $service } hizmetinin bazı izinleri okunamadı. Okunana kadar geçerli olmazlar.
       *[other] { $computer } bilgisayarındaki { $service } hizmetinin bazı izinleri okunamadı. Okunana kadar geçerli olmazlar.
    }
}

perm_note_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } için o bilgisayardaki izinleri görme izni yok.
   *[other] { WORDS($device, -this-device-first) } için { $computer } bilgisayarındaki izinleri görme izni yok.
}

perm_note_not_kept = { $count ->
    [one] { $computer } yanıt verene kadar burada e-postayla ilgili { NUMBER($count) } kural eksik.
   *[other] { $computer } yanıt verene kadar burada e-postayla ilgili { NUMBER($count) } kural eksik.
}

perm_note_not_yet = { $computer } henüz yanıt vermedi

perm_note_off = { $computer ->
    [unnamed] { $service }, o bilgisayarda kapalı
   *[other] { $service }, { $computer } bilgisayarında kapalı
}

perm_note_off_from = Bu izinlerin okunduğu zaman: { $time }.

perm_note_quiet = { $computer ->
    [unnamed] O bilgisayar yanıt vermiyor
   *[other] { $computer } bilgisayarı yanıt vermiyor
}

perm_note_rows = { $count ->
    [one] { $computer ->
        [unnamed] { NUMBER($count) } izin gösterilemiyor. Bu izne o bilgisayarda bakın.
       *[other] { NUMBER($count) } izin gösterilemiyor. Bu izne { $computer } bilgisayarında bakın.
    }
   *[other] { $computer ->
        [unnamed] { NUMBER($count) } izin gösterilemiyor. Bu izinlere o bilgisayarda bakın.
       *[other] { NUMBER($count) } izin gösterilemiyor. Bu izinlere { $computer } bilgisayarında bakın.
    }
}

perm_note_silent = { $computer } yanıt vermiyor, bu yüzden izinleri burada listelenmiyor.

perm_note_silent_many = Şu bilgisayarlar yanıt vermediği için izinleri bu listede yok: { $computers }.

perm_note_starting = { $computer } hâlâ başlatılıyor, bu yüzden bazı izinleri burada eksik olabilir.

perm_note_starting_long = { $computer } henüz her şeyi başlatmadı, bu yüzden bazı izinleri burada eksik olabilir.

perm_note_unread = { $service ->
    [unnamed] { $computer ->
        [unnamed] O bilgisayarda adsız bir hizmetin nelere izin verdiği okunamadı, bu yüzden bunlar burada eksik olabilir.
       *[other] { $computer } bilgisayarında adsız bir hizmetin nelere izin verdiği okunamadı, bu yüzden bunlar burada eksik olabilir.
    }
   *[other] { $computer ->
        [unnamed] O bilgisayarda { $service } hizmetinin nelere izin verdiği okunamadı, bu yüzden bunlar burada eksik olabilir.
       *[other] { $computer } bilgisayarında { $service } hizmetinin nelere izin verdiği okunamadı, bu yüzden bunlar burada eksik olabilir.
    }
}

perm_note_unread_older = { $service ->
    [unnamed] { $computer ->
        [unnamed] O bilgisayarda adsız bir hizmetin nelere izin verdiği okunamadı, bu yüzden burada bu hizmet için gösterilenler güncel olmayabilir.
       *[other] { $computer } bilgisayarında adsız bir hizmetin nelere izin verdiği okunamadı, bu yüzden burada bu hizmet için gösterilenler güncel olmayabilir.
    }
   *[other] { $computer ->
        [unnamed] O bilgisayarda { $service } hizmetinin nelere izin verdiği okunamadı, bu yüzden burada bu hizmet için gösterilenler güncel olmayabilir.
       *[other] { $computer } bilgisayarında { $service } hizmetinin nelere izin verdiği okunamadı, bu yüzden burada bu hizmet için gösterilenler güncel olmayabilir.
    }
}

perm_nothing = Sorulmadan hiçbir şeye izin verilmiyor.

perm_on_computer = Bunu bir bilgisayarda değiştirin.

perm_only_on = { $computer ->
    [unnamed] Yalnızca o bilgisayar üzerinde
   *[other] Yalnızca { $computer } üzerinde
}

perm_others = Diğerleri

perm_pending = İznin geri alınması bekleniyor. Erişime hâlâ izin veriliyor olabilir.

perm_programs = Programlar

perm_reading = İzinler okunuyor…

perm_refused = İzin verilmedi

perm_removal_unreadable = Kaldırma işleminin ne durumda olduğu okunamıyor.

perm_removed_failed = { $computer ->
    [unnamed] O bilgisayarda kaldırıldı. Diğer bilgisayarlarda doğrulanamadı. Aşağıdaki listede hâlâ geçerli olduğu bilgisayarlarda da kaldırın.
   *[other] { $computer } bilgisayarında kaldırıldı. Diğer bilgisayarlarda doğrulanamadı. Aşağıdaki listede hâlâ geçerli olduğu bilgisayarlarda da kaldırın.
}

perm_removed_everywhere = Tüm bilgisayarlarda kaldırıldı.

perm_removed_here = { $computer ->
    [unnamed] O bilgisayarda kaldırıldı.
   *[other] { $computer } bilgisayarında kaldırıldı.
}

perm_removed_not_confirmed = { $computer ->
    [unnamed] O bilgisayarda kaldırıldı. Diğer bilgisayarlarda doğrulanamadı.
   *[other] { $computer } bilgisayarında kaldırıldı. Diğer bilgisayarlarda doğrulanamadı.
}

perm_removed_only_here = { $computer ->
    [unnamed] Yalnızca o bilgisayarda kaldırıldı.
   *[other] Yalnızca { $computer } bilgisayarında kaldırıldı.
}

perm_removing = { $computer ->
    [unnamed] O bilgisayarda kaldırıldı. Diğer bilgisayarlarda kaldırılıyor…
   *[other] { $computer } bilgisayarında kaldırıldı. Diğer bilgisayarlarda kaldırılıyor…
}

perm_revoke = Geri almak

perm_revoke_unreadable = Geri alma işleminin ne durumda olduğu okunamadı.

perm_revoked = Geri alındı

perm_revoked_everywhere = Tüm bilgisayarlarda geri alındı.

perm_revoked_everywhere_stopping = Tüm bilgisayarlarda geri alındı. Bu izni kullanan işler durduruluyor.

perm_revoked_failed = { $computer ->
    [unnamed] O bilgisayarda geri alındı. Diğer bilgisayarlarda doğrulanamadı. İzni, aşağıdaki listede hâlâ geçerli olduğu bilgisayarlarda da geri alın.
   *[other] { $computer } bilgisayarında geri alındı. Diğer bilgisayarlarda doğrulanamadı. İzni, aşağıdaki listede hâlâ geçerli olduğu bilgisayarlarda da geri alın.
}

perm_revoked_here = { $computer ->
    [unnamed] O bilgisayarda geri alındı.
   *[other] { $computer } bilgisayarında geri alındı.
}

perm_revoked_not_confirmed = { $computer ->
    [unnamed] O bilgisayarda geri alındı. Diğer bilgisayarlarda doğrulanamadı.
   *[other] { $computer } bilgisayarında geri alındı. Diğer bilgisayarlarda doğrulanamadı.
}

perm_revoked_only_here = { $computer ->
    [unnamed] Yalnızca o bilgisayarda geri alındı.
   *[other] Yalnızca { $computer } bilgisayarında geri alındı.
}

perm_revoked_stopping = Geri alındı. Bu izni kullanan işler durduruluyor.

perm_revoked_stopping_on = { $computer ->
    [unnamed] O bilgisayarda geri alındı. Bu izni kullanan işler durduruluyor.
   *[other] { $computer } bilgisayarında geri alındı. Bu izni kullanan işler durduruluyor.
}

perm_revoked_stopping_only_on = { $computer ->
    [unnamed] Yalnızca o bilgisayarda geri alındı. Bu izni kullanan işler durduruluyor.
   *[other] Yalnızca { $computer } bilgisayarında geri alındı. Bu izni kullanan işler durduruluyor.
}

perm_revoking = Geri alınıyor…

perm_revoking_elsewhere = { $computer ->
    [unnamed] O bilgisayarda geri alındı. Diğer bilgisayarlarda geri alınıyor…
   *[other] { $computer } bilgisayarında geri alındı. Diğer bilgisayarlarda geri alınıyor…
}

perm_says = { $computer }:

perm_search = İzinlerde ara

perm_services = CortexKit hizmetleri

perm_sheet_again = { $fonso } yeniden izin isteyebilsin mi?

perm_sheet_again_unknown = Bir Fonso yeniden sorabilsin mi?

perm_sheet_older = Orada bunun için daha eski bir izin varsa { $fonso } onu sormadan kullanabilir.

perm_sheet_older_unknown = Orada bunun için daha eski bir izin varsa size sorulmadan yeniden geçerli olur.

perm_sheet_again_yes = { $check_by ->
    [then_verify] Yeniden izin vermek ve ardından kimliğinizi doğrulamak
   *[other] { WORDS($check_by, -check-method-first) } yeniden izin vermek
}

perm_sheet_confirm_title = { $count ->
    [1] Bu izin onaylansın mı?
   *[other] Bu { NUMBER($count) } izin onaylansın mı?
}

perm_sheet_confirm_yes = { $check_by ->
    [then_verify] Onaylamak ve ardından kimliğinizi doğrulamak
   *[other] { WORDS($check_by, -check-method-first) } onaylamak
}

perm_sheet_goes_away_all = Bu yasak tüm bilgisayarlarınızda kalkar.

perm_sheet_goes_away_on = Bu yasak şu bilgisayarlarda kalkar: { $computers }.

perm_sheet_not_signed = { WORDS($device, -this-device-first) } imzalayamadığı için hiçbir şey değişmedi. Tekrar deneyin.

perm_sheet_scroll = Onaylamak için aşağı kaydırın

perm_sheet_scroll_again = Yeniden izin vermek için sona kadar kaydırın

perm_sheet_some = { NUMBER($count) } / { NUMBER($total) }

perm_sheet_whole_again = Bunlar birbirine bağlı, yalnızca hepsine birlikte yeniden izin verilebilir.

perm_sheet_whole_confirm = Bunlar birbirine bağlı, yalnızca hepsi birlikte onaylanabilir.

perm_signed_again = Gönderildi. Bilgisayarlarda uygulanması bekleniyor.

perm_signed_confirmed = { $computer ->
    [unnamed] Onaylandı. O bilgisayarda uygulanması bekleniyor.
   *[other] Onaylandı. { $computer } bilgisayarında uygulanması bekleniyor.
}

perm_signed_not_confirmed = { $computer ->
    [unnamed] Bu izin onaylanamadı. O bilgisayarda hâlâ geçerli değil.
   *[other] Bu izin onaylanamadı. { $computer } bilgisayarında hâlâ geçerli değil.
}

perm_signed_not_known = Bunun ulaşıp ulaşmadığı bilinmiyor. Alfonso bunu kendiliğinden yeniden göndermeyecek.

perm_signed_unsure = Bunun ulaşıp ulaşmadığı henüz bilinmiyor. Alfonso denemeye devam ediyor.

perm_state_active = Geçerli

perm_state_changing = Değiştiriliyor

perm_state_expired = Süresi doldu

perm_state_not_confirmed = Doğrulanmadı

perm_state_not_there_yet = Henüz ulaşmadı

perm_state_on = { $computer }: { $state }

perm_state_other = Durumu bilinmiyor

perm_state_pending = Kaldırılıyor

perm_state_queued = Bilgisayarı bekliyor

perm_state_refused = Reddedildi

perm_state_removed = Kaldırıldı

perm_state_replaced = Yerine başkası geçti

perm_state_revoking = Geri alınıyor

perm_still_allowed = Ulaşılamayan { $computers } üzerinde hâlâ izin veriliyor.

perm_still_counts = Bu kural { $computers } üzerinde, değişiklik orada onaylanana kadar geçerli kalır.

perm_still_counts_and_another = Bu kural { $computers } ve bir başka bilgisayar üzerinde, değişiklik bu bilgisayarlarda onaylanana kadar geçerli kalır.

perm_still_counts_another = Bu kural başka bir bilgisayarda, değişiklik orada onaylanana kadar geçerli kalır.

perm_still_not = { $computers ->
    [unnamed] Orada hâlâ izin verilmiyor: { $computers }.
   *[other] { $computers } üzerinde hâlâ izin verilmiyor.
}

perm_still_refused = Ulaşılamayan { $computers } üzerinde hâlâ izin verilmiyor.

perm_stopped_by = Engelleyen yasak: “{ $rule }”

perm_stopped_by_other = Başka bir kural engelliyor

perm_these_computers = Bu bilgisayarlarda

perm_time_over = Süresi doldu

perm_title = İzinler

perm_unavailable = { $computer } bunu şu anda yapamıyor, bu yüzden hiçbir şey değiştirilmedi. Daha sonra yeniden deneyin.

perm_until_worker = Bu yardımcı ajanın işi bitene kadar

perm_unread = { $service ->
    [unnamed] { $computer ->
        [unnamed] O bilgisayarda adsız bir hizmetin nelere izin verdiği okunamadı.
       *[other] { $computer } bilgisayarında adsız bir hizmetin nelere izin verdiği okunamadı.
    }
   *[other] { $computer ->
        [unnamed] O bilgisayarda { $service } hizmetinin nelere izin verdiği okunamadı.
       *[other] { $computer } bilgisayarında { $service } hizmetinin nelere izin verdiği okunamadı.
    }
}

perm_went_back = { $computer ->
    [unnamed] O bilgisayardaki izinler { DAY($date) } tarihli yedekten geri yüklendi. O zamandan beri geri aldığınız izinlerden bazıları yeniden geçerli olabilir.
   *[other] { $computer } bilgisayarındaki izinler { DAY($date) } tarihli yedekten geri yüklendi. O zamandan beri geri aldığınız izinlerden bazıları yeniden geçerli olabilir.
}

perm_went_back_dismiss = Kapatmak

perm_yes_again_all = Tüm bilgisayarlarda yeniden izin vermek

perm_yes_again_on = { $computer ->
    [unnamed] O bilgisayarda yeniden izin vermek
   *[other] { $computer } bilgisayarında yeniden izin vermek
}

perm_yes_again_these = Bu bilgisayarlarda yeniden izin vermek

perm_yes_all = Tüm bilgisayarlarda geri almak

perm_yes_on = { $computer ->
    [unnamed] O bilgisayarda geri almak
   *[other] { $computer } bilgisayarında geri almak
}

perm_yes_these = Bu bilgisayarlarda geri almak

perm_yours = Sizinkiler

state_with_reason = { $state } · { $reason }

the_computer = O bilgisayar
