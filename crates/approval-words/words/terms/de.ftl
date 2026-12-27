-this-device = { $word ->
    [android_phone] dieses Telefon
    [iphone] dieses iPhone
    [ipad] dieses iPad
   *[computer] dieser Computer
}

# The same at the beginning of a sentence.
-this-device-first = { $word ->
    [android_phone] Dieses Telefon
    [iphone] Dieses iPhone
    [ipad] Dieses iPad
   *[computer] Dieser Computer
}

# After “auf”, “von” or “mit”, and where something is allowed to the device.
-this-device-dative = { $word ->
    [android_phone] diesem Telefon
    [iphone] diesem iPhone
    [ipad] diesem iPad
   *[computer] diesem Computer
}

# After “für”, and where somebody confirms the device.
-this-device-accusative = { $word ->
    [android_phone] dieses Telefon
    [iphone] dieses iPhone
    [ipad] dieses iPad
   *[computer] diesen Computer
}

# Whose key or pairing it is.
-this-device-genitive = { $word ->
    [android_phone] dieses Telefons
    [iphone] dieses iPhones
    [ipad] dieses iPads
   *[computer] dieses Computers
}

# After “richte … ein”.
-screen-lock = { $word ->
    [android_phone] eine Bildschirmsperre
    [iphone] einen Code
    [ipad] einen Code
   *[computer] ein Passwort
}

# At the beginning of “… allein reicht nicht”.
-screen-lock-first = { $word ->
    [android_phone] Eine Bildschirmsperre
    [iphone] Ein Code
    [ipad] Ein Code
   *[computer] Ein Passwort
}

# After “hat”, when there is none.
-no-screen-lock = { $word ->
    [android_phone] keine Bildschirmsperre
    [iphone] keinen Code
    [ipad] keinen Code
   *[computer] kein Passwort
}

# After “in”.
-device-settings = { $word ->
    [android_phone] den Android-Einstellungen
    [iphone] „Einstellungen“
    [ipad] „Einstellungen“
   *[computer] den Einstellungen deines Computers
}

# After “mit”.
-check-method = { $word ->
    [fingerprint] deinem Fingerabdruck
    [face] deinem Gesicht
    [screen_lock] deiner Bildschirmsperre
    [face_id] Face ID
    [touch_id] Touch ID
    [windows_hello] Windows Hello
    [password] deinem Passwort
   *[then_verify] der Prüfung des Systems
}

# The usual form is for a heading. The others have an article and stand in a sentence.
-unnamed-service = { $case ->
   *[heading] Unbenannter Dienst
    [first] Ein unbenannter Dienst
    [nominative] ein unbenannter Dienst
    [accusative] einen unbenannten Dienst
    [genitive] eines unbenannten Dienstes
    [dative] Einem unbenannten Dienst
}

-safety-level = { $word ->
    [open] Offen
    [balanced] Ausgewogen
    [careful] Vorsichtig
    [locked] Gesperrt
   *[custom] Angepasst
}
