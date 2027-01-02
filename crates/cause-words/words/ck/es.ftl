network_clock_wrong = { $at ->
        [missing] Puede que el reloj de este equipo esté mal.
       *[other] Puede que el reloj de este equipo esté mal. Marca esto: { $at }.
    }
    .help = Ajusta el reloj y vuelve a intentarlo.

account_deletion_pending = { $at ->
        [missing] La eliminación de tu cuenta de { -cortexkit } está pendiente.
       *[other] La eliminación de tu cuenta de { -cortexkit } está pendiente. No se eliminará antes del { DAY($at) }.
    }
    .help = Detén la eliminación si quieres conservar tu cuenta.
account_has_no_password = { $computer ->
        [here] Tu cuenta de usuario en este equipo no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
        [unnamed] Tu cuenta de usuario en ese equipo no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
       *[other] Tu cuenta de usuario en { $computer } no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
    }
    .help = Ponle una contraseña y vuelve a intentarlo.
administrator_needed = { $computer ->
        [here] Tu cuenta de usuario en este equipo no tiene permiso para hacer este cambio.
        [unnamed] Tu cuenta de usuario en ese equipo no tiene permiso para hacer este cambio.
       *[other] Tu cuenta de usuario en { $computer } no tiene permiso para hacer este cambio.
    }
    .help = Alguien con una cuenta de administrador en el equipo puede terminar la configuración inicial.
agent_bad_command = El asistente de diagnóstico no puede hacer eso en este momento.
agent_busy = El asistente de diagnóstico todavía está respondiendo.
    .help = Espera su respuesta o detenla.
agent_failed = El asistente de diagnóstico no pudo continuar.
    .help = Si todavía necesitas ayuda, empieza una nueva conversación con él.
agent_provider_failed = El proveedor de IA no respondió a la pregunta que enviaste al asistente de diagnóstico.
    .help = Vuelve a intentarlo más tarde.
agent_setup_failed = No se pudo instalar el asistente de diagnóstico.
    .help = Comprueba la conexión a internet y vuelve a intentarlo.
agent_sign_in_failed = El asistente de diagnóstico no pudo usar la nueva sesión.
    .help = Comprueba que la cuenta o la clave de API sea la correcta y vuelve a intentarlo.
agent_sign_in_needed = El asistente de diagnóstico necesita su propia sesión.
    .help = Inicia sesión para el asistente o dale una clave de API.
already_opened = La configuración inicial ya abrió la aplicación una vez y no puede comprobarla de nuevo.
    .help = Abre tú la aplicación.
app_being_placed = La nueva versión de la aplicación se está instalando ahora mismo.
app_changed = { $app ->
        [missing] Una aplicación se modificó después de instalarla.
       *[other] { $app } se modificó después de la instalación.
    }
    .help = Vuelve a ejecutar la configuración inicial. Volverá a poner la aplicación correcta.
app_did_not_open = La aplicación pasó la comprobación, pero no se abrió.
    .help = Prueba a abrirla otra vez.
app_files_differ = Los archivos de la aplicación no son los que se descargaron y comprobaron, así que la aplicación no se abrió.
    .help = Vuelve a ejecutar la configuración inicial antes de abrir la aplicación. Volverá a poner la correcta.
app_is_open = La aplicación o una parte de ella sigue en marcha, así que la nueva versión aún no está instalada.
    .help = Cierra la aplicación del todo. Después se podrá instalar la nueva versión.
app_link_changed = { $app ->
        [missing] Una aplicación abre ahora un programa distinto del que se instaló.
       *[other] { $app } abre ahora un programa distinto del que se instaló.
    }
    .help = Vuelve a ejecutar la configuración inicial. Volverá a poner la aplicación correcta.
app_missing = { $app ->
        [missing] Falta una aplicación que estaba instalada.
       *[other] La aplicación { $app } estaba instalada, pero ahora falta.
    }
    .help = Vuelve a ejecutar la configuración inicial. Volverá a poner la aplicación correcta.
app_not_placed = La nueva versión de la aplicación se descargó, pero no se pudo instalar.
    .help = Vuelve a iniciar la actualización.
app_only = El nivel de seguridad no permite unir tus equipos de esta forma.
    .help = Hazlo en Alfonso.
app_state_unknown = No estaba claro si la aplicación estaba abierta, así que la actualización no la tocó.
    .help = La nueva versión de la aplicación llegará con la próxima actualización.
approval_timed_out = Nadie respondió a tiempo a «Verifica que eres tú».
    .help = Vuelve a intentarlo y responde a la pregunta.
approved_settings_unreadable = { -cortexkit } no puede leer los ajustes que aprobaste.
    .help = Vuelve a aprobar los ajustes.
asked_too_often = Hace un momento se respondió que no a «Verifica que eres tú», así que la próxima pregunta tiene que esperar.
    .help = { $wait ->
        [missing] Vuelve a intentarlo en un momento.
       *[other] Vuelve a intentarlo dentro de { $wait }.
    }
backup_not_possible = { -cortexkit } no pudo hacer una copia de seguridad antes de la actualización, así que no se actualizó nada.
    .help = Comprueba que el disco no esté lleno antes de decidir si actualizas sin copia de seguridad.
bad_args = La versión en uso de { -cortexkit } no entiende la solicitud, así que no puede unir tus equipos.
    .help = Actualiza { -cortexkit }.
bootstrap_release_mismatch = Este programa de instalación no corresponde a la versión de { -cortexkit } que debe instalar.
    .help = Descarga el programa de instalación más reciente y abre ese.
cancel_hub_has_other_members = { $computer ->
        [here] Este equipo no puede volver a ser su propio equipo principal.
        [unnamed] Ese equipo no puede volver a ser su propio equipo principal.
       *[other] { $computer } no puede volver a ser su propio equipo principal.
    }
    .help = Mira qué equipos lo usan como equipo principal y si sigue unido a otros equipos.
cancel_hub_move_held = El cambio de equipo principal aún no ha terminado.
    .help = Espera a que termine y vuelve a intentarlo.
cancel_hub_unavailable = La unión de tus equipos aún no se puede cancelar, porque no hay conexión con tu equipo principal.
    .help = Vuelve a intentarlo en un momento.
cancel_join_changed = Mientras se esperaba la confirmación, cambió algo en la unión de tus equipos.
    .help = Vuelve a intentar cancelar la unión.
cancel_pending = { $computer ->
        [here] Este equipo está volviendo a ser su propio equipo principal.
        [unnamed] Ese equipo está volviendo a ser su propio equipo principal.
       *[other] { $computer } está volviendo a ser su propio equipo principal.
    }
    .help = Para ver el resultado, repite el comando de cancelación.
cancel_unavailable = { $computer ->
        [here] Esta versión de { -cortexkit } no puede hacer que este equipo vuelva a ser su propio equipo principal.
        [unnamed] Esta versión de { -cortexkit } no puede hacer que ese equipo vuelva a ser su propio equipo principal.
       *[other] Esta versión de { -cortexkit } no puede hacer que { $computer } vuelva a ser su propio equipo principal.
    }
    .help = Actualiza { -cortexkit }.
cancel_unconfirmed = No está claro si la unión de tus equipos se canceló.
    .help = Mira qué equipo principal estás usando antes de volver a intentarlo.
cancel_verify_declined = La unión de tus equipos no se canceló, porque no se confirmó que eres tú.
    .help = Si quieres cancelarla, vuelve a intentarlo y responde a la pregunta.
cancel_verify_unavailable = { $computer ->
        [here] La unión de tus equipos no se canceló, porque no se pudo mostrar «Verifica que eres tú» en este equipo.
        [unnamed] La unión de tus equipos no se canceló, porque no se pudo mostrar «Verifica que eres tú» en ese equipo.
       *[other] La unión de tus equipos no se canceló, porque no se pudo mostrar «Verifica que eres tú» en { $computer }.
    }
    .help = Vuelve a intentarlo delante del equipo indicado.
cannot_verify = { $computer ->
        [here] No se pudo mostrar «Verifica que eres tú» en este equipo, así que no se aprobó nada.
        [unnamed] No se pudo mostrar «Verifica que eres tú» en ese equipo, así que no se aprobó nada.
       *[other] No se pudo mostrar «Verifica que eres tú» en { $computer }, así que no se aprobó nada.
    }
    .help = Vuelve a intentarlo. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
check_diagnostic = { $module ->
        [missing] La revisión ha anotado detalles que pueden servir si pides ayuda.
       *[other] La revisión ha anotado detalles sobre «{ $module }» que pueden servir si pides ayuda.
    }
check_failed = { $module ->
        [missing] Una parte de la revisión no se pudo terminar.
       *[other] La revisión de «{ $module }» no se pudo terminar.
    }
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez. Si eso no ayuda, pide ayuda en cortexkit.io/support.
check_skipped = { $module ->
        [missing] Una parte de la revisión no se hizo por completo.
       *[other] La revisión de «{ $module }» no se hizo por completo.
    }
check_timed_out = { $module ->
        [missing] Una parte de la revisión tardó demasiado.
       *[other] La revisión de «{ $module }» tardó demasiado.
    }
    .help = Dentro de un momento, deja que { -cortexkit } se revise a sí mismo otra vez.
ckni = Para unir tus equipos hay que responder a unas preguntas, y este programa no puede hacértelas.
    .help = Hazlo en Alfonso.
computer_not_supported = { -cortexkit } no está disponible para este tipo de equipo.
computer_unavailable = { $computer ->
        [missing] No se puede conectar con ese equipo. Es posible que esté apagado, en reposo o sin conexión.
        [unnamed] No se puede conectar con ese equipo. Es posible que esté apagado, en reposo o sin conexión.
       *[other] No se puede conectar con { $computer }. Es posible que esté apagado, en reposo o sin conexión.
    }
    .help = Comprueba que esté encendido y conectado, y vuelve a intentarlo.
contents_unread = { $computer ->
        [here] { -cortexkit } no pudo averiguar qué Fonsos y proyectos hay en este equipo.
        [unnamed] { -cortexkit } no pudo averiguar qué Fonsos y proyectos hay en ese equipo.
       *[other] { -cortexkit } no pudo averiguar qué Fonsos y proyectos hay en { $computer }.
    }
    .help = Vuelve a intentarlo en un momento.
core_update_incomplete = { $updated ->
        [missing] { $not_updated ->
                [missing] El servicio de { -cortexkit } está actualizado, pero el programa «ck» sigue en su versión antigua.
               *[other] El servicio de { -cortexkit } está actualizado, pero el programa «ck» sigue en su versión antigua. Aún sin actualizar: { $not_updated }.
            }
       *[other] { $not_updated ->
                [missing] El servicio de { -cortexkit } está actualizado, pero el programa «ck» sigue en su versión antigua. Ya actualizado: { $updated }.
               *[other] El servicio de { -cortexkit } está actualizado, pero el programa «ck» sigue en su versión antigua. Ya actualizado: { $updated }. Aún sin actualizar: { $not_updated }.
            }
    }
    .help = Vuelve a iniciar la actualización para terminarla.
daemon_busy = El servicio de { -cortexkit } está en marcha, pero no respondió a tiempo.
    .help = Dentro de un momento, deja que { -cortexkit } se revise a sí mismo otra vez.
daemon_connection_lost = La conexión con el servicio de { -cortexkit } se perdió durante la revisión.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez.
daemon_cpu_high = El servicio de { -cortexkit } tiene el procesador más ocupado de lo normal. No tienes que hacer nada.
daemon_not_answering = El servicio de { -cortexkit } no responde.
    .help = Vuelve a iniciar el servicio. Si sigue así, pide ayuda en cortexkit.io/support.
daemon_override_not_answering = El servicio de { -cortexkit } elegido para esta revisión no responde.
    .help = Comprueba que se haya elegido el correcto.
declined = Tus equipos no se unieron, porque no se confirmó que eres tú.
    .help = Vuelve a intentarlo y responde a la pregunta.
devices_unavailable = Tus equipos vinculados aún no se pueden mostrar, porque «{ -connected-devices }» no respondió.
    .help = Vuelve a intentarlo en un momento.
disk_low_space = { $free ->
        [missing] El disco que usa { -cortexkit } está casi lleno.
       *[other] El disco que usa { -cortexkit } está casi lleno. Solo quedan { $free } libres.
    }
    .help = Libera espacio.
disk_too_full = { $needed ->
        [missing] No hay suficiente espacio libre en el disco.
       *[other] No hay suficiente espacio libre en el disco. Se necesitan { $needed }.
    }
    .help = Libera espacio y vuelve a intentarlo.
doctor_context_refused = La revisión no pudo usar los datos adicionales que recibió.
    .help = Deja que { -cortexkit } se revise a sí mismo sin esos datos.
doctor_nested_fix_refused = El asistente de diagnóstico no puede iniciar esta reparación por su cuenta.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez y elige allí la reparación.
doctor_usage = Faltan opciones para la revisión o se usaron opciones que no se pueden combinar.
    .help = Mira qué opciones hay.
download_damaged = El archivo descargado está dañado o no es el correcto.
    .help = Descárgalo otra vez.
download_failed = La descarga no terminó.
    .help = Comprueba la conexión a internet y vuelve a intentarlo.
download_missing = La configuración inicial no puede comprobar la aplicación, porque el archivo descargado ya no está.
    .help = Abre tú la aplicación.
drain_press_r = Pulsa R para reiniciar esta parte ahora.
drain_restarting_now = «{ $module }» se está reiniciando ahora. Solo vuelve a escribirse lo que se está escribiendo en este momento.
drain_time = { $unit ->
        [second] { $count ->
                [one] 1 segundo
                [many] { $count } de segundos
               *[other] { $count } segundos
            }
       *[other] { $count ->
                [one] 1 minuto
                [many] { $count } de minutos
               *[other] { $count } minutos
            }
    }
drain_wait_general = «{ $module }» termina el trabajo que está haciendo antes de reiniciarse. Puede tardar hasta { $left } más.
drain_wait_legacy = «{ $module }» termina el trabajo que está haciendo antes de reiniciarse. Puede tardar hasta { $limit }.
drain_wait_named = { $phase ->
        [answer] Antes de reiniciarse, «{ $module }» solo espera a que termine el paso actual de cada tarea: { $work }. La respuesta que empezó primero lleva { $age } en curso. Quedan como máximo { $left } de espera.
        [tool] Antes de reiniciarse, «{ $module }» solo espera a que termine el paso actual de cada tarea: { $work }. La llamada a una herramienta que empezó primero lleva { $age } en curso. Quedan como máximo { $left } de espera.
       *[other] Antes de reiniciarse, «{ $module }» solo espera a que termine el paso actual de cada tarea: { $work }. El trabajo lleva { $age } en marcha. Quedan como máximo { $left } de espera.
    }
drain_work_count = { $kind ->
        [chat] { $count ->
                [0] algunas respuestas
                [one] una respuesta
                [many] { $count } de respuestas
               *[other] { $count } respuestas
            }
        [worker] { $count ->
                [0] algunas tareas de agentes auxiliares
                [one] una tarea de un agente auxiliar
                [many] { $count } de tareas de agentes auxiliares
               *[other] { $count } tareas de agentes auxiliares
            }
        [consultation] { $count ->
                [0] algunas consultas
                [one] una consulta
                [many] { $count } de consultas
               *[other] { $count } consultas
            }
        [side_question] { $count ->
                [0] algunas preguntas aparte
                [one] una pregunta aparte
                [many] { $count } de preguntas aparte
               *[other] { $count } preguntas aparte
            }
        [automation] { $count ->
                [0] algunas automatizaciones
                [one] una automatización
                [many] { $count } de automatizaciones
               *[other] { $count } automatizaciones
            }
        [summary] { $count ->
                [0] algunos resúmenes
                [one] un resumen
                [many] { $count } de resúmenes
               *[other] { $count } resúmenes
            }
       *[other] { $count ->
                [0] algunas otras tareas
                [one] otra tarea
                [many] { $count } de otras tareas
               *[other] otras { $count } tareas
            }
    }
drain_work_more = { $count ->
        [0] algunas tareas más
        [1] una tarea más
        [many] { $count } de tareas más
       *[other] { $count } tareas más
    }
files_not_saved = La configuración inicial no pudo guardar un archivo que necesita.
    .help = Comprueba que el disco no esté lleno y que tu cuenta tenga permiso para guardar archivos allí. Después, vuelve a intentarlo.
fix_applied = La parte indica que la reparación está hecha.
fix_failed = La parte no pudo hacer la reparación.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez.
fix_finding_gone = El problema para el que se ofrecía esta reparación ya no está.
fix_no_result = No está claro si la reparación funcionó, porque la parte no comunicó el resultado.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez antes de repetir la reparación.
fix_not_available = No hay ninguna reparación que se pueda elegir para este problema.
    .help = Lee lo que aconseja la revisión.
fix_not_safe_to_run = La reparación no se hizo, porque no habría sido seguro.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez antes de repetir la reparación.
fix_not_verified = La parte no se pudo detener para la reparación, porque no se confirmó que eres tú.
    .help = Vuelve a intentarlo y responde a la pregunta.
fix_plan_changed = La reparación haría ahora algo distinto de lo que revisaste.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez y mira la nueva reparación.
fix_program_changed = El programa de la parte cambió entretanto, así que la reparación no se inició.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez antes de repetir la reparación.
fix_refused = La parte se negó a hacer la reparación.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez antes de repetir la reparación.
fix_restart_failed = Después de la reparación, la parte no se pudo dejar como estaba antes: en marcha o detenida.
    .help = Comprueba si está en marcha e iníciala si la necesitas.
fix_risky_not_allowed = Esta reparación tiene riesgos, así que solo se hace si la permites.
    .help = Lee lo que hace antes de permitirla.
fix_stop_failed = La parte no se pudo detener para la reparación.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez antes de repetir la reparación.
folder_has_unknown_files = { $folder ->
        [missing] La carpeta para { -cortexkit } no está vacía y la configuración inicial no reconoce lo que contiene.
       *[other] La carpeta { $folder } para { -cortexkit } no está vacía y la configuración inicial no reconoce lo que contiene.
    }
folder_permissions = { $computer ->
        [here] Es posible que otras cuentas de este equipo tengan acceso a archivos de { -cortexkit }.
        [unnamed] Es posible que otras cuentas de ese equipo tengan acceso a archivos de { -cortexkit }.
       *[other] Es posible que otras cuentas de { $computer } tengan acceso a archivos de { -cortexkit }.
    }
    .help = Asegúrate de que solo tu propia cuenta de usuario pueda abrir los archivos y las carpetas de { -cortexkit }.
fonso_stays_behind = { $fonso ->
        [missing] { $name ->
                [missing] Un Fonso se queda en el equipo donde está.
               *[other] { $name } se queda en el equipo donde está.
            }
        [unnamed] Un Fonso se queda en el equipo donde está.
       *[other] { $fonso } se queda en el equipo donde está.
    }
    .help = { $computer ->
        [missing] { $computer_name ->
                [missing] Funciona en otro equipo.
               *[other] Funciona en { $computer_name }.
            }
        [unnamed] Funciona en otro equipo.
       *[other] Funciona en { $computer }.
    }
hub_change_refused = «{ -connected-devices }» rechazó el cambio al otro equipo principal.
    .help = Mira si hay actualizaciones en todos tus equipos y vuelve a intentarlo.
hub_change_unconfirmed = No está claro qué equipo principal estás usando ahora.
    .help = Compruébalo antes de volver a intentarlo.
hub_changed = { $computer ->
        [missing] El otro equipo cambió a otro equipo principal mientras unías los dos.
        [unnamed] El otro equipo cambió a otro equipo principal mientras unías los dos.
       *[other] { $computer } cambió a otro equipo principal mientras unías los dos.
    }
    .help = Vuelve a intentarlo y comprueba de nuevo qué se incorporará al unir los equipos.
hub_not_named = { $computer ->
        [missing] El otro equipo aún no ha dicho qué equipo principal usa.
        [unnamed] El otro equipo aún no ha dicho qué equipo principal usa.
       *[other] { $computer } aún no ha dicho qué equipo principal usa.
    }
    .help = Comprueba que esté encendido y conectado, y vuelve a intentarlo.
hub_peer_away = { $computer ->
        [here] { $main_computer ->
                [missing] Este equipo no tiene conexión con tu equipo principal. Hasta que se restablezca la conexión, no cambiará nada en los proyectos compartidos de este equipo.
                [unnamed] Este equipo no tiene conexión con tu equipo principal. Hasta que se restablezca la conexión, no cambiará nada en los proyectos compartidos de este equipo.
               *[other] Este equipo no tiene conexión con { $main_computer }, tu equipo principal. Hasta que se restablezca la conexión, no cambiará nada en los proyectos compartidos de este equipo.
            }
        [unnamed] { $main_computer ->
                [missing] Ese equipo no tiene conexión con tu equipo principal. Hasta que se restablezca la conexión, no cambiará nada en los proyectos compartidos de ese equipo.
                [unnamed] Ese equipo no tiene conexión con tu equipo principal. Hasta que se restablezca la conexión, no cambiará nada en los proyectos compartidos de ese equipo.
               *[other] Ese equipo no tiene conexión con { $main_computer }, tu equipo principal. Hasta que se restablezca la conexión, no cambiará nada en los proyectos compartidos de ese equipo.
            }
       *[other] { $main_computer ->
                [missing] { $computer } no tiene conexión con tu equipo principal. Hasta que se restablezca la conexión, no cambiará nada en los proyectos compartidos de { $computer }.
                [unnamed] { $computer } no tiene conexión con tu equipo principal. Hasta que se restablezca la conexión, no cambiará nada en los proyectos compartidos de { $computer }.
               *[other] { $computer } no tiene conexión con { $main_computer }, tu equipo principal. Hasta que se restablezca la conexión, no cambiará nada en los proyectos compartidos de { $computer }.
            }
    }
    .help = Comprueba que tu equipo principal esté encendido y conectado.
hub_signed_out = { $computer ->
        [here] { $main_computer ->
                [missing] La sesión de tu cuenta de { -cortexkit } en este equipo ha terminado, así que no se puede conectar con tu equipo principal.
                [unnamed] La sesión de tu cuenta de { -cortexkit } en este equipo ha terminado, así que no se puede conectar con tu equipo principal.
               *[other] La sesión de tu cuenta de { -cortexkit } en este equipo ha terminado, así que no se puede conectar con { $main_computer }, tu equipo principal.
            }
        [unnamed] { $main_computer ->
                [missing] La sesión de tu cuenta de { -cortexkit } en ese equipo ha terminado, así que no se puede conectar con tu equipo principal.
                [unnamed] La sesión de tu cuenta de { -cortexkit } en ese equipo ha terminado, así que no se puede conectar con tu equipo principal.
               *[other] La sesión de tu cuenta de { -cortexkit } en ese equipo ha terminado, así que no se puede conectar con { $main_computer }, tu equipo principal.
            }
       *[other] { $main_computer ->
                [missing] La sesión de tu cuenta de { -cortexkit } en { $computer } ha terminado, así que no se puede conectar con tu equipo principal.
                [unnamed] La sesión de tu cuenta de { -cortexkit } en { $computer } ha terminado, así que no se puede conectar con tu equipo principal.
               *[other] La sesión de tu cuenta de { -cortexkit } en { $computer } ha terminado, así que no se puede conectar con { $main_computer }, tu equipo principal.
            }
    }
    .help = { $computer ->
        [here] Vuelve a iniciar sesión en este equipo.
        [unnamed] Vuelve a iniciar sesión en ese equipo.
       *[other] Vuelve a iniciar sesión en { $computer }.
    }
guards_pending = Tus equipos aún no se pueden sincronizar, porque una parte de { -cortexkit } en este equipo no ha puesto en pausa los permisos que se aplican en todos tus equipos.
    .help = Actualiza { -cortexkit } en este equipo y vuelve a intentarlo.
hub_unavailable = { $computer ->
        [missing] Tu equipo principal no respondió.
        [unnamed] Tu equipo principal no respondió.
       *[other] { $computer }, tu equipo principal, no respondió.
    }
    .help = Comprueba que esté encendido y conectado, y vuelve a intentarlo.
hub_unknown = { $computer ->
        [missing] No está claro qué equipo principal usa el otro equipo.
        [unnamed] No está claro qué equipo principal usa el otro equipo.
       *[other] No está claro qué equipo principal usa { $computer }.
    }
    .help = Mira si hay actualizaciones en todos tus equipos y vuelve a intentarlo.
hub_verify_busy = { -cortexkit } sigue esperando la respuesta a un «Verifica que eres tú» anterior.
    .help = Responde a esa pregunta o ciérrala, y vuelve a intentarlo.
hub_verify_needs_password = { $computer ->
        [here] Tu cuenta de usuario en este equipo no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
        [unnamed] Tu cuenta de usuario en ese equipo no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
       *[other] Tu cuenta de usuario en { $computer } no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
    }
    .help = Ponle una contraseña y vuelve a intentarlo.
hub_verify_needs_service = { $computer ->
        [here] «Verifica que eres tú» no funciona en este equipo, porque falta la parte de Linux que pide las contraseñas.
        [unnamed] «Verifica que eres tú» no funciona en ese equipo, porque falta la parte de Linux que pide las contraseñas.
       *[other] «Verifica que eres tú» no funciona en { $computer }, porque falta la parte de Linux que pide las contraseñas.
    }
    .help = Alguien con una cuenta de administrador en el equipo puede instalarla. El paquete se llama «polkitd» en Ubuntu y Debian, y «polkit» en Fedora y Red Hat. El escritorio necesita además su propia ventana para contraseñas, por ejemplo «polkit-kde-agent-1». Después, vuelve a intentarlo.
hub_verify_needs_setup = { $computer ->
        [here] Este equipo aún no está configurado para «Verifica que eres tú».
        [unnamed] Ese equipo aún no está configurado para «Verifica que eres tú».
       *[other] { $computer } aún no está configurado para «Verifica que eres tú».
    }
    .help = Vuelve a ejecutar la configuración inicial. Completará lo que falte.
hub_verify_no_presence = { $computer ->
        [here] No se pudo mostrar «Verifica que eres tú» en este equipo.
        [unnamed] No se pudo mostrar «Verifica que eres tú» en ese equipo.
       *[other] No se pudo mostrar «Verifica que eres tú» en { $computer }.
    }
    .help = Desbloquea su pantalla y vuelve a intentarlo allí.
hub_verify_root_user = { $computer ->
        [here] { -cortexkit } funciona en este equipo con la cuenta «root», y «Verifica que eres tú» no sirve para esa cuenta.
        [unnamed] { -cortexkit } funciona en ese equipo con la cuenta «root», y «Verifica que eres tú» no sirve para esa cuenta.
       *[other] { -cortexkit } funciona en { $computer } con la cuenta «root», y «Verifica que eres tú» no sirve para esa cuenta.
    }
    .help = Instala y usa { -cortexkit } con tu propia cuenta de usuario.
hub_verify_timed_out = Nadie respondió a tiempo a «Verifica que eres tú».
    .help = Vuelve a intentarlo y responde a la pregunta.
install_layout_old = El programa «ck» sigue en su antiguo lugar en el disco.
    .help = Vuelve a ejecutar la configuración inicial. Moverá el programa a su nuevo lugar.
install_records_unreadable = { -cortexkit } no se puede actualizar, porque no se puede leer el registro de lo que está instalado.
    .help = Deja que { -cortexkit } se revise a sí mismo y vuelve a intentarlo.
installation_needs_repair = { $computer ->
        [here] En este equipo hay un problema con { -cortexkit }, así que la configuración inicial aún no puede modificarlo.
        [unnamed] En ese equipo hay un problema con { -cortexkit }, así que la configuración inicial aún no puede modificarlo.
       *[other] En { $computer } hay un problema con { -cortexkit }, así que la configuración inicial aún no puede modificarlo.
    }
    .help = Deja que { -cortexkit } se revise a sí mismo y usa las reparaciones que ofrezca. Después, vuelve a intentarlo.
installer_too_new = La versión que se puede descargar en este momento es demasiado antigua para este programa de instalación.
    .help = Vuelve a intentarlo más tarde.
intel_local_ai_unavailable = { $computer ->
        [here] «{ -local-ai-engine }» necesita un Mac con chip de Apple. En este equipo, la búsqueda encuentra las palabras exactas. Un proveedor en internet procesa la voz.
        [unnamed] «{ -local-ai-engine }» necesita un Mac con chip de Apple. En ese equipo, la búsqueda encuentra las palabras exactas. Un proveedor en internet procesa la voz.
       *[other] «{ -local-ai-engine }» necesita un Mac con chip de Apple. En { $computer }, la búsqueda encuentra las palabras exactas. Un proveedor en internet procesa la voz.
    }
intel_packages_pending = { -cortexkit } para los Mac con chip de Intel está en camino. Aún no se puede descargar: { $parts }.
issue_no_targets = No hay ningún informe que se pueda publicar en GitHub.
issue_not_confirmed = No está claro si el informe se publicó en GitHub.
    .help = Comprueba si el informe aparece en GitHub antes de volver a intentar publicarlo.
issue_preview_changed = El informe ha cambiado desde la vista previa, o ahora iría a otro sitio.
    .help = Mira una nueva vista previa.
issue_sign_in_unavailable = El informe no se pudo publicar, porque no hay ninguna sesión iniciada en GitHub CLI.
    .help = Inicia sesión en GitHub CLI y vuelve a intentarlo.
join_agent_archived_in_fleet = Un Fonso que debía incorporarse al unir los equipos está archivado en otro de tus equipos.
    .help = Recupéralo allí y vuelve a intentarlo.
join_agent_conflict = Un Fonso que debía incorporarse al unir los equipos tiene en tus otros equipos otra función, o allí depende de otro Fonso.
    .help = Envía un informe de diagnóstico para que se pueda encontrar la causa.
join_agent_held_in_fleet = Un Fonso que debía incorporarse al unir los equipos ya funciona en otro de tus equipos.
    .help = Envía un informe de diagnóstico para que se pueda encontrar la causa.
join_agent_name_unavailable = { $computer ->
        [here] No se encontró un nombre libre para uno de los Fonsos de este equipo.
        [unnamed] No se encontró un nombre libre para uno de los Fonsos de ese equipo.
       *[other] No se encontró un nombre libre para uno de los Fonsos de { $computer }.
    }
    .help = Ponle otro nombre y vuelve a intentarlo.
join_agent_retired_in_fleet = { $computer ->
        [here] Un Fonso que trabaja en este equipo está jubilado en tus otros equipos.
        [unnamed] Un Fonso que trabaja en ese equipo está jubilado en tus otros equipos.
       *[other] Un Fonso que trabaja en { $computer } está jubilado en tus otros equipos.
    }
    .help = { $computer ->
        [here] Jubílalo también en este equipo y vuelve a intentarlo.
        [unnamed] Jubílalo también en ese equipo y vuelve a intentarlo.
       *[other] Jubílalo también en { $computer } y vuelve a intentarlo.
    }
join_archived_agents_present = { $computer ->
        [here] Un Fonso de este equipo está archivado, así que no puede incorporarse al unir los equipos.
        [unnamed] Un Fonso de ese equipo está archivado, así que no puede incorporarse al unir los equipos.
       *[other] Un Fonso de { $computer } está archivado, así que no puede incorporarse al unir los equipos.
    }
    .help = Primero, sácalo del archivo. Después, vuelve a intentarlo.
join_hub_replaced = Ahora usas otro equipo principal que cuando empezaste a unir tus equipos.
    .help = Vuelve a elegir el equipo principal anterior y prueba otra vez.
join_member_removed = { $computer ->
        [here] Este equipo se quitó hace algún tiempo del grupo de tus otros equipos.
        [unnamed] Ese equipo se quitó hace algún tiempo del grupo de tus otros equipos.
       *[other] { $computer } se quitó hace algún tiempo del grupo de tus otros equipos.
    }
    .help = Vuelve a permitirlo en uno de tus otros equipos y vuelve a intentarlo.
join_not_cancellable = La unión de tus equipos ya ha empezado y no se puede cancelar.
join_record_refused = Tus otros equipos no aceptaron algo que debía incorporarse al unir los equipos.
    .help = Envía un informe de diagnóstico para que se pueda encontrar la causa.
join_residence_unknown = { $computer ->
        [here] { -cortexkit } aún no sabe con certeza qué Fonsos funcionan en este equipo.
        [unnamed] { -cortexkit } aún no sabe con certeza qué Fonsos funcionan en ese equipo.
       *[other] { -cortexkit } aún no sabe con certeza qué Fonsos funcionan en { $computer }.
    }
    .help = Vuelve a intentarlo en un momento.
join_unconfirmed = No está claro si la unión de tus equipos ha empezado.
    .help = Mira qué equipo principal estás usando antes de volver a intentarlo.
list_not_usable = No se pudo usar la lista de versiones nuevas.
    .help = Vuelve a intentarlo más tarde.
lists_parted = { $computer ->
        [missing] Tus equipos ya no están sincronizados: cada uno ha modificado tus Fonsos y proyectos por su cuenta. No se ha perdido nada.
        [unnamed] Tus equipos ya no están sincronizados: cada uno ha modificado tus Fonsos y proyectos por su cuenta. No se ha perdido nada.
       *[other] { $computer } ya no está sincronizado con tus otros equipos: cada uno ha modificado tus Fonsos y proyectos por su cuenta. No se ha perdido nada.
    }
    .help = Actualiza «{ -fonsos-and-projects }» y vuelve a intentarlo.
permission_recovery_unavailable = Para recuperar los permisos hace falta una versión más reciente de «{ -connected-devices }».
    .help = Actualiza «{ -connected-devices }» y vuelve a intentarlo.
split_blocked = No se han vuelto a sincronizar tus equipos.
    .help = Vuelve a intentarlo. Si sigue sin funcionar, envía un informe de diagnóstico.
split_report_changed = Tus Fonsos o proyectos han vuelto a cambiar mientras mirabas las diferencias.
    .help = Mira las diferencias nuevas antes de volver a sincronizar.
message_hub_missing = Aún no se pueden compartir salas, carpetas ni recuerdos, porque ninguno de tus equipos es el equipo principal.
    .help = Elige tu equipo principal.
message_hub_not_chosen = Ninguno de tus equipos vinculados es todavía el equipo principal.
    .help = Elige uno de ellos.
module_admission_refused = { $module ->
        [missing] El servicio de { -cortexkit } se negó a iniciar una parte.
       *[other] El servicio de { -cortexkit } se negó a iniciar «{ $module }».
    }
    .help = Mira si hay actualizaciones. Si eso no ayuda, pide ayuda en cortexkit.io/support.
module_checks_local_only = Las partes de { -cortexkit } no se revisaron, porque eso solo se puede hacer en su propio equipo.
    .help = Deja que { -cortexkit } se revise a sí mismo allí.
module_crash_loop = { $module ->
        [missing] Una parte de { -cortexkit } se detuvo de forma inesperada al menos tres veces en diez minutos.
       *[other] «{ $module }» se detuvo de forma inesperada al menos tres veces en diez minutos.
    }
    .help = Mira si hay actualizaciones. Si eso no ayuda, pide ayuda en cortexkit.io/support.
module_degraded = { $module ->
        [missing] En una parte de { -cortexkit } no funciona todo en este momento.
       *[other] En «{ $module }» no funciona todo en este momento.
    }
    .help = Si sigue así, pide ayuda en cortexkit.io/support.
module_draining = { $module ->
        [missing] Una parte de { -cortexkit } está terminando su trabajo antes de detenerse.
       *[other] «{ $module }» está terminando su trabajo antes de detenerse.
    }
module_failed = { $module ->
        [missing] Una parte de { -cortexkit } no pudo iniciarse o volvió a detenerse.
       *[other] «{ $module }» no pudo iniciarse o volvió a detenerse.
    }
    .help = Vuelve a iniciar esa parte. Si sigue así, pide ayuda en cortexkit.io/support.
module_needs_approval = { $module ->
        [missing] Una parte de { -cortexkit } no puede iniciarse hasta que se apruebe un cambio en sus ajustes o en su programa.
       *[other] «{ $module }» no puede iniciarse hasta que se apruebe un cambio en sus ajustes o en su programa.
    }
    .help = Revisa los cambios que esperan tu aprobación.
module_needs_service_update = «{ $module }» necesita una versión más reciente del servicio de { -cortexkit }.
    .help = Primero, actualiza { -cortexkit }.
module_not_serving = { $module ->
        [missing] Una parte de { -cortexkit } no está en condiciones de trabajar.
       *[other] «{ $module }» no está en condiciones de trabajar.
    }
    .help = Vuelve a iniciar esa parte. Si sigue así, pide ayuda en cortexkit.io/support.
module_observed_unhealthy = { $module ->
        [missing] El servicio de { -cortexkit } ha notado que una parte no hace lo que se le pide.
       *[other] El servicio de { -cortexkit } ha notado que «{ $module }» no hace lo que se le pide.
    }
    .help = Reinicia esa parte. Si sigue así, pide ayuda en cortexkit.io/support.
module_refused = { $module ->
        [missing] Una parte de { -cortexkit } no puede iniciarse con sus ajustes actuales o su versión actual.
       *[other] «{ $module }» no puede iniciarse con sus ajustes actuales o su versión actual.
    }
    .help = Revisa sus ajustes y mira si hay una actualización.
module_registration_unsupported = { $module ->
        [missing] Una parte de { -cortexkit } no puede iniciarse, porque la versión en uso no admite la protección de los ajustes.
       *[other] «{ $module }» no puede iniciarse, porque la versión en uso no admite la protección de los ajustes.
    }
    .help = Actualiza esa parte.
module_release_list_missing = { $module ->
        [missing] El servicio de { -cortexkit } no puede comprobar una parte, porque la lista de versiones no está al día.
       *[other] El servicio de { -cortexkit } no puede comprobar «{ $module }», porque la lista de versiones no está al día.
    }
    .help = Mira si hay actualizaciones.
module_release_refused = { $module ->
        [missing] El servicio de { -cortexkit } no inicia esta versión de una parte, porque es demasiado antigua o se retiró.
       *[other] El servicio de { -cortexkit } no inicia esta versión de «{ $module }», porque es demasiado antigua o se retiró.
    }
    .help = Instala las actualizaciones.
module_release_withdrawn = El servicio de { -cortexkit } no inicia la nueva versión de «{ $module }», porque esa versión se retiró.
    .help = Actualiza cuando haya una más reciente.
module_restarting = { $module ->
        [missing] Una parte de { -cortexkit } se está reiniciando.
       *[other] «{ $module }» se está reiniciando.
    }
module_setting_invalid = { $setting ->
        [missing] { $module ->
                [missing] Uno de los ajustes guardados tiene un valor que la versión en uso no acepta.
               *[other] Uno de los ajustes guardados de «{ $module }» tiene un valor que la versión en uso no acepta.
            }
       *[other] { $module ->
                [missing] El ajuste guardado «{ $setting }» tiene un valor que la versión en uso no acepta.
               *[other] El ajuste guardado «{ $setting }» de «{ $module }» tiene un valor que la versión en uso no acepta.
            }
    }
    .help = Corrige el valor o quita el ajuste.
module_setting_unknown = { $setting ->
        [missing] { $module ->
                [missing] La versión en uso no conoce uno de los ajustes guardados.
               *[other] La versión en uso de «{ $module }» no conoce uno de los ajustes guardados.
            }
       *[other] { $module ->
                [missing] La versión en uso no reconoce el ajuste guardado «{ $setting }».
               *[other] La versión en uso de «{ $module }» no reconoce el ajuste guardado «{ $setting }».
            }
    }
    .help = Corrige su nombre o quita el ajuste.
module_settings_problems_partial = Hay más problemas con los ajustes de los que se pueden mostrar a la vez.
    .help = Corrige los que se muestran. Después, deja que { -cortexkit } se revise a sí mismo otra vez.
module_settings_refused = { $module ->
        [missing] Los ajustes guardados de una parte no corresponden a la versión en uso.
       *[other] Los ajustes guardados no corresponden a la versión en uso de «{ $module }».
    }
    .help = Revisa los ajustes.
module_starting = { $module ->
        [missing] Una parte de { -cortexkit } todavía se está iniciando.
       *[other] «{ $module }» todavía se está iniciando.
    }
module_stopped_by_operator = { $module ->
        [missing] Una parte de { -cortexkit } se detuvo a propósito.
       *[other] «{ $module }» se detuvo a propósito.
    }
    .help = Vuelve a iniciar esa parte cuando la necesites.
module_unhealthy = { $module ->
        [missing] Una parte de { -cortexkit } indica que no funciona.
       *[other] «{ $module }» indica que no funciona.
    }
    .help = Reinicia esa parte. Si sigue así, pide ayuda en cortexkit.io/support.
module_unknown_state = { $module ->
        [missing] La revisión no pudo averiguar en qué estado se encuentra una parte de { -cortexkit }.
       *[other] La revisión no pudo averiguar en qué estado se encuentra «{ $module }».
    }
    .help = Mira si hay actualizaciones.
module_unrecognized = { $module ->
        [missing] Hay instalada una parte que la instalación en uso de { -cortexkit } no conoce.
       *[other] La parte instalada, «{ $module }», no está entre las que reconoce { -cortexkit }.
    }
    .help = Vuelve a ejecutar la configuración inicial. Volverá a poner la parte correcta.
module_unresponsive = { $module ->
        [missing] Una parte de { -cortexkit } no responde.
       *[other] «{ $module }» no responde.
    }
    .help = Si sigue así, reinicia esa parte.
module_waits_for_approval = La nueva versión de «{ $module }» no puede iniciarse hasta que la apruebes.
    .help = Revisa los cambios que esperan tu aprobación.
modules_unavailable = Las partes de { -cortexkit } no se pudieron revisar, porque su servicio no responde.
    .help = Reinicia el servicio; mientras tanto, tus Fonsos hacen una pausa de un minuto. Después, deja que { -cortexkit } se revise a sí mismo otra vez.
move_wait_expired = El cambio de equipo principal está tardando más de lo esperado. No se ha detenido.
    .help = Mira un poco más tarde qué equipo principal estás usando.
move_waits_for_join = El cambio de equipo principal no se puede completar porque el nuevo aún no reconoce que tus equipos forman un grupo.
    .help = { $computer ->
        [missing] Puedes volver a poner el anterior como tu equipo principal.
        [unnamed] Puedes volver a poner el anterior como tu equipo principal.
       *[other] Puedes volver a poner { $computer } como tu equipo principal.
    }
needs_pairing_again = { $computer ->
        [missing] Ese equipo estuvo un tiempo fuera de tu cuenta, así que hay que volver a vincularlo.
        [unnamed] Ese equipo estuvo un tiempo fuera de tu cuenta, así que hay que volver a vincularlo.
       *[other] { $computer } estuvo un tiempo fuera de tu cuenta, así que hay que volver a vincularlo.
    }
    .help = Vincula los dos equipos.
network_inspected = Algo en tu red inspecciona las conexiones cifradas. Aun así, { -cortexkit } puede conectarse.
network_inspection_blocks = { -cortexkit } no puede conectarse, porque algo en tu red inspecciona las conexiones cifradas y el equipo no confía en el certificado que usa para ello.
    .help = { $computer ->
        [here] Este equipo tiene que confiar en ese certificado. Pregúntale a quien administra tu red.
        [unnamed] Ese equipo tiene que confiar en ese certificado. Pregúntale a quien administra tu red.
       *[other] { $computer } tiene que confiar en ese certificado. Pregúntale a quien administra tu red.
    }
new_version_not_proved = No se sabe con certeza si la nueva versión de «{ $module }» funciona.
    .help = Vuelve a iniciar la actualización. Así se comprobará otra vez.
new_version_not_running = { $data_updated ->
        [yes] La nueva versión de «{ $module }» aún no está en marcha, y la antigua no puede leer los datos actualizados.
       *[other] La nueva versión de «{ $module }» está instalada, pero aún no funciona bien.
    }
    .help = Deja que { -cortexkit } se revise a sí mismo para saber cuál es el problema.
new_version_put_back = La nueva versión de «{ $module }» no funcionó, así que se ha vuelto a la antigua.
    .help = Actualiza otra vez cuando haya una versión más reciente.
no_join_pending = Ya no hay ninguna solicitud para unir equipos que espere tu respuesta.
    .help = Si todavía quieres unirlos, empieza desde el principio.
no_module_checks = { $module ->
        [missing] Todavía no hay comprobaciones para esta parte.
       *[other] Todavía no hay comprobaciones para «{ $module }».
    }
not_approved = Este cambio aún no está aprobado.
    .help = Míralo y apruébalo si lo quieres.
not_installed = { $computer ->
        [here] { -cortexkit } aún no está configurado en este equipo.
        [unnamed] { -cortexkit } aún no está configurado en ese equipo.
       *[other] { -cortexkit } aún no está configurado en { $computer }.
    }
    .help = Configúralo y vuelve a intentarlo.
not_paired = { $computer ->
        [here] El equipo que elegiste no está vinculado con este equipo.
        [unnamed] El equipo que elegiste no está vinculado con ese equipo.
       *[other] El equipo que elegiste no está vinculado con { $computer }.
    }
    .help = Primero vincula los dos y vuelve a intentarlo.
nothing_to_cancel = Ningún equipo está esperando a unirse, así que no hay nada que cancelar.
old_hub_unknown = { -cortexkit } no pudo averiguar qué equipo principal estás usando ahora.
    .help = Vuelve a intentarlo en un momento.
old_version_kept = La actualización se detuvo, así que esta parte sigue en su versión antigua.
operator_install_timed_out = La instalación de un programa que { -cortexkit } necesita tardó demasiado, así que la configuración inicial se detuvo.
    .help = Espera un poco y vuelve a ejecutar la configuración inicial. Continuará donde se quedó.
operator_setup_left_for_later = Dejaste para más tarde el último paso de la configuración inicial.
    .help = Vuelve a ejecutar la configuración inicial cuando quieras terminarla. Continuará donde se quedó.
operator_setup_not_finished = No se pudo terminar el último paso de la configuración inicial.
    .help = Vuelve a ejecutar la configuración inicial. Completará lo que falte.
other_app_in_the_way = En el sitio donde la configuración inicial quiere instalar la aplicación ya hay otra.
    .help = Mueve la otra aplicación a otro sitio y vuelve a intentarlo.
other_ck_in_the_way = Ya hay un programa «ck» que no viene de la configuración inicial.
    .help = Muévelo a otro sitio y vuelve a intentarlo.
other_copy_is_open = Hay otra copia de la aplicación abierta desde otra carpeta.
    .help = Cierra esa copia y vuelve a intentarlo.
other_installation = La configuración inicial encontró otra instalación de { -cortexkit }, distinta de la que acababa de hacer, así que no abrió la aplicación.
    .help = Abre tú la aplicación.
other_installer_running = { $computer ->
        [here] Otra configuración inicial está modificando { -cortexkit } en este equipo en este momento.
        [unnamed] Otra configuración inicial está modificando { -cortexkit } en ese equipo en este momento.
       *[other] Otra configuración inicial está modificando { -cortexkit } en { $computer } en este momento.
    }
    .help = Espera a que termine y vuelve a intentarlo.
pair_with_hub = { $computer ->
        [here] { $main_computer ->
                [missing] Este equipo no está vinculado con tu equipo principal.
                [unnamed] Este equipo no está vinculado con tu equipo principal.
               *[other] Este equipo no está vinculado con { $main_computer }, el equipo principal de tus otros equipos.
            }
        [unnamed] { $main_computer ->
                [missing] Ese equipo no está vinculado con tu equipo principal.
                [unnamed] Ese equipo no está vinculado con tu equipo principal.
               *[other] Ese equipo no está vinculado con { $main_computer }, el equipo principal de tus otros equipos.
            }
       *[other] { $main_computer ->
                [missing] { $computer } no está vinculado con tu equipo principal.
                [unnamed] { $computer } no está vinculado con tu equipo principal.
               *[other] { $computer } no está vinculado con { $main_computer }, el equipo principal de tus otros equipos.
            }
    }
    .help = Primero vincula los dos y vuelve a intentarlo.
part_cannot_be_used = Una parte actualizada aún no se puede usar, porque otra parte que necesita no está disponible.
    .help = Deja que { -cortexkit } se revise a sí mismo para saber cuál es.
part_not_running = «{ $module }» sigue sin funcionar después de la actualización.
    .help = Deja que { -cortexkit } se revise a sí mismo para saber cuál es el problema.
parts_are_needed = { -cortexkit } también necesita lo siguiente: { $parts }.
    .help = Selecciona lo que falta.
parts_cannot_be_chosen = Esta configuración inicial no ofrece lo siguiente: { $parts }.
    .help = Deja fuera lo que se indica.
pending_writes = { $count ->
        [missing] Algunos cambios aún no han llegado a tu equipo principal anterior.
        [one] Un cambio aún no ha llegado a tu equipo principal anterior.
        [many] { $count } de cambios aún no han llegado a tu equipo principal anterior.
       *[other] { $count } cambios aún no han llegado a tu equipo principal anterior.
    }
    .help = { $computer ->
        [missing] Vuelve a elegir el equipo principal anterior y espera un momento. Después, une tus equipos otra vez.
        [unnamed] Vuelve a elegir el equipo principal anterior y espera un momento. Después, une tus equipos otra vez.
       *[other] Vuelve a elegir { $computer } como tu equipo principal y espera un momento. Después, une tus equipos otra vez.
    }
permissions_not_checked = En Windows, { -cortexkit } todavía no comprueba quién tiene acceso a sus carpetas.
permissions_went_back = La actualización recuperó una copia anterior de tus permisos. Es posible que algunos que habías revocado vuelvan a valer.
    .help = Repasa tus permisos y revoca los que no quieras.
plan_changed = { $earlier_update ->
        [missing] El plan de la actualización ha cambiado desde que lo miraste.
        [finished] La actualización anterior ya ha terminado, así que el plan ha cambiado.
        [put_back] La parte en la que se detuvo la actualización anterior vuelve a tener su versión antigua, así que el plan ha cambiado.
       *[other] El plan de la actualización ha cambiado desde que lo miraste.
    }
    .help = Mira el nuevo plan antes de volver a intentarlo.
program_changed = { $program ->
        [missing] Un programa de { -cortexkit } se modificó después de instalarlo.
       *[other] { $program } se modificó después de la instalación.
    }
    .help = Vuelve a ejecutar la configuración inicial. Volverá a poner el programa correcto.
program_missing = { $program ->
        [missing] Un programa de { -cortexkit } estaba instalado, pero ahora falta.
       *[other] { $program } estaba instalado, pero ahora falta.
    }
    .help = Vuelve a ejecutar la configuración inicial. Volverá a poner el programa correcto.
program_signature_invalid = { $program ->
        [missing] No se pudo confirmar que un programa de { -cortexkit } venga de verdad de su editor.
       *[other] No se pudo confirmar que { $program } venga de verdad de su editor.
    }
    .help = Vuelve a ejecutar la configuración inicial. Volverá a poner el programa correcto.
programs_emulated = { $computer ->
        [here] El { -cortexkit } instalado en este equipo está hecho para otro tipo de procesador, así que algunas partes no funcionan.
        [unnamed] El { -cortexkit } instalado en ese equipo está hecho para otro tipo de procesador, así que algunas partes no funcionan.
       *[other] El { -cortexkit } instalado en { $computer } está hecho para otro tipo de procesador, así que algunas partes no funcionan.
    }
    .help = Quita { -cortexkit } del equipo y vuelve a instalarlo. Tus ajustes y datos se conservan.
programs_unprotected = { $computer ->
        [here] En este equipo, otros programas pueden inspeccionar los que están en marcha, así que la bóveda no entrega ninguna clave de API guardada.
        [unnamed] En ese equipo, otros programas pueden inspeccionar los que están en marcha, así que la bóveda no entrega ninguna clave de API guardada.
       *[other] En { $computer }, otros programas pueden inspeccionar los que están en marcha, así que la bóveda no entrega ninguna clave de API guardada.
    }
    .help = Vuelve a ejecutar la configuración inicial. Activará la protección que falta.
project_limit_unused = { $project ->
        [missing] { $computer ->
                [here] Un límite de los ajustes de un proyecto no se aplica en este equipo.
                [unnamed] Un límite de los ajustes de un proyecto no se aplica en ese equipo.
               *[other] Un límite de los ajustes de un proyecto no se aplica en { $computer }.
            }
        [unnamed] { $computer ->
                [here] Un límite de los ajustes de un proyecto no se aplica en este equipo.
                [unnamed] Un límite de los ajustes de un proyecto no se aplica en ese equipo.
               *[other] Un límite de los ajustes de un proyecto no se aplica en { $computer }.
            }
       *[other] { $computer ->
                [here] Un límite de los ajustes de { $project } no se aplica en este equipo.
                [unnamed] Un límite de los ajustes de { $project } no se aplica en ese equipo.
               *[other] Un límite de los ajustes de { $project } no se aplica en { $computer }.
            }
    }
    .help = No cuentes con ese límite. Revisa los ajustes del proyecto.
project_setting_unused = { $project ->
        [missing] { $computer ->
                [here] Algo de los ajustes de un proyecto no tiene efecto en este equipo.
                [unnamed] Algo de los ajustes de un proyecto no tiene efecto en ese equipo.
               *[other] Algo de los ajustes de un proyecto no tiene efecto en { $computer }.
            }
        [unnamed] { $computer ->
                [here] Algo de los ajustes de un proyecto no tiene efecto en este equipo.
                [unnamed] Algo de los ajustes de un proyecto no tiene efecto en ese equipo.
               *[other] Algo de los ajustes de un proyecto no tiene efecto en { $computer }.
            }
       *[other] { $computer ->
                [here] Algo de los ajustes de { $project } no tiene efecto en este equipo.
                [unnamed] Algo de los ajustes de { $project } no tiene efecto en ese equipo.
               *[other] Algo de los ajustes de { $project } no tiene efecto en { $computer }.
            }
    }
    .help = Revisa los ajustes del proyecto.
project_settings_scan_incomplete = No se pudieron revisar los ajustes de algunos proyectos.
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez cuando las carpetas de los proyectos estén disponibles.
project_settings_unused_partial = { $count ->
        [missing] { $computer ->
                [here] Hay todavía más ajustes de proyectos sin efecto en este equipo de los que se pueden mostrar a la vez.
                [unnamed] Hay todavía más ajustes de proyectos sin efecto en ese equipo de los que se pueden mostrar a la vez.
               *[other] Hay todavía más ajustes de proyectos sin efecto en { $computer } de los que se pueden mostrar a la vez.
            }
        [one] { $computer ->
                [here] Hay un ajuste de proyecto más que no tiene efecto en este equipo.
                [unnamed] Hay un ajuste de proyecto más que no tiene efecto en ese equipo.
               *[other] Hay un ajuste de proyecto más que no tiene efecto en { $computer }.
            }
        [many] { $computer ->
                [here] Hay { $count } de ajustes de proyectos más que no tienen efecto en este equipo.
                [unnamed] Hay { $count } de ajustes de proyectos más que no tienen efecto en ese equipo.
               *[other] Hay { $count } de ajustes de proyectos más que no tienen efecto en { $computer }.
            }
       *[other] { $computer ->
                [here] Hay { $count } ajustes de proyectos más que no tienen efecto en este equipo.
                [unnamed] Hay { $count } ajustes de proyectos más que no tienen efecto en ese equipo.
               *[other] Hay { $count } ajustes de proyectos más que no tienen efecto en { $computer }.
            }
    }
    .help = Revisa los ajustes de tus proyectos.
protection_cannot_confirm = { $computer ->
        [here] La protección de los ajustes está desactivada, porque este equipo aún no está configurado para «Verifica que eres tú».
        [unnamed] La protección de los ajustes está desactivada, porque ese equipo aún no está configurado para «Verifica que eres tú».
       *[other] La protección de los ajustes está desactivada, porque { $computer } aún no está configurado para «Verifica que eres tú».
    }
    .help = Vuelve a ejecutar la configuración inicial. Completará lo que falte.
protection_needs_review = { $computer ->
        [here] La protección de los ajustes está desactivada, porque antes hay que revisar { -cortexkit } en este equipo.
        [unnamed] La protección de los ajustes está desactivada, porque antes hay que revisar { -cortexkit } en ese equipo.
       *[other] La protección de los ajustes está desactivada, porque antes hay que revisar { -cortexkit } en { $computer }.
    }
    .help = Deja que { -cortexkit } se revise a sí mismo.
protection_not_enabled = No se pudo activar la protección de los ajustes.
    .help = Vuelve a intentarlo. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
protection_turned_off = { $computer ->
        [here] La protección de los ajustes se desactivó en este equipo.
        [unnamed] La protección de los ajustes se desactivó en ese equipo.
       *[other] La protección de los ajustes se desactivó en { $computer }.
    }
    .help = Actívala si quieres que los cambios en los ajustes esperen tu aprobación.
proxy_failed = { -cortexkit } no pudo conectarse a través del proxy de tu red.
    .help = { $setting ->
        [missing] Revisa los ajustes del proxy o pregúntale a quien administra tu red.
       *[other] Revisa el ajuste { $setting } o pregúntale a quien administra tu red.
    }
proxy_not_answering = El proxy de tu red no responde, así que no hay conexión.
    .help = { $setting ->
        [missing] Comprueba su dirección en los ajustes del proxy o pregúntale a quien administra tu red.
       *[other] Comprueba su dirección en el ajuste { $setting } o pregúntale a quien administra tu red.
    }
proxy_refused = El proxy de tu red no deja pasar esta conexión.
    .help = { $setting ->
        [missing] Pídele a quien administra tu red que lo permita.
       *[other] Pídele a quien administra tu red que lo permita. El proxy viene del ajuste { $setting }.
    }
proxy_script_unsupported = Tu red elige el proxy con un script. { -cortexkit } no puede usarlo, y sin proxy tampoco pudo conectarse.
    .help = Escribe tú la dirección del proxy. Quien administra tu red la conoce.
proxy_setting_invalid = { $setting ->
        [missing] { -cortexkit } no puede usar el ajuste de proxy que está guardado.
       *[other] { -cortexkit } no puede usar el ajuste guardado de proxy «{ $setting }».
    }
    .help = Corrige el ajuste del proxy.
proxy_sign_in = El proxy de tu red pide iniciar sesión, así que no hay conexión.
    .help = { $setting ->
        [missing] Comprueba el nombre y la contraseña en los ajustes del proxy.
       *[other] Comprueba el nombre y la contraseña en el ajuste { $setting }.
    }
proxy_sign_in_unsupported = El proxy de tu red pide una forma de iniciar sesión que { -cortexkit } no admite, así que no hay conexión.
    .help = { $setting ->
        [missing] Pídele a quien administra tu red que deje pasar a { -cortexkit } sin iniciar sesión.
       *[other] Pídele a quien administra tu red que deje pasar a { -cortexkit } sin iniciar sesión. El proxy viene del ajuste { $setting }.
    }
proxy_terminal_only = { $setting ->
        [missing] Solo este terminal usa un proxy. Las partes de { -cortexkit } se conectan sin él.
       *[other] Solo este terminal usa el proxy del ajuste { $setting }. Las partes de { -cortexkit } se conectan sin él.
    }
    .help = Vuelve a ejecutar la configuración inicial si también deben usarlo.
release_list_too_old = La lista de versiones nuevas está anticuada, así que en este momento no se puede actualizar nada.
    .help = Vuelve a intentarlo más tarde.
release_not_published = Aún no está disponible toda la actualización para este sistema.
    .help = Vuelve a intentarlo más tarde.
release_withdrawn = La nueva versión que estaba en espera ya no se ofrece.
    .help = La próxima actualización traerá la versión más reciente que se ofrezca.
chat_bots_detail = Permite que tus Fonsos respondan en Slack, Discord y Telegram.
remote_builds_detail = Ejecuta compilaciones y pruebas en los servidores de compilación de { -cortexkit }. Tu cuenta necesita tener acceso a ellos.
report_changed = Lo que se incorporará al unir los equipos ha cambiado entretanto.
    .help = Vuelve a intentarlo y mira la nueva lista.
report_of_another_hub = La lista de lo que se incorporará al unir los equipos corresponde a un equipo principal distinto del que estás usando.
    .help = Mira qué equipo principal estás usando antes de volver a intentarlo.
report_timeout = { $computer ->
        [here] { $main_computer ->
                [missing] Este equipo ya usa tu nuevo equipo principal, pero ninguno de tus otros equipos ha aceptado todavía este equipo.
                [unnamed] Este equipo ya usa tu nuevo equipo principal, pero ninguno de tus otros equipos ha aceptado todavía este equipo.
               *[other] Este equipo ya usa { $main_computer } como equipo principal, pero ninguno de tus otros equipos ha aceptado todavía este equipo.
            }
        [unnamed] { $main_computer ->
                [missing] Ese equipo ya usa tu nuevo equipo principal, pero ninguno de tus otros equipos ha aceptado todavía ese equipo.
                [unnamed] Ese equipo ya usa tu nuevo equipo principal, pero ninguno de tus otros equipos ha aceptado todavía ese equipo.
               *[other] Ese equipo ya usa { $main_computer } como equipo principal, pero ninguno de tus otros equipos ha aceptado todavía ese equipo.
            }
       *[other] { $main_computer ->
                [missing] { $computer } ya usa tu nuevo equipo principal, pero ninguno de tus otros equipos ha aceptado todavía { $computer }.
                [unnamed] { $computer } ya usa tu nuevo equipo principal, pero ninguno de tus otros equipos ha aceptado todavía { $computer }.
               *[other] { $computer } ya usa { $main_computer } como equipo principal, pero ninguno de tus otros equipos ha aceptado todavía { $computer }.
            }
    }
    .help = Comprueba que tu equipo principal esté encendido y conectado, y vuelve a intentarlo.
report_unreadable = No se pudo leer la lista de lo que se incorporará al unir los equipos.
    .help = Vuelve a intentarlo en un momento.
safety_level_failed = No se pudo guardar el nivel de seguridad que elegiste.
    .help = Vuelve a intentarlo. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
safety_level_not_set = { $computer ->
        [here] Aún no se ha elegido ningún nivel de seguridad en este equipo.
        [unnamed] Aún no se ha elegido ningún nivel de seguridad en ese equipo.
       *[other] Aún no se ha elegido ningún nivel de seguridad en { $computer }.
    }
    .help = Elige uno.
safety_level_refused = { -cortexkit } no puede saber si tu cuenta de usuario tiene permiso para cambiar los ajustes, así que no se puede fijar ningún nivel de seguridad.
    .help = Pide ayuda en cortexkit.io/support.
safety_level_unavailable = El nivel de seguridad no se puede cambiar de esta forma, porque tienes que confirmar el cambio.
    .help = Cámbialo en Alfonso.
service_not_installed_by_setup = El servicio de { -cortexkit } no se instaló con la configuración inicial, así que el programa «ck» no puede actualizarlo. Volver a iniciar la actualización no servirá.
service_not_loaded = { $computer ->
        [here] El servicio de { -cortexkit } no está bien configurado en este equipo, así que no puede iniciarse.
        [unnamed] El servicio de { -cortexkit } no está bien configurado en ese equipo, así que no puede iniciarse.
       *[other] El servicio de { -cortexkit } no está bien configurado en { $computer }, así que no puede iniciarse.
    }
    .help = Vuelve a ejecutar la configuración inicial. Lo arreglará.
service_not_running = { $computer ->
        [here] El servicio de { -cortexkit } no está en marcha en este equipo.
        [unnamed] El servicio de { -cortexkit } no está en marcha en ese equipo.
       *[other] El servicio de { -cortexkit } no está en marcha en { $computer }.
    }
    .help = Inícialo y vuelve a intentarlo.
service_port_in_use = { $program ->
        [missing] Otro programa usa el puerto { $port }, que necesita el servicio de { -cortexkit }.
       *[other] El programa { $program } usa el puerto { $port }, que necesita el servicio de { -cortexkit }.
    }
    .help = Libera el puerto o elige otro en los ajustes.
service_start_blocked = El servicio de { -cortexkit } no puede iniciarse, porque no se ha terminado de deshacer una actualización.
    .help = Primero, termina de deshacer la actualización.
service_state_unknown = La revisión no pudo averiguar si el servicio de { -cortexkit } está en marcha.
service_stop_marker_stale = El servicio de { -cortexkit } está en marcha, aunque todavía consta como detenido. No tienes que hacer nada.
service_stopped = El servicio de { -cortexkit } se detuvo a propósito.
    .help = Vuelve a iniciarlo cuando lo necesites.
settings_change_refused = { -cortexkit } no permite que esta cuenta de usuario cambie sus ajustes.
    .help = Usa la cuenta con la que funciona { -cortexkit }.
settings_protection_off = La protección de los ajustes está desactivada.
    .help = Actívala si quieres que los cambios en los ajustes esperen tu aprobación.
settings_waiting = { $count ->
        [missing] Hay cambios en los ajustes que esperan tu aprobación.
        [one] Un cambio en los ajustes espera tu aprobación.
        [many] { $count } de cambios en los ajustes esperan tu aprobación.
       *[other] { $count } cambios en los ajustes esperan tu aprobación.
    }
    .help = Antes de dar tu aprobación, revisa qué va a cambiar.
setup_did_not_start = { $computer ->
        [here] La configuración inicial no pudo empezar en este equipo.
        [unnamed] La configuración inicial no pudo empezar en ese equipo.
       *[other] La configuración inicial no pudo empezar en { $computer }.
    }
    .help = Vuelve a intentarlo. Si sigue así, pide ayuda en cortexkit.io/support.
setup_part_failed = La configuración inicial no pudo terminar esta parte.
    .help = El registro de la configuración inicial dice qué la detuvo.
setup_part_limited = Esta parte está configurada, pero todavía no funciona todo en ella.
setup_part_skipped = La configuración inicial dejó esta parte como estaba.
    .help = Deja que { -cortexkit } se revise a sí mismo y vuelve a intentarlo.
several_computers = Varios de tus equipos vinculados tienen este nombre.
    .help = Ponle otro nombre a uno de ellos y vuelve a intentarlo.
signature_not_accepted = No se pudo confirmar que la aplicación venga de verdad de { -cortexkit }, así que no se abrió.
    .help = Vuelve a ejecutar la configuración inicial antes de abrir la aplicación. Volverá a poner la correcta.
stack_container_unproven = { $program ->
        [missing] Un programa no se detuvo, porque no se sabe con certeza si pertenece a esta instalación.
       *[other] { $program } no se detuvo, porque no se sabe con certeza si pertenece a esta instalación.
    }
stack_executable_changed = { $program ->
        [missing] Un programa no se detuvo, porque ya no es el que { -cortexkit } inició.
       *[other] { $program } no se detuvo, porque ya no es el programa que { -cortexkit } inició.
    }
stack_identity_unreadable = { $program ->
        [missing] Un programa no se detuvo, porque { -cortexkit } no pudo reconocer cuál es.
       *[other] { $program } no se detuvo, porque { -cortexkit } no pudo reconocer qué programa es.
    }
stack_manager_error = No se sabe con certeza si el sistema hizo lo que { -cortexkit } le pidió.
    .help = Deja que { -cortexkit } se revise a sí mismo antes de volver a intentarlo.
stack_presence_declined = { -cortexkit } no se inició ni se detuvo, porque no se confirmó que eres tú.
    .help = Vuelve a intentarlo y responde a la pregunta.
stack_presence_unavailable = { -cortexkit } no se inició ni se detuvo, porque «Verifica que eres tú» no funcionó.
    .help = Vuelve a intentarlo delante de la pantalla del equipo.
stack_roster_malformed = El registro de los programas que { -cortexkit } ha iniciado está dañado.
    .help = Deja que { -cortexkit } se revise a sí mismo.
stack_roster_unknown_version = La versión en uso de { -cortexkit } no puede leer el registro de los programas que ha iniciado.
    .help = Mira si hay actualizaciones.
stack_roster_unreadable = No se puede leer el registro de los programas que { -cortexkit } ha iniciado.
    .help = Deja que { -cortexkit } se revise a sí mismo.
status_unread = { -cortexkit } no pudo averiguar si algún equipo está esperando a unirse.
    .help = Vuelve a intentarlo en un momento.
still_connecting = { $computer ->
        [here] { $main_computer ->
                [missing] La conexión de este equipo con tu equipo principal aún no está lista.
                [unnamed] La conexión de este equipo con tu equipo principal aún no está lista.
               *[other] La conexión de este equipo con { $main_computer }, tu equipo principal, aún no está lista.
            }
        [unnamed] { $main_computer ->
                [missing] La conexión de ese equipo con tu equipo principal aún no está lista.
                [unnamed] La conexión de ese equipo con tu equipo principal aún no está lista.
               *[other] La conexión de ese equipo con { $main_computer }, tu equipo principal, aún no está lista.
            }
       *[other] { $main_computer ->
                [missing] La conexión de { $computer } con tu equipo principal aún no está lista.
                [unnamed] La conexión de { $computer } con tu equipo principal aún no está lista.
               *[other] La conexión de { $computer } con { $main_computer }, tu equipo principal, aún no está lista.
            }
    }
    .help = Comprueba que tu equipo principal esté encendido y conectado, y vuelve a intentarlo.
system_too_old = { $system ->
        [macos] { $needs ->
                [missing] El macOS instalado es demasiado antiguo para { -cortexkit }.
               *[other] { $has ->
                        [missing] El macOS instalado es demasiado antiguo. { -cortexkit } necesita macOS { $needs }.
                       *[other] El macOS { $has } instalado es demasiado antiguo. { -cortexkit } necesita macOS { $needs }.
                    }
            }
       *[other] { $needs ->
                [missing] El Linux instalado es demasiado antiguo para la aplicación.
               *[other] { $has ->
                        [missing] El Linux instalado es demasiado antiguo para la aplicación. Se necesita { $needs }.
                       *[other] El Linux instalado es demasiado antiguo para la aplicación. Se necesita { $needs } y el equipo tiene { $has }.
                    }
            }
    }
    .help = Actualiza el sistema o usa otro equipo.
took_too_long = La comprobación de la aplicación tardó demasiado, así que la aplicación no se abrió.
    .help = Vuelve a intentarlo.
unfinished_app_protection = La aplicación no puede conectarse y los comandos de tus Fonsos no pueden usar claves de API guardadas.
    .help = Vuelve a ejecutar la configuración inicial. Activará la protección que falta para eso.
unfinished_command_limits = Los comandos de tus Fonsos pueden usar tus claves SSH y modificar archivos de { -cortexkit }, incluso cuando solo deberían poder hacer ciertas cosas.
    .help = Vuelve a ejecutar la configuración inicial. Instalará la protección que falta.
unfinished_computer_added = { $computer ->
        [here] Este equipo ya está en tu cuenta, pero aún no se usa.
        [unnamed] Ese equipo ya está en tu cuenta, pero aún no se usa.
       *[other] { $computer } ya está en tu cuenta, pero aún no se usa.
    }
    .help = Pulsa «Continuar» en el propio equipo. Después funcionará junto con tus demás equipos.
unfinished_confirm_needs_password = { $computer ->
        [here] Tu cuenta de usuario en este equipo no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
        [unnamed] Tu cuenta de usuario en ese equipo no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
       *[other] Tu cuenta de usuario en { $computer } no tiene contraseña, así que { -cortexkit } no puede comprobar que eres tú.
    }
    .help = Ponle una contraseña.
unfinished_confirm_needs_service = { $computer ->
        [here] «Verifica que eres tú» no funciona en este equipo, porque falta la parte de Linux que pide las contraseñas.
        [unnamed] «Verifica que eres tú» no funciona en ese equipo, porque falta la parte de Linux que pide las contraseñas.
       *[other] «Verifica que eres tú» no funciona en { $computer }, porque falta la parte de Linux que pide las contraseñas.
    }
    .help = Alguien con una cuenta de administrador en el equipo puede instalarla. El paquete se llama «polkitd» en Ubuntu y Debian, y «polkit» en Fedora y Red Hat. El escritorio necesita además su propia ventana para contraseñas, por ejemplo «polkit-kde-agent-1».
unfinished_confirm_not_set_up = { $computer ->
        [here] Este equipo aún no está configurado para «Verifica que eres tú».
        [unnamed] Ese equipo aún no está configurado para «Verifica que eres tú».
       *[other] { $computer } aún no está configurado para «Verifica que eres tú».
    }
    .help = Vuelve a ejecutar la configuración inicial. Completará lo que falte.
unfinished_confirm_outdated = { $computer ->
        [here] Solo puedes responder a «Verifica que eres tú» si estás delante de la pantalla de este equipo.
        [unnamed] Solo puedes responder a «Verifica que eres tú» si estás delante de la pantalla de ese equipo.
       *[other] Solo puedes responder a «Verifica que eres tú» si estás delante de la pantalla de { $computer }.
    }
    .help = Vuelve a ejecutar la configuración inicial si quieres responder también desde otro dispositivo.
unfinished_powershell = { $computer ->
        [here] En este equipo, { -cortexkit } no puede aplicar los límites que has fijado para los comandos de tus Fonsos. Los comandos se ejecutan de todos modos.
        [unnamed] En ese equipo, { -cortexkit } no puede aplicar los límites que has fijado para los comandos de tus Fonsos. Los comandos se ejecutan de todos modos.
       *[other] En { $computer }, { -cortexkit } no puede aplicar los límites que has fijado para los comandos de tus Fonsos. Los comandos se ejecutan de todos modos.
    }
    .help = Vuelve a ejecutar la configuración inicial. Instalará PowerShell 7, que es necesario para aplicar esos límites.
unfinished_ranking_model = La búsqueda por significado funciona, pero aún no puede poner primero los mejores resultados.
    .help = Vuelve a ejecutar la configuración inicial. Descargará el modelo que falta para eso.
unfinished_recovery_key_change = El cambio de tu clave de recuperación aún no ha terminado.
    .help = Comprueba la clave de recuperación antes de confiar en ella.
unfinished_recovery_key_conflict = Tus equipos tienen claves de recuperación distintas.
    .help = Mira qué clave de recuperación tiene cada uno.
unfinished_recovery_key_elsewhere = { $computer ->
        [here] Este equipo no tiene clave de recuperación, pero otro de tus equipos sí.
        [unnamed] Ese equipo no tiene clave de recuperación, pero otro de tus equipos sí.
       *[other] { $computer } no tiene clave de recuperación, pero otro de tus equipos sí.
    }
    .help = { $computer ->
        [here] Usa también en este equipo la misma clave de recuperación.
        [unnamed] Usa también en ese equipo la misma clave de recuperación.
       *[other] Usa también en { $computer } la misma clave de recuperación.
    }
unfinished_recovery_key_missing = Ninguno de tus equipos tiene una clave de recuperación. Si se pierde la clave propia de la bóveda, nadie podrá abrirla.
    .help = Crea una clave de recuperación antes de que la necesites.
unfinished_recovery_key_unheard = { $computer ->
        [here] Este equipo no tiene clave de recuperación, y otro de tus equipos aún no ha dicho si tiene una.
        [unnamed] Ese equipo no tiene clave de recuperación, y otro de tus equipos aún no ha dicho si tiene una.
       *[other] { $computer } no tiene clave de recuperación, y otro de tus equipos aún no ha dicho si tiene una.
    }
    .help = Mira en tus otros equipos antes de crear una nueva.
unfinished_safety_level = Aún no se ha elegido ningún nivel de seguridad, así que lo que pueden hacer tus Fonsos solo lo limitan los ajustes de cada parte.
    .help = Vuelve a ejecutar la configuración inicial para elegir un nivel de seguridad.
unfinished_search_models = La búsqueda solo encuentra las palabras exactas, porque los modelos para buscar por significado aún no están descargados.
    .help = Vuelve a ejecutar la configuración inicial. Descargará los modelos.
unfinished_settings_protection = La protección de los ajustes aún no está activada, así que los cambios en los ajustes no esperan tu aprobación.
    .help = Vuelve a ejecutar la configuración inicial. Activará esta protección.
unfinished_setup_cut_off = La configuración inicial terminó antes de tiempo, así que es posible que falten partes de { -cortexkit }.
    .help = Vuelve a ejecutar la configuración inicial. Completará lo que falte.
unfinished_vault_closed = Tus claves de API guardadas no se pueden usar, porque la bóveda está cerrada. El motivo no es que falte una contraseña.
    .help = { $computer ->
        [here] Mira el estado de la bóveda en este equipo.
        [unnamed] Mira el estado de la bóveda en ese equipo.
       *[other] Mira el estado de la bóveda en { $computer }.
    }
unfinished_vault_locked = { $computer ->
        [here] Tus claves de API guardadas no se pueden usar, porque la bóveda está bloqueada desde que se encendió este equipo.
        [unnamed] Tus claves de API guardadas no se pueden usar, porque la bóveda está bloqueada desde que se encendió ese equipo.
       *[other] Tus claves de API guardadas no se pueden usar, porque la bóveda está bloqueada desde que se encendió { $computer }.
    }
    .help = Escribe la contraseña de la bóveda.
unfinished_vault_missing = Tus Fonsos no pueden iniciar sesión ni usar claves de API guardadas, porque la bóveda aún no está configurada.
    .help = Vuelve a ejecutar la configuración inicial. Configurará la bóveda.
unfinished_vault_protection = Los comandos de tus Fonsos no pueden usar tus claves de API guardadas.
    .help = Vuelve a ejecutar la configuración inicial. Activará la protección que falta para eso.
unknown_module = { $computer ->
        [here] { $module ->
                [missing] La aplicación pidió comprobar una parte que no está en este equipo.
               *[other] La aplicación pidió comprobar «{ $module }», pero esa parte no está en este equipo.
            }
        [unnamed] { $module ->
                [missing] La aplicación pidió comprobar una parte que no está en ese equipo.
               *[other] La aplicación pidió comprobar «{ $module }», pero esa parte no está en ese equipo.
            }
       *[other] { $module ->
                [missing] La aplicación pidió comprobar una parte que no está en { $computer }.
               *[other] La aplicación pidió comprobar «{ $module }», pero esa parte no está en { $computer }.
            }
    }
update_already_ended = Esta actualización ya ha acabado.
    .help = Mira cómo acabó.
update_cleanup_blocked = { $parts ->
        [missing] El disco está casi lleno, pero los datos guardados de una actualización aún no se pueden eliminar.
       *[other] El disco está casi lleno, pero los datos guardados de una actualización aún no se pueden eliminar. Partes incluidas en la actualización: { $parts }.
    }
    .help = Libera espacio en otra parte del disco.
update_closed_low_space = { $parts ->
        [missing] { $at ->
                [missing] El disco estaba casi lleno, así que los datos guardados de una actualización se eliminaron antes de lo previsto. Esa actualización ya no se puede deshacer.
               *[other] El disco estaba casi lleno, así que los datos guardados de una actualización se eliminaron antes de lo previsto. Esa actualización ya no se puede deshacer. Momento de la actualización: { $at }.
            }
       *[other] { $at ->
                [missing] El disco estaba casi lleno, así que los datos guardados de una actualización se eliminaron antes de lo previsto. Esa actualización ya no se puede deshacer. Partes incluidas en la actualización: { $parts }.
               *[other] El disco estaba casi lleno, así que los datos guardados de una actualización se eliminaron antes de lo previsto. Esa actualización ya no se puede deshacer. Partes incluidas en la actualización: { $parts }. Momento de la actualización: { $at }.
            }
    }
update_did_not_start = No está claro si la actualización ha empezado.
    .help = Comprueba el estado de la última actualización antes de volver a iniciarla.
update_failed = La actualización falló y todas las partes tienen su versión antigua.
    .help = Vuelve a intentarlo más tarde.
update_interrupted = { $parts ->
        [missing] { $step ->
                [missing] Una actualización se detuvo antes de terminar.
               *[other] { $total ->
                        [missing] Una actualización se detuvo en el paso { $step }, antes de terminar.
                       *[other] Una actualización se detuvo en el paso { $step } de { $total }.
                    }
            }
       *[other] { $step ->
                [missing] Una actualización se detuvo antes de terminar. Partes incluidas en la actualización: { $parts }.
               *[other] { $total ->
                        [missing] Una actualización se detuvo en el paso { $step }, antes de terminar. Partes incluidas en la actualización: { $parts }.
                       *[other] Una actualización se detuvo en el paso { $step } de { $total }. Partes incluidas en la actualización: { $parts }.
                    }
            }
    }
    .help = Vuelve a iniciar la actualización para terminarla.
update_module_unhealthy = { $parts ->
        [missing] { $module ->
                [missing] Una parte de { -cortexkit } dejó de funcionar después de una actualización.
               *[other] «{ $module }» dejó de funcionar después de una actualización.
            }
       *[other] { $module ->
                [missing] Una parte de { -cortexkit } dejó de funcionar después de una actualización. Partes incluidas en la actualización: { $parts }.
               *[other] «{ $module }» dejó de funcionar después de una actualización. Partes incluidas en la actualización: { $parts }.
            }
    }
    .help = Reinicia esa parte. Si sigue así, pide ayuda en cortexkit.io/support.
update_not_finished = { $updated ->
        [missing] { $not_updated ->
                [missing] La actualización no terminó.
               *[other] La actualización no terminó. Aún sin actualizar: { $not_updated }.
            }
       *[other] { $not_updated ->
                [missing] La actualización no terminó. Ya actualizado: { $updated }.
               *[other] La actualización no terminó. Ya actualizado: { $updated }. Aún sin actualizar: { $not_updated }.
            }
    }
    .help = Vuelve a iniciar la actualización para terminarla.
update_plan_not_possible = { -cortexkit } no encontró una forma segura de hacer esta actualización.
    .help = Deja que { -cortexkit } se revise a sí mismo y vuelve a intentarlo.
update_record_unreadable = No se puede leer el registro de una actualización.
    .help = Pide ayuda en cortexkit.io/support.
update_recovered = La actualización anterior que se había detenido ya está resuelta: se terminó o se deshizo.
    .help = Puedes seguir con las demás actualizaciones.
update_recovery_failed = Una actualización anterior se detuvo, y no se pudo terminar ni deshacer.
    .help = Vuelve a intentarlo. Si sigue así, pide ayuda en cortexkit.io/support.
update_run_not_found = Los detalles de esta actualización ya no están.
    .help = Mira en su lugar la última actualización.
update_running = { $parts ->
        [missing] Una actualización sigue en curso.
       *[other] Una actualización sigue en curso. Partes incluidas en la actualización: { $parts }.
    }
update_stop_too_late = La actualización está tan avanzada que ya no se puede detener.
    .help = Deja que termine.
update_undo_interrupted = { $parts ->
        [missing] Se estaba deshaciendo una actualización, pero eso se detuvo antes de terminar.
       *[other] Se estaba deshaciendo una actualización, pero eso se detuvo antes de terminar. Partes incluidas en la actualización: { $parts }.
    }
    .help = Mira la actualización o sigue deshaciéndola.
update_undo_running = { $parts ->
        [missing] Se está deshaciendo una actualización en este momento.
       *[other] Se está deshaciendo una actualización en este momento. Partes incluidas en la actualización: { $parts }.
    }
update_undo_unconfirmed = { $parts ->
        [missing] No está claro si todavía se está deshaciendo una actualización.
       *[other] No está claro si todavía se está deshaciendo una actualización. Partes incluidas en la actualización: { $parts }.
    }
    .help = Vuelve a mirar la actualización antes de iniciar { -cortexkit }.
vault_did_not_restart = Se detuvo «{ -credential-vault }» y no volvió a iniciarse.
    .help = Vuelve a iniciar el servicio de { -cortexkit }. Si eso no ayuda, deja que { -cortexkit } se revise a sí mismo.
vault_key_missing = { $computer ->
        [here] Este equipo no encuentra ninguna clave que abra la bóveda.
        [unnamed] Ese equipo no encuentra ninguna clave que abra la bóveda.
       *[other] { $computer } no encuentra ninguna clave que abra la bóveda.
    }
    .help = Mira en el almacén de contraseñas del equipo o abre la bóveda en un dispositivo que tenga la clave.
vault_key_store_unavailable = { $computer ->
        [here] La bóveda no puede obtener su clave, porque el almacén de contraseñas de este equipo está bloqueado o no responde.
        [unnamed] La bóveda no puede obtener su clave, porque el almacén de contraseñas de ese equipo está bloqueado o no responde.
       *[other] La bóveda no puede obtener su clave, porque el almacén de contraseñas de { $computer } está bloqueado o no responde.
    }
    .help = Desbloquéalo para que la bóveda pueda leer su clave.
vault_locked = La bóveda no puede leer tus claves de API guardadas.
    .help = { $computer ->
        [here] Mira el estado de la bóveda en este equipo.
        [unnamed] Mira el estado de la bóveda en ese equipo.
       *[other] Mira el estado de la bóveda en { $computer }.
    }
vault_password_needed = La bóveda no puede leer tus claves de API guardadas hasta que reciba su contraseña.
    .help = Escribe la contraseña de la bóveda.
vault_waits_for_password = La bóveda está esperando su contraseña.
    .help = Desbloquea la bóveda y vuelve a intentarlo.
verify_cancelled = «Verifica que eres tú» se cerró antes de que se aplicara ninguna respuesta.
    .help = Vuelve a intentarlo si todavía quieres hacerlo.
verify_declined = Se respondió que no a «Verifica que eres tú».
verify_setup_needed = { $computer ->
        [here] Este equipo aún no está configurado para «Verifica que eres tú».
        [unnamed] Ese equipo aún no está configurado para «Verifica que eres tú».
       *[other] { $computer } aún no está configurado para «Verifica que eres tú».
    }
    .help = Vuelve a ejecutar la configuración inicial. Completará lo que falte.
verify_unavailable = { $computer ->
        [here] «Verifica que eres tú» no funcionó en este equipo.
        [unnamed] «Verifica que eres tú» no funcionó en ese equipo.
       *[other] «Verifica que eres tú» no funcionó en { $computer }.
    }
    .help = Vuelve a intentarlo o hazlo en otro dispositivo vinculado.

account_entry_changed = No se ha encontrado en tu cuenta una entrada que coincida con el equipo elegido.
    .help = Vuelve a elegir su entrada en tu cuenta.

account_list_unreadable = { -cortexkit } no ha podido leer la lista de equipos de tu cuenta.
    .help = Vuelve a intentarlo.

backup_changed = Esa copia de seguridad ya no está disponible.
    .help = Vuelve a elegir una copia de seguridad.

backup_needed = No se ha elegido ninguna copia de seguridad.
    .help = Consulta la lista de copias de seguridad y elige una por su ID.

backup_not_ready = Esta copia de seguridad aún no está lista para restaurarse.
    .help = Comprueba tu conexión antes de continuar.

backup_unreadable = { -cortexkit } no ha podido leer la lista o los detalles de las copias de seguridad.
    .help = Vuelve a intentarlo.

data_on_other_disk = { $module } usa otro disco. Sus datos se quedan como están.

delete_last_backup = { $computer ->
        [unnamed] Eliminar la última copia de seguridad del equipo perdido cuando ya no la necesites
       *[other] Eliminar la última copia de seguridad de { $computer } cuando ya no la necesites
    }

destination_unreadable = { $computer ->
        [here] { -cortexkit } no ha podido comprobar las carpetas de datos de este equipo. No se ha cambiado nada.
        [unnamed] { -cortexkit } no ha podido comprobar las carpetas de datos de ese equipo. No se ha cambiado nada.
       *[other] { -cortexkit } no ha podido comprobar las carpetas de datos de { $computer }. No se ha cambiado nada.
    }
    .short = No se han comprobado las carpetas. Nada ha cambiado.

dismiss_not_allowed = Esta restauración no se puede cerrar ahora.

download_models = Descargar los modelos de búsqueda y voz
    .help = Los modelos son necesarios para las funciones de búsqueda o voz que has activado.

download_timed_out = La descarga no ha avanzado durante cinco minutos.
    .help = Comprueba tu conexión y luego continúa la restauración.

folder_unreadable = No se pueden usar los datos de la copia de seguridad o la carpeta donde deben guardarse.
    .short = No se pueden usar los datos o la carpeta de destino

here_unreadable = { $computer ->
        [here] { -cortexkit } no ha podido comprobar qué se perdería en este equipo. No se ha cambiado nada.
        [unnamed] { -cortexkit } no ha podido comprobar qué se perdería en ese equipo. No se ha cambiado nada.
       *[other] { -cortexkit } no ha podido comprobar qué se perdería en { $computer }. No se ha cambiado nada.
    }
    .short = No se saben las posibles pérdidas. Nada ha cambiado.

installer_busy = Ya hay una instalación, actualización, desinstalación o restauración en curso.
    .help = Espera a que termine antes de continuar.

interrupted = La restauración se ha interrumpido mientras colocaba los datos de una parte en su sitio.
    .short = Restauración interrumpida al colocar los datos

look_at_permissions = { $computer ->
        [here] Revisar los permisos de este equipo
        [unnamed] Revisar los permisos de ese equipo
       *[other] Revisar los permisos de { $computer }
    }
    .help = Tendrás que volver a conceder algunos.

loss_changed = { $computer ->
        [here] Los datos que se eliminarían en este equipo han cambiado desde que viste el plan.
        [unnamed] Los datos que se eliminarían en ese equipo han cambiado desde que viste el plan.
       *[other] Los datos que se eliminarían en { $computer } han cambiado desde que viste el plan.
    }
    .short = Ha cambiado la lista de datos que se eliminarían
    .help = Crea un plan nuevo.

machine_bad_args = Esta versión no reconoce la solicitud para elegir con cuál de los equipos sigues.
    .short = Esta versión no reconoce la elección
    .help = Comprueba si hay actualizaciones.

machine_keep_both_not_yet = Esta versión aún no permite conservar los dos equipos. Nada de { -cortexkit } funciona en el equipo copiado hasta que elijas.
    .short = El equipo copiado está a la espera de tu elección
    .help = Elige con cuál de los dos equipos sigues.

machine_needs_person = La bóveda necesita tu clave de recuperación o contraseña, pero no ha podido pedírtela.
    .short = Hace falta la clave de recuperación o la contraseña
    .help = Abre la bóveda desde un terminal.

machine_not_waiting = { $computer ->
        [here] Este equipo no está a la espera de que elijas con qué equipo seguir.
        [unnamed] Ese equipo no está a la espera de que elijas con qué equipo seguir.
       *[other] { $computer } no está a la espera de que elijas con qué equipo seguir.
    }
    .short = No hay ninguna elección pendiente

machine_service_too_old = El servicio de { -cortexkit } es demasiado antiguo para preguntar con cuál de los equipos sigues.
    .short = El servicio es demasiado antiguo para preguntar
    .help = Instala la actualización.

machine_service_unreadable = { $computer ->
        [here] El servicio no ha indicado si { -cortexkit } se copió a este equipo.
        [unnamed] El servicio no ha indicado si { -cortexkit } se copió a ese equipo.
       *[other] El servicio no ha indicado si { -cortexkit } se copió a { $computer }.
    }
    .short = El servicio no ha indicado si es una copia
    .help = Comprueba que { -cortexkit } esté en marcha y vuelve a intentarlo.

machine_state_changed = { $computer ->
        [here] El estado de este equipo ha cambiado desde que se te preguntó qué equipo querías usar.
        [unnamed] El estado de ese equipo ha cambiado desde que se te preguntó qué equipo querías usar.
       *[other] El estado de { $computer } ha cambiado desde que se te preguntó qué equipo querías usar.
    }
    .short = Ha cambiado el estado del equipo
    .help = Vuelve a abrir la pregunta.

machine_use_again_not_yet = Esta versión no puede volver a usar un equipo después de que otro lo haya sustituido, porque se eliminarían sus Fonsos y los chats de estos. No se ha cambiado nada.
    .help = Sigue con el otro equipo y busca actualizaciones.
machine_vault_closed = { $computer ->
        [here] Las claves guardadas no se pueden abrir en este equipo.
        [unnamed] Las claves guardadas no se pueden abrir en ese equipo.
       *[other] Las claves guardadas no se pueden abrir en { $computer }.
    }
    .help = Usa la clave de recuperación o la contraseña para abrir la bóveda.

machine_vault_not_opened = No se han podido abrir las claves guardadas desde donde hiciste la solicitud.
    .short = No se han podido abrir las claves guardadas
    .help = { $computer ->
            [here] Abre la bóveda desde un terminal en este equipo.
            [unnamed] Abre la bóveda desde un terminal en ese equipo.
           *[other] Abre la bóveda desde un terminal en { $computer }.
        }

machine_vault_too_old = { $computer ->
        [here] «{ -credential-vault }» es demasiado antigua para comprobar si las claves guardadas se pueden abrir en este equipo.
        [unnamed] «{ -credential-vault }» es demasiado antigua para comprobar si las claves guardadas se pueden abrir en ese equipo.
       *[other] «{ -credential-vault }» es demasiado antigua para comprobar si las claves guardadas se pueden abrir en { $computer }.
    }
    .short = La bóveda es demasiado antigua para comprobar las claves
    .help = Instala la actualización.

machine_vault_unsure = { $computer ->
        [here] «{ -credential-vault }» no ha podido comprobar si las claves guardadas se pueden abrir en este equipo.
        [unnamed] «{ -credential-vault }» no ha podido comprobar si las claves guardadas se pueden abrir en ese equipo.
       *[other] «{ -credential-vault }» no ha podido comprobar si las claves guardadas se pueden abrir en { $computer }.
    }
    .short = No se sabe si se pueden abrir las claves guardadas
    .help = Vuelve a intentarlo.

module_restore_failed = Una parte de { -cortexkit } no ha informado del resultado completo de su restauración.
    .short = Una parte no ha informado de su restauración

module_start_failed = Una parte de { -cortexkit } no ha podido iniciarse con los datos de la copia de seguridad.
    .short = Una parte no se inicia con los datos de la copia

new_plan_needed = { $computer ->
        [here] No se ha cambiado nada en este equipo.
        [unnamed] No se ha cambiado nada en ese equipo.
       *[other] No se ha cambiado nada en { $computer }.
    }
    .help = Crea un nuevo plan de restauración para comprobar qué se perdería ahora.

new_recovery_key = Crear una nueva clave de recuperación
    .help = Podrás usarla para abrir la bóveda si la bóveda pierde su propia clave.

no_device_list = «{ -connected-devices }» aún no ha leído la lista de equipos de tu cuenta.
    .short = La lista de equipos aún no está lista
    .help = Comprueba la conexión a internet.

no_room = No hay espacio suficiente para restaurar estos datos. Espacio disponible: { $free_bytes }. Espacio necesario: { $needed_bytes }.
    .short = No hay espacio suficiente para restaurar
    .help = Libera espacio y vuelve a intentarlo.

not_in_account = { $computer ->
        [here] Este equipo aún no está en tu cuenta de { -cortexkit }.
        [unnamed] Ese equipo aún no está en tu cuenta de { -cortexkit }.
       *[other] { $computer } aún no está en tu cuenta de { -cortexkit }.
    }
    .help = Une ese equipo a tu cuenta antes de restaurar la copia de seguridad.

operator_declined = La solicitud no se ha aprobado. No se ha cambiado nada.

operator_presence_unavailable = { -cortexkit } no ha podido pedirte que verifiques que eres tú.

output_unavailable = { -cortexkit } no ha podido mostrar los detalles de la restauración.

pair_phone = { $computer ->
        [here] Vincular tu teléfono con este equipo
        [unnamed] Vincular tu teléfono con ese equipo
       *[other] Vincular tu teléfono con { $computer }
    }

plan_invalid = { -cortexkit } no ha podido crear un plan de restauración para esta copia de seguridad.
    .help = Comprueba si hay alguna actualización.

programs_changed = { $computer ->
        [here] Los programas de este equipo han cambiado desde que empezó esta restauración.
        [unnamed] Los programas de ese equipo han cambiado desde que empezó esta restauración.
       *[other] Los programas de { $computer } han cambiado desde que empezó esta restauración.
    }
    .short = Los programas han cambiado durante la restauración
    .help = Deshaz la restauración y luego crea un plan nuevo.

remove_lost_computer = Quita el equipo antiguo de tu cuenta desde Alfonso en otro equipo o en tu teléfono. También puedes hacerlo en account.cortexkit.io.
remove_lost_unavailable = Esta versión de { -cortexkit } no puede quitar un equipo perdido de tu cuenta durante una restauración.
    .short = La restauración no puede quitar el equipo perdido
    .help = Quita primero el equipo perdido de tu cuenta y luego vuelve a empezar.

restore_interrupted = No se sabe hasta dónde ha llegado la restauración.
    .help = Comprueba el estado de la restauración antes de volver a intentarlo.

restore_open = Ya hay una restauración abierta.

restore_record_unreadable = Deja las carpetas de datos donde están. { -cortexkit } no ha podido comprobar o registrar qué ha cambiado.
    .short = Deja las carpetas de datos donde están.
    .help = Intenta continuar la restauración sin mover las carpetas.

restore_running = Esta restauración ya está en curso.

resume_not_allowed = Esta restauración no puede continuar desde el punto en que está.
    .help = Comprueba su estado.

review_too_long = { $computer ->
        [here] Esta restauración eliminaría en este equipo más datos de los que se pueden mostrar en una sola pregunta.
        [unnamed] Esta restauración eliminaría en ese equipo más datos de los que se pueden mostrar en una sola pregunta.
       *[other] Esta restauración eliminaría en { $computer } más datos de los que se pueden mostrar en una sola pregunta.
    }
    .short = Se eliminarían demasiados datos para enumerarlos
    .help = Traslada o elimina primero parte de esos datos.

run_unknown = { -cortexkit } no ha podido encontrar esa restauración.
    .help = Comprueba el ID de la restauración.

service_unavailable = { -cortexkit } no ha podido confirmar qué ha pasado con la solicitud de restauración.
    .short = No se sabe qué ha pasado con la solicitud
    .help = Comprueba el estado de la restauración antes de volver a intentarlo.

settings_unavailable = Esta versión de { -cortexkit } no puede aplicar los ajustes de ese plan de restauración.
    .short = No se pueden aplicar los ajustes del plan
    .help = Crea un plan nuevo antes de continuar.

space_unknown = { -cortexkit } no ha podido comprobar cuánto espacio necesita esta copia de seguridad. No se ha cambiado nada.
    .short = No se sabe cuánto espacio hace falta. Nada ha cambiado.

start_timed_out = Esta parte no ha terminado de iniciarse con los datos de la copia de seguridad.
    .short = Una parte no ha terminado de iniciarse

still_writing = Un programa de un intento anterior sigue trabajando con los datos de esta parte. No se ha cambiado nada más.
    .short = Aún se trabaja con los datos. Nada más ha cambiado.
    .help = Vuelve a intentarlo cuando el programa haya terminado.

too_many_fonsos = { $computer ->
        [here] Se eliminarían más de 200 Fonsos en este equipo, demasiados para mostrarlos uno por uno.
        [unnamed] Se eliminarían más de 200 Fonsos en ese equipo, demasiados para mostrarlos uno por uno.
       *[other] Se eliminarían más de 200 Fonsos en { $computer }, demasiados para mostrarlos uno por uno.
    }
    .short = Se eliminarían demasiados Fonsos para enumerarlos
    .help = Trasládalos o elimínalos primero.

undo_not_allowed = Ahora mismo no hay nada que deshacer de esta restauración.

update_first = { $parts ->
        [missing] { -cortexkit } necesita una actualización antes de que puedas continuar la restauración.
        [one] { $parts } necesita una actualización antes de que puedas continuar la restauración.
       *[other] Estas partes necesitan una actualización antes de que puedas continuar la restauración: { $parts }.
    }
    .short = Hace falta una actualización para continuar
    .help = Actualiza { -cortexkit } primero.

update_required = Esta copia de seguridad necesita una versión más reciente.
    .help = Actualiza { -cortexkit } primero.

wrong_account = La copia de seguridad es de otra cuenta.
    .help = Elige una copia de seguridad de esta cuenta.

needs_recovery_key = La copia de seguridad no se puede abrir sin la clave de recuperación de tu cuenta.
    .short = Hace falta la clave de recuperación
    .help = Introduce la clave de recuperación para continuar la restauración.

needs_sign_in = Para restaurar una copia de seguridad, tienes que haber iniciado sesión en tu cuenta de { -cortexkit }.
    .short = Hace falta iniciar sesión
    .help = Inicia sesión y continúa la restauración.

plan_not_confirmed = { -cortexkit } no ha podido comprobar en este momento la copia de seguridad o los equipos de tu cuenta.
    .short = Copia de seguridad o equipos sin comprobar
    .help = Comprueba la conexión a internet y vuelve a intentarlo.

recovery_incomplete = A la copia de recuperación de tu cuenta le falta una clave. Usar otra clave de recuperación no ayuda.
    .short = A la copia de recuperación de tu cuenta le falta una clave

recovery_key_wrong = Esa clave de recuperación no ha abierto la copia de seguridad de tu cuenta.
    .help = Comprueba la clave de recuperación y vuelve a introducirla.

recovery_not_set_up = Esta copia de seguridad no se puede abrir con una clave de recuperación, porque no había ninguna configurada cuando se hizo.
    .short = Esta copia de seguridad no tiene clave de recuperación
    .help = Si el equipo antiguo todavía funciona, configura allí una clave de recuperación y haz una copia de seguridad nueva. Después, restaura esa.

recovery_other_key = Esta clave de recuperación es válida, pero pertenece a otra cosa, no a las copias de seguridad de tu cuenta.
    .short = Conserva esta clave de recuperación: es de otra cosa
    .help = No te deshagas de esta clave de recuperación.

recovery_unavailable = La bóveda no ha podido comprobar la clave de recuperación.
    .help = Vuelve a intentarlo.

recovery_unreachable = No se ha podido acceder a tu cuenta de { -cortexkit }, así que la clave de recuperación no se ha comprobado.
    .short = Clave de recuperación sin comprobar
    .help = Comprueba la conexión a internet y vuelve a intentarlo.

recovery_uses_old_code = Las copias de seguridad de tu cuenta todavía se abren con el código de recuperación anterior, no con las 24 palabras de recuperación.
    .short = Hace falta el código de recuperación anterior
    .help = Introduce el código de recuperación anterior para continuar la restauración.

restore_data_moved = El ajuste de la carpeta de datos de «{ $module }» ha cambiado desde la restauración, así que no se ha movido nada.
    .short = El ajuste de una carpeta de datos ha cambiado
    .help = Deja el ajuste de la carpeta como estaba y vuelve a intentarlo.

restore_name_taken = Ya hay algo en el lugar que necesita la restauración: { $path }.
    .short = Un nombre que necesita la restauración está ocupado
    .help = Mira qué hay ahí. Si no lo necesitas, muévelo a otro lugar y vuelve a intentarlo.
