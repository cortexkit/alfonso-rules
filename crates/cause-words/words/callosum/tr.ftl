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
    .help = Kasanın önceki verilerini geri yükleyin.
identity_of_another_computer = { $computer ->
        [here] Bu bilgisayardaki kasada başka bir bilgisayarın kimliği var, bu yüzden hiçbir cihaz bağlanamıyor.
        [unnamed] O bilgisayardaki kasada başka bir bilgisayarın kimliği var, bu yüzden hiçbir cihaz bağlanamıyor.
       *[other] { $computer } bilgisayarındaki kasada başka bir bilgisayarın kimliği var, bu yüzden hiçbir cihaz bağlanamıyor.
    }
    .help = { $computer ->
        [here] Bu bilgisayarın kendi kasa verilerini geri yükleyin.
        [unnamed] O bilgisayarın kendi kasa verilerini geri yükleyin.
       *[other] { $computer } bilgisayarının kendi kasa verilerini geri yükleyin.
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
        [here] Bu bilgisayarda eşleştirilmiş cihazlarınızla ilgili veriler bozulmuş veya okunamıyor. Her cihaza verdiğiniz izinler de artık okunamıyor.
        [unnamed] O bilgisayarda eşleştirilmiş cihazlarınızla ilgili veriler bozulmuş veya okunamıyor. Her cihaza verdiğiniz izinler de artık okunamıyor.
       *[other] { $computer } bilgisayarında eşleştirilmiş cihazlarınızla ilgili veriler bozulmuş veya okunamıyor. Her cihaza verdiğiniz izinler de artık okunamıyor.
    }
    .help = Bu veriler yedekten geri getirilemez. Boş bir veritabanıyla başlayın, ardından cihazlarınızı yeniden eşleştirin. Sayfa bunu adım adım anlatıyor.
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
