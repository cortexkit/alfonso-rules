agent_archived = El Fonso al que pertenece esta automatización está archivado.
    .help = Recupera el Fonso antes de cambiar sus automatizaciones.
agent_moved = El Fonso se ha trasladado a otro equipo.
    .help = Gestiona esta automatización en ese equipo.
agent_moving = El Fonso se está trasladando a otro equipo.
    .help = Vuelve a intentarlo cuando termine el traslado.
agent_retired = Esta automatización necesita un Fonso que está jubilado.
approval_declined = Rechazaste la solicitud para ejecutar esta automatización.
    .help = Si ahora la quieres, pídele al Fonso que instale una versión nueva.
approval_expired = La solicitud de aprobación terminó sin respuesta.
    .help = Pídele al Fonso que vuelva a instalar la automatización para recibir una solicitud nueva.
bus_unreachable = { $duration ->
        [missing] «{ -automations }» no puede recibir eventos.
       *[other] «{ -automations }» lleva { $duration } sin poder recibir eventos.
    }
event_reader_retrying = «{ -automations }» está intentando recibir eventos de nuevo. Es posible que algunas automatizaciones empiecen tarde.
flow_change_unknown = «{ -automations }» no pudo confirmar si el cambio se aplicó.
    .help = Mira la automatización antes de volver a intentarlo.
flow_needs_reconcile = No se sabe si un paso de esta automatización terminó.
    .help = Revisa la solicitud antes de repetir el paso.
flow_not_found = No se encontró esta automatización.
flow_read_failed = «{ -automations }» no pudo leer la información solicitada.
flow_removed = Esta automatización se ha quitado.
key_not_granted = Esta automatización no obtuvo permiso para usar una clave que necesita.
    .help = Añade la clave y pídele al Fonso que instale una versión nueva de la automatización.
managed_copy = No puedes quitar esta automatización de la lista de automatizaciones.
module_not_running = { $computer ->
        [here] «{ $module }» no está en marcha en este equipo.
       *[other] «{ $module }» no está en marcha en { $computer }.
    }
    .help = { $computer ->
        [here] Comprueba que esté instalado aquí.
       *[other] Comprueba que esté instalado en { $computer }.
    }
move_check_pending = No se pudo terminar de comprobar esta automatización en el equipo nuevo.
    .help = «{ -automations }» lo volverá a intentar.
move_install_failed = Esta automatización no se pudo instalar en el equipo nuevo.
    .help = «{ -automations }» lo volverá a intentar en menos de una hora.
move_not_checked = Esta automatización aún no se ha comprobado en el equipo nuevo.
move_package_missing = { $computer ->
        [here] En este equipo no hay ninguna versión aprobada del paquete que necesita esta automatización.
       *[other] En { $computer } no hay ninguna versión aprobada del paquete que necesita esta automatización.
    }
    .help = { $computer ->
        [here] Instala el paquete en este equipo.
       *[other] Instala el paquete en { $computer }.
    }
move_reason_unknown = No se sabe por qué esta automatización sigue esperando después del traslado.
move_settings_invalid = Los ajustes de esta automatización no funcionan en el equipo nuevo.
    .help = Pídele al Fonso que la inicie con otros ajustes.
move_version_mismatch = { $computer ->
        [here] La misma versión del paquete contiene otras instrucciones en este equipo.
       *[other] La misma versión del paquete contiene otras instrucciones en { $computer }.
    }
    .help = Actualiza el paquete.
permission_lost = Esta automatización ha perdido un permiso que necesita.
permissions_refused = { $computer ->
        [here] { $count ->
            [missing] Este equipo rechazó una solicitud de permisos para automatizaciones.
            [one] Este equipo rechazó una solicitud de permisos para automatizaciones.
           *[other] Este equipo rechazó { $count } solicitudes de permisos para automatizaciones.
        }
       *[other] { $count ->
            [missing] { $computer } rechazó una solicitud de permisos para automatizaciones.
            [one] { $computer } rechazó una solicitud de permisos para automatizaciones.
           *[other] { $computer } rechazó { $count } solicitudes de permisos para automatizaciones.
        }
    }
persona_off = La «persona» de la que viene esta automatización está desactivada.
persona_unknown = Este paquete no tiene ninguna automatización para esa «persona».
rate_paused = Esta automatización está en pausa porque alcanzó su límite varias veces.
restarting_after_error = «{ -automations }» se detuvo por un error y tiene que reiniciarse.
run_cancelled = La ejecución se canceló. Es posible que algunos pasos ya se hayan completado.
run_engine_mismatch = Esta ejecución no puede continuar porque ha cambiado el programa que la lleva a cabo.
run_failed = La ejecución falló. Es posible que algunos pasos ya se hayan completado.
run_log_damaged = «{ -automations }» no puede iniciarse porque su registro de ejecuciones sin terminar está dañado.
start_failed = «{ -automations }» no pudo iniciarse.
starting = «{ -automations }» se está iniciando.
stopping = «{ -automations }» se está cerrando.
waiting_for_card = Esta automatización necesita tu aprobación.
    .help = Revisa la solicitud de aprobación.
waiting_for_key = Una clave que necesita esta automatización aún no se ha confirmado.
worker_missing = Falta el programa que ejecuta tus automatizaciones.
    .help = Vuelve a instalarlo.
worker_start_failed = No se pudo iniciar el programa que ejecuta tus automatizaciones.
