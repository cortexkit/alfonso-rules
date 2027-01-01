settings_waits = { $home ->
    [unnamed] El equipo preguntará una vez por { WORDS($device, -this-device) }
   *[other] { $home } preguntará una vez por { WORDS($device, -this-device) }
}
settings_waits_then = { $home ->
    [unnamed] Responde aquí y luego permite que { WORDS($device, -this-device) } pueda aprobar en el equipo. Solo entonces contará tu respuesta.
   *[other] Responde aquí y luego permite que { WORDS($device, -this-device) } pueda aprobar en { $home }. Solo entonces contará tu respuesta.
}
settings_not_listed = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } no puede aprobar en el equipo
   *[other] { WORDS($device, -this-device-first) } no puede aprobar en { $home }
}
settings_not_listed_there = { $home ->
    [unnamed] El equipo no acepta respuestas de { WORDS($device, -this-device) }. Aprueba o deshaz este cambio directamente en el equipo.
   *[other] { $home } no acepta respuestas de { WORDS($device, -this-device) }. Aprueba o deshaz este cambio directamente en { $home }.
}
settings_open_computer = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } en el equipo
   *[other] { WORDS($device, -this-device-first) } en { $home }
}
verify_there = { $home ->
    [unnamed] Confirma esto en el equipo
   *[other] Confirma esto en { $home }
}
verify_waits = { $home ->
    [unnamed] El equipo todavía no ha permitido aprobaciones de { WORDS($device, -this-device) }, así que un sí desde aquí no cuenta.
   *[other] { $home } todavía no ha permitido aprobaciones de { WORDS($device, -this-device) }, así que un sí desde aquí no cuenta.
}
verify_not_listed = { $home ->
    [unnamed] El equipo no acepta aprobaciones de { WORDS($device, -this-device) }, así que un sí desde aquí no cuenta.
   *[other] { $home } no acepta aprobaciones de { WORDS($device, -this-device) }, así que un sí desde aquí no cuenta.
}
computer_not_listed = { $home ->
    [unnamed] El equipo no acepta aprobaciones de { WORDS($device, -this-device) }
   *[other] { $home } no acepta aprobaciones de { WORDS($device, -this-device) }
}
computer_not_listed_then = { $home ->
    [unnamed] Confirma los cambios de ajustes y las solicitudes de «Verifica que eres tú» directamente en el equipo. Si vuelves a preguntar, el equipo preguntará una vez más después de la próxima aprobación de { WORDS($device, -this-device) }.
   *[other] Confirma los cambios de ajustes y las solicitudes de «Verifica que eres tú» directamente en { $home }. Si vuelves a preguntar, { $home } preguntará una vez más después de la próxima aprobación de { WORDS($device, -this-device) }.
}
ask_again = Volver a preguntar
ask_again_refused = { $home ->
    [unnamed] No funcionó. No ha cambiado nada en el equipo.
   *[other] No funcionó. No ha cambiado nada en { $home }.
}
ask_again_unknown = No se sabe si funcionó.

vault_waits = { $home ->
    [unnamed] Desde { WORDS($device, -this-device) } aún no puedes usar los secretos de esta bóveda. En el equipo donde está la bóveda, abre «Equipos» en Alfonso y permite el acceso desde { WORDS($device, -this-device) }. También puedes ejecutar el comando de abajo en el equipo de la bóveda.
   *[other] Desde { WORDS($device, -this-device) } aún no puedes usar los secretos de la bóveda de { $home }. En { $home }, abre «Equipos» en Alfonso y permite el acceso desde { WORDS($device, -this-device) }. También puedes ejecutar el comando de abajo en { $home }.
}
