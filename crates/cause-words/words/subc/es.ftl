answered_elsewhere = La pregunta se respondió en otro lugar o ya se había cerrado. Tu respuesta no se tuvo en cuenta.
approval_key_unknown = Este dispositivo aún no puede aprobar solicitudes en ese equipo.
    .help = Responde en el propio equipo o en otro dispositivo que pueda aprobar solicitudes allí.
approval_key_waits = Este dispositivo espera permiso para aprobar solicitudes en ese equipo.
    .help = Responde en el equipo a la pregunta sobre este dispositivo. Luego vuelve a intentarlo.
approval_proof_invalid = El equipo no pudo verificar tu aprobación. No se aprobó nada.
    .help = Responde en el propio equipo o en otro dispositivo que pueda aprobar solicitudes allí.
computer_needs_sign_in = Inicia sesión en tu cuenta para que { -cortexkit } se ejecute en este equipo.
    .help = Inicia sesión en este equipo.

ask_approver_device = permitir que «{ $device }» ({ $kind ->
        [phone] teléfono
        [paired_computer] equipo vinculado
       *[this_computer] este equipo
    }, { $fingerprint }) apruebe solicitudes en este equipo. Si no esperabas esto, recházalo
    .alone = ¿Permitir que «{ $device }» ({ $kind ->
        [phone] teléfono
        [paired_computer] equipo vinculado
       *[this_computer] este equipo
    }, { $fingerprint }) apruebe solicitudes en este equipo? Si no esperabas esto, recházalo.
ask_approver_key = permitir que «{ $device }» ({ $kind }, { $fingerprint }) apruebe solicitudes en este equipo. Si no esperabas esto, recházalo
    .alone = ¿Permitir que «{ $device }» ({ $kind }, { $fingerprint }) apruebe solicitudes en este equipo? Si no esperabas esto, recházalo.
ask_reset_approvers = crear una lista nueva de dispositivos que pueden aprobar, porque este equipo tiene una identidad nueva en tu cuenta
    .alone = Este equipo tiene una identidad nueva en tu cuenta. ¿Crear una lista nueva de dispositivos que pueden aprobar?

helpers_not_ended = { -cortexkit } no pudo comprobar si ya habían terminado los programas que había iniciado una parte. Los datos de esa parte no se modificaron.
part_busy = La parte «{ $module }» está ocupada con otra cosa en este momento.
    .help = Vuelve a intentarlo en un momento.
part_coming_back = Los datos de «{ $module }» se están restaurando desde una copia de seguridad. Puede tardar horas.
    .help = Después, «{ $module }» volverá a iniciarse. Repite entonces lo que habías pedido.
part_needs_update = «{ $module }» necesita otra parte de { -cortexkit } que falta o es demasiado antigua.
    .help = Comprueba si hay actualizaciones y si está todo instalado.
part_not_installed = { $computer ->
        [here] La parte «{ $module }» no está instalada en este equipo.
        [unnamed] La parte «{ $module }» no está instalada en ese equipo.
       *[other] La parte «{ $module }» no está instalada en { $computer }.
    }
    .help = Instala esa parte si quieres usarla.
part_not_working = «{ $module }» no puede funcionar en este momento.
part_settings_unreadable = { -cortexkit } no puede leer los ajustes que aprobaste, así que «{ $module }» no puede iniciarse.
    .help = Vuelve a aprobar los ajustes o deja que { -cortexkit } se revise a sí mismo.
part_starting = «{ $module }» todavía se está iniciando.
    .help = Vuelve a intentarlo en un momento.
part_stopped = «{ $module }» no está en marcha.
    .help = Vuelve a iniciar esa parte. Si se detiene otra vez, deja que { -cortexkit } se revise a sí mismo.
part_switched_off = La parte «{ $module }» está desactivada.
    .help = Activa esa parte si quieres usarla.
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
    .help = Inicia sesión desde la pantalla de ese equipo y vuelve a intentarlo.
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
verify_withdrawn = «Verifica que eres tú» se cerró antes de que la respuesta surtiera efecto.
    .help = Vuelve a intentarlo si todavía quieres hacerlo.
verify_wrong_password = La contraseña no se confirmó.
    .help = Vuelve a intentarlo con la contraseña con la que inicias sesión en el equipo.

ask_add_parts = añadir { WORDS($parts, -cortexkit-part) } a { -cortexkit }. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Añadir { WORDS($parts, -cortexkit-part) } a { -cortexkit }? { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_approve_review = aprobar la solicitud de { $computer }. Comprueba antes que el código de la pantalla de { $computer } coincide con este: { $code }
    .alone = ¿Aprobar la solicitud de { $computer }? Comprueba antes que el código de la pantalla de { $computer } coincide con este: { $code }
ask_change_level = { $from ->
        [missing] fijar el nivel de seguridad en «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»
        [open] cambiar el nivel de seguridad de «Abierto» a «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»
        [balanced] cambiar el nivel de seguridad de «Equilibrado» a «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»
        [careful] cambiar el nivel de seguridad de «Prudente» a «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»
       *[locked] cambiar el nivel de seguridad de «Bloqueado» a «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»
    }. { $count ->
        [0] No cambia nada más
        [one] Cambia { $count } ajuste
        [many] Cambian { $count } de ajustes
       *[other] Cambian { $count } ajustes
    }. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: programa desconocido
       *[program] { $program ->
            [missing] Atención: programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = { $from ->
        [missing] ¿Fijar el nivel de seguridad en «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»?
        [open] ¿Cambiar el nivel de seguridad de «Abierto» a «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»?
        [balanced] ¿Cambiar el nivel de seguridad de «Equilibrado» a «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»?
        [careful] ¿Cambiar el nivel de seguridad de «Prudente» a «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»?
       *[locked] ¿Cambiar el nivel de seguridad de «Bloqueado» a «{ $to ->
                [open] Abierto
                [balanced] Equilibrado
                [careful] Prudente
               *[locked] Bloqueado
            }»?
    } { $count ->
        [0] No cambia nada más
        [one] Cambia { $count } ajuste
        [many] Cambian { $count } de ajustes
       *[other] Cambian { $count } ajustes
    }. { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: programa desconocido.
       *[program] { $program ->
            [missing] Atención: programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_control_parts = permitir hasta 30 min: parar, iniciar y sustituir partes de { -cortexkit } y aplicar nuevos ajustes. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] ¡Programa desconocido!
       *[program] { $program ->
            [missing] ¡Programa desconocido!
           *[other] Programa: «{ $program }»
        }
    }
    .alone = ¿Permitir hasta 30 min: parar, iniciar y sustituir partes de { -cortexkit } y aplicar nuevos ajustes? { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] ¡Programa desconocido!
       *[program] { $program ->
            [missing] ¡Programa desconocido!
           *[other] Programa: «{ $program }».
        }
    }
ask_delete_account = eliminar tu cuenta de { -cortexkit }. Una vez que empiece la eliminación, no se podrá deshacer
    .alone = ¿Eliminar tu cuenta de { -cortexkit }? Una vez que empiece la eliminación, no se podrá deshacer.
ask_keep_level = mantener el nivel de seguridad incluso tras actualizar. Ahora no cambia ningún ajuste. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: programa desconocido
       *[program] { $program ->
            [missing] Atención: programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Mantener el nivel de seguridad incluso tras actualizar? Ahora no cambia ningún ajuste. { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: programa desconocido.
       *[program] { $program ->
            [missing] Atención: programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_prepare_update = preparar una actualización del servicio de { -cortexkit }. Se comprueba antes de iniciarlo. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: programa desconocido
       *[program] { $program ->
            [missing] Atención: programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Preparar una actualización del servicio de { -cortexkit }? Se comprueba antes de iniciarlo. { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: programa desconocido.
       *[program] { $program ->
            [missing] Atención: programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_protection_off = desactivar la protección de ajustes de { -cortexkit }. Todo programa que ejecutes podrá cambiarlos. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] ¡Programa desconocido!
       *[program] { $program ->
            [missing] ¡Programa desconocido!
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Desactivar la protección de ajustes de { -cortexkit }? Todo programa que ejecutes podrá cambiarlos. { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] ¡Programa desconocido!
       *[program] { $program ->
            [missing] ¡Programa desconocido!
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_protection_on = activar la protección de los ajustes. Un cambio solo valdrá si lo apruebas. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Activar la protección de los ajustes? Un cambio solo valdrá si lo apruebas. { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_release_name = liberar el nombre reservado para «{ $module }». Otro programa podrá usarlo. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Liberar el nombre reservado para «{ $module }»? Otro programa podrá usarlo. { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_reload = reiniciar «{ $module }» para que vuelva a leer sus ajustes. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Reiniciar «{ $module }» para que vuelva a leer sus ajustes? { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_remove_parts = quitar { WORDS($parts, -cortexkit-part) } de { -cortexkit }. Los datos se quedan en este equipo. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Quitar { WORDS($parts, -cortexkit-part) } de { -cortexkit }? Los datos se quedan en este equipo. { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_repair_parts = reparar las entradas de { WORDS($parts, -cortexkit-part) } en los ajustes de { -cortexkit }. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Reparar las entradas de { WORDS($parts, -cortexkit-part) } en los ajustes de { -cortexkit }? { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_rescan = aplicar el archivo de ajustes del servicio de { -cortexkit } tal como esté al confirmar. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: programa desconocido
       *[program] { $program ->
            [missing] Atención: programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Aplicar el archivo de ajustes del servicio de { -cortexkit } tal como esté al confirmar? { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: programa desconocido.
       *[program] { $program ->
            [missing] Atención: programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_restart = reiniciar «{ $module }». { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Reiniciar «{ $module }»? { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_start = iniciar «{ $module }». Esa parte estaba detenida. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Iniciar «{ $module }»? Esa parte estaba detenida. { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_stop = detener «{ $module }». No funcionará hasta que alguien inicie esa parte. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Detener «{ $module }»? No funcionará hasta que alguien inicie esa parte. { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_swap = reemplazar la copia en ejecución de «{ $module }» por una nueva, sin pausa. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Reemplazar la copia en ejecución de «{ $module }» por una nueva, sin pausa? { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
ask_update_service = actualizar el servicio de { -cortexkit } sin reiniciarlo. { $who ->
        [alfonso] Lo pide Alfonso
        [unknown] Atención: lo pide un programa desconocido
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido
           *[other] Lo pide el programa «{ $program }»
        }
    }
    .alone = ¿Actualizar el servicio de { -cortexkit } sin reiniciarlo? { $who ->
        [alfonso] Lo pide Alfonso.
        [unknown] Atención: lo pide un programa desconocido.
       *[program] { $program ->
            [missing] Atención: lo pide un programa desconocido.
           *[other] Lo pide el programa «{ $program }».
        }
    }
continue_no_progress = La restauración se volvió a iniciar tres veces y no avanzó.
    .help = Continúala o deshazla.
module_not_stopped = Una parte de { -cortexkit } no se detuvo, así que sus datos aún no se han podido reemplazar.
    .help = Continúa la restauración para volver a intentarlo.
copied_computer = { $computer ->
        [here] { -cortexkit } se copió a este equipo desde otro, así que aquí todavía no funciona.
        [unnamed] { -cortexkit } se copió a ese equipo desde otro, así que allí todavía no funciona.
       *[other] { -cortexkit } se copió a { $computer } desde otro equipo, así que allí todavía no funciona.
    }
    .help = Elige con cuál de los dos equipos sigues.
replaced_computer = { $computer ->
        [here] Otro equipo ha sustituido a este, así que { -cortexkit } no funciona aquí.
        [unnamed] Otro equipo ha sustituido a ese, así que { -cortexkit } no funciona allí.
       *[other] Otro equipo ha sustituido a { $computer }, así que { -cortexkit } no funciona allí.
    }
    .help = { $computer ->
            [here] Sigue con el otro equipo. Si vuelves a usar este, sus Fonsos y los chats de estos pueden eliminarse para siempre.
            [unnamed] Sigue con el otro equipo. Si vuelves a usar el antiguo, sus Fonsos y los chats de estos pueden eliminarse para siempre.
           *[other] Sigue con el otro equipo. Si vuelves a usar { $computer }, sus Fonsos y los chats de estos pueden eliminarse para siempre.
        }
note_approvers_start_anew = Tus dispositivos no podrán aprobar nada aquí hasta que vuelvas a permitírselo.
note_approvers_place_adder = Quien lo añada con este código también podrá aprobar o rechazar solicitudes de este equipo.
