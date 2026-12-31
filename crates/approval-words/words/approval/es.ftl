act_decline = Rechazar
approval_access_added = Acceso añadido
approval_allowed = Permitido
approval_already = Ya se respondió: «{ $choice }»
approval_always_allowed = Permitido siempre
approval_asked_on = { $home ->
    [unnamed] Se pidió en el equipo
   *[other] Se pidió en { $home }
}
approval_away = { $home ->
    [unnamed] Esta solicitud se abrirá en cuanto el equipo vuelva a responder.
   *[other] Esta solicitud se abrirá en cuanto { $home } vuelva a responder.
}
approval_by_fonso = Un Fonso respondió: «{ $choice }»
approval_continue = Responde en menos de { COUNTDOWN($until) } para continuar ahora
approval_declined = Rechazado
approval_elsewhere = Responde a esta solicitud desde otro dispositivo.
approval_end_unknown = La solicitud sigue abierta. { WORDS($device, -this-device-first) } no sabe hasta cuándo.
approval_everywhere = En todos los equipos
approval_expired = La solicitud caducó
approval_expired_unanswered = La solicitud caducó sin respuesta
approval_expires_in = Caduca en { COUNTDOWN($until) }
approval_filed_by = Presentada por «{ $part }»
approval_fonso_allowed = Un Fonso lo permitió
approval_fonso_decides = Esto lo decide un Fonso. No tienes que hacer nada.
approval_fonso_declined = Un Fonso rechazó la solicitud
approval_gone = Esta solicitud no está disponible
approval_gone_from = { $home ->
    [unnamed] El equipo ya no la tiene. Puede que ya se haya respondido, se haya retirado o haya caducado.
   *[other] { $home } ya no la tiene. Puede que ya se haya respondido, se haya retirado o haya caducado.
}
approval_informs = Aquí no hay nada que responder. Los detalles de abajo explican qué hacer.
approval_needed = Se necesita aprobación
approval_not_built = Esta versión de Alfonso no puede permitir este tipo de solicitud. Aun así, puedes rechazarla.
approval_not_known = { $home ->
    [unnamed] No se sabe si esto se permitió. Compruébalo en el equipo.
   *[other] No se sabe si esto se permitió. Compruébalo en { $home }.
}
approval_on = { $home ->
    [unnamed] En el equipo
   *[other] En { $home }
}
approval_only_no = Esta solicitud solo se puede rechazar.
approval_open_newer = Abrir la más reciente
approval_open_permissions = Abrir Permisos
approval_opening = Abriendo la solicitud
approval_other_device = Se respondió desde otro dispositivo: «{ $choice }»
approval_other_device_allowed = Se permitió desde otro dispositivo
approval_other_device_declined = Se rechazó desde otro dispositivo
approval_person_stopped = Lo detuviste tú
approval_recorded = Aprobación registrada
approval_replaced = Esta solicitud se reemplazó por una más reciente
approval_sending = Enviando tu respuesta…
approval_sign_in_on = { $home ->
    [unnamed] Inicia sesión en el equipo
   *[other] Inicia sesión en { $home }
}
approval_silence = Si no respondes: «{ $choice }»
approval_trial = Lo que mostró una prueba
approval_unclear = Ya se respondió, con una opción que esta aplicación no reconoce
approval_unsure = Comprobando si llegó tu respuesta…
approval_verifying = Esperando a que verifiques que eres tú…
approval_withdrawn = Se retiró antes de que respondieras
approval_worker_title = La tarea del agente auxiliar: «{ $text }»
approval_you_allowed = Lo permitiste
approval_you_chose = Elegiste: «{ $choice }»
approval_you_declined = Rechazaste la solicitud
cant_reach = { $home ->
    [unnamed] No se puede conectar con el equipo
   *[other] No se puede conectar con { $home }
}
capabilities_title = Lo que puede hacer
check_line = { $who } · «{ $choice }» · { $place }
check_line_nobody = «{ $choice }» · { $place }
check_on = { $home ->
    [unnamed] en el equipo
   *[other] en { $home }
}
check_title = Verifica que eres tú
choice_always = Permitir siempre
choice_for_now = Permitir
choice_then_a_tap = A partir de entonces, basta con un toque para permisos cotidianos como este.
choice_unreadable = Esta versión de Alfonso no puede leer esta opción.
comparison_rest = Todo lo demás es igual que en la versión { $version }.
comparison_rest_quoted = Todo lo demás es igual que en la versión «{ $version }».
comparison_title = Qué cambió
details = Detalles
entry_added = Añadido
entry_changed = Modificado
entry_removed = Quitado
escape_keeps_running = Si lo permites, seguirá ejecutándose en segundo plano.
escape_lookalikes = Los caracteres subrayados se pueden confundir con otros. Compruébalos antes de tocar «Ejecutar una vez».
escape_lookalikes_always = Los caracteres subrayados se pueden confundir con otros. Compruébalos antes de tocar «Ejecutar una vez» o «Permitir siempre…».
escape_lookalikes_only = Los caracteres subrayados se pueden confundir con otros.
escape_title = ¿Ejecutar un comando fuera del entorno aislado?
escape_warning = Se ejecuta fuera del entorno aislado, con acceso completo a tus credenciales y archivos.
field_cleared = Lo que escribiste se borró de esta pantalla. Vuelve a escribirlo.
field_sealed = { $home ->
    [unnamed] Cifrado en { WORDS($device, -this-device) }. Solo puede abrirlo { $requester } en el equipo.
   *[other] Cifrado en { WORDS($device, -this-device) }. Solo puede abrirlo { $requester } en { $home }.
}
field_sealed_nobody = { $home ->
    [unnamed] Cifrado en { WORDS($device, -this-device) }. Solo puede abrirlo el equipo.
   *[other] Cifrado en { WORDS($device, -this-device) }. Solo puede abrirlo { $home }.
}
field_too_long = El texto es demasiado largo para esta solicitud.
field_type_first = Escríbelo primero.
field_type_here = Escríbelo aquí
install_you_allow = Lo que permites
line_changed = La solicitud cambió. Revísala de nuevo.
line_choice_gone = Esta solicitud cambió mientras elegías. «{ $choice }» ya no está; el resto de tu selección se conserva.
line_choices_gone = Esta solicitud cambió mientras elegías. { $choices } ya no están; el resto de tu selección se conserva.
line_choices_gone_unnamed = { $count ->
    [one] Esta solicitud cambió mientras elegías. Una de las opciones que marcaste ya no está; las demás se conservan.
   *[other] Esta solicitud cambió mientras elegías. { $count } de las opciones que marcaste ya no están; las demás se conservan.
}
line_confirmation_now_needed = No se aprobó nada. Ahora esta solicitud requiere que verifiques que eres tú.
line_key_gone = { $device ->
    [android_phone] Android eliminó la clave de aprobación de este teléfono, por ejemplo porque se cambió el bloqueo de pantalla. Vuelve a configurar las aprobaciones.
   *[other] { WORDS($device, -this-device-first) } ya no puede usar su clave de aprobación. Vuelve a configurar las aprobaciones.
}
line_no_check = { WORDS($device, -this-device-first) } no pudo verificar que eres tú. Inténtalo de nuevo.
line_no_finger = { WORDS($device, -this-device-first) } necesita una huella o tu rostro para verificar que eres tú; con { WORDS($device, -screen-lock) } no basta. Añade una huella o tu rostro en { WORDS($device, -device-settings) }.
line_no_screen_lock = { WORDS($device, -this-device-first) } no tiene { WORDS($device, -screen-lock) }, así que no puede verificar que eres tú. Configura { WORDS($device, -screen-lock) } en { WORDS($device, -device-settings) }.
line_no_sensor = { WORDS($device, -this-device-first) } no puede verificar que eres tú. Para eso necesita una huella o tu rostro, y no tiene sensor para ninguno de los dos. Aprueba desde otro dispositivo.

line_no_sensor_delete = { WORDS($device, -this-device-first) } no puede verificar que eres tú. Para eso necesita una huella o tu rostro, y no tiene sensor para ninguno de los dos. Para eliminar, usa otro dispositivo.
line_not_answered = No se respondió a la solicitud. Inténtalo de nuevo.
line_not_offered = Esta opción ya no está disponible. Vuelve a abrir la tarjeta.
line_not_sent = { $home ->
    [unnamed] No se envió nada. No se pudo conectar con el equipo.
   *[other] No se envió nada. No se pudo conectar con { $home }.
}
line_nothing_approved = No se aprobó nada. La verificación de que eres tú no se completó.
line_phone_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } no puede responder a las solicitudes de aprobación del equipo.
   *[other] { WORDS($device, -this-device-first) } no puede responder a las solicitudes de aprobación de { $home }.
}
line_replaced = Esta solicitud cambió mientras la tenías abierta. Vuelve a revisarla.
line_wrong_choices = No se pudo enviar esta selección. Revisa la tarjeta y vuelve a elegir.
media_allow_once = Aprobar una vez
media_deny = Rechazar
name_alone = { $text }
no_not_read_yet = { $home ->
    [unnamed] Comprobando la solicitud en el equipo…
   *[other] Comprobando la solicitud en { $home }…
}
no_too_old = { $home ->
    [unnamed] Para aprobar esto desde aquí, actualiza CortexKit en el equipo.
   *[other] Para aprobar esto desde aquí, actualiza CortexKit en { $home }.
}
offer_armed = Toca otra vez para permitir
offer_armed_danger = Toca otra vez para permitir este acceso mucho más amplio
offer_armed_decline = Toca otra vez para elegir esto
offer_checks = Para aprobar, verifica que eres tú
offer_danger = Zona de peligro
offer_danger_explained = Estas opciones permiten mucho más de lo que pide esta solicitud.
only_app_not_proven = { WORDS($device, -this-device-first) } no puede demostrar que usa la aplicación oficial de Alfonso, así que no puede aprobar la ejecución de este comando. Aun así, puedes rechazar la solicitud.
only_hidden = Esta solicitud tiene caracteres que { WORDS($device, -this-device) } no puede mostrar, así que no se puede permitir desde aquí. Aun así, puedes rechazarla.
only_input = Para permitir esto hay que escribir algo, y esta versión de Alfonso todavía no ofrece esa posibilidad. Aun así, puedes rechazar la solicitud.
only_no_computer = { WORDS($device, -this-device-first) } no sabe a qué equipo se refiere esta solicitud, así que no se puede permitir desde aquí. Aun así, puedes rechazarla.
only_unanswerable = Esta versión de Alfonso no puede leer esta solicitud, así que no se puede responder desde aquí.
only_unreadable = { $asker ->
    [worker] { $fonso ->
        [unnamed] Esta versión de Alfonso no puede leer lo que pide un agente auxiliar de un Fonso, así que no se puede permitir desde aquí. Aun así, puedes rechazarlo.
       *[other] Esta versión de Alfonso no puede leer lo que pide un agente auxiliar de { $fonso }, así que no se puede permitir desde aquí. Aun así, puedes rechazarlo.
    }
   *[other] { $fonso ->
        [unnamed] Esta versión de Alfonso no puede leer lo que pide un Fonso, así que no se puede permitir desde aquí. Aun así, puedes rechazarlo.
       *[other] Esta versión de Alfonso no puede leer lo que pide { $fonso }, así que no se puede permitir desde aquí. Aun así, puedes rechazarlo.
    }
    [program] Esta versión de Alfonso no puede leer lo que pide { $program }, así que no se puede permitir desde aquí. Aun así, puedes rechazarlo.
    [quick] Esta versión de Alfonso no puede leer lo que pide un chat rápido, así que no se puede permitir desde aquí. Aun así, puedes rechazarlo.
    [nobody] Esta versión de Alfonso no puede leer esta solicitud, así que no se puede permitir desde aquí. Aun así, puedes rechazarla.
}
outcome_chat_ended = Aprobado, pero no se ejecutó: el chat del Fonso terminó antes.
outcome_done = Terminado
outcome_newer = Aprobado. Actualiza la aplicación para ver qué pasó después.
outcome_not_done = Aprobado, pero no se ejecutó.
outcome_not_recorded = Aprobado, pero no se ejecutó: el equipo no pudo registrar el permiso.
outcome_refused = Aprobado, pero no se ejecutó: la ejecución se rechazó justo antes de empezar.
outcome_settings_allowed = El equipo comprueba la aprobación antes de cambiar nada.
outcome_target_gone = Aprobado, pero no se ejecutó: aquello a lo que se refería ya no está.
outcome_unknown = Aprobado; no se conoce el resultado
outcome_vault_access_allowed = Ya puede usar este acceso.
outcome_vault_access_new_plugin = El complemento ya puede iniciar sesión.
outcome_waiting = Esperando a que el Fonso haga uso del permiso.
parts = { $first } · { $second }
pick_at_least = Elige al menos { $minimum }
pick_between = Elige entre { $minimum } y { $maximum }
pick_exactly = Elige { $count }
pick_first_in = Elige primero en «{ $section }».
pick_first_known = { $what ->
    [one_mailbox] Elige primero un buzón.
    [some_mailboxes] Elige primero al menos un buzón.
    [one_calendar] Elige primero un calendario.
   *[some_calendars] Elige primero al menos un calendario.
}
pick_first_one = Elige primero un elemento ({ $noun }).
pick_first_some = Elige primero al menos un elemento ({ $noun }).
pick_more = { $count } más, solo si lo permites todo.
pick_more_mailboxes = { $count ->
    [one] { $count } buzón más, solo con la cuenta entera.
    [many] { $count } de buzones más, solo con la cuenta entera.
   *[other] { $count } buzones más, solo con la cuenta entera.
}
pick_no_new = Lo que se añada a { $thing } ya no se incluirá.
pick_no_new_mailboxes = Los buzones nuevos de { $account } ya no se incluirán.
pick_no_new_mailboxes_nor_more = { $count ->
    [one] Los buzones nuevos de { $account } ya no se incluirán, ni tampoco el que no aparece en la lista.
    [many] Los buzones nuevos de { $account } ya no se incluirán, ni tampoco los que no aparecen en la lista ({ $count }).
   *[other] Los buzones nuevos de { $account } ya no se incluirán, ni tampoco los { $count } que no aparecen en la lista.
}
pick_no_new_nor_more = { $count ->
    [one] Lo que se añada a { $thing } ya no se incluirá, ni tampoco el elemento que no aparece en la lista.
    [many] Lo que se añada a { $thing } ya no se incluirá, ni tampoco los elementos que no aparecen en la lista ({ $count }).
   *[other] Lo que se añada a { $thing } ya no se incluirá, ni tampoco los { $count } elementos que no aparecen en la lista.
}
pick_none = No elijas nada
pick_one_or_two = Elige 1 o 2
pick_stays_out = Queda fuera si no lo marcas
pick_too_many = Máximo que se puede marcar por separado: { $maximum }.
pick_up_to = Elige hasta { $maximum }
programs_ask = ¿Permitir siempre que estos programas se ejecuten en este proyecto fuera del entorno aislado?
programs_ask_worktrees = ¿Permitir siempre que estos programas se ejecuten en este proyecto y en sus demás copias de trabajo fuera del entorno aislado?
programs_from_now_on = A partir de ahora
programs_hidden = Estos programas o carpetas tienen caracteres que { WORDS($device, -this-device) } no puede mostrar, así que no se pueden permitir desde aquí.
programs_not_plain = Estos programas o carpetas no están escritos como rutas simples, así que no se pueden permitir desde aquí.
programs_programs = Programas
programs_project = Proyecto
programs_warning = El Fonso puede hacer que estos programas ejecuten cualquier código con todos tus permisos. Puede hacerlo mediante las opciones de esos programas o los archivos de compilación del proyecto.
programs_worktrees = También en las demás copias de trabajo de este proyecto
quick_project = En el proyecto «{ $project }»
quoted = «{ $text }»
request_also_covers = Esta solicitud también incluye

request_covers = Esta solicitud incluye

send_answer_again = Enviar la respuesta de nuevo
settings_expired = Esta solicitud terminó sin respuesta
settings_keep = Conservar los ajustes aprobados
settings_leave = No usar los ajustes nuevos
settings_still_wait = Los cambios siguen pendientes. Llegará una nueva solicitud para aprobarlos.
settings_undo = { $count ->
    [one] Deshacer el cambio
   *[other] Deshacer los cambios
}
sign_in_button_there = En ese equipo, abre esta misma tarjeta en Alfonso para ver el botón.
source_in = Código fuente ({ $programming_language })
text_changed = El texto cambió. Vuelve a leerlo.
text_not_opened = No se pudo abrir el texto.
text_opening = Abriendo…
text_scroll = Desplázate hasta el final para permitir
text_shown_here = { $label } · Solo se muestra aquí
ticks_not_read = No se pudo leer qué se permitiría. Inténtalo de nuevo.
ticks_reading = Leyendo qué se permitiría…
ticks_to_the_end = Desplázate hasta el final para ver qué se permitiría.
try_again = Reintentar
vault_asking = { $home ->
    [unnamed] Consultando la bóveda en el equipo…
   *[other] Consultando la bóveda en { $home }…
}
vault_can_close = Puedes cerrar esta página.
vault_maybe = Puede que esto ya esté permitido. Si todavía hace falta, se te volverá a preguntar. Mira en «Permisos».
vault_not_heard = { $asker ->
    [worker] { $fonso ->
        [unnamed] Esto está permitido, pero puede que un agente auxiliar de un Fonso todavía no lo sepa. Mira en «Permisos».
       *[other] Esto está permitido, pero puede que un agente auxiliar de { $fonso } todavía no lo sepa. Mira en «Permisos».
    }
   *[other] { $fonso ->
        [unnamed] Esto está permitido, pero puede que un Fonso todavía no lo sepa. Mira en «Permisos».
       *[other] Esto está permitido, pero puede que { $fonso } todavía no lo sepa. Mira en «Permisos».
    }
    [program] Esto está permitido, pero puede que { $program } todavía no lo sepa. Mira en «Permisos».
    [quick] Esto está permitido, pero puede que un chat rápido todavía no lo sepa. Mira en «Permisos».
    [nobody] Esto está permitido, pero puede que el Fonso todavía no lo sepa. Mira en «Permisos».
}
vault_telling = { $asker ->
    [worker] { $fonso ->
        [unnamed] Avisando a un agente auxiliar de un Fonso…
       *[other] Avisando a un agente auxiliar de { $fonso }…
    }
   *[other] { $fonso ->
        [unnamed] Avisando a un Fonso…
       *[other] Avisando a { $fonso }…
    }
    [program] Avisando a { $program }…
    [quick] Avisando a un chat rápido…
    [nobody] Avisando al Fonso…
}
vault_unsure = { $home ->
    [unnamed] Puede que el equipo ya lo haya permitido. Se vuelve a enviar la misma respuesta, que cuenta una sola vez.
   *[other] Puede que { $home } ya lo haya permitido. Se vuelve a enviar la misma respuesta, que cuenta una sola vez.
}
who_asks = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agente auxiliar pregunta
       *[other] Un agente auxiliar de { $fonso } pregunta
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso pregunta
       *[other] { $fonso } pregunta
    }
    [program] { $program } pregunta
    [quick] Un chat rápido pregunta
    [nobody] Se necesita aprobación
}
why_in_words = { $fonso ->
    [unnamed] Por qué, en palabras del Fonso
   *[other] Por qué, en palabras de { $fonso }
}
check_requester = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agente auxiliar de un Fonso
       *[other] Un agente auxiliar de { $fonso }
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso
       *[other] { $fonso }
    }
    [program] { $program }
    [quick] Chat rápido
}
