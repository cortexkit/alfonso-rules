a_computer = başka bir bilgisayar
a_computer_first = Başka bir bilgisayar
a_fonso = başka bir Fonso
a_fonso_first = Başka bir Fonso

mail = E-posta
addresses = { $count } adres
none_assigned = Atanmış adres yok
only_assigned = Yalnızca “E-posta” sayfasındaki adresler

told = { $fonso } bu adreslere gelen yeni e-postalardan haberdar olur ve bunları okuyabilir.
assign_address = Adres ata…
assign_address_title = Adres ata
reading = Adresler okunuyor…
read_failed = Adresler şu anda okunamıyor.
try_again = Yeniden dene
not_checked_since = { $at } sonrasında kontrol edilmedi
at_most_addresses = En fazla { $count } adres.

rule_all = Tüm yeni e-postalar
rule_from = Kimden: { $from }
rule_subject = Konuda “{ $subject }” geçiyor
rule_both = Kimden: { $from }, konuda “{ $subject }” geçiyor
last_checked = Son kontrol: { $at }
less_often = Bu gelen kutusuna çok e-posta geldiğinde Alfonso daha seyrek kontrol eder.

unknown = Bu adres şu anda kontrol edilemiyor.
starting = Kontroller henüz başlamadı.
mail_closed = { $computer ->
    [unnamed] Başka bir bilgisayarda Mail uygulaması kapalı. O bilgisayarda Mail’i açıp yeni e-postaları almasını bekleyin.
   *[other] { $computer } bilgisayarında Mail uygulaması kapalı. O bilgisayarda Mail’i açıp yeni e-postaları almasını bekleyin.
}
sign_in_again = { $computer ->
    [unnamed] Google, başka bir bilgisayarda yeniden oturum açmanızı istiyor.
   *[other] Google, { $computer } bilgisayarında yeniden oturum açmanızı istiyor.
}
mail_lost_account = { $computer ->
    [unnamed] Başka bir bilgisayardaki Mail uygulaması artık bu adresi sunmuyor. Hesabı Mail uygulamasında kontrol edin.
   *[other] { $computer } bilgisayarındaki Mail uygulaması artık bu adresi sunmuyor. Hesabı Mail uygulamasında kontrol edin.
}
gmail_gone = Gmail artık bağlı değil.
limit_reached = Google’ın günlük sınırına ulaşıldı.
limit_reached_today = Google’ın günlük sınırına ulaşıldı. Alfonso’nun bir sonraki kontrolü bugün, saat { $time }.
limit_reached_tomorrow = Google’ın günlük sınırına ulaşıldı. Alfonso’nun bir sonraki kontrolü yarın, saat { $time }.
limit_reached_later = Google’ın günlük sınırına ulaşıldı. Alfonso’nun bir sonraki kontrolü: { $at }.
cant_reach = { $computer ->
    [unnamed] Alfonso, e-postaları kontrol etmek için başka bir bilgisayara ulaşamıyor.
   *[other] Alfonso, e-postaları kontrol etmek için { $computer } bilgisayarına ulaşamıyor.
}
not_answering = { $computer } yanıt vermiyor. Alfonso bu adresi o bilgisayardan kontrol eder.
missed = Alfonso bazı e-postaları kaçırmış olabilir.
missed_between = Alfonso şu aralıkta bazı e-postaları kaçırmış olabilir: { $from } – { $to }.
elsewhere_now_gmail = { $works ->
    [unnamed] { $fonso } artık başka bir bilgisayarda çalışıyor.
   *[other] { $fonso } artık { $works } bilgisayarında çalışıyor.
} { $computer ->
    [unnamed] Bu e-postalar yalnızca başka bir bilgisayardaki Gmail’de var.
   *[other] Bu e-postalar yalnızca { $computer } bilgisayarındaki Gmail’de var.
}
elsewhere_now_apple = { $works ->
    [unnamed] { $fonso } artık başka bir bilgisayarda çalışıyor.
   *[other] { $fonso } artık { $works } bilgisayarında çalışıyor.
} { $computer ->
    [unnamed] Bu e-postalar yalnızca başka bir bilgisayardaki Mail uygulamasında var.
   *[other] Bu e-postalar yalnızca { $computer } bilgisayarındaki Mail uygulamasında var.
}
not_allowed = { $computer ->
    [unnamed] Başka bir bilgisayarda macOS henüz e-postaları okuma izni vermedi. O bilgisayarda Alfonso’yu açıp izin verin.
   *[other] { $computer } bilgisayarında macOS henüz e-postaları okuma izni vermedi. O bilgisayarda Alfonso’yu açıp izin verin.
}
not_allowed_here = macOS, bu bilgisayardaki e-postaların okunmasına henüz izin vermedi.
denied_here = macOS buna izin vermiyor. Sistem Ayarları → Gizlilik ve Güvenlik → Otomasyon bölümünde { -browser-and-computer-use } altındaki Mail seçeneğini açın.
too_old = { $computer ->
    [unnamed] Alfonso’nun bu adresi kontrol edebilmesi için başka bir bilgisayarda CortexKit’i güncelleyin.
   *[other] Alfonso’nun bu adresi kontrol edebilmesi için { $computer } bilgisayarında CortexKit’i güncelleyin.
}
clock_wrong = { $computer ->
    [unnamed] Başka bir bilgisayarın saati yanlış. Alfonso’nun e-postaları kontrol edebilmesi için saati düzeltin.
   *[other] { $computer } bilgisayarının saati yanlış. Alfonso’nun e-postaları kontrol edebilmesi için saati düzeltin.
}

pending = Doğrulama bekleniyor.
pending_off = Bekliyor. Tamamlamak için açın: { $computers }
pending_update = Bekliyor. Tamamlamak için CortexKit’i güncelleyin: { $computers }
pending_confirmation = Bekliyor. { $computers } bunu birazdan doğrulayacak.

limit_unreachable = Alfonso bağlantı kuramıyor: { $computers }. Erişim kısıtlaması orada doğrulanana kadar { $fonso } posta kutularını hâlâ bütünüyle okuyabilir.
limit_update = CortexKit güncellenmeli: { $computers }. Erişim kısıtlaması orada doğrulanana kadar { $fonso } posta kutularını hâlâ bütünüyle okuyabilir.
limit_confirmation = { $computers } erişim kısıtlamasını henüz doğrulamadı. O zamana kadar { $fonso } oradaki posta kutularını hâlâ bütünüyle okuyabilir.

sign_in = Oturum aç…
connect_gmail_again = Gmail’i yeniden bağla…
open_gmail = Gmail’i aç
checked = Kontrol ettim
open_mail = Mail’i aç
turn_on = Aç…
open_system_settings = Sistem Ayarları’nı aç…

search = Adres ara
no_match = Eşleşen adres yok
reading_addresses = Adresler okunuyor…
has_it = Bu adres zaten { $fonso } için atanmış
gets_it_now = Şu anda { $fonso } bildirim alıyor
use_gmail = Gmail’dekini kullanın
use_home = { $computer ->
    [unnamed] Başka bir bilgisayardakini kullanın
   *[other] { $computer } bilgisayarındakini kullanın
}
twice = { $computer ->
    [unnamed] Başka bir bilgisayardaki Mail uygulamasında iki kez var
   *[other] { $computer } bilgisayarındaki Mail uygulamasında iki kez var
}
elsewhere_gmail = { $works ->
    [unnamed] { $fonso } başka bir bilgisayarda çalışıyor.
   *[other] { $fonso } { $works } bilgisayarında çalışıyor.
} { $computer ->
    [unnamed] Bu e-postalar yalnızca başka bir bilgisayardaki Gmail’de var.
   *[other] Bu e-postalar yalnızca { $computer } bilgisayarındaki Gmail’de var.
}
elsewhere_apple = { $works ->
    [unnamed] { $fonso } başka bir bilgisayarda çalışıyor.
   *[other] { $fonso } { $works } bilgisayarında çalışıyor.
} { $computer ->
    [unnamed] Bu e-postalar yalnızca başka bir bilgisayardaki Mail uygulamasında var.
   *[other] Bu e-postalar yalnızca { $computer } bilgisayarındaki Mail uygulamasında var.
}
pick_mail_closed = { $computer ->
    [unnamed] Başka bir bilgisayarda Mail uygulaması kapalı
   *[other] { $computer } bilgisayarında Mail uygulaması kapalı
}
pick_not_readable = Bu adres okunamıyor
pick_unreachable = { $computer ->
    [unnamed] Başka bir bilgisayara ulaşılamıyor
   *[other] { $computer } bilgisayarına ulaşılamıyor
}
pick_too_old = { $computer ->
    [unnamed] Başka bir bilgisayarda CortexKit yazılımını güncelleyin
   *[other] { $computer } bilgisayarında CortexKit yazılımını güncelleyin
}
pick_not_yet = Daha sonraki bir sürümle gelecek
pick_unknown = Bu adres kontrol edilemiyor
account_on = { $account } · { $computer }

pick_not_answering = { $computers } yanıt vermiyor, bu yüzden oradaki adresler listede yok.
pick_closed_there = Mail uygulaması kapalı: { $computers }. Bu yüzden oradaki adresler listede yok. Mail’i orada açın.
pick_not_allowed_there = macOS henüz e-postaları okuma izni vermedi: { $computers }. Orada Alfonso’yu açıp izin verin.
pick_incomplete = Alfonso adresleri kontrol edemedi: { $computers }.
twice_two = { $computer ->
    [unnamed] Başka bir bilgisayardaki Mail uygulamasında bu adresi kullanan “{ $name }” adlı iki hesap var. Mail uygulamasında birine başka bir ad verin, sonra onu burada seçin.
   *[other] { $computer } bilgisayarındaki Mail uygulamasında bu adresi kullanan “{ $name }” adlı iki hesap var. Mail uygulamasında birine başka bir ad verin, sonra onu burada seçin.
}
twice_many = { $computer ->
    [unnamed] Başka bir bilgisayardaki Mail uygulamasında bu adresi kullanan “{ $name }” adlı { $count } hesap var. Mail uygulamasında birine başka bir ad verin, sonra onu burada seçin.
   *[other] { $computer } bilgisayarındaki Mail uygulamasında bu adresi kullanan “{ $name }” adlı { $count } hesap var. Mail uygulamasında birine başka bir ad verin, sonra onu burada seçin.
}
twice_other = { $computer ->
    [unnamed] Başka bir bilgisayardaki Mail uygulamasında bu adresi kullanan birden fazla hesap var. Mail uygulamasında birine başka bir ad verin, sonra onu burada seçin.
   *[other] { $computer } bilgisayarındaki Mail uygulamasında bu adresi kullanan birden fazla hesap var. Mail uygulamasında birine başka bir ad verin, sonra onu burada seçin.
}
home_unknown = { $fonso ->
    [unnamed] Alfonso başka bir Fonsonun hangi bilgisayarda çalıştığını bilmiyor. Bu yüzden şu anda adres atanamıyor.
   *[other] Alfonso { $fonso } adlı Fonsonun hangi bilgisayarda çalıştığını bilmiyor. Bu yüzden şu anda adres atanamıyor.
}
connect_account = E-posta hesabı bağla…
add_there = { $computer ->
    [unnamed] Apple Mail için hesabı başka bir bilgisayardaki Mail uygulamasına ekleyin.
   *[other] Apple Mail için hesabı { $computer } bilgisayarındaki Mail uygulamasına ekleyin.
}

assign_to = { $fonso } için adres ata
receiving = Gelen e-posta kuralı
what_counts = Hangi e-postalar sayılır?
from = Kimden
subject = Konuda geçen
add_address = Adres ekle
add_rule = Kural ekle
remove_rule = Bu kuralı kaldır, { $field }
remove_address = { $address } adresini kaldır
invalid_from = Yalnızca bir e-posta adresi girin, en fazla 100 karakter.
at_most_characters = En fazla { $count } karakter.
refused_from = “Kimden” alanında kabul edilmeyen bir adres var.

means_all = Alfonso bu adrese gelen yeni bir e-posta bulduğunda { $fonso } haberdar olur ve e-postayı okuyabilir. Ekler dahil değil.
means_subject = Alfonso bu adrese gelen ve konusunda “{ $subject }” geçen yeni bir e-posta bulduğunda { $fonso } haberdar olur ve e-postayı okuyabilir. Bu kural, aynı adrese gelen diğer e-postalar için bildirim veya okuma izni vermez. Ekler dahil değil.
means_from = Alfonso bu adrese gelen ve göndereni { $from } olan yeni bir e-posta bulduğunda { $fonso } haberdar olur ve e-postayı okuyabilir. Bu kural, aynı adrese gelen diğer e-postalar için bildirim veya okuma izni vermez. Ekler dahil değil.
means_both = Alfonso bu adrese gelen, göndereni { $from } olan ve konusunda “{ $subject }” geçen yeni bir e-posta bulduğunda { $fonso } haberdar olur ve e-postayı okuyabilir. Bu kural, aynı adrese gelen diğer e-postalar için bildirim veya okuma izni vermez. Ekler dahil değil.
only_while_open = { $computer ->
    [unnamed] Alfonso yalnızca başka bir bilgisayarda Mail uygulaması açıkken kontrol eder, bu yüzden bazı e-postaları kaçırabilir.
   *[other] Alfonso yalnızca { $computer } bilgisayarında Mail uygulaması açıkken kontrol eder, bu yüzden bazı e-postaları kaçırabilir.
}

moves_from = { $owner ->
    [unnamed] Şu anda bu e-postalardan başka bir Fonso haberdar oluyor. Adresi yeniden atadığınızda o Fonso bu e-postalardan artık haberdar olmaz ve bunları açamaz. Sohbetlerinde zaten olanlar kalır.
   *[other] Şu anda bu e-postalardan { $owner } haberdar oluyor. Adresi yeniden atadığınızda { $owner } bu e-postalardan artık haberdar olmaz ve bunları açamaz. Sohbetlerinde zaten olanlar kalır.
}
limits_gmail = Bu değişiklik, { $fonso } için Gmail araçlarını tüm hesaplarda yalnızca atanmış e-postalarla sınırlar.
limits_apple = Bu değişiklik, { $fonso } için Apple Mail araçlarını tüm hesaplarda yalnızca atanmış e-postalarla sınırlar.
limits_both = Bu değişiklik, { $fonso } için Gmail ve Apple Mail araçlarını tüm hesaplarda yalnızca atanmış e-postalarla sınırlar.
limits_not = { $fonso ->
    [unnamed] Tarayıcı, dosyalar, komutlar ve kendi eklediğiniz sunucular bu kısıtlamadan etkilenmez. Bu Fonsonun sohbetlerindeki e-postalar orada kalır.
   *[other] Tarayıcı, dosyalar, komutlar ve kendi eklediğiniz sunucular bu kısıtlamadan etkilenmez. { $fonso } adlı Fonsonun sohbetlerindeki e-postalar orada kalır.
}
limit_starts_today = Erişim kısıtlaması bugün saat { $time } itibarıyla geçerli olur.
limit_starts_tomorrow = Erişim kısıtlaması yarın saat { $time } itibarıyla geçerli olur.
limit_starts_later = Erişim kısıtlamasının başlangıcı: { $at }.
also_on = Bu değişiklik şu bilgisayarlardaki erişimi de etkiler: { $computers }.
wider = Genişletilen kural, siz kaydettikten sonra gelen e-postalar için geçerlidir.

assign = Ata
limit_and_assign = Erişimi sınırla ve ata
move_to = { $fonso ->
    [unnamed] Başka bir Fonsoya ata
   *[other] { $fonso } adlı Fonsoya ata
}
save = Kaydet
scroll_to_assign = Atamak için aşağı kaydır
scroll_to_move = Yeniden atamak için aşağı kaydır
scroll_to_save = Kaydetmek için aşağı kaydır
verify = Kimliğini doğrula
unassign_ask = Atamayı kaldır…

unassign_title = { $address } adresinin ataması kaldırılsın mı?
unassign_text = { $fonso } bu adrese gelen e-postalardan artık haberdar olmaz ve bunları açamaz. Sohbetlerinde zaten olanlar kalır. Posta kutusunun tamamına erişimi kendiliğinden geri gelmez.
hears_later = { $computer } bunu yeniden bağlandığında öğrenir.
unassign = Atamayı kaldır
cancel = Vazgeç

changing = Değişiklik bekleniyor…
uncertain = Bu değişiklik yapılmamış olabilir. Alfonso kontrol ediyor.
result_unknown = Alfonso bu değişikliğin yapılıp yapılmadığını bilmiyor.
check_again = Yeniden kontrol et
taken = Bu adres artık { $fonso } için atanmış.
changed = Bir şey değişti. Yeniden denemeden önce kontrol edin.
review_ended = Çok uzun sürdüğü için hiçbir şey değişmedi. Kontrol edip yeniden deneyin.
not_verified = Kimliğiniz doğrulanamadı. Hiçbir şey değişmedi.
refused_unreachable = { $computer ->
    [unnamed] Alfonso, başka bir bilgisayara ulaşamıyor.
   *[other] Alfonso, { $computer } bilgisayarına ulaşamıyor.
}
cant_reach_others = { $computer } şu anda diğer bilgisayarlarınıza ulaşamıyor, bu yüzden hiçbir şey değiştirilmedi. Daha sonra yeniden deneyin.
refused_too_old = { $computer ->
    [unnamed] Bu değişikliği yapmak için başka bir bilgisayarda CortexKit yazılımını güncelleyin. O bilgisayar artık sizde değilse onu “Bilgisayarlar” sayfasında kaldırın.
   *[other] Bu değişikliği yapmak için { $computer } bilgisayarında CortexKit yazılımını güncelleyin. Bilgisayar artık sizde değilse onu “Bilgisayarlar” sayfasında kaldırın.
}
refused = Değişiklik yapılamadı.
address_changed = Siz düzenlerken bu adres değişti.
assignment_changed = Siz düzenlerken bu atama değişti.
assignment_ended = Siz düzenlerken bu atama sona erdi.

help_recipient = Bu adres “Kime” veya “Cc” alanında olmalıdır.
help_from = “Kimden” alanındaki bilgi e-postanın kendisinden gelir. E-postayı kimin yazdığını kanıtlamaz.
help_subject = Alfonso konu kuralı için e-postanın içeriğine değil, konu satırına bakar.
help_quotes = Bir e-posta daha eskilerini alıntılayabilir. { $fonso } bu alıntıları da görür.
help_moved = Gelen kutusuna taşınan bir e-posta yeni sayılabilir. Alfonso kontrol etmeden başka yere taşınan bir e-posta ise kaçırılabilir.
help_google = Google her e-postayı erişime açmaz.
help_tools = Bu kurallar Alfonso’nun kendi e-posta araçları için geçerlidir. Tarayıcı, dosyalar, komutlar ve kendi eklediğiniz sunucular için geçerli değildir.
