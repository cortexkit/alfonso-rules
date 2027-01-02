answered_elsewhere = Soru başka bir yerde yanıtlandı veya zaten kapanmıştı. Yanıtınız geçerli sayılmadı.
approval_key_unknown = Bu cihaz henüz o bilgisayardaki istekleri onaylayamıyor.
    .help = Bilgisayarın kendisinden veya orada onay verebilen başka bir cihazdan yanıtlayın.
approval_key_waits = Bu cihaz, o bilgisayardaki istekleri onaylamak için izin bekliyor.
    .help = Bilgisayarda bu cihazla ilgili soruyu yanıtlayın. Sonra yeniden deneyin.
approval_proof_invalid = Bilgisayar onayınızı doğrulayamadı. Hiçbir şey onaylanmadı.
    .help = Bilgisayarın kendisinden veya orada onay verebilen başka bir cihazdan yanıtlayın.
computer_needs_sign_in = Bu bilgisayarda { -cortexkit } yazılımını başlatmak için hesabınızda oturum açın.
    .help = Bu bilgisayarda oturum açın.

ask_approver_device = “{ $device }” cihazına ({ $kind ->
        [phone] telefon
        [paired_computer] eşleştirilmiş bilgisayar
       *[this_computer] bu bilgisayar
    }, { $fingerprint }) bu bilgisayardaki istekleri onaylama izni vermek. Bunu beklemiyorsanız reddedin
    .alone = “{ $device }” cihazı ({ $kind ->
        [phone] telefon
        [paired_computer] eşleştirilmiş bilgisayar
       *[this_computer] bu bilgisayar
    }, { $fingerprint }) bu bilgisayardaki istekleri onaylayabilsin mi? Bunu beklemiyorsanız reddedin.
ask_approver_key = “{ $device }” cihazına ({ $kind }, { $fingerprint }) bu bilgisayardaki istekleri onaylama izni vermek. Bunu beklemiyorsanız reddedin
    .alone = “{ $device }” cihazı ({ $kind }, { $fingerprint }) bu bilgisayardaki istekleri onaylayabilsin mi? Bunu beklemiyorsanız reddedin.
ask_reset_approvers = bu bilgisayarın hesabınızdaki kimliği değiştiği için onay verebilen cihazların listesini sıfırdan oluşturmak
    .alone = Bu bilgisayarın hesabınızdaki kimliği değişti. Onay verebilen cihazların listesi sıfırdan oluşturulsun mu?

helpers_not_ended = { -cortexkit }, bir bölümün başlattığı programların sona erdiğini doğrulayamadı. Bölümün verileri değiştirilmedi.
part_busy = { $module } şu anda başka bir işle meşgul.
    .help = Biraz sonra yeniden deneyin.
part_coming_back = { $module } verileri bir yedekten geri yükleniyor. Bu, saatler sürebilir.
    .help = Bu bitince { $module } yeniden başlar. O zaman tekrar deneyin.
part_needs_update = { $module } için gereken başka bir { -cortexkit } bölümü eksik veya çok eski.
    .help = Güncelleme olup olmadığına ve her şeyin yüklü olup olmadığına bakın.
part_not_installed = { $computer ->
        [here] { $module } bu bilgisayarda yüklü değil.
        [unnamed] { $module } o bilgisayarda yüklü değil.
       *[other] { $module }, { $computer } bilgisayarında yüklü değil.
    }
    .help = Kullanmak istiyorsanız yükleyin.
part_not_working = { $module } şu anda çalışamıyor.
part_settings_unreadable = { -cortexkit } onayladığınız ayarları okuyamıyor, bu yüzden { $module } başlatılamıyor.
    .help = Ayarları yeniden onaylayın veya { -cortexkit } kendini denetlesin.
part_starting = { $module } hâlâ başlatılıyor.
    .help = Biraz sonra yeniden deneyin.
part_stopped = { $module } çalışmıyor.
    .help = Yeniden başlatın. Bir daha durursa { -cortexkit } kendini denetlesin.
part_switched_off = { $module } kapatılmış.
    .help = Kullanmak istiyorsanız açın.
part_waits_for_settings = Ayarlarındaki veya programındaki bir değişiklik onaylanana kadar { $module } başlatılamıyor.
    .help = Onayınızı bekleyen değişikliklere bakın.
update_cut_off = Son güncelleme, nasıl sonuçlandığını bildirmeden sona erdi.
    .help = Güncellemeyi yeniden başlatın. Kalan işleri tamamlar veya geri alır.
verify_another_open = { -cortexkit } hâlâ önceki bir “Siz olduğunuzu doğrulayın” sorusuna cevap bekliyor.
    .help = O soruyu cevaplayın veya kapatın, sonra yeniden deneyin.
verify_declined = “Siz olduğunuzu doğrulayın” sorusuna hayır cevabı verildi.
verify_failed = { -cortexkit } siz olduğunuzu doğrulayamadı.
    .help = Yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
verify_needs_setup = { $computer ->
        [here] Bu bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
        [unnamed] O bilgisayar henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
       *[other] { $computer } bilgisayarı henüz “Siz olduğunuzu doğrulayın” için ayarlanmamış.
    }
    .help = Kurulumu yeniden çalıştırın. Eksik olanı tamamlar.
verify_no_password = { $computer ->
        [here] Bu bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
        [unnamed] O bilgisayardaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
       *[other] { $computer } bilgisayarındaki kullanıcı hesabınızın parolası yok, bu yüzden { -cortexkit } siz olduğunuzu doğrulayamıyor.
    }
    .help = Kullanıcı hesabı için bir parola belirleyin, sonra yeniden deneyin.
verify_nobody_here = { $computer ->
        [here] Bu bilgisayarda kimse oturum açmamış, bu yüzden “Siz olduğunuzu doğrulayın” sorusu gösterilemedi.
        [unnamed] O bilgisayarda kimse oturum açmamış, bu yüzden “Siz olduğunuzu doğrulayın” sorusu gösterilemedi.
       *[other] { $computer } bilgisayarında kimse oturum açmamış, bu yüzden “Siz olduğunuzu doğrulayın” sorusu gösterilemedi.
    }
    .help = Bilgisayarın başında oturum açın, sonra yeniden deneyin.
verify_not_for_root = { $computer ->
        [here] { -cortexkit } bu bilgisayarda “root” hesabıyla çalışıyor, “Siz olduğunuzu doğrulayın” ise bu hesapla çalışmaz.
        [unnamed] { -cortexkit } o bilgisayarda “root” hesabıyla çalışıyor, “Siz olduğunuzu doğrulayın” ise bu hesapla çalışmaz.
       *[other] { -cortexkit } { $computer } bilgisayarında “root” hesabıyla çalışıyor, “Siz olduğunuzu doğrulayın” ise bu hesapla çalışmaz.
    }
    .help = { -cortexkit } yazılımını kendi kullanıcı hesabınızla kurun ve kullanın.
verify_not_possible = { $computer ->
        [here] “Siz olduğunuzu doğrulayın” bu bilgisayarda çalışmıyor.
        [unnamed] “Siz olduğunuzu doğrulayın” o bilgisayarda çalışmıyor.
       *[other] “Siz olduğunuzu doğrulayın”, { $computer } bilgisayarında çalışmıyor.
    }
verify_only_in_app = Bu, terminalden onaylanamaz.
    .help = Alfonso uygulamasında yapın.
verify_timed_out = “Siz olduğunuzu doğrulayın” sorusuna zamanında cevap verilmedi.
    .help = Yeniden deneyin ve soruyu cevaplayın.
verify_wait_a_moment = “Siz olduğunuzu doğrulayın” sorusuna birkaç kez hayır cevabı verildi, bu yüzden bir sonraki soru için beklemek gerekiyor.
    .help = { LEFT($until) } sonra yeniden deneyin.
verify_withdrawn = “Siz olduğunuzu doğrulayın” sorusu, bir cevap geçerli sayılmadan kapatıldı.
    .help = Hâlâ istiyorsanız yeniden deneyin.
verify_wrong_password = Parola doğrulanmadı.
    .help = Bilgisayarda oturum açarken kullandığınız parolayla yeniden deneyin.

ask_add_parts = { $parts ->
        [one] { -cortexkit } kurulumuna { WORDS($parts, -cortexkit-part) } bölümünü eklemek
       *[other] { -cortexkit } kurulumuna şu bölümleri eklemek: { WORDS($parts, -cortexkit-part) }
    }. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { $parts ->
        [one] { -cortexkit } kurulumuna { WORDS($parts, -cortexkit-part) } bölümü eklensin mi?
       *[other] { -cortexkit } kurulumuna şu bölümler eklensin mi: { WORDS($parts, -cortexkit-part) }?
    } { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_approve_review = { $computer } bilgisayarından gelen isteği onaylamak. Önce orada da aynı kodun göründüğünü kontrol edin: { $code }
    .alone = { $computer } bilgisayarından gelen istek onaylansın mı? Önce orada da aynı kodun göründüğünü kontrol edin: { $code }
ask_change_level = { $from ->
        [missing] güvenlik düzeyini “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapmak
        [open] güvenlik düzeyini “Açık” yerine “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapmak
        [balanced] güvenlik düzeyini “Dengeli” yerine “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapmak
        [careful] güvenlik düzeyini “Dikkatli” yerine “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapmak
       *[locked] güvenlik düzeyini “Kilitli” yerine “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapmak
    }. { $count ->
        [0] Başka değişiklik yok
       *[other] { $count } ayar değişecek
    }. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { $from ->
        [missing] Güvenlik düzeyi “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapılsın mı?
        [open] Güvenlik düzeyi “Açık” yerine “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapılsın mı?
        [balanced] Güvenlik düzeyi “Dengeli” yerine “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapılsın mı?
        [careful] Güvenlik düzeyi “Dikkatli” yerine “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapılsın mı?
       *[locked] Güvenlik düzeyi “Kilitli” yerine “{ $to ->
                [open] Açık
                [balanced] Dengeli
                [careful] Dikkatli
               *[locked] Kilitli
            }” yapılsın mı?
    } { $count ->
        [0] Başka değişiklik yok
       *[other] { $count } ayar değişecek
    }. { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_control_parts = azami 30 dk { -cortexkit }’te bölüm durdurma/başlatma/değiştirme, değişen ayarları uygulama izni vermek. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Bilinmeyen program!
       *[program] { $program ->
            [missing] Bilinmeyen program!
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = Azami 30 dk { -cortexkit }’te bölüm durdurma/başlatma/değiştirme, değişen ayarları uygulama izni? { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Bilinmeyen program!
       *[program] { $program ->
            [missing] Bilinmeyen program!
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_delete_account = { -cortexkit } hesabınızı silmek. Silme işlemi başladıktan sonra geri alınamaz
    .alone = { -cortexkit } hesabınız silinsin mi? Silme işlemi başladıktan sonra geri alınamaz.
ask_keep_level = güvenlik düzeyini güncellemelerde de aynı tutmak. Şimdi hiçbir ayar değişmez. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = Güvenlik düzeyi güncellemelerde de aynı kalsın mı? Şimdi hiçbir ayar değişmez. { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_prepare_update = { -cortexkit } hizmetinin güncellemesini hazırlamak. Güncelleme önce denetlenir. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { -cortexkit } hizmetinin güncellemesi hazırlansın mı? Güncelleme önce denetlenir. { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_protection_off = ayar korumasını kapatmak. Açtığınız her program { -cortexkit } ayarlarını değiştirebilecek. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: bilinmeyen program
       *[program] { $program ->
            [missing] Dikkat: bilinmeyen program
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = Ayar koruması kapatılsın mı? Açtığınız her program { -cortexkit } ayarlarını değiştirebilecek. { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: bilinmeyen program.
       *[program] { $program ->
            [missing] Dikkat: bilinmeyen program.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_protection_on = ayar korumasını açmak. Ayar değişiklikleri siz onaylayınca geçerli olacak. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = Ayar koruması açılsın mı? Ayar değişiklikleri siz onaylayınca geçerli olacak. { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_release_name = { $module } için ayrılmış addan vazgeçmek. Başka bir program bu adı kullanabilecek. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { $module } için ayrılmış addan vazgeçilsin mi? Başka bir program bu adı kullanabilecek. { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_reload = { $module } bölümünü, ayarlarını yeniden okuması için yeniden başlatmak. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { $module } bölümü, ayarlarını yeniden okuması için yeniden başlatılsın mı? { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_remove_parts = { $parts ->
        [one] { -cortexkit } kurulumundan { WORDS($parts, -cortexkit-part) } bölümünü kaldırmak
       *[other] { -cortexkit } kurulumundan şu bölümleri kaldırmak: { WORDS($parts, -cortexkit-part) }
    }. Verileri silinmez. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { $parts ->
        [one] { -cortexkit } kurulumundan { WORDS($parts, -cortexkit-part) } bölümü kaldırılsın mı?
       *[other] { -cortexkit } kurulumundan şu bölümler kaldırılsın mı: { WORDS($parts, -cortexkit-part) }?
    } Verileri silinmez. { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_repair_parts = { $parts ->
        [one] { -cortexkit } ayarlarında { WORDS($parts, -cortexkit-part) } bölümünün kayıtlarını onarmak
       *[other] { -cortexkit } ayarlarında şu bölümlerin kayıtlarını onarmak: { WORDS($parts, -cortexkit-part) }
    }. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { $parts ->
        [one] { -cortexkit } ayarlarında { WORDS($parts, -cortexkit-part) } bölümünün kayıtları onarılsın mı?
       *[other] { -cortexkit } ayarlarında şu bölümlerin kayıtları onarılsın mı: { WORDS($parts, -cortexkit-part) }?
    } { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_rescan = { -cortexkit } hizmetinin ayar dosyasını onayladığınız andaki hâliyle geçerli kılmak. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: bilinmeyen program
       *[program] { $program ->
            [missing] Dikkat: bilinmeyen program
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { -cortexkit } hizmetinin ayar dosyası, onayladığınız andaki hâliyle geçerli olsun mu? { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: bilinmeyen program.
       *[program] { $program ->
            [missing] Dikkat: bilinmeyen program.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_restart = { $module } bölümünü yeniden başlatmak. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { $module } bölümü yeniden başlatılsın mı? { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_start = durdurulmuş olan { $module } bölümünü başlatmak. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = Durdurulmuş olan { $module } bölümü başlatılsın mı? { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_stop = { $module } bölümünü durdurmak. Biri başlatana kadar çalışmayacak. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { $module } bölümü durdurulsun mu? Biri başlatana kadar çalışmayacak. { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_swap = { $module } bölümünün çalışan kopyasını ara vermeden yenisiyle değiştirmek. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { $module } bölümünün çalışan kopyası ara vermeden yenisiyle değiştirilsin mi? { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
ask_update_service = { -cortexkit } hizmetini yeniden başlatmadan güncellemek. { $who ->
        [alfonso] İsteyen: Alfonso
        [unknown] Dikkat: Bilinmeyen bir program istiyor
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor
           *[other] İsteyen program: “{ $program }”
        }
    }
    .alone = { -cortexkit } hizmeti yeniden başlatılmadan güncellensin mi? { $who ->
        [alfonso] İsteyen: Alfonso.
        [unknown] Dikkat: Bilinmeyen bir program istiyor.
       *[program] { $program ->
            [missing] Dikkat: Bilinmeyen bir program istiyor.
           *[other] İsteyen program: “{ $program }”.
        }
    }
continue_no_progress = Geri yükleme üç kez yeniden başlatıldı, ama ilerlemedi.
    .help = Geri yüklemeye devam edin veya geri yüklemeyi geri alın.
module_not_stopped = Bir { -cortexkit } bölümü durmadığı için verileri henüz değiştirilemedi.
    .help = Yeniden denemek için geri yüklemeye devam edin.
copied_computer = { $computer ->
        [here] Bu bilgisayardaki { -cortexkit } başka bir bilgisayardan kopyalandı, bu yüzden burada henüz çalışmıyor.
        [unnamed] O bilgisayardaki { -cortexkit } başka bir bilgisayardan kopyalandı, bu yüzden orada henüz çalışmıyor.
       *[other] { $computer } bilgisayarındaki { -cortexkit } başka bir bilgisayardan kopyalandı, bu yüzden orada henüz çalışmıyor.
    }
    .help = Hangi bilgisayarla devam edeceğinizi seçin.
replaced_computer = { $computer ->
        [here] Başka bir bilgisayar bu bilgisayarın yerini aldı, bu yüzden { -cortexkit } burada çalışmıyor.
        [unnamed] Başka bir bilgisayar o bilgisayarın yerini aldı, bu yüzden { -cortexkit } orada çalışmıyor.
       *[other] Başka bir bilgisayar { $computer } bilgisayarının yerini aldı, bu yüzden { -cortexkit } orada çalışmıyor.
    }
    .help = { $computer ->
            [here] Diğer bilgisayarla devam edin. Bu bilgisayarı yeniden kullanırsanız buradaki Fonsolar ve sohbetleri kalıcı olarak silinebilir.
            [unnamed] Diğer bilgisayarla devam edin. Eski bilgisayarı yeniden kullanırsanız oradaki Fonsolar ve sohbetleri kalıcı olarak silinebilir.
           *[other] Diğer bilgisayarla devam edin. { $computer } bilgisayarını yeniden kullanırsanız oradaki Fonsolar ve sohbetleri kalıcı olarak silinebilir.
        }
note_approvers_start_anew = Cihazlarınız, siz yeniden izin verene kadar burada onay veremez.
note_approvers_place_adder = Bu bilgisayarı bu kodla ekleyen herkes, buradaki istekleri de onaylayabilir veya reddedebilir.
