settings_waits = { $home ->
    [unnamed] O bilgisayar, { WORDS($device, -this-device) } hakkında bir kez soru soracak
   *[other] { $home } bilgisayarı { WORDS($device, -this-device) } hakkında bir kez soru soracak
}
settings_waits_then = { $home ->
    [unnamed] Burada cevaplayın, sonra o bilgisayarda { WORDS($device, -this-device-to) } onay verme izni verin. Cevabınız ancak o zaman geçerli olur.
   *[other] Burada cevaplayın, sonra { $home } bilgisayarında { WORDS($device, -this-device-to) } onay verme izni verin. Cevabınız ancak o zaman geçerli olur.
}
settings_not_listed = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } o bilgisayarda onay veremiyor
   *[other] { WORDS($device, -this-device-first) } { $home } bilgisayarında onay veremiyor
}
settings_not_listed_there = { $home ->
    [unnamed] O bilgisayar { WORDS($device, -this-device-from) } gelen cevapları kabul etmiyor. Bu değişikliği doğrudan o bilgisayarda onaylayın veya geri alın.
   *[other] { $home } bilgisayarı { WORDS($device, -this-device-from) } gelen cevapları kabul etmiyor. Bu değişikliği doğrudan { $home } bilgisayarında onaylayın veya geri alın.
}
settings_open_computer = { $home ->
    [unnamed] O bilgisayarda { WORDS($device, -this-device) }
   *[other] { $home } bilgisayarında { WORDS($device, -this-device) }
}
verify_there = { $home ->
    [unnamed] Bunu o bilgisayarda onaylayın
   *[other] Bunu { $home } bilgisayarında onaylayın
}
verify_waits = { $home ->
    [unnamed] O bilgisayar { WORDS($device, -this-device-from) } gelen onaylara henüz izin vermedi, bu yüzden buradan verilen evet cevabı geçerli olmaz.
   *[other] { $home } bilgisayarı { WORDS($device, -this-device-from) } gelen onaylara henüz izin vermedi, bu yüzden buradan verilen evet cevabı geçerli olmaz.
}
verify_not_listed = { $home ->
    [unnamed] O bilgisayar { WORDS($device, -this-device-from) } gelen onayları kabul etmiyor, bu yüzden buradan verilen evet cevabı geçerli olmaz.
   *[other] { $home } bilgisayarı { WORDS($device, -this-device-from) } gelen onayları kabul etmiyor, bu yüzden buradan verilen evet cevabı geçerli olmaz.
}
computer_not_listed = { $home ->
    [unnamed] O bilgisayar { WORDS($device, -this-device-from) } gelen onayları kabul etmiyor
   *[other] { $home } bilgisayarı { WORDS($device, -this-device-from) } gelen onayları kabul etmiyor
}
computer_not_listed_then = { $home ->
    [unnamed] Ayar değişikliklerini ve “Siz olduğunuzu doğrulayın” isteklerini doğrudan o bilgisayarda onaylayın. Yeniden sorarsanız o bilgisayar, { WORDS($device, -this-device-of) } bir sonraki onayından sonra bir kez daha sorar.
   *[other] Ayar değişikliklerini ve “Siz olduğunuzu doğrulayın” isteklerini doğrudan { $home } bilgisayarında onaylayın. Yeniden sorarsanız { $home } bilgisayarı { WORDS($device, -this-device-of) } bir sonraki onayından sonra bir kez daha sorar.
}
ask_again = Yeniden sor
ask_again_refused = { $home ->
    [unnamed] Bu işe yaramadı. O bilgisayarda hiçbir şey değişmedi.
   *[other] Bu işe yaramadı. { $home } bilgisayarında hiçbir şey değişmedi.
}
ask_again_unknown = İşlemin başarılı olup olmadığı bilinmiyor.

vault_waits = { $home ->
    [unnamed] { WORDS($device, -this-device-on-first) } bu kasadaki gizli bilgileri henüz kullanamazsınız. Kasanın bulunduğu bilgisayarda Alfonso’nun “Bilgisayarlar” sayfasını açıp { WORDS($device, -this-device-of) } kasayı kullanmasına izin verin. Bunun yerine aynı bilgisayarda aşağıdaki komutu çalıştırabilirsiniz.
   *[other] { WORDS($device, -this-device-on-first) } { $home } bilgisayarındaki kasada saklanan gizli bilgileri henüz kullanamazsınız. { $home } bilgisayarında Alfonso’nun “Bilgisayarlar” sayfasını açıp { WORDS($device, -this-device-of) } kasayı kullanmasına izin verin. Bunun yerine aynı bilgisayarda aşağıdaki komutu çalıştırabilirsiniz.
}
