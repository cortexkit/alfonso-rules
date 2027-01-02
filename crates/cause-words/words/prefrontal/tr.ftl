answer_empty = Cevap boş.
    .help = Bir şey yazın veya cevaplardan birini seçin.
answer_without_pictures = Bu sorunun cevabına resim eklenemez.
    .help = Cevabı resimsiz gönderin.
app_mixes_up_skills = Aynı adı taşıyan iki beceri var ve bu uygulama hangisini istediğinizi ayırt edemiyor.
    .help = Uygulamayı güncelleyin.
app_repeated_wrongly = Uygulama bunu iki kez, farklı içeriklerle gönderdi.
    .help = Yeniden deneyin.
app_too_old_for_change = Bu uygulama bu değişiklik için çok eski.
    .help = Uygulamayı güncelleyip yeniden deneyin.
asker_gone = Bunu soran iş bitti, bu yüzden cevabınız ona ulaşamaz.
    .help = Hâlâ önemliyse Fonso ile sohbette konuşun.
automation_being_set_up = Bu otomasyon hâlâ kuruluyor.
    .help = Biraz sonra yeniden bakın.
automation_change_open = Değişikliğiniz kaydedildi, ama otomasyon henüz kurulmadı.
    .help = Biraz sonra yeniden bakın.
automation_conflict = { $automations ->
        [missing] İki sürümü birbiriyle çeliştiği için bir otomasyon duraklatıldı.
        [one] { $automations } duraklatıldı, çünkü iki sürümü birbiriyle çelişiyor.
       *[other] { $automations } duraklatıldı, çünkü her birinin iki sürümü birbiriyle çelişiyor.
    }
automation_needs_own_change = Bu otomasyon başka değişikliklerle birlikte açılamaz.
    .help = Önce otomasyonu açın, sonra geri kalanını değiştirin.
automation_not_installed = { $computer ->
        [here] Bu otomasyon bu bilgisayarda yüklü değil.
        [unnamed] Bu otomasyon o bilgisayarda yüklü değil.
       *[other] Bu otomasyon { $computer } bilgisayarında yüklü değil.
    }
    .help = Önce otomasyonu yükleyin.
automation_not_possible_here = { $computer ->
        [here] Gereken bir şey eksik olduğu için bu otomasyon bu bilgisayarda çalışamaz.
        [unnamed] Gereken bir şey eksik olduğu için bu otomasyon o bilgisayarda çalışamaz.
       *[other] Gereken bir şey eksik olduğu için bu otomasyon { $computer } bilgisayarında çalışamaz.
    }
automation_refused = Bu otomasyon açılamadı.
background_work_failing = { -agent-coordination } bölümünün arka plandaki düzenli işlerinden bazıları sürekli başarısız oluyor. Otomatik olarak yeniden denenecek.
    .help = Sorun sürerse { -cortexkit } kendini denetlesin.
bus_unreachable = { -agent-coordination }, { -message-bus } bölümüne ulaşamıyor, bu yüzden uygulamalar ve diğer bilgisayarlarınız eski bilgiler gösterebilir.
    .help = Sorun sürerse { -cortexkit } kendini denetlesin.
change_not_confirmed = “Siz olduğunuzu doğrulayın” sorusuna hayır cevabı verildi.
change_not_made = { -cortexkit } bölümlerinden birine ulaşılamadı, bu yüzden hiçbir şey değiştirilmedi.
    .help = Yeniden deneyin.
change_unknown = Bu değişikliğin yapılıp yapılmadığı henüz bilinmiyor.
    .help = Bir dakika sonra yeniden bakın, ancak ondan sonra bir daha deneyin.
chat_already_here = Bu sohbetlerden biri zaten içe aktarılmış.
    .help = O sohbeti seçmeden yeniden deneyin.
chat_module_unusable = { $module }, sohbetlerinize bakma iznine sahip, ama bunu bu sohbette yapamıyor, bu yüzden sohbet başlamadı.
    .help = { $module } bölümünü güncelleyin veya kapatın.
chat_moving = Sohbet başka bir bilgisayara veya programa taşınıyor.
    .help = Bu işlem bitince yeniden deneyin.
chat_program_not_running = { $program ->
        [missing] Sohbet programı yanıt vermiyor.
       *[other] { $program } yanıt vermiyor.
    }
    .help = Programın çalıştığını kontrol edip yeniden deneyin.
chat_program_too_old = { $program ->
        [missing] Sohbet programı güncellenmeden yeni klasörü kullanamaz.
       *[other] { $program } güncellenmeden yeni klasörü kullanamaz.
    }
    .help = Güncellemeleri yükleyip yeniden deneyin.
chat_state_unreadable = Bir Fonso için yazılan mesajlar bekliyor, çünkü programı Fonso meşgul mü değil mi bildirmiyor. Mesajlar saklanıyor.
chat_was_replaced = Bu Fonso başka bir sohbette devam ettiği için hiçbir şey değiştirilmedi.
    .help = Yeniden deneyin.
computer_starts_nothing = { $computer ->
        [here] Bu bilgisayarın yerini başka bir bilgisayarınız aldı, bu yüzden burada hiçbir şey başlatılmıyor.
        [unnamed] O bilgisayarın yerini başka bir bilgisayarınız aldı, bu yüzden orada hiçbir şey başlatılmıyor.
       *[other] { $computer } bilgisayarının yerini başka bir bilgisayarınız aldı, bu yüzden orada hiçbir şey başlatılmıyor.
    }
    .help = { $computer ->
        [here] Fonsolarınızı diğer bilgisayarda kullanın veya bunu yeni bir bilgisayar olarak kullanın.
        [unnamed] Fonsolarınızı diğer bilgisayarda kullanın veya yeri alınan bilgisayarı yeni bir bilgisayar olarak kullanın.
       *[other] Fonsolarınızı diğer bilgisayarda kullanın veya { $computer } bilgisayarını yeni bir bilgisayar olarak kullanın.
    }
confirmation_not_ready = “Siz olduğunuzu doğrulayın” sorusu henüz gösterilemiyor.
    .help = Biraz sonra yeniden deneyin.
data_check_unfinished = { -agent-coordination } kendi verilerinin denetimini tamamlayamadı. Bu, verilerde bir sorun olduğu anlamına gelmez.
delivery_not_possible = Fonso bunu seçtiğiniz yolla kullanamaz.
    .help = Başka bir yol seçin.
file_changed_meanwhile = Bu dosya açılırken değişti.
    .help = Dosyayı yeniden açın.
file_not_picture = Bir cevaba yalnızca resim eklenebilir.
    .help = PNG, JPEG, GIF veya WebP türünde bir resim seçin.
file_too_large = Bu dosya çok büyük. En fazla { $most } olabilir.
    .help = Daha küçük bir dosya seçin.
finished_work_waiting = Biten görevler kaydedilmeyi bekliyor. Sonuçları saklanıyor.
first_message_unknown = İlk mesajınızın ulaşıp ulaşmadığı henüz bilinmiyor.
    .help = Yeniden göndermeden önce, bir dakika sonra hızlı sohbetin oluşup oluşmadığına bakın.
folder_not_approved = { $folder ->
        [missing] Bu klasör proje için onaylanmamış.
       *[other] { $folder } klasörü proje için onaylanmamış.
    }
    .help = Klasörü projede onaylayın veya başka bir klasör seçin.
folder_not_found = { $folder ->
        [missing] Böyle bir klasör yok.
       *[other] { $folder } konumunda bir klasör yok.
    }
    .help = Başka bir klasör seçin.
folder_not_readable = { $folder ->
        [missing] Bu klasör açılamıyor.
       *[other] { $folder } klasörü açılamıyor.
    }
    .help = { $computer ->
        [here] Bu bilgisayar, { -cortexkit } klasörü açabilsin mi diye sorarsa izin verin. Sonra yeniden deneyin.
        [unnamed] O bilgisayar, { -cortexkit } klasörü açabilsin mi diye sorarsa orada izin verin. Sonra yeniden deneyin.
       *[other] { $computer } bilgisayarı, { -cortexkit } klasörü açabilsin mi diye sorarsa orada izin verin. Sonra yeniden deneyin.
    }
folder_too_broad = Diskinizin tamamını veya kişisel klasörünüzün tamamını seçtiniz.
    .help = İçinden bir klasör seçin.
fonso_admission_wait = { $reason ->
        [computer_replaced] Başka bir bilgisayar görevi devraldı. Mesajlar artık orada yanıtlanıyor.
        [residence_pending] Kopyalama veya geri yüklemeden sonra { -cortexkit } bu Fonsonun hangi bilgisayarda çalıştığını henüz doğrulamadı.
        [replacement_summary_pending] İlk bilgisayar yeniden kullanılıyor. { -cortexkit } hangi işlerin yarıda kaldığını kontrol ediyor.
        [folder_not_approved] Geri yüklemeden sonra proje klasörünün hâlâ onaylanması gerekiyor.
        [restored_chat_pending] { -cortexkit }, geri yüklenen sohbeti onu yürüten programla birlikte kontrol ediyor.
        [restored_chat_missing] Bu Fonso yanıt veremiyor, çünkü geri yüklemeden sonra sohbeti eksik.
       *[other] Bu Fonso henüz mesaj alamıyor.
    }
    .help = { $reason ->
        [computer_replaced] Görevi devralan bilgisayarda devam edin.
        [residence_pending] Bilgisayarın çevrimiçi olduğundan emin olun. Kontrol bitmezse güncelleme olup olmadığına bakın.
        [replacement_summary_pending] Mesajlar kontrol bitene kadar bekler.
        [folder_not_approved] Proje klasörünü onaylayın veya şu anki konumunu seçin.
        [restored_chat_pending] Mesajlar kontrol bitene kadar bekler.
        [restored_chat_missing] Sohbeti içeren bir yedeği geri yükleyin veya iş için yeni bir Fonso işe alın.
       *[other] Fonsonun durumuna kendi bilgisayarında bakın.
    }
fonso_archived = { $fonso ->
        [unnamed] Bu Fonso arşivlenmiş.
       *[other] { $fonso } arşivlenmiş.
    }
    .help = Fonso önce arşivden çıkarılmalı.
fonso_data_moving = Bu Fonso başka bir bilgisayara taşınıyor.
    .help = Birkaç saniye sonra yeniden deneyin.
fonso_gone = { $computer ->
        [here] Bu Fonso artık bu bilgisayarda değil.
        [unnamed] Bu Fonso artık o bilgisayarda değil.
       *[other] Bu Fonso artık { $computer } bilgisayarında değil.
    }
fonso_has_reports = Bu Fonso hâlâ başka Fonsoların yöneticisi.
    .help = Önce onlara başka bir yönetici seçin.
fonso_moved_away = Bu Fonso başka bir bilgisayara taşındı.
    .help = Değişikliği o bilgisayarda yapın.
fonso_moving = { $fonso ->
        [unnamed] Bu Fonso başka bir bilgisayara taşınıyor.
       *[other] { $fonso } başka bir bilgisayara taşınıyor.
    }
    .help = Değişikliği taşınma bitince yapın.
fonso_on_other_computer = { $on ->
        [missing] { $fonso ->
                [unnamed] Bu Fonso başka bir bilgisayarda çalışıyor.
               *[other] { $fonso } başka bir bilgisayarda çalışıyor.
            }
        [unnamed] { $fonso ->
                [unnamed] Bu Fonso başka bir bilgisayarda çalışıyor.
               *[other] { $fonso } başka bir bilgisayarda çalışıyor.
            }
       *[other] { $fonso ->
                [unnamed] Bu Fonso { $on } bilgisayarında çalışıyor.
               *[other] { $fonso }, { $on } bilgisayarında çalışıyor.
            }
    }
    .help = Ayarlarını orada değiştirin.
fonso_still_starting = { $fonso ->
        [unnamed] Bu Fonso hâlâ hazırlanıyor.
       *[other] { $fonso } hâlâ hazırlanıyor.
    }
    .help = Hazır olunca yeniden deneyin.
form_incomplete = Bu formda bazı cevaplar eksik veya uygun değil.
    .help = Cevaplara yeniden bakın.
health_outdated = { -agent-coordination } bölümünün durumu bir süredir yenilenmedi, bu yüzden artık doğru olmayabilir.
hire_chat_not_started = Sohbet başlatılamadı.
    .help = { $again ->
        [by_itself] Otomatik olarak yeniden denenecek.
       *[other] Bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_choices_open = Bu kartta henüz yapılmamış seçimler var.
    .help = Seçimleri yapın, sonra işe almayı onaylayın.
hire_first_message_unsent = Sohbet başladı, ama ilk mesajı gönderilemedi.
    .help = { $again ->
        [by_itself] Otomatik olarak yeniden denenecek.
       *[other] Bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_folder_left_project = Bu Fonso için seçilen başlangıç klasörü artık projesine ait değil.
    .help = { $again ->
        [by_itself] Klasörü projeye yeniden ekleyin. Ardından otomatik olarak yeniden denenecek.
       *[other] Klasörü projeye yeniden ekleyin. Ardından bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_folder_missing = Bu Fonso için seçilen başlangıç klasörü artık yerinde yok.
    .help = { $again ->
        [by_itself] Klasörü yerine geri koyun. Ardından otomatik olarak yeniden denenecek.
       *[other] Bu Fonso emekli edilmeli, yerine başka bir klasörle yenisini işe alın.
    }
hire_folder_not_approved = Bu Fonso için seçilen başlangıç klasörü projesinde onaylanmamış.
    .help = { $again ->
        [by_itself] Klasörü projede onaylayın. Ardından otomatik olarak yeniden denenecek.
       *[other] Klasörü projede onaylayın. Ardından bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_install_changed = Bu persona ile yüklenenler değiştiği için kimse işe alınmadı.
    .help = { $by ->
        [missing] Yenilikleri görmek için işe almanın yeniden önerilmesini isteyin.
        [unnamed] Yenilikleri görmek için işe almanın yeniden önerilmesini isteyin.
       *[other] Yenilikleri görmek için { $by } ile konuşup işe almayı yeniden önermesini isteyin.
    }
hire_install_expired = Bu işe alma çok uzun süre beklediği için kimse işe alınmadı.
    .help = { $by ->
        [missing] Yeniden önerilmesini isteyin.
        [unnamed] Yeniden önerilmesini isteyin.
       *[other] { $by } ile konuşup işe almayı yeniden önermesini isteyin.
    }
hire_install_refused = Bu persona yüklenemediği için kimse işe alınmadı.
hire_model_not_offered = { $computer ->
        [here] Bu Fonso için seçilen model artık bu bilgisayarda kullanılamıyor.
        [unnamed] Bu Fonso için seçilen model artık o bilgisayarda kullanılamıyor.
       *[other] Bu Fonso için seçilen model artık { $computer } bilgisayarında kullanılamıyor.
    }
    .help = { $again ->
        [by_itself] Otomatik olarak yeniden denenecek. Model bir daha gelmeyecekse bu Fonso emekli edilmeli, yerine başka bir modelle yenisini işe alın.
       *[other] Bu Fonso emekli edilmeli, yerine başka bir modelle yenisini işe alın.
    }
hire_own_folder_unavailable = Bu Fonso için ayrılan klasör açılamıyor.
    .help = { $again ->
        [by_itself] Diskin çalıştığını ve boş yer olduğunu kontrol edin. Sohbetin başlatılması otomatik olarak yeniden denenecek.
       *[other] Diskin çalıştığını ve boş yer olduğunu kontrol edin. Sonra bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_persona_changed = Bu persona, işe alma önerildikten sonra değiştiği için kimse işe alınmadı.
    .help = { $by ->
        [missing] Yeni sürümü görmek için işe almanın yeniden önerilmesini isteyin.
        [unnamed] Yeni sürümü görmek için işe almanın yeniden önerilmesini isteyin.
       *[other] Yeni sürümü görmek için { $by } ile konuşup işe almayı yeniden önermesini isteyin.
    }
hire_persona_not_allowed = Bu persona ile bir Fonso işe alınamaz.
    .help = { -cortexkit } personalarından birini seçin.
hire_persona_not_ready = Bu Fonso için seçilen persona henüz hazır değil.
    .help = { $again ->
        [by_itself] Otomatik olarak yeniden denenecek.
       *[other] Bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_place_not_possible = Böyle bir Fonso burada işe alınamaz.
    .help = Başka bir proje veya çalışma alanı seçin.
hire_program_busy = { $program ->
        [missing] Bu Fonso için sohbeti yürüten program meşgul.
       *[other] Bu Fonso için sohbeti yürüten program ({ $program }) meşgul.
    }
    .help = { $again ->
        [by_itself] Otomatik olarak yeniden denenecek.
       *[other] Bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_program_too_old = { $program ->
        [missing] Bu Fonso için sohbeti yürüten program yeni sohbet başlatamıyor.
       *[other] Bu Fonso için sohbeti yürüten program ({ $program }) yeni sohbet başlatamıyor.
    }
    .help = { $again ->
        [by_itself] Güncellemeleri yükleyin. Ardından otomatik olarak yeniden denenecek.
       *[other] Güncellemeleri yükleyin. Ardından bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_program_unreachable = { $program ->
        [missing] Bu Fonso için sohbeti yürüten program yanıt vermiyor.
       *[other] Bu Fonso için sohbeti yürüten program ({ $program }) yanıt vermiyor.
    }
    .help = { $again ->
        [by_itself] Programın çalıştığını kontrol edin. Sohbetin başlatılması otomatik olarak yeniden denenecek.
       *[other] Bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_proposal_closed = Bu öneri artık açık değil.
hire_publisher_unconfirmed = Bu persona, henüz onaylamadığınız bir yayıncının becerilerini getiriyor, bu yüzden kimse işe alınmadı.
    .help = Becerilere bakabilmek için önce personayı kendiniz yükleyin.
hire_workspace_folder_elsewhere = { $computer ->
        [here] Çalışma alanının klasörü bu bilgisayarda değil.
        [unnamed] Çalışma alanının klasörü o bilgisayarda değil.
       *[other] Çalışma alanının klasörü { $computer } bilgisayarında değil.
    }
    .help = { $computer ->
        [here] { $again ->
                [by_itself] Bu bilgisayardaki bir klasörü seçin. Ardından otomatik olarak yeniden denenecek.
               *[other] Bu bilgisayardaki bir klasörü seçin. Ardından bu Fonso emekli edilmeli, yerine yenisini işe alın.
            }
        [unnamed] { $again ->
                [by_itself] O bilgisayardaki bir klasörü seçin. Ardından otomatik olarak yeniden denenecek.
               *[other] O bilgisayardaki bir klasörü seçin. Ardından bu Fonso emekli edilmeli, yerine yenisini işe alın.
            }
       *[other] { $again ->
                [by_itself] { $computer } bilgisayarındaki bir klasörü seçin. Ardından otomatik olarak yeniden denenecek.
               *[other] { $computer } bilgisayarındaki bir klasörü seçin. Ardından bu Fonso emekli edilmeli, yerine yenisini işe alın.
            }
    }
hire_workspace_folder_not_approved = Çalışma alanının klasörü henüz onaylanmamış.
    .help = { $again ->
        [by_itself] Klasörü çalışma alanında onaylayın. Ardından otomatik olarak yeniden denenecek.
       *[other] Klasörü çalışma alanında onaylayın. Ardından bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_workspace_without_folder = Çalışma alanının henüz klasörü yok.
    .help = { $again ->
        [by_itself] Çalışma alanı için bir klasör seçin. Ardından otomatik olarak yeniden denenecek.
       *[other] Çalışma alanı için bir klasör seçin. Ardından bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
import_cannot_repeat = Bu sohbetin içe aktarılmasını yeniden denemek işe yaramaz.
    .help = Bu sohbet için yeni bir içe aktarma başlatın.
import_chat_too_new = Bu sohbet, programının çok yeni bir sürümünden geliyor. { -cortexkit } bu sürümü henüz okuyamıyor.
    .help = { -cortexkit } yazılımını güncelleyip yeniden deneyin.
import_chat_unreadable = Bu sohbet dönüştürülemediği için onunla ilgili hiçbir şey oluşturulmadı.
import_copy_changed = Bu sohbet denetlendikten sonra değişti, bu yüzden içe aktarma durdu.
    .help = Bu sohbet için yeni bir içe aktarma başlatın.
import_gone = Bu içe aktarma artık yok.
    .help = İçe aktarmalarınıza yeniden bakın.
import_main_fonso_gone = Bu sohbetin bağlı olacağı Fonso emekli edilmiş.
    .help = Sohbeti yeniden içe aktarın.
import_model_not_usable = { $model ->
        [missing] Sohbeti yürüten program, sohbetin modelini burada kullanamıyor.
       *[other] Sohbeti yürüten program { $model } modelini burada kullanamıyor.
    }
    .help = Başka bir model seçin veya yeniden deneyin.
import_not_enough_space = Bu sohbeti dönüştürmek için yeterli boş yer yok.
    .help = Biraz yer açıp yeniden deneyin.
import_not_stopped = Bu sohbetin içe aktarılması durmadı, bu yüzden yeniden denenecek bir şey yok.
import_old_folder = Bu sohbet yeni klasöründe henüz başlayamıyor, çünkü programı hâlâ eski klasörü arıyor.
    .help = { -cortexkit } yazılımını güncelleyip yeniden deneyin.
import_persona_missing = { $computer ->
        [here] Bu Fonso için seçilen persona bu bilgisayarda yüklü değil.
        [unnamed] Bu Fonso için seçilen persona o bilgisayarda yüklü değil.
       *[other] Bu Fonso için seçilen persona { $computer } bilgisayarında yüklü değil.
    }
    .help = Personayı yükleyip yeniden deneyin. Fonso ve sohbet olduğu gibi kalır.
import_persona_needs_choices = Bu Fonso için seçilen persona sizden bazı seçimler istiyor, bu yüzden bu sohbetle ilgili henüz hiçbir şey oluşturulmadı.
    .help = Önce personayı kendiniz yükleyin, sonra yeniden deneyin.
import_persona_not_installed = Bu Fonso için seçilen persona yüklenemedi, bu yüzden bu sohbetle ilgili henüz hiçbir şey oluşturulmadı.
    .help = İnternet bağlantısını kontrol edip yeniden deneyin.
import_persona_refused = { -cortexkit } bölümlerinden biri bu Fonso için seçilen personayı reddetti, bu yüzden bu sohbetle ilgili henüz hiçbir şey oluşturulmadı.
    .help = Yeniden deneyin. İçe aktarma yine durursa { -cortexkit } yazılımını güncelleyin.
import_program_missing = { $program ->
        [missing] { $computer ->
            [here] Bu sohbetin geldiği program bu bilgisayarda yüklü değil.
            [unnamed] Bu sohbetin geldiği program o bilgisayarda yüklü değil.
           *[other] Bu sohbetin geldiği program { $computer } bilgisayarında yüklü değil.
        }
       *[other] { $computer ->
            [here] Bu sohbetin geldiği program ({ $program }) bu bilgisayarda yüklü değil.
            [unnamed] Bu sohbetin geldiği program ({ $program }) o bilgisayarda yüklü değil.
           *[other] Bu sohbetin geldiği program ({ $program }) { $computer } bilgisayarında yüklü değil.
        }
    }
    .help = Programı yükleyip yeniden deneyin.
import_project_memories_stopped = Bu projenin bellek kayıtları ve notları aktarılamadı.
import_publisher_unconfirmed = Bu Fonso için seçilen persona, onaylamadığınız bir yayıncının becerilerini getiriyor, bu yüzden bu sohbetle ilgili henüz hiçbir şey oluşturulmadı.
    .help = Becerilere bakabilmek için önce personayı kendiniz yükleyin. Sonra yeniden deneyin.
import_running = Zaten devam eden bir içe aktarma var.
    .help = Bitmesini bekleyip yeniden deneyin.
import_stopped = Bu sohbetin içe aktarılması durdu.
import_stopped_early = İçe aktarma, bu sohbet için bir Fonso oluşturulmadan durdu.
    .help = Yeniden deneyin.
import_stopped_for_good = Bu sohbetin içe aktarılması, Fonso oluşturulduktan sonra durdu ve sürdürülemiyor.
    .help = O Fonso emekli edilmeli, sonra sohbet yeniden içe aktarılmalı.
import_summaries_stopped = İçe aktarma, bu sohbetin özetleri kopyalanırken durdu.
    .help = Yeniden deneyin. İçe aktarma aynı Fonso ile kaldığı yerden sürer.
import_undo_history_stopped = İçe aktarma, bu sohbetin geri alma geçmişi kopyalanırken durdu.
    .help = Yeniden deneyin. İçe aktarma aynı Fonso ile kaldığı yerden sürer.
import_waits_for_main_fonso = Bu sohbet proje sorumlusunu bekliyor, onun içe aktarılması ise durdu.
    .help = Önce onun içe aktarılmasını yeniden deneyin.
internal_fault = { -agent-coordination } içinde bir hata var ve şu anda her şeyi yapamıyor.
    .help = { -agent-coordination } bölümünü yeniden başlatın.
item_not_available = { $computer ->
        [here] Bu bilgisayarda şu anda bunu sunan hiçbir şey yok.
        [unnamed] O bilgisayarda şu anda bunu sunan hiçbir şey yok.
       *[other] { $computer } bilgisayarında şu anda bunu sunan hiçbir şey yok.
    }
meeting_not_started = Bu toplantı henüz başlamadı.
    .help = Yeterince üye gelince otomatik olarak başlar.
messages_waiting = Fonsolarınıza giden önemli mesajlar her zamankinden uzun süredir bekliyor. Mesajlar saklanıyor.
model_not_offered = { $computer ->
        [here] { $model } burada kullanılamıyor.
        [unnamed] { $model } o bilgisayarda kullanılamıyor.
       *[other] { $model }, { $computer } bilgisayarında kullanılamıyor.
    }
    .help = Başka bir model seçin.
move_part_missing = { $problem ->
        [switched_off] { $module }, Fonsonun taşınacağı bilgisayarda kapalı ve Fonsonun ona ihtiyacı var.
        [too_old] { $module }, Fonsonun taşınacağı bilgisayarda çok eski ve Fonsonun ona ihtiyacı var.
        [not_running] { $module }, Fonsonun taşınacağı bilgisayarda çalışmıyor ve Fonsonun ona ihtiyacı var.
        [not_installed] { $module }, Fonsonun taşınacağı bilgisayarda yüklü değil ve Fonsonun ona ihtiyacı var.
       *[other] { $module }, Fonsonun taşınacağı bilgisayarda kullanılamıyor ve Fonsonun ona ihtiyacı var.
    }
    .help = { $problem ->
        [switched_off] Orada açın, sonra Fonsoyu yeniden taşıyın.
        [too_old] Orada güncelleyin, sonra Fonsoyu yeniden taşıyın.
        [not_running] Orada başlatın, sonra Fonsoyu yeniden taşıyın.
        [not_installed] Orada yükleyin, sonra Fonsoyu yeniden taşıyın.
       *[other] Orada kontrol edin, sonra Fonsoyu yeniden taşıyın.
    }
needed_by_persona = Bu Fonso için seçilen personanın buna ihtiyacı var, bu yüzden açık kalıyor.
no_account_usable = Bu görevin modelleri için kullanılabilecek bir hesap yok.
    .help = Oturumlarınızı kontrol edin.
no_model_available = Bu görev için kullanılabilecek bir model yoktu.
    .help = Görevi veren Fonso ile konuşup daha sonra yeniden başlatmasını isteyin.
no_model_fits = İzin verdiğiniz modellerden hiçbiri bu görevi yapamaz.
    .help = Daha fazla modele izin verin veya başka bir hesapta oturum açın.
no_model_free = Bu görevi yapabilecek modellerin hepsi şu anda meşgul veya sınırı dolmuş.
    .help = Görevi veren Fonso ile konuşup daha sonra yeniden başlatmasını isteyin.
no_program_fits = { $computer ->
        [here] Bu bilgisayardaki hiçbir program bu görevi çalıştıramıyor.
        [unnamed] O bilgisayardaki hiçbir program bu görevi çalıştıramıyor.
       *[other] { $computer } bilgisayarındaki hiçbir program bu görevi çalıştıramıyor.
    }
    .help = { -model-runner } bölümünün çalıştığını kontrol edin veya başka bir ajan programı yükleyin.
no_program_for_messages = Bir Fonso için yazılan mesajlar iletilemedi, çünkü onları alacak bir program yoktu. Mesajlar saklanıyor ve bir program hazır olur olmaz iletilecek.
older_messages_cannot_move_now = { $fonso ->
        [unnamed] Bu Fonso ile olan sohbetiniz şu anda başka bir programa geçemiyor.
       *[other] { $fonso } ile olan sohbetiniz şu anda başka bir programa geçemiyor.
    }
    .help = Daha sonra yeniden deneyin.
older_messages_damaged = { $fonso ->
        [unnamed] Bu Fonso ile sohbetinizdeki eski mesajların bir kısmı eksik veya bozuk. Bu yüzden sohbet başka bir programa geçemiyor. Fonso şimdiki programında çalışmaya devam ediyor.
       *[other] { $fonso } ile sohbetinizdeki eski mesajların bir kısmı eksik veya bozuk. Bu yüzden sohbet başka bir programa geçemiyor. { $fonso } şimdiki programında çalışmaya devam ediyor.
    }
older_messages_need_summary = { $fonso ->
        [unnamed] Bu Fonso ile olan eski mesajlarınızın bir kısmı, sohbetin geçmişi yeniden özetlenmeden diğer programa geçemiyor.
       *[other] { $fonso } ile olan eski mesajlarınızın bir kısmı, sohbetin geçmişi yeniden özetlenmeden diğer programa geçemiyor.
    }
    .help = Özet otomatik olarak oluşturulur. Daha sonra yeniden deneyin.
older_messages_need_update = { $fonso ->
        [unnamed] Bu Fonso ile olan eski mesajlarınız henüz diğer programa geçemiyor.
       *[other] { $fonso } ile olan eski mesajlarınız henüz diğer programa geçemiyor.
    }
    .help = { -cortexkit } yazılımını güncelleyip yeniden deneyin.
older_messages_not_readable_there = { $fonso ->
        [unnamed] { $program } bu Fonso ile olan eski mesajlarınızı okuyamıyor, bu yüzden orada eksik olurlardı.
       *[other] { $program }, { $fonso } ile olan eski mesajlarınızı okuyamıyor, bu yüzden orada eksik olurlardı.
    }
    .help = Başka bir program seçin.
older_messages_not_ready = { $fonso ->
        [unnamed] Bu Fonso ile olan eski mesajlarınız geride kalacaktı, bu yüzden diğer programa geçiş başlamadı.
       *[other] { $fonso } ile olan eski mesajlarınız geride kalacaktı, bu yüzden diğer programa geçiş başlamadı.
    }
    .help = Biraz sonra yeniden deneyin.
only_from_your_apps = Bunu yalnızca siz, oturum açtığınız kendi uygulamalarınızdan yapabilirsiniz.
other_computers_too_old = Bilgisayarlarınızın hepsi bunu henüz yapamıyor.
    .help = Diğer bilgisayarlarda { -cortexkit } yazılımını güncelleyin.
own_store_damaged = { -agent-coordination } veritabanı bozulmuş, bu yüzden bölüm yalnızca okuyor ve hiçbir şeyi değiştirmiyor.
    .help = Sorunun ne olduğunu görmek için { -cortexkit } kendini denetlesin.
own_store_in_use = { -agent-coordination }, başka bir programın veritabanını serbest bırakmasını bekliyor. Bu genellikle bir dakikadan kısa sürer.
own_store_unreadable = { -agent-coordination } kendi veritabanını okuyamadı.
    .help = Diskin çalıştığını ve boş yer olduğunu kontrol edin.
permission_answers_slow = İzin sorularına verdiğiniz cevaplar yavaş işleniyor. Hiçbiri kaybolmuyor.
persona_base_not_possible = Kendi personanız bunun üzerine kurulamaz.
    .help = Temel olarak başka bir persona seçin.
persona_edited_meanwhile = Bu persona siz açtıktan sonra değiştirildi.
    .help = En yeni sürümünü açın, sonra değişikliğinizi yapın.
persona_in_move = { $fonsos ->
        [missing] Bu personayı kullanan Fonsolar başka bir bilgisayara taşınıyor.
        [one] { $fonsos } bu personayla başka bir bilgisayara taşınıyor.
       *[other] { $fonsos } bu personayla başka bir bilgisayara taşınıyor.
    }
    .help = Taşınma bitince yeniden deneyin.
persona_in_use = { $fonsos ->
        [missing] Bu personayı hâlâ kullanan bir şey var.
        [one] { $fonsos } hâlâ bu personayı kullanıyor.
       *[other] { $fonsos } hâlâ bu personayı kullanıyor.
    }
    .help = { $fonsos ->
        [missing] Önce bunun kullanıldığı yerde başka bir persona seçin.
        [one] Önce bu Fonso için başka bir persona seçin.
       *[other] Önce onlar için başka bir persona seçin.
    }
persona_name_taken = Bu adda bir personanız zaten var.
    .help = Başka bir ad seçin.
persona_needed_for_sessions = Hızlı sohbetler bu personayı kullanıyor ve bu değişiklikle artık başlayamazlar.
    .help = Önce onlar için başka bir persona seçin.
persona_not_installed = { $computer ->
        [here] Bu persona bu bilgisayarda yüklü değil.
        [unnamed] Bu persona o bilgisayarda yüklü değil.
       *[other] Bu persona { $computer } bilgisayarında yüklü değil.
    }
    .help = Bu personayı yükleyin veya başka bir persona seçin.
persona_not_taken_yet = Yeni persona kaydedildi, ama sohbet onu henüz kullanmıyor.
    .help = Yeniden denemek için personayı bir kez daha seçin.
persona_only_for_fonsos = Bu persona yalnızca Fonsolar içindir, hızlı sohbetlerde kullanılamaz.
    .help = Başka bir persona seçin.
persona_option_fixed = Bu seçenek, kendi personanızda değiştirilemez.
persona_option_taken = Temel aldığınız personada aynı adlı bir seçenek zaten var.
    .help = Kendi seçeneğinize başka bir ad verin.
persona_part_missing = { $computer ->
        [here] Bu personaya gereken bir şey bu bilgisayarda yok.
        [unnamed] Bu personaya gereken bir şey o bilgisayarda yok.
       *[other] Bu personaya gereken bir şey { $computer } bilgisayarında yok.
    }
    .help = Başka bir persona seçin veya eksik olanı yükleyin.
persona_text_has_errors = Personanın talimatlarında hatalar var.
    .help = Hataları düzeltip yeniden kaydedin.
persona_too_many_layers = Bu persona üst üste çok fazla personaya dayanıyor.
    .help = Temel olarak, ilk personaya daha yakın birini seçin.
plan_being_reviewed = Bu plan şu anda yeniden inceleniyor.
    .help = Yeni sürümü gelince cevaplayın.
plugins_unread = Bu Fonso için eklentiler kontrol edilemedi.
    .help = Yeniden deneyin.
program_already_used = { $fonso ->
        [unnamed] Bu Fonso zaten { $program } programında çalışıyor.
       *[other] { $fonso } zaten { $program } programında çalışıyor.
    }
program_cannot_host = { $program } bu Fonso için sohbet yürütemez.
    .help = Başka bir program seçin.
program_change_gone = Bu geçiş artık yok.
program_change_needs_part = { $module ->
        [missing] { -cortexkit } bölümlerinden biri çalışmıyor, bu yüzden diğer programa geçiş başlayamıyor.
       *[other] { $module } çalışmıyor, bu yüzden diğer programa geçiş başlayamıyor.
    }
    .help = { $module ->
        [missing] Hepsi çalışınca yeniden deneyin.
       *[other] { $module } çalışınca yeniden deneyin.
    }
program_change_past_stop = Bu geçişi durdurmak için artık çok geç. Ya tamamlanacak ya da Fonso kendiliğinden eski programına dönecek.
program_change_running = { $fonso ->
        [unnamed] Bu Fonso zaten başka bir programa geçiyor.
       *[other] { $fonso } zaten başka bir programa geçiyor.
    }
program_change_unchecked = { $fonso ->
        [unnamed] Bu Fonso başka programa geçerken belleğinin de geçip geçemeyeceği kontrol edilemedi.
       *[other] { $fonso } başka programa geçerken belleğinin de geçip geçemeyeceği kontrol edilemedi.
    }
    .help = Biraz sonra yeniden deneyin.
program_keeps_model = Bu sohbeti yürüten program, devam eden bir sohbetin modelini değiştiremiyor.
    .help = Güncellemeleri yükleyin veya diğer modelle yeni bir sohbet başlatın.
program_not_ready = { $program } şu anda sohbet başlatamıyor.
    .help = Biraz sonra yeniden deneyin veya başka bir program seçin.
project_folder_changing = Bu projenin klasörü şu anda taşınıyor, bu yüzden içinde yeni bir iş başlamıyor.
    .help = Biraz sonra yeniden deneyin.
project_folder_not_here = { $folder ->
        [missing] { $computer ->
                [here] Bu projenin klasörü bu bilgisayarda değil.
                [unnamed] Bu projenin klasörü o bilgisayarda değil.
               *[other] Bu projenin klasörü { $computer } bilgisayarında değil.
            }
       *[other] { $computer ->
                [here] Bu projenin { $folder } klasörü bu bilgisayarda değil.
                [unnamed] Bu projenin { $folder } klasörü o bilgisayarda değil.
               *[other] Bu projenin { $folder } klasörü { $computer } bilgisayarında değil.
            }
    }
    .help = { $computer ->
        [here] Bu bilgisayardaki bir klasörü veya başka bir bilgisayarı seçin.
        [unnamed] O bilgisayardaki bir klasörü veya başka bir bilgisayarı seçin.
       *[other] { $computer } bilgisayarındaki bir klasörü veya başka bir bilgisayarı seçin.
    }
project_gets_fonso = Bu projelerden biri için zaten bir Fonso hazırlanıyor.
    .help = O hazır olunca yeniden deneyin.
project_has_fonso = { $fonso ->
        [missing] Bu projenin zaten bir sorumlusu var.
        [unnamed] Bu projenin zaten bir sorumlusu var.
       *[other] Bu projenin zaten bir sorumlusu var: { $fonso }.
    }
    .help = { $fonso ->
        [missing] Yeni Fonso için yönetici olarak proje sorumlusunu seçin.
        [unnamed] Yeni Fonso için yönetici olarak proje sorumlusunu seçin.
       *[other] Yeni Fonso için seçilecek yönetici: { $fonso }.
    }
project_has_unfinished_hire = { $fonso ->
        [unnamed] Bu proje için bir Fonso işe alındı, ama işe alma tamamlanmadı.
       *[other] { $fonso } bu proje için işe alındı, ama işe alma tamamlanmadı.
    }
    .help = { $fonso ->
        [unnamed] Önce o Fonso emekli edilmeli, sonra yenisini işe alın.
       *[other] Önce { $fonso } emekli edilmeli, sonra yeni bir Fonso işe alın.
    }
project_unknown_here = { $computer ->
        [here] Bu bilgisayar bu projeyi tanımıyor.
        [unnamed] O bilgisayar bu projeyi tanımıyor.
       *[other] { $computer } bilgisayarı bu projeyi tanımıyor.
    }
    .help = Projeyi yeni oluşturduysanız biraz sonra yeniden deneyin.
project_without_folder = Bu projenin veya çalışma alanının henüz klasörü yok.
    .help = Önce onun için bir klasör seçin.
project_without_fonso = Bu projenin, yeni bir Fonso için yönetici olabilecek bir sorumlusu henüz yok.
    .help = Önce proje sorumlusunu işe alın.
projects_unreadable = Projeleriniz şu anda okunamıyor, bu yüzden hiçbir şey başlatılmadı.
    .help = Biraz sonra yeniden deneyin.
purpose_missing = Bu Fonso ne iş yapacak, onu yazın.
purpose_too_long = { $most ->
        [missing] Bu Fonso ne iş yapacak diye yazdığınız metin çok uzun.
        [one] Bu Fonso ne iş yapacak diye yazdığınız metin çok uzun. En fazla { $most } karakter olabilir.
       *[other] Bu Fonso ne iş yapacak diye yazdığınız metin çok uzun. En fazla { $most } karakter olabilir.
    }
question_answered = Bu soru zaten cevaplanmış.
question_changed = Siz cevaplarken bu soru değişti.
    .help = Soruya yeniden bakıp öyle cevaplayın.
question_closed = Bu soru zaten kapanmış.
question_gone = Bu soru artık yok.
question_not_saved = Bu kaydedilemedi.
    .help = Yeniden deneyin.
question_not_yours = Bu soruyu cevaplayacak kişi siz değilsiniz.
question_waits_for_fonso = { $fonso ->
        [missing] Bu soru başka bir Fonso için.
        [unnamed] Bu soru başka bir Fonso için.
       *[other] Bu soru { $fonso } için.
    }
    .help = { $fonso ->
        [missing] O Fonso soruyu cevaplayabilir veya size iletebilir.
        [unnamed] O Fonso soruyu cevaplayabilir veya size iletebilir.
       *[other] { $fonso } soruyu cevaplayabilir veya size iletebilir.
    }
reason_missing = Bunun neden düzeltilmeyeceğini yazın.
records_not_readable_now = { -agent-coordination } şu anda kayıtlarına ulaşamıyor.
    .help = Biraz sonra yeniden deneyin.
records_skipped = { -agent-coordination } okuyamadığı bazı mesajları atladı.
release_details_wrong = Yayımlama bilgilerinden biri kullanılamıyor.
    .help = Bilgileri kontrol edip yeniden deneyin.
release_has_local_skills = Bu persona yalnızca bu bilgisayarda bulunan beceri klasörlerini kullandığı için yayımlanamaz.
    .help = Önce bu becerileri yayımlayın veya personadan çıkarın.

release_needs_catalog_base = Bu persona yayımlanamaz, çünkü Katalogda olmayan bir personaya dayanıyor.
    .help = Önce temel olarak Katalogdan bir persona seçin.
release_not_written = Yayımlanacak dosyaların klasörü yazılamadı.
    .help = Yeterli boş yer olup olmadığına bakıp yeniden deneyin.
release_running = Bu sürüm zaten yayımlanmaya hazırlanıyor.
    .help = Bitmesini bekleyin.
release_version_taken = Bu sürüm zaten yayımlanmış.
    .help = Daha yüksek bir sürüm numarası seçin.
release_without_changes = Bu persona son yayımlandığından beri hiçbir şey değişmedi.
reports_in_a_circle = Bu Fonsolar birbirinin yöneticisi olurdu.
    .help = Yönetici olarak başka birini seçin.
reports_to_needs_update = Yönetici olarak başka bir Fonso seçmek için daha yeni bir { -cortexkit } sürümü gerekiyor.
    .help = { -cortexkit } yazılımını güncelleyin veya yönetici seçmeden işe alın.
reports_to_not_possible = Seçtiğiniz Fonso yönetici olamaz.
    .help = Aynı çalışma alanından başka birini seçin.
request_slow = { -agent-coordination } bölümüne gönderilen bir istek her zamankinden çok daha uzun sürüyor.
restore_cut_off = Geri yükleme yarıda kaldı, bu yüzden Fonsolarınız henüz geri gelmedi.
    .help = { $computer ->
        [here] Geri yükleme işlemini geri alın, sonra yeniden başlatın. Daha önce bu bilgisayarda olan veriler hâlâ duruyor.
        [unnamed] Geri yükleme işlemini geri alın, sonra yeniden başlatın. Daha önce o bilgisayarda olan veriler hâlâ duruyor.
       *[other] Geri yükleme işlemini geri alın, sonra yeniden başlatın. Daha önce { $computer } bilgisayarında olan veriler hâlâ duruyor.
    }
fonso_not_made_here = { $fonsos ->
        [missing] { $computer ->
                [here] Şu anda bu bilgisayarda yaşayan bir Fonso bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
                [unnamed] Şu anda o bilgisayarda yaşayan bir Fonso bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
               *[other] Şu anda { $computer } bilgisayarında yaşayan bir Fonso bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
            }
        [one] { $computer ->
                [here] { $fonsos } şu anda bu bilgisayarda yaşıyor ve bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
                [unnamed] { $fonsos } şu anda o bilgisayarda yaşıyor ve bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
               *[other] { $fonsos } şu anda { $computer } bilgisayarında yaşıyor ve bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
            }
       *[other] { $computer ->
                [here] { $fonsos } şu anda bu bilgisayarda yaşıyor ve bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
                [unnamed] { $fonsos } şu anda o bilgisayarda yaşıyor ve bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
               *[other] { $fonsos } şu anda { $computer } bilgisayarında yaşıyor ve bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
            }
    }
    .help = { $fonsos ->
        [missing] Yedeği başka bir bilgisayara geri yükleyin veya önce bu Fonsoyu başka bir bilgisayara taşıyın.
        [one] Yedeği başka bir bilgisayara geri yükleyin veya önce bu Fonsoyu başka bir bilgisayara taşıyın.
       *[other] Yedeği başka bir bilgisayara geri yükleyin veya önce bu Fonsoları başka bir bilgisayara taşıyın.
    }
review_gone = Bu inceleme artık yok.
review_note_too_long = Bu not çok uzun.
    .help = Notu kısaltın veya iki not yazın.
room_being_created = Bu oda hâlâ oluşturuluyor.
    .help = Biraz sonra yeniden deneyin.
room_being_repaired = Bu oda zaten onarılıyor.
    .help = Bitince bir duyuru alacaksınız.
room_busy = Bu oda şu anda çok yoğun.
    .help = Biraz sonra yeniden deneyin.
room_by_invitation = Bu odaya yalnızca davetle girebilirsiniz.
    .help = Odadaki birinden sizi davet etmesini isteyin.
room_cannot_be_repaired = Bu oda güvenli biçimde onarılamıyor.
    .help = Devam etmek için yeni bir oda oluşturun.
room_change_unsaved = Odadaki bu değişikliğin kaydedilip kaydedilmediği kesin değil.
    .help = Yeniden denemeden önce odaya bakın.
room_closed = Bu oda kapatılmış.
    .help = Devam etmek için yeni bir oda oluşturun.
room_damaged = Bu oda bozulmuş.
    .help = Odayı onarıp yeniden deneyin.
room_entered_already = Zaten bu odadasınız.
room_fonso_already_in = { $fonso ->
        [missing] Bu Fonso zaten bu odada.
        [unnamed] Bu Fonso zaten bu odada.
       *[other] { $fonso } zaten bu odada.
    }
room_fonso_has_no_chat = { $fonso ->
        [missing] Bu Fonso için çalışan bir sohbet yok.
        [unnamed] Bu Fonso için çalışan bir sohbet yok.
       *[other] { $fonso } için çalışan bir sohbet yok.
    }
    .help = Sohbeti başlatın, sonra Fonso için yeniden davet gönderin.
room_fonso_not_in = { $fonso ->
        [missing] Bu Fonso artık bu odada değil.
        [unnamed] Bu Fonso artık bu odada değil.
       *[other] { $fonso } artık bu odada değil.
    }
room_fonso_place_unknown = { $fonso ->
        [missing] Bu Fonso ile şu anda bağlantı kurulamıyor.
        [unnamed] Bu Fonso ile şu anda bağlantı kurulamıyor.
       *[other] { $fonso } ile şu anda bağlantı kurulamıyor.
    }
    .help = Bir dakika sonra yeniden deneyin.
room_gone = Bu oda artık yok.
room_member_stays = { $who ->
        [you] Kendinizi bir odadan çıkaramazsınız. Bunun yerine odadan ayrılın.
        [person] Bir odadan yalnızca Fonsolar çıkarılabilir.
       *[other] Bir odayı yöneten Fonso o odadan çıkarılamaz.
    }
room_members_only_here = Yalnızca katıldığınız toplantıların üyelerini değiştirebilirsiniz.
    .help = Önce toplantıya katılın.
room_messages_stuck = Odalardaki mesajlar şu anda Fonsolarınıza ulaşmıyor. Mesajlar saklanıyor.
room_not_damaged = Bu oda bozuk değil, bu yüzden onarılacak bir şey yok.
room_not_member = Bu odada değilsiniz.
room_only_on_this_computer = { $computer ->
        [here] { $fonso ->
                [missing] Bu oda yalnızca bu bilgisayarda, bu Fonso ise başka bir bilgisayarda.
                [unnamed] Bu oda yalnızca bu bilgisayarda, bu Fonso ise başka bir bilgisayarda.
               *[other] Bu oda yalnızca bu bilgisayarda, { $fonso } ise başka bir bilgisayarda.
            }
        [unnamed] { $fonso ->
                [missing] Bu oda yalnızca o bilgisayarda, bu Fonso ise başka bir bilgisayarda.
                [unnamed] Bu oda yalnızca o bilgisayarda, bu Fonso ise başka bir bilgisayarda.
               *[other] Bu oda yalnızca o bilgisayarda, { $fonso } ise başka bir bilgisayarda.
            }
       *[other] { $fonso ->
                [missing] Bu oda yalnızca { $computer } bilgisayarında, bu Fonso ise başka bir bilgisayarda.
                [unnamed] Bu oda yalnızca { $computer } bilgisayarında, bu Fonso ise başka bir bilgisayarda.
               *[other] Bu oda yalnızca { $computer } bilgisayarında, { $fonso } ise başka bir bilgisayarda.
            }
    }
    .help = İkisi için yeni bir oda oluşturun.
room_post_too_long = Bu mesaj çok uzun.
    .help = Mesajı kısaltın veya metni dosya olarak ekleyin.
room_posts_too_fast = Kısa sürede çok fazla mesaj geldi.
    .help = Biraz sonra yeniden deneyin.
room_repair_unsaved = Onarım başlatılamadı ve hiçbir şey değişmedi.
    .help = Yeniden deneyin.
room_summary_too_long = Özet çok uzun.
    .help = Özeti kısaltın, sonra odayı yeniden kapatın.
room_title_missing = Odanın bir başlığı olmalı.
room_title_too_long = { $most ->
        [one] Bir odanın başlığı en fazla { $most } karakter olabilir.
       *[other] Bir odanın başlığı en fazla { $most } karakter olabilir.
    }
rooms_not_connected = Bilgisayarlarınız arasındaki bağlantı olmadığı için şu anda oda oluşturulamıyor.
    .help = Biraz sonra yeniden deneyin.
service_reconnecting = { -cortexkit } güncellendi, { -agent-coordination } ona yeniden bağlanıyor. Bu biraz sürebilir.
session_cannot_go_on = Personasının dosyaları artık bulunmadığı için bu hızlı sohbet devam edemiyor.
    .help = Yeni bir hızlı sohbet başlatın.
session_deleted_later = Bu sohbet, onu yürüten program yanıt verir vermez silinecek.
    .help = Yeniden silmeniz gerekmez.
session_gone = Bu hızlı sohbet artık yok.
session_starts_with_text = Bir hızlı sohbetin ilk mesajı metin olmalı.
    .help = Dosyaları sonraki mesajla gönderin.
settings_changed_meanwhile = Bu ayarlar siz açtıktan sonra değişti.
    .help = Ayarlara yeniden bakın, sonra değişikliğinizi yapın.
shared_rooms_unreachable = Ortak odalardaki mesajlar diğer bilgisayarlarınıza ulaşamıyor. Bağlantı kurulana kadar bekleyecekler.
skill_unreadable = Bu beceri şu anda okunamıyor.
    .help = Yeniden deneyin.
spending_not_checked = { -cortexkit } harcama sınırlarınızı şu anda kontrol edemediği için hiçbir şey başlatılmadı.
    .help = Birkaç dakika sonra yeniden deneyin.
spending_unsettled = { -spending-tracker } şimdiye kadarki harcamalarınızı hâlâ topluyor, bu yüzden hiçbir şey başlatılmadı.
    .help = Bir dakika sonra yeniden deneyin.
starts_failed = { -agent-coordination } birkaç kez başlatılamadı, bu yüzden yalnızca okuyor ve hiçbir şeyi değiştirmiyor.
    .help = Daha yeni bir sürüm yükleyin veya { -cortexkit } kendini denetlesin.
switch_check_stalled = Bu Fonso için bellek denetimi bir saat içinde bitmedi, bu yüzden hiçbir şey değişmedi.
    .help = Daha sonra yeniden deneyin.
switch_not_enough_space = { $needed ->
        [missing] { $computer ->
            [here] Bu bilgisayarda geçiş için yeterli boş disk alanı yok. Hiçbir şey taşınmadı.
            [unnamed] O bilgisayarda geçiş için yeterli boş disk alanı yok. Hiçbir şey taşınmadı.
           *[other] { $computer } bilgisayarında geçiş için yeterli boş disk alanı yok. Hiçbir şey taşınmadı.
        }
       *[other] { $free ->
            [missing] { $computer ->
                [here] Bu bilgisayarda geçiş için yeterli boş disk alanı yok. Hiçbir şey taşınmadı.
                [unnamed] O bilgisayarda geçiş için yeterli boş disk alanı yok. Hiçbir şey taşınmadı.
               *[other] { $computer } bilgisayarında geçiş için yeterli boş disk alanı yok. Hiçbir şey taşınmadı.
            }
           *[other] { $computer ->
                [here] Geçiş için { $needed } boş disk alanı gerekiyor, bu bilgisayarda ise { $free } boş alan var. Hiçbir şey taşınmadı.
                [unnamed] Geçiş için { $needed } boş disk alanı gerekiyor, o bilgisayarda ise { $free } boş alan var. Hiçbir şey taşınmadı.
               *[other] Geçiş için { $needed } boş disk alanı gerekiyor, { $computer } bilgisayarında ise { $free } boş alan var. Hiçbir şey taşınmadı.
            }
        }
    }
    .help = Biraz yer açıp yeniden deneyin.
switch_part_not_understood = { $module }, bu { -cortexkit } sürümünün okuyamadığı bir yanıt verdi.
    .help = { -cortexkit } yazılımını güncelleyip yeniden deneyin.
switch_part_refused = { $module }, başka programa geçişin bir adımını reddetti.
switch_part_silent = { $module }, on dakika boyunca yanıt vermedi, bu yüzden başka programa geçiş durdu.
    .help = { $module } bölümünün çalıştığını kontrol edip yeniden deneyin.
switch_saving_stalled = Bu Fonso için eski mesajların kaydedilmesi bir saat boyunca ilerlemedi, bu yüzden hiçbir şey değişmedi.
    .help = Daha sonra yeniden deneyin.
switch_stopped = Başka programa geçiş tamamlanmadan durdu.
    .help = Daha sonra yeniden deneyin.
switch_summary_spend_limit = { $resets ->
        [missing] Geçiş için önce Fonsonun sohbetinin özetlenmesi gerekiyordu, ancak bir harcama sınırına ulaşıldı. Hiçbir şey taşınmadı.
       *[other] Geçiş için önce Fonsonun sohbetinin özetlenmesi gerekiyordu, ancak bir harcama sınırına ulaşıldı. Hiçbir şey taşınmadı. Sınırın sıfırlanacağı zaman: { $resets }.
    }
    .help = Geçişi yeniden başlatmadan önce sınırı yükseltin veya sıfırlanmasını bekleyin.
switch_summary_stalled = Bu sohbetin özeti bir saat boyunca ilerlemedi, bu yüzden hiçbir şey değişmedi.
    .help = Daha sonra yeniden deneyin.
switch_turn_paused = Bu Fonso bir yanıtın ortasında ve o yanıt duraklatılmış.
    .help = O yanıtı durdurup yeniden deneyin.
switch_turn_too_long = Bu Fonso 15 dakika sonra hâlâ yanıt yazıyordu, bu yüzden hiçbir şey değişmedi.
    .help = Yanıt bitince yeniden deneyin.
switch_turn_waits_for_limit = Bu Fonso bir yanıtın ortasında ve o yanıt, hesabın sınırının sıfırlanmasını bekliyor.
    .help = O yanıtı durdurup yeniden deneyin.
switch_turn_waits_for_sign_in = Bu Fonso bir yanıtın ortasında ve o yanıt, yeniden oturum açmanızı bekliyor.
    .help = Oturum açın veya o yanıtı durdurun. Sonra yeniden deneyin.
switch_turn_waits_for_spending = Bu Fonso bir yanıtın ortasında ve o yanıt, bir harcama sınırıyla ilgili kararınızı bekliyor.
    .help = Kararınızı verin veya o yanıtı durdurun. Sonra yeniden deneyin.
task_cost_declined = Sonraki adımın maliyetini onaylamadığınız için görev durdu.
task_goes_on_without_extra_cost = Harcama sınırına ulaşıldığı için görev ek ücret gerektirmeyen bir modelle devam ediyor. Bir şey yapmanız gerekmiyor.
task_waits_for_model = { $waits_for ->
    [missing] Görev bir model bekliyor.
    [paid_choice] Görev, kullanım başına ücret alınan bir anahtarla ilgili kararınızı bekliyor.
    [concurrency_full] Model, hesabın izin verdiği sayıda görevi zaten aynı anda yürüttüğü için bu görev bekliyor.
    [routing_outage] { -ai-model-routing } yanıt vermediği için görev bekliyor.
   *[other] Görev bir model bekliyor.
}

work_waits_for_paid_choice = İş, kullanım başına ücret alınan bir anahtarla ilgili kararınızı bekliyor.
work_waits_for_paid_choice_more = Bu işi yapabilecek tek model, her kullanımında ücret ödediğiniz bir anahtar gerektiriyor. “Oturumlar ve anahtarlar” sayfasında Fonsoların bu anahtarı kullanıp kullanamayacağına karar verin. Onay vermediğiniz sürece iş bekleyecek.

task_account_used_up = Bu görevin kullandığı hesabın sınırı doldu.
    .help = Görev, sınır sıfırlanınca veya başka bir modelle sürdürülebilir.
task_changed_at_start = Bu görev, modeli seçilirken değiştirildiği için başlamadı.
    .help = Görevi veren Fonso ile konuşup yeniden başlatmasını isteyin.
task_cost_changed = Bu görevin tutabileceği para onaydan sonra değişti, bu yüzden görev bir sonraki adımdan önce durdu.
    .help = Görevi veren Fonso ile konuşup yeniden başlatmasını isteyin. Tutar o zaman yeniden kontrol edilir.
task_ended_without_result = Bu görev bir hatayla bitti ve hiçbir sonuç vermedi.
task_failed = Bu görev bir hatayla bitti.
task_files_not_copied = Bu görevin dosyaları kopyalanamadı.
task_folder_failed = Projenin bu görev için gereken kopyası hazırlanamadı.
task_folder_unsaved = Biten bir görevin klasörü kaydedilemedi. Klasör olduğu yerde duruyor.
    .help = Diskte boş yer olduğunu kontrol edin.
task_never_answered = Bu görev başladı, ama hiç yanıt vermedi.
    .help = Görevi veren Fonso ile konuşup yeniden başlatmasını isteyin.
task_never_started = Talimatları ulaşmadığı için bu görev hiç başlamadı.
    .help = Görevi veren Fonso ile konuşup yeniden başlatmasını isteyin.
task_next_message_lost = Sonraki talimatları ulaşmadığı için bu görev ilerlemedi.
    .help = Görevi veren Fonso ile konuşup yeniden başlatmasını isteyin. Görev, kaydedilmiş çalışmadan devam eder.
task_program_too_old = Bu görevi yürüten program, görev için gerekeni yapamıyor.
    .help = { -cortexkit } yazılımını güncelleyin, sonra görevi veren Fonso ile konuşup yeniden başlatmasını isteyin.
task_program_unreachable = Bu görevi yürüten programa ulaşılamadı.
    .help = Programın çalıştığını kontrol edin, sonra görevi veren Fonso ile konuşup yeniden başlatmasını isteyin.
task_refused_by_program = Bu görevi yürüten program görevi reddetti.
task_refused_by_provider = { $company ->
        [missing] Bu modelin kuralları bu görevi durdurdu.
       *[other] { $company } kuralları bu görevi durdurdu.
    }
    .help = Görevi başka sözcüklerle veya başka bir modelle isteyin.
task_run_failed = Modelin bu görevdeki çalışması bir hatayla bitti.
task_stayed_paused = Bu görev duraklatıldı ve bir daha ilerlemedi.
    .help = Görevi veren Fonso ile konuşup yeniden başlatmasını isteyin.
task_stopped_from_outside = Bu görevi durduran, görevi veren Fonso değil. Örneğin bir yeniden başlatma olabilir.
    .help = Görevi veren Fonso ile konuşup yeniden başlatmasını isteyin.
task_went_on_elsewhere = Bu görevin kullandığı hesabın sınırı doldu, bu yüzden iş başka bir modelle sürdü.
time_already_over = Bu zaman çoktan geçti.
    .help = Daha sonraki bir zaman seçin.
too_many_chats = { $most ->
        [one] Bir seferde en fazla { $most } sohbet içe aktarılabilir.
       *[other] Bir seferde en fazla { $most } sohbet içe aktarılabilir.
    }
    .help = Sohbetleri daha küçük gruplar hâlinde içe aktarın.
too_many_skills_at_hand = { $most ->
        [one] Bir Fonso için en fazla { $most } beceri sabitlenebilir.
       *[other] Bir Fonso için en fazla { $most } beceri sabitlenebilir.
    }
    .help = Bazılarını sabitlemek yerine, gerektiğinde aranacak şekilde ayarlayın.
tools_with_same_name = { $tool ->
        [missing] İki aracın adı aynı, bu yüzden ikisi birden açık olamaz.
       *[other] İki aracın adı da { $tool }, bu yüzden ikisi birden açık olamaz.
    }
    .help = Birini kapatın.
turn_failed = Son yanıt bir hatayla bitti.
    .help = Devam etmek için yeniden yazın.
turn_running = Bir yanıt yazılıyor.
    .help = Yanıt bitince yeniden deneyin.
updates_waiting = { -agent-coordination } bölümünden gelen yenilikler yavaş iletiliyor, bu yüzden uygulamalar ve diğer bilgisayarlarınız bir süre eski bilgiler gösterebilir.
upload_damaged = Bu dosya eksik ulaştı.
    .help = Dosyayı yeniden ekleyin.
upload_gone = Dosya artık yok.
    .help = Dosyayı yeniden ekleyin.
wake_fonsos = { $count ->
        [one] Geri yüklemeden sonra bir Fonso uyuyor. Böylece eski işlere öylece devam etmez.
       *[other] Geri yüklemeden sonra { $count } Fonso uyuyor. Böylece eski işlere öylece devam etmezler.
    }
    .help = { $count ->
        [one] Yeniden çalışmasını istediğinizde uyandırın.
       *[other] Yeniden çalışmasını istediğinizde her birini uyandırın.
    }
wakeups_stuck = Otomasyonlar şu anda Fonsolarınızı uyandıramıyor. Uyandırma istekleri saklanıyor.
work_records_differ = { -agent-coordination } bölümünün süren işlerle ilgili kayıtları, kaydedilmiş olanlarla uyuşmuyor.
work_running = { $count ->
        [0] Bu klasörde hâlâ süren görevler var.
        [one] Bu klasörde hâlâ süren bir görev var.
       *[other] Bu klasörde hâlâ süren { $count } görev var.
    }
    .help = İş bitince yeniden deneyin.
worker_ended = Bu görev zaten bitti.
worker_gone = { $computer ->
        [here] Bu görev artık bu bilgisayarda değil.
        [unnamed] Bu görev artık o bilgisayarda değil.
       *[other] Bu görev artık { $computer } bilgisayarında değil.
    }
worker_part_of_plan = Bu görev daha büyük bir planın bir adımı.
    .help = { $fonso ->
        [missing] Planın tamamını, görevi veren Fonso duraklatabilir veya durdurabilir.
        [unnamed] Planın tamamını, görevi veren Fonso duraklatabilir veya durdurabilir.
       *[other] Planın tamamını { $fonso } duraklatabilir veya durdurabilir.
    }
worker_waits_for_fonso = { $fonso ->
        [missing] Bu görevi yalnızca onu veren Fonso yeniden başlatabilir.
        [unnamed] Bu görevi yalnızca onu veren Fonso yeniden başlatabilir.
       *[other] Bu görevi yalnızca { $fonso } yeniden başlatabilir.
    }
    .help = Bunu Fonso ile sohbette isteyin.
worker_without_pause = Bu tür görevler duraklatılamaz.
    .help = Bitmesini bekleyin veya görevi durdurun.
allow = İzin ver
allow_module = { $on } bilgisayarındaki sohbetlerinizde “{ $module }” modülüne izin verilsin mi?
allow_module_more = { $on } bilgisayarındaki sohbetlerinizde “{ $module }” modülüne daha fazlası için izin verilsin mi?
change_given_up = { $fonso }, { $from } programında kalıyor
change_not_possible = { $from } programından { $to } programına geçişten vazgeçildi. { $why ->
        [unknown_chat] { -context-and-memory-manager }, Fonsonun sohbetini tanımıyor, bu yüzden belleği birlikte geçemiyor.
        [memory_moving] Fonsonun belleği zaten aktarılıyor.
        [memory_moved] Fonsonun belleği daha önce başka bir yere aktarılmış.
        [busy] Fonsonun sohbeti başka bir işle meşguldü. Daha sonra yeniden deneyin.
        [needs_an_answer] Belleğin de geçebilmesi için Fonsonun sohbette bir kez yanıt vermesi gerekiyor. Bir mesaj gönderip yeniden deneyin.
        [memory_behind] En yeni mesajlar henüz Fonsonun belleğinde değil. Birkaç dakika sonra yeniden deneyin.
        [summaries_off] Fonsonun sohbetinde özetler kapalı, bu yüzden belleği birlikte geçemiyor.
        [other_change_open] Fonsonun sohbetinde başka bir değişiklik hâlâ açık.
        [no_cut] Sohbet geçmişi şu anda güvenle bölünemiyor. Fonsonun bir sonraki yanıtından sonra yeniden deneyin.
        [no_history] Fonsonun sohbetinde henüz geçmiş yok, bu yüzden aktarılacak bir şey de yok.
        [memory_not_ready] Fonsonun belleği 15 dakika içinde hazır olmadı. Daha sonra yeniden deneyin.
        [memory_refused] { -context-and-memory-manager }, Fonsonun belleğinde henüz aktarılamayan bir şey buldu.
        [older_messages_differ] Eski mesajların listesi, son geçişteki listeyle uyuşmuyor. Bir güncelleme gelmeden yeniden denemek işe yaramaz.
        [older_messages_not_saved] { $from }, eski mesajları henüz { $to } için kaydedemiyor.
        [older_messages_not_read] { $to }, eski mesajları henüz okuyamıyor. { -cortexkit } yazılımını güncelleyip yeniden deneyin.
        [not_enough_space] { $computer ->
            [here] Bu bilgisayarda yeterli boş disk alanı yok. Biraz yer açıp yeniden deneyin.
            [unnamed] Bilgisayarlarınızdan birinde yeterli boş disk alanı yok. Biraz yer açıp yeniden deneyin.
           *[other] { $computer } bilgisayarında yeterli boş disk alanı yok. Biraz yer açıp yeniden deneyin.
        }
        [memory_left_behind] Fonsonun belleği { $to } programına ulaşmadı. Yeniden deneyin. Yine orada durursa { $from } için bir güncelleme gerekiyor.
        [spending_limit] Geçiş için önce Fonsonun sohbetinin özetlenmesi gerekiyordu, ancak bir harcama sınırına ulaşıldı. Sınırı yükseltin veya sınır sıfırlandığında tekrar deneyin.
       *[other] Hiçbir şey aktarılmadı. Ayrıntılar Fonsonun sayfasında.
    }
change_part_failed = { $how ->
        [refused] { $module }, { $to } programına geçişin bir adımını reddetti, bu yüzden hiçbir şey aktarılmadı.
        [silent] { $module } on dakika boyunca yanıt vermedi. Bu yüzden { $to } programına geçişten vazgeçildi ve hiçbir şey aktarılmadı.
       *[not_understood] { $module }, bu { -cortexkit } sürümünün okuyamadığı bir yanıt verdi. Bu yüzden { $to } programına geçişten vazgeçildi ve hiçbir şey aktarılmadı.
    }
change_stalled = { $step ->
        [summary] Geçmişin özeti bir saat boyunca ilerlemedi, bu yüzden { $to } programına geçişten vazgeçildi.
        [check] Belleğin kontrolü bir saat içinde bitmedi, bu yüzden { $to } programına geçişten vazgeçildi.
       *[saving] Eski mesajların kaydedilmesi bir saat boyunca ilerlemedi, bu yüzden { $to } programına geçişten vazgeçildi.
    } Daha sonra yeniden deneyin.
change_stuck = { $fonso }, { $to } programına geçerken yarı yolda kaldı
change_stuck_more = Mesajlar, geçiş tamamlanana kadar bekliyor. Neden durduğunu görmek için { $fonso } sayfasını açın ve orada yeniden deneyin.
change_turn_paused = { $why ->
        [limit] Yarım kalan bir yanıt, hesabın sınırının sıfırlanmasını bekliyor. Geçiş ancak bir yanıt bitince başlayabilir. O yanıtı durdurup yeniden deneyin.
        [spending] Yarım kalan bir yanıt, bir harcama sınırıyla ilgili kararınızı bekliyor. Geçiş ancak bir yanıt bitince başlayabilir. Kararınızı verin veya o yanıtı durdurun, sonra yeniden deneyin.
        [sign_in] Yarım kalan bir yanıt, yeniden oturum açmanızı bekliyor. Geçiş ancak bir yanıt bitince başlayabilir. Oturum açın veya o yanıtı durdurun, sonra yeniden deneyin.
       *[other] Bir yanıt duraklatılmış. Geçiş ancak bir yanıt bitince başlayabilir. O yanıtı durdurup yeniden deneyin.
    }
change_turn_too_long = 15 dakika sonra hâlâ yanıt yazılıyordu, bu yüzden { $to } programına geçişten vazgeçildi. Yanıt bitince yeniden deneyin.
change_waits = { $to }, { $fonso } için henüz hazır değil
change_waits_more = Sohbet kaydedildi. { $to } yanıt verir vermez geçiş kendiliğinden devam edecek. Bir şey yapmanız gerekmiyor.
chat_module_gone = { $how ->
        [removed] { $computer ->
            [here] { $module } bu bilgisayardan kaldırıldı
            [unnamed] { $module } bir bilgisayardan kaldırıldı
           *[other] { $module }, { $computer } bilgisayarından kaldırıldı
        }
       *[stopped] { $computer ->
            [here] { $module } bu bilgisayarda kapatıldı
            [unnamed] { $module } bir bilgisayarda kapatıldı
           *[other] { $module }, { $computer } bilgisayarında kapatıldı
        }
    }
chat_module_gone_more = Sohbetleriniz bu modül olmadan devam ediyor. Modülün kontrol edeceği veya değiştireceği her şey artık modele olduğu gibi gidiyor.
chat_module_gone_needed = { $how ->
        [removed] { $computer ->
            [here] { $module } bu bilgisayardan kaldırıldı
            [unnamed] { $module } bir bilgisayardan kaldırıldı
           *[other] { $module }, { $computer } bilgisayarından kaldırıldı
        }
       *[stopped] { $computer ->
            [here] { $module } bu bilgisayarda kapatıldı
            [unnamed] { $module } bir bilgisayarda kapatıldı
           *[other] { $module }, { $computer } bilgisayarında kapatıldı
        }
    }
chat_module_gone_needed_more = { $fonsos ->
        [missing] Bir Fonsonun bu modüle ihtiyacı var ve modül geri gelene kadar onun kontrol ettiği araçları kullanamıyor.
       *[other] { $fonsos } bu modüle ihtiyaç duyuyor ve modül geri gelene kadar onun kontrol ettiği araçları kullanamıyor.
    } Diğer sohbetleriniz bu modül olmadan devam ediyor.
do_not_allow = İzin verme
fonso_admission_wait_notice = { $computer ->
        [here] { $fonsos } şu anda bu bilgisayarda mesaj alamıyor
        [unnamed] { $fonsos } şu anda bilgisayarlarınızdan birinde mesaj alamıyor
       *[other] { $fonsos } şu anda { $computer } bilgisayarında mesaj alamıyor
    }
fonso_admission_wait_notice_more = { $reason ->
        [computer_replaced] Bilgisayarın yerini başka bir bilgisayar aldı. Mesajlar artık orada yanıtlanıyor.
        [residence_pending] Bilgisayarın verileri kopyalandı veya geri yüklendi. Mesajlar, { -cortexkit } orada hangi Fonsoların çalıştığını doğrulayana kadar bekler. Bilgisayarın çevrimiçi olduğundan emin olun. Durum değişmezse güncelleme olup olmadığına bakın.
        [replacement_summary_pending] Bir süre başka bir bilgisayar kullanıldıktan sonra eski bilgisayar yeniden devrede. Mesajlar, { -cortexkit } hangi işlerin yarıda kaldığını belirleyene kadar bekler.
        [folder_not_approved] Veriler bir yedekten geri yüklendi. Mesajlar, proje klasörü bilgisayarda onaylanana kadar bekler. Klasörü onaylayın veya şu anki konumunu seçin.
        [restored_chat_pending] { -cortexkit }, geri yüklenen sohbeti onu yürüten programla birlikte kontrol ederken mesajlar bekler.
       *[restored_chat_missing] Sohbet bilgisayarda yok ve sohbet olmadan kimse yanıt veremez. Sohbeti içeren bir yedeği geri yükleyin veya iş için yeni bir Fonso işe alın.
    }
fonso_chat_missing = { $fonso } için sohbet yedekte yok.
fonso_chat_missing_more = Panosu, işleri ve mesajları burada, ama sohbeti olmadan yanıt veremez. Sohbetin içinde olduğu başka bir yedeği geri yükleyin veya işi için yeni bir Fonso işe alın.
fonso_chat_takes_no_changes = { $fonso } artık yeni talimat ve araç alamıyor
fonso_chat_takes_no_changes_more = CortexKit bir ayarı değiştirdi. Bu ayar sohbetin başında belirleniyor ve o sohbet için sonradan değiştirilemiyor. { $fonso } eskisi gibi çalışmaya devam ediyor. Yeni ayarın geçerli olması için bu Fonsoyu başka bir programa taşıyın. Orada yeni bir sohbet başlar ve önceki sohbetin geçmişi korunur.
fonso_chat_not_started = { $fonso } için sohbet başlamadı
fonso_chat_not_started_more = Bekleyen mesajlar saklanıyor. Bir saat içinde yeniden denenecek. Modeli veya proje klasörünü değiştirirseniz hemen denenir.
fonso_chat_refuses_messages = { $fonso } için sohbet mesajları reddediyor
fonso_chat_refuses_messages_more = { $waiting ->
        [1] Bekleyen mesaj saklanıyor.
       *[other] Bekleyen { $waiting } mesajın hepsi saklanıyor.
    } Sohbeti yürüten program yeniden başlayınca veya { $fonso } için ayarları değiştirdiğinizde yeniden denenecek.
fonso_files_kept = { $computer ->
        [here] { $fonso } adlı Fonsonun kendi dosyaları hâlâ bu bilgisayarda
        [unnamed] { $fonso } adlı Fonsonun kendi dosyaları hâlâ bir bilgisayarda
       *[other] { $fonso } adlı Fonsonun kendi dosyaları hâlâ { $computer } bilgisayarında
    }
fonso_files_kept_more = { $fonso } emekli edildi, ama dosyaları silinmedi. Dosyaların bulunduğu klasör: { $folder }. Saklamak istediklerinizi kopyalayın. Sonra klasörü silebilirsiniz.
fonso_files_stayed = { $computer ->
        [here] { $fonso } taşındı, kendi dosyaları bu bilgisayarda kaldı
        [unnamed] { $fonso } taşındı, kendi dosyaları eski bilgisayarda kaldı
       *[other] { $fonso } taşındı, kendi dosyaları { $computer } bilgisayarında kaldı
    }
fonso_files_stayed_more = Dosyaların bulunduğu klasör: { $folder }. Gerekenleri yeni bilgisayara kopyalayın. Hangi klasörde çalıştığını orada { $fonso } ile sohbet ederek öğrenin.
fonso_files_left_more = Tüm dosyalar hâlâ şu klasörde: { $folder }. { $count ->
        [1] Atlanan dosya: { $files }
       *[other] { $count } dosya atlandı: { $files }
    }
fonso_files_not_archived = { $how ->
        [all] { $fonso } arşivlendi, kendi dosyaları arşive alınmadı
       *[some] { $fonso } arşivlendi, kendi dosyalarının bir kısmı arşive alınmadı
    }
fonso_files_not_archived_more = Dosyalar hâlâ şu klasörde: { $folder }. Arşivleme işlemi dosyaları silmez.
fonso_files_not_written = { $computer ->
        [here] { $fonso } taşındı, ama kendi dosyalarının bir kısmı bu bilgisayara kaydedilemedi
        [unnamed] { $fonso } taşındı, ama kendi dosyalarının bir kısmı yeni bilgisayara kaydedilemedi
       *[other] { $fonso } taşındı, ama kendi dosyalarının bir kısmı { $computer } bilgisayarına kaydedilemedi
    }
fonso_files_not_written_more = Tüm dosyalar, { $fonso } adlı Fonsonun geldiği bilgisayarda hâlâ duruyor. { $count ->
        [1] Atlanan dosya: { $files }
       *[other] { $count } dosya atlandı: { $files }
    }
fonso_files_stayed_some = { $computer ->
        [here] { $fonso } taşındı, kendi dosyalarının bir kısmı bu bilgisayarda kaldı
        [unnamed] { $fonso } taşındı, kendi dosyalarının bir kısmı eski bilgisayarda kaldı
       *[other] { $fonso } taşındı, kendi dosyalarının bir kısmı { $computer } bilgisayarında kaldı
    }
fonso_folder_not_approved = { $fonso }, klasörünü onaylamanızı bekliyor
fonso_folder_not_approved_more = { $waiting ->
        [1] Bekleyen mesaj saklanıyor.
       *[other] Bekleyen { $waiting } mesajın hepsi saklanıyor.
    } Klasörü projesinde onaylar onaylamaz hepsi gönderilecek.
fonso_gets_no_messages = { $fonso } mesajları alamıyor
fonso_gets_no_messages_more = Sohbeti yürüten program mesajları sürekli reddediyor. { $waiting ->
        [1] Bekleyen mesaj saklanıyor ve yeniden deneniyor.
       *[other] Bekleyen { $waiting } mesajın hepsi saklanıyor ve yeniden deneniyor.
    }
fonso_messages_on_hold = { $fonso } için gelen mesajlar bekletiliyor
fonso_messages_on_hold_more = Sohbeti yürüten program mesajları reddetti ve yeniden denemek işe yaramıyor. { $waiting ->
        [1] Bekleyen mesaj saklanıyor.
       *[other] Bekleyen { $waiting } mesajın hepsi saklanıyor.
    } Sohbet yeniden kurulunca hepsi gönderilecek, örneğin { $fonso } başka bir programa geçince.
fonso_needs_sign_in = { $fonso } için oturum açmanız gerekiyor
fonso_needs_sign_in_more = { $computer ->
        [here] Bir { $company } modeli kullanıyor, ama bu bilgisayarda { $company } için açık oturum yok.
        [unnamed] Bir { $company } modeli kullanıyor, ama o bilgisayarda { $company } için açık oturum yok.
       *[other] Bir { $company } modeli kullanıyor, ama { $computer } bilgisayarında { $company } için açık oturum yok.
    } Oturum açın veya başka bir model seçin. Mesajlar o zamana kadar bekliyor.
fonso_needs_spending_check = { $fonso }, maliyetin yeniden kontrol edilmesini bekliyor
fonso_needs_spending_check_more = Önceki onay artık bu işe uymuyor, bu yüzden hiçbir şey gönderilmedi. Devam etmek için { $fonso } ile sohbete yazın. Maliyet o zaman yeniden kontrol edilir.
fonso_runs_again = { $fonso } yeniden çalışıyor, bekleyen mesajlar gönderiliyor
fonso_turns_fail = { $count ->
        [1] { $fonso } yanıt veremiyor: son yanıt bir hatayla bitti
       *[other] { $fonso } yanıt veremiyor: son { $count } yanıt hatayla bitti
    }
fonso_turns_fail_more = Başlangıç: { $since }. Bir yanıt yeniden başarılı olana kadar mesajlar bekliyor.
fonso_waits_for_answer = { $fonso } cevabınızı bekliyor (geçen süre: { $waited })
fonso_waits_for_module = { $fonso }, sohbetlerinde izin vermediğiniz { $module } modülünü bekliyor
fonso_waits_for_module_more = Orada izin verin veya { $fonso } için başka bir persona seçin.
fonso_without_account = { $fonso } çalışamıyor, çünkü modeli için boş hesap yok
fonso_without_account_more = Mesajlar saklanıyor. Bir hesap boşalınca veya başka bir model seçtiğinizde hemen gönderilecek.
fonsos_reported_elsewhere = { $computer ->
        [here] Bu bilgisayardaki birkaç Fonso aynı anda başka bir bilgisayarda göründü
        [unnamed] Bir bilgisayardaki birkaç Fonso aynı anda başka bir bilgisayarda göründü
       *[other] { $computer } bilgisayarındaki birkaç Fonso aynı anda başka bir bilgisayarda göründü
    }
fonsos_reported_elsewhere_more = Bu olağan bir taşınma değil, bu yüzden hiçbirinin sohbeti sonlandırılmadı. Her birinin nerede çalıştığını kendi sayfasında görebilirsiniz. Biri gerçekten taşındıysa, taşınma bitince { -agent-coordination } bölümünü yeniden başlatın.
fonsos_without_chat = { $fonsos } yanıt veremiyor, çünkü o zamandan sonra katıldılar. Onları emekli edip yeniden işe alın.
hire_again_approve = Personanın yükledikleri değişmiş olsa da { $name } işe alınsın mı?
hire_changed = Personanın yükledikleri ilk onayınızdan sonra değişti, bu yüzden işe alma yeni bir onay bekliyor.
hire_fonso = { $name } adlı yeni bir Fonso işe alınsın mı?
hire_lives_on = Yeni Fonso { $on } bilgisayarında çalışacak. Bunu öneren Fonso da o bilgisayarda.
hire_model = Model: { $model }.
hire_persona = Persona: { $persona }.
hire_program = Program: { $program }.
hire_purpose = Amaç:
hire_starts_in = Başlayacağı klasör: { $folder }.
hire_tag = Etiket: { $tag }.
hire_workspace_head = { $name } adlı yeni bir çalışma alanı sorumlusu işe alınsın mı?
hook_answer_add = Modelin yanıtlarını okuyabilir ve onlara metin ekleyebilir.
hook_answer_read = Modelin yanıtlarını okuyabilir.
hook_call_ask = Bir araç çağrısı çalışmadan önce size sorabilir.
hook_call_change = Bir araç çağrısını, çalışmadan önce değiştirebilir.
hook_call_stop = Bir araç çağrısını, çalışmadan önce durdurabilir.
hook_message_add = Mesajlarınızı okuyabilir ve onlara metin ekleyebilir.
hook_message_change = Mesajlarınızı okuyabilir ve model görmeden önce değiştirebilir.
hook_message_read = Mesajlarınızı okuyabilir.
hook_new = Yeni:
hook_only_count = Yalnızca { $count } araç için.
hook_only_tools = Yalnızca şunlar için: { $tools }.
hook_result_add = Araçların döndürdüğü sonuçları okuyabilir ve onlara metin ekleyebilir.
hook_result_change = Araçların döndürdüğü sonuçları okuyabilir ve model veya bir program görmeden önce değiştirebilir.
hook_result_read = Araçların döndürdüğü sonuçları okuyabilir.
hook_tools = { $what ->
        [call_stop] Durdurabileceği araç çağrıları
        [call_ask] Size sorabileceği araç çağrıları
        [call_change] Değiştirebileceği araç çağrıları
        [result_change] Sonuçlarını okuyup değiştirebileceği araçlar
        [result_add] Sonuçlarını okuyup metin ekleyebileceği araçlar
       *[result_read] Sonuçlarını okuyabileceği araçlar
    }
hook_until_removed = Bu izin, { $on } bilgisayarındaki tüm Fonsolarınız ve onların verdiği işler için geçerli. Siz İzinler sayfasında geri alana kadar sürer.
hook_waits_calls = Modül çalışmıyorsa bu araç çağrıları çalışmaz.
hook_waits_messages = Modül çalışmıyorsa mesajlarınız gönderilemez.
hook_waits_results = Modül çalışmıyorsa model, bu araçların sonuçlarını alamaz.
import_brought_nothing = { $chats ->
        [0] Aktarılamadı: projelerinizin bellek kayıtları ve notları
        [1] Sohbet aktarılamadı
       *[other] { $chats } sohbetin hiçbiri aktarılamadı
    }
import_brought_nothing_more = { $again ->
        [yes] Nedenini içe aktarma sayfasında görüp yeniden deneyin.
       *[no] Nedenini içe aktarma sayfasında görebilirsiniz.
    }
import_finished = { $computer ->
        [here] { $chats ->
            [0] Artık burada: projelerinizin bellek kayıtları ve notları
            [1] Sohbet artık burada
           *[other] { $chats } sohbetin hepsi artık burada
        }
        [unnamed] { $chats ->
            [0] Aktarıldı: projelerinizin bellek kayıtları ve notları
            [1] Sohbet aktarıldı
           *[other] { $chats } sohbetin hepsi aktarıldı
        }
       *[other] { $chats ->
            [0] Artık { $computer } bilgisayarında: projelerinizin bellek kayıtları ve notları
            [1] Sohbet artık { $computer } bilgisayarında
           *[other] { $chats } sohbetin hepsi artık { $computer } bilgisayarında
        }
    }
import_finished_in_part = { $chats } sohbetten { $ready } tanesi aktarıldı
import_finished_in_part_more = { $again ->
        [yes] Diğerlerinin neden kaldığını içe aktarma sayfasında görüp onları yeniden deneyin.
       *[no] Diğerlerinin neden kaldığını içe aktarma sayfasında görebilirsiniz.
    }
import_finished_more = Bu projelerdeki her Fonso bu bellek kayıtlarını ve notları kullanabilir.
import_long_chats = Uzun bir sohbetin tüm mesajlarının görünmesi birkaç dakika sürebilir.
import_projects_failed = { $projects ->
        [1] Bir projenin bellek kayıtları ve notları aktarılamadı.
       *[other] { $projects } projenin bellek kayıtları ve notları aktarılamadı.
    }
import_projects_in_part = Bellek kayıtları ve notları aktarılan projeler: { $ready } / { $projects }
import_projects_missing = { $computer ->
        [here] { $chats ->
            [1] Sohbet artık burada, ama eksik kalanlar var
           *[other] { $chats } sohbetin hepsi artık burada, ama eksik kalanlar var
        }
        [unnamed] { $chats ->
            [1] Sohbet aktarıldı, ama eksik kalanlar var
           *[other] { $chats } sohbetin hepsi aktarıldı, ama eksik kalanlar var
        }
       *[other] { $chats ->
            [1] Sohbet artık { $computer } bilgisayarında, ama eksik kalanlar var
           *[other] { $chats } sohbetin hepsi artık { $computer } bilgisayarında, ama eksik kalanlar var
        }
    }
import_see_why = { $again ->
        [yes] Nedenini içe aktarma sayfasında görüp orada yeniden deneyin.
       *[no] Nedenini içe aktarma sayfasında görebilirsiniz.
    }
install_persona = Persona { $name } { $version }:
install_persona_needed = Persona { $name } { $version } (başka bir persona bunun üzerine kurulu):
install_role = Yardımcı ajan rolü { $name } { $version }:
install_skill = Beceri { $name } { $version }:
message_delivered_late = { $fonso } için yazdığınız mesaj aslında ulaşmış
message_delivered_late_more = { $computer ->
        [here] { $to ->
            [missing] Diğer bilgisayar mesajı zamanında almış, bu bilgisayar bunu ancak şimdi öğrendi.
            [unnamed] Diğer bilgisayar mesajı zamanında almış, bu bilgisayar bunu ancak şimdi öğrendi.
           *[other] { $to } mesajı zamanında almış, bu bilgisayar bunu ancak şimdi öğrendi.
        }
        [unnamed] { $to ->
            [missing] Diğer bilgisayar mesajı zamanında almış, mesajı ileten bilgisayar ise bunu ancak şimdi öğrendi.
            [unnamed] Diğer bilgisayar mesajı zamanında almış, mesajı ileten bilgisayar ise bunu ancak şimdi öğrendi.
           *[other] { $to } mesajı zamanında almış, mesajı ileten bilgisayar ise bunu ancak şimdi öğrendi.
        }
       *[other] { $to ->
            [missing] Diğer bilgisayar mesajı zamanında almış, { $computer } ise bunu ancak şimdi öğrendi.
            [unnamed] Diğer bilgisayar mesajı zamanında almış, { $computer } ise bunu ancak şimdi öğrendi.
           *[other] { $to } mesajı zamanında almış, { $computer } ise bunu ancak şimdi öğrendi.
        }
    } Yeniden göndermeyin.
message_not_delivered = Mesajınız { $fonso } adlı Fonsoya ulaşmadı
message_not_delivered_file = { $to ->
        [missing] { $fonso } başka bir bilgisayarda çalışıyor ve dosyalı bir mesaj oraya henüz iletilemiyor.
        [unnamed] { $fonso } başka bir bilgisayarda çalışıyor ve dosyalı bir mesaj oraya henüz iletilemiyor.
       *[other] { $fonso }, { $to } bilgisayarında çalışıyor ve dosyalı bir mesaj oraya henüz iletilemiyor.
    } Mesajı bunun yerine Alfonso uygulamasında, { $fonso } ile olan sohbetinizde gönderin.
message_not_delivered_long = { $to ->
        [missing] { $fonso } başka bir bilgisayarda çalışıyor ve mesajınız oraya iletilemeyecek kadar uzun.
        [unnamed] { $fonso } başka bir bilgisayarda çalışıyor ve mesajınız oraya iletilemeyecek kadar uzun.
       *[other] { $fonso }, { $to } bilgisayarında çalışıyor ve mesajınız oraya iletilemeyecek kadar uzun.
    } Mesajı bölün veya Alfonso uygulamasında, { $fonso } ile olan sohbetinizde gönderin.
message_not_delivered_offline = { $to ->
        [missing] { $fonso } başka bir bilgisayarda çalışıyor ve o bilgisayara { $waited } boyunca ulaşılamadı.
        [unnamed] { $fonso } başka bir bilgisayarda çalışıyor ve o bilgisayara { $waited } boyunca ulaşılamadı.
       *[other] { $fonso }, { $to } bilgisayarında çalışıyor ve o bilgisayara { $waited } boyunca ulaşılamadı.
    } { $to ->
        [missing] O bilgisayar açılınca mesajınızı yeniden gönderin.
        [unnamed] O bilgisayar açılınca mesajınızı yeniden gönderin.
       *[other] { $to } bilgisayarı açılınca mesajınızı yeniden gönderin.
    }
module = Modül
module_as_before_until_answer = Siz cevap verene kadar { $module } yalnızca daha önce izin verdiklerinizi yapar.
module_unused_until_answer = Siz cevap verene kadar { $module } hiçbir sohbette kullanılmaz.
move_unconfirmed = { $to ->
        [missing] { $fonso } için başka bir bilgisayara taşınma tamamlanmadı
        [unnamed] { $fonso } için başka bir bilgisayara taşınma tamamlanmadı
       *[other] { $fonso } için { $to } bilgisayarına taşınma tamamlanmadı
    }
move_unconfirmed_more = Fonso artık orada çalışıyor, ama o bilgisayar tüm verilerin ulaştığını henüz doğrulamadı. { $computer ->
        [here] Buradaki kopya olduğu gibi kalıyor.
        [unnamed] Eski bilgisayardaki kopya olduğu gibi kalıyor.
       *[other] { $computer } bilgisayarındaki kopya olduğu gibi kalıyor.
    }
program = Program
program_takes_no_messages = { $module } mesajları almıyor
program_takes_no_messages_more = { $fonsos } için gelen mesajlar { $stuck } boyunca iletilemedi. Mesajlar bekliyor ve sorun düzelince ulaşacak.
project_folder_gone = Bazı sohbetler projelerinin klasörünü kaybetti
project_folder_gone_more = { $folder } klasörü projesinden çıkarıldı ve yerine başka bir klasör gelmedi. Orada çalışan Fonsolar ve hızlı sohbetler bekliyor. Devam edebilmeleri için bu klasörü projeye yeniden ekleyin.
records_set_back = { -cortexkit } kayıtları daha eski bir zamana ait
records_set_back_more = Şu iki zaman arasında olanlar eksik: { $from } ve { $to }. Mesajlar kaybolmuş veya iki kez ulaşmış olabilir, bitmiş işler bitmemiş görünebilir ve cevapladığınız sorular yeniden açık.
retire_fonso = İşe alınmış Fonso { $fonso } emekli edilsin mi?
retire_means = Emekliliğin geri dönüşü yok. Fonsonun sohbeti silinir, işleri durur ve soruları kapanır. Bu yüzden sohbetten hâlâ ihtiyaç duyduklarınızı önce kaydedin.
room_copy_removed = { $computer ->
        [here] “{ $room }” odası artık bu bilgisayarda yok: kopyası yeniden oluşturulamadı
        [unnamed] “{ $room }” odası artık bir bilgisayarda yok: kopyası yeniden oluşturulamadı
       *[other] “{ $room }” odası artık { $computer } bilgisayarında yok: kopyası yeniden oluşturulamadı
    }
room_flows_again = Mesajlar yeniden iletiliyor.
room_gets_nothing = { $computer ->
        [here] “{ $room }” odasına artık diğer bilgisayarlarınızdan mesaj gelmiyor
        [unnamed] “{ $room }” odasına artık mesaj gelmiyor: bir bilgisayar diğerlerinden mesaj alamıyor
       *[other] “{ $room }” odasına artık mesaj gelmiyor: { $computer } diğer bilgisayarlarınızdan mesaj alamıyor
    }
room_holds_posts = “{ $room }” odasındaki mesajlar bekletiliyor
room_holds_posts_more = On dakikadır bazı üyelerin hangi bilgisayarda olduğu bilinmiyor. Bu belli olur olmaz mesajlar gönderilecek.
room_only_here = { $computer ->
        [here] “{ $room }” odası artık yalnızca bu bilgisayarda, tüm geçmişiyle birlikte
        [unnamed] “{ $room }” odası artık yalnızca tek bir bilgisayarda, tüm geçmişiyle birlikte
       *[other] “{ $room }” odası artık yalnızca { $computer } bilgisayarında, tüm geçmişiyle birlikte
    }
room_only_here_more = Odadaki yeni mesajlar artık diğer bilgisayarlarınıza ulaşmıyor.
room_partly_rebuilt = { $computer ->
        [here] “{ $room }” odası bu bilgisayarda yalnızca kısmen yeniden oluşturuldu
        [unnamed] “{ $room }” odası bir bilgisayarda yalnızca kısmen yeniden oluşturuldu
       *[other] “{ $room }” odası { $computer } bilgisayarında yalnızca kısmen yeniden oluşturuldu
    }
room_partly_rebuilt_more = { $before ->
        [missing] Geri gelen mesaj sayısı: { $back }.
       *[other] Geri gelen mesaj sayısı: { $before } mesajdan { $back }.
    } { $computer ->
        [here] Diğerleri bu bilgisayarda artık okunamıyor.
        [unnamed] Diğerleri o bilgisayarda artık okunamıyor.
       *[other] Diğerleri { $computer } bilgisayarında artık okunamıyor.
    }
room_paused_damaged = “{ $room }” odası duraklatıldı
room_paused_damaged_more = Başka bir bilgisayardan gelen bir mesaj bozulmuş, ondan sonrakiler bekliyor.
room_posts_carried = { $computer ->
        [here] Yalnızca bu bilgisayarda olan mesajlar artık diğer bilgisayarlarınızda da var.
        [unnamed] Yalnızca o bilgisayarda olan mesajlar artık diğer bilgisayarlarınızda da var.
       *[other] Yalnızca { $computer } bilgisayarında olan mesajlar artık diğer bilgisayarlarınızda da var.
    }
room_rebuilt = { $computer ->
        [here] “{ $room }” odası bu bilgisayarda yeniden oluşturuldu
        [unnamed] “{ $room }” odası bir bilgisayarda yeniden oluşturuldu
       *[other] “{ $room }” odası { $computer } bilgisayarında yeniden oluşturuldu
    }
room_rebuilt_more = Bilgisayarlarınızın paylaştığı tüm mesajlar içinde.
room_still_damaged = { $computer ->
        [here] “{ $room }” odası bu bilgisayarda hâlâ bozuk
        [unnamed] “{ $room }” odası bir bilgisayarda hâlâ bozuk
       *[other] “{ $room }” odası { $computer } bilgisayarında hâlâ bozuk
    }
room_still_damaged_more = { $computer ->
        [here] Buradaki mesajlar değişmedi.
        [unnamed] Oradaki mesajlar değişmedi.
       *[other] { $computer } bilgisayarındaki mesajlar değişmedi.
    }
room_why = { $why ->
        [incomplete] Yeniden oluşturmak için gereken mesajların bir kısmı artık diğer bilgisayarlarda yok.
        [gap] Ortak geçmişte bir boşluk var veya aynı odanın iki bilgisayarda farklı sürümleri var.
        [unreadable] Ortak geçmişteki bir mesaj açılamadı veya kaydedilemedi.
       *[not_received] Ortak geçmiş eksik veya okunamaz halde ulaştı.
    }
rooms_not_allowed = { $computer ->
        [here] Bu bilgisayarın ortak odalara girme izni yok
        [unnamed] Bir bilgisayarınızın ortak odalara girme izni yok
       *[other] { $computer } bilgisayarının ortak odalara girme izni yok
    }
rooms_not_allowed_more = Oradaki ortak odalara diğer bilgisayarlardan mesaj gelmiyor.
rooms_paused_identity = { $computer ->
        [here] Ortak odalar bu bilgisayarda duraklatıldı
        [unnamed] Ortak odalar bir bilgisayarda duraklatıldı
       *[other] Ortak odalar { $computer } bilgisayarında duraklatıldı
    }
rooms_paused_identity_more = { $computer ->
        [here] Odalar bu bilgisayarı başka bir kimlikle tanıyor.
        [unnamed] Odalar o bilgisayarı başka bir kimlikle tanıyor.
       *[other] Odalar { $computer } bilgisayarını başka bir kimlikle tanıyor.
    }
rooms_stuck = { $computer ->
        [here] Ortak odalardaki mesajlar bu bilgisayardan çıkamıyor
        [unnamed] Ortak odalardaki mesajlar bir bilgisayarınızdan çıkamıyor
       *[other] Ortak odalardaki mesajlar { $computer } bilgisayarından çıkamıyor
    }
rooms_stuck_more = Sırada bekleyen ilk mesajı başka bir bilgisayar yazmış.
runs_scripts = Çalıştırabileceği betikler: { $scripts }
spend_limit_too_little_left = { $period ->
        [day] Harcama sınırı sonraki adıma yetmeyebilir: günde { $limit }
        [month] Harcama sınırı sonraki adıma yetmeyebilir: ayda { $limit }
       *[other] Harcama sınırı sonraki adıma yetmeyebilir: her dönem { $limit }
    }
spend_limit_too_little_left_more = { $covers ->
        [everything] Sınır, tüm ücretli işleri sayıyor.
        [fonso] { $name ->
            [missing] Sınır, Fonsolarınızdan birinin harcamalarını sayıyor.
           *[other] Sınır, { $name } adlı Fonsonun harcamalarını sayıyor.
        }
        [project] { $name ->
            [missing] Sınır, projelerinizden birinin harcamalarını sayıyor.
           *[other] Sınır, { $name } projesinin harcamalarını sayıyor.
        }
        [sign_in] { $name ->
            [missing] Sınır, bağlı hesaplarınızdan biriyle yapılan harcamaları sayıyor.
           *[other] Sınır, { $name } bağlı hesabıyla yapılan harcamaları sayıyor.
        }
       *[other] Sınır, ücretli işlerinizin bir bölümünü sayıyor.
    } Kalan: { $left }. Kullanılan veya süren işler için ayrılan: { $used }. Başka işler bitince, siz sınırı yükseltince veya sınır sıfırlanınca iş kendiliğinden devam edecek. Sıfırlanma: { $resets }.
spend_limit_used_up = { $period ->
        [day] Harcama sınırınız doldu: günde { $limit }
        [month] Harcama sınırınız doldu: ayda { $limit }
       *[other] Harcama sınırınız doldu: her dönem { $limit }
    }
spend_limit_used_up_more = { $covers ->
        [everything] Sınır, tüm ücretli işleri sayıyor.
        [fonso] { $name ->
            [missing] Sınır, Fonsolarınızdan birinin harcamalarını sayıyor.
           *[other] Sınır, { $name } adlı Fonsonun harcamalarını sayıyor.
        }
        [project] { $name ->
            [missing] Sınır, projelerinizden birinin harcamalarını sayıyor.
           *[other] Sınır, { $name } projesinin harcamalarını sayıyor.
        }
        [sign_in] { $name ->
            [missing] Sınır, bağlı hesaplarınızdan biriyle yapılan harcamaları sayıyor.
           *[other] Sınır, { $name } bağlı hesabıyla yapılan harcamaları sayıyor.
        }
       *[other] Sınır, ücretli işlerinizin bir bölümünü sayıyor.
    } Kullanılan veya süren işler için ayrılan: { $used }. Sınır sıfırlanana veya siz sınırı yükseltene kadar ücretli işler reddedilecek. Sıfırlanma: { $resets }.
turn_too_long = Son istek yaklaşık { $requested } token uzunluğundaydı. Model en fazla { $window } token alabiliyor.
turn_too_long_unknown = Son istek, modelin alabileceğinden uzundu.
work_stuck = { $kind ->
        [worker] { $fonso } için çalışan bir yardımcı ajan takıldı
        [research] { $fonso } için yapılan bir araştırma takıldı
        [review] { $fonso } için birkaç modelin yaptığı bir inceleme takıldı
       *[other] { $fonso } için yapılan bir iş takıldı
    }
work_stuck_more = { $stuck } boyunca hiç ilerleme olmadı ve { $fonso } iki uyarıya rağmen sorunu çözmedi. Bunu { $fonso } ile konuşun.
work_waits_for_any_room = İşler boş bir model bekliyor
work_waits_for_any_room_more = { $count ->
        [1] Bir görev bekliyor.
       *[other] { $count } görev bekliyor.
    } Beklemenin başlangıcı: { $since }. Bu işin kullanabileceği modellerin hepsi meşgul veya sınırı dolmuş. Sonraki deneme: { $next }. İş kendiliğinden devam edecek.
work_waits_for_room = İşler { $model } modelinin boşalmasını bekliyor
work_waits_for_room_more = { $count ->
        [1] Bir görev bekliyor.
       *[other] { $count } görev bekliyor.
    } Beklemenin başlangıcı: { $since }. Sonraki deneme: { $next }. İş kendiliğinden devam edecek.
worker_folder_not_joined = Kod yazan bir yardımcı ajanın klasörü, taşınan projesine bağlı değil
worker_folder_not_joined_more = Tüm dosyalar hâlâ şu klasörde: { $folder }. Her dakika otomatik olarak yeniden deneniyor. Kendiniz onarmak isterseniz projenin yeni klasörünü bir terminalde açıp şu komutu çalıştırın: git worktree repair
hook_removed_both = Bundan sonra Fonsolarınızın araç çağrıları bu modülün denetimi olmadan çalışır. Mesajlarınızı ve araç sonuçlarını da onun değişiklikleri olmadan görürler.
hook_removed_changes = Bundan sonra Fonsolarınız mesajlarınızı ve araç sonuçlarını bu modülün değişiklikleri olmadan görür.
hook_removed_checks = Bundan sonra Fonsolarınızın araç çağrıları bu modülün denetimi olmadan çalışır.
module_answer_faulty = “{ $module }” modülü çalışıyor, ancak sohbetlerde ne yaptığına ilişkin açıklaması hatalı. Modülün başka bir sürümü bunu düzeltebilir.
module_chats_go_on = Sohbetleriniz bu modül olmadan devam eder.
module_chats_wait = Yeni sohbetler, bu durum değişene kadar ya da siz modülü kapatana veya iznini İzinler sayfasında geri alana kadar bekler. Şu anda çalışan sohbetler olduğu gibi devam eder.
module_denied = “{ $module }” modülünün sohbetlerinizde çalışmasına izin verilmiyor.
module_denied_more = “{ $module }” modülünün sohbetlerinizde daha önce izin verdiğinizden fazlasını yapmasına izin verilmiyor.
module_needs_newer = { $programs ->
        [broca] “{ $module }” modülünün, { -model-runner } bölümünün yapamadığı bir şeye ihtiyacı var. { -model-runner } bölümünün veya modülün daha yeni bir sürümü bunu değiştirebilir.
        [thalamus] “{ $module }” modülünün, { -third-party-harnesses } bölümünün yapamadığı bir şeye ihtiyacı var. { -third-party-harnesses } bölümünün veya modülün daha yeni bir sürümü bunu değiştirebilir.
       *[both] “{ $module }” modülünün, { -model-runner } ve { -third-party-harnesses } bölümlerinin yapamadığı bir şeye ihtiyacı var. İki bölümün veya modülün daha yeni sürümleri bunu değiştirebilir.
    }
module_not_answering = “{ $module }” modülü çalışıyor, ancak bir sohbet ona en son ne yaptığını sorduğunda yanıt vermedi.
module_not_supported = { $programs ->
        [broca] { -model-runner } bölümü “{ $module }” gibi modüllerle çalışamıyor. { -model-runner } için bir güncelleme bunu değiştirebilir.
        [thalamus] { -third-party-harnesses } bölümü “{ $module }” gibi modüllerle çalışamıyor. { -third-party-harnesses } için bir güncelleme bunu değiştirebilir.
       *[both] { -model-runner } ve { -third-party-harnesses } bölümleri “{ $module }” gibi modüllerle çalışamıyor. İkisi için birer güncelleme bunu değiştirebilir.
    }
module_program_too_old = { $programs ->
        [broca] “{ $module }” modülünün sohbetlerde yaptığı iş için { -model-runner } bölümünün daha yeni bir sürümü gerekiyor.
        [thalamus] “{ $module }” modülünün sohbetlerde yaptığı iş için { -third-party-harnesses } bölümünün daha yeni bir sürümü gerekiyor.
       *[both] “{ $module }” modülünün sohbetlerde yaptığı iş için { -model-runner } ve { -third-party-harnesses } bölümlerinin daha yeni sürümleri gerekiyor.
    }
module_refused_to_say = “{ $module }” modülü çalışıyor, ancak sohbetlerde ne yaptığını söylemeyi reddetti.
your_chats = Sohbetleriniz

fonso_persona_missing = { $computer ->
        [here] { $fonso } için seçilen persona artık bu bilgisayarda yüklü değil.
        [unnamed] { $fonso } için seçilen persona, bu Fonsonun çalıştığı bilgisayarda artık yüklü değil.
       *[other] { $fonso } için seçilen persona artık { $computer } bilgisayarında yüklü değil.
    }
fonso_persona_missing_more = { $fonso } mevcut talimat ve araçlarla çalışmaya devam ediyor. Değişiklik yapmak için personayı Katalogdan yeniden yükleyin veya { $fonso } sayfasında başka bir persona seçin.
fonso_newest_chat = { $state ->
        [goes_on] { $fonso } en yeni sohbetinde çalışmaya devam ediyor.
        [not_yet] { $fonso } en yeni sohbetine henüz dönemiyor.
        [not_found] { $fonso } adlı Fonsonun en yeni sohbeti henüz bulunamadı.
        [not_known] { $fonso } henüz devam edemiyor.
       *[newer_gone] { $fonso } şimdiki sohbetinde kalıyor.
    }
fonso_newest_chat_more = { $state ->
        [goes_on] { -cortexkit } önceki bir duruma döndüğünde { $fonso } adlı Fonsonun yalnızca eski bir sohbetini biliyordu. Şimdi en yeni sohbeti buldu ve { $fonso } orada çalışmaya devam ediyor.
        [not_yet] { -cortexkit } önceki bir duruma döndü. { $fonso } en yeni sohbetine dönmeli, ama sohbeti yürüten program henüz buna izin vermiyor. { $fonso } için gönderilen mesajlar iletilmek üzere bekliyor. { -cortexkit } denemeyi sürdürüyor.
        [not_found] { -cortexkit } önceki bir duruma döndü. Şu an { $fonso } adlı Fonsonun yalnızca sona ermiş eski bir sohbetini biliyor. { $fonso } için gönderilen mesajlar iletilmek üzere bekliyor. { -cortexkit } en yeni sohbeti her saat yeniden arıyor. { $fonso } başka bir bilgisayarınızda çalıştıysa o bilgisayarı açın.
        [not_known] { -cortexkit } önceki bir duruma döndüğü için { $fonso } adlı Fonsonun en yeni sohbetini belirlemesi gerekiyor. Bu bilgiyi veren program henüz yanıt vermedi. { $fonso } için gönderilen mesajlar iletilmek üzere bekliyor. { -cortexkit } programdan yanıt istemeyi sürdürüyor.
       *[newer_gone] Daha yeni sohbeti seçtiniz, ancak o sohbet artık yok. { $fonso } şimdiki sohbetinde çalışmaya devam ediyor.
    }
