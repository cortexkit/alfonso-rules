# Labels on the saved key card and its edit page. “Replace” changes only the value, not the websites.
edit = Düzenle…
websites = Web siteleri
key = Anahtar
add = Web sitesi ekle…
remove = Kaldır
cancel = Vazgeç
save_websites = Web sitelerini kaydet
replace = Değiştir…
replace_key = Anahtarı değiştir
saved = Kayıtlı
never_shown = Anahtar hiçbir zaman gösterilmez.
current_websites = Şu anda kayıtlı web siteleri
# These titles may name the saved key. $name is a name chosen by the person, not a website or a value.
edit_named = { $name } kaydını düzenle
edit_unnamed = Anahtarı düzenle
new_key = Yeni anahtar
new_password = Yeni parola
new_key_for = { $name } için yeni anahtar
new_password_for = { $name } için yeni parola
# The new value replaces the old one; $name is the computer's display name, supplied by the app.
goes_everywhere = Yeni değer, tüm bilgisayarlarınızda eskisinin yerini alır.
goes_here = Yeni değer, o bilgisayarda eskisinin yerini alır.
goes_named = Yeni değer, { $name } bilgisayarında eskisinin yerini alır.
# Websites added or removed by the current draft. A Fonso is a person, not software referred to as “it”.
sites_added = Fonsolar, anahtarı yeni bir sitede kullanmadan önce izin ister.
sites_removed = Fonsolar, kaldırdığınız sitelerde artık anahtarı kullanamaz.
sites_removed_shared = Fonsolar, kaldırdığınız sitelerde artık anahtarı kullanamaz. Değişiklik diğer bilgisayarlara ulaştığında aynı kural orada da geçerli olur.
question_too_long = Bir seferde daha az site ekleyin.
# Field errors, shown right under the address or value the person entered.
website_empty = Bir web sitesi girin.
address_space = Adresteki boşlukları ve satır sonlarını kaldırın.
address_https = HTTPS adresi kullanın.
address_user = Adrese kullanıcı adı eklemeyin.
address_question = Soru işaretini ve sonrasını silin.
address_fragment = # işaretini ve sonrasını silin.
address_form = Web sitesi adresini kontrol edin.
address_long = Bu adres çok uzun.
address_star = Yıldız işaretini doğru yerde kullandığınızdan emin olun.
address_public = Yıldız işareti, herkesin alabileceği alan adlarını kapsayamaz.
address_port = Bağlantı noktası numarasını kontrol edin.
address_login_port = Bu oturum açma adresine bağlantı noktası eklemeyin.
address_use_name = IP adresi yerine sitenin adını kullanın.
address_number = IP adresini kontrol edin.
address_number_refused = Bu IP adresi kullanılamaz.
address_twice = Bu site zaten listede var.
value_long = Girdiğiniz değer çok uzun.
# The old copy on another computer. $computer, $first and $second name computers, or stand for an unnamed computer.
another_computer = başka bir bilgisayar
another_computer_start = Başka bir bilgisayar
awaits = Değiştiriliyor… İşlemin tamamlanması için { $computer } bekleniyor.
behind_one = { $computer } hâlâ eski değeri saklıyor.
behind_two = { $first } ve { $second } hâlâ eski değeri saklıyor.
behind_many = Eski değer hâlâ { NUMBER($count) } bilgisayarda.
# The permission no longer covers everything this key can do. $sites is a list of addresses.
only_on = Yalnızca şurada: { $sites }
no_coverage = Artık hiçbir sitede geçerli değil
# A missing answer is not proof of failure or success. A changed notice is only for a known change.
changed = Bu anahtar değişti. Kaydetmeden önce kontrol edin.
websites_stay = Web siteleri listesindeki değişiklikleriniz kutularda duruyor.
value_stays = Girdiğiniz yeni değer kutuda duruyor.
missing = Bu anahtar artık yok.
not_reached = İstek kasaya ulaşmadı.
unclear = Değişikliğin kaydedilip kaydedilmediği belli değil. Yeniden denemeden önce kontrol edin.
left_unclear = Değişikliğin, siz sayfadan çıkmadan önce kaydedilip kaydedilmediği belli değil.
# These refusals prove no change on this attempt. More vault reasons come from the shared cause words.
refused = { -credential-vault } değişikliği kaydedemedi. Hiçbir şey değişmedi. Yeniden deneyebilirsiniz.
last_website = Bir anahtar için en az bir web sitesi gerekir.
limits = Kasa bu kadar çok siteyi veya bu kadar uzun bir adresi kaydedemedi.
multi_host_off = Bu kasa, aynı anahtarın birden çok sitede kullanılmasına izin vermiyor.
basic_off = Bu kasa, bu değişiklikte Basic ile oturum açmaya izin vermiyor.
ports_off = Bu kasa, söz konusu bağlantı noktası veya IP adresi için anahtar kaydedemiyor.
home_elsewhere = Bu anahtarı, kayıtlı olduğu bilgisayarda değiştirin.
home_incomplete = { $computer ->
        [unnamed] O bilgisayar, kayıtlı anahtarları değiştirmeye henüz hazır değil.
       *[other] { $computer } bilgisayarı, kayıtlı anahtarları değiştirmeye henüz hazır değil.
    }
update_phone = Yeniden denemeden önce bu telefondaki Alfonso uygulamasını güncelleyin.
not_paired = Bu telefonun bilgisayarla eşleştirmesi artık geçerli değil.
pairing_unavailable = Kasa, telefonun eşleştirmesini doğrulayamadı.
not_attested = Alfonso uygulamasının bu sürümü telefondan anahtar değiştiremiyor.
sync_off = { $computer ->
        [unnamed] O bilgisayar şu anda kayıtlı anahtarlardaki değişiklikleri paylaşamıyor.
       *[other] { $computer } bilgisayarı şu anda kayıtlı anahtarlardaki değişiklikleri paylaşamıyor.
    }
no_connection = Bağlantı yok.
read_only = Bu telefondan bu kasadaki anahtarları değiştiremezsiniz.
different_versions = Bu anahtarı değiştirmeden önce hangi kopyayı saklayacağınızı seçin.

# These permissions and automations will use the replacement value. “At least” excludes any counts on other computers.
# For the combined lines, $count is permissions and $other_count is automations.
keeps_permissions = { NUMBER($count) } izin korunur ve yeni anahtarı kullanır.
keeps_automations = { NUMBER($count) } otomasyon korunur ve yeni anahtarı kullanır.
keeps_both = { NUMBER($count) } izin ve { NUMBER($other_count) } otomasyon korunur ve yeni anahtarı kullanır.
keeps_at_least_permissions = En az { NUMBER($count) } izin korunur ve yeni anahtarı kullanır.
keeps_at_least_automations = En az { NUMBER($count) } otomasyon korunur ve yeni anahtarı kullanır.
keeps_at_least_both = En az { NUMBER($count) } izin ve { NUMBER($other_count) } otomasyon korunur ve yeni anahtarı kullanır.
