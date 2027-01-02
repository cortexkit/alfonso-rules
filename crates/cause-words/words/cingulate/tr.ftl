app_too_old = Bunun için daha yeni bir Alfonso sürümü gerekiyor.
    .help = Alfonso uygulamasını güncelleyip yeniden deneyin.
approvals_unavailable = { $computer ->
        [here] Şu anda hiçbir şey onaylanamıyor. İzinleriniz olduğu gibi kalıyor.
        [unnamed] Bir bilgisayarda şu anda hiçbir şey onaylanamıyor. İzinleriniz olduğu gibi kalıyor.
       *[other] { $computer } bilgisayarında şu anda hiçbir şey onaylanamıyor. İzinleriniz olduğu gibi kalıyor.
    }
database_open_to_others = { $folder ->
        [missing] Bilgisayarda hesabı olan başka kişiler { -approvals } bölümünün verilerini okuyabiliyor.
       *[other] Bilgisayarda hesabı olan başka kişiler { $folder } klasöründeki { -approvals } bölümünün verilerini okuyabiliyor.
    }
    .help = Bu verilerin bulunduğu klasörün erişim izinlerini yalnızca siz açabilecek şekilde değiştirin.
modules_unknown = { -approvals }, CortexKit yazılımının hangi bölümlerinin bulunduğunu öğrenemedi.
    .help = Biraz sonra yeniden deneyin.
never_started = { -approvals } henüz hiç başlatılmadı, bu yüzden kontrol edilecek bir şey yok.
not_verified = Siz olduğunuz doğrulanmadığı için hiçbir şey değiştirilmedi.
    .help = Yeniden deneyin.
permission_too_large = Bu izin onaylanamıyor. Ya çok uzun ya da çok fazla eski iznin yerini almış.
    .help = İzni geri alıp yeniden verin. Mümkünse kapsamını daraltın.
permissions_expired = { $count ->
        [one] Diğer bilgisayarlarınız için verdiğiniz bir iznin süresi, izin gönderilemeden doldu.
       *[other] Diğer bilgisayarlarınız için verdiğiniz { $count } iznin süresi, izinler gönderilemeden doldu.
    }
    .help = O bilgisayarların çevrim içi olduğundan emin olun ve size sorulduğunda yeniden izin verin.
removals_waiting = { $count ->
        [one] Altı günden uzun süre önce bir izni geri aldınız, ama { $module } iznin kalktığını henüz doğrulamadı. O zamana kadar bu izni kullanmaya devam edebilir.
       *[other] Altı günden uzun süre önce { $count } izni geri aldınız, ama { $module } izinlerin kalktığını henüz doğrulamadı. O zamana kadar bu izinleri kullanmaya devam edebilir.
    }
    .help = { $module } bölümünü başlatın, çalışıyorsa yeniden başlatın. Kaldırdıysanız bir şey yapmanız gerekmiyor.
settings_unreadable = { -approvals } kendi ayarlarını okuyamıyor. Bu düzelene kadar gündelik onaylarda da siz olduğunuzu doğrulamanız istenecek.
    .help = { -approvals } bölümünün ayarlarını kontrol edin.
too_many_permissions = Bir kerede onaylanamayacak kadar çok izin seçildi.
    .help = Daha az izin seçin.

a_worker_wants_to_change = { $lead } için çalışan bir yardımcı ajan şunu değiştirmek istiyor: { $path }
a_worker_wants_to_change_in = { $lead } için çalışan bir yardımcı ajan şu klasörde { $count } dosya veya klasör değiştirmek istiyor: { $folder }
a_worker_wants_to_change_these = { $lead } için çalışan bir yardımcı ajan { $count } dosya veya klasör değiştirmek istiyor: { $paths }
a_worker_wants_to_change_unnamed_file = { $lead } için çalışan bir yardımcı ajan bir dosya değiştirmek istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
a_worker_wants_to_read = { $lead } için çalışan bir yardımcı ajan şunu okumak istiyor: { $path }
a_worker_wants_to_read_in = { $lead } için çalışan bir yardımcı ajan şu klasörde { $count } dosya veya klasör okumak istiyor: { $folder }
a_worker_wants_to_read_these = { $lead } için çalışan bir yardımcı ajan { $count } dosya veya klasör okumak istiyor: { $paths }
a_worker_wants_to_read_unnamed_file = { $lead } için çalışan bir yardımcı ajan bir dosya okumak istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
a_worker_wants_to_run = { $lead } için çalışan bir yardımcı ajan şunu çalıştırmak istiyor: { $command }
action = İşlem
allow_changes_covered_for_worker = Bu yardımcı ajanın işi bitene kadar değiştirmeye izin ver: “Kapsam” altındaki her şey
allow_changes_for_worker = Bu yardımcı ajanın işi bitene kadar değiştirmeye izin ver: { $file }
allow_changes_in_for_worker = Bu yardımcı ajanın işi bitene kadar değiştirmeye izin ver: { $folder } içindeki her şey
allow_commands_in_for_worker = Bu yardımcı ajanın işi bitene kadar çalıştırmaya izin ver: { $folder } klasöründeki komutlar
allow_commands_like_for_worker = Bu yardımcı ajanın işi bitene kadar çalıştırmaya izin ver: { $pattern } gibi komutlar
allow_every_command_for_worker = Bu yardımcı ajanın işi bitene kadar çalıştırmaya izin ver: tüm komutlar
allow_once = Bir kez izin ver
allow_reading_covered_for_worker = Bu yardımcı ajanın işi bitene kadar okumaya izin ver: “Kapsam” altındaki her şey
allow_reading_for_worker = Bu yardımcı ajanın işi bitene kadar okumaya izin ver: { $file }
allow_reading_in_for_worker = Bu yardımcı ajanın işi bitene kadar okumaya izin ver: { $folder } içindeki her şey
allow_this_command_for_worker = Bu yardımcı ajanın işi bitene kadar çalıştırmaya izin ver: bu komut
always_allow_changes = Her zaman değiştirmeye izin ver: { $file }
always_allow_changes_covered = Her zaman değiştirmeye izin ver: “Kapsam” altındaki her şey
always_allow_changes_in = Her zaman değiştirmeye izin ver: { $folder } içindeki her şey
always_allow_changes_to_everything_in = Her zaman değiştirmeye izin ver: { $folder } içindeki her şey
always_allow_commands_in = Her zaman çalıştırmaya izin ver: { $folder } klasöründeki komutlar
always_allow_commands_like = Her zaman çalıştırmaya izin ver: { $pattern } gibi komutlar
always_allow_every_command = Her zaman çalıştırmaya izin ver: tüm komutlar
always_allow_programs = Her zaman bu programlara bu proje için izin ver
always_allow_reading = Her zaman okumaya izin ver: { $file }
always_allow_reading_covered = Her zaman okumaya izin ver: “Kapsam” altındaki her şey
always_allow_reading_everything_in = Her zaman okumaya izin ver: { $folder } içindeki her şey
always_allow_reading_in = Her zaman okumaya izin ver: { $folder } içindeki her şey
always_allow_this_command = Her zaman çalıştırmaya izin ver: bu komut
always_let_programs_run_outside = Her zaman bu programların bu projede korumalı alanın dışında çalışmasına izin ver
changes_files = Dosyaları değiştirmek
command = Komut
command_not_read_in_full = { -agent-foundational-toolkit } bu komutun her bölümünü okuyamadı, bu yüzden komut burada gösterilmeyen dosyaları kullanabilir.
covers = Kapsam
do_not_allow = İzin verme
do_not_run = Çalıştırma
everything = Her şey
files_and_folders = Dosyalar ve klasörler
folder = Klasör
folder_and_everything = { $folder } ve içindeki her şey
fonso_note = Fonsonun notu
fonso_permission = Fonso için izin
macos_permission = macOS izni
paths = Dosyalar ve klasörler
program_needs_folder = { $program } programının şu klasöre erişebilmesi için macOS izni gerekiyor: { $folder }
reads_files = Dosyaları okumak
reason = Neden
run_once = Bir kez çalıştır
run_one_command_outside_sandbox = Bir komut korumalı alanın dışında çalıştırılsın mı?
runs_command = Bir komut çalıştırmak
runs_outside_sandbox = { $level ->
        [credentials] “Yalnızca kimlik bilgileri” korumalı alanının dışında, kimlik bilgilerinize ve dosyalarınıza tam erişimle çalışır.
        [strict] “Katı” korumalı alanının dışında, kimlik bilgilerinize ve dosyalarınıza tam erişimle çalışır.
       *[standard] “Standart” korumalı alanının dışında, kimlik bilgilerinize ve dosyalarınıza tam erişimle çalışır.
    }
runs_outside_sandbox_level = { $level ->
        [credentials] “Yalnızca kimlik bilgileri” korumalı alanının dışında, kimlik bilgilerinize ve dosyalarınıza tam erişimle çalışır.
        [strict] “Katı” korumalı alanının dışında, kimlik bilgilerinize ve dosyalarınıza tam erişimle çalışır.
       *[standard] “Standart” korumalı alanının dışında, kimlik bilgilerinize ve dosyalarınıza tam erişimle çalışır.
    }
session_permission = Hızlı sohbet için izin
shell_command = Kabuk komutu
until_worker_ends_changes = Bu yardımcı ajanın işi bitene kadar değiştirmeye izin ver: { $file }
until_worker_ends_changes_covered = Bu yardımcı ajanın işi bitene kadar değiştirmeye izin ver: “Kapsam” altındaki her şey
until_worker_ends_changes_to_everything_in = Bu yardımcı ajanın işi bitene kadar değiştirmeye izin ver: { $folder } içindeki her şey
until_worker_ends_reading = Bu yardımcı ajanın işi bitene kadar okumaya izin ver: { $file }
until_worker_ends_reading_covered = Bu yardımcı ajanın işi bitene kadar okumaya izin ver: “Kapsam” altındaki her şey
until_worker_ends_reading_everything_in = Bu yardımcı ajanın işi bitene kadar okumaya izin ver: { $folder } içindeki her şey
wants_to_change = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso şunu değiştirmek istiyor: { $path }
           *[other] { $asker } şunu değiştirmek istiyor: { $path }
        }
        [session] Bir hızlı sohbet şunu değiştirmek istiyor: { $path }
       *[unnamed] Bir Fonso şunu değiştirmek istiyor: { $path }
    }
wants_to_change_in = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso şu klasörde { $count } dosya veya klasör değiştirmek istiyor: { $folder }
           *[other] { $asker } şu klasörde { $count } dosya veya klasör değiştirmek istiyor: { $folder }
        }
        [session] Bir hızlı sohbet şu klasörde { $count } dosya veya klasör değiştirmek istiyor: { $folder }
       *[unnamed] Bir Fonso şu klasörde { $count } dosya veya klasör değiştirmek istiyor: { $folder }
    }
wants_to_change_these = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso { $count } dosya veya klasör değiştirmek istiyor: { $paths }
           *[other] { $asker } { $count } dosya veya klasör değiştirmek istiyor: { $paths }
        }
        [session] Bir hızlı sohbet { $count } dosya veya klasör değiştirmek istiyor: { $paths }
       *[unnamed] Bir Fonso { $count } dosya veya klasör değiştirmek istiyor: { $paths }
    }
wants_to_change_unknown = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso bir dosya değiştirmek istiyor ama hangisi olduğunu söylemedi
           *[other] { $asker } bir dosya değiştirmek istiyor ama hangisi olduğunu söylemedi
        }
        [session] Bir hızlı sohbet bir dosya değiştirmek istiyor ama hangisi olduğunu söylemedi
       *[unnamed] Bir Fonso bir dosya değiştirmek istiyor ama hangisi olduğunu söylemedi
    }
wants_to_change_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso bir dosya değiştirmek istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
           *[other] { $asker } bir dosya değiştirmek istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
        }
        [session] Bir hızlı sohbet bir dosya değiştirmek istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
       *[unnamed] Bir Fonso bir dosya değiştirmek istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
    }
wants_to_read = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso şunu okumak istiyor: { $path }
           *[other] { $asker } şunu okumak istiyor: { $path }
        }
        [session] Bir hızlı sohbet şunu okumak istiyor: { $path }
       *[unnamed] Bir Fonso şunu okumak istiyor: { $path }
    }
wants_to_read_in = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso şu klasörde { $count } dosya veya klasör okumak istiyor: { $folder }
           *[other] { $asker } şu klasörde { $count } dosya veya klasör okumak istiyor: { $folder }
        }
        [session] Bir hızlı sohbet şu klasörde { $count } dosya veya klasör okumak istiyor: { $folder }
       *[unnamed] Bir Fonso şu klasörde { $count } dosya veya klasör okumak istiyor: { $folder }
    }
wants_to_read_these = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso { $count } dosya veya klasör okumak istiyor: { $paths }
           *[other] { $asker } { $count } dosya veya klasör okumak istiyor: { $paths }
        }
        [session] Bir hızlı sohbet { $count } dosya veya klasör okumak istiyor: { $paths }
       *[unnamed] Bir Fonso { $count } dosya veya klasör okumak istiyor: { $paths }
    }
wants_to_read_unknown = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso bir dosya okumak istiyor ama hangisi olduğunu söylemedi
           *[other] { $asker } bir dosya okumak istiyor ama hangisi olduğunu söylemedi
        }
        [session] Bir hızlı sohbet bir dosya okumak istiyor ama hangisi olduğunu söylemedi
       *[unnamed] Bir Fonso bir dosya okumak istiyor ama hangisi olduğunu söylemedi
    }
wants_to_read_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso bir dosya okumak istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
           *[other] { $asker } bir dosya okumak istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
        }
        [session] Bir hızlı sohbet bir dosya okumak istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
       *[unnamed] Bir Fonso bir dosya okumak istiyor ama hangisi olduğunu söylemedi. Bu isteği beklemiyorsanız izin vermeyin.
    }
wants_to_run = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso şunu çalıştırmak istiyor: { $command }
           *[other] { $asker } şunu çalıştırmak istiyor: { $command }
        }
        [session] Bir hızlı sohbet şunu çalıştırmak istiyor: { $command }
       *[unnamed] Bir Fonso şunu çalıştırmak istiyor: { $command }
    }
worker_permission = Yardımcı ajan için izin

all_settings = { $module }: tüm ayarlar
also_in_worktrees = Projenin çalışma kopyalarında da
always_programs = Her zaman izin verilen programlar
answer_allowed = İzin verildi
answer_always = Her zaman için izin verildi
answer_deleted = Silindi
answer_for_a_day = Bir günlüğüne izin verildi
answer_for_an_hour = Bir saatliğine izin verildi
answer_for_this_run = Bu çalıştırma için izin verildi
answer_for_this_task = Bu görev için izin verildi
answer_for_this_worker = Bu yardımcı ajanın işi bitene kadar izin verildi
answer_in_part = Kısmen izin verildi
answer_not_allowed = İzin verilmedi
answer_once = Bir kez izin verildi
automation_version = Sürüm { $version }, { $computer } bilgisayarında
back_to_version = Geri dönülecek sürüm
can_change = Değiştirebilir: { $what }
can_change_label = Değiştirebilir
can_read = Okuyabilir: { $what }
can_read_label = Okuyabilir
can_send = Gönderebilir: { $what }
can_send_label = Gönderebilir
computers = Bilgisayarlar
covers_fonso_only = Yalnızca bu Fonso için geçerli, yardımcı ajanları için değil
covers_workers = Fonso ve tüm yardımcı ajanları için geçerli
for_a_day = Bir günlüğüne
for_an_hour = Bir saatliğine
history_change_files = { $count } dosya veya klasörü değiştirmek
history_change_files_in = { $folder } içindeki { $count } dosya veya klasörü değiştirmek
history_change_path = Şunu değiştirmek: { $path }
history_change_service_settings = CortexKit hizmetinin ayarlarını değiştirmek
history_change_settings = { $module } bölümünün ayarlarını değiştirmek
history_change_settings_of_several = Ayarları değiştirmek: { $modules }
history_change_unnamed_file = Bir dosyayı değiştirmek
history_deleted = Geçmiş silindi
history_give_program_more_access = “{ $program }” programına kasaya daha fazla erişim vermek
history_install_automation = “{ $automation }” otomasyonunu yüklemek
history_install_package = { $package } v{ $version } paketini yüklemek
history_let_program_use_vault = Yeni “{ $program }” programının kasayı kullanmasını sağlamak
history_permission = { $place ->
        [none] { $is ->
                [secret] Gizli bilgi “{ $subject }”
               *[named] { $subject }
            }
        [to] { $is ->
                [secret] Gizli bilgi “{ $subject }”
               *[named] { $subject }
            } { $resource ->
                [missing] (tek bir alıcı)
               *[other] (alıcı: { $resource })
            }
        [on] { $is ->
                [secret] Gizli bilgi “{ $subject }”
               *[named] { $subject }
            } { $resource ->
                [missing] (tek bir sitede)
               *[other] ({ $resource } sitesinde)
            }
       *[in] { $is ->
                [secret] Gizli bilgi “{ $subject }”
               *[named] { $subject }
            } { $resource ->
                [missing] (tek bir yerde)
               *[other] ({ $resource })
            }
    }{ $what ->
        [nothing] .
        [named] : { $named }.
        [read] : okuma izni.
        [change] : değiştirme izni.
        [send] : gönderme izni.
        [read_change] : okuma ve değiştirme izni.
        [read_send] : okuma ve gönderme izni.
        [change_send] : değiştirme ve gönderme izni.
        [all_three] : okuma, değiştirme ve gönderme izni.
        [sent_only_to] { $places ->
                [missing] , yalnızca belirli yerlere gönderilir.
               *[other] , yalnızca şuraya gönderilir: { $places }.
            }
        [sign_in_to] { $places ->
                [missing] , belirli sitelerde oturum açmak için.
               *[other] , şurada oturum açmak için: { $places }.
            }
       *[sudo_on] { $sudo_computer ->
                [missing] , bir bilgisayardaki sudo için.
                [unnamed] , bir bilgisayardaki sudo için.
               *[other] , { $sudo_computer } bilgisayarındaki sudo için.
            }
    } { $holder ->
        [fonso] { $who ->
                [missing] Bir Fonso için
               *[other] { $who } için
            }, { $computers ->
                [1] { $computer ->
                        [missing] bir bilgisayarda
                        [unnamed] bir bilgisayarda
                       *[other] { $computer } bilgisayarında
                    }
               *[other] { $computers } bilgisayarda
            }
        [fonso_and_workers] { $who ->
                [missing] Bir Fonso ve yardımcı ajanları için
               *[other] { $who } ve yardımcı ajanları için
            }, { $computers ->
                [1] { $computer ->
                        [missing] bir bilgisayarda
                        [unnamed] bir bilgisayarda
                       *[other] { $computer } bilgisayarında
                    }
               *[other] { $computers } bilgisayarda
            }
        [project] { $who ->
                [missing] Bir proje için
               *[other] “{ $who }” projesi için
            }, { $computers ->
                [1] { $computer ->
                        [missing] bir bilgisayarda
                        [unnamed] bir bilgisayarda
                       *[other] { $computer } bilgisayarında
                    }
               *[other] { $computers } bilgisayarda
            }
        [package] { $who ->
                [missing] Bir paket için
               *[other] “{ $who }” paketi için
            }, { $computers ->
                [1] { $computer ->
                        [missing] bir bilgisayarda
                        [unnamed] bir bilgisayarda
                       *[other] { $computer } bilgisayarında
                    }
               *[other] { $computers } bilgisayarda
            }
        [automation] { $who ->
                [missing] Bir otomasyon için
               *[other] “{ $who }” otomasyonu için
            }, { $computers ->
                [1] { $computer ->
                        [missing] bir bilgisayarda
                        [unnamed] bir bilgisayarda
                       *[other] { $computer } bilgisayarında
                    }
               *[other] { $computers } bilgisayarda
            }
       *[computer] { $computers ->
                [1] { $computer ->
                        [missing] Bir bilgisayarın tamamı için
                        [unnamed] Bir bilgisayarın tamamı için
                       *[other] { $computer } bilgisayarının tamamı için
                    }
               *[other] { $computers } bilgisayarın tamamı için
            }
    }.
history_permissions = { $fonsos ->
        [missing] { $automations ->
            [missing] { $count } izin, { $computers ->
                [1] { $computer ->
                        [missing] bir bilgisayarda
                        [unnamed] bir bilgisayarda
                       *[other] { $computer } bilgisayarında
                    }
               *[other] { $computers } bilgisayarda
            }
           *[other] { $automations } otomasyon için { $count } izin, { $computers ->
                [1] { $computer ->
                        [missing] bir bilgisayarda
                        [unnamed] bir bilgisayarda
                       *[other] { $computer } bilgisayarında
                    }
               *[other] { $computers } bilgisayarda
            }
        }
       *[other] { $automations ->
            [missing] { $fonsos } Fonso için { $count } izin, { $computers ->
                [1] { $computer ->
                        [missing] bir bilgisayarda
                        [unnamed] bir bilgisayarda
                       *[other] { $computer } bilgisayarında
                    }
               *[other] { $computers } bilgisayarda
            }
           *[other] { $fonsos } Fonso ve { $automations } otomasyon için { $count } izin, { $computers ->
                [1] { $computer ->
                        [missing] bir bilgisayarda
                        [unnamed] bir bilgisayarda
                       *[other] { $computer } bilgisayarında
                    }
               *[other] { $computers } bilgisayarda
            }
        }
    }
history_read_files = { $count } dosya veya klasörü okumak
history_read_files_in = { $folder } içindeki { $count } dosya veya klasörü okumak
history_read_path = Şunu okumak: { $path }
history_read_unnamed_file = Bir dosyayı okumak
history_recovery_file = { $computer } bilgisayarı için geçiş anahtarlı kurtarma dosyası oluşturmak
history_run_command = Şunu çalıştırmak: { $command }
history_run_command_more = Şunu çalıştırmak: { $command }…
history_run_outside_sandbox = Bir komutu korumalı alanın dışında çalıştırmak
history_sign_in_with = “{ $secret }” ile şurada oturum açmak: { $places }
history_use_secret = “{ $secret }” gizli bilgisini şunun için kullanmak: { $places }
history_use_secret_for_ssh = “{ $secret }” ile şuraya SSH bağlantısı kurmak: { $user }@{ $host }
history_use_secret_for_sudo = “{ $secret }” parolasını sudo için kullanmak
history_use_secrets = { $count } kayıtlı gizli bilgiyi kullanmak
holder_computer = { $computer ->
    [missing] Bu bilgisayar
    [unnamed] O bilgisayar
   *[other] { $computer }
}
how_long = Geçerlilik süresi
may_read_category = Şu gruptaki tüm gizli bilgileri okumak: “{ $category }”
may_read_entry = Şu gizli bilgiyi okumak: “{ $entry }”
may_see_category = Şu grupta hangi gizli bilgilerin bulunduğunu görmek (içeriklerini okumadan): “{ $category }”
may_see_entry = Şu gizli bilginin var olduğunu, içeriğini okumadan görmek: “{ $entry }”
module_declares = { $module ->
        [missing] Modülün bildirdiği ihtiyaçlar
       *[other] { $module }: modülün bildirdiği ihtiyaçlar
    }
named_in = { $subject } ({ $resource })
named_on = { $subject } ({ $resource } sitesinde)
named_secret = Gizli bilgi “{ $secret }”
named_to = { $subject } (alıcı: { $resource })
new_program = Yeni program
once = Bir kez
program = { $module }: program { $program }
program_changed = { $module }: programı değişti
project = Proje
reviewed_program = { $module ->
    [missing] Onaylanan program
   *[other] { $module }: onaylanan program
}
safety_level = Güvenlik düzeyi
sent_to = Yalnızca şuraya gönderilir: { $places }
service_settings = { $module ->
        [missing] CortexKit hizmeti
       *[other] { $module }: CortexKit hizmeti
    }
setting = Ayar
setting_name = { $project ->
        [missing] { $module }: { $setting }
       *[other] { $module }: { $setting } (“{ $project }” projesi)
    }
settings_file = Ayar dosyası
settings_file_accepted = { $folder } içindeki { $file } dosyasını o zamanki hâliyle kabul etmek
settings_file_changes = { $folder } içindeki { $file } dosyasını değiştirmek
settings_file_deletion_accepted = { $folder } içindeki { $file } dosyasının silinmiş olduğunu kabul etmek
settings_file_only = { $module ->
        [missing] Ayar dosyası değişti, ama hiçbir ayar değişmedi
       *[other] { $module }: ayar dosyası değişti, ama hiçbir ayar değişmedi
    }
sign_in_with_this_login = Bu giriş bilgisiyle oturum açmak
until_revoked = Siz geri alana kadar
used_by_ssh_for = SSH şunun için kullanır: { $user }@{ $host }:{ $port }
used_by_sudo_on = { $computer } bilgisayarındaki sudo programı kullanır

# A program receives a saved password. Only the name of the password is shown.
arguments = Bağımsız değişkenler
history_use_secret_for_program = “{ $secret }” parolasını { $program } için kullanmak
no_arguments = yok
program_file = Asıl program dosyası
program_path = Program
used_by_program_on = { $computer } bilgisayarındaki { $program } programı kullanır
warning = Uyarı
what_for = Ne için
a_permission_in = { $module } bölümündeki bir izin
about = İlgili öğe
all_computers = Tüm bilgisayarlar
and_more = ve { $count } tane daha
answer_allowed_again = Yeniden izin verildi
answer_removed = Kaldırıldı
answer_revoked = Geri alındı
by_ability_off = Yetenek kapatılarak
by_ability_reduced = Yetenek için daha az seçenek bırakılarak
by_command_line = Komut satırı kullanılarak
history_allowed = İzin verildi
history_denial_given = Bir “İzin verme” kuralı kondu
allowed_with = Nasıl izin verildi
set_with = Nasıl kondu
counts_on = Geçerli olduğu yer
by_plugin_on = Eklenti açılarak
by_server_added = Araç sunucusu eklenerek
by_rule_added = Kural eklenerek
by_ability_on = Yetenek açılarak
by_ability_widened = Yetenek için daha fazla seçenek bırakılarak
by_ability_changed = Yeteneklerin seçenekleri değiştirilerek
by_command = Bir komutla (kimin çalıştırdığı bilinmiyor)
by_plugin_off = Eklenti kapatılarak
by_plugin_only_read = “Yalnızca oku” seçilerek
by_plugin_read_and_write = “Oku ve yaz” seçilerek
by_server = Araç sunucusu kaldırılarak
by_server_change = Araç sunucusundaki bir değişiklik kabul edilerek
do_not_allow_rule = İzin verme
every_fonso = Her Fonso
everyone_in = { $project } projesindeki herkes
history_denial_removed = Bir “İzin verme” kuralı kaldırıldı
history_denials_lifted = { $count ->
    [1] Tüm bilgisayarlarda bir “İzin verme” kuralı geri alındı
   *[other] Tüm bilgisayarlarda { $count } “İzin verme” kuralı geri alındı
}
history_revoked = Geri alındı
kept_by = Saklandığı bölüm
module_name = { $module }
no_longer_counts = Artık geçerli değil
permission = İzin
removed_on = Kaldırıldığı yer
removed_with = Nasıl kaldırıldı
revoke_only_here = { $computer ->
    [here] Bu, diğer bilgisayarlarınızda da geçerli olabilir. CortexKit’in bu sürümü izni yalnızca bu bilgisayarda geri alabilir.
    [unnamed] Bu, diğer bilgisayarlarınızda da geçerli olabilir. O bilgisayardaki CortexKit sürümü izni yalnızca orada geri alabilir.
   *[other] Bu, diğer bilgisayarlarınızda da geçerli olabilir. { $computer } bilgisayarındaki CortexKit sürümü izni yalnızca orada geri alabilir.
}
revoked_on = Geri alındığı yer
revoked_with = Nasıl geri alındı
stopped_by_a_denial = Şu anda etkisi yok: bir “İzin verme” kuralı bunu engelliyor.
this_computer = { $computer ->
    [here] Bu bilgisayar
    [unnamed] O bilgisayar
   *[other] { $computer }
}
you = Siz

recovery_transfer = Başka bir bilgisayar için kurtarma anahtarı
give_recovery_key_question = { $sender } bilgisayarının kurtarma anahtarı { $receiver } bilgisayarına verilsin mi?
recovery_transfer_from = Veren bilgisayar
recovery_transfer_to = Alan bilgisayar
computer_with_id = { $computer } ({ $id })
recovery_transfer_opens = Anahtarın açtıkları
recovery_key_opens = Bu anahtarın koruduğu tüm bulut yedekleri ve kasa kopyaları, içlerindeki yalnızca bir bilgisayarda saklanan anahtarlar da dahil.
recovery_transfer_later = Daha sonra
recovery_key_stays = { $receiver } bilgisayarını kaldırsanız bile verdiğiniz anahtarı geri alamazsınız
give_recovery_key = Kurtarma anahtarını ver
decline = Reddet
