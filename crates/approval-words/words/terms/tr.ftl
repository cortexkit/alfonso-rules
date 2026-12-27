# Turkish puts an ending on the noun where English has “of”, “on”, “from”, “to” or “with”.
# So “this device” has a term for each ending, and one more where that word begins a sentence.

-this-device = { $word ->
    [android_phone] bu telefon
    [iphone] bu iPhone
    [ipad] bu iPad
   *[computer] bu bilgisayar
}
-this-device-first = { $word ->
    [android_phone] Bu telefon
    [iphone] Bu iPhone
    [ipad] Bu iPad
   *[computer] Bu bilgisayar
}
# “this phone’s”, also before a verb that turns into a noun: “that this phone can’t show”.
-this-device-of = { $word ->
    [android_phone] bu telefonun
    [iphone] bu iPhone’un
    [ipad] bu iPad’in
   *[computer] bu bilgisayarın
}
-this-device-of-first = { $word ->
    [android_phone] Bu telefonun
    [iphone] Bu iPhone’un
    [ipad] Bu iPad’in
   *[computer] Bu bilgisayarın
}
# “on this phone”
-this-device-on = { $word ->
    [android_phone] bu telefonda
    [iphone] bu iPhone’da
    [ipad] bu iPad’de
   *[computer] bu bilgisayarda
}
-this-device-on-first = { $word ->
    [android_phone] Bu telefonda
    [iphone] Bu iPhone’da
    [ipad] Bu iPad’de
   *[computer] Bu bilgisayarda
}
# “from this phone”
-this-device-from = { $word ->
    [android_phone] bu telefondan
    [iphone] bu iPhone’dan
    [ipad] bu iPad’den
   *[computer] bu bilgisayardan
}
# “this phone” as the object: “confirm this phone”
-this-device-object = { $word ->
    [android_phone] bu telefonu
    [iphone] bu iPhone’u
    [ipad] bu iPad’i
   *[computer] bu bilgisayarı
}
# “paired with this phone”
-this-device-with = { $word ->
    [android_phone] bu telefonla
    [iphone] bu iPhone ile
    [ipad] bu iPad ile
   *[computer] bu bilgisayarla
}
# “the computer” that an approval is about, beside “this phone”. On a computer it needs “that”,
# because “bilgisayar” and “bu bilgisayar” in one sentence would sound like the same one.
-the-computer = { $word ->
    [android_phone] bilgisayar
    [iphone] bilgisayar
    [ipad] bilgisayar
   *[computer] o bilgisayar
}
-the-computer-first = { $word ->
    [android_phone] Bilgisayar
    [iphone] Bilgisayar
    [ipad] Bilgisayar
   *[computer] O bilgisayar
}
# “on the computer”
-the-computer-on = { $word ->
    [android_phone] bilgisayarda
    [iphone] bilgisayarda
    [ipad] bilgisayarda
   *[computer] o bilgisayarda
}
-the-computer-on-first = { $word ->
    [android_phone] Bilgisayarda
    [iphone] Bilgisayarda
    [ipad] Bilgisayarda
   *[computer] O bilgisayarda
}
# “on the computer” before a noun: “the program on the computer”
-the-computer-inside = { $word ->
    [android_phone] bilgisayardaki
    [iphone] bilgisayardaki
    [ipad] bilgisayardaki
   *[computer] o bilgisayardaki
}
-screen-lock = { $word ->
    [android_phone] ekran kilidi
    [iphone] parola
    [ipad] parola
   *[computer] parola
}
-device-settings = { $word ->
    [android_phone] Android ayarlarında
    [iphone] Ayarlar uygulamasında
    [ipad] Ayarlar uygulamasında
   *[computer] bilgisayarınızın ayarlarında
}
-device-settings-first = { $word ->
    [android_phone] Android ayarlarında
    [iphone] Ayarlar uygulamasında
    [ipad] Ayarlar uygulamasında
   *[computer] Bilgisayarınızın ayarlarında
}
-check-method = { $word ->
    [fingerprint] parmak izinizle
    [face] yüzünüzle
    [screen_lock] ekran kilidinizle
    [face_id] Face ID ile
    [touch_id] Touch ID ile
    [windows_hello] Windows Hello ile
    [password] parolanızla
   *[then_verify] kimlik doğrulamasıyla
}
-check-method-first = { $word ->
    [fingerprint] Parmak izinizle
    [face] Yüzünüzle
    [screen_lock] Ekran kilidinizle
    [face_id] Face ID ile
    [touch_id] Touch ID ile
    [windows_hello] Windows Hello ile
    [password] Parolanızla
   *[then_verify] Kimlik doğrulamasıyla
}
# The names of the parts stand before “bölümü”, which takes the ending. This one is no name, so it takes it itself.
-unnamed-service = { $case ->
   *[nominative] Adsız hizmet
    [genitive] Adsız hizmetin
    [genitive_inside] adsız hizmetin
    [dative] Adsız hizmete
}
-safety-level = { $word ->
    [open] Açık
    [balanced] Dengeli
    [careful] Dikkatli
    [locked] Kilitli
   *[custom] Özel
}
