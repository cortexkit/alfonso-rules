account_deleted = { $computer ->
        [here] Bu bilgisayarın CortexKit hesabı silindi, bu yüzden oturumu kapatıldı. Cihaz eşleştirmeleri korunuyor.
        [unnamed] O bilgisayarın CortexKit hesabı silindi, bu yüzden oturumu kapatıldı. Cihaz eşleştirmeleri korunuyor.
       *[other] { $computer } bilgisayarının CortexKit hesabı silindi, bu yüzden oturumu kapatıldı. Cihaz eşleştirmeleri korunuyor.
    }
account_key_changed = { $computer ->
        [here] Hesabınız, bu bilgisayarın bildiğinden farklı bir imza anahtarı gösteriyor. Bu yüzden bilgisayar hesaba bağlanmıyor.
        [unnamed] Hesabınız, o bilgisayarın bildiğinden farklı bir imza anahtarı gösteriyor. Bu yüzden bilgisayar hesaba bağlanmıyor.
       *[other] Hesabınız, { $computer } bilgisayarının bildiğinden farklı bir imza anahtarı gösteriyor. Bu yüzden bilgisayar hesaba bağlanmıyor.
    }
    .help = { $computer ->
        [here] Bu hiçbir zaman kendi kendine olmaz. Bu bilgisayarda oturum açmayın ve cortexkit.io/support adresinden yardım isteyin.
        [unnamed] Bu hiçbir zaman kendi kendine olmaz. O bilgisayarda oturum açmayın ve cortexkit.io/support adresinden yardım isteyin.
       *[other] Bu hiçbir zaman kendi kendine olmaz. { $computer } bilgisayarında oturum açmayın ve cortexkit.io/support adresinden yardım isteyin.
    }
account_refused_computer = { $computer ->
        [here] CortexKit hesabınız bu bilgisayarın bağlantısını reddetti. Doğrudan bağlantılar çalışmaya devam ediyor.
        [unnamed] CortexKit hesabınız o bilgisayarın bağlantısını reddetti. Doğrudan bağlantılar çalışmaya devam ediyor.
       *[other] CortexKit hesabınız { $computer } bilgisayarının bağlantısını reddetti. Doğrudan bağlantılar çalışmaya devam ediyor.
    }
    .help = Bilgisayarın hâlâ cihazlarınız arasında olup olmadığına bakın.
account_unreachable = { $computer ->
        [here] { $since ->
                [missing] CortexKit hesabınıza şu anda ulaşılamıyor. Aynı ağdaki cihazlarınız yine de birbirine bağlanır.
               *[other] CortexKit hesabınıza şu zamandan beri ulaşılamıyor: { $since }. Aynı ağdaki cihazlarınız yine de birbirine bağlanır.
            }
        [unnamed] { $since ->
                [missing] O bilgisayar CortexKit hesabınıza şu anda ulaşamıyor. Aynı ağdaki cihazlarınız yine de birbirine bağlanır.
               *[other] O bilgisayar CortexKit hesabınıza şu zamandan beri ulaşamıyor: { $since }. Aynı ağdaki cihazlarınız yine de birbirine bağlanır.
            }
       *[other] { $since ->
                [missing] { $computer } bilgisayarı CortexKit hesabınıza şu anda ulaşamıyor. Aynı ağdaki cihazlarınız yine de birbirine bağlanır.
               *[other] { $computer } bilgisayarı CortexKit hesabınıza şu zamandan beri ulaşamıyor: { $since }. Aynı ağdaki cihazlarınız yine de birbirine bağlanır.
            }
    }
    .help = Bir güvenlik duvarının veya proxy sunucusunun rdv.cortexkit.io adresini engelleyip engellemediğine bakın.
add_computer_already_connected = { $computer ->
        [here] Bu bilgisayar zaten hesabınızda ve diğer bilgisayarlarınızla birlikte çalışıyor.
        [unnamed] O bilgisayar zaten hesabınızda ve diğer bilgisayarlarınızla birlikte çalışıyor.
       *[other] { $computer } bilgisayarı zaten hesabınızda ve diğer bilgisayarlarınızla birlikte çalışıyor.
    }
add_computer_in_other_account = { $computer ->
        [here] Bu bilgisayar zaten bir hesapta.
        [unnamed] O bilgisayar zaten bir hesapta.
       *[other] { $computer } bilgisayarı zaten bir hesapta.
    }
    .help = Başka bir hesapta kullanmak için önce bilgisayarı bulunduğu hesaptan kaldırın.
add_computer_not_confirmed = { $computer ->
        [here] Bu bilgisayarda kimse onay vermedi, bu yüzden bilgisayar kod göstermiyor.
        [unnamed] O bilgisayarda kimse onay vermedi, bu yüzden bilgisayar kod göstermiyor.
       *[other] { $computer } bilgisayarında kimse onay vermedi, bu yüzden bilgisayar kod göstermiyor.
    }
add_computer_over = Bu kod artık geçerli değil.
    .help = Yeni bir kod gösterin.
add_computer_too_many_codes = { $computer ->
        [here] Çok fazla kod kullanıldı, ancak bu bilgisayar eklenmedi.
        [unnamed] Çok fazla kod kullanıldı, ancak o bilgisayar eklenmedi.
       *[other] Çok fazla kod kullanıldı, ancak { $computer } bilgisayarı eklenmedi.
    }
    .help = Bir süre bekleyin, ardından yeni bir kod gösterin.
add_computer_waiting = { $computer ->
        [here] Bu bilgisayarın eklenmesine zaten izin verildi, ancak ekleme henüz tamamlanmadı.
        [unnamed] O bilgisayarın eklenmesine zaten izin verildi, ancak ekleme henüz tamamlanmadı.
       *[other] { $computer } bilgisayarının eklenmesine zaten izin verildi, ancak ekleme henüz tamamlanmadı.
    }
    .help = Önce eklemeyi tamamlayın. Geri almak için komutu çalıştırın.
address_unusable = { $why ->
        [in_use] { $address } adresini başka bir program kullanıyor. Bu yüzden cihazlar doğrudan değil, hesabınız üzerinden bağlanıyor.
        [not_here] { $computer ->
                [here] { $address } adresi bu bilgisayarda yok. Bu yüzden cihazlar doğrudan değil, hesabınız üzerinden bağlanıyor.
                [unnamed] { $address } adresi o bilgisayarda yok. Bu yüzden cihazlar doğrudan değil, hesabınız üzerinden bağlanıyor.
               *[other] { $address } adresi { $computer } bilgisayarında yok. Bu yüzden cihazlar doğrudan değil, hesabınız üzerinden bağlanıyor.
            }
        [not_allowed] { $computer ->
                [here] Bu bilgisayar { $address } adresinin kullanılmasına izin vermiyor. Bu yüzden cihazlar doğrudan değil, hesabınız üzerinden bağlanıyor.
                [unnamed] O bilgisayar { $address } adresinin kullanılmasına izin vermiyor. Bu yüzden cihazlar doğrudan değil, hesabınız üzerinden bağlanıyor.
               *[other] { $computer } bilgisayarı { $address } adresinin kullanılmasına izin vermiyor. Bu yüzden cihazlar doğrudan değil, hesabınız üzerinden bağlanıyor.
            }
       *[other] { $address } adresi kullanılamıyor. Bu yüzden cihazlar doğrudan değil, hesabınız üzerinden bağlanıyor.
    }
    .help = Bağlantı noktasını boşaltın veya adresi değiştirin, ardından { -connected-devices } bölümünü yeniden başlatın.
app_proof_missing = Telefon, yayımlanmış bir Alfonso sürümü çalıştırdığını kanıtlayamadı.
    .help = Alfonso uygulamasını telefonun uygulama mağazasından yükleyin, ardından baştan başlayın.
backup_list_old = { -connected-devices } için neyin yedekleneceğini belirten liste yok veya güncel değil. Liste bu durumdayken alınan yedeklerde eşleştirilmiş cihazlarınız eksik olabilir.
    .help = { -connected-devices } bölümünü yeniden başlatın.
bus_unreachable = { -connected-devices }, { -message-bus } bölümüne ulaşamıyor. Geçen süre: { $for }. Bağlantı kurulana kadar diğer CortexKit bölümleri hangi cihazları kaldırdığınızı öğrenemez.
    .help = { -message-bus } bölümünün çalışıp çalışmadığına bakın.
changes_full = { $computer ->
        [here] Eşleştirilmiş bir cihaz bu bilgisayarda hiçbir şeyi değiştiremiyor, çünkü teyit edilmeyi bekleyen çok fazla değişikliği var.
        [unnamed] Eşleştirilmiş bir cihaz o bilgisayarda hiçbir şeyi değiştiremiyor, çünkü teyit edilmeyi bekleyen çok fazla değişikliği var.
       *[other] Eşleştirilmiş bir cihaz { $computer } bilgisayarında hiçbir şeyi değiştiremiyor, çünkü teyit edilmeyi bekleyen çok fazla değişikliği var.
    }
    .help = O cihazda Alfonso uygulamasını açın ve bir dakika açık bırakın.
check_failed = { -connected-devices } kendini denetleyemedi.
    .help = Sorun sürerse { -connected-devices } bölümünü yeniden başlatın.
check_unfinished = { -connected-devices } verileri bu kez denetlenemedi. Bu, verilerde bir sorun olduğu anlamına gelmez.
    .help = CortexKit kendini bir kez daha denetlesin.
code_expired = Bu kod artık geçerli değil.
    .help = Bilgisayarda yeni bir kod gösterin.
code_not_from_account = Bu kodu gösteren bilgisayar hesabınızda değil.
    .help = İkisinde de aynı hesapla oturum açıldığından emin olun.
code_too_new = Bu kod, daha yeni bir CortexKit sürümünden geliyor.
    .help = Alfonso uygulamasını güncelleyin.
code_unknown = Bu bir eşleştirme kodu değil.
    .help = Bilgisayarın gösterdiği kodu tarayın.
codes_differ = İki cihazdaki kodlar birbirini tutmuyor, bu yüzden eşleştirme yapılmadı. Araya biri girmiş olabilir.
    .help = Güvendiğiniz bir ağda yeniden deneyin.
companion_not_accepted = { $computer ->
        [here] Bu bilgisayarın eklenmesi henüz tamamlanmadı.
        [unnamed] O bilgisayarın eklenmesi henüz tamamlanmadı.
       *[other] { $computer } bilgisayarının eklenmesi henüz tamamlanmadı.
    }
    .help = Önce “Devam et” düğmesine basın.
companion_not_added_by_code = { $computer ->
        [here] Bu bilgisayar bir kodla eklenmedi, bu yüzden Alfonso onunla birlikte otomatik olarak eklenemiyor.
        [unnamed] O bilgisayar bir kodla eklenmedi, bu yüzden Alfonso onunla birlikte otomatik olarak eklenemiyor.
       *[other] { $computer } bilgisayarı bir kodla eklenmedi, bu yüzden Alfonso onunla birlikte otomatik olarak eklenemiyor.
    }
    .help = { $computer ->
        [here] Alfonso uygulamasında oturum açın.
        [unnamed] Oradaki Alfonso uygulamasında oturum açın.
       *[other] Oradaki Alfonso uygulamasında oturum açın.
    }
companion_not_allowed = { $computer ->
        [here] Bu bilgisayardaki Alfonso, hesabınıza otomatik olarak eklenemedi.
        [unnamed] O bilgisayardaki Alfonso, hesabınıza otomatik olarak eklenemedi.
       *[other] { $computer } bilgisayarındaki Alfonso, hesabınıza otomatik olarak eklenemedi.
    }
    .help = { $computer ->
        [here] Alfonso uygulamasında oturum açın.
        [unnamed] Oradaki Alfonso uygulamasında oturum açın.
       *[other] Oradaki Alfonso uygulamasında oturum açın.
    }
computer_add_unfinished = { $reason ->
        [code_unreadable] Bu, bilgisayar eklemek için bir kod değil. Yeni bilgisayarın gösterdiği 12 rakamı yazın veya onun kodunu tarayın.
        [wrong_code] Kod uymadı. Yeni bilgisayar şimdi başka bir kod gösteriyor. Onu kullanın.
        [too_many_codes] Çok fazla kod uymadı. Yeniden denemeden önce bir süre bekleyin.
        [no_answer] Yeni bilgisayar zamanında yanıt vermedi. Açık olduğundan ve hâlâ bir kod gösterdiğinden emin olun.
        [update_here] { $computer ->
                [here] Bu bilgisayardaki { -connected-devices } bunun için çok eski. Onu bu bilgisayarda güncelleyin, ardından yeniden deneyin.
                [unnamed] Yeni bilgisayarı ekleyecek olan bilgisayardaki { -connected-devices } bunun için çok eski. Onu orada güncelleyin, ardından yeniden deneyin.
               *[other] { $computer } bilgisayarındaki { -connected-devices } bunun için çok eski. Onu orada güncelleyin, ardından yeniden deneyin.
            }
        [update_there] Yeni bilgisayardaki { -connected-devices } bunun için çok eski. Onu yeni bilgisayarda güncelleyin, ardından yeniden deneyin.
        [in_other_account] Yeni bilgisayar zaten başka bir hesapta. Önce onu o hesaptan kaldırın.
        [this_computer] { $computer ->
                [here] Bu, kullandığınız bu bilgisayarın kendi kodu. Onu zaten hesabınızda olan bir cihaza yazın.
                [unnamed] Bu, kodu yazdığınız bilgisayarın kendi kodu. Onu zaten hesabınızda olan bir cihaza yazın.
               *[other] Bu, { $computer } bilgisayarının kendi kodu. Onu zaten hesabınızda olan bir cihaza yazın.
            }
        [not_enrolled] { $computer ->
                [here] Bu bilgisayar CortexKit hesabınızda değil, bu yüzden başka bir bilgisayar ekleyemez.
                [unnamed] Yeni bilgisayarı ekleyecek olan bilgisayar CortexKit hesabınızda değil, bu yüzden onu ekleyemez.
               *[other] { $computer } bilgisayarı CortexKit hesabınızda değil, bu yüzden başka bir bilgisayar ekleyemez.
            }
        [not_offered] Hesabınıza henüz kodla bilgisayar eklenemiyor.
        [not_connected] Hesabınıza şu anda ulaşılamıyor. İnternet bağlantısını kontrol edin.
        [busy] { $computer ->
                [here] Bu bilgisayar zaten başka bir bilgisayar ekliyor. Önce o eklemeyi tamamlayın.
                [unnamed] O bilgisayar zaten başka bir bilgisayar ekliyor. Önce o eklemeyi tamamlayın.
               *[other] { $computer } bilgisayarı zaten başka bir bilgisayar ekliyor. Önce o eklemeyi tamamlayın.
            }
        [changed] Bu arada yeni bilgisayarda bir şey değişti. Eklemeye izin vermeden önce yeni bilgisayarı tekrar kontrol edin.
        [over] Bu istek zaten yanıtlandı ya da süresi doldu.
        [already_joined] Yeni bilgisayar zaten hesabınızda. Bunu geri almak için onu hesabınızdan kaldırın.
        [declined] Yeni bilgisayarın eklenmesine izin vermediniz, bu yüzden eklenmedi.
        [not_stored] Yeni bilgisayar yanıtınızı kaydedemedi, bu yüzden eklenmedi. Yeni bir kodla yeniden deneyin.
        [interrupted] { $computer ->
                [here] Bu bilgisayar çok erken yeniden başladı, bu yüzden yeni bilgisayar eklenmedi. Yeni bir kodla yeniden deneyin.
                [unnamed] Yeni bilgisayarı ekleyecek olan bilgisayar çok erken yeniden başladı, bu yüzden yeni bilgisayar eklenmedi. Yeni bir kodla yeniden deneyin.
               *[other] { $computer } bilgisayarı çok erken yeniden başladı, bu yüzden yeni bilgisayar eklenmedi. Yeni bir kodla yeniden deneyin.
            }
        [ended] Yeni bilgisayar hesabınıza zamanında katılmadı, bu yüzden eklenmedi. Yeni bir kodla yeniden deneyin.
        [add_not_found] Artık bu kodla bekleyen bir bilgisayar yok. Yeni bilgisayarda yeni bir kod gösterin.
        [enroll_limit] Hesabınızda olabilecek en fazla sayıda cihaz var. Önce birini kaldırın.
        [key_limit] Hesabınızda olabilecek en fazla sayıda cihaz var. Önce birini kaldırın.
        [account_deletion_pending] Hesabınız silinmek üzere, bu yüzden bilgisayar eklenemez.
        [approval_unavailable] Hesabınız şu anda onay kabul etmiyor. Daha sonra yeniden deneyin.
        [add_limit] Hesabınız, başka bir bilgisayar eklemeden önce beklemenizi istiyor.
        [rate_limited] Hesabınız, yeniden denemeden önce beklemenizi istiyor.
        [challenge_limit] Hesabınız, yeniden denemeden önce beklemenizi istiyor.
        [enrolled_elsewhere] Yeni bilgisayar zaten başka bir hesapta. Önce onu o hesaptan kaldırın.
        [enroll_conflict] Yeni bilgisayar zaten hesabınızda.
        [key_retired] Yeni bilgisayara hesabınız için yeni bir anahtar gerekiyor. Yeni bilgisayarda yeniden başlayın.
       *[other] Yeni bilgisayar eklenemedi. Yeni bir kodla yeniden deneyin.
    }
computer_away = { $target ->
        [unnamed] { $since ->
                [missing] O bilgisayara ulaşılamıyor. Kapalı, uykuda veya çevrim dışı olabilir.
               *[other] O bilgisayara şu zamandan beri ulaşılamıyor: { $since }. Kapalı, uykuda veya çevrim dışı olabilir.
            }
       *[other] { $since ->
                [missing] { $target } bilgisayarına ulaşılamıyor. Kapalı, uykuda veya çevrim dışı olabilir.
               *[other] { $target } bilgisayarına şu zamandan beri ulaşılamıyor: { $since }. Kapalı, uykuda veya çevrim dışı olabilir.
            }
    }
computer_hung_up = { $target ->
        [unnamed] O bilgisayarla kurulan bağlantı, neden belirtilmeden kapatıldı.
       *[other] { $target } bilgisayarıyla kurulan bağlantı, neden belirtilmeden kapatıldı.
    }
computer_lists_failed = Eşleştirilmiş bir bilgisayar neler sunduğunu bildiremedi, bu yüzden ona ait bir şey eksik olabilir.
    .help = CortexKit yazılımını iki bilgisayarda da güncelleyin.
computer_needs_permission = { $computer ->
        [here] { $target ->
                [unnamed] Başka bir bilgisayar, bu bilgisayarın cihaz eklemesine izin vermiyor.
               *[other] { $target } bilgisayarı, bu bilgisayarın cihaz eklemesine izin vermiyor.
            }
        [unnamed] { $target ->
                [unnamed] Başka bir bilgisayar, o bilgisayarın cihaz eklemesine izin vermiyor.
               *[other] { $target } bilgisayarı, o bilgisayarın cihaz eklemesine izin vermiyor.
            }
       *[other] { $target ->
                [unnamed] Başka bir bilgisayar, { $computer } bilgisayarının cihaz eklemesine izin vermiyor.
               *[other] { $target } bilgisayarı, { $computer } bilgisayarının cihaz eklemesine izin vermiyor.
            }
    }
    .help = { $target ->
        [unnamed] Bu izni orada verin.
       *[other] Bu izni { $target } bilgisayarında verin.
    }
computer_needs_update = { $target ->
        [unnamed] O bilgisayardaki CortexKit bunun için çok eski.
       *[other] { $target } bilgisayarındaki CortexKit bunun için çok eski.
    }
    .help = CortexKit yazılımını orada güncelleyin.
computer_removed = { $computer ->
        [here] Bu bilgisayar hesabınızdan kaldırıldı.
        [unnamed] O bilgisayar hesabınızdan kaldırıldı.
       *[other] { $computer } bilgisayarı hesabınızdan kaldırıldı.
    }
    .help = { $computer ->
        [here] Yeniden eklemek için bu bilgisayarda oturum açın, ardından bilgisayarı eşleştirin.
        [unnamed] Yeniden eklemek için o bilgisayarda oturum açın, ardından bilgisayarı eşleştirin.
       *[other] Yeniden eklemek için o bilgisayarda oturum açın, ardından bilgisayarı eşleştirin.
    }
computer_replaced = { $computer ->
        [here] Bu bilgisayarın yerini { DAY($at) } tarihinde başka bir bilgisayarınız aldı. Fonsoları artık diğerinde çalışıyor.
        [unnamed] O bilgisayarın yerini { DAY($at) } tarihinde başka bir bilgisayarınız aldı. Fonsoları artık diğerinde çalışıyor.
       *[other] { $computer } bilgisayarının yerini { DAY($at) } tarihinde başka bir bilgisayarınız aldı. Fonsoları artık diğerinde çalışıyor.
    }
    .help = { $computer ->
        [here] Bu bilgisayarı yeni bir bilgisayar olarak da kullanabilirsiniz. Fonsoları diğerinde kalır.
        [unnamed] O bilgisayarı yeni bir bilgisayar olarak da kullanabilirsiniz. Fonsoları diğerinde kalır.
       *[other] { $computer } bilgisayarını yeni bir bilgisayar olarak da kullanabilirsiniz. Fonsoları diğerinde kalır.
    }
computer_restarting = { $target ->
        [unnamed] CortexKit o bilgisayarda yeniden başlatılıyor.
       *[other] CortexKit { $target } bilgisayarında yeniden başlatılıyor.
    }
    .help = Bir dakika sonra yeniden deneyin.
computer_waiting_for_continue = { $target ->
        [unnamed] O bilgisayar, orada birinin “Devam et” düğmesine basmasını bekliyor.
       *[other] { $target } bilgisayarı, orada birinin “Devam et” düğmesine basmasını bekliyor.
    }
connection_lost = { $target ->
        [unnamed] O bilgisayarla bağlantı, yanıt gelmeden koptu.
       *[other] { $target } bilgisayarıyla bağlantı, yanıt gelmeden koptu.
    }
device_changed = Eşleştirme sırasında cihazla ilgili bir şey değişti, bu yüzden cihaz eşleştirilmedi.
    .help = Baştan başlayın.
device_gone = Cihaz artık hesabınızda değil, bu yüzden eşleştirilmedi.
    .help = Cihazda sizin hesabınızla oturum açıldığından emin olun.
device_key_unusable = Bu cihaz kendi anahtarını kullanamadı.
    .help = Uygulamayı yeniden başlatın. Sorun sürerse cihazı yeniden eşleştirin.
device_link_failed = Eşleştirilmiş bir cihazla kurulan bağlantı bir hata yüzünden kesildi.
    .help = Sorun sürerse CortexKit yazılımını iki cihazda da güncelleyin.
device_list_missing = Cihazlarınızın listesi henüz gelmedi.
    .help = İnternet bağlantısını kontrol edip biraz bekleyin.
device_needs_update = Bu Alfonso sürümü bunun için çok eski.
    .help = Alfonso uygulamasını güncelleyin.
device_not_pairable = Seçtiğiniz cihaz şu anda eşleştirilemiyor.
    .help = Listeye yeniden bakın, ardından cihazı bir daha seçin.
device_settings_unread = Eşleştirilmiş cihazlarınızın kayıtlı ayarları okunamadı.
    .help = { -connected-devices } bölümünü yeniden başlatın. Sorun sürerse CortexKit kendini denetlesin.
devices_cannot_connect = Eşleştirilmiş cihazlarınızın hiçbiri bağlı değil ve en az biri bağlanamıyor.
    .help = Nedenini görmek için cihazlara bakın.
devices_held = Eski bir cihaz listesi geri yüklendi ve o zamandan beri hangi cihazların eşleştirmesini kaldırdığınız bilinmiyor. Bu yüzden hiçbir cihazın bağlanmasına izin verilmiyor.
    .help = Kullanmak istediğiniz cihazları yeniden eşleştirin.
history_broken = { $computer ->
        [here] Cihazların bu bilgisayarda yaptıklarının kaydı bozulmuş. Kayıttaki bir şey değiştirilmiş veya eksik.
        [unnamed] Cihazların o bilgisayarda yaptıklarının kaydı bozulmuş. Kayıttaki bir şey değiştirilmiş veya eksik.
       *[other] Cihazların { $computer } bilgisayarında yaptıklarının kaydı bozulmuş. Kayıttaki bir şey değiştirilmiş veya eksik.
    }
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
history_not_kept = { $computer ->
        [here] Cihazların bu bilgisayarda yaptıkları şu anda kaydedilmiyor.
        [unnamed] Cihazların o bilgisayarda yaptıkları şu anda kaydedilmiyor.
       *[other] Cihazların { $computer } bilgisayarında yaptıkları şu anda kaydedilmiyor.
    }
    .help = CortexKit kendini denetlesin.
identity_in_two_places = { $computer ->
        [here] Başka bir bilgisayar, bu bilgisayarla aynı CortexKit kimliğini kullanıyor. Örneğin bir kullanıcı klasörü kopyalandığında böyle olur. Durum böyle kaldıkça cihazlarınız bazen birine, bazen diğerine bağlanır.
        [unnamed] Başka bir bilgisayar, o bilgisayarla aynı CortexKit kimliğini kullanıyor. Örneğin bir kullanıcı klasörü kopyalandığında böyle olur. Durum böyle kaldıkça cihazlarınız bazen birine, bazen diğerine bağlanır.
       *[other] Başka bir bilgisayar, { $computer } bilgisayarıyla aynı CortexKit kimliğini kullanıyor. Örneğin bir kullanıcı klasörü kopyalandığında böyle olur. Durum böyle kaldıkça cihazlarınız bazen birine, bazen diğerine bağlanır.
    }
    .help = CortexKit yazılımını, kalmasını istemediğiniz bilgisayardan kaldırın. Oradaki ayarlar ve veriler korunur.
identity_missing = { $computer ->
        [here] Bu bilgisayarın kimliği artık kasada yok, bu yüzden hiçbir cihaz bilgisayara bağlanamıyor.
        [unnamed] O bilgisayarın kimliği artık kasada yok, bu yüzden hiçbir cihaz bilgisayara bağlanamıyor.
       *[other] { $computer } bilgisayarının kimliği artık kasada yok, bu yüzden hiçbir cihaz bilgisayara bağlanamıyor.
    }
    .help = { $computer ->
        [here] Kasanın önceki verilerini geri yükleyin. Bu veriler sizde yoksa bu bilgisayar yeni bir bilgisayar olarak baştan başlayabilir. O zaman cihazlarınızı yeniden eşleştirmeniz gerekir.
        [unnamed] Kasanın önceki verilerini geri yükleyin. Bu veriler sizde yoksa o bilgisayar yeni bir bilgisayar olarak baştan başlayabilir. O zaman cihazlarınızı onunla yeniden eşleştirmeniz gerekir.
       *[other] Kasanın önceki verilerini geri yükleyin. Bu veriler sizde yoksa { $computer } bilgisayarı yeni bir bilgisayar olarak baştan başlayabilir. O zaman cihazlarınızı onunla yeniden eşleştirmeniz gerekir.
    }
identity_of_another_computer = { $computer ->
        [here] Bu bilgisayardaki kasada başka bir bilgisayarın kimliği var, bu yüzden hiçbir cihaz bağlanamıyor.
        [unnamed] O bilgisayardaki kasada başka bir bilgisayarın kimliği var, bu yüzden hiçbir cihaz bağlanamıyor.
       *[other] { $computer } bilgisayarındaki kasada başka bir bilgisayarın kimliği var, bu yüzden hiçbir cihaz bağlanamıyor.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın kendi kasa verilerini geri yükleyin. Bu veriler sizde yoksa bu bilgisayar yeni bir bilgisayar olarak baştan başlayabilir. O zaman cihazlarınızı yeniden eşleştirmeniz gerekir.
        [unnamed] O bilgisayarın kendi kasa verilerini geri yükleyin. Bu veriler sizde yoksa o bilgisayar yeni bir bilgisayar olarak baştan başlayabilir. O zaman cihazlarınızı onunla yeniden eşleştirmeniz gerekir.
       *[other] { $computer } bilgisayarının kendi kasa verilerini geri yükleyin. Bu veriler sizde yoksa { $computer } bilgisayarı yeni bir bilgisayar olarak baştan başlayabilir. O zaman cihazlarınızı onunla yeniden eşleştirmeniz gerekir.
    }
identity_put_aside = { $computer ->
        [here] Bu bilgisayarın kendi kimliği kasada bir kenara ayrıldı, bu yüzden hiçbir cihaz bilgisayara bağlanamıyor.
        [unnamed] O bilgisayarın kendi kimliği kasada bir kenara ayrıldı, bu yüzden hiçbir cihaz bilgisayara bağlanamıyor.
       *[other] { $computer } bilgisayarının kimliği kasada bir kenara ayrıldı, bu yüzden hiçbir cihaz bilgisayara bağlanamıyor.
    }
    .help = { $computer ->
        [here] Kimliği yerine geri koymak için komutu çalıştırın. Ardından { -connected-devices } bölümünü şu komutla yeniden başlatın: ck module restart callosum
        [unnamed] Kimliği yerine geri koymak için komutu o bilgisayarda çalıştırın. Ardından oradaki { -connected-devices } bölümünü şu komutla yeniden başlatın: ck module restart callosum
       *[other] Kimliği yerine geri koymak için komutu { $computer } bilgisayarında çalıştırın. Ardından oradaki { -connected-devices } bölümünü şu komutla yeniden başlatın: ck module restart callosum
    }
identity_waiting = { -connected-devices }, { -credential-vault } bölümünü bekliyor. Yanıt gelene kadar hiçbir cihaz bağlanamaz.
internal_fault = { -connected-devices } bölümünde bir hata oluştu.
    .help = Aynı şey yeniden olursa bir tanılama raporu gönderin.
no_answer_in_time = { $target ->
        [unnamed] O bilgisayar zamanında yanıt vermedi.
       *[other] { $target } bilgisayarı zamanında yanıt vermedi.
    }
no_network = Bu cihaz bir ağa bağlı değil.
no_network_address = { $computer ->
        [here] Bu bilgisayarın ağ adresleri okunamadı, bu yüzden cihazlar onu doğrudan bulamayabilir.
        [unnamed] O bilgisayarın ağ adresleri okunamadı, bu yüzden cihazlar onu doğrudan bulamayabilir.
       *[other] { $computer } bilgisayarının ağ adresleri okunamadı, bu yüzden cihazlar onu doğrudan bulamayabilir.
    }
    .help = Bilgisayarın ağ bağlantısını kontrol edin.
no_way_to_computer = Bilgisayarla bağlantı kurulamadı.
    .help = İki cihazın da internet bağlantısını kontrol edin.
nobody_can_connect = { $computer ->
        [here] Telefonlar şu anda bu bilgisayara ulaşamıyor.
        [unnamed] Telefonlar şu anda o bilgisayara ulaşamıyor.
       *[other] Telefonlar şu anda { $computer } bilgisayarına ulaşamıyor.
    }
    .help = Bilgisayarın internet bağlantısını kontrol edin.
not_allowed_there = { $device ->
        [missing] { $target ->
                [unnamed] O bilgisayar bu cihazın bunu yapmasına izin vermiyor.
               *[other] { $target } bilgisayarı bu cihazın bunu yapmasına izin vermiyor.
            }
        [unnamed] { $target ->
                [unnamed] O bilgisayarın diğer bilgisayarda bunu yapma izni yok.
               *[other] O bilgisayarın { $target } bilgisayarında bunu yapma izni yok.
            }
       *[other] { $target ->
                [unnamed] { $device } bilgisayarının diğer bilgisayarda bunu yapma izni yok.
               *[other] { $device } bilgisayarının { $target } bilgisayarında bunu yapma izni yok.
            }
    }
    .help = { $device ->
        [missing] { $target ->
                [unnamed] Bu cihaza orada izin verin.
               *[other] Bu cihaza { $target } bilgisayarında izin verin.
            }
        [unnamed] { $target ->
                [unnamed] Bu izni diğer bilgisayarda verin.
               *[other] Bu izni { $target } bilgisayarında verin.
            }
       *[other] { $target ->
                [unnamed] { $device } bilgisayarına bu izni diğer bilgisayarda verin.
               *[other] { $device } bilgisayarına bu izni { $target } bilgisayarında verin.
            }
    }
not_from_this_program = Bu programın bunu istemeye izni yok.
not_in_account = { $computer ->
        [here] Bu bilgisayar henüz CortexKit hesabınızda değil.
        [unnamed] O bilgisayar henüz CortexKit hesabınızda değil.
       *[other] { $computer } bilgisayarı henüz CortexKit hesabınızda değil.
    }
    .help = { $computer ->
        [here] Önce bu bilgisayarda oturum açın.
        [unnamed] Önce o bilgisayarda oturum açın.
       *[other] Önce o bilgisayarda oturum açın.
    }
not_paired = { $target ->
        [unnamed] Bu cihaz o bilgisayarla eşleştirilmemiş.
       *[other] Bu cihaz { $target } bilgisayarıyla eşleştirilmemiş.
    }
    .help = İkisini eşleştirin.
not_sent = { $target ->
        [unnamed] O bilgisayarla bağlantı, bu gönderilmeden koptu.
       *[other] { $target } bilgisayarıyla bağlantı, bu gönderilmeden koptu.
    }
older_data_here = { $computer ->
        [here] Eşleştirilmiş bir cihaz, bu bilgisayarın daha yeni anahtarlarını biliyor, bilgisayarın kendisi ise bilmiyor. Belki daha eski bir yedek geri yüklenmiştir. Şimdilik o cihazdan gelen bildirimler ve mesajlar bilgisayara ulaşmayabilir.
        [unnamed] Eşleştirilmiş bir cihaz, o bilgisayarın daha yeni anahtarlarını biliyor, bilgisayarın kendisi ise bilmiyor. Belki daha eski bir yedek geri yüklenmiştir. Şimdilik o cihazdan gelen bildirimler ve mesajlar bilgisayara ulaşmayabilir.
       *[other] Eşleştirilmiş bir cihaz, { $computer } bilgisayarının daha yeni anahtarlarını biliyor, bilgisayarın kendisi ise bilmiyor. Belki daha eski bir yedek geri yüklenmiştir. Şimdilik o cihazdan gelen bildirimler ve mesajlar bilgisayara ulaşmayabilir.
    }
    .help = { $device ->
        [missing] İkisinin eşleştirmesini kaldırın, ardından ikisini yeniden eşleştirin.
        [unnamed] İkisinin eşleştirmesini kaldırın, ardından ikisini yeniden eşleştirin.
       *[other] { $device } cihazının eşleştirmesini kaldırın, ardından cihazı yeniden eşleştirin.
    }
outcome_forgotten = { $target ->
        [unnamed] O bilgisayar bunun nasıl sonuçlandığını artık bilmiyor.
       *[other] { $target } bilgisayarı bunun nasıl sonuçlandığını artık bilmiyor.
    }
    .help = Şu anki durumu orada kontrol edin.
paired_otherwise = Cihaz zaten başka bir şekilde eşleştirilmiş.
    .help = Önce bu eşleştirmeyi kaldırın.
pairing_busy = { $for ->
        [missing] Başka bir eşleştirme hâlâ sürüyor.
       *[other] Başka bir eşleştirme hâlâ sürüyor. { $for } sonra yeniden deneyin.
    }
pairing_changed_meanwhile = { $target ->
        [unnamed] O bilgisayarla eşleştirmeniz bu arada değişti, bu yüzden hiçbir işlem yapılmadı.
       *[other] { $target } bilgisayarıyla eşleştirmeniz bu arada değişti, bu yüzden hiçbir işlem yapılmadı.
    }
    .help = Cihaza yeniden bakın, ardından işlemi tekrarlayın.
pairing_declined = { $where ->
        [here] Eşleştirmeyi reddettiniz.
        [there] Eşleştirme diğer cihazda reddedildi.
       *[other] Eşleştirme reddedildi.
    }
pairing_expired = Kimse zamanında cevap vermedi, bu yüzden eşleştirme yapılmadı.
    .help = İki cihazda da baştan başlayın.
pairing_failed = Eşleştirme başarısız oldu.
    .help = İki cihazda da baştan başlayın.
pairing_failed_there = { $target ->
        [unnamed] O bilgisayarla eşleştirme tamamlanamadı.
       *[other] { $target } bilgisayarıyla eşleştirme tamamlanamadı.
    }
    .help = Nedenini öğrenmek için oraya bakın.
pairing_interrupted = Eşleştirme yarıda kesildi.
    .help = Diğer cihaz bu cihazı eşleştirilmiş olarak gösteriyorsa eşleştirmeyi orada kaldırın. Ardından baştan başlayın.
pairing_not_confirmed = Kelimeleri onaylamadınız, bu yüzden burada eşleştirme yapılmadı.
    .help = Bilgisayar bu cihazı eşleştirilmiş olarak gösteriyorsa eşleştirmeyi orada kaldırın.
pairing_over = Bu eşleştirme denemesi sona erdi.
    .help = Yeni bir eşleştirme başlatın.
pairing_refused = Bilgisayar bu eşleştirme denemesini sonlandırdı.
    .help = Nedenini öğrenmek için bilgisayara bakın, ardından yeni bir kodla baştan başlayın.
pairing_unanswered = Diğer cihaz eşleştirmeyi tamamlamadı.
    .help = Yeni bir kodla baştan başlayın.
part_not_answering = { $target ->
        [unnamed] { $part } o bilgisayarda yanıt vermiyor.
       *[other] { $part } { $target } bilgisayarında yanıt vermiyor.
    }
part_not_offered = { $target ->
        [unnamed] O bilgisayar { $part } bölümünü sunmuyor.
       *[other] { $target } bilgisayarı { $part } bölümünü sunmuyor.
    }
part_restoring = { $target ->
        [unnamed] { $part } o bilgisayarda yedekten geri yükleniyor. Bu, saatler sürebilir.
       *[other] { $part } { $target } bilgisayarında yedekten geri yükleniyor. Bu, saatler sürebilir.
    }
part_starting = { $target ->
        [unnamed] { $part } o bilgisayarda başlatılıyor.
       *[other] { $part } { $target } bilgisayarında başlatılıyor.
    }
permissions_paused = { $computer ->
        [here] Tüm bilgisayarlarınız için verdiğiniz izinler bu bilgisayarda şimdilik geçerli değil. Bilgisayar bir süre hesabınızda değildi. O arada bir izni geri alıp almadığınızı önce başka bir bilgisayarınızdan öğrenmesi gerekiyor.
        [unnamed] Tüm bilgisayarlarınız için verdiğiniz izinler o bilgisayarda şimdilik geçerli değil. Bilgisayar bir süre hesabınızda değildi. O arada bir izni geri alıp almadığınızı önce başka bir bilgisayarınızdan öğrenmesi gerekiyor.
       *[other] Tüm bilgisayarlarınız için verdiğiniz izinler { $computer } bilgisayarında şimdilik geçerli değil. Bilgisayar bir süre hesabınızda değildi. O arada bir izni geri alıp almadığınızı önce başka bir bilgisayarınızdan öğrenmesi gerekiyor.
    }
    .help = Başka bir bilgisayarınızı açın.
permissions_unread = { $computer ->
        [here] Başka bir bilgisayarda geri aldığınız bir izin bu bilgisayarda hâlâ geçerli olabilir, çünkü diğer bilgisayarlarınızdaki değişiklikler şu zamandan beri burada okunamıyor: { $since }.
        [unnamed] Başka bir yerde geri aldığınız bir izin o bilgisayarda hâlâ geçerli olabilir, çünkü diğer bilgisayarlarınızdaki değişiklikler şu zamandan beri orada okunamıyor: { $since }.
       *[other] Başka bir bilgisayarda geri aldığınız bir izin { $computer } bilgisayarında hâlâ geçerli olabilir, çünkü diğer bilgisayarlarınızdaki değişiklikler şu zamandan beri orada okunamıyor: { $since }.
    }
    .help = Ana bilgisayarınızın açık olduğundan emin olun. Açıksa bir tanılama raporu gönderin.
permissions_wait_for_main = { $computer ->
        [here] { $target ->
                [unnamed] Tüm bilgisayarlarınız için verdiğiniz izinler bu bilgisayardaki bazı { -cortexkit } bölümlerinde şimdilik geçerli değil, çünkü ana bilgisayarınızla bağlantı kurulamıyor.
               *[other] Tüm bilgisayarlarınız için verdiğiniz izinler bu bilgisayardaki bazı { -cortexkit } bölümlerinde şimdilik geçerli değil, çünkü ana bilgisayarınız olan { $target } ile bağlantı kurulamıyor.
            }
        [unnamed] { $target ->
                [unnamed] Tüm bilgisayarlarınız için verdiğiniz izinler o bilgisayardaki bazı { -cortexkit } bölümlerinde şimdilik geçerli değil, çünkü ana bilgisayarınızla bağlantı kurulamıyor.
               *[other] Tüm bilgisayarlarınız için verdiğiniz izinler o bilgisayardaki bazı { -cortexkit } bölümlerinde şimdilik geçerli değil, çünkü ana bilgisayarınız olan { $target } ile bağlantı kurulamıyor.
            }
       *[other] { $target ->
                [unnamed] Tüm bilgisayarlarınız için verdiğiniz izinler { $computer } bilgisayarındaki bazı { -cortexkit } bölümlerinde şimdilik geçerli değil, çünkü ana bilgisayarınızla bağlantı kurulamıyor.
               *[other] Tüm bilgisayarlarınız için verdiğiniz izinler { $computer } bilgisayarındaki bazı { -cortexkit } bölümlerinde şimdilik geçerli değil, çünkü ana bilgisayarınız olan { $target } ile bağlantı kurulamıyor.
            }
    }
    .help = { $target ->
        [unnamed] Ana bilgisayarınızı açın ve bağlantısını kontrol edin.
       *[other] { $target } bilgisayarını açın ve bağlantısını kontrol edin.
    }
phone_not_verified = { $computer ->
        [here] Telefon artık bu bilgisayarda eşleştirilmiş ve doğrulanmış sayılmıyor.
        [unnamed] Telefon artık o bilgisayarda eşleştirilmiş ve doğrulanmış sayılmıyor.
       *[other] Telefon artık { $computer } bilgisayarında eşleştirilmiş ve doğrulanmış sayılmıyor.
    }
    .help = Telefonu yeniden eşleştirin.
port_moved = { $taken } numaralı bağlantı noktası doluydu, bu yüzden { -connected-devices } artık { $used } numaralı bağlantı noktasını kullanıyor.
    .help = Eski bağlantı noktası için bir güvenlik duvarı kuralı oluşturmadıysanız bir şey yapmanız gerekmez. Oluşturduysanız o kuralı değiştirin.
remote_tools_off = { $computer ->
        [here] Diğer bilgisayarlardaki araçlar bu bilgisayar için kapalı.
        [unnamed] Diğer bilgisayarlardaki araçlar o bilgisayar için kapalı.
       *[other] Diğer bilgisayarlardaki araçlar { $computer } bilgisayarı için kapalı.
    }
    .help = Bunları { -connected-devices } ayarlarından açabilirsiniz.
removal_too_new = { $computer ->
        [here] Bu bilgisayar hangi izni geri aldığınızı okuyamıyor, çünkü izin daha yeni bir CortexKit kullanan bir bilgisayarda geri alındı.
        [unnamed] O bilgisayar hangi izni geri aldığınızı okuyamıyor, çünkü izin daha yeni bir CortexKit kullanan bir bilgisayarda geri alındı.
       *[other] { $computer } bilgisayarı hangi izni geri aldığınızı okuyamıyor, çünkü izin daha yeni bir CortexKit kullanan bir bilgisayarda geri alındı.
    }
    .help = { $computer ->
        [here] Bu bilgisayarda CortexKit yazılımını güncelleyin. O zamana kadar izin burada hâlâ geçerli olabilir.
        [unnamed] Eski sürümü kullanan bilgisayarda CortexKit yazılımını güncelleyin. O zamana kadar izin orada hâlâ geçerli olabilir.
       *[other] { $computer } bilgisayarında CortexKit yazılımını güncelleyin. O zamana kadar izin orada hâlâ geçerli olabilir.
    }
removed_by_computer = { $target ->
        [unnamed] O bilgisayar artık bu cihazı kabul etmiyor.
       *[other] { $target } bilgisayarı artık bu cihazı kabul etmiyor.
    }
    .help = İkisini yeniden eşleştirin.
router_port_lost = Yönlendirici, dışarıdaki cihazlarınızın doğrudan bağlanmasına artık izin vermiyor, bu yüzden dışarıdan hesabınız üzerinden bağlanıyorlar.
    .help = Yönlendiricinizin UPnP ayarını kontrol edin.
same_computer_id = { $target ->
        [unnamed] O bilgisayarın kimliği, başka bir bilgisayarınızınkiyle aynı. Büyük olasılıkla biri diğerinin kopyası.
       *[other] { $target } bilgisayarının kimliği, başka bir bilgisayarınızınkiyle aynı. Büyük olasılıkla biri diğerinin kopyası.
    }
    .help = Kopya olan bilgisayarda CortexKit yazılımını sıfırdan kurun.
saved_request_unreadable = { $computer ->
        [here] Bu bilgisayarın hesabınıza katılmak için kaydettiği istek okunamıyor.
        [unnamed] O bilgisayarın hesabınıza katılmak için kaydettiği istek okunamıyor.
       *[other] { $computer } bilgisayarının hesabınıza katılmak için kaydettiği istek okunamıyor.
    }
    .help = { $computer ->
        [here] İsteği kaldırın, ardından yeniden oturum açın.
        [unnamed] İsteği orada kaldırın, ardından yeniden oturum açın.
       *[other] İsteği orada kaldırın, ardından yeniden oturum açın.
    }
settings_not_approved = Siz kendi ayarlarınızı onaylayana kadar { -connected-devices } varsayılan ayarları kullanıyor.
    .help = Ayarlarınıza bakıp onaylayın.
settings_refused = { -connected-devices } ayarlarında bir hata var, bu yüzden bu ayarlar kullanılmıyor.
    .help = Ayarları düzeltin.
sharing_switch_gone = Bu seçenek o cihaz için artık yok.
    .help = Cihaza yeniden bakın.
sign_in_ending = { $computer ->
        [here] CortexKit hesabınızdaki oturum yenilenemedi. Oturumun biteceği gün: { DAY($at) }.
        [unnamed] O bilgisayarın CortexKit hesabınızdaki oturumu yenilenemedi. Oturumun biteceği gün: { DAY($at) }.
       *[other] { $computer } bilgisayarının CortexKit hesabınızdaki oturumu yenilenemedi. Oturumun biteceği gün: { DAY($at) }.
    }
    .help = { $computer ->
        [here] Otomatik olarak yeniden denenecek. Oturum sona ermişse yeniden oturum açın.
        [unnamed] Otomatik olarak yeniden denenecek. Oturum sona ermişse o bilgisayarda yeniden oturum açın.
       *[other] Otomatik olarak yeniden denenecek. Oturum sona ermişse o bilgisayarda yeniden oturum açın.
    }
sign_in_needed = { $computer ->
        [here] Bu bilgisayarda CortexKit hesabınızla yeniden oturum açılması gerekiyor.
        [unnamed] O bilgisayarda CortexKit hesabınızla yeniden oturum açılması gerekiyor.
       *[other] { $computer } bilgisayarında CortexKit hesabınızla yeniden oturum açılması gerekiyor.
    }
    .help = { $computer ->
        [here] Yeniden oturum açın.
        [unnamed] Orada yeniden oturum açın.
       *[other] Orada yeniden oturum açın.
    }
some_devices_cannot_connect = { $count ->
        [one] Eşleştirilmiş { $total } cihazdan biri bağlanamıyor.
       *[other] Eşleştirilmiş { $total } cihazdan { $count } tanesi bağlanamıyor.
    }
    .help = Her birinin nedenini görmek için cihazlara bakın.
still_starting = { $target ->
        [unnamed] CortexKit o bilgisayarda hâlâ başlatılıyor.
       *[other] CortexKit { $target } bilgisayarında hâlâ başlatılıyor.
    }
store_damaged = { $computer ->
        [here] Bu bilgisayarda eşleştirilmiş cihazlarınızla ilgili veriler bozulmuş veya okunamıyor.
        [unnamed] O bilgisayarda eşleştirilmiş cihazlarınızla ilgili veriler bozulmuş veya okunamıyor.
       *[other] { $computer } bilgisayarında eşleştirilmiş cihazlarınızla ilgili veriler bozulmuş veya okunamıyor.
    }
    .help = Verileri aşağıdaki komutla onarın. Cihazlarınız genellikle onarımdan sonra da eşleştirilmiş olarak kalır. Veriler onarılamazsa ne yapmanız gerektiğini bağlantıdaki sayfada bulabilirsiniz.
store_log_large = { -connected-devices } veritabanı, gerekenden çok daha fazla yer kaplıyor.
    .help = { -connected-devices } bölümünü yeniden başlatın.
target_left_account = { $target ->
        [unnamed] O bilgisayar artık hesabınızda değil.
       *[other] { $target } bilgisayarı artık hesabınızda değil.
    }
too_large = { $most ->
        [missing] Bu, bağlantı için çok büyük.
       *[other] Bu, bağlantı için çok büyük. En fazla { $most } olabilir.
    }
too_many_unconfirmed = { $device ->
        [missing] { $target ->
                [unnamed] O bilgisayar bu cihazdan artık değişiklik kabul etmiyor, çünkü teyit edilmeyi bekleyen çok fazla değişiklik var.
               *[other] { $target } bilgisayarı bu cihazdan artık değişiklik kabul etmiyor, çünkü teyit edilmeyi bekleyen çok fazla değişiklik var.
            }
        [unnamed] { $target ->
                [unnamed] O bilgisayar diğerine artık değişiklik gönderemiyor, çünkü teyit edilmeyi bekleyen çok fazla değişiklik var.
               *[other] { $target } bilgisayarı o bilgisayardan artık değişiklik kabul etmiyor, çünkü teyit edilmeyi bekleyen çok fazla değişiklik var.
            }
       *[other] { $target ->
                [unnamed] Diğer bilgisayar { $device } bilgisayarından artık değişiklik kabul etmiyor, çünkü teyit edilmeyi bekleyen çok fazla değişiklik var.
               *[other] { $target } bilgisayarı { $device } bilgisayarından artık değişiklik kabul etmiyor, çünkü teyit edilmeyi bekleyen çok fazla değişiklik var.
            }
    }
    .help = { $device ->
        [missing] Değişikliklerin teyit edilmesi için uygulamayı bir dakika açık bırakın.
        [unnamed] Değişikliklerin teyit edilmesi için o bilgisayarı bir dakika açık bırakın.
       *[other] Değişikliklerin teyit edilmesi için { $device } bilgisayarını bir dakika açık bırakın.
    }
too_much_at_once = { $target ->
        [unnamed] O bilgisayarla aynı anda çok fazla işlem yürütülüyor.
       *[other] { $target } bilgisayarıyla aynı anda çok fazla işlem yürütülüyor.
    }
    .help = Biraz bekleyin.
unpaired_again = { $count ->
        [one] Eski bir cihaz listesi geri yüklendi. Eşleştirmesini kaldırmış olduğunuz bir cihazın eşleştirmesi bu yüzden bir kez daha kaldırıldı.
       *[other] Eski bir cihaz listesi geri yüklendi. Eşleştirmesini kaldırmış olduğunuz { $count } cihazın eşleştirmesi bu yüzden bir kez daha kaldırıldı.
    }
    .help = { $count ->
        [one] O cihazı kullanmak istiyorsanız yeniden eşleştirin.
       *[other] Bunlardan birini kullanmak istiyorsanız yeniden eşleştirin.
    }
unpaired_device_fault = Henüz eşleştirilmemiş bir cihaz bağlanamıyor.
    .help = Nedenini görmek için cihaza bakın.
unpaired_record_damaged = Eşleştirmesini kaldırdığınız cihazların kaydı bozulmuş veya okunamıyor. Kayıt onarılana kadar eşleştirilmiş cihazlar yedekten geri getirilemez. Diğer her şey çalışıyor.
    .help = Kaydın onarılabilmesi için bir tanılama raporu gönderin.
vault_too_old = { -credential-vault } çok eski olduğu için { -connected-devices } başlatılamıyor.
    .help = { -credential-vault } bölümünü güncelleyin.
words_wrong = Yazılan kelimeler telefondakilerle aynı değil.
    .help = Yeni bir kodla baştan başlayın.
work_not_confirmed = { $computer ->
        [here] Bu bilgisayar artık farklı bir hesapta. Siz izin verene kadar bu bilgisayardaki Fonsolar kayıtlı anahtarları ve daha önce verdiğiniz izinleri kullanamaz.
        [unnamed] O bilgisayar artık farklı bir hesapta. Siz orada izin verene kadar o bilgisayardaki Fonsolar kayıtlı anahtarları ve daha önce verdiğiniz izinleri kullanamaz.
       *[other] { $computer } bilgisayarı artık farklı bir hesapta. Siz orada izin verene kadar o bilgisayardaki Fonsolar kayıtlı anahtarları ve daha önce verdiğiniz izinleri kullanamaz.
    }
    .help = { $computer ->
        [here] Hiçbir şey silinmedi. İzin verdikten sonra bu bilgisayardaki işler devam eder. Ardından önceki hesaptaki cihazları yeniden eşleştirin.
        [unnamed] Hiçbir şey silinmedi. O bilgisayarda izin verdikten sonra oradaki işler devam eder. Ardından önceki hesaptaki cihazları onunla yeniden eşleştirin.
       *[other] Hiçbir şey silinmedi. { $computer } bilgisayarında izin verdikten sonra oradaki işler devam eder. Ardından önceki hesaptaki cihazları onunla yeniden eşleştirin.
    }
wrong_kind_of_device = Cihaz, seçtiğiniz türden değil.
    .help = Doğru türü seçip baştan başlayın.

### Phrases: the texts of the card that a computer files after its return into the account

ask_until_then = { $target } bilgisayarındaki Fonsolar o zamana kadar her seferinde size sorar
back_in_account = { $target }, { DAY($since) } tarihinden beri yeniden hesabınızda
could_not_reach = Ulaşılamadı
go_on_asking = { $target } bilgisayarındaki Fonsolar, başka bir bilgisayarınız açılana kadar her seferinde size sormaya devam eder.
removed_allowed_again = Bu arada başka bir bilgisayarda geri aldığınız izinler, o bilgisayar açılana kadar { $target } bilgisayarında yeniden geçerli olacak
stop_asking = { $target } bilgisayarındaki Fonsolar, tüm bilgisayarlarınız için izin verdiğiniz şeyleri artık size sormaz
this_computer = Bu bilgisayar
unreached_computers = { $computers }
use_permissions_again = Tüm bilgisayarlarınız için verdiğiniz izinler yeniden kullanılsın mı?
use_permissions_here = { $target } bilgisayarındaki Fonsolar, tüm bilgisayarlarınız için verdiğiniz izinleri kullanabilsin mi?
use_them_now = Şimdi kullan
wait_for_others = Diğerlerini bekle
what_can_happen = Ne olabilir

### Phrases: the questions of "Verify it's you"

accept_new_account_key = { $computer ->
        [here] CortexKit hesabınızın yeni imza anahtarı bu bilgisayarda kabul edilsin mi? Yalnızca CortexKit destek ekibi sizden bunu istediyse onaylayın. Aksi hâlde biri kendini hesap hizmeti gibi gösteriyor olabilir.
        [unnamed] CortexKit hesabınızın yeni imza anahtarı bilgisayarlarınızdan birinde kabul edilsin mi? Yalnızca CortexKit destek ekibi sizden bunu istediyse onaylayın. Aksi hâlde biri kendini hesap hizmeti gibi gösteriyor olabilir.
       *[other] CortexKit hesabınızın yeni imza anahtarı { $computer } bilgisayarında kabul edilsin mi? Yalnızca CortexKit destek ekibi sizden bunu istediyse onaylayın. Aksi hâlde biri kendini hesap hizmeti gibi gösteriyor olabilir.
    }
add_computer_that_may_add = { $network ->
        [other] { $replacement ->
                [yes] “{ $name }” eklensin mi? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu ve diğer bilgisayarlarla çalışır, sonra bilgisayar da ekleyebilir.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer bilgisayarlarla çalışır, sonra bilgisayar da ekleyebilir.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer bilgisayarlarla çalışır, sonra bilgisayar da ekleyebilir.
                                    }
                                [1] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu ve başka bir bilgisayarla çalışır, sonra bilgisayar da ekleyebilir.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve başka bir bilgisayarla çalışır, sonra bilgisayar da ekleyebilir.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve başka bir bilgisayarla çalışır, sonra bilgisayar da ekleyebilir.
                                    }
                               *[other] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu ve diğer { $others } bilgisayarla çalışır, sonra bilgisayar da ekleyebilir.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer { $others } bilgisayarla çalışır, sonra bilgisayar da ekleyebilir.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer { $others } bilgisayarla çalışır, sonra bilgisayar da ekleyebilir.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Oturum ve anahtarlarınızı kullanabilir, bu bilgisayarla çalışır, sonra başka bilgisayarları da ekleyebilir.
                                [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla çalışır, sonra başka bilgisayarları da ekleyebilir.
                               *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla çalışır, sonra başka bilgisayarları da ekleyebilir.
                            }
                    } Başka ağ: 10 dk. bekler. { $replaces ->
                        [missing] Önceki bir kaydın yerini alır.
                       *[other] “{ $replaces }” yerine geçer.
                    }
               *[no] “{ $name }” eklensin mi? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu ve diğer bilgisayarlarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer bilgisayarlarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer bilgisayarlarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                    }
                                [1] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu ve başka bir bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve başka bir bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve başka bir bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                    }
                               *[other] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu ve diğer { $others } bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer { $others } bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer { $others } bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                    }
                            } Başka ağda olduğu için 10 dk. bekler.
                       *[this_only] { $computer ->
                                [here] Oturum ve anahtarlarınızı kullanabilir, bu bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                               *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                            } Başka bir ağda olduğu için on dakika bekler.
                    }
            }
       *[same] { $replacement ->
                [yes] “{ $name }” eklensin mi? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu ve diğer bilgisayarlarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer bilgisayarlarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer bilgisayarlarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                    }
                                [1] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu ve başka bir bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve başka bir bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve başka bir bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                    }
                               *[other] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu ve diğer { $others } bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer { $others } bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer { $others } bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                               *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                            }
                    } { $replaces ->
                        [missing] Önceki bir kaydın yerini alır.
                       *[other] “{ $replaces }” yerine geçer.
                    }
               *[no] “{ $name }” eklensin mi? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer bilgisayarlarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer bilgisayarlarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer bilgisayarlarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                    }
                                [1] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve başka bir bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve başka bir bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve başka bir bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                    }
                               *[other] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer { $others } bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                                [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                               *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.
                            }
                    }
            }
    }
add_computer_to_account = { $network ->
        [other] { $replacement ->
                [yes] “{ $name }” eklensin mi? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer bilgisayarlarla birlikte çalışır.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer bilgisayarlarla birlikte çalışır.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer bilgisayarlarla birlikte çalışır.
                                    }
                                [1] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu bilgisayarla ve başka bir bilgisayarla birlikte çalışır.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve başka bir bilgisayarla birlikte çalışır.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve başka bir bilgisayarla birlikte çalışır.
                                    }
                               *[other] { $computer ->
                                        [here] Oturum ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır.
                                        [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır.
                                       *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer { $others } bilgisayarla birlikte çalışır.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Oturum ve anahtarlarınızı kullanabilir, bu bilgisayarla birlikte çalışır.
                                [unnamed] Oturum ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla birlikte çalışır.
                               *[other] Oturum ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla birlikte çalışır.
                            }
                    } Ağınızda değil, 10 dk. beklemeli. { $replaces ->
                        [missing] Önceki bir kaydın yerini alır.
                       *[other] “{ $replaces }” yerine geçer.
                    }
               *[no] “{ $name }” eklensin mi? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer bilgisayarlarla birlikte çalışır.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer bilgisayarlarla birlikte çalışır.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer bilgisayarlarla birlikte çalışır.
                                    }
                                [1] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve başka bir bilgisayarla birlikte çalışır.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve başka bir bilgisayarla birlikte çalışır.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve başka bir bilgisayarla birlikte çalışır.
                                    }
                               *[other] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer { $others } bilgisayarla birlikte çalışır.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla birlikte çalışır.
                                [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla birlikte çalışır.
                               *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla birlikte çalışır.
                            }
                    } Ağınızda olmadığı için on dakika beklemeli.
            }
       *[same] { $replacement ->
                [yes] “{ $name }” eklensin mi? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer bilgisayarlarla birlikte çalışır.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer bilgisayarlarla birlikte çalışır.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer bilgisayarlarla birlikte çalışır.
                                    }
                                [1] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve başka bir bilgisayarla birlikte çalışır.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve başka bir bilgisayarla birlikte çalışır.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve başka bir bilgisayarla birlikte çalışır.
                                    }
                               *[other] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer { $others } bilgisayarla birlikte çalışır.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla birlikte çalışır.
                                [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla birlikte çalışır.
                               *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla birlikte çalışır.
                            }
                    } { $replaces ->
                        [missing] Önceki bir kaydın yerini alır.
                       *[other] Önceki “{ $replaces }” kaydının yerini alır.
                    }
               *[no] “{ $name }” eklensin mi? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer bilgisayarlarla birlikte çalışır.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer bilgisayarlarla birlikte çalışır.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer bilgisayarlarla birlikte çalışır.
                                    }
                                [1] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve başka bir bilgisayarla birlikte çalışır.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve başka bir bilgisayarla birlikte çalışır.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve başka bir bilgisayarla birlikte çalışır.
                                    }
                               *[other] { $computer ->
                                        [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır.
                                        [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla ve diğer { $others } bilgisayarla birlikte çalışır.
                                       *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla ve diğer { $others } bilgisayarla birlikte çalışır.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla birlikte çalışır.
                                [unnamed] Oturumlarınızı ve anahtarlarınızı kullanabilir, onay isteyen bilgisayarla birlikte çalışır.
                               *[other] Oturumlarınızı ve anahtarlarınızı kullanabilir, { $computer } bilgisayarıyla birlikte çalışır.
                            }
                    }
            }
    }
allow_alfonso_to_answer_approvals = { $computer ->
        [here] Bu bilgisayardaki Alfonso, “{ $target }” bilgisayarından gelen onay isteklerini cevaplayabilsin mi?
        [unnamed] Bilgisayarlarınızdan birindeki Alfonso, “{ $target }” bilgisayarından gelen onay isteklerini cevaplayabilsin mi?
       *[other] { $computer } bilgisayarındaki Alfonso, “{ $target }” bilgisayarından gelen onay isteklerini cevaplayabilsin mi?
    }
allow_device_actions = { $availability ->
        [future_unlisted] { $computer ->
                [here] “{ $device }” cihazı, kullanıma sunulduklarında bu işlemleri bu bilgisayarda yapabilsin mi?
                [unnamed] “{ $device }” cihazı, kullanıma sunulduklarında bu işlemleri bilgisayarlarınızdan birinde yapabilsin mi?
               *[other] “{ $device }” cihazı, kullanıma sunulduklarında bu işlemleri { $computer } bilgisayarında yapabilsin mi?
            }
        [future_listed] { $actions ->
                [missing] { $computer ->
                        [here] “{ $device }” cihazı, kullanıma sunulduklarında bu işlemleri bu bilgisayarda yapabilsin mi?
                        [unnamed] “{ $device }” cihazı, kullanıma sunulduklarında bu işlemleri bilgisayarlarınızdan birinde yapabilsin mi?
                       *[other] “{ $device }” cihazı, kullanıma sunulduklarında bu işlemleri { $computer } bilgisayarında yapabilsin mi?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri bu bilgisayarda yapabilsin mi: { $actions }?
                                [unnamed] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri bilgisayarlarınızdan birinde yapabilsin mi: { $actions }?
                               *[other] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri { $computer } bilgisayarında yapabilsin mi: { $actions }?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri bu bilgisayarda yapabilsin mi: { $actions } ve başka işlemler?
                                        [unnamed] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri bilgisayarlarınızdan birinde yapabilsin mi: { $actions } ve başka işlemler?
                                       *[other] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri { $computer } bilgisayarında yapabilsin mi: { $actions } ve başka işlemler?
                                    }
                               *[other] { $computer ->
                                        [here] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri bu bilgisayarda yapabilsin mi: { $actions } ve { $more } işlem daha?
                                        [unnamed] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri bilgisayarlarınızdan birinde yapabilsin mi: { $actions } ve { $more } işlem daha?
                                       *[other] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri { $computer } bilgisayarında yapabilsin mi: { $actions } ve { $more } işlem daha?
                                    }
                            }
                       *[no] { $computer ->
                                [here] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri bu bilgisayarda yapabilsin mi: { $actions }?
                                [unnamed] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri bilgisayarlarınızdan birinde yapabilsin mi: { $actions }?
                               *[other] “{ $device }” cihazı, kullanıma sunulduklarında şu işlemleri { $computer } bilgisayarında yapabilsin mi: { $actions }?
                            }
                    }
            }
       *[available] { $actions ->
                [missing] { $computer ->
                        [here] “{ $device }” cihazı bunu bu bilgisayarda yeniden yapabilsin mi?
                        [unnamed] “{ $device }” cihazı bunu bilgisayarlarınızdan birinde yeniden yapabilsin mi?
                       *[other] “{ $device }” cihazı bunu { $computer } bilgisayarında yeniden yapabilsin mi?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] “{ $device }” cihazı bu bilgisayarda şunları yeniden yapabilsin mi: { $actions }?
                                [unnamed] “{ $device }” cihazı bilgisayarlarınızdan birinde şunları yeniden yapabilsin mi: { $actions }?
                               *[other] “{ $device }” cihazı { $computer } bilgisayarında şunları yeniden yapabilsin mi: { $actions }?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] “{ $device }” cihazı bu bilgisayarda şunları yeniden yapabilsin mi: { $actions } ve başka işlemler?
                                        [unnamed] “{ $device }” cihazı bilgisayarlarınızdan birinde şunları yeniden yapabilsin mi: { $actions } ve başka işlemler?
                                       *[other] “{ $device }” cihazı { $computer } bilgisayarında şunları yeniden yapabilsin mi: { $actions } ve başka işlemler?
                                    }
                               *[other] { $computer ->
                                        [here] “{ $device }” cihazı bu bilgisayarda şunları yeniden yapabilsin mi: { $actions } ve { $more } işlem daha?
                                        [unnamed] “{ $device }” cihazı bilgisayarlarınızdan birinde şunları yeniden yapabilsin mi: { $actions } ve { $more } işlem daha?
                                       *[other] “{ $device }” cihazı { $computer } bilgisayarında şunları yeniden yapabilsin mi: { $actions } ve { $more } işlem daha?
                                    }
                            }
                       *[no] { $computer ->
                                [here] “{ $device }” cihazı bu bilgisayarda şunları yeniden yapabilsin mi: { $actions }?
                                [unnamed] “{ $device }” cihazı bilgisayarlarınızdan birinde şunları yeniden yapabilsin mi: { $actions }?
                               *[other] “{ $device }” cihazı { $computer } bilgisayarında şunları yeniden yapabilsin mi: { $actions }?
                            }
                    }
            }
    }
allow_device_sign_ins_and_keys = { $identity ->
        [named] { $device ->
                [missing] { $computer ->
                        [here] Anahtarı { $key } olan cihaz bu bilgisayarda oturumları ve anahtarları kullanabilsin mi?
                        [unnamed] Anahtarı { $key } olan cihaz bilgisayarlarınızdan birinde oturumları ve anahtarları kullanabilsin mi?
                       *[other] Anahtarı { $key } olan cihaz { $computer } bilgisayarında oturumları ve anahtarları kullanabilsin mi?
                    }
               *[other] { $computer ->
                        [here] “{ $device }” cihazı (anahtarı: { $key }) bu bilgisayarda oturumları ve anahtarları kullanabilsin mi?
                        [unnamed] “{ $device }” cihazı (anahtarı: { $key }) bilgisayarlarınızdan birinde oturumları ve anahtarları kullanabilsin mi?
                       *[other] “{ $device }” cihazı (anahtarı: { $key }) { $computer } bilgisayarında oturumları ve anahtarları kullanabilsin mi?
                    }
            }
       *[key_only] { $computer ->
                [here] Anahtarı { $key } olan cihaz bu bilgisayarda oturumları ve anahtarları kullanabilsin mi?
                [unnamed] Anahtarı { $key } olan cihaz bilgisayarlarınızdan birinde oturumları ve anahtarları kullanabilsin mi?
               *[other] Anahtarı { $key } olan cihaz { $computer } bilgisayarında oturumları ve anahtarları kullanabilsin mi?
            }
    }
allow_named_computer_to_add_devices = { $kinds ->
        [all] { $computer ->
                [here] “{ $target }” bilgisayarı (anahtarı: { $key }) bu bilgisayara yeni telefonlar, masaüstü uygulamaları ve bilgisayarlar ekleyebilsin mi? Telefonlar ve masaüstü uygulamaları bundan sonra buradaki işlemleri onaylayabilir. Bilgisayarlar ise elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
                [unnamed] “{ $target }” bilgisayarı (anahtarı: { $key }) bilgisayarlarınızdan birine yeni telefonlar, masaüstü uygulamaları ve bilgisayarlar ekleyebilsin mi? Telefonlar ve masaüstü uygulamaları bundan sonra o bilgisayardaki işlemleri onaylayabilir. Bilgisayarlar ise elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
               *[other] “{ $target }” bilgisayarı (anahtarı: { $key }) { $computer } bilgisayarına yeni telefonlar, masaüstü uygulamaları ve bilgisayarlar ekleyebilsin mi? Telefonlar ve masaüstü uygulamaları bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir. Bilgisayarlar ise elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
            }
        [phones_and_desktops] { $computer ->
                [here] “{ $target }” bilgisayarı (anahtarı: { $key }) bu bilgisayara yeni telefonlar ve masaüstü uygulamaları ekleyebilsin mi? Bu telefonlar ve masaüstü uygulamaları bundan sonra buradaki işlemleri onaylayabilir.
                [unnamed] “{ $target }” bilgisayarı (anahtarı: { $key }) bilgisayarlarınızdan birine yeni telefonlar ve masaüstü uygulamaları ekleyebilsin mi? Bu telefonlar ve masaüstü uygulamaları bundan sonra o bilgisayardaki işlemleri onaylayabilir.
               *[other] “{ $target }” bilgisayarı (anahtarı: { $key }) { $computer } bilgisayarına yeni telefonlar ve masaüstü uygulamaları ekleyebilsin mi? Bu telefonlar ve masaüstü uygulamaları bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir.
            }
        [phones_and_computers] { $computer ->
                [here] “{ $target }” bilgisayarı (anahtarı: { $key }) bu bilgisayara yeni telefonlar ve bilgisayarlar ekleyebilsin mi? Telefonlar bundan sonra buradaki işlemleri onaylayabilir. Bilgisayarlar ise elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
                [unnamed] “{ $target }” bilgisayarı (anahtarı: { $key }) bilgisayarlarınızdan birine yeni telefonlar ve bilgisayarlar ekleyebilsin mi? Telefonlar bundan sonra o bilgisayardaki işlemleri onaylayabilir. Bilgisayarlar ise elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
               *[other] “{ $target }” bilgisayarı (anahtarı: { $key }) { $computer } bilgisayarına yeni telefonlar ve bilgisayarlar ekleyebilsin mi? Telefonlar bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir. Bilgisayarlar ise elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
            }
        [desktops_and_computers] { $computer ->
                [here] “{ $target }” bilgisayarı (anahtarı: { $key }) bu bilgisayara yeni masaüstü uygulamaları ve bilgisayarlar ekleyebilsin mi? Masaüstü uygulamaları bundan sonra buradaki işlemleri onaylayabilir. Bilgisayarlar ise elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
                [unnamed] “{ $target }” bilgisayarı (anahtarı: { $key }) bilgisayarlarınızdan birine yeni masaüstü uygulamaları ve bilgisayarlar ekleyebilsin mi? Masaüstü uygulamaları bundan sonra o bilgisayardaki işlemleri onaylayabilir. Bilgisayarlar ise elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
               *[other] “{ $target }” bilgisayarı (anahtarı: { $key }) { $computer } bilgisayarına yeni masaüstü uygulamaları ve bilgisayarlar ekleyebilsin mi? Masaüstü uygulamaları bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir. Bilgisayarlar ise elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
            }
        [phones] { $computer ->
                [here] “{ $target }” bilgisayarı (anahtarı: { $key }) bu bilgisayara yeni telefonlar ekleyebilsin mi? Bu telefonlar bundan sonra buradaki işlemleri onaylayabilir.
                [unnamed] “{ $target }” bilgisayarı (anahtarı: { $key }) bilgisayarlarınızdan birine yeni telefonlar ekleyebilsin mi? Bu telefonlar bundan sonra o bilgisayardaki işlemleri onaylayabilir.
               *[other] “{ $target }” bilgisayarı (anahtarı: { $key }) { $computer } bilgisayarına yeni telefonlar ekleyebilsin mi? Bu telefonlar bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir.
            }
        [desktops] { $computer ->
                [here] “{ $target }” bilgisayarı (anahtarı: { $key }) bu bilgisayara yeni masaüstü uygulamaları ekleyebilsin mi? Bu masaüstü uygulamaları bundan sonra buradaki işlemleri onaylayabilir.
                [unnamed] “{ $target }” bilgisayarı (anahtarı: { $key }) bilgisayarlarınızdan birine yeni masaüstü uygulamaları ekleyebilsin mi? Bu masaüstü uygulamaları bundan sonra o bilgisayardaki işlemleri onaylayabilir.
               *[other] “{ $target }” bilgisayarı (anahtarı: { $key }) { $computer } bilgisayarına yeni masaüstü uygulamaları ekleyebilsin mi? Bu masaüstü uygulamaları bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir.
            }
       *[computers] { $computer ->
                [here] “{ $target }” bilgisayarı (anahtarı: { $key }) bu bilgisayara yeni bilgisayarlar ekleyebilsin mi? Bunlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
                [unnamed] “{ $target }” bilgisayarı (anahtarı: { $key }) bilgisayarlarınızdan birine yeni bilgisayarlar ekleyebilsin mi? Bunlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
               *[other] “{ $target }” bilgisayarı (anahtarı: { $key }) { $computer } bilgisayarına yeni bilgisayarlar ekleyebilsin mi? Bunlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
            }
    }
allow_sharing_switch = { $computer ->
        [here] “{ $target }” bilgisayarına (anahtarı: { $key }) bu bilgisayarda şunun için izin verilsin mi: { $switch } ({ $count } işlem)?
        [unnamed] “{ $target }” bilgisayarına (anahtarı: { $key }) bilgisayarlarınızdan birinde şunun için izin verilsin mi: { $switch } ({ $count } işlem)?
       *[other] “{ $target }” bilgisayarına (anahtarı: { $key }) { $computer } bilgisayarında şunun için izin verilsin mi: { $switch } ({ $count } işlem)?
    }
allow_unnamed_computer_to_add_devices = { $devices ->
        [none] { $computers ->
                [yes] { $computer ->
                        [here] Anahtarı { $key } olan bilgisayar buraya başka bilgisayarlar ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
                        [unnamed] Anahtarı { $key } olan bilgisayar bilgisayarlarınızdan birine başka bilgisayarlar ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
                       *[other] Anahtarı { $key } olan bilgisayar { $computer } bilgisayarına başka bilgisayarlar ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
                    }
               *[no] { $computer ->
                        [here] Anahtarı { $key } olan bilgisayar buraya başka bilgisayarlar ekleyebilsin mi?
                        [unnamed] Anahtarı { $key } olan bilgisayar bilgisayarlarınızdan birine başka bilgisayarlar ekleyebilsin mi?
                       *[other] Anahtarı { $key } olan bilgisayar { $computer } bilgisayarına başka bilgisayarlar ekleyebilsin mi?
                    }
            }
        [phones] { $computers ->
                [yes] { $computer ->
                        [here] Anahtarı { $key } olan bilgisayar, bu bilgisayar için yeni telefonları onaylayabilsin mi? Bu telefonlar bundan sonra buradaki işlemleri onaylayabilir. Anahtarı { $key } olan bilgisayar başka bilgisayarlar da ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar. Tek bir onay ikisine de izin verir.
                        [unnamed] Anahtarı { $key } olan bilgisayar, bilgisayarlarınızdan biri için yeni telefonları onaylayabilsin mi? Bu telefonlar bundan sonra o bilgisayardaki işlemleri onaylayabilir. Anahtarı { $key } olan bilgisayar başka bilgisayarlar da ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar. Tek bir onay ikisine de izin verir.
                       *[other] Anahtarı { $key } olan bilgisayar, { $computer } bilgisayarı için yeni telefonları onaylayabilsin mi? Bu telefonlar bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir. Anahtarı { $key } olan bilgisayar başka bilgisayarlar da ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar. Tek bir onay ikisine de izin verir.
                    }
               *[no] { $computer ->
                        [here] Anahtarı { $key } olan bilgisayar, bu bilgisayar için yeni telefonları onaylayabilsin mi? Bu telefonlar bundan sonra buradaki işlemleri onaylayabilir.
                        [unnamed] Anahtarı { $key } olan bilgisayar, bilgisayarlarınızdan biri için yeni telefonları onaylayabilsin mi? Bu telefonlar bundan sonra o bilgisayardaki işlemleri onaylayabilir.
                       *[other] Anahtarı { $key } olan bilgisayar, { $computer } bilgisayarı için yeni telefonları onaylayabilsin mi? Bu telefonlar bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir.
                    }
            }
        [desktops] { $computers ->
                [yes] { $computer ->
                        [here] Anahtarı { $key } olan bilgisayar, bu bilgisayar için yeni masaüstü uygulamalarını onaylayabilsin mi? Bu masaüstü uygulamaları bundan sonra buradaki işlemleri onaylayabilir. Anahtarı { $key } olan bilgisayar başka bilgisayarlar da ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar. Tek bir onay ikisine de izin verir.
                        [unnamed] Anahtarı { $key } olan bilgisayar, bilgisayarlarınızdan biri için yeni masaüstü uygulamalarını onaylayabilsin mi? Bu masaüstü uygulamaları bundan sonra o bilgisayardaki işlemleri onaylayabilir. Anahtarı { $key } olan bilgisayar başka bilgisayarlar da ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar. Tek bir onay ikisine de izin verir.
                       *[other] Anahtarı { $key } olan bilgisayar, { $computer } bilgisayarı için yeni masaüstü uygulamalarını onaylayabilsin mi? Bu masaüstü uygulamaları bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir. Anahtarı { $key } olan bilgisayar başka bilgisayarlar da ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar. Tek bir onay ikisine de izin verir.
                    }
               *[no] { $computer ->
                        [here] Anahtarı { $key } olan bilgisayar, bu bilgisayar için yeni masaüstü uygulamalarını onaylayabilsin mi? Bu masaüstü uygulamaları bundan sonra buradaki işlemleri onaylayabilir.
                        [unnamed] Anahtarı { $key } olan bilgisayar, bilgisayarlarınızdan biri için yeni masaüstü uygulamalarını onaylayabilsin mi? Bu masaüstü uygulamaları bundan sonra o bilgisayardaki işlemleri onaylayabilir.
                       *[other] Anahtarı { $key } olan bilgisayar, { $computer } bilgisayarı için yeni masaüstü uygulamalarını onaylayabilsin mi? Bu masaüstü uygulamaları bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir.
                    }
            }
       *[phones_and_desktops] { $computers ->
                [yes] { $computer ->
                        [here] Anahtarı { $key } olan bilgisayar, bu bilgisayar için yeni telefonları ve masaüstü uygulamalarını onaylayabilsin mi? Bu telefonlar ve masaüstü uygulamaları bundan sonra buradaki işlemleri onaylayabilir. Anahtarı { $key } olan bilgisayar başka bilgisayarlar da ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar. Tek bir onay ikisine de izin verir.
                        [unnamed] Anahtarı { $key } olan bilgisayar, bilgisayarlarınızdan biri için yeni telefonları ve masaüstü uygulamalarını onaylayabilsin mi? Bu telefonlar ve masaüstü uygulamaları bundan sonra o bilgisayardaki işlemleri onaylayabilir. Anahtarı { $key } olan bilgisayar başka bilgisayarlar da ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar. Tek bir onay ikisine de izin verir.
                       *[other] Anahtarı { $key } olan bilgisayar, { $computer } bilgisayarı için yeni telefonları ve masaüstü uygulamalarını onaylayabilsin mi? Bu telefonlar ve masaüstü uygulamaları bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir. Anahtarı { $key } olan bilgisayar başka bilgisayarlar da ekleyebilsin mi? Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar. Tek bir onay ikisine de izin verir.
                    }
               *[no] { $computer ->
                        [here] Anahtarı { $key } olan bilgisayar, bu bilgisayar için yeni telefonları ve masaüstü uygulamalarını onaylayabilsin mi? Bu telefonlar ve masaüstü uygulamaları bundan sonra buradaki işlemleri onaylayabilir.
                        [unnamed] Anahtarı { $key } olan bilgisayar, bilgisayarlarınızdan biri için yeni telefonları ve masaüstü uygulamalarını onaylayabilsin mi? Bu telefonlar ve masaüstü uygulamaları bundan sonra o bilgisayardaki işlemleri onaylayabilir.
                       *[other] Anahtarı { $key } olan bilgisayar, { $computer } bilgisayarı için yeni telefonları ve masaüstü uygulamalarını onaylayabilsin mi? Bu telefonlar ve masaüstü uygulamaları bundan sonra { $computer } bilgisayarındaki işlemleri onaylayabilir.
                    }
            }
    }
choose_computer_hub = { $choice ->
        [set] { $target ->
                [missing] Bir bilgisayar tüm bilgisayarlarınızın ana bilgisayarı yapılsın mı?
               *[other] “{ $target }” tüm bilgisayarlarınızın ana bilgisayarı yapılsın mı?
            }
        [rejoin] { $target ->
                [missing] { $computer ->
                        [here] Bu bilgisayar bundan sonra diğer bilgisayarla eşitlensin mi? Diğer bilgisayarlarınız değişmez.
                        [unnamed] Onay isteyen bilgisayar bundan sonra diğer bilgisayarla eşitlensin mi? Diğer bilgisayarlarınız değişmez.
                       *[other] { $computer } bundan sonra diğer bilgisayarla eşitlensin mi? Diğer bilgisayarlarınız değişmez.
                    }
               *[other] { $computer ->
                        [here] Bu bilgisayar bundan sonra “{ $target }” ile eşitlensin mi? Diğer bilgisayarlarınız değişmez.
                        [unnamed] Onay isteyen bilgisayar bundan sonra “{ $target }” ile eşitlensin mi? Diğer bilgisayarlarınız değişmez.
                       *[other] { $computer } bundan sonra “{ $target }” ile eşitlensin mi? Diğer bilgisayarlarınız değişmez.
                    }
            }
        [rejoin_unnamed] { $computer ->
                [here] Bu bilgisayar bundan sonra diğer bilgisayarla eşitlensin mi? Diğer bilgisayarlarınız değişmez.
                [unnamed] Onay isteyen bilgisayar bundan sonra diğer bilgisayarla eşitlensin mi? Diğer bilgisayarlarınız değişmez.
               *[other] { $computer } bundan sonra diğer bilgisayarla eşitlensin mi? Diğer bilgisayarlarınız değişmez.
            }
        [leave] { $target ->
                [missing] { $computer ->
                        [here] Bu bilgisayar, diğer bilgisayarla eşitlenmekten vazgeçsin mi? Önceki içeriğiyle devam eder. Diğer bilgisayarlarınız değişmez.
                        [unnamed] Onay isteyen bilgisayar, diğer bilgisayarla eşitlenmekten vazgeçsin mi? Önceki içeriğiyle devam eder. Diğer bilgisayarlarınız değişmez.
                       *[other] { $computer }, diğer bilgisayarla eşitlenmekten vazgeçsin mi? Önceki içeriğiyle devam eder. Diğer bilgisayarlarınız değişmez.
                    }
               *[other] { $computer ->
                        [here] Bu bilgisayar, “{ $target }” ile eşitlenmekten vazgeçsin mi? Önceki içeriğiyle devam eder. Diğer bilgisayarlarınız değişmez.
                        [unnamed] Onay isteyen bilgisayar, “{ $target }” ile eşitlenmekten vazgeçsin mi? Önceki içeriğiyle devam eder. Diğer bilgisayarlarınız değişmez.
                       *[other] { $computer }, “{ $target }” ile eşitlenmekten vazgeçsin mi? Önceki içeriğiyle devam eder. Diğer bilgisayarlarınız değişmez.
                    }
            }
        [leave_unnamed] { $computer ->
                [here] Bu bilgisayar, diğer bilgisayarla eşitlenmekten vazgeçsin mi? Önceki içeriğiyle devam eder. Diğer bilgisayarlarınız değişmez.
                [unnamed] Onay isteyen bilgisayar, diğer bilgisayarla eşitlenmekten vazgeçsin mi? Önceki içeriğiyle devam eder. Diğer bilgisayarlarınız değişmez.
               *[other] { $computer }, diğer bilgisayarla eşitlenmekten vazgeçsin mi? Önceki içeriğiyle devam eder. Diğer bilgisayarlarınız değişmez.
            }
       *[clear] Ana bilgisayar olmadan devam edilsin mi? Bu durumda bilgisayarlarınız eşitlenmez.
    }
confirm_pairing_with_other_computer = “{ $device }” cihazı ({ $platform ->
        [ios] iOS
        [android] Android
        [macos] macOS
        [windows] Windows
        [linux] Linux
       *[unknown] bilinmeyen sistem
    }, anahtarı: { $key }) “{ $target }” bilgisayarıyla eşleştirilsin mi? Yalnızca “{ $device }” cihazında { $digits } kodu görünüyorsa onaylayın. { $class ->
        [phone] Cihaz, “{ $target }” bilgisayarında telefonlara verilen standart erişimi alır. Oturumları ve anahtarları kullanması için orada onay gerekir.
       *[app] Cihaz, “{ $target }” bilgisayarında masaüstü uygulamalarına verilen standart erişimi alır. Oturumları ve anahtarları kullanması için orada onay gerekebilir.
    }
give_device_more_operations = “{ $device }” cihazına { $count } ek işlem için erişim verilsin mi?
give_future_devices_more_operations = { $class ->
        [phone] Başka bir bilgisayarın eklediği telefonlara “{ $group }” grubuyla { $count } ek işlem için erişim verilsin mi?
       *[app] Başka bir bilgisayarın eklediği masaüstü uygulamalarına “{ $group }” grubuyla { $count } ek işlem için erişim verilsin mi?
    }
give_group_operation = { $grant ->
        [share_sheet] “{ $group }” grubuna Paylaş menüsünde 1 işlem daha verilsin mi: { $operation }?
       *[operation] “{ $group }” grubuna 1 işlem daha verilsin mi: { $operation }?
    } { $used_by ->
        [future] Grup, başka bir bilgisayarın eklediği cihazlar için geçerli.
        [current_and_future] { $devices ->
                [missing] Grup, başka bir bilgisayarın eklediği cihazlar için ve bazı cihazlarınız için geçerli.
               *[other] { $has_more ->
                        [missing] Grup, başka bir bilgisayarın eklediği cihazlar için ve şu cihazlar için geçerli: { $devices }.
                        [yes] { $more ->
                                [missing] Grup, başka bir bilgisayarın eklediği cihazlar için ve şu cihazlar için geçerli: { $devices } ve başka cihazlar.
                               *[other] Grup, başka bir bilgisayarın eklediği cihazlar için ve şu cihazlar için geçerli: { $devices } ve { $more } cihaz daha.
                            }
                       *[no] Grup, başka bir bilgisayarın eklediği cihazlar için ve şu cihazlar için geçerli: { $devices }.
                    }
            }
       *[current] { $devices ->
                [missing] Grup, bazı cihazlarınız için geçerli.
               *[other] { $has_more ->
                        [missing] Grup şu cihazlar için geçerli: { $devices }.
                        [yes] { $more ->
                                [missing] Grup şu cihazlar için geçerli: { $devices } ve başka cihazlar.
                               *[other] Grup şu cihazlar için geçerli: { $devices } ve { $more } cihaz daha.
                            }
                       *[no] Grup şu cihazlar için geçerli: { $devices }.
                    }
            }
    }
introduce_two_computers = { $computer ->
        [here] “{ $left }” ile “{ $right }” birbiriyle eşleştirilsin mi? Bu bilgisayar bundan sonra ikisine de kefil olur. İkisi, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
        [unnamed] “{ $left }” ile “{ $right }” birbiriyle eşleştirilsin mi? Bilgisayarlarınızdan biri bundan sonra ikisine de kefil olur. İkisi, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
       *[other] “{ $left }” ile “{ $right }” birbiriyle eşleştirilsin mi? { $computer } bilgisayarı bundan sonra ikisine de kefil olur. İkisi, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
    }
join_computer_to_account = “{ $device }” bilgisayarı ({ $platform }) hesabınıza katılıp diğer cihazlarınıza bağlanabilsin mi?
join_device_to_account = “{ $device }” cihazı ({ $platform }) hesabınıza katılabilsin mi?
keep_account_device = { $request ->
        [sign_in] “{ $device }” cihazının ({ $platform }) oturumu olduğu gibi kalsın mı? Biri bu oturumu yenisiyle değiştirmek istedi.
       *[membership] “{ $device }” cihazı ({ $platform }) hesabınızda kalsın mı? Biri bu cihazı kaldırmak istedi.
    }
keep_replaced_computer = { $identity ->
        [named] { $target ->
                [missing] { $computer ->
                        [here] Bu bilgisayar yeni bir bilgisayar olarak kalsın mı? Diğer bilgisayarınızın devraldığı Fonsolar ve oturumlar orada kalır.
                        [unnamed] Bilgisayarlarınızdan biri yeni bir bilgisayar olarak kalsın mı? Diğer bilgisayarınızın devraldığı Fonsolar ve oturumlar orada kalır.
                       *[other] { $computer } bilgisayarı yeni bir bilgisayar olarak kalsın mı? Diğer bilgisayarınızın devraldığı Fonsolar ve oturumlar orada kalır.
                    }
               *[other] { $computer ->
                        [here] Bu bilgisayar yeni bir bilgisayar olarak kalsın mı? { $target } bilgisayarının devraldığı Fonsolar ve oturumlar orada kalır.
                        [unnamed] Bilgisayarlarınızdan biri yeni bir bilgisayar olarak kalsın mı? { $target } bilgisayarının devraldığı Fonsolar ve oturumlar orada kalır.
                       *[other] { $computer } bilgisayarı yeni bir bilgisayar olarak kalsın mı? { $target } bilgisayarının devraldığı Fonsolar ve oturumlar orada kalır.
                    }
            }
       *[unnamed] { $computer ->
                [here] Bu bilgisayar yeni bir bilgisayar olarak kalsın mı? Diğer bilgisayarınızın devraldığı Fonsolar ve oturumlar orada kalır.
                [unnamed] Bilgisayarlarınızdan biri yeni bir bilgisayar olarak kalsın mı? Diğer bilgisayarınızın devraldığı Fonsolar ve oturumlar orada kalır.
               *[other] { $computer } bilgisayarı yeni bir bilgisayar olarak kalsın mı? Diğer bilgisayarınızın devraldığı Fonsolar ve oturumlar orada kalır.
            }
    }
keep_work_in_new_account = { $computer ->
        [here] Bu bilgisayar daha önce başka bir CortexKit hesabındaydı. Bu bilgisayardaki sohbetler, projeler, kayıtlı anahtarlar ve izinler korunsun ve burada yeni hesapla devam edilsin mi?
        [unnamed] Onay isteyen bilgisayar daha önce başka bir CortexKit hesabındaydı. O bilgisayardaki sohbetler, projeler, kayıtlı anahtarlar ve izinler korunsun ve orada yeni hesapla devam edilsin mi?
       *[other] { $computer } bilgisayarı daha önce başka bir CortexKit hesabındaydı. O bilgisayardaki sohbetler, projeler, kayıtlı anahtarlar ve izinler korunsun ve orada yeni hesapla devam edilsin mi?
    }
leave_account_keeps_keys = { $main ->
        [yes] { $last_approver ->
                [yes] “{ $target }” hesabınızdan kaldırılsın mı? Eşleştirmeleri ve paylaşılan oturumları sona erer. Kayıtlı anahtarlar kalır. Diğerlerinin ana bilgisayarıdır. Artık hiçbir cihaz yenisini onaylayamaz.
               *[no] “{ $target }” hesabınızdan kaldırılsın mı? Eşleştirmeleri ve paylaşılan oturumları sona erer. Kayıtlı anahtarlar kalır. Diğerlerinin ana bilgisayarıdır.
            }
       *[no] { $last_approver ->
                [yes] “{ $target }” hesabınızdan kaldırılsın mı? Eşleştirmeleri ve paylaşılan oturumları sona erer. Kayıtlı anahtarlar kalır. Artık hiçbir cihaz yenisini onaylayamaz.
               *[no] “{ $target }” hesabınızdan kaldırılsın mı? Eşleştirmeleri ve paylaşılan oturumları sona erer. Kayıtlı anahtarlar kalır.
            }
    }
leave_account_on_this_computer = { $main ->
        [yes] { $last_approver ->
                [yes] “{ $target }” hesabınızdan kaldırılsın mı? Paylaşılan oturumları ve anahtarları kaybeder, eşleştirmeleri sona erer. Diğerlerinin ana bilgisayarıdır. Artık hiçbir cihaz yenisini onaylayamaz.
               *[no] “{ $target }” hesabınızdan kaldırılsın mı? Paylaşılan oturumları ve anahtarları kaybeder, eşleştirmeleri sona erer. Diğerlerinin ana bilgisayarıdır.
            }
       *[no] { $last_approver ->
                [yes] “{ $target }” hesabınızdan kaldırılsın mı? Paylaşılan oturumları ve anahtarları kaybeder, eşleştirmeleri sona erer. Artık hiçbir cihaz yenisini onaylayamaz.
               *[no] “{ $target }” hesabınızdan kaldırılsın mı? Paylaşılan oturumları ve anahtarları kaybeder, eşleştirmeleri sona erer.
            }
    }
pair_approved_computer = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] “{ $target }” (anahtar { $key }) bu bilgisayarla eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. “{ $introducer }” izin verdi.
                        [unnamed] “{ $target }” (anahtar { $key }) bilgisayarlarınızdan biriyle eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. “{ $introducer }” izin verdi.
                       *[other] “{ $target }” (anahtar { $key }) { $computer } bilgisayarıyla eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. “{ $introducer }” izin verdi.
                    }
               *[other] “{ $target }” (anahtar { $key }) “{ $local_computer }” ile eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. “{ $introducer }” izin verdi.
            }
       *[this_computer] { $computer ->
                [here] “{ $target }” (anahtar { $key }) bu bilgisayarla eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. “{ $introducer }” izin verdi.
                [unnamed] “{ $target }” (anahtar { $key }) bilgisayarlarınızdan biriyle eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. “{ $introducer }” izin verdi.
               *[other] “{ $target }” (anahtar { $key }) { $computer } bilgisayarıyla eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. “{ $introducer }” izin verdi.
            }
    }
pair_computer = { $access ->
        [add_devices] { $computer ->
                [here] Bu bilgisayar “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $target }” bundan sonra telefonlarınızı ve Alfonso uygulamasını ekleyebilir. Telefonlar ve Alfonso burada oturumları ve anahtarları kullanabilir ve buradaki işlemleri onaylayabilir.
                [unnamed] Bilgisayarlarınızdan biri “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $target }” bundan sonra telefonlarınızı ve Alfonso uygulamasını ekleyebilir. Telefonlar ve Alfonso eşleştirme isteğinin geldiği bilgisayarda oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir.
               *[other] { $computer } bilgisayarı “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $target }” bundan sonra telefonlarınızı ve Alfonso uygulamasını ekleyebilir. Telefonlar ve Alfonso { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir.
            }
        [add_devices_and_computers] { $computer ->
                [here] Bu bilgisayar “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $target }” bundan sonra kendisi gibi paylaşım yapan bilgisayarlar ekleyebilir. Telefonları ve Alfonso uygulamasını da ekleyebilir. Telefonlar ve Alfonso burada oturumları ve anahtarları kullanabilir ve buradaki işlemleri onaylayabilir.
                [unnamed] Bilgisayarlarınızdan biri “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $target }” bundan sonra kendisi gibi paylaşım yapan bilgisayarlar ekleyebilir. Telefonları ve Alfonso uygulamasını da ekleyebilir. Telefonlar ve Alfonso eşleştirme isteğinin geldiği bilgisayarda oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir.
               *[other] { $computer } bilgisayarı “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $target }” bundan sonra kendisi gibi paylaşım yapan bilgisayarlar ekleyebilir. Telefonları ve Alfonso uygulamasını da ekleyebilir. Telefonlar ve Alfonso { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir.
            }
        [add_computers] { $computer ->
                [here] Bu bilgisayar “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $target }” bundan sonra buraya başka bilgisayarlar ekleyebilir. Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
                [unnamed] Bilgisayarlarınızdan biri “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $target }” bundan sonra eşleştirme isteğinin geldiği bilgisayara başka bilgisayarlar ekleyebilir. Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
               *[other] { $computer } bilgisayarı “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $target }” bundan sonra { $computer } bilgisayarına başka bilgisayarlar ekleyebilir. Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
            }
        [alfonso_and_add_computers] { $answers ->
                [missing] { $computer ->
                        [here] Bu bilgisayar ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir. “{ $target }”, buraya kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
                        [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir. “{ $target }”, eşleştirme isteğinin geldiği bilgisayara kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
                       *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir. “{ $target }”, { $computer } bilgisayarına kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
                    }
                [yes] { $computer ->
                        [here] Bu bilgisayar ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir. “{ $target }”, buraya kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
                        [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir. “{ $target }”, eşleştirme isteğinin geldiği bilgisayara kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
                       *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir. “{ $target }”, { $computer } bilgisayarına kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
                    }
               *[no] { $computer ->
                        [here] Bu bilgisayar ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir. “{ $target }”, buraya kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
                        [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir. “{ $target }”, eşleştirme isteğinin geldiği bilgisayara kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
                       *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir. “{ $target }”, { $computer } bilgisayarına kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
                    }
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] Bu bilgisayar ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                        [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                       *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                    }
                [yes] { $computer ->
                        [here] Bu bilgisayar ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir.
                        [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir.
                       *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir.
                    }
               *[no] { $computer ->
                        [here] Bu bilgisayar ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                        [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                       *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                    }
            }
       *[pair_only] { $computer ->
                [here] Bu bilgisayar “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi?
                [unnamed] Bilgisayarlarınızdan biri “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi?
               *[other] { $computer } bilgisayarı “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] Böylece “{ $target }” diğer bilgisayarlarınızla da eşleştirilmiş olur. Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
                [1] Böylece “{ $target }” diğer bilgisayarınızla da eşleştirilmiş olur. Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
               *[other] Böylece “{ $target }” diğer { $others } bilgisayarınızla da eşleştirilmiş olur. Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
            }
       *[none] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
    }
pair_computer_replacing = { $access ->
        [add_devices] { $computer ->
                [here] “{ $old }” yerine “{ $target }” (anahtarı: { $key }) eşleştirilsin mi? Ekleyebileceği telefonlarınız ve Alfonso burada oturum ve anahtar kullanıp onay verebilir.
                [unnamed] Bilgisayarlarınızdan biri “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? “{ $target }” bundan sonra telefonlarınızı ve Alfonso uygulamasını ekleyebilir. Telefonlar ve Alfonso eşleştirme isteğinin geldiği bilgisayarda oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir.
               *[other] { $computer } bilgisayarı “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? “{ $target }” bundan sonra telefonlarınızı ve Alfonso uygulamasını ekleyebilir. Telefonlar ve Alfonso { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir.
            }
        [add_computers] { $computer ->
                [here] “{ $old }” eşleştirmesi kaldırılıp “{ $target }” (anahtarı: { $key }) eşleştirilsin mi? Buraya bilgisayar ekleyebilir. Bunlar elle eşleştirdikleriniz gibi paylaşır.
                [unnamed] Bilgisayarlarınızdan biri “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? “{ $target }” bundan sonra eşleştirme isteğinin geldiği bilgisayara başka bilgisayarlar ekleyebilir. Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
               *[other] { $computer } bilgisayarı “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? “{ $target }” bundan sonra { $computer } bilgisayarına başka bilgisayarlar ekleyebilir. Eklenen bilgisayarlar, elle eşleştirdiğiniz bilgisayarlar gibi paylaşım yapar.
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] Bu bilgisayar ve Alfonso, “{ $old }” yerine “{ $target }” (anahtarı: { $key }) ile eşleştirilsin mi? Alfonso “{ $target }” bilgisayarını kullanabilir.
                        [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                       *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                    }
                [yes] { $computer ->
                        [here] Bu bilgisayar ve Alfonso, “{ $old }” yerine “{ $target }” (anahtarı: { $key }) ile eşleştirilsin mi? Alfonso onu kullanıp oradan gelen onay isteklerini cevaplayabilir.
                        [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir.
                       *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir.
                    }
               *[no] { $computer ->
                        [here] Bu bilgisayar ve Alfonso, “{ $old }” yerine “{ $target }” (anahtarı: { $key }) ile eşleştirilsin mi? Alfonso “{ $target }” bilgisayarını kullanabilir.
                        [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                       *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir.
                    }
            }
       *[pair_only] { $computer ->
                [here] Bu bilgisayar “{ $target }” (anahtarı: { $key }) ile eşleştirilsin ve “{ $old }” eşleştirmesi kaldırılsın mı?
                [unnamed] Bilgisayarlarınızdan biri “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı?
               *[other] { $computer } bilgisayarı “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] “{ $target }” diğer bilgisayarlarınızla da eşleştirilir.
                [1] “{ $target }” diğer bilgisayarınızla da eşleştirilir.
               *[other] “{ $target }” diğer { $others } bilgisayarınızla da eşleştirilir.
            } { $computer ->
                [here] { $access ->
                        [add_devices] İkisinde de { $digits } görünmeli.
                        [add_computers] İkisinde de { $digits } görünmeli.
                        [alfonso] İkisinde de { $digits } görünmeli.
                       *[pair_only] İkisinde de { $digits } görünmeli.
                    }
                [unnamed] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
               *[other] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
            }
       *[none] { $computer ->
                [here] { $access ->
                        [add_devices] İkisinde de { $digits } görünmeli.
                        [add_computers] İkisinde de { $digits } görünmeli.
                        [alfonso] { $answers ->
                                [missing] Yalnızca ikisinde de { $digits } görünüyorsa onaylayın.
                                [yes] İkisinde de { $digits } görünmeli.
                               *[no] Yalnızca ikisinde de { $digits } görünüyorsa onaylayın.
                            }
                       *[pair_only] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
                    }
                [unnamed] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
               *[other] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
            }
    }
pair_computer_replacing_and_add_devices_and_computers = { $computer ->
        [here] “{ $old }” yerine “{ $target }” (anahtar { $key }) eşleşsin mi? Buraya ekleyebilir: kendi gibi paylaşan bilgisayar, oturum ve anahtar kullanıp onay veren telefon ve Alfonso. İkisi de { $digits } göstermeli.
        [unnamed] Bilgisayarlarınızdan biri “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? “{ $target }” bundan sonra kendisi gibi paylaşım yapan bilgisayarlar ekleyebilir. Telefonları ve Alfonso uygulamasını da ekleyebilir. Telefonlar ve Alfonso eşleştirme isteğinin geldiği bilgisayarda oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir. Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
       *[other] { $computer } bilgisayarı “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? “{ $target }” bundan sonra kendisi gibi paylaşım yapan bilgisayarlar ekleyebilir. Telefonları ve Alfonso uygulamasını da ekleyebilir. Telefonlar ve Alfonso { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir. Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
    }
pair_computer_replacing_with_alfonso_and_add_computers = { $answers ->
        [yes] { $computer ->
                [here] “{ $old }” yerine “{ $target }” (anahtar { $key }) eşleşsin mi? Buraya kendi gibi paylaşan bilgisayar ekleyebilir. Alfonso onu kullanıp onay isteklerini cevaplayabilir.
                [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir. “{ $target }”, eşleştirme isteğinin geldiği bilgisayara kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
               *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir ve oradan gelen onay isteklerini cevaplayabilir. “{ $target }”, { $computer } bilgisayarına kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
            }
       *[no] { $computer ->
                [here] “{ $old }” yerine “{ $target }” (anahtarı: { $key }) eşleştirilsin mi? Alfonso onu kullanabilir. “{ $target }” buraya kendisi gibi paylaşan bilgisayarlar ekleyebilir.
                [unnamed] Bilgisayarlarınızdan biri ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir. “{ $target }”, eşleştirme isteğinin geldiği bilgisayara kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
               *[other] { $computer } bilgisayarı ve Alfonso, “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin ve “{ $old }” ile olan eşleştirme kaldırılsın mı? Alfonso bundan sonra “{ $target }” bilgisayarını kullanabilir. “{ $target }”, { $computer } bilgisayarına kendisi gibi paylaşım yapan başka bilgisayarlar ekleyebilir.
            }
    } { $introduces ->
        [some] { $others ->
                [missing] “{ $target }” diğer bilgisayarlarınızla da eşleştirilir.
                [1] “{ $target }” diğer bilgisayarınızla da eşleştirilir.
               *[other] “{ $target }” diğer { $others } bilgisayarınızla da eşleştirilir.
            } { $computer ->
                [here] İkisinde de { $digits } görünmeli.
                [unnamed] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
               *[other] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
            }
       *[none] { $computer ->
                [here] { $answers ->
                        [yes] İkisinde de { $digits } görünmeli.
                       *[no] İkisinde de { $digits } görünmeli.
                    }
                [unnamed] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
               *[other] Yalnızca iki bilgisayarda da { $digits } kodu görünüyorsa onaylayın.
            }
    }
pair_device_with_computers = { $class ->
        [phone] { $targets ->
                [none] “{ $device }” telefonuna (anahtarı: { $key }) standart erişim verilsin mi? Şu anda kullanılabilir bilgisayar olmadığı için bu, hiçbir bilgisayarda geçerli olmaz.
               *[listed] { $computers ->
                        [missing] “{ $device }” telefonuna (anahtarı: { $key }) bilgisayarlarınızda standart erişim verilsin mi? Oturumlar ve anahtarlar için her bilgisayarda ayrıca onay gerekir.
                       *[other] “{ $device }” telefonuna (anahtarı: { $key }) şu bilgisayarlarda standart erişim verilsin mi: { $computers }? Oturumlar ve anahtarlar için her bilgisayarda ayrıca onay gerekir.
                    }
            }
       *[app] { $targets ->
                [none] “{ $device }” masaüstü uygulamasına (anahtarı: { $key }) standart erişim verilsin mi? Şu anda kullanılabilir bilgisayar olmadığı için bu, hiçbir bilgisayarda geçerli olmaz.
               *[listed] { $computers ->
                        [missing] “{ $device }” masaüstü uygulamasına (anahtarı: { $key }) bilgisayarlarınızda standart erişim verilsin mi? Oturumlar ve anahtarlar için her bilgisayarda ayrıca onay gerekebilir.
                       *[other] “{ $device }” masaüstü uygulamasına (anahtarı: { $key }) şu bilgisayarlarda standart erişim verilsin mi: { $computers }? Oturumlar ve anahtarlar için her bilgisayarda ayrıca onay gerekebilir.
                    }
            }
    }
# Asked before pairing a phone or desktop app to one or more computers. Yes gives the named device standard access to them.
# $class: phone or desktop app. $key: its short fingerprint. $computers: every name in straight quotes; if two computers have the same name,
# each has its short key in brackets after it.
pair_device_with_listed_computers = { $class ->
        [phone] { $computers ->
                [one] “{ $device }” telefonuna (anahtarı: { $key }) { $computers } bilgisayarında standart erişim verilsin mi? Oturumlar ve anahtarlar için o bilgisayarda ayrıca onay gerekir.
               *[other] “{ $device }” telefonuna (anahtarı: { $key }) şu bilgisayarlarda ({ $computers }) standart erişim verilsin mi? Oturumlar ve anahtarlar için her bilgisayarda ayrıca onay gerekir.
            }
       *[app] { $computers ->
                [one] “{ $device }” masaüstü uygulamasına (anahtarı: { $key }) { $computers } bilgisayarında standart erişim verilsin mi? Oturumlar ve anahtarlar için o bilgisayarda ayrıca onay gerekebilir.
               *[other] “{ $device }” masaüstü uygulamasına (anahtarı: { $key }) şu bilgisayarlarda ({ $computers }) standart erişim verilsin mi? Oturumlar ve anahtarlar için her bilgisayarda ayrıca onay gerekebilir.
            }
    }

pair_introduced_computer = { $here ->
        [named] { $local_computer ->
                [missing] Bu bilgisayar “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $introducer }”, “{ $target }” bilgisayarına kefil oluyor. “{ $target }”, elle eşleştirdiğiniz bir bilgisayar gibi paylaşım yapar.
               *[other] “{ $local_computer }” bilgisayarı “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $introducer }”, “{ $target }” bilgisayarına kefil oluyor. “{ $target }”, elle eşleştirdiğiniz bir bilgisayar gibi paylaşım yapar.
            }
       *[this_computer] Bu bilgisayar “{ $target }” bilgisayarıyla (anahtarı: { $key }) eşleştirilsin mi? “{ $introducer }”, “{ $target }” bilgisayarına kefil oluyor. “{ $target }”, elle eşleştirdiğiniz bir bilgisayar gibi paylaşım yapar.
    }
pair_introduced_computer_with_alfonso = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] “{ $target }” (anahtar { $key }) bu bilgisayarla eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. Kefili “{ $introducer }”.
                        [unnamed] “{ $target }” (anahtar { $key }) bilgisayarlarınızdan biriyle eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. Kefili “{ $introducer }”.
                       *[other] “{ $target }” (anahtar { $key }) { $computer } bilgisayarıyla eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. Kefili “{ $introducer }”.
                    }
               *[other] “{ $target }” (anahtar { $key }) “{ $local_computer }” ile eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. Kefili “{ $introducer }”.
            }
       *[this_computer] { $computer ->
                [here] “{ $target }” (anahtar { $key }) bu bilgisayarla eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. Kefili “{ $introducer }”.
                [unnamed] “{ $target }” (anahtar { $key }) bilgisayarlarınızdan biriyle eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. Kefili “{ $introducer }”.
               *[other] “{ $target }” (anahtar { $key }) { $computer } bilgisayarıyla eşleştirilsin mi? Yeni bilgisayar elle eşleştirmedeki gibi paylaşır ve Alfonso uygulamasını getirebilir. Kefili “{ $introducer }”.
            }
    }
pair_qr_device = { $proof ->
        [verified] { $class ->
                [app] “{ $device }” (anahtarı: { $key }) uygulama olarak eşleştirilsin mi?
                [sim] “{ $device }” (anahtarı: { $key }) simüle edilmiş telefon olarak eşleştirilsin mi?
               *[phone] “{ $device }” (anahtarı: { $key }) telefon olarak eşleştirilsin mi?
            } Uygulamanın yayımlanmış bir sürüm olduğu doğrulandı.
        [waiting] { $class ->
                [app] “{ $device }” (anahtarı: { $key }) uygulama olarak eşleştirilsin mi?
                [sim] “{ $device }” (anahtarı: { $key }) simüle edilmiş telefon olarak eşleştirilsin mi?
               *[phone] “{ $device }” (anahtarı: { $key }) telefon olarak eşleştirilsin mi?
            } Google’ın anahtar listesi yüklenene kadar cihaz hiçbir şeyi onaylayamaz.
        [unlocked] { $class ->
                [app] “{ $device }” (anahtarı: { $key }) uygulama olarak eşleştirilsin mi?
                [sim] “{ $device }” (anahtarı: { $key }) simüle edilmiş telefon olarak eşleştirilsin mi?
               *[phone] “{ $device }” (anahtarı: { $key }) telefon olarak eşleştirilsin mi?
            } Önyükleyicinin kilidi açık, bu yüzden cihaz hiçbir şeyi onaylayamaz.
        [no_hardware] { $class ->
                [app] “{ $device }” (anahtarı: { $key }) uygulama olarak eşleştirilsin mi?
                [sim] “{ $device }” (anahtarı: { $key }) simüle edilmiş telefon olarak eşleştirilsin mi?
               *[phone] “{ $device }” (anahtarı: { $key }) telefon olarak eşleştirilsin mi?
            } Güvenli donanım yok, bu yüzden cihaz hiçbir şeyi onaylayamaz.
        [other_app] { $class ->
                [app] “{ $device }” (anahtarı: { $key }) uygulama olarak eşleştirilsin mi?
                [sim] “{ $device }” (anahtarı: { $key }) simüle edilmiş telefon olarak eşleştirilsin mi?
               *[phone] “{ $device }” (anahtarı: { $key }) telefon olarak eşleştirilsin mi?
            } Bu bizim uygulamamız değil, bu yüzden cihaz hiçbir şeyi onaylayamaz.
        [withdrawn] { $class ->
                [app] “{ $device }” (anahtarı: { $key }) uygulama olarak eşleştirilsin mi?
                [sim] “{ $device }” (anahtarı: { $key }) simüle edilmiş telefon olarak eşleştirilsin mi?
               *[phone] “{ $device }” (anahtarı: { $key }) telefon olarak eşleştirilsin mi?
            } Cihazın anahtarı geçersiz kılınmış, bu yüzden cihaz hiçbir şeyi onaylayamaz.
        [not_proven] { $class ->
                [app] “{ $device }” (anahtarı: { $key }) uygulama olarak eşleştirilsin mi?
                [sim] “{ $device }” (anahtarı: { $key }) simüle edilmiş telefon olarak eşleştirilsin mi?
               *[phone] “{ $device }” (anahtarı: { $key }) telefon olarak eşleştirilsin mi?
            } Uygulamanın gerçek olduğu kanıtlanmadı, bu yüzden cihaz hiçbir şeyi onaylayamaz.
       *[none] { $class ->
                [app] “{ $device }” (anahtarı: { $key }) uygulama olarak eşleştirilsin mi?
                [sim] “{ $device }” (anahtarı: { $key }) simüle edilmiş telefon olarak eşleştirilsin mi?
               *[phone] “{ $device }” (anahtarı: { $key }) telefon olarak eşleştirilsin mi?
            }
    } { $access ->
        [group] { $group ->
                [missing] { $approves ->
                        [yes] { $computer ->
                                [here] Cihaz bir grubun erişimini alır. Cihaz bundan sonra burada oturumları ve anahtarları kullanabilir ve buradaki işlemleri onaylayabilir.
                                [unnamed] Cihaz bir grubun erişimini alır. Cihaz bundan sonra bilgisayarlarınızdan birinde oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir.
                               *[other] Cihaz bir grubun erişimini alır. Cihaz bundan sonra { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir.
                            }
                       *[no] Cihaz bir grubun erişimini alır.
                    }
               *[other] { $approves ->
                        [yes] { $computer ->
                                [here] Cihaz “{ $group }” grubunun erişimini alır. Cihaz bundan sonra burada oturumları ve anahtarları kullanabilir ve buradaki işlemleri onaylayabilir.
                                [unnamed] Cihaz “{ $group }” grubunun erişimini alır. Cihaz bundan sonra bilgisayarlarınızdan birinde oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir.
                               *[other] Cihaz “{ $group }” grubunun erişimini alır. Cihaz bundan sonra { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir.
                            }
                       *[no] Cihaz “{ $group }” grubunun erişimini alır.
                    }
            }
        [none] { $approves ->
                [yes] { $computer ->
                        [here] Cihazla hiçbir işlem paylaşılmaz. Cihaz bundan sonra burada oturumları ve anahtarları kullanabilir ve buradaki işlemleri onaylayabilir.
                        [unnamed] Cihazla hiçbir işlem paylaşılmaz. Cihaz bundan sonra bilgisayarlarınızdan birinde oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir.
                       *[other] Cihazla hiçbir işlem paylaşılmaz. Cihaz bundan sonra { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir.
                    }
               *[no] Cihazla hiçbir işlem paylaşılmaz.
            }
       *[declared] { $approves ->
                [yes] { $computer ->
                        [here] Cihaz standart erişimi alır. Cihaz bundan sonra burada oturumları ve anahtarları kullanabilir ve buradaki işlemleri onaylayabilir.
                        [unnamed] Cihaz standart erişimi alır. Cihaz bundan sonra bilgisayarlarınızdan birinde oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir.
                       *[other] Cihaz standart erişimi alır. Cihaz bundan sonra { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir.
                    }
               *[no] Cihaz standart erişimi alır.
            }
    }
record_phone_release_build = { $verification ->
        [waiting] { $computer ->
                [here] “{ $phone }” telefonunda (anahtarı: { $key }) Alfonso’nun yayımlanmış bir sürümü çalışıyor sayılsın mı? Telefon ancak Google’ın geçersiz kılınmış anahtarlar listesi yüklendikten sonra burada oturumları ve anahtarları kullanabilir ve buradaki işlemleri onaylayabilir.
                [unnamed] “{ $phone }” telefonunda (anahtarı: { $key }) Alfonso’nun yayımlanmış bir sürümü çalışıyor sayılsın mı? Telefon ancak Google’ın geçersiz kılınmış anahtarlar listesi yüklendikten sonra bilgisayarlarınızdan birinde oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir.
               *[other] “{ $phone }” telefonunda (anahtarı: { $key }) Alfonso’nun yayımlanmış bir sürümü çalışıyor sayılsın mı? Telefon ancak Google’ın geçersiz kılınmış anahtarlar listesi yüklendikten sonra { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir.
            }
       *[verified] { $computer ->
                [here] “{ $phone }” telefonunda (anahtarı: { $key }) Alfonso’nun yayımlanmış ve doğrulanmış bir sürümü çalışıyor sayılsın mı? Telefon bundan sonra burada oturumları ve anahtarları kullanabilir ve buradaki işlemleri onaylayabilir.
                [unnamed] “{ $phone }” telefonunda (anahtarı: { $key }) Alfonso’nun yayımlanmış ve doğrulanmış bir sürümü çalışıyor sayılsın mı? Telefon bundan sonra bilgisayarlarınızdan birinde oturumları ve anahtarları kullanabilir ve o bilgisayardaki işlemleri onaylayabilir.
               *[other] “{ $phone }” telefonunda (anahtarı: { $key }) Alfonso’nun yayımlanmış ve doğrulanmış bir sürümü çalışıyor sayılsın mı? Telefon bundan sonra { $computer } bilgisayarında oturumları ve anahtarları kullanabilir ve { $computer } bilgisayarındaki işlemleri onaylayabilir.
            }
    }
remove_account_device = “{ $device }” cihazı ({ $platform }) hesabınızdan kaldırılsın mı?
restore_device_access = { $shows_count ->
        [yes] { $count ->
                [missing] { $computer ->
                        [here] “{ $device }” cihazı için burada kapatılan tüm erişimler geri verilsin mi?
                        [unnamed] “{ $device }” cihazı için bilgisayarlarınızdan birinde kapatılan tüm erişimler geri verilsin mi?
                       *[other] “{ $device }” cihazı için { $computer } bilgisayarında kapatılan tüm erişimler geri verilsin mi?
                    }
               *[other] { $computer ->
                        [here] “{ $device }” cihazı için burada kapatılan tüm erişimler geri verilsin mi ({ $count } işlem)?
                        [unnamed] “{ $device }” cihazı için bilgisayarlarınızdan birinde kapatılan tüm erişimler geri verilsin mi ({ $count } işlem)?
                       *[other] “{ $device }” cihazı için { $computer } bilgisayarında kapatılan tüm erişimler geri verilsin mi ({ $count } işlem)?
                    }
            }
       *[no] { $computer ->
                [here] “{ $device }” cihazı için burada kapatılan tüm erişimler geri verilsin mi?
                [unnamed] “{ $device }” cihazı için bilgisayarlarınızdan birinde kapatılan tüm erişimler geri verilsin mi?
               *[other] “{ $device }” cihazı için { $computer } bilgisayarında kapatılan tüm erişimler geri verilsin mi?
            }
    }
review_pair_device_with_computers = { $class ->
        [phone] “{ $device }” telefonuna (anahtarı: { $key }) { $count } bilgisayarda standart erişim verilsin mi? Oturumlar ve anahtarlar için her bilgisayarda ayrıca onay gerekir.
       *[app] “{ $device }” masaüstü uygulamasına (anahtarı: { $key }) { $count } bilgisayarda standart erişim verilsin mi? Oturumlar ve anahtarlar için her bilgisayarda ayrıca onay gerekebilir.
    }
set_device_class = { $class ->
        [phone] “{ $device }” telefon olarak ayarlansın mı?
        [sim] “{ $device }” simüle edilmiş telefon olarak ayarlansın mı?
        [app] “{ $device }” uygulama olarak ayarlansın mı?
       *[computer] “{ $device }” bilgisayar olarak ayarlansın mı?
    }
set_local_approval_key = { $change ->
        [replace] { $computer ->
                [here] Alfonso uygulamasının bu bilgisayardan gelen istekleri onaylamak için kullandığı onay anahtarı değiştirilsin mi?
                [unnamed] Alfonso uygulamasının bilgisayarlarınızdan birinden gelen istekleri onaylamak için kullandığı onay anahtarı değiştirilsin mi?
               *[other] Alfonso uygulamasının { $computer } bilgisayarından gelen istekleri onaylamak için kullandığı onay anahtarı değiştirilsin mi?
            }
       *[register] { $computer ->
                [here] Alfonso, bu bilgisayardan gelen istekleri onaylamak için yeni bir onay anahtarı kullanabilsin mi?
                [unnamed] Alfonso, bilgisayarlarınızdan birinden gelen istekleri onaylamak için yeni bir onay anahtarı kullanabilsin mi?
               *[other] Alfonso, { $computer } bilgisayarından gelen istekleri onaylamak için yeni bir onay anahtarı kullanabilsin mi?
            }
    }
set_local_approval_key_on_computers = { $computer ->
        [here] Alfonso yeni bir onay anahtarı kullanabilsin mi? Bu anahtarla verdiğiniz izinler diğer bilgisayarlarınızda da geçerli olabilir. Bunu her birinde kapatabilirsiniz.
        [unnamed] Bilgisayarlarınızdan birindeki Alfonso yeni bir onay anahtarı kullanabilsin mi? Bu anahtarla verdiğiniz izinler diğer bilgisayarlarınızda da geçerli olabilir. Bunu her birinde kapatabilirsiniz.
       *[other] { $computer } bilgisayarındaki Alfonso yeni bir onay anahtarı kullanabilsin mi? Bu anahtarla verdiğiniz izinler diğer bilgisayarlarınızda da geçerli olabilir. Bunu her birinde kapatabilirsiniz.
    }
show_add_computer_code = { $computer ->
        [here] Bu bilgisayarı bir hesaba eklemek için kullanılan kod gösterilsin mi?
        [unnamed] Onay isteyen bilgisayarı bir hesaba eklemek için kullanılan kod gösterilsin mi?
       *[other] { $computer } bilgisayarını bir hesaba eklemek için kullanılan kod gösterilsin mi?
    }
start_as_new_computer = { $computer ->
        [here] { -connected-devices } bölümünde bu bilgisayara yeni bir kimlik verilsin mi? Bu bilgisayarın tüm eşleştirmeleri sona erer.
        [unnamed] { -connected-devices } bölümünde bilgisayarlarınızdan birine yeni bir kimlik verilsin mi? O bilgisayarın tüm eşleştirmeleri sona erer.
       *[other] { -connected-devices } bölümünde { $computer } bilgisayarına yeni bir kimlik verilsin mi? O bilgisayarın tüm eşleştirmeleri sona erer.
    }
use_shared_permissions_before_sync = { $computer ->
        [here] Tüm bilgisayarlarınız için verdiğiniz izinler burada yeniden kullanılsın mı? Bu arada başka bir bilgisayarda geri aldığınız izinler, o bilgisayar açılana kadar burada yeniden geçerli olur.
        [unnamed] Tüm bilgisayarlarınız için verdiğiniz izinler bilgisayarlarınızdan birinde yeniden kullanılsın mı? Bu arada başka bir bilgisayarda geri aldığınız izinler, izinleri geri aldığınız bilgisayar açılana kadar onay isteğinin geldiği bilgisayarda yeniden geçerli olur.
       *[other] Tüm bilgisayarlarınız için verdiğiniz izinler { $computer } bilgisayarında yeniden kullanılsın mı? Bu arada başka bir bilgisayarda geri aldığınız izinler, izinleri geri aldığınız bilgisayar açılana kadar { $computer } bilgisayarında yeniden geçerli olur.
    }
