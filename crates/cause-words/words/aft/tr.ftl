bubblewrap_blocked = { $computer ->
        [here] Linux bu bilgisayarda bubblewrap programının çalışmasına izin vermiyor. Fonsoların komutları bu bilgisayarda daha az korunuyor.
        [unnamed] Linux o bilgisayarda bubblewrap programının çalışmasına izin vermiyor. Fonsoların komutları orada daha az korunuyor.
       *[other] Linux { $computer } bilgisayarında bubblewrap programının çalışmasına izin vermiyor. Fonsoların komutları orada daha az korunuyor.
    }
    .short = Komutlar daha az korunuyor

bubblewrap_install_apt = Fonsoların komutlarının daha iyi korunması için bubblewrap gerekiyor.
    .help = Bubblewrap programını apt ile kurun.

bubblewrap_install_dnf = Fonsoların komutlarının daha iyi korunması için bubblewrap gerekiyor.
    .help = Bubblewrap programını dnf ile kurun.

bubblewrap_missing = { $computer ->
        [here] Fonsoların komutları bu bilgisayarda daha az korunuyor. Bubblewrap programı kurulu değil.
        [unnamed] Fonsoların komutları o bilgisayarda daha az korunuyor. Bubblewrap programı kurulu değil.
       *[other] Fonsoların komutları { $computer } bilgisayarında daha az korunuyor. Bubblewrap programı kurulu değil.
    }
    .short = Komutlar daha az korunuyor
    .help = Bubblewrap paketini kurun, ardından CortexKit’in kendini yeniden denetlemesini sağlayın.

bubblewrap_needs_ubuntu_setup = { $computer ->
        [here] Fonsoların komutları bu bilgisayarda daha az korunuyor. Ubuntu’da bubblewrap için ek ayar gerekiyor.
        [unnamed] Fonsoların komutları o bilgisayarda daha az korunuyor. Ubuntu’da bubblewrap için ek ayar gerekiyor.
       *[other] Fonsoların komutları { $computer } bilgisayarında daha az korunuyor. Ubuntu’da bubblewrap için ek ayar gerekiyor.
    }
    .short = Komutlar daha az korunuyor
    .help = Bubblewrap programını kurun ve Ubuntu’nun bu program için sağladığı kuralları yükleyin.

bubblewrap_needs_update = { $computer ->
        [here] Fonsoların komutları bu bilgisayarda daha az korunuyor. Buradaki bubblewrap sürümü çok eski.
        [unnamed] Fonsoların komutları o bilgisayarda daha az korunuyor. Oradaki bubblewrap sürümü çok eski.
       *[other] Fonsoların komutları { $computer } bilgisayarında daha az korunuyor. Oradaki bubblewrap sürümü çok eski.
    }
    .short = Komutlar daha az korunuyor
    .help = { $computer ->
        [here] Bu bilgisayardaki Linux sisteminin daha yeni bir ana sürümü, bubblewrap programının daha yeni bir sürümünü getirebilir. O zamana kadar CortexKit’i olduğu gibi kullanabilirsiniz.
        [unnamed] O bilgisayardaki Linux sisteminin daha yeni bir ana sürümü, bubblewrap programının daha yeni bir sürümünü getirebilir. O zamana kadar CortexKit’i olduğu gibi kullanabilirsiniz.
       *[other] { $computer } bilgisayarındaki Linux sisteminin daha yeni bir ana sürümü, bubblewrap programının daha yeni bir sürümünü getirebilir. O zamana kadar CortexKit’i olduğu gibi kullanabilirsiniz.
    }

call_graph_late = { -agent-foundational-toolkit } bir saati aşkın süredir hangi işlevin hangisini çağırdığını gösteren listeyi hazırlayamadı. Dosyalar ve komutlar çalışıyor, ancak bu listeye dayalı aramalar eksik sonuç verebilir.
    .short = İşlev aramaları eksik sonuç verebilir

card_check_moved = Onaydan önce kimliğinizi doğrulama ayarı artık { -approvals } bölümünde. { -agent-foundational-toolkit } artık approvals.card_check ayarını okumuyor.
    .short = Kimlik doğrulama ayarı { -approvals } bölümüne taşındı

chat_busy = Bu sohbetin geri alma geçmişi şu anda kullanılıyor.
    .help = Bir dakika sonra tekrar deneyin.

command_lookup_unconfirmed = { -agent-foundational-toolkit } bu komutun hâlâ çalışıp çalışmadığını belirleyemedi, bu yüzden durdurma isteği göndermedi.
    .short = Komutun durumu doğrulanamadı
    .help = Komutun durumuna bakın.

command_message_check = { -agent-foundational-toolkit } çalışan bir komutla ilgili bir mesajı kaçırıp kaçırmadığını denetliyor. Bir şey yapmanız gerekmiyor.
    .short = Komutla ilgili mesajlar denetleniyor

command_message_missed = { -agent-foundational-toolkit } bir komutla ilgili bir mesajı kaçırmış olabilir. Komut bundan etkilenmez. Doğrudan komutun çıktısına bakın.
    .short = Komutla ilgili bir mesaj eksik olabilir

command_record_gone = { $computer ->
        [here] Bu komut burada listelenmiyor.
        [unnamed] Bu komut o bilgisayarda listelenmiyor.
       *[other] Bu komut { $computer } bilgisayarında listelenmiyor.
    }
    .help = Komut listesini yenileyin.

command_results_delayed = { -agent-foundational-toolkit } arka planda çalışan bazı komutların sonuçlarını şu anda iletemiyor. Dosyalar ve komutlar çalışıyor. Sonuçları kendi kendine iletmeyi denemeye devam ediyor.
    .short = Bazı komut sonuçları gecikiyor

command_stop_unconfirmed = { -agent-foundational-toolkit } komutun durduğunu doğrulayamadı.
    .help = Tekrar denemeden önce komutun durumuna bakın.

data_folder_unusable = { -agent-foundational-toolkit } veri klasörünü kullanamadığı için başlayamıyor.
    .help = Diskin erişilebilir olduğunu ve yazmaya karşı korumalı olmadığını kontrol edin.

data_format_file_unreadable = { $path ->
        [missing] { -agent-foundational-toolkit } veri biçimini belirten dosyayı okuyamadığı için başlayamıyor.
       *[other] { -agent-foundational-toolkit } veri biçimini belirten { $path } dosyasını okuyamadığı için başlayamıyor.
    }
    .short = Başlatılamıyor: Veri biçimi dosyası okunamıyor
    .help = İnceleyebilmemiz için bize bir rapor gönderin.

data_format_needs_update = Saklanan veriler { -agent-foundational-toolkit } için daha yeni bir sürüm gerektiriyor.
    .help = { -agent-foundational-toolkit } için güncellemeyi yükleyin.

database_damaged = { -agent-foundational-toolkit }, veritabanı bozulduğu için dosya düzenleyemiyor ve komut çalıştıramıyor.
    .short = Dosya düzenleyemiyor ve komut çalıştıramıyor
    .help = CortexKit’in kendini denetlemesini sağlayın. Ne yapmanız gerektiğini size söyler.

database_part_damaged = { -agent-foundational-toolkit } veritabanının bir kısmı bozulmuş, bu yüzden bazı düzenlemeler veya komutlar reddedilebilir.
    .short = Bazı düzenlemeler veya komutlar reddedilebilir
    .help = CortexKit’in kendini denetlemesini sağlayın. Ne yapmanız gerektiğini size söyler.

disk_almost_full = { -agent-foundational-toolkit } verilerinin bulunduğu diskte yalnızca { $free } boş yer kaldı.
    .help = Diskte biraz yer açın.

disk_check_unavailable = { -agent-foundational-toolkit } diskte ne kadar boş yer kaldığını kontrol edemedi.

first_check_pending = { -agent-foundational-toolkit } çalışıyor, ancak ilk denetimi henüz bitmedi.
    .help = Birkaç dakika sonra tekrar bakın.

first_settings_wait_for_approval = { -agent-foundational-toolkit } onayınızı bekliyor. CortexKit’te ayarlarını inceleyip onayladığınızda araçları çalışmaya başlar.
    .short = Araçları başlatmak için ayarları onaylayın

github_bot_unconfirmed = { -service-connections } GitHub botunuzu doğrulayamadığı için Fonsolar şu anda GitHub’a botunuz adına yazamıyor. { -agent-foundational-toolkit } içindeki diğer özellikler bundan etkilenmez.
    .short = Fonsolar GitHub botunuz adına yazamıyor

head_landlock_unavailable = Fonsolarınız seçilen korumalı alan düzeyinde kendileri komut çalıştıramıyor. Korumalı alan için Landlock’un etkin olduğu Linux 5.13 veya daha yeni bir sürüm gerekir.
    .short = Fonsolar bu düzeyde komut çalıştıramıyor

head_sandbox_needs_landlock = Landlock kullanılamadığı için Fonsolarınızın kendi komutları korumalı alan olmadan çalışıyor. Korumalı alan için Landlock’un etkin olduğu Linux 5.13 veya daha yeni bir sürüm gerekir.
    .short = Fonsoların komutları korumalı alan olmadan çalışıyor

index_from_newer_version = Bir arama dizini, { -agent-foundational-toolkit } yazılımının daha yeni bir sürümüyle oluşturulmuş.
    .help = { -agent-foundational-toolkit } için güncellemeyi yükleyin.

index_update_failed = { $projects ->
        [0] { -agent-foundational-toolkit } bazı projelerdeki arama dizinlerini güncelleyemedi. Dosyalar ve komutlar çalışıyor, ancak bu projelerde arama yavaşlayabilir veya son değişiklikleri bulamayabilir.
        [1] { -agent-foundational-toolkit } bir projenin arama dizinini güncelleyemedi. Dosyalar ve komutlar çalışıyor, ancak o projede arama yavaşlayabilir veya son değişiklikleri bulamayabilir.
       *[other] { -agent-foundational-toolkit } { $projects } projenin arama dizinini güncelleyemedi. Dosyalar ve komutlar çalışıyor, ancak bu projelerde arama yavaşlayabilir veya son değişiklikleri bulamayabilir.
    }
    .short = Bazı proje aramaları değişiklikleri bulamayabilir

indexes_preparing = { -agent-foundational-toolkit } projelerinizin arama dizinlerini hazırlıyor. Bu sırada araçlarını kullanmaya devam edebilirsiniz.

landlock_unavailable = { $computer ->
        [here] Yardımcı ajanlar bu bilgisayarda komut çalıştıramıyor. { -agent-foundational-toolkit }, korumalı alan için Landlock’un etkin olduğu Linux 5.13 veya üstünü gerektiriyor.
        [unnamed] Yardımcı ajanlar o bilgisayarda komut çalıştıramıyor. { -agent-foundational-toolkit }, korumalı alan için Landlock’un etkin olduğu Linux 5.13 veya üstünü gerektiriyor.
       *[other] Yardımcı ajanlar { $computer } bilgisayarında komut çalıştıramıyor. { -agent-foundational-toolkit }, korumalı alan için Landlock’un etkin olduğu Linux 5.13 veya üstünü gerektiriyor.
    }
    .short = Yardımcı ajanlar komut çalıştıramıyor

meaning_engine_missing = { $module } kurulu olmadığı için anlama göre arama kapalı. Metin araması çalışıyor.
    .help = { $module } kurulumunu yapın.

meaning_graphics_unsupported = { $computer ->
        [here] Bu bilgisayarın grafik donanımı desteklemediği için anlama göre arama kapalı. Metin araması çalışıyor.
        [unnamed] O bilgisayarın grafik donanımı desteklemediği için anlama göre arama kapalı. Metin araması çalışıyor.
       *[other] { $computer } bilgisayarının grafik donanımı desteklemediği için anlama göre arama kapalı. Metin araması çalışıyor.
    }
    .short = Yalnızca metin araması kullanılabilir

meaning_index_late = { -agent-foundational-toolkit } bir saati aşkın süredir anlama göre aramayı hazırlayamadı. Dosyalar ve komutlar çalışıyor, ancak arama yavaşlayabilir veya daha az sonuç verebilir.
    .short = Anlama göre arama hazır değil

meaning_model_missing = { $model } modeli kurulu olmadığı için anlama göre arama kapalı. Metin araması çalışıyor.
    .help = Modeli indirin ({ $download }).

page_file_closed = { $file ->
        [missing] Erişim kurallarınız izin vermediği için { -agent-foundational-toolkit } sayfa dosyasını açamıyor.
       *[other] Erişim kurallarınız izin vermediği için { -agent-foundational-toolkit } { $file } dosyasını açamıyor.
    }
    .short = Erişim kuralları sayfa dosyasını engelliyor

page_file_missing = { $file ->
        [missing] Sayfa dosyası bulunamadı.
       *[other] { $file } adlı sayfa dosyası bulunamadı.
    }
    .help = Seçtiğiniz dosyanın var olup olmadığını kontrol edin.

page_file_unconfirmed = { $file ->
        [missing] { -agent-foundational-toolkit } sayfa dosyasını neden okuyamadığını belirleyemedi.
       *[other] { -agent-foundational-toolkit } { $file } dosyasını neden okuyamadığını belirleyemedi.
    }
    .short = Sayfa dosyasının neden okunamadığı bilinmiyor
    .help = Dosyaya erişilebildiğini kontrol edin.

page_too_big = Sayfa { $limit } sınırını aştığı için gösterilemiyor.

permission_gone = Bu kayıtlı izin artık listede yok.
    .help = İzin listesini yenileyin.

plugin_needs_update = { $plugin } eklentisi, kurulu { -agent-foundational-toolkit } sürümünden daha eski. Artık ne dosya düzenleyebiliyor ne de komut çalıştırabiliyor.
    .short = Dosya düzenlemek veya komut çalıştırmak için { $plugin } eklentisini güncelleyin
    .help = Eklentiyi güncelleyin.

sandbox_sockets_open = Bir komut kayıtlı anahtarlarınıza ve parolalarınıza, ayrıca CortexKit’in kendi dosyalarına erişebilir. Bunun nedeni, komutun kendi sınırları dışında program başlatabilmesidir.
    .short = Komutlar kayıtlı anahtarlara ve parolalara erişebilir

sandbox_sockets_restricted = Komutlar hâlâ dosyalarınızın çoğunu değiştirebilir ve CortexKit’in kendi dosyalarını okuyabilir. Docker, SSH aracınız ve proje dışındaki diğer programlar bu komutların içinden kullanılamaz.
    .short = Komutlar hâlâ pek çok dosyaya erişebilir

saved_folder_moved = Kayıtlı bir klasör artık başka bir yere işaret ettiği için { -agent-foundational-toolkit } bu klasörün arama dizinini güncellemiyor. Diğer klasörler arama için hazırlanmaya devam edebilir.
    .short = Taşınan klasörün arama dizini güncellenmiyor

saved_keys_memory_unsupported = { $computer ->
        [here] Bu bilgisayardaki Linux, programların birbirlerinin belleğini okumasını engelleyemiyor. Bu yüzden Fonsolar bu bilgisayarda kayıtlı anahtarları kullanamıyor.
        [unnamed] O bilgisayardaki Linux, programların birbirlerinin belleğini okumasını engelleyemiyor. Bu yüzden Fonsolar o bilgisayarda kayıtlı anahtarları kullanamıyor.
       *[other] { $computer } bilgisayarındaki Linux, programların birbirlerinin belleğini okumasını engelleyemiyor. Bu yüzden Fonsolar orada kayıtlı anahtarları kullanamıyor.
    }
    .short = Kayıtlı anahtarlar kullanılamıyor: Bellek koruması yok

saved_keys_need_memory_protection = { $computer ->
        [here] Fonsolar bu bilgisayarda kayıtlı anahtarları kullanamıyor, çünkü buradaki Linux programların birbirlerinin belleğini okumasına izin veriyor.
        [unnamed] Fonsolar o bilgisayarda kayıtlı anahtarları kullanamıyor, çünkü oradaki Linux programların birbirlerinin belleğini okumasına izin veriyor.
       *[other] Fonsolar { $computer } bilgisayarında kayıtlı anahtarları kullanamıyor, çünkü oradaki Linux programların birbirlerinin belleğini okumasına izin veriyor.
    }
    .short = Kayıtlı anahtarlar kullanılamıyor: Bellek koruması kapalı
    .help = Bu komutla programların birbirlerinin belleğini okumasını engelleyin.

search_paused_disk_full = Disk dolu. { -agent-foundational-toolkit } çalışıyor, ancak yer açılana kadar arama en yeni değişiklikleri bulamayabilir.
    .short = Disk dolu, arama son değişiklikleri bulamayabilir

service_setup_unfinished = CortexKit hizmetiyle kurulum tamamlanmadığı için { -agent-foundational-toolkit } araçlarını başlatamıyor. Kendi kendine denemeye devam ediyor.
    .short = Kurulum bitene kadar araçlar başlayamıyor

service_too_old = { -agent-foundational-toolkit } içindeki bazı işlevler daha yeni bir CortexKit sürümü gerektiriyor. Dosyalar, arama ve komutlar çalışıyor.
    .short = Bazı araçlar CortexKit güncellemesi gerektiriyor
    .help = CortexKit’i güncelleyin.

settings_disagree = { -agent-foundational-toolkit } ayarları CortexKit’teki ayarlarla uyuşmadığı için başlayamıyor.
    .short = Başlatılamıyor: Ayarlar uyuşmuyor
    .help = Ayarlarını kontrol edin, sonra CortexKit’i güncelleyin.

settings_file_could_not_read = { $path ->
        [missing] { -agent-foundational-toolkit } ayar dosyasını okuyamadı.
       *[other] { -agent-foundational-toolkit } { $path } adlı ayar dosyasını okuyamadı.
    }
    .help = Dosyanın erişilebilir ve okunabilir olduğunu kontrol edin.

settings_file_not_utf8 = { $path ->
        [missing] Ayar dosyası UTF-8 metin biçiminde değil.
       *[other] { $path } adlı ayar dosyası UTF-8 metin biçiminde değil.
    }
    .help = Dosyayı UTF-8 biçiminde kaydedin.

settings_file_too_large = { $path ->
        [missing] Ayar dosyası okunamayacak kadar büyük.
       *[other] { $path } adlı ayar dosyası okunamayacak kadar büyük.
    }
    .help = Dosyanın boyutunu küçültün.

settings_file_unusable = { -agent-foundational-toolkit } ayar dosyasını kullanamıyor. Varsayılan ayarlarla çalışıyor ve daha sıkı sınırlar uygulayabilir.
    .short = Varsayılan ayarlar kullanılıyor
    .help = Hangi ayarların okunamadığını kontrol edin.

settings_invalid_jsonc = { $path ->
        [missing] { -agent-foundational-toolkit } ayar dosyasında bir yazım hatası var.
       *[other] { $path } adlı ayar dosyasında bir yazım hatası var.
    }
    .help = { $line ->
        [missing] Eksik virgül, tırnak işareti veya parantez olup olmadığına bakın.
       *[other] { $line } numaralı satırın yakınında eksik virgül, tırnak işareti veya parantez olup olmadığına bakın.
    }

settings_retired_keys = { -agent-foundational-toolkit } ayar dosyasında eski ayar adları kullanılıyor.
    .help = CortexKit’in bu adları değiştirmesini sağlayın.

settings_skipped = { -agent-foundational-toolkit } dosyadaki bazı ayarları kullanamadığı için atlıyor. Diğerleri çalışıyor.
    .short = Bazı ayarlar atlandı
    .help = Atlanan ayarları kontrol edin.

settings_wait_for_approval = { -agent-foundational-toolkit } için yeni ayarlar onayınızı bekliyor. O zamana kadar en son onayladığınız ayarlar kullanılıyor.
    .short = Yeni ayarlar onay bekliyor

starting = { -agent-foundational-toolkit } başlatılıyor. Araçları henüz hazır değil.

stop_not_allowed_here = { $computer ->
        [here] Buradan komutları görebilirsiniz, ancak durduramazsınız.
        [unnamed] Bu yolla o bilgisayardaki komutları görebilirsiniz, ancak durduramazsınız.
       *[other] Bu yolla { $computer } bilgisayarındaki komutları görebilirsiniz, ancak durduramazsınız.
    }

text_index_late = { -agent-foundational-toolkit } bir saati aşkın süredir metin arama dizinini hazırlayamadı. Dosyalar ve komutlar çalışıyor, ancak arama yavaşlayabilir veya daha az sonuç verebilir.
    .short = Metin araması eksik sonuç verebilir

too_busy_to_check = { -agent-foundational-toolkit } çalışıyor, ancak şu anda kendini denetleyemeyecek kadar meşgul.
    .help = Birkaç dakika sonra tekrar bakın.

tools_not_ready = { -agent-foundational-toolkit } araçlarını hazırlayamadı.
    .help = { -agent-foundational-toolkit } bölümünü yeniden başlatın. Bu işe yaramazsa CortexKit’in kendini denetlemesini sağlayın.

undo_history_exists = Geri alma geçmişinin kopyalanacağı sohbetin zaten kendi geçmişi var.

undo_history_of_another_fonso = Geri alma geçmişi bir Fonso’dan başka bir Fonso’ya kopyalanamaz.

undo_history_unconfirmed = { -agent-foundational-toolkit } geri alma geçmişinin kopyalandığını doğrulayamadı.
    .help = Tekrar denemeden önce yeni sohbette geri almanın çalışıp çalışmadığına bakın.

windows_sandbox_launcher_invalid = { -agent-foundational-toolkit }, Windows’ta korumalı alanı başlatan { $program } programını doğrulayamadı.
    .help = { -agent-foundational-toolkit } kurulumunu yeniden yapın.

windows_sandbox_launcher_missing = Windows’ta korumalı alanı başlatan { $program } programı bulunamadı.
    .help = { -agent-foundational-toolkit } kurulumunu yeniden yapın.

windows_sandbox_needs_shell = Windows’ta korumalı alan için PowerShell 7 veya Git Bash gerekiyor.
    .help = PowerShell 7’yi bu komutla kurun veya Git Bash kurun.

windows_sandbox_needs_update = Korumalı alan için en yeni güncellemelerin yüklü olduğu Windows 11 gerekiyor.
    .help = Windows Update’i çalıştırın ve bilgisayarı yeniden başlatın.

local_secret_allow_hour = Bir saatliğine izin ver

local_secret_allow_hours = { $hours ->
        [1] Bir saatliğine izin ver
       *[other] { $hours } saatliğine izin ver
    }
local_secret_allow_once = Bir kez izin ver
local_secret_allow_session = Bu sohbet bitene kadar izin ver
local_secret_command = Komut
local_secret_decline = Reddet
local_secret_expects = Fonso ne olmasını bekliyor?
local_secret_folder = Klasör
local_secret_git_fetch_prompt = Git programının kayıtlı oturum açma bilgilerinizle { $repository } deposundan veri indirmesine izin verilsin mi?
local_secret_git_fetch_title = Git ile indirmeye izin verilsin mi?
local_secret_git_how = Nasıl çalışır
local_secret_git_push_prompt = Git programının kayıtlı oturum açma bilgilerinizle { $repository } deposuna değişiklik göndermesine izin verilsin mi?
local_secret_git_push_title = Git ile değişiklik göndermeye izin verilsin mi?
local_secret_git_token = Git, oturum açma bilgilerinizi hiçbir zaman görmez. { -agent-foundational-toolkit } bu bilgileri yalnızca { $host } adresine giden isteklere ekler.
local_secret_purpose = Fonso şöyle açıklıyor
local_secret_send = Gönder
local_secret_ssh_allows = Onay verirseniz neye izin vermiş olursunuz?
local_secret_ssh_passphrase = { $file } SSH anahtarının parolası
local_secret_ssh_passphrase_prompt = Yazdığınız parolayı { -agent-foundational-toolkit } alır ve SSH anahtarının kilidini onunla açar. Fonso ve SSH programı parolayı hiçbir zaman görmez. Oturum açıldıktan sonra Fonso, { $host } sunucusunda { $user } kullanıcısı olarak her komutu çalıştırabilir.
local_secret_ssh_passphrase_title = { $host } sunucusunda { $user } olarak oturum açmak için { $file } SSH anahtarının parolası girilsin mi?
local_secret_ssh_prompt = { $host } sunucusunda { $user } olarak SSH anahtarınızla oturum açılsın mı?
local_secret_ssh_shell = Oturum açıldıktan sonra Fonso, { $host } sunucusunda { $user } kullanıcısı olarak her komutu çalıştırabilir.
local_secret_ssh_title = SSH ile oturum açmaya izin verilsin mi?
local_secret_sudo_password = { $computer } bilgisayarındaki { $user } kullanıcısının parolası
local_secret_sudo_prompt = Yönetici olarak ve korumalı alanın dışında, tüm bilgisayara tam erişimle çalışır. Parola yalnızca bu komut için kullanılır. Fonso parolayı hiçbir zaman görmez.
local_secret_sudo_title = { $computer } bilgisayarında yönetici olarak bir komut çalıştırmak için parola girilsin mi?
local_secret_undoable = Fonso’ya göre bu işlem geri alınabilir mi?
local_secret_undoable_no = Hayır
local_secret_undoable_unknown = Fonso bilmiyor
local_secret_undoable_yes = Evet
sandbox_escape_agent_writable = Bir Fonso, bu komutun başlatabileceği bir programı değiştirebileceği için her seferinde onayınız istenir.

permission_bash = Bu komutun çalıştırılması için izniniz gerekiyor.
permission_macos_steps = Sistem Ayarları → Gizlilik ve Güvenlik → Dosyalar ve Klasörler bölümünde { $program } programının bu klasöre erişmesine izin verin ve yeniden deneyin.
permission_read_file = Yalnızca bu dosyayı okumak için geçerlidir.
permission_read_tree = Bu klasördeki ve alt klasörlerindeki her şeyi okumak için geçerlidir. Kayıtlı giriş bilgileri gibi her zaman erişime kapalı yerler hariçtir.
permission_remote_read = { $computer } bilgisayarındaki { $agent }, { $folder } klasöründeki dosyaları okumak istiyor.
permission_remote_write = { $computer } bilgisayarındaki { $agent }, { $folder } klasöründeki dosyaları okumak ve değiştirmek istiyor.
permission_write_file = Yalnızca bu dosyayı okumak ve değiştirmek için geçerlidir.
permission_write_tree = Bu klasördeki ve alt klasörlerindeki her şeyi okumak ve değiştirmek için geçerlidir. Kayıtlı giriş bilgileri gibi her zaman erişime kapalı yerler hariçtir.

permission_row_programs = Korumalı alanın dışında çalışabilir: { $programs }
permission_row_programs_with_checkouts = Korumalı alanın dışında çalışabilir: { $programs }. Şu çalışma kopyalarında da: { $checkouts }
permission_row_read_file = { $file } dosyasını okuma izni
permission_row_read_tree = { $folder } içindeki dosyaları okuma izni
permission_row_remote_read = { $computer } bilgisayarındaki { $agent } yalnızca okuyabilir
permission_row_remote_write = { $computer } bilgisayarındaki { $agent } okuyabilir ve değiştirebilir
permission_row_write_file = { $file } dosyasını okuma ve değiştirme izni
permission_row_write_tree = { $folder } içindeki dosyaları okuma ve değiştirme izni

only_this_program_runs_outside = Yalnızca bu program korumalı alanın dışında çalışır. Komutun geri kalanı içeride kalır.
program_door_can_change_whole_login = “{ $program }”, kullanıcı hesabınızın değiştirebildiği her şeyi değiştirebilir.
program_door_can_open_any_folder = “{ $program }”, bu bilgisayardaki herhangi bir klasörü bir komuta açabilir.
program_door_pin_changed = “{ $program }”, siz izin verdikten sonra değişti.
program_door_runs_project_code = “{ $program }”, bu projedeki dosyaları çalıştırır. “Her zaman izin ver” seçeneğiyle bir Fonso, bu program üzerinden korumalı alanın dışında her şeyi çalıştırabilir.
program_door_runs_project_files = “{ $program }”, bu projedeki dosyaları çalıştırır.
sudo_consent_dont_run = Çalıştırma
sudo_consent_fingerprint = Komut, bilgisayarın tamamına tam erişim elde eder. Onay verdikten sonra Mac bilgisayarınız kendi ekranında parmak izinizi veya parolanızı ister.
sudo_consent_full_access = Komut, bilgisayarın tamamına tam erişim elde eder.
sudo_consent_run_once = Bir kez çalıştır
sudo_consent_title = { $computer } bilgisayarında yönetici olarak bir komut çalıştırılsın mı?
