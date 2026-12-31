access_add = “{ $name }” eklentisi eklensin mi?
access_asked_name = “{ $name }” adını istemişti.
access_can = Şunları yapabilecek:
access_give = “{ $name }” eklentisine daha fazla erişim verilsin mi?
access_give_part = { $module ->
    [aft] { -agent-foundational-toolkit } bölümüne daha fazla erişim verilsin mi?
    [astrocyte] { -spending-tracker } bölümüne daha fazla erişim verilsin mi?
    [basal] { -automations } bölümüne daha fazla erişim verilsin mi?
    [broca] { -model-runner } bölümüne daha fazla erişim verilsin mi?
    [callosum] { -connected-devices } bölümüne daha fazla erişim verilsin mi?
    [cerebellum] { -browser-and-computer-use } bölümüne daha fazla erişim verilsin mi?
    [cingulate] { -approvals } bölümüne daha fazla erişim verilsin mi?
    [ckbus] { -message-bus } bölümüne daha fazla erişim verilsin mi?
    [claustrum] { -credential-vault } bölümüne daha fazla erişim verilsin mi?
    [colliculus] { -voice-and-media } bölümüne daha fazla erişim verilsin mi?
    [core] { -cortexkit } yazılımına daha fazla erişim verilsin mi?
    [engram] { -backup-and-restore } bölümüne daha fazla erişim verilsin mi?
    [entorhinal] { -fonsos-and-projects } bölümüne daha fazla erişim verilsin mi?
    [fusiform] { -model-catalog } bölümüne daha fazla erişim verilsin mi?
    [inspect] { -process-inspector } bölümüne daha fazla erişim verilsin mi?
    [insula] { -usage-limits } bölümüne daha fazla erişim verilsin mi?
    [magic_context] { -context-and-memory-manager } bölümüne daha fazla erişim verilsin mi?
    [motor] { -remote-builds } bölümüne daha fazla erişim verilsin mi?
    [nats_hub] { -message-bus-hub } bölümüne daha fazla erişim verilsin mi?
    [nats_server] { -message-bus-server } bölümüne daha fazla erişim verilsin mi?
    [occipital] { -chat-views } bölümüne daha fazla erişim verilsin mi?
   *[other_service] { -unnamed-service(case: "dative") } daha fazla erişim verilsin mi?
    [plexus] { -service-connections } bölümüne daha fazla erişim verilsin mi?
    [prefrontal] { -agent-coordination } bölümüne daha fazla erişim verilsin mi?
    [striatum] { -ai-model-routing } bölümüne daha fazla erişim verilsin mi?
    [mcp] { -mcp-gateway } bölümüne daha fazla erişim verilsin mi?
    [synapse] { -local-ai-engine } bölümüne daha fazla erişim verilsin mi?
    [thalamus] { -third-party-harnesses } bölümüne daha fazla erişim verilsin mi?
    [wernicke] { -chat-bots } bölümüne daha fazla erişim verilsin mi?
}
access_give_unknown = “{ $name }” bölümüne daha fazla erişim verilsin mi?
access_list_all = Şu grupta hangi gizli bilgilerin bulunduğunu görmek (içeriklerini okumadan): “{ $name }”
access_list_one = Şu gizli bilginin var olduğunu, içeriğini okumadan görmek: “{ $name }”
access_nothing = Hiçbir erişim istemiyor. Daha sonra erişim verebilirsiniz.
access_read_all = Şu gruptaki tüm gizli bilgileri okumak: “{ $name }”
access_read_one = Şu gizli bilgiyi okumak: “{ $name }”
act_allow_revoked = Geri alınana kadar izin ver
another_computer = başka bir bilgisayar
asked_from = { $home ->
    [unnamed] İstek başka bir bilgisayardan geldi
   *[other] İstek { $home } bilgisayarından geldi
}
asker_not_yours = Sizin Fonsolarınızdan biri değil.
check_everywhere = tüm bilgisayarlarda
code_changed = Bu kart hazırlandığından beri bilgisayarda bir şey değişti. İşlemi, başlattığınız yerden yeniden başlatın.
code_decided = Bu istek zaten cevaplandı.
code_expired = Bu isteğin süresi doldu. Fonsonun yeniden istemesi gerekiyor.
code_grant_conflict = Başka bir izin bu izne engel oluyor. İzinler sayfasına bakın.
code_home_elsewhere = Gizli bilgiler başka bir bilgisayarda saklanıyor.
code_invalid = Bilgisayar onayı kabul etmedi. İsteğin süresi dolmuş veya istek zaten cevaplanmış olabilir.
code_key_unproven = { WORDS($device, -the-computer-first) }, { WORDS($device, -this-device-of) } onay anahtarını henüz doğrulamadı. Biraz sonra yeniden deneyin.
code_name_used = Başka bir eklenti zaten bu adı kullanıyor. İşlemi başka bir adla yeniden başlatın.
code_no_keys = { WORDS($device, -the-computer-on-first) } { WORDS($device, -this-device-of) } anahtarları henüz yok. Yeniden deneyin.
code_no_pairing = { WORDS($device, -the-computer-first) }, { WORDS($device, -this-device-of) } eşleştirmesini şu anda kontrol edemedi. Yeniden deneyin.
code_no_programs = { $home ->
    [unnamed] Bilgisayar henüz sudo parolalarını kabul etmiyor.
   *[other] { $home } henüz sudo parolalarını kabul etmiyor.
}
code_not_found = { WORDS($device, -the-computer-on-first) } ya böyle bir gizli bilgi yok ya da { WORDS($device, -this-device) } oradaki gizli bilgileri kullanmaya yetkili değil.
code_not_genuine = Bunu yalnızca Alfonso uygulamasının yayımlanmış bir sürümü onaylayabilir.
code_not_understood = Bilgisayar isteği kabul etmedi. Alfonso uygulamasının bu sürümü bilgisayardakiyle uyuşmuyor olabilir.
code_other = Bilgisayar isteği reddetti.
code_other_keys = { WORDS($device, -the-computer-on-first) } { WORDS($device, -this-device) } için başka anahtarlar kayıtlı. { WORDS($device, -this-device-first) } yeniden eşleştirilene kadar gizli bilgi kaydedemez ve gizli bilgilerin kullanılmasına onay veremez.
code_remote_setup = Bilgisayar, gizli bilgilerin hangi bilgisayarda saklandığını belirleyemiyor.
code_replaced = Kayıtlı anahtar değişti veya kaldırıldı.
code_revoking = Bilgisayar hâlâ başka izinleri geri alıyor. Biraz sonra yeniden deneyin.
code_setup = Bilgisayar, gizli bilgileri saklamak için henüz ayarlanmadı.
code_store = Bilgisayar bunu kaydedemedi. Hiçbir şey değişmedi. Yeniden deneyin.
code_sync_not_ready = { $home ->
    [unnamed] Bilgisayar, anahtarları henüz diğer bilgisayarlarınızla paylaşmıyor.
   *[other] { $home }, anahtarları henüz diğer bilgisayarlarınızla paylaşmıyor.
}
code_too_large = Bu, bilgisayarın kabul ettiğinden daha büyük.
covers_fonso = Yalnızca bu Fonso için geçerli, yardımcı ajanları için değil.
covers_what_asked = Yalnızca isteği gönderen için geçerli.
covers_worker = Yalnızca bu yardımcı ajan için geçerli.
covers_workers = Fonso ve tüm yardımcı ajanları için geçerli.
effect_change = Değiştirme
effect_read = Okuma
effect_send = Gönderme
expects_in_words = { $fonso ->
    [unnamed] Fonsonun beklediği sonuç
   *[other] { $fonso } adlı Fonsonun beklediği sonuç
}
far_text = { $asker ->
    [worker] { $fonso ->
        [unnamed] Siz izni geri alana kadar bir Fonsonun yardımcı ajanı, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
       *[other] Siz izni geri alana kadar { $fonso } için çalışan bir yardımcı ajan, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    }
   *[other] { $fonso ->
        [unnamed] Siz izni geri alana kadar bir Fonso, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
       *[other] Siz izni geri alana kadar { $fonso }, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    }
    [unknown_worker] Siz izni geri alana kadar bir yardımcı ajan, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    [unknown_fonso] Siz izni geri alana kadar { WORDS($device, -this-device-of) } tanımadığı bir Fonso, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    [program_on_home] { $home ->
        [unnamed] Siz izni geri alana kadar bilgisayardaki bir program, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
       *[other] Siz izni geri alana kadar { $home } bilgisayarındaki bir program, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    }
    [something_on_home] { $home ->
        [unnamed] Siz izni geri alana kadar bilgisayardaki bir şey, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
       *[other] Siz izni geri alana kadar { $home } bilgisayarındaki bir şey, “{ $secret }” adlı gizli bilgiyi kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    }
}
far_text_many = { $asker ->
    [worker] { $fonso ->
        [unnamed] Siz izni geri alana kadar bir Fonsonun yardımcı ajanı, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
       *[other] Siz izni geri alana kadar { $fonso } için çalışan bir yardımcı ajan, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    }
   *[other] { $fonso ->
        [unnamed] Siz izni geri alana kadar bir Fonso, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
       *[other] Siz izni geri alana kadar { $fonso }, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    }
    [unknown_worker] Siz izni geri alana kadar bir yardımcı ajan, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    [unknown_fonso] Siz izni geri alana kadar { WORDS($device, -this-device-of) } tanımadığı bir Fonso, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    [program_on_home] { $home ->
        [unnamed] Siz izni geri alana kadar bilgisayardaki bir program, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
       *[other] Siz izni geri alana kadar { $home } bilgisayarındaki bir program, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    }
    [something_on_home] { $home ->
        [unnamed] Siz izni geri alana kadar bilgisayardaki bir şey, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
       *[other] Siz izni geri alana kadar { $home } bilgisayarındaki bir şey, bu gizli bilgileri kullanabilecek. Bu, isteğin şu anda gerektirdiğinden daha fazla. İzni, İzinler sayfasında geri alabilirsiniz.
    }
}
far_title = Siz geri alana kadar geçerli
here_away = { $home ->
    [unnamed] Bilgisayara ulaşılamıyor.
   *[other] { $home } bilgisayarına ulaşılamıyor.
}
here_confirm = { $home ->
    [unnamed] Önce { WORDS($device, -the-computer-on) } { WORDS($device, -this-device-object) } onaylayın. O zamana kadar oradaki gizli bilgiler { WORDS($device, -this-device-from) } kullanılamaz. Orada “Bilgisayarlar” sayfasını açıp { WORDS($device, -this-device) } için kasa kullanımına izin verin veya aşağıdaki komutu çalıştırın.
   *[other] Önce { $home } bilgisayarında { WORDS($device, -this-device-object) } onaylayın. O zamana kadar oradaki gizli bilgiler { WORDS($device, -this-device-from) } kullanılamaz. Orada “Bilgisayarlar” sayfasını açıp { WORDS($device, -this-device) } için kasa kullanımına izin verin veya aşağıdaki komutu çalıştırın.
}
here_elsewhere = Bu istek, { WORDS($device, -this-device-with) } eşleştirilmemiş bir bilgisayarla ilgili. Bir bilgisayarda cevaplayın.
here_no_finger = Bunu onaylamak için { WORDS($device, -device-settings) } parmak izinizi veya yüzünüzü ekleyin. { WORDS($device, -this-device-on-first) } yalnızca { WORDS($device, -screen-lock) } yetmez.
here_no_lock = Bunu onaylamak için { WORDS($device, -this-device-on) } bir { WORDS($device, -screen-lock) } ayarlayın.
here_no_phones = { $home ->
    [unnamed] Bilgisayardaki kasa için telefon erişimi kapalı.
   *[other] { $home } bilgisayarındaki kasa için telefon erişimi kapalı.
}
here_no_sensor = { WORDS($device, -this-device-first) } bunu onaylayamıyor. Siz olduğunuzu doğrulamak için parmak iziniz veya yüzünüz gerekiyor, ama cihazda ikisi için de sensör yok. Başka bir cihazda onaylayın.
here_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) }, o bilgisayar için onay vermeye henüz ayarlanmadı. Yine de reddedebilirsiniz.
   *[other] { WORDS($device, -this-device-first) }, { $home } bilgisayarı için onay vermeye henüz ayarlanmadı. Yine de reddedebilirsiniz.
}
here_preparing = { $home ->
    [unnamed] { WORDS($device, -this-device-first) }, o bilgisayar için onay vermeye ayarlanıyor…
   *[other] { WORDS($device, -this-device-first) }, { $home } bilgisayarı için onay vermeye ayarlanıyor…
}
here_refused = { WORDS($device, -this-device-first) } bu kasa için onay veremez. Bir bilgisayar kullanın.
holder_automation = “{ $flow }” otomasyonu, sürüm { $version }
holder_computer = Her bilgisayar
holder_package = “{ $package }” paketi
holder_project = “{ $project }” projesindeki herkes
holder_fonso = { $workers ->
    [with_workers] { $fonso ->
        [unnamed] { WORDS($device, -this-device-of-first) } tanımadığı bir Fonso ve yardımcı ajanları
       *[other] { $fonso } ve yardımcı ajanları
    }
    [only] { $fonso ->
        [unnamed] Yalnızca { WORDS($device, -this-device-of) } tanımadığı bir Fonso, yardımcı ajanları hariç
       *[other] Yalnızca { $fonso }
    }
   *[other] { $fonso ->
        [unnamed] { WORDS($device, -this-device-of-first) } tanımadığı bir Fonso
       *[other] { $fonso }
    }
}
how_long = Geçerlilik süresi
install_runs_elsewhere = Başka bir bilgisayarda çalışır
install_runs_on = { $home ->
    [unnamed] Bilgisayarda çalışır
   *[other] { $home } bilgisayarında çalışır
}
install_says_itself = Kendisi hakkında söyledikleri
install_text = İzin verirseniz otomasyonun bu sürümü yüklenir. Otomasyon, kaldırılana veya sürümü değişene kadar listedeki her şeyi kullanabilir.
install_title = “{ $flow }” otomasyonu yüklensin mi?
install_version = Sürüm { $version }
key_basic = Bu token ile “{ $name }” adıyla oturum açılır
key_bearer = Anahtar, Authorization başlığında bearer token olarak gönderilir
key_header = Anahtar “{ $name }” başlığında gönderilir
key_json = Anahtar, JSON gövdesinde şu yerde gönderilir: “{ $name }”
key_place_unknown = Anahtar ağ isteğinin içinde gönderilir. Uygulama isteğin neresine ekleneceğini bilmiyor.
key_query = Anahtar “{ $name }” sorgu parametresinde gönderilir
lasts_day = Bir günlüğüne
lasts_hour = Bir saatliğine
lasts_hour_from_now = İzin verdikten sonra bir saatliğine
lasts_installed = Bu sürüm yüklü olduğu sürece
lasts_once = Bir kez
lasts_revoked = Siz geri alana kadar
lasts_until = Şu zamana kadar: { $time }
login_never_seen = Fonso parolayı hiçbir zaman görmez. Parolayı oturum açma formuna bilgisayar yazar.
login_pressed = Fonso parolayı hiçbir zaman görmez. Bilgisayar parolayı oturum açma formuna yazar ve oturum açma düğmesine basar.
login_presses = Bilgisayar oturum açma düğmesine de basar
neither_never_seen = Fonso bu gizli bilgileri hiçbir zaman görmez.
no_contradicts = Bu istek kendi içinde çelişiyor, bu yüzden isteğe izin verilemiyor. İsteği reddedin.
no_fonso = Bu istekte hangi Fonsonun onay istediği belirtilmemiş, bu yüzden isteğe izin verilemiyor.
no_hidden_value = Bu istekteki bir değer gizli ve { WORDS($device, -this-device) } bu değerin değişip değişmediğini anlayamıyor. Bu yüzden isteğe burada izin verilemiyor.
no_more_than_shown = Bu istekte, Alfonso uygulamasının bu sürümünün gösterebildiğinden fazlası var, bu yüzden isteğe burada izin verilemiyor.
no_needs_more = Bu istek için onayınızın yanında başka bir şey daha gerekiyor ve Alfonso uygulamasının bu sürümü bunu sizden isteyemiyor.
no_newer = Bu istek için Alfonso uygulamasının daha yeni bir sürümü gerekiyor. Uygulamayı güncelleyin veya isteği başka bir cihazda cevaplayın.
no_other_computer = Bu otomasyon başka bir bilgisayarda çalışmak üzere ayarlanmış, bu yüzden otomasyona burada izin verilemiyor.
no_other_vault = Bu istekte başka bir bilgisayarın kasası belirtilmiş, bu yüzden isteği yalnızca reddedebilirsiniz.
no_request_over = Bu isteğin süresi doldu. Fonsonun yeniden istemesi gerekiyor.
no_too_many = Bunun için { $count } imza gerekiyor. Bir bilgisayarda cevaplayın.
no_unreadable = Bu istek burada okunamıyor, bu yüzden isteğe izin verilemiyor.
no_words_unreadable = Bu otomasyonun kendisi hakkında söyledikleri okunamıyor, bu yüzden otomasyona burada izin verilemiyor.
nothing_allowed = Hiçbir şeye izin verilmedi. { $reason }
on_no_length = Seçili isteklerin ortak bir geçerlilik süresi yok. Diğerlerine izin verebilmek için birinin seçimini kaldırın.
on_none = İzin verebilmek için en az bir istek seçin.
on_not_usable = Bu istek değişti. Yeniden açın.
only_methods = Yalnızca { $methods } istekleri
open_settings = Ayarları aç
perm_sheet_on = Şurada geçerli: { $computers }
permission_install = Bu otomasyon yüklensin mi?
permission_install_use = Otomasyon yüklensin ve bu erişime izin verilsin mi?
permission_keep = Zaten verilmiş bu izin korunsun mu?
permission_many = Bu { $count } izin verilsin mi?
permission_many_install = Otomasyon yüklensin ve { $count } izin verilsin mi?
permission_many_keep = Zaten verilmiş bu { $count } izin korunsun mu?
permission_replaces = { $count ->
    [one] Daha önceki bir iznin yerine geçer
   *[other] Daha önceki { $count } iznin yerine geçer
}
permission_use = Bu erişime izin verilsin mi?
reach_only = { $home ->
    [unnamed] Yalnızca bilgisayarda
   *[other] Yalnızca { $home } bilgisayarında
}
resource_account = Hesap
resource_email = E-posta
resource_folder = Klasör
resource_host = Sunucu
resource_mail_domain = E-posta alan adı
resource_repository = Depo
resource_target = Hedef
resource_website = Web sitesi
secret_never_seen = Fonso gizli bilgiyi hiçbir zaman görmez. Gizli bilgiyi Fonsonun gönderdiği isteklere bilgisayar ekler.
secret_sent_only = Yalnızca şuraya gönderilir
secret_signs_in = Bilgisayar şurada oturum açar
secret_sudo_on = { $home ->
    [unnamed] Bilgisayardaki sudo programı kullanır
   *[other] { $home } bilgisayarındaki sudo programı kullanır
}
secrets_never_seen = Fonso onları hiçbir zaman görmez. Onları Fonsonun gönderdiği isteklere bilgisayar ekler.
settings_change = { $count ->
    [one] Bir CortexKit ayarında değişiklik
   *[other] { $count } CortexKit ayarında değişiklik
}

settings_changed_in_files = { $count ->
    [one] CortexKit dosyalarında bir ayar değiştirildi
   *[other] CortexKit dosyalarında { $count } ayar değiştirildi
}
settings_not_yet = { $count ->
    [one] Siz onaylayana kadar geçerli değil.
   *[other] Siz onaylayana kadar geçerli değiller.
}
settings_on = { $home ->
    [unnamed] Bilgisayardaki ayarlar
   *[other] { $home } bilgisayarındaki ayarlar
}
sign_settings_title = Bu ayar değişikliği onaylansın mı?
signed_cannot = Bu istek { WORDS($device, -this-device-on) } onaylanamıyor.
signed_changed = İstek değişti. Hiçbir şey gönderilmedi.
signed_check_clock = { WORDS($device, -this-device-of-first) } tarih ve saatini kontrol edin.
signed_delivery_over = Onayın bilgisayara ulaşması için tanınan süre geçti.
signed_not_verified = Onay doğrulanamadı. Hiçbir şey değiştirilmedi.
signed_permission_over = Bu iznin süresi doldu.
signed_tap_not_set_up = { $home ->
    [unnamed] Bu, bilgisayarda ayarlanamadı. Yeniden deneyin.
   *[other] Bu, { $home } bilgisayarında ayarlanamadı. Yeniden deneyin.
}
signed_vault_away = Kasaya zamanında ulaşılamadı. Hiçbir şeye izin verilmedi.
signed_vault_not_all = Kasa, bu otomasyon için gerekenlerin tümüne izin vermedi, bu yüzden otomasyon yüklenmedi.
signed_vault_refused = Kasa buna izin vermedi. Hiçbir şey değişmedi.
signed_wrong = İmzada bir sorun çıktı. Hiçbir şey gönderilmedi.
subject_ability = Yetenek
subject_bot = Bot
subject_connection = Bağlantı
subject_credential = Kayıtlı anahtar
subject_package = Paket
subject_secret = Gizli bilgi
thing_left_out = Dahil edilmedi. Bilgisayar buna izin vermeyecek.
thing_over = Bu isteğin süresi doldu.
undo_no = { $fonso ->
    [unnamed] Fonso bunun geri dönüşü olmadığını söylüyor
   *[other] { $fonso } bunun geri dönüşü olmadığını söylüyor
}
undo_unknown = { $fonso ->
    [unnamed] Fonso bunun geri alınıp alınamayacağını bilmiyor
   *[other] { $fonso } bunun geri alınıp alınamayacağını bilmiyor
}
undo_yes = { $fonso ->
    [unnamed] Fonso bunun geri alınabileceğini söylüyor
   *[other] { $fonso } bunun geri alınabileceğini söylüyor
}
unnamed_thing = { WORDS($device, -this-device-of-first) } kontrol edebileceği bir adı yok.
wants_login = { $site } sitesinde “{ $login }” adlı kayıtlı giriş bilgisiyle oturum açılsın mı?
wants_login_quoted_site = “{ $site }” sitesinde “{ $login }” adlı kayıtlı giriş bilgisiyle oturum açılsın mı?
wants_login_several = “{ $login }” adlı kayıtlı giriş bilgisiyle oturum açılsın mı?
wants_secret = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir Fonsonun yardımcı ajanı bir gizli bilgi kullanmak istiyor
       *[other] { $fonso } için çalışan bir yardımcı ajan bir gizli bilgi kullanmak istiyor
    }
   *[other] { $fonso ->
        [unnamed] Bir Fonso bir gizli bilgi kullanmak istiyor
       *[other] { $fonso } bir gizli bilgi kullanmak istiyor
    }
    [unknown_worker] Bir yardımcı ajan bir gizli bilgi kullanmak istiyor
    [unknown_fonso] { WORDS($device, -this-device-of-first) } tanımadığı bir Fonso bir gizli bilgi kullanmak istiyor
    [program_on_home] { $home ->
        [unnamed] Bilgisayardaki bir program bir gizli bilgi kullanmak istiyor
       *[other] { $home } bilgisayarındaki bir program bir gizli bilgi kullanmak istiyor
    }
    [something_on_home] { $home ->
        [unnamed] Bilgisayardaki bir şey bir gizli bilgi kullanmak istiyor
       *[other] { $home } bilgisayarındaki bir şey bir gizli bilgi kullanmak istiyor
    }
}
wants_secrets = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir Fonsonun yardımcı ajanı { $count } gizli bilgi kullanmak istiyor
       *[other] { $fonso } için çalışan bir yardımcı ajan { $count } gizli bilgi kullanmak istiyor
    }
   *[other] { $fonso ->
        [unnamed] Bir Fonso { $count } gizli bilgi kullanmak istiyor
       *[other] { $fonso } { $count } gizli bilgi kullanmak istiyor
    }
    [unknown_worker] Bir yardımcı ajan { $count } gizli bilgi kullanmak istiyor
    [unknown_fonso] { WORDS($device, -this-device-of-first) } tanımadığı bir Fonso { $count } gizli bilgi kullanmak istiyor
    [program_on_home] { $home ->
        [unnamed] Bilgisayardaki bir program { $count } gizli bilgi kullanmak istiyor
       *[other] { $home } bilgisayarındaki bir program { $count } gizli bilgi kullanmak istiyor
    }
    [something_on_home] { $home ->
        [unnamed] Bilgisayardaki bir şey { $count } gizli bilgi kullanmak istiyor
       *[other] { $home } bilgisayarındaki bir şey { $count } gizli bilgi kullanmak istiyor
    }
}
wants_ssh = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir Fonsonun yardımcı ajanı “{ $host }” sunucusunda oturum açmak istiyor
       *[other] { $fonso } için çalışan bir yardımcı ajan “{ $host }” sunucusunda oturum açmak istiyor
    }
   *[other] { $fonso ->
        [unnamed] Bir Fonso “{ $host }” sunucusunda oturum açmak istiyor
       *[other] { $fonso } “{ $host }” sunucusunda oturum açmak istiyor
    }
    [unknown_worker] Bir yardımcı ajan “{ $host }” sunucusunda oturum açmak istiyor
    [unknown_fonso] { WORDS($device, -this-device-of-first) } tanımadığı bir Fonso “{ $host }” sunucusunda oturum açmak istiyor
    [program_on_home] { $home ->
        [unnamed] Bilgisayardaki bir program “{ $host }” sunucusunda oturum açmak istiyor
       *[other] { $home } bilgisayarındaki bir program “{ $host }” sunucusunda oturum açmak istiyor
    }
    [something_on_home] { $home ->
        [unnamed] Bilgisayardaki bir şey “{ $host }” sunucusunda oturum açmak istiyor
       *[other] { $home } bilgisayarındaki bir şey “{ $host }” sunucusunda oturum açmak istiyor
    }
}
wants_program = { $home ->
    [unnamed] Bu isteğin hangi bilgisayarla ilgili olduğu burada bilinmiyor
   *[other] { $asker ->
        [worker] { $fonso ->
            [unnamed] Bir Fonsonun yardımcı ajanı { $home } bilgisayarında { $program } programını çalıştırmak istiyor
           *[other] { $fonso } için çalışan bir yardımcı ajan { $home } bilgisayarında { $program } programını çalıştırmak istiyor
        }
        [unknown_worker] Bir yardımcı ajan { $home } bilgisayarında { $program } programını çalıştırmak istiyor
        [unknown_fonso] { WORDS($device, -this-device-of-first) } tanımadığı bir Fonso { $home } bilgisayarında { $program } programını çalıştırmak istiyor
        [program_on_home] { $home } bilgisayarındaki bir program { $program } programını çalıştırmak istiyor
       *[other] { $fonso ->
            [unnamed] Bir Fonso { $home } bilgisayarında { $program } programını çalıştırmak istiyor
           *[other] { $fonso }, { $home } bilgisayarında { $program } programını çalıştırmak istiyor
        }
    }
}
program_gets_password = { $program }, “{ $password }” adlı parolayı alır. CortexKit, { $program } programının parolayla ne yaptığını denetleyemez.
program_path = Program
program_file = Asıl program dosyası
program_arguments = Argümanlar
program_no_arguments = Argümanlar: yok
program_computer = Bilgisayar
wants_sudo = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir Fonsonun yardımcı ajanı yönetici olarak bir komut çalıştırmak istiyor
       *[other] { $fonso } için çalışan bir yardımcı ajan yönetici olarak bir komut çalıştırmak istiyor
    }
   *[other] { $fonso ->
        [unnamed] Bir Fonso yönetici olarak bir komut çalıştırmak istiyor
       *[other] { $fonso } yönetici olarak bir komut çalıştırmak istiyor
    }
    [unknown_worker] Bir yardımcı ajan yönetici olarak bir komut çalıştırmak istiyor
    [unknown_fonso] { WORDS($device, -this-device-of-first) } tanımadığı bir Fonso yönetici olarak bir komut çalıştırmak istiyor
    [program_on_home] { $home ->
        [unnamed] Bilgisayardaki bir program yönetici olarak bir komut çalıştırmak istiyor
       *[other] { $home } bilgisayarındaki bir program yönetici olarak bir komut çalıştırmak istiyor
    }
    [something_on_home] { $home ->
        [unnamed] Bilgisayardaki bir şey yönetici olarak bir komut çalıştırmak istiyor
       *[other] { $home } bilgisayarındaki bir şey yönetici olarak bir komut çalıştırmak istiyor
    }
}
wants_sudo_as = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir Fonsonun yardımcı ajanı “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
       *[other] { $fonso } için çalışan bir yardımcı ajan “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
    }
   *[other] { $fonso ->
        [unnamed] Bir Fonso “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
       *[other] { $fonso } “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
    }
    [unknown_worker] Bir yardımcı ajan “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
    [unknown_fonso] { WORDS($device, -this-device-of-first) } tanımadığı bir Fonso “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
    [program_on_home] { $home ->
        [unnamed] Bilgisayardaki bir program “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
       *[other] { $home } bilgisayarındaki bir program “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
    }
    [something_on_home] { $home ->
        [unnamed] Bilgisayardaki bir şey “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
       *[other] { $home } bilgisayarındaki bir şey “{ $user }” kullanıcısı olarak bir komut çalıştırmak istiyor
    }
}
confirm_action = { $action ->
    [use_new] { $check_by ->
        [icon] Yeni ayarları kullan
        [then_verify] Yeni ayarları kimlik doğrulamasıyla kullan
       *[other] Yeni ayarları { WORDS($check_by, -check-method) } kullan
    }
    [approve] { $check_by ->
        [icon] Onayla
        [then_verify] Kimlik doğrulamasıyla onayla
       *[other] { WORDS($check_by, -check-method-first) } onayla
    }
    [allow_some] { $check_by ->
        [icon] { NUMBER($total) } istekten { NUMBER($selected) } tanesine izin ver
        [then_verify] { NUMBER($total) } istekten { NUMBER($selected) } tanesine kimlik doğrulamasıyla izin ver
       *[other] { $total } istekten { $selected } tanesine { WORDS($check_by, -check-method) } izin ver
    }
    [allow_both] { $check_by ->
        [icon] İkisine de izin ver
        [then_verify] İkisine de kimlik doğrulamasıyla izin ver
       *[other] İkisine de { WORDS($check_by, -check-method) } izin ver
    }
    [allow_all] { $check_by ->
        [icon] { $total } isteğin tümüne izin ver
        [then_verify] { $total } isteğin tümüne kimlik doğrulamasıyla izin ver
       *[other] { $total } isteğin tümüne { WORDS($check_by, -check-method) } izin ver
    }
    [allow_once] { $check_by ->
        [icon] Bir kez izin ver
        [then_verify] Kimlik doğrulamasıyla bir kez izin ver
       *[other] { WORDS($check_by, -check-method-first) } bir kez izin ver
    }
   *[allow] { $check_by ->
        [icon] İzin ver
        [then_verify] Kimlik doğrulamasıyla izin ver
       *[other] { WORDS($check_by, -check-method-first) } izin ver
    }
}
requester_label = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir Fonsonun yardımcı ajanı
       *[other] { $fonso } için çalışan bir yardımcı ajan
    }
   *[other] { $fonso ->
        [unnamed] Bir Fonso
       *[other] { $fonso }
    }
    [unknown_worker] Bir yardımcı ajan
    [unknown_fonso] { WORDS($device, -this-device-of-first) } tanımadığı bir Fonso
    [program_on_home] { $home ->
        [unnamed] Bilgisayardaki bir program
       *[other] { $home } bilgisayarındaki bir program
    }
    [something_on_home] { $home ->
        [unnamed] Bilgisayardaki bir şey
       *[other] { $home } bilgisayarındaki bir şey
    }
}
