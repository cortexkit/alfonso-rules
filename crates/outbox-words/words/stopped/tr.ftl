stop_title = Gönderilemedi

stop_not_reached = { $recipient ->
     [unnamed] Bu Fonsoya ulaşmadı
    *[other] { $recipient } adlı Fonsoya ulaşmadı
}

stop_not_reached_sender_unknown = Sohbete ulaşmadı

stop_not_reached_room = { $room ->
     [missing] Odaya ulaşmadı
    *[other] { $room } odasına ulaşmadı
}

stop_maybe = Ulaşmamış olabilir

stop_maybe_text = { $computer ->
     [here] Bu bilgisayar bu mesajı almış olabilir. Mesajın ulaştığı doğrulanınca buradan kaybolur.
     [unnamed] O bilgisayar bu mesajı almış olabilir. Mesajın ulaştığı doğrulanınca buradan kaybolur.
    *[other] { $computer } bu mesajı almış olabilir. Mesajın ulaştığı doğrulanınca buradan kaybolur.
}

stop_busy_account = Fonsonun kullandığı hesap başka yanıtlarla meşguldü.

stop_no_account_now = Bu mesajı alabilecek bir hesap yoktu.

stop_busy = { $computer ->
     [here] Bu bilgisayardaki bir hizmet başlatılıyordu veya meşguldü.
     [unnamed] O bilgisayardaki bir hizmet başlatılıyordu veya meşguldü.
    *[other] { $computer } bilgisayarındaki bir hizmet başlatılıyordu veya meşguldü.
}

stop_models_unchecked = { $computer ->
     [here] Bu bilgisayar model listesini kontrol edemedi.
     [unnamed] O bilgisayar model listesini kontrol edemedi.
    *[other] { $computer } model listesini kontrol edemedi.
}

stop_models_changed = Bu mesaj gönderilmeden önce model listesi değişti.

stop_until = { $reason } Şu zamandan sonra yeniden gönderebilirsiniz: { $time }.

stop_taken_back = Geri alındı

stop_taken_back_text = { $recipient } bu mesajı almayacak. Metin ve dosyalar hâlâ burada.

stop_too_long = { WORDS($device, -this-device-first) } mesajı bir hafta boyunca gönderemedi ve denemeyi bıraktı. Mesajı yeniden gönderebilirsiniz.

stop_moved = { $recipient } başka bir bilgisayara taşındı ve { WORDS($device, -this-device) } oraya ulaşamıyor.

stop_not_there = { $computer ->
     [here] { $recipient } artık bu bilgisayarda değil.
     [unnamed] { $recipient } artık o bilgisayarda değil.
    *[other] { $recipient } artık { $computer } bilgisayarında değil.
}

stop_not_paired = Bilgisayar artık eşleştirilmiş değil

stop_not_paired_text = { $device ->
     [android_phone] Bu mesajın gideceği bilgisayar artık bu telefonla eşleştirilmiş değil. Yeniden göndermek için mesajı düzenleyin, istemiyorsanız silin.
     [iphone] Bu mesajın gideceği bilgisayar artık bu iPhone ile eşleştirilmiş değil. Yeniden göndermek için mesajı düzenleyin, istemiyorsanız silin.
     [ipad] Bu mesajın gideceği bilgisayar artık bu iPad ile eşleştirilmiş değil. Yeniden göndermek için mesajı düzenleyin, istemiyorsanız silin.
    *[computer] Bu mesajın gideceği bilgisayar artık bu bilgisayarla eşleştirilmiş değil. Yeniden göndermek için mesajı düzenleyin, istemiyorsanız silin.
}

stop_not_running = { $recipient } artık açık değil.

stop_paused = { $recipient } duraklatılmış.

stop_spending_placement_changed = Harcama kontrolü başka bir anahtar veya tutar için yapılmıştı. Güncel tutarın kontrol edilmesi için mesajı yeniden gönderin.

stop_spend_check_unavailable = Harcamalarınız kontrol edilemediği için bu mesaj gönderilmedi.

stop_no_program = { $program ->
     [missing] { $computer ->
             [here] Bu sohbetin programı bu bilgisayarda kurulu değil. Programı kurun, sonra mesajı yeniden gönderin.
             [unnamed] Bu sohbetin programı o bilgisayarda kurulu değil. Programı kurun, sonra mesajı yeniden gönderin.
            *[other] Bu sohbetin programı { $computer } bilgisayarında kurulu değil. Programı kurun, sonra mesajı yeniden gönderin.
        }
    *[other] { $computer ->
             [here] { $program }, bu bilgisayarda kurulu değil. Programı kurun, sonra mesajı yeniden gönderin.
             [unnamed] { $program }, o bilgisayarda kurulu değil. Programı kurun, sonra mesajı yeniden gönderin.
            *[other] { $program }, { $computer } bilgisayarında kurulu değil. Programı kurun, sonra mesajı yeniden gönderin.
        }
}

stop_program_switched_off = { $program ->
     [missing] { $computer ->
             [here] Bu sohbetin programı bu bilgisayarda kapalı. Programı açın, sonra mesajı yeniden gönderin.
             [unnamed] Bu sohbetin programı o bilgisayarda kapalı. Programı açın, sonra mesajı yeniden gönderin.
            *[other] Bu sohbetin programı { $computer } bilgisayarında kapalı. Programı açın, sonra mesajı yeniden gönderin.
        }
    *[other] { $computer ->
             [here] { $program }, bu bilgisayarda kapalı. Programı açın, sonra mesajı yeniden gönderin.
             [unnamed] { $program }, o bilgisayarda kapalı. Programı açın, sonra mesajı yeniden gönderin.
            *[other] { $program }, { $computer } bilgisayarında kapalı. Programı açın, sonra mesajı yeniden gönderin.
        }
}

stop_program_broken = { $program ->
     [missing] { $computer ->
             [here] Bu sohbetin programı bu bilgisayarda çalışmıyor. Programı onarın, sonra mesajı yeniden gönderin.
             [unnamed] Bu sohbetin programı o bilgisayarda çalışmıyor. Programı onarın, sonra mesajı yeniden gönderin.
            *[other] Bu sohbetin programı { $computer } bilgisayarında çalışmıyor. Programı onarın, sonra mesajı yeniden gönderin.
        }
    *[other] { $computer ->
             [here] { $program }, bu bilgisayarda çalışmıyor. Programı onarın, sonra mesajı yeniden gönderin.
             [unnamed] { $program }, o bilgisayarda çalışmıyor. Programı onarın, sonra mesajı yeniden gönderin.
            *[other] { $program }, { $computer } bilgisayarında çalışmıyor. Programı onarın, sonra mesajı yeniden gönderin.
        }
}

stop_no_folder = { $path ->
     [missing] Bu sohbetin klasörü artık yerinde değil. Klasörü yerine koyun, sonra yeniden gönderin.
    *[other] Bu sohbetin çalıştığı klasör artık yerinde değil: { $path }. Klasörü yerine koyun, sonra yeniden gönderin.
}

stop_vault = { $computer ->
     [here] Bu bilgisayardaki { -credential-vault } bölümüne zamanında ulaşılamadı.
     [unnamed] O bilgisayardaki { -credential-vault } bölümüne zamanında ulaşılamadı.
    *[other] { $computer } bilgisayarındaki { -credential-vault } bölümüne zamanında ulaşılamadı.
}

stop_restarted = { $recipient } yeniden başlatılıyordu ve zamanında geri gelmedi.

stop_host_file = Fonsoyu çalıştıran program, bu mesajdaki bir dosyayı okuyamıyor.

stop_host_setup = Fonsoyu çalıştıran program doğru ayarlanmamış.

stop_host_version = Fonsoyu çalıştıran programın bu sürümü desteklenmiyor.

stop_host_policy = Fonsoyu çalıştıran programdaki bir kural bu mesaja izin vermiyor.

stop_host_other = { $recipient } için kullanılan program mesajı reddetti.

stop_archived = { $recipient } arşivlenmiş.

stop_released = Bu sohbet sona eriyor. Artık yeni mesaj almıyor.

stop_released_at = Bu sohbet sona eriyor ve yeni mesaj almıyor. Silinme zamanı: { $time }.

stop_not_allowed = { $computer ->
     [here] Bu bilgisayar Alfonso’nun bu Fonsoya mesaj göndermesine izin vermiyor.
     [unnamed] { $device ->
             [android_phone] O bilgisayar, bu telefonun bu Fonsoya mesaj göndermesine izin vermiyor.
             [iphone] O bilgisayar, bu iPhone’un bu Fonsoya mesaj göndermesine izin vermiyor.
             [ipad] O bilgisayar, bu iPad’in bu Fonsoya mesaj göndermesine izin vermiyor.
            *[computer] O bilgisayar, bu bilgisayarın bu Fonsoya mesaj göndermesine izin vermiyor.
        }
    *[other] { $device ->
             [android_phone] { $computer }, bu telefonun bu Fonsoya mesaj göndermesine izin vermiyor.
             [iphone] { $computer }, bu iPhone’un bu Fonsoya mesaj göndermesine izin vermiyor.
             [ipad] { $computer }, bu iPad’in bu Fonsoya mesaj göndermesine izin vermiyor.
            *[computer] { $computer }, bu bilgisayarın bu Fonsoya mesaj göndermesine izin vermiyor.
        }
}

stop_not_allowed_room = Burada bunu yapma izniniz yok.

stop_runner = Bu Fonsoyu çalıştıran program mesajı reddetti.

stop_invalid = { $computer ->
     [here] Bu bilgisayar bu mesajın metnini veya eklerini kabul edemedi.
     [unnamed] O bilgisayar bu mesajın metnini veya eklerini kabul edemedi.
    *[other] { $computer } bu mesajın metnini veya eklerini kabul edemedi.
}

stop_too_large = Mesaj çok büyük

stop_too_large_text = Bu mesaj gönderilemeyecek kadar büyük. Kısaltın veya bir eki kaldırın.

message_too_long = { $computer ->
     [here] Çok uzun: { $size }. Bu bilgisayar en fazla { $most } kabul ediyor. Metni bir dosyaya koyup mesaja ekleyin.
     [unnamed] Çok uzun: { $size }. O bilgisayar en fazla { $most } kabul ediyor. Metni bir dosyaya koyup mesaja ekleyin.
    *[other] Çok uzun: { $size }. { $computer } en fazla { $most } kabul ediyor. Metni bir dosyaya koyup mesaja ekleyin.
}

stop_conflict = { $computer ->
     [here] Bu bilgisayar bu mesajı reddetti, çünkü mesaj onda farklı bir metinle veya farklı eklerle zaten var. Yeni bir mesaj olarak göndermek için düzenleyin.
     [unnamed] O bilgisayar bu mesajı reddetti, çünkü mesaj onda farklı bir metinle veya farklı eklerle zaten var. Yeni bir mesaj olarak göndermek için düzenleyin.
    *[other] { $computer } bu mesajı reddetti, çünkü mesaj onda farklı bir metinle veya farklı eklerle zaten var. Yeni bir mesaj olarak göndermek için düzenleyin.
}

stop_files = Ek kabul edilmedi

stop_files_text = { $computer ->
     [here] Bu bilgisayar eklerden birini reddetti.
     [unnamed] O bilgisayar eklerden birini reddetti.
    *[other] { $computer } eklerden birini reddetti.
}

stop_file_too_large = Dosya çok büyük

stop_file_too_large_text = Eklerden biri çok büyük.

stop_file_too_large_limit = { $computer ->
     [here] Bu bilgisayar en fazla { $size } büyüklüğündeki dosyaları kabul ediyor.
     [unnamed] O bilgisayar en fazla { $size } büyüklüğündeki dosyaları kabul ediyor.
    *[other] { $computer } en fazla { $size } büyüklüğündeki dosyaları kabul ediyor.
}

stop_file_no_space = { $computer ->
     [here] Bu bilgisayarda dosya için yeterli yer yok.
     [unnamed] O bilgisayarda dosya için yeterli yer yok.
    *[other] { $computer } bilgisayarında dosya için yeterli yer yok.
}

stop_file_not_taken = Model bu tür dosyaları okuyamıyor ve sohbetin dosya için bir proje klasörü yok.

stop_file_damaged = Dosya birkaç kez bozuk ulaştı. Göndermeden önce yeniden ekleyin.

stop_file_lost = { $computer ->
     [here] Mesaj geldiğinde dosya artık bu bilgisayarda yoktu. Mesajı yeniden gönderin.
     [unnamed] Mesaj geldiğinde dosya artık o bilgisayarda yoktu. Mesajı yeniden gönderin.
    *[other] Mesaj geldiğinde dosya artık { $computer } bilgisayarında yoktu. Mesajı yeniden gönderin.
}

stop_file_not_permitted = { $computer ->
     [here] Bu bilgisayarın proje klasörüne dosya kaydetme izni yok. Önce bu proje için izin verin.
     [unnamed] O bilgisayarın proje klasörüne dosya kaydetme izni yok. Önce bu proje için izin verin.
    *[other] { $computer } bilgisayarının proje klasörüne dosya kaydetme izni yok. Önce bu proje için izin verin.
}

stop_file_folder_changed = Projenin artık başka bir klasörü var. Göndermeden önce dosyayı yeniden ekleyin.

stop_file_folder_unsafe = { $computer ->
     [here] Proje klasörü güvenli olmadığı için bu bilgisayar oraya dosya kaydetmiyor.
     [unnamed] Proje klasörü güvenli olmadığı için o bilgisayar oraya dosya kaydetmiyor.
    *[other] Proje klasörü güvenli olmadığı için { $computer } oraya dosya kaydetmiyor.
}

stop_file_gone = Ek kayboldu

stop_file_gone_text = { $device ->
     [android_phone] Dosya artık bu telefonda yok. Göndermeden önce yeniden ekleyin.
     [iphone] Dosya artık bu iPhone’da yok. Göndermeden önce yeniden ekleyin.
     [ipad] Dosya artık bu iPad’de yok. Göndermeden önce yeniden ekleyin.
    *[computer] Dosya artık bu bilgisayarda yok. Göndermeden önce yeniden ekleyin.
}

stop_too_many_files = Çok fazla dosya

stop_too_many_files_text = Bu mesajda, bu model için çok fazla fotoğraf veya dosya var. Bazılarını kaldırıp mesajı yeniden gönderin.

stop_files_too_large = Dosyalar çok büyük

stop_files_too_large_text = Dosyaların toplamı çok büyük. Bazılarını kaldırıp mesajı yeniden gönderin.

stop_files_too_large_limit = Dosyaların toplamı en fazla { $size } olabilir. Bazılarını kaldırıp mesajı yeniden gönderin.

stop_room_closed = { $room ->
     [missing] Oda kapandı.
    *[other] { $room } odası kapandı.
}

stop_not_in_room = { $room ->
     [missing] Artık bu odada değilsiniz.
    *[other] Artık { $room } odasında değilsiniz.
}

stop_unknown = { $computer ->
     [here] Bu bilgisayar bu mesajı reddetti.
     [unnamed] O bilgisayar bu mesajı reddetti.
    *[other] { $computer } bu mesajı reddetti.
}

stop_model_gone = { $model ->
     [missing] Bu Fonsonun modeli artık kullanılamıyor. Başka bir model seçin, sonra yeniden gönderin.
    *[other] { $computer ->
             [here] { $model } artık bu bilgisayarda kullanılamıyor. Başka bir model seçin, sonra yeniden gönderin.
             [unnamed] { $model } artık o bilgisayarda kullanılamıyor. Başka bir model seçin, sonra yeniden gönderin.
            *[other] { $model } artık { $computer } bilgisayarında kullanılamıyor. Başka bir model seçin, sonra yeniden gönderin.
        }
}

stop_model_no_sign_in = { $provider ->
     [missing] { $computer ->
             [here] Bu Fonsonun modeli için artık bir anahtar veya oturum yok. Bu bilgisayarda anahtar ekleyin, oturum açın veya başka bir model seçin, sonra yeniden gönderin.
             [unnamed] Bu Fonsonun modeli için artık bir anahtar veya oturum yok. O bilgisayarda anahtar ekleyin, oturum açın veya başka bir model seçin, sonra yeniden gönderin.
            *[other] Bu Fonsonun modeli için artık bir anahtar veya oturum yok. { $computer } bilgisayarında anahtar ekleyin, oturum açın veya başka bir model seçin, sonra yeniden gönderin.
        }
    *[other] { $computer ->
             [here] Bu bilgisayarda artık { $provider } için bir anahtar veya oturum yok. Burada anahtar ekleyin, oturum açın veya başka bir model seçin, sonra yeniden gönderin.
             [unnamed] O bilgisayarda artık { $provider } için bir anahtar veya oturum yok. Orada anahtar ekleyin, oturum açın veya başka bir model seçin, sonra yeniden gönderin.
            *[other] { $computer } bilgisayarında artık { $provider } için bir anahtar veya oturum yok. Orada anahtar ekleyin, oturum açın veya başka bir model seçin, sonra yeniden gönderin.
        }
}
