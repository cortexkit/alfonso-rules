# After “Définissez”
-screen-lock = { $word ->
    [android_phone] un verrouillage de l’écran
    [iphone] un code
    [ipad] un code
   *[computer] un mot de passe
}

# Before “seul ne suffit pas”
-screen-lock-the = { $word ->
    [android_phone] le verrouillage de l’écran
    [iphone] le code
    [ipad] le code
   *[computer] le mot de passe
}

# After “n’a pas de”
-screen-lock-bare = { $word ->
    [android_phone] verrouillage de l’écran
    [iphone] code
    [ipad] code
   *[computer] mot de passe
}

# After “dans”
-device-settings = { $word ->
    [android_phone] les paramètres d’Android
    [iphone] les Réglages
    [ipad] les Réglages
   *[computer] les réglages de votre ordinateur
}

# After “avec”

# Alone, at the beginning of a sentence, and inside of one
-unnamed-service = { $form ->
   *[label] Service sans nom
    [first] Un service sans nom
    [inside] un service sans nom
}

-safety-level = { $word ->
    [open] Ouvert
    [balanced] Équilibré
    [careful] Prudent
    [locked] Verrouillé
   *[custom] Personnalisé
}
