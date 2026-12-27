account_deletion_pending = { $at ->
        [missing] { -cortexkit } hesabınız silinmeyi bekliyor.
       *[other] { -cortexkit } hesabınız silinmeyi bekliyor. Hesabın silineceği en erken tarih: { DAY($at) }.
    }
    .help = Hesabınızı korumak istiyorsanız silmeyi durdurun.
account_has_no_password = { $computer ->
        [here] Bu bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
        [unnamed] O bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
       *[other] { $computer } bilgisayarındaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
    }
    .help = Kullanıcı hesabı için bir parola belirleyin, sonra yeniden deneyin.
administrator_needed = { $computer ->
        [here] Bu bilgisayardaki kullanıcı hesabınızın bu değişikliği yapma izni yok.
        [unnamed] O bilgisayardaki kullanıcı hesabınızın bu değişikliği yapma izni yok.
       *[other] { $computer } bilgisayarındaki kullanıcı hesabınızın bu değişikliği yapma izni yok.
    }
    .help = Kurulumu, bilgisayarda yönetici hesabı olan biri tamamlayabilir.
agent_bad_command = Tanılama asistanı şu anda bunu yapamıyor.
agent_busy = Tanılama asistanı hâlâ yanıt yazıyor.
    .help = Yanıtı bekleyin veya durdurun.
agent_failed = Tanılama asistanı devam edemedi.
    .help = Hâlâ yardıma ihtiyacınız varsa onunla yeni bir konuşma başlatın.
agent_provider_failed = Yapay zekâ sağlayıcısı, tanılama asistanına sorduğunuz soruya yanıt vermedi.
    .help = Daha sonra yeniden deneyin.
agent_setup_failed = Tanılama asistanı yüklenemedi.
    .help = İnternet bağlantısını kontrol edin, sonra yeniden deneyin.
agent_sign_in_failed = Tanılama asistanı yeni oturumu kullanamadı.
    .help = Hesabın veya anahtarın doğru olduğundan emin olun, sonra yeniden deneyin.
agent_sign_in_needed = Tanılama asistanının kendine ait bir oturumu olması gerekiyor.
    .help = Onun için oturum açın veya ona bir API anahtarı verin.
already_opened = Kurulum, uygulamayı bir kez açtı ve onu ikinci kez denetleyemez.
    .help = Uygulamayı kendiniz açın.
app_being_placed = Uygulamanın yeni sürümü şu anda yükleniyor.
app_changed = { $app ->
        [missing] Bir uygulama, yüklendikten sonra değiştirilmiş.
       *[other] { $app } uygulaması, yüklendikten sonra değiştirilmiş.
    }
    .help = Kurulumu yeniden çalıştırın. Doğru uygulamayı geri getirir.
app_did_not_open = Uygulama denetimden geçti ama açılmadı.
    .help = Bir kez daha açmayı deneyin.
app_files_differ = Uygulamanın dosyaları, indirilip denetlenen dosyalarla aynı değil. Bu yüzden uygulama açılmadı.
    .help = Uygulamayı açmadan önce kurulumu yeniden çalıştırın. Doğru uygulamayı geri getirir.
app_is_open = Uygulama veya onun bir parçası hâlâ çalışıyor, bu yüzden yeni sürüm henüz yüklenmedi.
    .help = Uygulamadan çıkın. Yeni sürüm ondan sonra yüklenebilir.
app_link_changed = { $app ->
        [missing] Bir uygulama artık, yüklenen programdan başka bir programı açıyor.
       *[other] { $app } uygulaması artık, yüklenen programdan başka bir programı açıyor.
    }
    .help = Kurulumu yeniden çalıştırın. Doğru uygulamayı geri getirir.
app_missing = { $app ->
        [missing] Yüklenmiş bir uygulama artık yerinde yok.
       *[other] { $app } uygulaması yüklenmişti ama artık yerinde yok.
    }
    .help = Kurulumu yeniden çalıştırın. Doğru uygulamayı geri getirir.
app_not_placed = Uygulamanın yeni sürümü indirildi ama yüklenemedi.
    .help = Güncellemeyi yeniden başlatın.
app_only = Güvenlik düzeyi, bilgisayarlarınızı bu yolla birleştirmenize izin vermiyor.
    .help = Alfonso uygulamasında yapın.
app_state_unknown = Uygulamanın açık olup olmadığı anlaşılamadı, bu yüzden güncelleme ona dokunmadı.
    .help = Uygulamanın yeni sürümü bir sonraki güncellemeyle gelir.
approval_timed_out = “Siz olduğunuzu doğrulayın” sorusuna zamanında cevap verilmedi.
    .help = Yeniden deneyin ve soruyu cevaplayın.
approved_settings_unreadable = { -cortexkit } onayladığınız ayarları okuyamıyor.
    .help = Ayarları yeniden onaylayın.
asked_too_often = “Siz olduğunuzu doğrulayın” sorusuna az önce hayır cevabı verildi, bu yüzden bir sonraki soru için beklemek gerekiyor.
    .help = { $wait ->
        [missing] Biraz sonra yeniden deneyin.
       *[other] { $wait } sonra yeniden deneyin.
    }
backup_not_possible = { -cortexkit } güncellemeden önce yedek alamadı, bu yüzden hiçbir şey güncellenmedi.
    .help = Yedek almadan güncellemeye karar vermeden önce diskin dolu olup olmadığına bakın.
bad_args = Bu { -cortexkit } sürümü isteği anlamıyor, bu yüzden bilgisayarlarınızı birleştiremiyor.
    .help = { -cortexkit } yazılımını güncelleyin.
bootstrap_release_mismatch = Bu kurulum programı, yüklemesi gereken { -cortexkit } sürümüne uygun değil.
    .help = En yeni kurulum programını indirip onu başlatın.
cancel_hub_unavailable = Ana bilgisayarınızla bağlantı olmadığı için birleştirme henüz iptal edilemiyor.
    .help = Biraz sonra yeniden deneyin.
cancel_unconfirmed = Birleştirmenin iptal edilip edilmediği belli değil.
    .help = Yeniden denemeden önce hangi ana bilgisayarı kullandığınıza bakın.
cancel_verify_declined = Siz olduğunuz doğrulanmadığı için birleştirme iptal edilmedi.
    .help = İptal etmek istiyorsanız yeniden deneyin ve soruyu cevaplayın.
cancel_verify_unavailable = { $computer ->
        [here] “Siz olduğunuzu doğrulayın” sorusu bu bilgisayarda gösterilemedi, bu yüzden birleştirme iptal edilmedi.
        [unnamed] “Siz olduğunuzu doğrulayın” sorusu o bilgisayarda gösterilemedi, bu yüzden birleştirme iptal edilmedi.
       *[other] “Siz olduğunuzu doğrulayın” sorusu { $computer } bilgisayarında gösterilemedi, bu yüzden birleştirme iptal edilmedi.
    }
    .help = O bilgisayarın başındayken yeniden deneyin.
cannot_verify = { $computer ->
        [here] “Siz olduğunuzu doğrulayın” sorusu bu bilgisayarda gösterilemedi, bu yüzden hiçbir şey onaylanmadı.
        [unnamed] “Siz olduğunuzu doğrulayın” sorusu o bilgisayarda gösterilemedi, bu yüzden hiçbir şey onaylanmadı.
       *[other] “Siz olduğunuzu doğrulayın” sorusu { $computer } bilgisayarında gösterilemedi, bu yüzden hiçbir şey onaylanmadı.
    }
    .help = Yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
check_diagnostic = { $module ->
        [missing] Denetim, destek istediğinizde işe yarayabilecek ayrıntılar kaydetti.
       *[other] Denetim, { $module } hakkında, destek istediğinizde işe yarayabilecek ayrıntılar kaydetti.
    }
check_failed = { $module ->
        [missing] Denetimin bir kısmı tamamlanamadı.
       *[other] { $module } denetimi tamamlanamadı.
    }
    .help = { -cortexkit } kendini bir kez daha denetlesin. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
check_skipped = { $module ->
        [missing] Denetimin bir kısmı eksik kaldı.
       *[other] { $module } denetimi eksik kaldı.
    }
check_timed_out = { $module ->
        [missing] Denetimin bir kısmı çok uzun sürdü.
       *[other] { $module } denetimi çok uzun sürdü.
    }
    .help = Biraz sonra { -cortexkit } kendini bir kez daha denetlesin.
ckni = Bilgisayarlarınızı birleştirmek için sizin cevaplarınız gerekiyor, bu program ise size soru soramıyor.
    .help = Alfonso uygulamasında yapın.
computer_not_supported = { -cortexkit } bu tür bilgisayarlar için sunulmuyor.
computer_unavailable = { $computer ->
        [missing] O bilgisayara ulaşılamıyor. Kapalı, uykuda veya çevrim dışı olabilir.
        [unnamed] O bilgisayara ulaşılamıyor. Kapalı, uykuda veya çevrim dışı olabilir.
       *[other] { $computer } bilgisayarına ulaşılamıyor. Kapalı, uykuda veya çevrim dışı olabilir.
    }
    .help = Açık ve bağlı olduğundan emin olun, ardından yeniden deneyin.
contents_unread = { $computer ->
        [here] { -cortexkit } bu bilgisayarda hangi Fonsoların ve projelerin olduğunu öğrenemedi.
        [unnamed] { -cortexkit } o bilgisayarda hangi Fonsoların ve projelerin olduğunu öğrenemedi.
       *[other] { -cortexkit } { $computer } bilgisayarında hangi Fonsoların ve projelerin olduğunu öğrenemedi.
    }
    .help = Biraz sonra yeniden deneyin.
daemon_busy = { -cortexkit } hizmeti çalışıyor ama zamanında yanıt vermedi.
    .help = Biraz sonra { -cortexkit } kendini bir kez daha denetlesin.
daemon_connection_lost = Denetim sırasında { -cortexkit } hizmetiyle bağlantı koptu.
    .help = { -cortexkit } kendini bir kez daha denetlesin.
daemon_cpu_high = { -cortexkit } hizmeti işlemciyi her zamankinden çok meşgul ediyor. Bir şey yapmanız gerekmiyor.
daemon_not_answering = { -cortexkit } hizmeti yanıt vermiyor.
    .help = Hizmeti yeniden başlatın. Sorun sürerse cortexkit.io/support adresinden yardım isteyin.
daemon_override_not_answering = Bu denetim için seçilen { -cortexkit } hizmeti yanıt vermiyor.
    .help = Doğru hizmetin seçildiğinden emin olun.
declined = Siz olduğunuz doğrulanmadığı için bilgisayarlarınız birleştirilmedi.
    .help = Yeniden deneyin ve soruyu cevaplayın.
devices_unavailable = { -connected-devices } yanıt vermediği için eşleştirilmiş bilgisayarlarınız henüz gösterilemiyor.
    .help = Biraz sonra yeniden deneyin.
disk_low_space = { $free ->
        [missing] { -cortexkit } için kullanılan disk neredeyse dolu.
       *[other] { -cortexkit } için kullanılan disk neredeyse dolu. Kalan boş yer: { $free }.
    }
    .help = Biraz yer açın.
disk_too_full = { $needed ->
        [missing] Diskte yeterli boş yer yok.
       *[other] Diskte yeterli boş yer yok. Gereken yer: { $needed }.
    }
    .help = Biraz yer açın, sonra yeniden deneyin.
doctor_context_refused = Denetim, kendisine verilen ek bilgileri kullanamadı.
    .help = { -cortexkit } bu bilgiler olmadan kendini denetlesin.
doctor_nested_fix_refused = Tanılama asistanı bu onarımı kendisi başlatamaz.
    .help = { -cortexkit } kendini bir kez daha denetlesin, siz de onarımı orada seçin.
doctor_usage = Denetim, eksik veya birbirine uymayan seçeneklerle başlatıldı.
    .help = Hangi seçeneklerin olduğuna bakın.
download_damaged = İndirilen dosya bozuk veya doğru dosya değil.
    .help = Dosyayı yeniden indirin.
download_failed = İndirme tamamlanmadı.
    .help = İnternet bağlantısını kontrol edin, sonra yeniden deneyin.
download_missing = İndirilen dosya artık yerinde değil, bu yüzden kurulum, uygulamayı denetleyemiyor.
    .help = Uygulamayı kendiniz açın.
files_not_saved = Kurulum, ihtiyaç duyduğu bir dosyayı kaydedemedi.
    .help = Diskin dolu olup olmadığına ve hesabınızın oraya dosya kaydetme izni olup olmadığına bakın. Ardından yeniden deneyin.
fix_applied = Bölüm, onarımın yapıldığını bildiriyor.
fix_failed = Bölüm onarımı yapamadı.
    .help = { -cortexkit } kendini bir kez daha denetlesin.
fix_finding_gone = Bu onarımın gidereceği sorun artık yok.
fix_no_result = Bölüm sonucu bildirmediği için onarımın işe yarayıp yaramadığı belli değil.
    .help = Onarımı bir daha denemeden önce { -cortexkit } kendini bir kez daha denetlesin.
fix_not_available = Bu sorun için seçilebilecek bir onarım yok.
    .help = Denetimin ne önerdiğini okuyun.
fix_not_safe_to_run = Onarımı yapmak güvenli olmazdı, bu yüzden yapılmadı.
    .help = Onarımı bir daha denemeden önce { -cortexkit } kendini bir kez daha denetlesin.
fix_not_verified = Siz olduğunuz doğrulanmadığı için bölüm onarım için durdurulamadı.
    .help = Yeniden deneyin ve soruyu cevaplayın.
fix_plan_changed = Onarım artık sizin baktığınızdan başka bir şey yapacak.
    .help = { -cortexkit } kendini bir kez daha denetlesin, siz de yeni onarıma bakın.
fix_program_changed = Bölümün programı bu arada değişti, bu yüzden onarım başlatılmadı.
    .help = Onarımı bir daha denemeden önce { -cortexkit } kendini bir kez daha denetlesin.
fix_refused = Bölüm onarımı yapmayı reddetti.
    .help = Onarımı bir daha denemeden önce { -cortexkit } kendini bir kez daha denetlesin.
fix_restart_failed = Onarımdan sonra bölüm eski durumuna, yani çalışır veya durdurulmuş hâline geri getirilemedi.
    .help = Çalışıp çalışmadığına bakın, ihtiyacınız varsa başlatın.
fix_risky_not_allowed = Bu onarım riskli, bu yüzden yalnızca siz izin verirseniz yapılır.
    .help = İzin vermeden önce ne yapacağını okuyun.
fix_stop_failed = Bölüm onarım için durdurulamadı.
    .help = Onarımı bir daha denemeden önce { -cortexkit } kendini bir kez daha denetlesin.
folder_has_unknown_files = { -cortexkit } klasörü boş değil ve kurulum içindekileri tanımıyor.
folder_permissions = { $computer ->
        [here] Bu bilgisayardaki başka hesaplar { -cortexkit } dosyalarına erişebiliyor olabilir.
        [unnamed] O bilgisayardaki başka hesaplar { -cortexkit } dosyalarına erişebiliyor olabilir.
       *[other] { $computer } bilgisayarındaki başka hesaplar { -cortexkit } dosyalarına erişebiliyor olabilir.
    }
    .help = { -cortexkit } dosyalarını ve klasörlerini yalnızca kendi kullanıcı hesabınızın açabildiğinden emin olun.
fonso_stays_behind = { $fonso ->
        [missing] { $name ->
                [missing] Bir Fonso gelmiyor, olduğu yerde kalıyor.
               *[other] { $name } gelmiyor, olduğu yerde kalıyor.
            }
        [unnamed] Bir Fonso gelmiyor, olduğu yerde kalıyor.
       *[other] { $fonso } gelmiyor, olduğu yerde kalıyor.
    }
    .help = { $computer ->
        [missing] { $computer_name ->
                [missing] Başka bir bilgisayarda çalışıyor.
               *[other] Çalıştığı bilgisayar: { $computer_name }.
            }
        [unnamed] Başka bir bilgisayarda çalışıyor.
       *[other] Çalıştığı bilgisayar: { $computer }.
    }
hub_change_refused = { -connected-devices }, diğer ana bilgisayara geçmeyi reddetti.
    .help = Tüm bilgisayarlarınızda güncelleme olup olmadığına bakın, ardından yeniden deneyin.
hub_change_unconfirmed = Şu anda hangi ana bilgisayarı kullandığınız belli değil.
    .help = Yeniden denemeden önce buna bakın.
hub_changed = { $computer ->
        [missing] Siz ikisini birleştirirken diğer bilgisayar başka bir ana bilgisayara geçti.
        [unnamed] Siz ikisini birleştirirken diğer bilgisayar başka bir ana bilgisayara geçti.
       *[other] Siz ikisini birleştirirken { $computer } bilgisayarı başka bir ana bilgisayara geçti.
    }
    .help = Yeniden deneyin ve nelerin birlikte geleceğine bir kez daha bakın.
hub_not_named = { $computer ->
        [missing] Diğer bilgisayar hangi ana bilgisayarı kullandığını henüz bildirmedi.
        [unnamed] Diğer bilgisayar hangi ana bilgisayarı kullandığını henüz bildirmedi.
       *[other] { $computer } bilgisayarı hangi ana bilgisayarı kullandığını henüz bildirmedi.
    }
    .help = Açık ve bağlı olduğundan emin olun, ardından yeniden deneyin.
hub_peer_away = { $computer ->
        [here] { $main_computer ->
                [missing] Bu bilgisayarın ana bilgisayarınızla bağlantısı yok. Bağlantı kurulana kadar paylaşılan projelerde bu bilgisayarda hiçbir şey değişmez.
                [unnamed] Bu bilgisayarın ana bilgisayarınızla bağlantısı yok. Bağlantı kurulana kadar paylaşılan projelerde bu bilgisayarda hiçbir şey değişmez.
               *[other] Bu bilgisayarın ana bilgisayarınız olan { $main_computer } ile bağlantısı yok. Bağlantı kurulana kadar paylaşılan projelerde bu bilgisayarda hiçbir şey değişmez.
            }
        [unnamed] { $main_computer ->
                [missing] O bilgisayarın ana bilgisayarınızla bağlantısı yok. Bağlantı kurulana kadar paylaşılan projelerde o bilgisayarda hiçbir şey değişmez.
                [unnamed] O bilgisayarın ana bilgisayarınızla bağlantısı yok. Bağlantı kurulana kadar paylaşılan projelerde o bilgisayarda hiçbir şey değişmez.
               *[other] O bilgisayarın ana bilgisayarınız olan { $main_computer } ile bağlantısı yok. Bağlantı kurulana kadar paylaşılan projelerde o bilgisayarda hiçbir şey değişmez.
            }
       *[other] { $main_computer ->
                [missing] { $computer } bilgisayarının ana bilgisayarınızla bağlantısı yok. Bağlantı kurulana kadar paylaşılan projelerde { $computer } bilgisayarında hiçbir şey değişmez.
                [unnamed] { $computer } bilgisayarının ana bilgisayarınızla bağlantısı yok. Bağlantı kurulana kadar paylaşılan projelerde { $computer } bilgisayarında hiçbir şey değişmez.
               *[other] { $computer } bilgisayarının ana bilgisayarınız olan { $main_computer } ile bağlantısı yok. Bağlantı kurulana kadar paylaşılan projelerde { $computer } bilgisayarında hiçbir şey değişmez.
            }
    }
    .help = Ana bilgisayarınızın açık ve bağlı olduğundan emin olun.
hub_signed_out = { $computer ->
        [here] { $main_computer ->
                [missing] Bu bilgisayarın { -cortexkit } hesabınızdaki oturumu sona erdi, bu yüzden ana bilgisayarınıza ulaşamıyor.
                [unnamed] Bu bilgisayarın { -cortexkit } hesabınızdaki oturumu sona erdi, bu yüzden ana bilgisayarınıza ulaşamıyor.
               *[other] Bu bilgisayarın { -cortexkit } hesabınızdaki oturumu sona erdi, bu yüzden ana bilgisayarınız olan { $main_computer } bilgisayarına ulaşamıyor.
            }
        [unnamed] { $main_computer ->
                [missing] O bilgisayarın { -cortexkit } hesabınızdaki oturumu sona erdi, bu yüzden ana bilgisayarınıza ulaşamıyor.
                [unnamed] O bilgisayarın { -cortexkit } hesabınızdaki oturumu sona erdi, bu yüzden ana bilgisayarınıza ulaşamıyor.
               *[other] O bilgisayarın { -cortexkit } hesabınızdaki oturumu sona erdi, bu yüzden ana bilgisayarınız olan { $main_computer } bilgisayarına ulaşamıyor.
            }
       *[other] { $main_computer ->
                [missing] { $computer } bilgisayarının { -cortexkit } hesabınızdaki oturumu sona erdi, bu yüzden ana bilgisayarınıza ulaşamıyor.
                [unnamed] { $computer } bilgisayarının { -cortexkit } hesabınızdaki oturumu sona erdi, bu yüzden ana bilgisayarınıza ulaşamıyor.
               *[other] { $computer } bilgisayarının { -cortexkit } hesabınızdaki oturumu sona erdi, bu yüzden ana bilgisayarınız olan { $main_computer } bilgisayarına ulaşamıyor.
            }
    }
    .help = { $computer ->
        [here] Bu bilgisayarda yeniden oturum açın.
        [unnamed] O bilgisayarda yeniden oturum açın.
       *[other] { $computer } bilgisayarında yeniden oturum açın.
    }
hub_unavailable = { $computer ->
        [missing] Ana bilgisayarınız yanıt vermedi.
        [unnamed] Ana bilgisayarınız yanıt vermedi.
       *[other] Ana bilgisayarınız { $computer } yanıt vermedi.
    }
    .help = Açık ve bağlı olduğundan emin olun, ardından yeniden deneyin.
hub_unknown = { $computer ->
        [missing] Diğer bilgisayarın hangi ana bilgisayarı kullandığı belli değil.
        [unnamed] Diğer bilgisayarın hangi ana bilgisayarı kullandığı belli değil.
       *[other] { $computer } bilgisayarının hangi ana bilgisayarı kullandığı belli değil.
    }
    .help = Tüm bilgisayarlarınızda güncelleme olup olmadığına bakın, ardından yeniden deneyin.
hub_verify_busy = { -cortexkit } hâlâ önceki bir “Siz olduğunuzu doğrulayın” sorusuna cevap bekliyor.
    .help = O soruyu cevaplayın veya kapatın, sonra yeniden deneyin.
hub_verify_needs_password = { $computer ->
        [here] Bu bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
        [unnamed] O bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
       *[other] { $computer } bilgisayarındaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
    }
    .help = Kullanıcı hesabı için bir parola belirleyin, sonra yeniden deneyin.
hub_verify_needs_service = { $computer ->
        [here] Linux sisteminin parola soran parçası eksik olduğu için “Siz olduğunuzu doğrulayın” bu bilgisayarda çalışmıyor.
        [unnamed] Linux sisteminin parola soran parçası eksik olduğu için “Siz olduğunuzu doğrulayın” o bilgisayarda çalışmıyor.
       *[other] Linux sisteminin parola soran parçası eksik olduğu için “Siz olduğunuzu doğrulayın” { $computer } bilgisayarında çalışmıyor.
    }
    .help = Bilgisayarda yönetici hesabı olan biri bu parçayı yükleyebilir. Paketin adı Ubuntu ve Debian sistemlerinde “polkitd”, Fedora ve Red Hat sistemlerinde “polkit”. Masaüstünün ayrıca parola soran kendi penceresi olmalı, örneğin “polkit-kde-agent-1”. Ardından yeniden deneyin.
hub_verify_needs_setup = { $computer ->
        [here] Bu bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
        [unnamed] O bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
       *[other] { $computer } bilgisayarı henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
    }
    .help = Kurulumu yeniden çalıştırın. Eksik olanı tamamlar.
hub_verify_no_presence = { $computer ->
        [here] “Siz olduğunuzu doğrulayın” sorusu bu bilgisayarda gösterilemedi.
        [unnamed] “Siz olduğunuzu doğrulayın” sorusu o bilgisayarda gösterilemedi.
       *[other] “Siz olduğunuzu doğrulayın” sorusu { $computer } bilgisayarında gösterilemedi.
    }
    .help = Bilgisayarın ekran kilidini açın, sonra orada yeniden deneyin.
hub_verify_root_user = { $computer ->
        [here] { -cortexkit } bu bilgisayarda “root” hesabıyla çalışıyor, “Siz olduğunuzu doğrulayın” ise bu hesapla çalışmaz.
        [unnamed] { -cortexkit } o bilgisayarda “root” hesabıyla çalışıyor, “Siz olduğunuzu doğrulayın” ise bu hesapla çalışmaz.
       *[other] { -cortexkit } { $computer } bilgisayarında “root” hesabıyla çalışıyor, “Siz olduğunuzu doğrulayın” ise bu hesapla çalışmaz.
    }
    .help = { -cortexkit } yazılımını kendi kullanıcı hesabınızla kurun ve kullanın.
hub_verify_timed_out = “Siz olduğunuzu doğrulayın” sorusuna zamanında cevap verilmedi.
    .help = Yeniden deneyin ve soruyu cevaplayın.
install_layout_old = “ck” programı diskte hâlâ eski yerinde.
    .help = Kurulumu yeniden çalıştırın. Programı yeni yerine taşır.
install_records_unreadable = Nelerin yüklü olduğunu gösteren kayıt okunamadığı için { -cortexkit } güncellenemiyor.
    .help = { -cortexkit } kendini denetlesin, ardından yeniden deneyin.
installation_needs_repair = { $computer ->
        [here] Bu bilgisayarda { -cortexkit } ile ilgili bir sorun var, bu yüzden kurulum onu henüz değiştiremiyor.
        [unnamed] O bilgisayarda { -cortexkit } ile ilgili bir sorun var, bu yüzden kurulum onu henüz değiştiremiyor.
       *[other] { $computer } bilgisayarında { -cortexkit } ile ilgili bir sorun var, bu yüzden kurulum onu henüz değiştiremiyor.
    }
    .help = { -cortexkit } kendini denetlesin, siz de önerdiği onarımları uygulayın. Ardından yeniden deneyin.
installer_too_new = Şu anda indirilebilen sürüm, bu kurulum programı için çok eski.
    .help = Daha sonra yeniden deneyin.
issue_no_targets = GitHub üzerinde yayımlanabilecek bir rapor yok.
issue_not_confirmed = Raporun GitHub üzerinde yayımlanıp yayımlanmadığı belli değil.
    .help = Yeniden denemeden önce raporun GitHub üzerinde olup olmadığına bakın.
issue_preview_changed = Rapor önizlemeden sonra değişti veya artık başka bir yere gidecek.
    .help = Yeni bir önizlemeye bakın.
issue_sign_in_unavailable = GitHub CLI programında oturum açılmadığı için rapor yayımlanamadı.
    .help = GitHub CLI programında oturum açın, sonra yeniden deneyin.
join_agent_archived_in_fleet = Birlikte gelecek bir Fonso, başka bir bilgisayarınızda arşivlenmiş.
    .help = Fonso önce orada arşivden çıkarılmalı, sonra yeniden deneyin.
join_agent_conflict = Birlikte gelecek bir Fonso, diğer bilgisayarlarınızda başka bir işten sorumlu veya oradaki yöneticisi başka bir Fonso.
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
join_agent_held_in_fleet = Birlikte gelecek bir Fonso zaten başka bir bilgisayarınızda çalışıyor.
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
join_agent_name_unavailable = { $computer ->
        [here] Bu bilgisayardaki Fonsolardan biri için boşta bir ad bulunamadı.
        [unnamed] O bilgisayardaki Fonsolardan biri için boşta bir ad bulunamadı.
       *[other] { $computer } bilgisayarındaki Fonsolardan biri için boşta bir ad bulunamadı.
    }
    .help = Ona başka bir ad verin, sonra yeniden deneyin.
join_agent_retired_in_fleet = { $computer ->
        [here] Bu bilgisayarda çalışan bir Fonso, diğer bilgisayarlarınızda emekli edilmiş.
        [unnamed] O bilgisayarda çalışan bir Fonso, diğer bilgisayarlarınızda emekli edilmiş.
       *[other] { $computer } bilgisayarında çalışan bir Fonso, diğer bilgisayarlarınızda emekli edilmiş.
    }
    .help = { $computer ->
        [here] Fonso bu bilgisayarda da emekli edilmeli, sonra yeniden deneyin.
        [unnamed] Fonso o bilgisayarda da emekli edilmeli, sonra yeniden deneyin.
       *[other] Fonso { $computer } bilgisayarında da emekli edilmeli, sonra yeniden deneyin.
    }
join_archived_agents_present = { $computer ->
        [here] Bu bilgisayardaki bir Fonso arşivlenmiş, bu yüzden birlikte gelemiyor.
        [unnamed] O bilgisayardaki bir Fonso arşivlenmiş, bu yüzden birlikte gelemiyor.
       *[other] { $computer } bilgisayarındaki bir Fonso arşivlenmiş, bu yüzden birlikte gelemiyor.
    }
    .help = Fonso önce arşivden çıkarılmalı, sonra yeniden deneyin.
join_hub_replaced = Şu anda, birleştirmeye başladığınız sıradakinden farklı bir ana bilgisayar kullanıyorsunuz.
    .help = Önceki ana bilgisayarı yeniden seçin, sonra bir kez daha deneyin.
join_member_removed = { $computer ->
        [here] Bu bilgisayar bir süre önce diğer bilgisayarlarınızdan çıkarılmış.
        [unnamed] O bilgisayar bir süre önce diğer bilgisayarlarınızdan çıkarılmış.
       *[other] { $computer } bilgisayarı bir süre önce diğer bilgisayarlarınızdan çıkarılmış.
    }
    .help = Onlardan birinde ona yeniden izin verin, sonra yeniden deneyin.
join_not_cancellable = Bilgisayarlarınızın birleştirilmesi başladı ve artık iptal edilemiyor.
join_record_refused = Diğer bilgisayarlarınız, birlikte gelecek bir şeyi kabul etmedi.
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
join_residence_unknown = { $computer ->
        [here] { -cortexkit } bu bilgisayarda hangi Fonsoların çalıştığını henüz kesin olarak bilmiyor.
        [unnamed] { -cortexkit } o bilgisayarda hangi Fonsoların çalıştığını henüz kesin olarak bilmiyor.
       *[other] { -cortexkit } { $computer } bilgisayarında hangi Fonsoların çalıştığını henüz kesin olarak bilmiyor.
    }
    .help = Biraz sonra yeniden deneyin.
join_unconfirmed = Bilgisayarlarınızın birleştirilmesine başlanıp başlanmadığı belli değil.
    .help = Yeniden denemeden önce hangi ana bilgisayarı kullandığınıza bakın.
list_not_usable = Yeni sürümlerin listesi kullanılamadı.
    .help = Daha sonra yeniden deneyin.
lists_parted = { $computer ->
        [missing] Bilgisayarlarınız, paylaştıkları Fonso ve proje listelerini birbirinden ayrı değiştirmiş. Hiçbir şey kaybolmadı, ancak bu { -cortexkit } sürümü listeleri yeniden bir araya getiremiyor.
        [unnamed] Bilgisayarlarınız, paylaştıkları Fonso ve proje listelerini birbirinden ayrı değiştirmiş. Hiçbir şey kaybolmadı, ancak bu { -cortexkit } sürümü listeleri yeniden bir araya getiremiyor.
       *[other] { $computer } ile diğer bilgisayarlarınız, paylaştıkları Fonso ve proje listelerini birbirinden ayrı değiştirmiş. Hiçbir şey kaybolmadı, ancak bu { -cortexkit } sürümü listeleri yeniden bir araya getiremiyor.
    }
message_hub_missing = Bilgisayarlarınızdan hiçbiri ana bilgisayar olmadığı için odalar, klasörler ve bellek kayıtları henüz paylaşılamıyor.
    .help = Ana bilgisayarınızı seçin.
message_hub_not_chosen = Eşleştirilmiş bilgisayarlarınızdan hiçbiri henüz ana bilgisayar değil.
    .help = Birini seçin.
module_admission_refused = { $module ->
        [missing] { -cortexkit } hizmeti bir bölümü başlatmayı reddetti.
       *[other] { -cortexkit } hizmeti { $module } bölümünü başlatmayı reddetti.
    }
    .help = Güncelleme olup olmadığına bakın. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
module_checks_local_only = { -cortexkit } bölümleri denetlenmedi, çünkü bu yalnızca bulundukları bilgisayarda yapılabilir.
    .help = { -cortexkit } kendini orada denetlesin.
module_crash_loop = { $module ->
        [missing] Bir { -cortexkit } bölümü on dakika içinde en az üç kez çöktü.
       *[other] { $module } on dakika içinde en az üç kez çöktü.
    }
    .help = Güncelleme olup olmadığına bakın. Bu işe yaramazsa cortexkit.io/support adresinden yardım isteyin.
module_degraded = { $module ->
        [missing] Bir { -cortexkit } bölümü şu anda yalnızca kısmen çalışıyor.
       *[other] { $module } şu anda yalnızca kısmen çalışıyor.
    }
    .help = Sorun sürerse cortexkit.io/support adresinden yardım isteyin.
module_draining = { $module ->
        [missing] Bir { -cortexkit } bölümü durmadan önce işini bitiriyor.
       *[other] { $module } durmadan önce işini bitiriyor.
    }
module_failed = { $module ->
        [missing] Bir { -cortexkit } bölümü başlatılamadı veya yeniden durdu.
       *[other] { $module } başlatılamadı veya yeniden durdu.
    }
    .help = Yeniden başlatın. Sorun sürerse cortexkit.io/support adresinden yardım isteyin.
module_needs_approval = { $module ->
        [missing] Ayarlarındaki veya programındaki bir değişiklik onaylanana kadar bir { -cortexkit } bölümü başlatılamıyor.
       *[other] Ayarlarındaki veya programındaki bir değişiklik onaylanana kadar { $module } başlatılamıyor.
    }
    .help = Onayınızı bekleyen değişikliklere bakın.
module_needs_service_update = { $module } için { -cortexkit } hizmetinin daha yeni bir sürümü gerekiyor.
    .help = Önce { -cortexkit } yazılımını güncelleyin.
module_not_serving = { $module ->
        [missing] Bir { -cortexkit } bölümü işe hazır değil.
       *[other] { $module } işe hazır değil.
    }
    .help = Yeniden başlatın. Sorun sürerse cortexkit.io/support adresinden yardım isteyin.
module_observed_unhealthy = { $module ->
        [missing] { -cortexkit } hizmeti, bir bölümün kendisinden istenenleri yapmadığını fark etti.
       *[other] { -cortexkit } hizmeti, { $module } bölümünün kendisinden istenenleri yapmadığını fark etti.
    }
    .help = Yeniden başlatın. Sorun sürerse cortexkit.io/support adresinden yardım isteyin.
module_refused = { $module ->
        [missing] Bir { -cortexkit } bölümü, şu anki ayarlarıyla veya şu anki sürümüyle başlatılamıyor.
       *[other] { $module }, şu anki ayarlarıyla veya şu anki sürümüyle başlatılamıyor.
    }
    .help = Ayarlarına ve güncelleme olup olmadığına bakın.
module_registration_unsupported = { $module ->
        [missing] Bir bölümün bu sürümü ayar korumasını desteklemiyor, bu yüzden bölüm başlatılamıyor.
       *[other] Bu { $module } sürümü ayar korumasını desteklemiyor, bu yüzden başlatılamıyor.
    }
    .help = Bölümü güncelleyin.
module_release_list_missing = { $module ->
        [missing] { -cortexkit } hizmetindeki sürüm listesi güncel olmadığı için bir bölüm denetlenemiyor.
       *[other] { -cortexkit } hizmetindeki sürüm listesi güncel olmadığı için { $module } denetlenemiyor.
    }
    .help = Güncelleme olup olmadığına bakın.
module_release_refused = { $module ->
        [missing] { -cortexkit } hizmeti bir bölümün bu sürümünü başlatmıyor, çünkü sürüm çok eski veya geri çekilmiş.
       *[other] { -cortexkit } hizmeti bu { $module } sürümünü başlatmıyor, çünkü sürüm çok eski veya geri çekilmiş.
    }
    .help = Güncellemeleri yükleyin.
module_release_withdrawn = { -cortexkit } hizmeti yeni { $module } sürümünü başlatmıyor, çünkü bu sürüm geri çekilmiş.
    .help = Daha yeni bir sürüm çıkınca güncelleyin.
module_restarting = { $module ->
        [missing] Bir { -cortexkit } bölümü yeniden başlatılıyor.
       *[other] { $module } yeniden başlatılıyor.
    }
module_setting_invalid = { $module ->
        [missing] Kayıtlı ayarlardan birinde, bu sürümün kabul etmediği bir değer var.
       *[other] Kayıtlı { $module } ayarlarından birinde, bu sürümün kabul etmediği bir değer var.
    }
    .help = Değeri düzeltin veya ayarı kaldırın.
module_setting_unknown = { $module ->
        [missing] Bu sürüm, kayıtlı ayarlardan birini tanımıyor.
       *[other] Bu { $module } sürümü, kayıtlı ayarlardan birini tanımıyor.
    }
    .help = Ayarın adını düzeltin veya ayarı kaldırın.
module_settings_problems_partial = Ayarlarda, tek seferde gösterilebilenden daha fazla sorun var.
    .help = Gösterilenleri düzeltin. Ardından { -cortexkit } kendini bir kez daha denetlesin.
module_settings_refused = { $module ->
        [missing] Bir bölümün kayıtlı ayarları sürümüne uymuyor.
       *[other] Kayıtlı { $module } ayarları bu sürüme uymuyor.
    }
    .help = Ayarları kontrol edin.
module_starting = { $module ->
        [missing] Bir { -cortexkit } bölümü hâlâ başlatılıyor.
       *[other] { $module } hâlâ başlatılıyor.
    }
module_stopped_by_operator = { $module ->
        [missing] Bir { -cortexkit } bölümü bilerek durdurulmuş.
       *[other] { $module } bilerek durdurulmuş.
    }
    .help = İhtiyacınız olduğunda yeniden başlatın.
module_unhealthy = { $module ->
        [missing] Bir { -cortexkit } bölümü çalışmadığını bildiriyor.
       *[other] { $module } çalışmadığını bildiriyor.
    }
    .help = Yeniden başlatın. Sorun sürerse cortexkit.io/support adresinden yardım isteyin.
module_unknown_state = { $module ->
        [missing] Denetim, bir { -cortexkit } bölümünün ne durumda olduğunu anlayamadı.
       *[other] Denetim, { $module } bölümünün ne durumda olduğunu anlayamadı.
    }
    .help = Güncelleme olup olmadığına bakın.
module_unrecognized = { $module ->
        [missing] Bu { -cortexkit } sürümünün tanımadığı bir bölüm yüklü.
       *[other] { -cortexkit }, yüklü { $module } bölümünü tanımıyor.
    }
    .help = Kurulumu yeniden çalıştırın. Doğru bölümü geri getirir.
module_unresponsive = { $module ->
        [missing] Bir { -cortexkit } bölümü yanıt vermiyor.
       *[other] { $module } yanıt vermiyor.
    }
    .help = Sorun sürerse yeniden başlatın.
module_waits_for_approval = Siz onaylayana kadar yeni { $module } sürümü başlatılamıyor.
    .help = Onayınızı bekleyen değişikliklere bakın.
modules_unavailable = { -cortexkit } hizmeti yanıt vermediği için bölümleri denetlenemedi.
    .help = Hizmeti yeniden başlatın; bu sırada Fonsolarınız bir dakika kadar duraklar. Ardından { -cortexkit } kendini bir kez daha denetlesin.
move_wait_expired = Ana bilgisayarın değiştirilmesi beklenenden uzun sürüyor. İşlem durmadı.
    .help = Biraz sonra hangi ana bilgisayarı kullandığınıza bakın.
move_waits_for_join = Yeni ana bilgisayar, bilgisayarlarınızın birbirine ait olduğunu henüz bilmiyor. Bu yüzden ana bilgisayar değişikliği tamamlanamıyor.
    .help = { $computer ->
        [missing] Öncekini yeniden ana bilgisayarınız yapabilirsiniz.
        [unnamed] Öncekini yeniden ana bilgisayarınız yapabilirsiniz.
       *[other] { $computer } bilgisayarını yeniden ana bilgisayarınız yapabilirsiniz.
    }
needs_pairing_again = { $computer ->
        [missing] O bilgisayar bir süre hesabınızda değildi, bu yüzden yeniden eşleştirilmesi gerekiyor.
        [unnamed] O bilgisayar bir süre hesabınızda değildi, bu yüzden yeniden eşleştirilmesi gerekiyor.
       *[other] { $computer } bilgisayarı bir süre hesabınızda değildi, bu yüzden yeniden eşleştirilmesi gerekiyor.
    }
    .help = İki bilgisayarı eşleştirin.
network_inspected = Ağınızdaki bir şey, şifreli bağlantıların içine bakıyor. { -cortexkit } yine de bağlanabiliyor.
network_inspection_blocks = Ağınızdaki bir şey, şifreli bağlantıların içine bakıyor ve sertifikasına güvenilmiyor. Bu yüzden { -cortexkit } bağlanamıyor.
    .help = { $computer ->
        [here] Bu bilgisayarın o sertifikaya güvenmesi gerekir. Ağınızı yöneten kişiye sorun.
        [unnamed] O bilgisayarın o sertifikaya güvenmesi gerekir. Ağınızı yöneten kişiye sorun.
       *[other] { $computer } bilgisayarının o sertifikaya güvenmesi gerekir. Ağınızı yöneten kişiye sorun.
    }
new_version_not_proved = Yeni { $module } sürümünün çalıştığı kesin değil.
    .help = Güncellemeyi yeniden başlatın. Bu, bir kez daha kontrol edilir.
new_version_not_running = { $data_updated ->
        [yes] Yeni { $module } sürümü henüz çalışmıyor, eski sürüm de güncellenen verileri okuyamıyor.
       *[other] Yeni { $module } sürümü yüklendi ama henüz düzgün çalışmıyor.
    }
    .help = Sorunun ne olduğunu bulmak için { -cortexkit } kendini denetlesin.
new_version_put_back = Yeni { $module } sürümü çalışmadı, bu yüzden eski sürüme geri dönüldü.
    .help = Daha yeni bir sürüm çıkınca yeniden güncelleyin.
no_join_pending = Bilgisayarları birleştirmek için cevabınızı bekleyen bir istek artık yok.
    .help = Hâlâ birleştirmek istiyorsanız baştan başlayın.
no_module_checks = { $module ->
        [missing] Bu bölüm için henüz bir denetim yok.
       *[other] { $module } için henüz bir denetim yok.
    }
not_approved = Bu değişiklik henüz onaylanmadı.
    .help = Değişikliğe bakın, istiyorsanız onaylayın.
not_installed = { $computer ->
        [here] { -cortexkit } bu bilgisayarda henüz kurulmamış.
        [unnamed] { -cortexkit } o bilgisayarda henüz kurulmamış.
       *[other] { -cortexkit } { $computer } bilgisayarında henüz kurulmamış.
    }
    .help = Önce kurun, sonra yeniden deneyin.
not_paired = { $computer ->
        [here] Seçtiğiniz bilgisayar bu bilgisayarla eşleştirilmemiş.
        [unnamed] Seçtiğiniz bilgisayar o bilgisayarla eşleştirilmemiş.
       *[other] Seçtiğiniz bilgisayar { $computer } bilgisayarıyla eşleştirilmemiş.
    }
    .help = Önce ikisini eşleştirin, sonra yeniden deneyin.
nothing_to_cancel = Birleştirilmeyi bekleyen bir bilgisayar yok, bu yüzden iptal edilecek bir şey de yok.
old_hub_unknown = { -cortexkit } şu anda hangi ana bilgisayarı kullandığınızı öğrenemedi.
    .help = Biraz sonra yeniden deneyin.
old_version_kept = Güncelleme durdu, bu yüzden bu bölüm hâlâ eski sürümünde.
operator_install_timed_out = { -cortexkit } için gereken bir programın yüklenmesi çok uzun sürdü, bu yüzden kurulum durdu.
    .help = Biraz bekleyin, ardından kurulumu yeniden çalıştırın. Kaldığı yerden sürer.
operator_setup_left_for_later = Kurulumun son adımını sonraya bıraktınız.
    .help = Tamamlamak istediğinizde kurulumu yeniden çalıştırın. Kaldığı yerden sürer.
operator_setup_not_finished = Kurulumun son adımı tamamlanamadı.
    .help = Kurulumu yeniden çalıştırın. Eksik olanı tamamlar.
other_app_in_the_way = Kurulumun uygulamayı yükleyeceği yerde başka bir uygulama var.
    .help = Diğer uygulamayı başka bir yere taşıyın, sonra yeniden deneyin.
other_ck_in_the_way = Kurulumdan gelmeyen bir “ck” programı zaten var.
    .help = Onu başka bir yere taşıyın, sonra yeniden deneyin.
other_copy_is_open = Uygulamanın başka bir klasördeki kopyası açık.
    .help = O kopyadan çıkın, sonra yeniden deneyin.
other_installation = Kurulum, az önce yüklediğinden başka bir { -cortexkit } buldu. Bu yüzden uygulamayı açmadı.
    .help = Uygulamayı kendiniz açın.
other_installer_running = { $computer ->
        [here] Şu anda başka bir kurulum bu bilgisayarda { -cortexkit } üzerinde değişiklik yapıyor.
        [unnamed] Şu anda başka bir kurulum o bilgisayarda { -cortexkit } üzerinde değişiklik yapıyor.
       *[other] Şu anda başka bir kurulum { $computer } bilgisayarında { -cortexkit } üzerinde değişiklik yapıyor.
    }
    .help = Bitmesini bekleyin, sonra yeniden deneyin.
pair_with_hub = { $computer ->
        [here] { $main_computer ->
                [missing] Bu bilgisayar, ana bilgisayarınızla eşleştirilmemiş.
                [unnamed] Bu bilgisayar, ana bilgisayarınızla eşleştirilmemiş.
               *[other] Bu bilgisayar, diğer bilgisayarlarınızın ana bilgisayarı olan { $main_computer } ile eşleştirilmemiş.
            }
        [unnamed] { $main_computer ->
                [missing] O bilgisayar, ana bilgisayarınızla eşleştirilmemiş.
                [unnamed] O bilgisayar, ana bilgisayarınızla eşleştirilmemiş.
               *[other] O bilgisayar, diğer bilgisayarlarınızın ana bilgisayarı olan { $main_computer } ile eşleştirilmemiş.
            }
       *[other] { $main_computer ->
                [missing] { $computer }, ana bilgisayarınızla eşleştirilmemiş.
                [unnamed] { $computer }, ana bilgisayarınızla eşleştirilmemiş.
               *[other] { $computer }, diğer bilgisayarlarınızın ana bilgisayarı olan { $main_computer } ile eşleştirilmemiş.
            }
    }
    .help = Önce ikisini eşleştirin, sonra yeniden deneyin.
part_cannot_be_used = Güncellenen bir bölüm henüz kullanılamıyor, çünkü ihtiyaç duyduğu başka bir bölüm hazır değil.
    .help = Hangisi olduğunu bulmak için { -cortexkit } kendini denetlesin.
part_not_running = { $module } güncellemeden sonra hâlâ çalışmıyor.
    .help = Sorunun ne olduğunu bulmak için { -cortexkit } kendini denetlesin.
parts_are_needed = { -cortexkit } için şu da gerekiyor: { $parts }.
    .help = Eksik olanı seçin.
parts_cannot_be_chosen = Bu kurulum şunu sunmuyor: { $parts }.
    .help = Bunu seçimden çıkarın.
pending_writes = { $count ->
        [missing] Bazı değişiklikler önceki ana bilgisayarınıza henüz ulaşmadı.
        [one] Bir değişiklik önceki ana bilgisayarınıza henüz ulaşmadı.
       *[other] { $count } değişiklik önceki ana bilgisayarınıza henüz ulaşmadı.
    }
    .help = { $computer ->
        [missing] Önceki ana bilgisayarı yeniden seçip biraz bekleyin. Ardından bilgisayarlarınızı bir kez daha birleştirin.
        [unnamed] Önceki ana bilgisayarı yeniden seçip biraz bekleyin. Ardından bilgisayarlarınızı bir kez daha birleştirin.
       *[other] Ana bilgisayarınız olarak yeniden { $computer } bilgisayarını seçip biraz bekleyin. Ardından bilgisayarlarınızı bir kez daha birleştirin.
    }
permissions_not_checked = { -cortexkit }, Windows sisteminde klasörlerine kimlerin erişebildiğini henüz denetlemiyor.
permissions_went_back = Güncelleme, izinlerinizin daha eski bir kopyasını geri getirdi. Geri aldığınız bazı izinler yeniden geçerli olabilir.
    .help = İzinlerinizi gözden geçirin ve istemediklerinizi geri alın.
plan_changed = { $earlier_update ->
        [missing] Güncelleme planı, siz baktıktan sonra değişti.
        [finished] Önceki güncelleme artık tamamlandı, bu yüzden plan değişti.
        [put_back] Önceki güncellemenin durduğu bölüm yeniden eski sürümünde, bu yüzden plan değişti.
       *[other] Güncelleme planı, siz baktıktan sonra değişti.
    }
    .help = Yeniden denemeden önce yeni plana bakın.
program_changed = { $program ->
        [missing] Bir { -cortexkit } programı, yüklendikten sonra değiştirilmiş.
       *[other] { $program }, yüklendikten sonra değiştirilmiş.
    }
    .help = Kurulumu yeniden çalıştırın. Doğru programı geri getirir.
program_missing = { $program ->
        [missing] Bir { -cortexkit } programı yüklenmişti ama artık yerinde yok.
       *[other] { $program } yüklenmişti ama artık yerinde yok.
    }
    .help = Kurulumu yeniden çalıştırın. Doğru programı geri getirir.
program_signature_invalid = { $program ->
        [missing] Bir { -cortexkit } programının gerçekten yayıncısından geldiği doğrulanamadı.
       *[other] { $program } programının gerçekten yayıncısından geldiği doğrulanamadı.
    }
    .help = Kurulumu yeniden çalıştırın. Doğru programı geri getirir.
programs_emulated = { $computer ->
        [here] Bu bilgisayardaki { -cortexkit } başka tür bir işlemci için yapılmış, bu yüzden bazı bölümler çalışmıyor.
        [unnamed] O bilgisayardaki { -cortexkit } başka tür bir işlemci için yapılmış, bu yüzden bazı bölümler çalışmıyor.
       *[other] { $computer } bilgisayarındaki { -cortexkit } başka tür bir işlemci için yapılmış, bu yüzden bazı bölümler çalışmıyor.
    }
    .help = { -cortexkit } yazılımını bilgisayardan kaldırın, ardından yeniden yükleyin. Ayarlarınız ve verileriniz korunur.
programs_unprotected = { $computer ->
        [here] Bu bilgisayardaki başka programlar, çalışan programların içine bakabiliyor. Bu yüzden kasa hiçbir kayıtlı anahtarı vermiyor.
        [unnamed] O bilgisayardaki başka programlar, çalışan programların içine bakabiliyor. Bu yüzden kasa hiçbir kayıtlı anahtarı vermiyor.
       *[other] { $computer } bilgisayarındaki başka programlar, çalışan programların içine bakabiliyor. Bu yüzden kasa hiçbir kayıtlı anahtarı vermiyor.
    }
    .help = Kurulumu yeniden çalıştırın. Bunun için eksik olan korumayı açar.
project_limit_unused = { $project ->
        [missing] { $computer ->
                [here] Bir projenin ayarlarındaki bir sınır bu bilgisayarda etkili değil.
                [unnamed] Bir projenin ayarlarındaki bir sınır o bilgisayarda etkili değil.
               *[other] Bir projenin ayarlarındaki bir sınır { $computer } bilgisayarında etkili değil.
            }
        [unnamed] { $computer ->
                [here] Bir projenin ayarlarındaki bir sınır bu bilgisayarda etkili değil.
                [unnamed] Bir projenin ayarlarındaki bir sınır o bilgisayarda etkili değil.
               *[other] Bir projenin ayarlarındaki bir sınır { $computer } bilgisayarında etkili değil.
            }
       *[other] { $computer ->
                [here] { $project } projesinin ayarlarındaki bir sınır bu bilgisayarda etkili değil.
                [unnamed] { $project } projesinin ayarlarındaki bir sınır o bilgisayarda etkili değil.
               *[other] { $project } projesinin ayarlarındaki bir sınır { $computer } bilgisayarında etkili değil.
            }
    }
    .help = Bu sınıra güvenmeyin. Projenin ayarlarını kontrol edin.
project_setting_unused = { $project ->
        [missing] { $computer ->
                [here] Bir projenin ayarlarındaki bir şey bu bilgisayarda etkili değil.
                [unnamed] Bir projenin ayarlarındaki bir şey o bilgisayarda etkili değil.
               *[other] Bir projenin ayarlarındaki bir şey { $computer } bilgisayarında etkili değil.
            }
        [unnamed] { $computer ->
                [here] Bir projenin ayarlarındaki bir şey bu bilgisayarda etkili değil.
                [unnamed] Bir projenin ayarlarındaki bir şey o bilgisayarda etkili değil.
               *[other] Bir projenin ayarlarındaki bir şey { $computer } bilgisayarında etkili değil.
            }
       *[other] { $computer ->
                [here] { $project } projesinin ayarlarındaki bir şey bu bilgisayarda etkili değil.
                [unnamed] { $project } projesinin ayarlarındaki bir şey o bilgisayarda etkili değil.
               *[other] { $project } projesinin ayarlarındaki bir şey { $computer } bilgisayarında etkili değil.
            }
    }
    .help = Projenin ayarlarını kontrol edin.
project_settings_scan_incomplete = Bazı projelerin ayarları denetlenemedi.
    .help = Projelerin klasörleri erişilebilir olduğunda { -cortexkit } kendini bir kez daha denetlesin.
project_settings_unused_partial = { $count ->
        [missing] { $computer ->
                [here] Bu bilgisayarda etkili olmayan proje ayarları, tek seferde gösterilebilenden daha fazla.
                [unnamed] O bilgisayarda etkili olmayan proje ayarları, tek seferde gösterilebilenden daha fazla.
               *[other] { $computer } bilgisayarında etkili olmayan proje ayarları, tek seferde gösterilebilenden daha fazla.
            }
        [one] { $computer ->
                [here] Bir proje ayarı daha bu bilgisayarda etkili değil.
                [unnamed] Bir proje ayarı daha o bilgisayarda etkili değil.
               *[other] Bir proje ayarı daha { $computer } bilgisayarında etkili değil.
            }
       *[other] { $computer ->
                [here] { $count } proje ayarı daha bu bilgisayarda etkili değil.
                [unnamed] { $count } proje ayarı daha o bilgisayarda etkili değil.
               *[other] { $count } proje ayarı daha { $computer } bilgisayarında etkili değil.
            }
    }
    .help = Projelerinizin ayarlarını kontrol edin.
protection_cannot_confirm = { $computer ->
        [here] Bu bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmadığından ayar koruması kapalı.
        [unnamed] O bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmadığından ayar koruması kapalı.
       *[other] { $computer } bilgisayarı henüz “Siz olduğunuzu doğrulayın” için ayarlanmadığından ayar koruması kapalı.
    }
    .help = Kurulumu yeniden çalıştırın. Eksik olanı tamamlar.
protection_needs_review = { $computer ->
        [here] Bu bilgisayardaki { -cortexkit } önce denetlenmesi gerektiği için ayar koruması kapalı.
        [unnamed] O bilgisayardaki { -cortexkit } önce denetlenmesi gerektiği için ayar koruması kapalı.
       *[other] { $computer } bilgisayarındaki { -cortexkit } önce denetlenmesi gerektiği için ayar koruması kapalı.
    }
    .help = { -cortexkit } kendini denetlesin.
protection_not_enabled = Ayar koruması açılamadı.
    .help = Yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
protection_turned_off = { $computer ->
        [here] Ayar koruması bu bilgisayarda kapatılmış.
        [unnamed] Ayar koruması o bilgisayarda kapatılmış.
       *[other] Ayar koruması { $computer } bilgisayarında kapatılmış.
    }
    .help = Ayar değişikliklerinin onayınızı beklemesini istiyorsanız açın.
proxy_failed = { -cortexkit }, ağınızın proxy sunucusu üzerinden bağlanamadı.
    .help = { $setting ->
        [missing] Proxy ayarlarını kontrol edin veya ağınızı yöneten kişiye sorun.
       *[other] { $setting } ayarını kontrol edin veya ağınızı yöneten kişiye sorun.
    }
proxy_not_answering = Ağınızın proxy sunucusu yanıt vermiyor, bu yüzden bağlantı kurulamıyor.
    .help = { $setting ->
        [missing] Proxy ayarlarındaki adresi kontrol edin veya ağınızı yöneten kişiye sorun.
       *[other] { $setting } ayarındaki proxy adresini kontrol edin veya ağınızı yöneten kişiye sorun.
    }
proxy_refused = Ağınızın proxy sunucusu bu bağlantıya izin vermiyor.
    .help = { $setting ->
        [missing] Ağınızı yöneten kişiden buna izin vermesini isteyin.
       *[other] Ağınızı yöneten kişiden buna izin vermesini isteyin. Proxy sunucusu { $setting } ayarından geliyor.
    }
proxy_script_unsupported = Ağınız, proxy sunucusunu bir betikle seçiyor. { -cortexkit } bunu kullanamıyor, proxy olmadan da bağlanamadı.
    .help = Proxy adresini kendiniz girin. Ağınızı yöneten kişi bu adresi bilir.
proxy_setting_invalid = { -cortexkit }, kayıtlı proxy ayarını kullanamıyor.
    .help = Proxy ayarını düzeltin.
proxy_sign_in = Ağınızın proxy sunucusu oturum açılmasını istiyor, bu yüzden bağlantı kurulamıyor.
    .help = { $setting ->
        [missing] Proxy ayarlarındaki adı ve parolayı kontrol edin.
       *[other] { $setting } ayarındaki adı ve parolayı kontrol edin.
    }
proxy_sign_in_unsupported = Ağınızın proxy sunucusu, { -cortexkit } için mümkün olmayan bir oturum açma yöntemi istiyor. Bu yüzden bağlantı kurulamıyor.
    .help = { $setting ->
        [missing] Ağınızı yöneten kişiden, { -cortexkit } bağlantılarını oturum açılmadan geçirmesini isteyin.
       *[other] Ağınızı yöneten kişiden, { -cortexkit } bağlantılarını oturum açılmadan geçirmesini isteyin. Proxy sunucusu { $setting } ayarından geliyor.
    }
proxy_terminal_only = { $setting ->
        [missing] Proxy sunucusunu yalnızca bu terminal kullanıyor. { -cortexkit } bölümleri onsuz bağlanıyor.
       *[other] { $setting } ayarındaki proxy sunucusunu yalnızca bu terminal kullanıyor. { -cortexkit } bölümleri onsuz bağlanıyor.
    }
    .help = Onların da kullanmasını istiyorsanız kurulumu yeniden çalıştırın.
release_list_too_old = Yeni sürümlerin listesi güncel değil, bu yüzden şu anda hiçbir şey güncellenemiyor.
    .help = Daha sonra yeniden deneyin.
release_not_published = Bu güncellemenin bu sistem için gereken bazı dosyaları henüz yayımlanmadı.
    .help = Daha sonra yeniden deneyin.
release_withdrawn = Yüklenmeyi bekleyen yeni sürüm artık sunulmuyor.
    .help = Bir sonraki güncelleme en güncel sürümü getirir.
report_changed = Birlikte gelecekler bu arada değişti.
    .help = Yeniden deneyin ve yeni listeye bakın.
report_of_another_hub = Birlikte geleceklerin bu listesi, kullandığınızdan başka bir ana bilgisayar için.
    .help = Yeniden denemeden önce hangi ana bilgisayarı kullandığınıza bakın.
report_timeout = { $computer ->
        [here] { $main_computer ->
                [missing] Bu bilgisayar artık yeni ana bilgisayarınızı kullanıyor, ama diğer bilgisayarlarınızdan hiçbiri bu bilgisayarı henüz kabul etmedi.
                [unnamed] Bu bilgisayar artık yeni ana bilgisayarınızı kullanıyor, ama diğer bilgisayarlarınızdan hiçbiri bu bilgisayarı henüz kabul etmedi.
               *[other] Bu bilgisayarın ana bilgisayarı artık { $main_computer }, ama diğer bilgisayarlarınızdan hiçbiri bu bilgisayarı henüz kabul etmedi.
            }
        [unnamed] { $main_computer ->
                [missing] O bilgisayar artık yeni ana bilgisayarınızı kullanıyor, ama diğer bilgisayarlarınızdan hiçbiri o bilgisayarı henüz kabul etmedi.
                [unnamed] O bilgisayar artık yeni ana bilgisayarınızı kullanıyor, ama diğer bilgisayarlarınızdan hiçbiri o bilgisayarı henüz kabul etmedi.
               *[other] O bilgisayarın ana bilgisayarı artık { $main_computer }, ama diğer bilgisayarlarınızdan hiçbiri o bilgisayarı henüz kabul etmedi.
            }
       *[other] { $main_computer ->
                [missing] { $computer } artık yeni ana bilgisayarınızı kullanıyor, ama diğer bilgisayarlarınızdan hiçbiri { $computer } bilgisayarını henüz kabul etmedi.
                [unnamed] { $computer } artık yeni ana bilgisayarınızı kullanıyor, ama diğer bilgisayarlarınızdan hiçbiri { $computer } bilgisayarını henüz kabul etmedi.
               *[other] { $computer } bilgisayarının ana bilgisayarı artık { $main_computer }, ama diğer bilgisayarlarınızdan hiçbiri { $computer } bilgisayarını henüz kabul etmedi.
            }
    }
    .help = Ana bilgisayarınızın açık ve bağlı olduğundan emin olun, ardından yeniden deneyin.
report_unreadable = Birlikte geleceklerin listesi okunamadı.
    .help = Biraz sonra yeniden deneyin.
safety_level_failed = Seçtiğiniz güvenlik düzeyi kaydedilemedi.
    .help = Yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
safety_level_not_set = { $computer ->
        [here] Bu bilgisayarda henüz bir güvenlik düzeyi seçilmemiş.
        [unnamed] O bilgisayarda henüz bir güvenlik düzeyi seçilmemiş.
       *[other] { $computer } bilgisayarında henüz bir güvenlik düzeyi seçilmemiş.
    }
    .help = Bir düzey seçin.
safety_level_refused = { -cortexkit }, hesabınızın ayarları değiştirme izni olup olmadığını anlayamıyor. Bu yüzden güvenlik düzeyi ayarlanamıyor.
    .help = cortexkit.io/support adresinden yardım isteyin.
safety_level_unavailable = Güvenlik düzeyi bu yolla değiştirilemez, çünkü değişikliği onaylamanız gerekir.
    .help = Alfonso uygulamasında değiştirin.
service_not_loaded = { $computer ->
        [here] { -cortexkit } hizmeti bu bilgisayarda doğru kurulmamış, bu yüzden başlatılamıyor.
        [unnamed] { -cortexkit } hizmeti o bilgisayarda doğru kurulmamış, bu yüzden başlatılamıyor.
       *[other] { -cortexkit } hizmeti { $computer } bilgisayarında doğru kurulmamış, bu yüzden başlatılamıyor.
    }
    .help = Kurulumu yeniden çalıştırın. Bunu düzeltir.
service_not_running = { $computer ->
        [here] { -cortexkit } hizmeti bu bilgisayarda çalışmıyor.
        [unnamed] { -cortexkit } hizmeti o bilgisayarda çalışmıyor.
       *[other] { -cortexkit } hizmeti { $computer } bilgisayarında çalışmıyor.
    }
    .help = Hizmeti başlatın, sonra yeniden deneyin.
service_port_in_use = { -cortexkit } hizmeti için gereken bağlantı noktasını başka bir program kullanıyor.
    .help = Bağlantı noktasını boşaltın veya ayarlardan başka birini seçin.
service_start_blocked = Bir güncellemenin geri alınması tamamlanmadığı için { -cortexkit } hizmeti başlatılamıyor.
    .help = Önce güncellemeyi geri alma işlemini tamamlayın.
service_state_unknown = Denetim, { -cortexkit } hizmetinin çalışıp çalışmadığını anlayamadı.
service_stop_marker_stale = { -cortexkit } hizmeti çalışıyor, ama kayıtta hâlâ durdurulmuş görünüyor. Bir şey yapmanız gerekmiyor.
service_stopped = { -cortexkit } hizmeti bilerek durdurulmuş.
    .help = İhtiyacınız olduğunda yeniden başlatın.
settings_change_refused = { -cortexkit } bu hesabın ayarları değiştirmesine izin vermiyor.
    .help = { -cortexkit } hangi hesapla çalışıyorsa o hesabı kullanın.
settings_protection_off = Ayar koruması kapalı.
    .help = Ayar değişikliklerinin onayınızı beklemesini istiyorsanız açın.
settings_waiting = { $count ->
        [missing] Bazı ayar değişiklikleri onayınızı bekliyor.
        [one] Bir ayar değişikliği onayınızı bekliyor.
       *[other] { $count } ayar değişikliği onayınızı bekliyor.
    }
    .help = Onaylamadan önce neyin değiştiğine bakın.
setup_did_not_start = { $computer ->
        [here] Kurulum bu bilgisayarda başlatılamadı.
        [unnamed] Kurulum o bilgisayarda başlatılamadı.
       *[other] Kurulum { $computer } bilgisayarında başlatılamadı.
    }
    .help = Yeniden deneyin. Sorun sürerse cortexkit.io/support adresinden yardım isteyin.
setup_part_failed = Kurulum bu bölümü tamamlayamadı.
    .help = Neyin engellediği kurulum günlüğünde yazıyor.
setup_part_limited = Bu bölüm kuruldu ama henüz yalnızca kısmen çalışıyor.
setup_part_skipped = Kurulum bu bölümü olduğu gibi bıraktı.
    .help = { -cortexkit } kendini denetlesin, ardından yeniden deneyin.
several_computers = Eşleştirilmiş bilgisayarlarınızdan birkaçı bu adı taşıyor.
    .help = Birine başka bir ad verin, sonra yeniden deneyin.
signature_not_accepted = Uygulamanın gerçekten { -cortexkit } tarafından yayımlandığı doğrulanamadı, bu yüzden açılmadı.
    .help = Uygulamayı açmadan önce kurulumu yeniden çalıştırın. Doğru uygulamayı geri getirir.
stack_container_unproven = { $program ->
        [missing] Bir program, bu kuruluma ait olup olmadığı kesin olmadığı için durdurulmadı.
       *[other] { $program }, bu kuruluma ait olup olmadığı kesin olmadığı için durdurulmadı.
    }
stack_executable_changed = { $program ->
        [missing] Bir program, artık { -cortexkit } tarafından başlatılan program olmadığı için durdurulmadı.
       *[other] { $program }, artık { -cortexkit } tarafından başlatılan program olmadığı için durdurulmadı.
    }
stack_identity_unreadable = { $program ->
        [missing] Bir program durdurulmadı, çünkü { -cortexkit } onun hangi program olduğunu anlayamadı.
       *[other] { $program } durdurulmadı, çünkü { -cortexkit } onun hangi program olduğunu anlayamadı.
    }
stack_manager_error = Sistemin, { -cortexkit } tarafından isteneni yapıp yapmadığı kesin değil.
    .help = Yeniden denemeden önce { -cortexkit } kendini denetlesin.
stack_presence_declined = Siz olduğunuz doğrulanmadığı için { -cortexkit } başlatılmadı veya durdurulmadı.
    .help = Yeniden deneyin ve soruyu cevaplayın.
stack_presence_unavailable = “Siz olduğunuzu doğrulayın” çalışmadığı için { -cortexkit } başlatılmadı veya durdurulmadı.
    .help = Bilgisayarın kendi ekranında yeniden deneyin.
stack_roster_malformed = { -cortexkit } tarafından başlatılan programların kaydı bozulmuş.
    .help = { -cortexkit } kendini denetlesin.
stack_roster_unknown_version = Bu { -cortexkit } sürümü, başlattığı programların kaydını okuyamıyor.
    .help = Güncelleme olup olmadığına bakın.
stack_roster_unreadable = { -cortexkit } tarafından başlatılan programların kaydı okunamıyor.
    .help = { -cortexkit } kendini denetlesin.
status_unread = { -cortexkit }, birleştirilmeyi bekleyen bir bilgisayar olup olmadığını öğrenemedi.
    .help = Biraz sonra yeniden deneyin.
still_connecting = { $computer ->
        [here] { $main_computer ->
                [missing] Bu bilgisayarın ana bilgisayarınızla bağlantısı henüz hazır değil.
                [unnamed] Bu bilgisayarın ana bilgisayarınızla bağlantısı henüz hazır değil.
               *[other] Bu bilgisayarın ana bilgisayarınız olan { $main_computer } ile bağlantısı henüz hazır değil.
            }
        [unnamed] { $main_computer ->
                [missing] O bilgisayarın ana bilgisayarınızla bağlantısı henüz hazır değil.
                [unnamed] O bilgisayarın ana bilgisayarınızla bağlantısı henüz hazır değil.
               *[other] O bilgisayarın ana bilgisayarınız olan { $main_computer } ile bağlantısı henüz hazır değil.
            }
       *[other] { $main_computer ->
                [missing] { $computer } bilgisayarının ana bilgisayarınızla bağlantısı henüz hazır değil.
                [unnamed] { $computer } bilgisayarının ana bilgisayarınızla bağlantısı henüz hazır değil.
               *[other] { $computer } bilgisayarının ana bilgisayarınız olan { $main_computer } ile bağlantısı henüz hazır değil.
            }
    }
    .help = Ana bilgisayarınızın açık ve bağlı olduğundan emin olun, ardından yeniden deneyin.
system_too_old = { $system ->
        [macos] { $needs ->
                [missing] Yüklü macOS, { -cortexkit } için çok eski.
               *[other] { $has ->
                        [missing] Yüklü macOS çok eski. { -cortexkit } için gereken sürüm: macOS { $needs }.
                       *[other] Yüklü macOS { $has } çok eski. { -cortexkit } için gereken sürüm: macOS { $needs }.
                    }
            }
       *[other] { $needs ->
                [missing] Yüklü Linux, uygulama için çok eski.
               *[other] { $has ->
                        [missing] Yüklü Linux, uygulama için çok eski. Gereken sürüm: { $needs }.
                       *[other] Yüklü Linux, uygulama için çok eski. Gereken sürüm: { $needs }, yüklü sürüm: { $has }.
                    }
            }
    }
    .help = Sistemi güncelleyin veya başka bir bilgisayar kullanın.
took_too_long = Uygulamanın denetlenmesi çok uzun sürdü, bu yüzden uygulama açılmadı.
    .help = Yeniden deneyin.
unfinished_app_protection = Uygulama bağlanamıyor, Fonsolarınızın komutları da kayıtlı anahtarları kullanamıyor.
    .help = Kurulumu yeniden çalıştırın. Bunun için eksik olan korumayı açar.
unfinished_command_limits = Fonsolarınızın komutları, sınırlı oldukları durumlarda bile SSH anahtarlarınızı kullanabiliyor ve { -cortexkit } dosyalarını değiştirebiliyor.
    .help = Kurulumu yeniden çalıştırın. Eksik olan korumayı yükler.
unfinished_confirm_needs_password = { $computer ->
        [here] Bu bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
        [unnamed] O bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
       *[other] { $computer } bilgisayarındaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
    }
    .help = Kullanıcı hesabı için bir parola belirleyin.
unfinished_confirm_needs_service = { $computer ->
        [here] Linux sisteminin parola soran parçası eksik olduğu için “Siz olduğunuzu doğrulayın” bu bilgisayarda çalışmıyor.
        [unnamed] Linux sisteminin parola soran parçası eksik olduğu için “Siz olduğunuzu doğrulayın” o bilgisayarda çalışmıyor.
       *[other] Linux sisteminin parola soran parçası eksik olduğu için “Siz olduğunuzu doğrulayın” { $computer } bilgisayarında çalışmıyor.
    }
    .help = Bilgisayarda yönetici hesabı olan biri bu parçayı yükleyebilir. Paketin adı Ubuntu ve Debian sistemlerinde “polkitd”, Fedora ve Red Hat sistemlerinde “polkit”. Masaüstünün ayrıca parola soran kendi penceresi olmalı, örneğin “polkit-kde-agent-1”.
unfinished_confirm_not_set_up = { $computer ->
        [here] Bu bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
        [unnamed] O bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
       *[other] { $computer } bilgisayarı henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
    }
    .help = Kurulumu yeniden çalıştırın. Eksik olanı tamamlar.
unfinished_confirm_outdated = { $computer ->
        [here] “Siz olduğunuzu doğrulayın” sorusu yalnızca bu bilgisayarın kendi ekranında cevaplanabiliyor, başka yerden cevaplanamıyor.
        [unnamed] “Siz olduğunuzu doğrulayın” sorusu yalnızca o bilgisayarın kendi ekranında cevaplanabiliyor, başka yerden cevaplanamıyor.
       *[other] “Siz olduğunuzu doğrulayın” sorusu yalnızca { $computer } bilgisayarının kendi ekranında cevaplanabiliyor, başka yerden cevaplanamıyor.
    }
    .help = Soruyu başka bir cihazdan da cevaplamak istiyorsanız kurulumu yeniden çalıştırın.
unfinished_powershell = { $computer ->
        [here] Fonsolarınız bu bilgisayarda komut çalıştıramıyor.
        [unnamed] Fonsolarınız o bilgisayarda komut çalıştıramıyor.
       *[other] Fonsolarınız { $computer } bilgisayarında komut çalıştıramıyor.
    }
    .help = Kurulumu yeniden çalıştırın. Bunun için eksik olan PowerShell 7 programını yükler.
unfinished_ranking_model = Anlama göre arama çalışıyor ama en iyi sonuçları henüz en üste koyamıyor.
    .help = Kurulumu yeniden çalıştırın. Bunun için gereken modeli indirir.
unfinished_recovery_key_change = Kurtarma anahtarınızın değiştirilmesi henüz tamamlanmadı.
    .help = Kurtarma anahtarına güvenmeden önce onu kontrol edin.
unfinished_recovery_key_conflict = Bilgisayarlarınızda farklı kurtarma anahtarları var.
    .help = Hangi bilgisayarda hangi kurtarma anahtarının olduğuna bakın.
unfinished_recovery_key_elsewhere = { $computer ->
        [here] Bu bilgisayarda kurtarma anahtarı yok, ama başka bir bilgisayarınızda var.
        [unnamed] O bilgisayarda kurtarma anahtarı yok, ama başka bir bilgisayarınızda var.
       *[other] { $computer } bilgisayarında kurtarma anahtarı yok, ama başka bir bilgisayarınızda var.
    }
    .help = { $computer ->
        [here] Aynı kurtarma anahtarını bu bilgisayarda da kullanın.
        [unnamed] Aynı kurtarma anahtarını o bilgisayarda da kullanın.
       *[other] Aynı kurtarma anahtarını { $computer } bilgisayarında da kullanın.
    }
unfinished_recovery_key_missing = Bilgisayarlarınızın hiçbirinde kurtarma anahtarı yok. Kasanın kendi anahtarı kaybolursa kasayı kimse açamaz.
    .help = İhtiyaç duymadan önce bir kurtarma anahtarı oluşturun.
unfinished_recovery_key_unheard = { $computer ->
        [here] Bu bilgisayarda kurtarma anahtarı yok, başka bir bilgisayarınız da kendisinde olup olmadığını henüz bildirmedi.
        [unnamed] O bilgisayarda kurtarma anahtarı yok, başka bir bilgisayarınız da kendisinde olup olmadığını henüz bildirmedi.
       *[other] { $computer } bilgisayarında kurtarma anahtarı yok, başka bir bilgisayarınız da kendisinde olup olmadığını henüz bildirmedi.
    }
    .help = Yeni bir anahtar oluşturmadan önce diğer bilgisayarlarınıza bakın.
unfinished_safety_level = Henüz bir güvenlik düzeyi seçilmedi. Fonsolarınızın yapabileceklerini şimdilik yalnızca her bölümün kendi ayarları sınırlıyor.
    .help = Bir güvenlik düzeyi seçmek için kurulumu yeniden çalıştırın.
unfinished_search_models = Anlama göre arama için gereken modeller henüz indirilmedi, bu yüzden arama yalnızca birebir aynı kelimeleri buluyor.
    .help = Kurulumu yeniden çalıştırın. Modelleri indirir.
unfinished_setup_cut_off = Kurulum tamamlanmadan sona erdi, bu yüzden bazı { -cortexkit } bölümleri eksik olabilir.
    .help = Kurulumu yeniden çalıştırın. Eksik olanı tamamlar.
unfinished_vault_closed = Kasa kapalı olduğu için kayıtlı anahtarlarınız kullanılamıyor. Bunun nedeni eksik bir parola değil.
    .help = { $computer ->
        [here] Bu bilgisayarda kasanın durumuna bakın.
        [unnamed] O bilgisayarda kasanın durumuna bakın.
       *[other] { $computer } bilgisayarında kasanın durumuna bakın.
    }
unfinished_vault_locked = { $computer ->
        [here] Bu bilgisayar açıldığından beri kasa kilitli, bu yüzden kayıtlı anahtarlarınız kullanılamıyor.
        [unnamed] O bilgisayar açıldığından beri kasa kilitli, bu yüzden kayıtlı anahtarlarınız kullanılamıyor.
       *[other] { $computer } bilgisayarı açıldığından beri kasa kilitli, bu yüzden kayıtlı anahtarlarınız kullanılamıyor.
    }
    .help = Kasanın parolasını girin.
unfinished_vault_missing = Kasa henüz kurulmadığı için Fonsolarınız oturum açamıyor ve kayıtlı anahtarları kullanamıyor.
    .help = Kurulumu yeniden çalıştırın. Kasayı kurar.
unfinished_vault_protection = Fonsolarınızın komutları kayıtlı anahtarlarınızı kullanamıyor.
    .help = Kurulumu yeniden çalıştırın. Bunun için eksik olan korumayı açar.
update_cleanup_blocked = Disk neredeyse dolu, ama bir güncellemenin kayıtlı verileri henüz silinemiyor.
    .help = Diskin başka bir yerinde biraz yer açın.
update_closed_low_space = Disk neredeyse dolu olduğu için bir güncellemenin kayıtlı verileri planlanandan önce silindi. Bu güncelleme artık geri alınamaz.
update_did_not_start = Güncellemenin başlayıp başlamadığı belli değil.
    .help = Yeniden denemeden önce son güncellemeye bakın.
update_failed = Güncelleme başarısız oldu, tüm bölümler eski sürümlerinde.
    .help = Daha sonra yeniden deneyin.
update_interrupted = { $step ->
        [missing] Bir güncelleme tamamlanmadan durdu.
       *[other] { $total ->
                [missing] Bir güncelleme { $step }. adımda, tamamlanmadan durdu.
               *[other] Bir güncelleme { $total } adımın { $step }. adımında durdu.
            }
    }
    .help = Güncellemeye bakın veya onu geri alın.
update_module_unhealthy = { $module ->
        [missing] Bir { -cortexkit } bölümü, bir güncellemeden beri çalışmıyor.
       *[other] { $module }, bir güncellemeden beri çalışmıyor.
    }
    .help = Güncellemeye bakın veya onu geri alın.
update_not_finished = { $updated ->
        [missing] { $not_updated ->
                [missing] Güncelleme tamamlanmadı.
               *[other] Güncelleme tamamlanmadı. Henüz güncellenmeyen: { $not_updated }.
            }
       *[other] { $not_updated ->
                [missing] Güncelleme tamamlanmadı. Güncellenen: { $updated }.
               *[other] Güncelleme tamamlanmadı. Güncellenen: { $updated }. Henüz güncellenmeyen: { $not_updated }.
            }
    }
    .help = Tamamlamak için güncellemeyi yeniden başlatın.
update_plan_not_possible = { -cortexkit } bu güncellemeyi yapmanın güvenli bir yolunu bulamadı.
    .help = { -cortexkit } kendini denetlesin, ardından yeniden deneyin.
update_record_unreadable = Bir güncellemenin kaydı okunamıyor.
    .help = cortexkit.io/support adresinden yardım isteyin.
update_recovered = Yarıda kalan önceki güncelleme sonuçlandı: tamamlandı veya geri alındı.
    .help = Diğer güncellemelere devam edebilirsiniz.
update_recovery_failed = Önceki bir güncelleme yarıda kaldı. Ne tamamlanabildi ne de geri alınabildi.
    .help = Yeniden deneyin. Sorun sürerse cortexkit.io/support adresinden yardım isteyin.
update_run_not_found = Bu güncellemenin ayrıntıları artık yok.
    .help = Onun yerine son güncellemeye bakın.
update_running = Bir güncelleme hâlâ sürüyor.
update_undo_interrupted = Bir güncellemenin geri alınması yarıda kaldı.
    .help = Güncellemeye bakın veya geri almayı sürdürün.
update_undo_running = Bir güncelleme şu anda geri alınıyor.
update_undo_unconfirmed = Bir güncellemenin geri alınmasının hâlâ sürüp sürmediği belli değil.
    .help = { -cortexkit } yazılımını başlatmadan önce güncellemeye yeniden bakın.
vault_did_not_restart = { -credential-vault } durduruldu ve yeniden başlamadı.
    .help = { -cortexkit } hizmetini yeniden başlatmayı deneyin. Bu işe yaramazsa { -cortexkit } kendini denetlesin.
vault_key_missing = { $computer ->
        [here] Bu bilgisayar kasayı açan bir anahtar bulamıyor.
        [unnamed] O bilgisayar kasayı açan bir anahtar bulamıyor.
       *[other] { $computer } bilgisayarı kasayı açan bir anahtar bulamıyor.
    }
    .help = Bilgisayarın parola deposuna bakın veya kasayı, anahtarın bulunduğu bir cihazda açın.
vault_key_store_unavailable = { $computer ->
        [here] Bu bilgisayarın parola deposu kilitli olduğu veya yanıt vermediği için kasa kendi anahtarını alamıyor.
        [unnamed] O bilgisayarın parola deposu kilitli olduğu veya yanıt vermediği için kasa kendi anahtarını alamıyor.
       *[other] { $computer } bilgisayarının parola deposu kilitli olduğu veya yanıt vermediği için kasa kendi anahtarını alamıyor.
    }
    .help = Kasanın kendi anahtarını okuyabilmesi için parola deposunun kilidini açın.
vault_locked = Kasa kayıtlı anahtarlarınızı okuyamıyor.
    .help = { $computer ->
        [here] Bu bilgisayarda kasanın durumuna bakın.
        [unnamed] O bilgisayarda kasanın durumuna bakın.
       *[other] { $computer } bilgisayarında kasanın durumuna bakın.
    }
vault_password_needed = Kasa, parolası girilene kadar kayıtlı anahtarlarınızı okuyamıyor.
    .help = Kasanın parolasını girin.
vault_waits_for_password = Kasa, parolasının girilmesini bekliyor.
    .help = Kasanın kilidini açın, sonra yeniden deneyin.
verify_cancelled = “Siz olduğunuzu doğrulayın” sorusu, bir cevap geçerli sayılmadan kapatıldı.
    .help = Hâlâ istiyorsanız yeniden deneyin.
verify_declined = “Siz olduğunuzu doğrulayın” sorusuna hayır cevabı verildi.
verify_setup_needed = { $computer ->
        [here] Bu bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
        [unnamed] O bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
       *[other] { $computer } bilgisayarı henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
    }
    .help = Kurulumu yeniden çalıştırın. Eksik olanı tamamlar.
verify_unavailable = { $computer ->
        [here] “Siz olduğunuzu doğrulayın” bu bilgisayarda çalışmadı.
        [unnamed] “Siz olduğunuzu doğrulayın” o bilgisayarda çalışmadı.
       *[other] “Siz olduğunuzu doğrulayın” { $computer } bilgisayarında çalışmadı.
    }
    .help = Yeniden deneyin veya eşleştirilmiş başka bir cihazda yapın.
