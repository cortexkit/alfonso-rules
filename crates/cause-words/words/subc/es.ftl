part_busy = «{ $module }» está ocupado con otra cosa en este momento.
    .help = Vuelve a intentarlo en un momento.
part_coming_back = Los datos de «{ $module }» se están restaurando desde una copia de seguridad. Puede tardar horas.
    .help = Después, «{ $module }» volverá a iniciarse. Inténtalo de nuevo entonces.
part_needs_update = «{ $module }» necesita otra parte de { -cortexkit } que falta o es demasiado antigua.
    .help = Comprueba si hay actualizaciones y si está todo instalado.
part_not_installed = { $computer ->
        [here] «{ $module }» no está instalado en este equipo.
        [unnamed] «{ $module }» no está instalado en ese equipo.
       *[other] «{ $module }» no está instalado en { $computer }.
    }
    .help = Instálalo si quieres usarlo.
part_settings_unreadable = { -cortexkit } no puede leer los ajustes que aprobaste, así que «{ $module }» no puede iniciarse.
    .help = Vuelve a aprobar los ajustes o deja que { -cortexkit } se revise a sí mismo.
part_starting = «{ $module }» todavía se está iniciando.
    .help = Vuelve a intentarlo en un momento.
part_stopped = «{ $module }» no está en marcha.
    .help = Vuelve a iniciarlo. Si se detiene otra vez, deja que { -cortexkit } se revise a sí mismo.
part_switched_off = «{ $module }» está desactivado.
    .help = Actívalo si quieres usarlo.
part_waits_for_settings = «{ $module }» no puede iniciarse hasta que se apruebe un cambio en sus ajustes o en el programa.
    .help = Revisa los cambios que esperan tu aprobación.
update_cut_off = La última actualización terminó sin comunicar el resultado.
    .help = Vuelve a iniciar la actualización. Terminará lo que falte o lo deshará.
verify_another_open = { -cortexkit } sigue esperando la respuesta a un «Verifica que eres tú» anterior.
    .help = Responde a esa pregunta o ciérrala, y vuelve a intentarlo.
verify_declined = Se respondió que no a «Verifica que eres tú».
verify_failed = { -cortexkit } no pudo comprobar que eres tú.
    .help = Vuelve a intentarlo. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
verify_needs_setup = { $computer ->
        [here] Este equipo aún no está configurado para «Verifica que eres tú».
        [unnamed] Ese equipo aún no está configurado para «Verifica que eres tú».
       *[other] { $computer } aún no está configurado para «Verifica que eres tú».
    }
    .help = Vuelve a ejecutar la configuración inicial. Completará lo que falte.
verify_no_password = { $computer ->
        [here] Tu cuenta de usuario en este equipo no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
        [unnamed] Tu cuenta de usuario en ese equipo no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
       *[other] Tu cuenta de usuario en { $computer } no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
    }
    .help = Ponle una contraseña y vuelve a intentarlo.
verify_nobody_here = { $computer ->
        [here] Nadie ha iniciado sesión en este equipo, así que no se pudo mostrar «Verifica que eres tú».
        [unnamed] Nadie ha iniciado sesión en ese equipo, así que no se pudo mostrar «Verifica que eres tú».
       *[other] Nadie ha iniciado sesión en { $computer }, así que no se pudo mostrar «Verifica que eres tú».
    }
    .help = Inicia sesión directamente en el equipo y vuelve a intentarlo.
verify_not_for_root = { $computer ->
        [here] { -cortexkit } funciona en este equipo con la cuenta «root», y «Verifica que eres tú» no sirve para esa cuenta.
        [unnamed] { -cortexkit } funciona en ese equipo con la cuenta «root», y «Verifica que eres tú» no sirve para esa cuenta.
       *[other] { -cortexkit } funciona en { $computer } con la cuenta «root», y «Verifica que eres tú» no sirve para esa cuenta.
    }
    .help = Instala y usa { -cortexkit } con tu propia cuenta de usuario.
verify_not_possible = { $computer ->
        [here] «Verifica que eres tú» no funciona en este equipo.
        [unnamed] «Verifica que eres tú» no funciona en ese equipo.
       *[other] «Verifica que eres tú» no funciona en { $computer }.
    }
verify_only_in_app = Esto no se puede confirmar desde un terminal.
    .help = Hazlo en Alfonso.
verify_timed_out = Nadie respondió a tiempo a «Verifica que eres tú».
    .help = Vuelve a intentarlo y responde a la pregunta.
verify_wait_a_moment = Se respondió varias veces que no a «Verifica que eres tú», así que la próxima pregunta tiene que esperar.
    .help = Vuelve a intentarlo en { LEFT($until) }.
verify_withdrawn = «Verifica que eres tú» se cerró antes de que se aceptara una respuesta.
    .help = Vuelve a intentarlo si todavía quieres hacerlo.
verify_wrong_password = La contraseña no se confirmó.
    .help = Vuelve a intentarlo con la contraseña con la que inicias sesión en el equipo.
