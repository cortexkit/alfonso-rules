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
        [missing] Kaybolan bilgisayar başka bilgisayarlarınızla eşitleniyordu. Yedeğin geri yükleneceği bilgisayarı bunlardan birine bağlayın, sonra geri yüklemeyi yeniden başlatın.
       *[other] Kaybolan bilgisayar başka bilgisayarlarınızla eşitleniyordu. Yedeğin geri yükleneceği bilgisayarı { $computer } bilgisayarına bağlayın, sonra geri yüklemeyi yeniden başlatın.
    }
other_group = Bu yedek, zaten başka bilgisayarlarla eşitlenen bir bilgisayara geri yüklenemez.
    .help = Yedeği başka hiçbir bilgisayarla eşitlenmeyen bir bilgisayara geri yükleyin.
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
computer_removed = { $computer ->
        [here] Bu bilgisayar hesabınızdan kaldırıldı. Bu yüzden Fonsoları şimdilik burada çalışmıyor.
        [unnamed] O bilgisayar hesabınızdan kaldırıldı. Bu yüzden Fonsoları şimdilik orada çalışmıyor.
       *[other] { $computer } hesabınızdan kaldırıldı. Bu yüzden Fonsoları şimdilik orada çalışmıyor.
    }
    .help = { $computer ->
        [here] Belki başka bir bilgisayarınızda çalışmaya başladılar bile. Yeniden burada çalışmalarını istiyorsanız bu bilgisayarda “Bilgisayarlar” sayfasını açıp buna izin verin.
        [unnamed] Belki başka bir bilgisayarınızda çalışmaya başladılar bile. Yeniden o bilgisayarda çalışmalarını istiyorsanız orada “Bilgisayarlar” sayfasını açıp buna izin verin.
       *[other] Belki başka bir bilgisayarınızda çalışmaya başladılar bile. Yeniden { $computer } bilgisayarında çalışmalarını istiyorsanız orada “Bilgisayarlar” sayfasını açıp buna izin verin.
    }
rest_changed = { $computer ->
        [here] “Bilgisayarlar” sayfasını açtığınızdan beri bu bilgisayarla ilgili bir şey değişti.
        [unnamed] “Bilgisayarlar” sayfasını açtığınızdan beri o bilgisayarla ilgili bir şey değişti.
       *[other] “Bilgisayarlar” sayfasını açtığınızdan beri { $computer } bilgisayarıyla ilgili bir şey değişti.
    }
    .help = { $computer ->
        [here] Sayfayı yeniden açıp Fonsoların burada çalışmasına izin var mı diye bakın. İzin yoksa burada yeniden çalışmalarına izin verebilirsiniz.
        [unnamed] Sayfayı o bilgisayarda yeniden açıp Fonsoların orada çalışmasına izin var mı diye bakın. İzin yoksa orada yeniden çalışmalarına izin verebilirsiniz.
       *[other] Sayfayı { $computer } bilgisayarında yeniden açıp Fonsoların orada çalışmasına izin var mı diye bakın. İzin yoksa orada yeniden çalışmalarına izin verebilirsiniz.
    }
not_resting = { $computer ->
        [here] Fonsolar bu bilgisayarda zaten çalışabiliyor.
        [unnamed] Fonsolar o bilgisayarda zaten çalışabiliyor.
       *[other] Fonsolar { $computer } bilgisayarında zaten çalışabiliyor.
    }
    .help = { $computer ->
        [here] Burada çalışmalarına yeniden izin vermeniz gerekmiyor.
        [unnamed] Orada çalışmalarına yeniden izin vermeniz gerekmiyor.
       *[other] Orada çalışmalarına yeniden izin vermeniz gerekmiyor.
    }
join_residence_unknown = { $computer ->
        [here] { $fonsos ->
                [one] Bu bilgisayar diğer bilgisayarlarınızla eşitlenemiyor, çünkü şu Fonsonun hangi bilgisayarda çalıştığı bilinmiyor: { $fonsos }.
               *[other] Bu bilgisayar diğer bilgisayarlarınızla eşitlenemiyor, çünkü şu Fonsoların hangi bilgisayarlarda çalıştığı bilinmiyor: { $fonsos }.
            }
        [unnamed] { $fonsos ->
                [one] O bilgisayar diğer bilgisayarlarınızla eşitlenemiyor, çünkü şu Fonsonun hangi bilgisayarda çalıştığı bilinmiyor: { $fonsos }.
               *[other] O bilgisayar diğer bilgisayarlarınızla eşitlenemiyor, çünkü şu Fonsoların hangi bilgisayarlarda çalıştığı bilinmiyor: { $fonsos }.
            }
       *[other] { $fonsos ->
                [one] { $computer } diğer bilgisayarlarınızla eşitlenemiyor, çünkü şu Fonsonun hangi bilgisayarda çalıştığı bilinmiyor: { $fonsos }.
               *[other] { $computer } diğer bilgisayarlarınızla eşitlenemiyor, çünkü şu Fonsoların hangi bilgisayarlarda çalıştığı bilinmiyor: { $fonsos }.
            }
    }
    .help = { $computer ->
        [here] Bu bilgisayarın önceki ana bilgisayarı bunu bildirebilirdi, ama ona ulaşılamıyor. Hâlâ sizdeyse onu açıp yeniden deneyin.
        [unnamed] O bilgisayarın önceki ana bilgisayarı bunu bildirebilirdi, ama ona ulaşılamıyor. Hâlâ sizdeyse onu açıp yeniden deneyin.
       *[other] { $computer } bilgisayarının önceki ana bilgisayarı bunu bildirebilirdi, ama ona ulaşılamıyor. Hâlâ sizdeyse onu açıp yeniden deneyin.
    }
shared_list_not_reached = { $computer ->
        [here] Bu bilgisayardaki Fonso ve proje verileri başka bir bilgisayardan kopyalandı. Bu veriler henüz kullanılamıyor, çünkü eşitlendikleri bilgisayarların hiçbirine ulaşılamıyor.
        [unnamed] O bilgisayardaki Fonso ve proje verileri başka bir bilgisayardan kopyalandı. Bu veriler henüz kullanılamıyor, çünkü eşitlendikleri bilgisayarların hiçbirine ulaşılamıyor.
       *[other] { $computer } bilgisayarındaki Fonso ve proje verileri başka bir bilgisayardan kopyalandı. Bu veriler henüz kullanılamıyor, çünkü eşitlendikleri bilgisayarların hiçbirine ulaşılamıyor.
    }
    .help = { $computer ->
        [here] Bunlardan birini açın ve bu bilgisayara bağlı olduğundan emin olun. Hiçbir şey değiştirilmedi.
        [unnamed] Bunlardan birini açın ve kopyalanan verilerin bulunduğu bilgisayara bağlı olduğundan emin olun. Hiçbir şey değiştirilmedi.
       *[other] Bunlardan birini açın ve { $computer } bilgisayarına bağlı olduğundan emin olun. Hiçbir şey değiştirilmedi.
    }
theme_not_listed = Katalog şu anda bu temayı sunmuyor.
    .help = Başka bir tema seçin veya daha sonra yeniden deneyin.
package_removed = CortexKit, temanın bu sürümünü Katalogdan kaldırdı.
    .help = Başka bir sürüm veya başka bir tema seçin.
version_withdrawn = Yayıncı, temanın bu sürümünü artık sunmuyor.
    .help = Başka bir sürüm veya başka bir tema seçin.
theme_service_unreachable = Kataloğa şu anda ulaşılamıyor.
    .help = İnternet bağlantısını kontrol edin, sonra yeniden deneyin.
theme_disk_full = { $computer ->
        [here] Bu bilgisayarda tema için yeterli boş alan yok.
        [unnamed] O bilgisayarda tema için yeterli boş alan yok.
       *[other] { $computer } bilgisayarında tema için yeterli boş alan yok.
    }
    .help = Biraz yer açın, sonra yeniden deneyin.
theme_package_broken = Bu temanın dosyalarında bir sorun var, bu yüzden tema kullanılmadı.
    .help = Daha sonra yeniden deneyin veya başka bir tema seçin.
theme_changed = Tema açılırken güncellendi.
    .help = Temayı yeniden açın.
ask_create_project = “{ $computer }” bilgisayarında “{ $name }” adlı proje oluşturulsun mu?
ask_create_project_in = “{ $computer }” bilgisayarındaki “{ $workspace }” adlı çalışma alanında “{ $name }” adlı proje oluşturulsun mu?
ask_create_project_and_workspace = “{ $computer }” bilgisayarında “{ $workspace }” adlı yeni bir çalışma alanı ve içinde “{ $name }” adlı proje oluşturulsun mu?
ask_create_workspace = “{ $computer }” bilgisayarında “{ $name }” adlı çalışma alanı oluşturulsun mu?
ask_move_project_to_workspace = “{ $computer }” bilgisayarında “{ $name }” adlı proje “{ $workspace }” çalışma alanına taşınsın mı?
ask_move_project_and_end_links = “{ $computer }” bilgisayarında “{ $name }” projesi “{ $workspace }” çalışma alanına taşınsın mı? { $fonso_2 ->
        [missing] { $report_workspace ->
                [missing] { $more ->
                        [missing] “{ $fonso }” artık “{ $supervisor }” yerine size bağlı olur.
                        [1] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” yerine; bir Fonso daha.
                       *[other] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” yerine; { $more } Fonso daha.
                    }
               *[other] { $more ->
                        [missing] “{ $fonso }” artık “{ $supervisor }” (“{ $report_workspace }”) yerine size bağlı olur.
                        [1] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” (“{ $report_workspace }”) yerine; bir Fonso daha.
                       *[other] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” (“{ $report_workspace }”) yerine; { $more } Fonso daha.
                    }
            }
       *[other] { $supervisor_2 ->
                [missing] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” yerine; “{ $fonso_2 }”, başka bir Fonso yerine.
               *[other] { $report_workspace ->
                        [missing] { $report_workspace_2 ->
                                [missing] { $more ->
                                        [missing] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” yerine.
                                        [1] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” yerine; bir Fonso daha.
                                       *[other] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” yerine; { $more } Fonso daha.
                                    }
                               *[other] { $more ->
                                        [missing] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” (“{ $report_workspace_2 }”) yerine.
                                        [1] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” (“{ $report_workspace_2 }”) yerine; bir Fonso daha.
                                       *[other] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” (“{ $report_workspace_2 }”) yerine; { $more } Fonso daha.
                                    }
                            }
                       *[other] { $report_workspace_2 ->
                                [missing] { $more ->
                                        [missing] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” (“{ $report_workspace }”) yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” yerine.
                                        [1] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” (“{ $report_workspace }”) yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” yerine; bir Fonso daha.
                                       *[other] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” (“{ $report_workspace }”) yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” yerine; { $more } Fonso daha.
                                    }
                               *[other] { $more ->
                                        [missing] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” (“{ $report_workspace }”) yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” (“{ $report_workspace_2 }”) yerine.
                                        [1] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” (“{ $report_workspace }”) yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” (“{ $report_workspace_2 }”) yerine; bir Fonso daha.
                                       *[other] Artık size bağlı olur: “{ $fonso }”, “{ $supervisor }” (“{ $report_workspace }”) yerine; “{ $fonso_2 }”, “{ $supervisor_2 }” (“{ $report_workspace_2 }”) yerine; { $more } Fonso daha.
                                    }
                            }
                    }
            }
    }
ask_mail_assign = “{ $fonso }”, “{ $computer }” bilgisayarında “{ $address }” adresine gelen e-postaları okuyabilsin mi?
ask_mail_assign_and_limit = “{ $fonso }”, “{ $computer }” bilgisayarında “{ $address }” adresine gelen e-postaları okuyabilsin ve tüm bilgisayarlarda diğer e-postalara erişimi kaldırılsın mı?
ask_mail_move = “{ $computer }” bilgisayarında “{ $address }” adresine gelen e-postalar artık “{ $fonso }” adlı Fonsoya atansın mı?
ask_mail_move_and_limit = “{ $computer }” bilgisayarında “{ $address }” adresine gelen e-postalar artık “{ $fonso }” adlı Fonsoya atansın ve bu Fonso için tüm bilgisayarlarda diğer e-postalara erişim kaldırılsın mı?
ask_mail_widen = “{ $fonso }”, “{ $computer }” bilgisayarında “{ $address }” adresine gelen ve şu anda okuyamadığı e-postaları okuyabilsin mi?
ask_mail_lift_limit = “{ $fonso }”, buna izin veren her bilgisayarda Gmail ve Apple Mail üzerinden tüm e-postalara yeniden erişebilsin mi?
ask_mail_end_all_and_lift = “{ $fonso }”, izin verilen tüm e-postaları yeniden okuyabilsin mi? “{ $addresses }” artık bu Fonsonun sorumluluğunda olmaz.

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
