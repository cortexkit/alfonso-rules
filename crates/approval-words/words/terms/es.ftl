-this-device = { $word ->
    [android_phone] este teléfono
    [iphone] este iPhone
    [ipad] este iPad
   *[computer] este equipo
}
-this-device-first = { $word ->
    [android_phone] Este teléfono
    [iphone] Este iPhone
    [ipad] Este iPad
   *[computer] Este equipo
}
-screen-lock = { $word ->
    [android_phone] un bloqueo de pantalla
    [iphone] un código
    [ipad] un código
   *[computer] una contraseña
}
-device-settings = { $word ->
    [android_phone] los ajustes de Android
    [iphone] Ajustes
    [ipad] Ajustes
   *[computer] los ajustes de tu equipo
}
-check-method = { $word ->
    [fingerprint] tu huella
    [face] tu rostro
    [screen_lock] tu bloqueo de pantalla
    [face_id] Face ID
    [touch_id] Touch ID
    [windows_hello] Windows Hello
    [password] tu contraseña
   *[then_verify] la verificación del sistema
}
# The name of a part stands between quotation marks. This isn't a name, so it has an article instead: “un” in a question and where it's
# mentioned for the first time, “el” or “del” where the sentence is about the one on the card.
-unnamed-service = { $case ->
   *[title] Servicio sin nombre
    [a_first] Un servicio sin nombre
    [a] un servicio sin nombre
    [the_first] El servicio sin nombre
    [the] el servicio sin nombre
    [of_the] del servicio sin nombre
}
-safety-level = { $word ->
    [open] Abierto
    [balanced] Equilibrado
    [careful] Prudente
    [locked] Bloqueado
   *[custom] Personalizado
}
