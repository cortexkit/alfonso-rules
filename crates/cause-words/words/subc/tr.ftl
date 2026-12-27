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
