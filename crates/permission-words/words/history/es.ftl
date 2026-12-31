history_a_permission = Un permiso

history_a_request = Una solicitud

history_alfonso_on = Alfonso en { $computer }

history_all_fonsos = Todos los Fonsos

history_allowed = Permitido

history_allowed_again = Permitido de nuevo

history_and_others = { $count ->
    [one] { $name } y { NUMBER($count) } más
   *[other] { $name } y otros { NUMBER($count) }
}

history_answer = Respuesta

history_answer_unknown = No se sabe qué se respondió

history_answered_by = Quién respondió

history_asked_on = { $computer ->
    [unnamed] Lo pidió { $name }, en el equipo
   *[other] Lo pidió { $name }, en { $computer }
}

history_by = por { $fonso }

history_by_unknown = no se sabe por quién

history_by_unknown_first = No se sabe

history_checking = { $computer ->
    [unnamed] Se perdió la respuesta del equipo. Comprobando si el historial se eliminó…
   *[other] Se perdió la respuesta de { $computer }. Comprobando si el historial se eliminó…
}

history_day = { DAY($time) }

history_delete_ask = { $computer ->
    [unnamed] ¿Eliminar el historial en el equipo?
   *[other] ¿Eliminar el historial en { $computer }?
}

history_delete_backups = Las copias de seguridad conservan estas entradas hasta que otras más recientes las sustituyan. En la lista queda una línea que indica que eliminaste el historial, cuándo y en qué dispositivo.

history_delete_on = { $computer ->
    [unnamed] Eliminar historial en el equipo…
   *[other] Eliminar historial en { $computer }…
}

history_delete_permissions = Tus permisos se quedan como están.

history_delete_reason = { $computer ->
    [unnamed] Eliminar el historial de tus respuestas en el equipo
   *[other] Eliminar el historial de tus respuestas en { $computer }
}

history_delete_what = { $computer ->
    [unnamed] Se elimina la lista de tus respuestas que guarda el equipo.
   *[other] Se elimina la lista de tus respuestas que guarda { $computer }.
}

history_delete_yes = { $check_by ->
    [icon] Eliminar
    [then_verify] Eliminar y luego verificar que eres tú
   *[other] Eliminar con { WORDS($check_by, -check-method) }
}

history_deleted = Eliminado

history_deleting = { $computer ->
    [unnamed] Eliminando el historial en el equipo…
   *[other] Eliminando el historial en { $computer }…
}

history_device_unknown = un dispositivo que esta aplicación no conoce

history_device_unknown_first = Un dispositivo que esta aplicación no conoce

history_done = { $computer ->
    [unnamed] El historial en el equipo se eliminó.
   *[other] El historial en { $computer } se eliminó.
}

history_everybody = Todos

history_for = Para { $fonsos }

history_for_on = { $computer ->
    [unnamed] Para { $name }, en el equipo
   *[other] Para { $name }, en { $computer }
}

history_for_worker_on = { $computer ->
    [unnamed] Para un agente auxiliar de { $fonso }, en el equipo
   *[other] Para un agente auxiliar de { $fonso }, en { $computer }
}

history_from = Desde

history_incomplete = Esta versión de Alfonso no puede mostrar todo esto.

history_its_answer = Respuesta de { $fonso }

history_missing_before = Aquí faltan sus respuestas anteriores a esta fecha: { $date }.

history_needs_update = { $computer } necesita una actualización para guardar un historial.

history_no_check = { WORDS($device, -this-device-first) } no puede verificar ahora que eres tú. No se eliminó nada.

history_nobody = No se sabe quién lo pidió

history_none = No hay nada con este filtro.

history_not_allowed = No permitido

history_not_known = { $computer ->
    [unnamed] No se sabe si el equipo lo ha eliminado. Compruébalo cuando el equipo vuelva a responder.
   *[other] No se sabe si { $computer } lo ha eliminado. Compruébalo cuando el equipo vuelva a responder.
}

history_not_reached = { $computer ->
    [unnamed] No se eliminó. No se pudo conectar con el equipo.
   *[other] No se eliminó. No se pudo conectar con { $computer }.
}

history_not_read = { $computer ->
    [unnamed] Esta vez no se pudo leer el historial del equipo.
   *[other] Esta vez no se pudo leer el historial de { $computer }.
}

history_not_shown = { $computer ->
    [unnamed] Ahora no se pueden mostrar las respuestas guardadas en el equipo.
   *[other] Ahora no se pueden mostrar las respuestas guardadas en { $computer }.
}

history_not_verified = { $computer ->
    [unnamed] El historial en el equipo no se eliminó. La verificación de que eres tú no se completó.
   *[other] El historial en { $computer } no se eliminó. La verificación de que eres tú no se completó.
}

history_not_whole = La lista no está completa.

history_nothing = Todavía no hay nada aquí. Cuando respondas a una solicitud, aparecerá aquí.

history_older = Leyendo respuestas anteriores…

history_on_the_page = En la página «Permisos»

history_page = Solicitud respondida

history_permissions = Permisos de { $fonso }

history_part = { $module ->
    [prefrontal] { -agent-coordination }
    [broca] { -model-runner }
    [thalamus] { -third-party-harnesses }
    [insula] { -usage-limits }
    [claustrum] { -credential-vault }
    [callosum] { -connected-devices }
    [entorhinal] { -fonsos-and-projects }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [occipital] { -chat-views }
    [colliculus] { -voice-and-media }
    [engram] { -backup-and-restore }
    [motor] { -remote-builds }
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[other] { -cortexkit }
}
history_pull = Desliza hacia abajo para reintentar.

history_reading = Leyendo el historial…

history_refused = { $computer } lo rechazó, así que el historial de ese equipo no se eliminó.

history_removed = Quitado

history_revoked = Revocado

history_shortened = Se acortó al guardarse.

history_show_all = Mostrar todo

history_still_reading = { $computer ->
    [unnamed] Todavía leyendo las respuestas guardadas en el equipo…
   *[other] Todavía leyendo las respuestas guardadas en { $computer }…
}

history_still_there = { $computer ->
    [unnamed] El historial sigue en el equipo.
   *[other] El historial sigue en { $computer }.
}

history_this_device = { WORDS($device, -this-device) }

history_this_device_first = { WORDS($device, -this-device-first) }

history_time = { $time }

history_title = Historial

history_unpaired = un dispositivo que ya no está vinculado

history_unpaired_alfonso_on = Alfonso en { $computer }, ya sin vincular

history_unpaired_first = Un dispositivo que ya no está vinculado

history_unpaired_named = { $device_name }, ya sin vincular

history_unreadable = { $count ->
    [one] { $computer ->
        [unnamed] Esta versión no puede mostrar { NUMBER($count) } respuesta del historial del equipo.
       *[other] Esta versión no puede mostrar { NUMBER($count) } respuesta del historial de { $computer }.
    }
    [many] { $computer ->
        [unnamed] Esta versión no puede mostrar { NUMBER($count) } de respuestas del historial del equipo.
       *[other] Esta versión no puede mostrar { NUMBER($count) } de respuestas del historial de { $computer }.
    }
   *[other] { $computer ->
        [unnamed] Esta versión no puede mostrar { NUMBER($count) } respuestas del historial del equipo.
       *[other] Esta versión no puede mostrar { NUMBER($count) } respuestas del historial de { $computer }.
    }
}

history_verified = Confirmado

history_verify = Verificación de que eres tú

history_was_deleted = Historial eliminado

history_when = Cuándo

history_worker = { $fonso ->
    [unnamed] Agente auxiliar de un Fonso desconocido
   *[other] Agente auxiliar de { $fonso }
}

history_worker_asked_on = { $computer ->
    [unnamed] Lo pidió un agente auxiliar de { $fonso }, en el equipo
   *[other] Lo pidió un agente auxiliar de { $fonso }, en { $computer }
}

history_you = Tú

history_your_answer = Tu respuesta

history_your_fonsos = Tus Fonsos
