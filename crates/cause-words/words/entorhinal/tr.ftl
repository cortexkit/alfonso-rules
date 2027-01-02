agent_coordination_not_running = “Ajan Koordinasyonu”nun başlamasını bekleyin
    .help = Ardından projenin yeni klasörünü tekrar seçin.

agent_coordination_too_old = Önce “Ajan Koordinasyonu”nu güncelleyin
    .help = Ardından projenin yeni klasörünü tekrar seçin.

agents_and_projects_too_old = Önce “Fonsolar ve Projeler”i güncelleyin
    .help = Ardından projenin yeni klasörünü tekrar seçin.

fonsos_not_taken_over = Yedekteki Fonsoları devralmak
    .help = Yedekte hangi bilgisayardan alındığı yazmıyor, bu yüzden Fonsolar otomatik olarak devralınmadı. Bunu “Bilgisayarlar” sayfasında yapabilirsiniz.

connect_first = { $computer ->
        [missing] Bilgisayarı önce diğer bilgisayarlarınızdan birine bağlayın
       *[other] Bilgisayarı önce { $computer } bilgisayarına bağlayın
    }
    .help = { $computer ->
        [missing] Kaybolan bilgisayar Fonsolarını diğer bilgisayarlarınızla paylaşıyordu. Yedeğin geri yükleneceği bilgisayarı bunlardan birine bağlayın, sonra geri yüklemeyi yeniden başlatın.
       *[other] Kaybolan bilgisayar Fonsolarını diğer bilgisayarlarınızla paylaşıyordu. Yedeğin geri yükleneceği bilgisayarı { $computer } bilgisayarına bağlayın, sonra geri yüklemeyi yeniden başlatın.
    }
other_group = Bu yedek, zaten başka bilgisayarlarla aynı grupta olan bir bilgisayara geri yüklenemez.
    .help = Yedeği başka hiçbir bilgisayarla aynı grupta olmayan bir bilgisayara geri yükleyin.
fonsos_waiting_for_fleet = Ana bilgisayarınız erişilebilir olana kadar bekleyin
    .help = O zaman kaybolan bilgisayarın Fonsoları kendiliğinden geri gelir. Ana bilgisayar kapalıysa açın.
projects_need_folder = { $projects ->
        [one] { $projects } projesi için klasör seçin
       *[other] Her proje için bir klasör seçin: { $projects }
    }
    .help = { $projects ->
        [one] { $computer ->
                [here] Projenin klasörü kaybolan bilgisayardaydı. Proje dosyalarının bu bilgisayardaki yerini seçin. Dosyalar henüz orada değilse önce onları sakladığınız yerden alın.
                [unnamed] Projenin klasörü kaybolan bilgisayardaydı. Proje dosyalarının yedeğin geri yüklendiği bilgisayardaki yerini seçin. Dosyalar henüz orada değilse önce onları sakladığınız yerden alın.
               *[other] Projenin klasörü kaybolan bilgisayardaydı. Proje dosyalarının { $computer } bilgisayarındaki yerini seçin. Dosyalar henüz orada değilse önce onları sakladığınız yerden alın.
            }
       *[other] { $computer ->
                [here] Projelerin klasörleri kaybolan bilgisayardaydı. Her projenin dosyalarının bu bilgisayardaki yerini seçin. Dosyalar henüz orada değilse önce onları sakladığınız yerden alın.
                [unnamed] Projelerin klasörleri kaybolan bilgisayardaydı. Her projenin dosyalarının yedeğin geri yüklendiği bilgisayardaki yerini seçin. Dosyalar henüz orada değilse önce onları sakladığınız yerden alın.
               *[other] Projelerin klasörleri kaybolan bilgisayardaydı. Her projenin dosyalarının { $computer } bilgisayarındaki yerini seçin. Dosyalar henüz orada değilse önce onları sakladığınız yerden alın.
            }
    }
recovery_open = Bilgisayarlarınız, hepsi için geçerli olan izinleri hâlâ birleştiriyor. Bu yüzden henüz yeni bir ana bilgisayar seçemezsiniz. Henüz bitirmeyen bilgisayarlar: { $computers }.
    .help = Bu işlem tamamlanana kadar bekleyin, sonra yeni ana bilgisayarı seçin.
move_part_not_on_target = Fonsonun ihtiyaç duyduğu { $part }, { $computer } bilgisayarında kullanılamıyor.
    .help = { $computer } bilgisayarında Alfonso’yu açıp bu parçanın yüklü ve çalışır durumda olduğunu kontrol edin. Sonra Fonsoyu taşımayı yeniden deneyin.
name_taken_in_workspace = { $project ->
        [missing] “{ $workspace }” adlı çalışma alanında { $name } adlı bir Fonso zaten var.
       *[other] “{ $workspace }” adlı çalışma alanındaki “{ $project }” adlı projede { $name } adlı bir Fonso zaten var.
    }
    .help = Taşımak istediğiniz projede de aynı adda bir Fonso var. İkisinden birine başka bir ad verin, sonra projeyi yeniden taşıyın.
reports_across_workspaces = { $workspace ->
        [missing] { $fonso } adlı Fonsonun yöneticisi olan { $supervisor }, projeyle birlikte taşınmıyor.
       *[other] { $fonso } adlı Fonsonun yöneticisi olan { $supervisor }, “{ $workspace }” adlı çalışma alanında kalıyor.
    }
    .help = İkisinin aynı çalışma alanında olması gerekiyor. { $fonso } için başka bir yönetici seçin, sonra projeyi yeniden taşıyın.
more_reports_across_workspaces = { $count ->
        [0] Yöneticisi projeyle birlikte taşınmayan başka Fonsolar da var.
        [one] Yöneticisi projeyle birlikte taşınmayan bir Fonso daha var.
       *[other] Yöneticisi projeyle birlikte taşınmayan { $count } Fonso daha var.
    }
ask_create_project = “{ $computer }” bilgisayarında “{ $name }” adlı proje oluşturulsun mu?
ask_create_project_in = “{ $computer }” bilgisayarındaki “{ $workspace }” adlı çalışma alanında “{ $name }” adlı proje oluşturulsun mu?
ask_create_project_and_workspace = “{ $computer }” bilgisayarında “{ $workspace }” adlı yeni bir çalışma alanı ve içinde “{ $name }” adlı proje oluşturulsun mu?
ask_create_workspace = “{ $computer }” bilgisayarında “{ $name }” adlı çalışma alanı oluşturulsun mu?
ask_move_project_to_workspace = “{ $computer }” bilgisayarında “{ $name }” adlı proje “{ $workspace }” çalışma alanına taşınsın mı?
ask_mail_assign = “{ $fonso }”, “{ $computer }” bilgisayarında “{ $address }” adresine gelen e-postaları okuyabilsin mi?
ask_mail_assign_and_limit = “{ $fonso }”, “{ $computer }” bilgisayarında “{ $address }” adresine gelen e-postaları okuyabilsin ve tüm bilgisayarlarda diğer e-postalara erişimi kaldırılsın mı?
ask_mail_move = “{ $computer }” bilgisayarında “{ $address }” adresine gelen e-postalar artık “{ $fonso }” adlı Fonsoya atansın mı?
ask_mail_move_and_limit = “{ $computer }” bilgisayarında “{ $address }” adresine gelen e-postalar artık “{ $fonso }” adlı Fonsoya atansın ve bu Fonso için tüm bilgisayarlarda diğer e-postalara erişim kaldırılsın mı?
ask_mail_widen = “{ $fonso }”, “{ $computer }” bilgisayarında “{ $address }” adresine gelen ve şu anda okuyamadığı e-postaları okuyabilsin mi?
ask_mail_lift_limit = “{ $fonso }”, buna izin veren her bilgisayarda Gmail ve Apple Mail üzerinden tüm e-postalara yeniden erişebilsin mi?

always_approve_for_workspace = Bu çalışma alanına proje eklemeye her zaman izin ver
approve_once = Bir kez izin ver
approve_outside_publishers_here = İzin verirseniz bu bilgisayar, burada adı geçen CortexKit dışındaki yayıncılara da yalnızca bu yükleme için güvenir.
approve_project_folder_here = Bundan sonra bu bilgisayardaki tüm Fonsolar proje klasörünü kullanabilir.
catalog_kind = { $kind ->
    [ability] Yetenekler
    [flow] Otomasyonlar
    [memory_profile] Bellek profilleri
    [persona] Personalar
    [plugin] Eklentiler
    [role] Roller
   *[skill] Beceriler
}
catalog_module_kind = { $kind ->
    [ability] Yetenekler ({ $name })
    [flow] Otomasyonlar ({ $name })
    [memory_profile] Bellek profilleri ({ $name })
    [persona] Personalar ({ $name })
    [plugin] Eklentiler ({ $name })
    [role] Roller ({ $name })
   *[skill] Beceriler ({ $name })
}
create_workspace_prompt = { $caller }, “{ $target }” adlı çalışma alanını oluşturmak istiyor.
create_workspace_title = { $caller }: { $target } çalışma alanını oluşturmak
deny = İzin verme
github_skill_commit = Commit: { $commit }
github_skill_hash = SHA-256: { $hash }
github_skill_label = GitHub becerisi ({ -fonsos-and-projects })
github_skill_not_checked = GitHub’dan geliyor. CortexKit bu beceriyi denetlemez ve sonradan geri çekemez.
install_has_unapproved_publisher = Bu yüklemede CortexKit dışından bir yayıncının paketleri de var. Bu yayıncıyı henüz onaylamadınız.
install_packages_prompt = { $caller }, { $target } paketini yüklemek istiyor.
install_packages_title = { $caller }: { $target } paketini yüklemek
outside_publisher = CortexKit dışındaki yayıncı
project_kind = Proje türü
register_project_prompt = { $caller }, “{ $target }” adlı projeyi eklemek istiyor.
register_project_title = { $caller }: { $target } projesini eklemek
trust_publisher_for_install = Yükle ve bu yayıncıya bu seferlik güven
