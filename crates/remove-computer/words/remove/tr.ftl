question = { $name } hesabınızdan kaldırılsın mı?
for_whom = Kaybettiğiniz, sattığınız ya da başkasına verdiğiniz bilgisayarlar içindir.
added_on = Bu bilgisayar, “{ $by }” adlı cihazda verilen izinle hesabınıza eklendi.
added_elsewhere = Bu bilgisayar, başka bir cihazda verilen izinle hesabınıza eklendi.

loses = Neleri kaybeder
loses_place = Hesabınızdaki yerini
loses_connection = Diğer bilgisayarlarınızla ve telefonlarınızla bağlantısını

stays = Bilgisayarda neler kalır
stays_files = Dosyaları ve bilgisayara eşitlenmiş anahtarlar ile parolalar. Anahtarları ve parolaları sonra değiştirin.
stays_backup = Bulut yedeklemenizi kullandıysa yedeklerinizi hâlâ okuyabilir.

fonsos_one = { $first }. O bilgisayarda çalışıyor ve artık bu uygulamada görünmeyecek.
fonsos_two = { $first } ve { $second }. O bilgisayarda çalışıyorlar ve artık bu uygulamada görünmeyecekler.
fonsos_three = { $first }, { $second } ve { $third }. O bilgisayarda çalışıyorlar ve artık bu uygulamada görünmeyecekler.
fonsos_more = { $first }, { $second } ve { NUMBER($count) } Fonso daha. O bilgisayarda çalışıyorlar ve artık bu uygulamada görünmeyecekler.

lost = Kaldırırsanız şunlar kaybolur

last_approver = Bundan sonra hiçbir cihazınız yeni bir cihazı onaylayamaz.
unreached = Hesabınız yanıt vermediği için şu anda hiçbir şey kaldırılamıyor.
changed = Hesabınızda bir şey değişti. Yeniden okuyun.
too_late = Çok uzun sürdüğü için hiçbir şey kaldırılmadı. İsterseniz hâlâ kaldırabilirsiniz.
no_passcode = Bu telefonda parola yok, bu yüzden siz olduğunuz doğrulanamıyor. Önce Ayarlar’dan bir parola belirleyin.
no_screen_lock = Bu telefonda ekran kilidi yok, bu yüzden siz olduğunuz doğrulanamıyor. Önce Ayarlar’dan bir ekran kilidi ayarlayın.
remove = Kaldır
keep = Kalsın
try_again = Yeniden dene
close = Kapat
done = Bitti

removed_title = { $name } hesabınızdan kaldırıldı
removed_text = Diğer cihazlarınızla bağlantısı kesildi.
removed_text_later = Diğer cihazlarınızla bağlantısı kesildi. Kapalı olan cihazlar bunu yeniden bağlandıklarında öğrenir.

entry_title = { $name } bilgisayarının bağlantısı kaldırıldı
entry_text = Diğer kaydı hâlâ hesabınızda olabilir. Bir bilgisayarda “ck account” ile kontrol edin.
gone_title = { $name } artık bu listede yok

unknown_title = { $name } bilgisayarının kaldırılıp kaldırılmadığı bilinmiyor
unknown_text = Hesabınız yanıt vermedi. Yeniden deneyin: İki kez kaldırılamaz.

refused_title = { $name } kaldırılmadı
refused = Hesabınız bunu reddetti.
not_allowed_title = Bu telefon bunu kaldıramaz
not_allowed_text = Bir telefonu bilgisayarlarınızdan birinde kaldırabilirsiniz.
too_many = Çok fazla deneme yapıldı. Daha sonra yeniden deneyin.
no_key = Bu telefon henüz hesabınız için hiçbir şeyi onaylayamıyor.
phone_removed = Bu telefon hesabınızdan kaldırıldı.

others = Diğer bağlantılar
others_text = Bilgisayardaki Alfonso’nun ya da eski bir CortexKit sürümünün hesabınızda kendi bağlantısı olabilir. Bir bağlantıyı yalnızca { $name } bilgisayarına aitse kaldırın.
others_remove = Kaldır…

keys = O bilgisayardaki anahtarları ve parolaları değiştirin
keys_text = Bilgisayarı elinde bulunduran kişi bunları kullanabilir. Her birini size veren şirkette değiştirin, sonra yenisini “Oturumlar ve anahtarlar” sayfasına kaydedin.
keys_open = Oturumlar ve anahtarlar sayfasını aç

keys_more = { NUMBER($count) } tane daha
keys_incomplete = Bu liste eksik olabilir. Diğer bilgisayarlarınıza da bakın.
list_open = Listeyi aç
list_title = Değiştirilecek anahtarlar ve parolalar
list_text = Bunlar { $name } bilgisayarındaydı. Bilgisayarı elinde bulunduran kişi bunları kullanabilir. Her birini size veren şirkette değiştirin, sonra yenisini “Oturumlar ve anahtarlar” sayfasına kaydedin.
list_delete = Bu listeyi sil

row_changed = Değiştirildi
row_open = Henüz değiştirilmedi

left = { $count ->
   *[other] Değiştirilecek { $count } anahtar veya parola var
}
left_from = { $count ->
   *[other] { $name } bilgisayarındaydı.
}

kind_api_key = API anahtarı
kind_sign_in = Oturum
kind_fonso_key = Fonsolar için API anahtarı
kind_login = Web sitesi giriş bilgisi
kind_password_on = { $name } bilgisayarındaki parola
kind_password = Bir bilgisayardaki parola

offer = Kaybettiniz mi, sattınız mı ya da başkasına mı verdiniz? O zaman hesabınızdan da kaldırın. Böylece diğer cihazlarınızla bağlantısı kesilir.
offer_button = Hesaptan kaldır…
offer_unpaired = Bu bilgisayar artık sizde değil mi?
offer_unpaired_link = Hesaptan kaldır…
