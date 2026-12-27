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
always_allow_commands_in = Her zaman çalıştırmaya izin ver: { $folder } klasöründeki komutlar
always_allow_commands_like = Her zaman çalıştırmaya izin ver: { $pattern } gibi komutlar
always_allow_every_command = Her zaman çalıştırmaya izin ver: tüm komutlar
always_allow_programs = Her zaman bu programlara bu proje için izin ver
always_allow_reading = Her zaman okumaya izin ver: { $file }
always_allow_reading_covered = Her zaman okumaya izin ver: “Kapsam” altındaki her şey
always_allow_reading_in = Her zaman okumaya izin ver: { $folder } içindeki her şey
always_allow_this_command = Her zaman çalıştırmaya izin ver: bu komut
changes_files = Dosyaları değiştirmek
command = Komut
command_not_read_in_full = { -agent-foundational-toolkit } bu komutun her bölümünü okuyamadı, bu yüzden komut burada gösterilmeyen dosyaları kullanabilir.
covers = Kapsam
do_not_allow = İzin verme
do_not_run = Çalıştırma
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
session_permission = Hızlı sohbet için izin
shell_command = Kabuk komutu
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
wants_to_run = { $who ->
        [named] { $asker ->
            [missing] Bir Fonso şunu çalıştırmak istiyor: { $command }
           *[other] { $asker } şunu çalıştırmak istiyor: { $command }
        }
        [session] Bir hızlı sohbet şunu çalıştırmak istiyor: { $command }
       *[unnamed] Bir Fonso şunu çalıştırmak istiyor: { $command }
    }
worker_permission = Yardımcı ajan için izin
