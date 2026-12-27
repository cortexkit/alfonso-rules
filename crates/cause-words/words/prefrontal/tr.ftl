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
automation_conflict = İki sürümü birbiriyle çeliştiği için bir otomasyon duraklatıldı.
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
        [missing] Bu klasör yerinde yok.
       *[other] { $folder } klasörü yerinde yok.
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
    .help = Değişikliği orada yapın.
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
    .help = Yenilikleri görmek için işe almanın yeniden önerilmesini isteyin.
hire_install_expired = Bu işe alma çok uzun süre beklediği için kimse işe alınmadı.
    .help = Yeniden önerilmesini isteyin.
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
    .help = Yeni sürümü görmek için işe almanın yeniden önerilmesini isteyin.
hire_persona_not_allowed = Bu persona ile bir Fonso işe alınamaz.
    .help = { -cortexkit } personalarından birini seçin.
hire_persona_not_ready = Bu Fonso için seçilen persona henüz hazır değil.
    .help = { $again ->
        [by_itself] Otomatik olarak yeniden denenecek.
       *[other] Bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_place_not_possible = Böyle bir Fonso burada işe alınamaz.
    .help = Başka bir proje veya çalışma alanı seçin.
hire_program_busy = Bu Fonso için sohbeti yürüten program meşgul.
    .help = { $again ->
        [by_itself] Otomatik olarak yeniden denenecek.
       *[other] Bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_program_too_old = Bu Fonso için sohbeti yürüten program yeni sohbet başlatamıyor.
    .help = { $again ->
        [by_itself] Güncellemeleri yükleyin. Ardından otomatik olarak yeniden denenecek.
       *[other] Güncellemeleri yükleyin. Ardından bu Fonso emekli edilmeli, yerine yenisini işe alın.
    }
hire_program_unreachable = Bu Fonso için sohbeti yürüten program yanıt vermiyor.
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
import_program_missing = { $computer ->
        [here] Bu sohbetin geldiği program bu bilgisayarda yüklü değil.
        [unnamed] Bu sohbetin geldiği program o bilgisayarda yüklü değil.
       *[other] Bu sohbetin geldiği program { $computer } bilgisayarında yüklü değil.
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
program_change_past_stop = Bu geçişi durdurmak için artık çok geç. Ya tamamlanacak ya da otomatik olarak geri alınacak.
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
starts_failed = { -agent-coordination } birkaç kez başlatılamadı, bu yüzden yalnızca okuyor ve hiçbir şeyi değiştirmiyor.
    .help = Daha yeni bir sürüm yükleyin veya { -cortexkit } kendini denetlesin.
switch_check_stalled = Bu Fonso için bellek denetimi bir saat içinde bitmedi, bu yüzden hiçbir şey değişmedi.
    .help = Daha sonra yeniden deneyin.
switch_part_not_understood = { $module }, bu { -cortexkit } sürümünün okuyamadığı bir yanıt verdi.
    .help = { -cortexkit } yazılımını güncelleyip yeniden deneyin.
switch_part_refused = { $module }, başka programa geçişin bir adımını reddetti.
switch_part_silent = { $module }, on dakika boyunca yanıt vermedi, bu yüzden başka programa geçiş durdu.
    .help = { $module } bölümünün çalıştığını kontrol edip yeniden deneyin.
switch_saving_stalled = Bu Fonso için eski mesajların kaydedilmesi bir saat boyunca ilerlemedi, bu yüzden hiçbir şey değişmedi.
    .help = Daha sonra yeniden deneyin.
switch_stopped = Başka programa geçiş tamamlanmadan durdu.
    .help = Daha sonra yeniden deneyin.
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
