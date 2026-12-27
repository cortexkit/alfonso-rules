account_gone = Bu hesap artık yok.
address_not_allowed = Ayarlardaki { $provider } adresi kullanılamıyor.
    .help = Düzeltin. { $computer ->
        [here] Bu bilgisayarın dışındaki bir adres https:// ile başlamalıdır.
        [unnamed] O bilgisayarın dışındaki bir adres https:// ile başlamalıdır.
       *[other] { $computer } dışındaki bir adres https:// ile başlamalıdır.
    }
answer_not_understood = { $company } yanıt verdi, ama { -usage-limits } bölümünün bu sürümü yanıtı okuyamıyor.
    .help = { -usage-limits } bölümünü güncelleyin.
failed_inside = { -usage-limits } bölümünde bir hata oluştu, bu yüzden sayılar yanlış olabilir.
    .help = { -cortexkit } bu bölümü otomatik olarak yeniden başlatır.
internal_fault = { -usage-limits } bu hesabı okuyamadı. Otomatik olarak yeniden denenecek.
key_lacks_right = Bu { $provider } anahtarının sınırları okuma izni yok.
    .help = { $provider } üzerinde bu izni verin veya başka bir anahtar kaydedin.
key_refused = { $company } bu anahtarı kabul etmiyor.
    .help = Yeni bir anahtar kaydedin.
key_unreadable = { $provider } için kayıtlı anahtar kullanılamıyor. Belki başka bir şey yapıştırıldı.
    .help = Anahtarı yeniden kaydedin.
kind_needed = Bu hesapta birkaç tür sıfırlama hakkı var.
    .help = Hangisinin kullanılacağını seçin.
local_file_unreadable = { $program } oturum dosyası okunamıyor.
    .help = { $computer ->
        [here] Bu bilgisayarda { $program } programında yeniden oturum açın.
        [unnamed] O bilgisayarda { $program } programında yeniden oturum açın.
       *[other] { $computer } bilgisayarında { $program } programında yeniden oturum açın.
    }
local_login_ended = { $program } programındaki { $provider } oturumu sona erdi.
    .help = { $computer ->
        [here] Bu bilgisayarda { $program } programında yeniden oturum açın.
        [unnamed] O bilgisayarda { $program } programında yeniden oturum açın.
       *[other] { $computer } bilgisayarında { $program } programında yeniden oturum açın.
    }
needs_owner = Bu hesabın { $provider } faturalarını görme izni yok.
    .help = Kuruluşun sahiplerinden birine başvurun.
no_limits = { $company } bu hesap için sınır bildirmiyor.
no_recent_reading = { $program } programından yeni veri gelmedi.
    .help = { $computer ->
        [here] Bu bilgisayarda { $program } programını açın.
        [unnamed] O bilgisayarda { $program } programını açın.
       *[other] { $computer } bilgisayarında { $program } programını açın.
    }
no_reset_left = Bu { $provider } hesabında sıfırlama hakkı kalmadı.
not_from_here = Sıfırlama hakları yalnızca Alfonso uygulamasında kullanılabilir.
not_set_up = { $provider } için kayıtlı bir oturum veya anahtar yok.
old_settings_file = Eski bir sürümden kalan bir ayar dosyası hâlâ duruyor. Artık kullanılmıyor.
    .help = Bu dosyayı silebilirsiniz.
payment_method_missing = { $company } önce bir ödeme yöntemi istiyor.
    .help = { $company } üzerinde bir ödeme yöntemi ekleyin.
person_needed = Bu çalışma alanını birkaç kişi paylaşıyor.
    .help = Kimin sıfırlama hakkının kullanılacağını seçin.
program_not_running = { $program } çalışmıyor, bu yüzden sınırları okunamıyor.
    .help = { $computer ->
        [here] Bu bilgisayarda { $program } programını başlatın.
        [unnamed] O bilgisayarda { $program } programını başlatın.
       *[other] { $computer } bilgisayarında { $program } programını başlatın.
    }
provider_asks_to_wait = { $until ->
        [missing] { $company } bir süre yeni sorulara yanıt vermeyecek.
       *[other] { $company } şu zamanda yeniden yanıt verecek: { $until }.
    }
provider_has_a_fault = { $provider } şu anda sorun yaşıyor.
provider_unreachable = { $provider } hizmetine şu anda ulaşılamıyor.
readings_stopped = Sınırlar en son şu zamanda okundu: { $since }.
    .help = { -usage-limits } bölümünü yeniden başlatın.
refused = { $company } bu hesabın sınırlarını göstermeyi reddetti.
reset_answer_missing = { $company } tarafından açık bir yanıt gelmedi.
reset_not_on_plan = { $company }, bu hesabın planıyla sıfırlama hakkı kullanılmasına izin vermiyor. Hiçbir hak kullanılmadı.
reset_not_recorded = { $provider } için bir sıfırlama hakkı kullanıldı, ama { -usage-limits } bunu kaydedemedi.
    .help = Bir tane daha kullanmadan önce hesaba bakın.
reset_refused = { $company } sıfırlama hakkını kullanmayı reddetti.
reset_used_recently = Bu hesap için kısa süre önce bir sıfırlama hakkı kullanıldı. { $until ->
        [missing] Bir sonraki için biraz bekleyin.
       *[other] Bir sonraki şu zamanda kullanılabilir: { $until }.
    }
resets_held_back = Bir ayar okunamadığı için hiçbir sıfırlama hakkı otomatik olarak kullanılmıyor.
    .help = { -usage-limits } ayarlarını düzeltin.
settings_incomplete = { $setting ->
        [missing] { $provider } için bir ayar eksik.
       *[other] { $provider } için { $setting } ayarı eksik.
    }
    .help = Eksik ayarı ekleyin.
sign_in_ended = { $provider } oturumu sona erdi.
    .help = Yeniden oturum açın.
vault_locked = { -credential-vault } kilitli, bu yüzden sınırlar eksik veya eski.
    .help = Kilidini açın.
vault_no_access = { -credential-vault }, { -usage-limits } bölümünün hiçbir oturumu okumasına izin vermiyor.
    .help = { -usage-limits } izinlerine bakın.
vault_refused = { -credential-vault }, { $provider } için kayıtlı olanı vermiyor.
    .help = Yeniden oturum açın veya anahtarı yeniden kaydedin.
vault_silent = { -credential-vault } yanıt vermiyor, bu yüzden sınırlar eksik veya eski.
web_login_ended = { $provider } web oturumu sona erdi.
    .help = Web sitesinde oturum açın ve oturumu yeniden kaydedin.
workspace_closed = Bu { $provider } çalışma alanı kapalı.
    .help = Oturumunu kaldırın.
