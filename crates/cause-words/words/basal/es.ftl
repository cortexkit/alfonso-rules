agent_archived = El Fonso al que pertenece esta automatización está archivado.
    .help = Recupera el Fonso antes de cambiar sus automatizaciones.
agent_moved = El Fonso se ha trasladado a otro equipo.
    .help = Gestiona esta automatización en ese equipo.
agent_moving = El Fonso se está trasladando a otro equipo.
    .help = Durante el traslado no empiezan ejecuciones nuevas. Después, es posible que algunas automatizaciones necesiten aprobación.
agent_rests = { $computer ->
        [here] Este equipo se quitó de tu cuenta, así que este Fonso no trabaja aquí por ahora.
        [unnamed] Ese equipo se quitó de tu cuenta, así que este Fonso no trabaja allí por ahora.
       *[other] { $computer } se quitó de tu cuenta, así que este Fonso no trabaja allí por ahora.
    }
    .help = Sus automatizaciones continuarán por sí solas cuando le permitas volver a trabajar allí.
agent_rests_other = { $computer ->
        [here] Este Fonso no trabaja en este equipo por ahora.
        [unnamed] Este Fonso no trabaja en ese equipo por ahora.
       *[other] Este Fonso no trabaja en { $computer } por ahora.
    }
agent_retired = Esta automatización necesita un Fonso que está jubilado.
    .help = Pídele a un Fonso que la configure sin el Fonso jubilado.
approval_declined = Rechazaste la solicitud para ejecutar esta automatización.
    .help = Si ahora la quieres, pídele al Fonso que instale una versión nueva.
approval_expired = La solicitud de aprobación terminó sin respuesta.
    .help = Pídele al Fonso que vuelva a instalar la automatización para recibir una solicitud nueva.
bus_unreachable = { $duration ->
        [missing] «{ -automations }» no puede recibir eventos.
       *[other] «{ -automations }» lleva { $duration } sin poder recibir eventos.
    }
    .help = Lo sigue intentando. Es posible que algunos eventos lleguen tarde o ya sean demasiado antiguos.
computer_replaced = Esta automatización se ha pausado porque se ha sustituido este equipo.
event_reader_retrying = «{ -automations }» está intentando recibir eventos de nuevo. Es posible que algunas automatizaciones empiecen tarde.
    .help = Es posible que algunos eventos ya sean demasiado antiguos cuando lleguen.
flow_change_unknown = «{ -automations }» no pudo confirmar si el cambio se aplicó.
    .help = Revisa la automatización antes de volver a intentar el cambio.
flow_needs_reconcile = No se sabe si un paso de esta automatización terminó.
    .help = Mira qué hizo el paso antes de repetirlo.
flow_not_found = No se encontró esta automatización.
    .help = Actualiza la lista.
flow_read_failed = «{ -automations }» no pudo leer la información solicitada.
    .help = Vuelve a intentarlo en un momento.
flow_removed = Esta automatización se ha quitado.
key_not_granted = Esta automatización no obtuvo permiso para usar una clave de API que necesita.
    .help = Añade la clave y pídele al Fonso que instale una versión nueva de la automatización.
managed_copy = No puedes quitar esta automatización de la lista de automatizaciones.
    .help = Cámbiala donde se configuró.
module_not_running = { $computer ->
        [here] «{ $module }» no está en marcha en este equipo.
        [unnamed] «{ $module }» no está en marcha en ese equipo.
       *[other] «{ $module }» no está en marcha en { $computer }.
    }
    .help = { $computer ->
        [here] Comprueba que esté instalado aquí.
        [unnamed] Comprueba que esté instalado allí.
       *[other] Comprueba que esté instalado en { $computer }.
    }
move_check_pending = No se pudo terminar de comprobar esta automatización en el equipo nuevo.
    .help = «{ -automations }» lo volverá a intentar.
move_install_failed = Esta automatización no se pudo instalar en el equipo nuevo.
    .help = «{ -automations }» lo volverá a intentar en el plazo de una hora.
move_not_checked = Esta automatización aún no se ha comprobado en el equipo nuevo.
move_package_missing = { $computer ->
        [here] En este equipo no hay ninguna versión aprobada del paquete que necesita esta automatización.
        [unnamed] En ese equipo no hay ninguna versión aprobada del paquete que necesita esta automatización.
       *[other] En { $computer } no hay ninguna versión aprobada del paquete que necesita esta automatización.
    }
    .help = { $computer ->
        [here] Instala el paquete en este equipo.
        [unnamed] Instala el paquete en ese equipo.
       *[other] Instala el paquete en { $computer }.
    }
move_reason_unknown = No se sabe por qué esta automatización sigue esperando después del traslado.
    .help = Vuelve a intentarlo en un momento.
move_settings_invalid = Los ajustes de esta automatización no funcionan en el equipo nuevo.
    .help = Pídele al Fonso que la inicie con otros ajustes.
move_version_mismatch = { $computer ->
        [here] La misma versión del paquete contiene otras instrucciones en este equipo.
        [unnamed] La misma versión del paquete contiene otras instrucciones en ese equipo.
       *[other] La misma versión del paquete contiene otras instrucciones en { $computer }.
    }
    .help = Actualiza el paquete.
permission_lost = Esta automatización ha perdido un permiso que necesita.
    .help = Revisa sus permisos. Si los restauras y la automatización sigue en pausa, elige «Reanudar».
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] Este equipo rechazó una solicitud de permisos para automatizaciones.
            [one] Este equipo rechazó una solicitud de permisos para automatizaciones.
            [many] Este equipo rechazó { $count } de solicitudes de permisos para automatizaciones.
           *[other] Este equipo rechazó { $count } solicitudes de permisos para automatizaciones.
        }
        [unnamed] { $count ->
            [missing] Un equipo rechazó una solicitud de permisos para automatizaciones.
            [one] Un equipo rechazó una solicitud de permisos para automatizaciones.
            [many] Un equipo rechazó { $count } de solicitudes de permisos para automatizaciones.
           *[other] Un equipo rechazó { $count } solicitudes de permisos para automatizaciones.
        }
       *[other] { $count ->
            [missing] { $computer } rechazó una solicitud de permisos para automatizaciones.
            [one] { $computer } rechazó una solicitud de permisos para automatizaciones.
            [many] { $computer } rechazó { $count } de solicitudes de permisos para automatizaciones.
           *[other] { $computer } rechazó { $count } solicitudes de permisos para automatizaciones.
        }
    }
    .help = Es posible que no se ejecuten las automatizaciones que necesitan esos permisos.
persona_off = La «persona» de la que viene esta automatización está desactivada.
    .help = Vuelve a activar la «persona».
persona_unknown = Este paquete no tiene ninguna automatización para esa «persona».
    .help = Actualiza la lista.
rate_paused = Esta automatización está en pausa porque alcanzó su límite varias veces.
    .help = Seguirá en pausa hasta que vuelvas a activarla.
restarting_after_error = «{ -automations }» se detuvo por un error y tiene que reiniciarse.
    .help = CortexKit intentará que vuelva a ponerse en marcha. Si sigue fallando, deja que CortexKit se revise a sí mismo.
restore_automations_paused = { $count ->
        [one] Tras una restauración hay una automatización en pausa, para que puedas revisarla antes.
        [many] Tras una restauración hay { $count } de automatizaciones en pausa, para que puedas revisarlas antes.
       *[other] Tras una restauración hay { $count } automatizaciones en pausa, para que puedas revisarlas antes.
    }
    .help = { $count ->
        [one] Seguirá en pausa hasta que vuelvas a activarla.
       *[other] Seguirán en pausa hasta que vuelvas a activarlas.
    }
restore_reminders_due = { $count ->
        [one] Un recordatorio estaba previsto para antes de la restauración, y es posible que nunca te llegara.
        [many] { $count } de recordatorios estaban previstos para antes de la restauración, y es posible que nunca te llegaran.
       *[other] { $count } recordatorios estaban previstos para antes de la restauración, y es posible que nunca te llegaran.
    }
    .help = { $count ->
        [one] Comprueba si te llegó antes de volver a pedirlo.
       *[other] Comprueba cuáles te llegaron antes de volver a pedir alguno.
    }
restore_reminders_unfinished = { $count ->
        [one] Según la copia de seguridad, un recordatorio se inició, pero no consta si terminó. Es posible que nunca te llegara.
        [many] Según la copia de seguridad, { $count } de recordatorios se iniciaron, pero no consta si terminaron. Es posible que nunca te llegaran.
       *[other] Según la copia de seguridad, { $count } recordatorios se iniciaron, pero no consta si terminaron. Es posible que nunca te llegaran.
    }
    .help = { $count ->
        [one] Comprueba si te llegó antes de volver a pedirlo.
       *[other] Comprueba cuáles te llegaron antes de volver a pedir alguno.
    }
restore_changed = Ha habido un cambio desde la última vez que lo revisaste. Vuelve a comprobarlo.
restore_folder_needed = Vuelve a elegir la carpeta del proyecto en el equipo restaurado.
restore_not_verified = El equipo restaurado no ha podido verificar esta automatización.
restore_package_unconfirmed = El equipo restaurado no ha podido confirmar que tenga el mismo paquete.
restore_permission_needed = Esta automatización necesita permiso en el equipo restaurado.
restore_reminder_missed = Este recordatorio está en la lista de pendientes de revisión. No se volverá a ejecutar.
restore_time_ended = Ya ha pasado la fecha de finalización de esta automatización.
restore_undo_pending = Aún no se ha terminado de deshacer la restauración.
    .help = Vuelve a deshacer la misma restauración.
restore_home_unconfirmed = «{ -automations }» no puede confirmar que los datos y los chats de este Fonso se guarden en este equipo. Por eso esta automatización sigue desactivada.
restore_kind_stays_off = Las automatizaciones de este tipo quedan desactivadas tras una restauración en otro equipo.
    .help = Reanúdala si debe ejecutarse aquí.
restore_schedule_unreadable = No se puede leer el horario guardado de esta automatización, así que sigue desactivada.
    .help = Quítala y vuelve a configurarla.
restore_waits_for_package = { $computer ->
        [here] Esta automatización seguirá por sí sola en cuanto su paquete esté instalado y aprobado en este equipo.
        [unnamed] Esta automatización seguirá por sí sola en cuanto su paquete esté instalado y aprobado en ese equipo.
       *[other] Esta automatización seguirá por sí sola en cuanto su paquete esté instalado y aprobado en { $computer }.
    }
restore_package_approval_required = Esta versión del paquete necesita una nueva aprobación en este equipo antes de que puedas reanudar la automatización.
restore_review_not_ready = La lista de automatizaciones para revisar aún no está lista.
    .help = Vuelve a intentarlo dentro de un momento.
returned_without_data = Este Fonso estaba en otro equipo y ha vuelto sin los datos más recientes. Es posible que esta automatización ya se ejecutara allí.
    .help = Reanúdala si debe ejecutarse aquí.
restore_stage_failed = No se pudo preparar la copia recuperada. Lo que ya había no ha cambiado.
    .help = Comprueba que el disco funciona y tiene espacio libre, y vuelve a intentarlo.
restore_swap_failed = «{ -automations }» no pudo terminar de mover los datos restaurados.
    .help = Deshaz la restauración. Si es necesario, puedes volver a deshacerla.
run_cancelled = La ejecución se canceló. Es posible que algunos pasos ya se hayan completado.
run_engine_mismatch = Esta ejecución no puede continuar porque ha cambiado el programa que la lleva a cabo.
run_failed = La ejecución falló. Es posible que algunos pasos ya se hayan completado.
run_log_damaged = «{ -automations }» no puede iniciarse porque su registro de ejecuciones sin terminar está dañado.
    .help = Deja que CortexKit se revise a sí mismo. Te dirá qué puedes hacer para resolver el problema.
start_failed = «{ -automations }» no pudo iniciarse.
    .help = CortexKit intentará que vuelva a ponerse en marcha. Si sigue fallando, deja que CortexKit se revise a sí mismo.
starting = «{ -automations }» se está iniciando.
stopping = «{ -automations }» se está cerrando.
template_copies_allowed = Ahora los Fonsos pueden iniciar por su cuenta copias de esta automatización.
template_copies_in_all = { $after ->
        [one] En total puede funcionar hasta { $after } copia; antes, el límite era de { $before }.
       *[other] En total pueden funcionar hasta { $after } copias; antes, el límite era de { $before }.
    }
template_copies_no_total_limit = { $before ->
        [one] Ya no hay límite para el número total de copias. Antes podía funcionar hasta { $before } copia en total.
       *[other] Ya no hay límite para el número total de copias. Antes podían funcionar hasta { $before } copias en total.
    }
template_copies_per_fonso = { $after ->
        [one] Un Fonso puede tener hasta { $after } copia de esta automatización; antes, el límite era de { $before }.
       *[other] Un Fonso puede tener hasta { $after } copias de esta automatización; antes, el límite era de { $before }.
    }
template_due_date_not_shown = La hora programada de esta automatización ya no aparece como fecha límite en los elementos del tablero que la esperan.
template_due_date_shown = La hora programada de esta automatización aparece ahora como fecha límite en los elementos del tablero que la esperan.
template_no_longer_copied = Esta automatización ya no funciona mediante copias que los Fonsos inician por su cuenta.
template_rule_changed = Ha cambiado una regla de la plantilla y puede que ahora permita más que antes.
template_setting_wider = El ajuste «{ $setting }» permite más que antes.
waiting_for_card = Esta automatización necesita tu aprobación.
    .help = Revisa la solicitud de aprobación.
waiting_for_key = Una clave de API que necesita esta automatización aún no se ha confirmado.
    .help = Comprueba si tienes que añadir la clave.
worker_missing = Falta el programa que ejecuta tus automatizaciones.
    .help = Vuelve a instalarlo.
worker_needs_native_program = «{ -automations }» no puede funcionar, porque la versión x64 de CortexKit está instalada en un equipo con procesador Arm.
    .help = Instala allí la versión Arm64 de CortexKit.
worker_start_failed = No se pudo iniciar el programa que ejecuta tus automatizaciones.
    .help = CortexKit intentará iniciarlo de nuevo. Si sigue fallando, deja que CortexKit se revise a sí mismo.
automation_skipped_by_undo = Esta automatización debía ejecutarse mientras se usaban los datos restaurados. Es posible que ya se ejecutara, así que no se volvió a ejecutar.
reminder_skipped_by_undo = Este recordatorio debía enviarse mientras se usaban los datos restaurados. Es posible que ya se enviara, así que no se volvió a enviar.
reminder_missed_by_restore = Este recordatorio debía enviarse antes de que pudieran iniciarse las automatizaciones restauradas. Es posible que ya se enviara, así que no se volvió a enviar.
