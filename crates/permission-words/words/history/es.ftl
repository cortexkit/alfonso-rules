history_a_permission = Un permiso

history_a_request = Una solicitud

history_alfonso_on = Alfonso en { $computer }

history_all_fonsos = Todos los Fonsos

history_allowed = Permitido

history_allowed_again = Permitido de nuevo

history_and_others = { $name } y otros { NUMBER($count) }

history_answer = Respuesta

history_answer_unknown = No se sabe qué se respondió

history_answered_by = Quién respondió

history_asked_on = Lo pidió { $name }, en { $computer }

history_by = por { $fonso }

history_by_unknown = no se sabe por quién

history_by_unknown_first = No se sabe

history_checking = Se perdió la respuesta de { $computer }. Comprobando si el historial se eliminó…

history_day = { DAY($time) }

history_delete_ask = ¿Eliminar el historial en { $computer }?

history_delete_backups = Las copias de seguridad conservan estas entradas hasta que otras más recientes las sustituyan. En la lista queda una línea que indica que eliminaste el historial, cuándo y en qué dispositivo.

history_delete_on = Eliminar historial en { $computer }…

history_delete_permissions = Tus permisos se quedan como están.

history_delete_reason = Eliminar el historial de tus respuestas en { $computer }

history_delete_what = Se elimina la lista de tus respuestas que guarda { $computer }.

history_delete_yes = { $check_by ->
    [then_verify] Eliminar y luego verificar que eres tú
   *[other] Eliminar con { WORDS($check_by, -check-method) }
}

history_deleted = Eliminado

history_deleting = Eliminando el historial en { $computer }…

history_device_unknown = un dispositivo que esta aplicación no conoce

history_device_unknown_first = Un dispositivo que esta aplicación no conoce

history_done = El historial en { $computer } se eliminó.

history_everybody = Todos

history_for = Para { $fonsos }

history_for_on = Para { $name }, en { $computer }

history_for_worker_on = Para un agente auxiliar de { $fonso }, en { $computer }

history_from = Desde

history_incomplete = Esta versión de Alfonso no puede mostrar todo esto.

history_its_answer = Respuesta de { $fonso }

history_missing_before = Aquí faltan sus respuestas anteriores a esta fecha: { $date }.

history_needs_update = { $computer } necesita una actualización para guardar un historial.

history_no_check = { WORDS($device, -this-device-first) } no puede verificar ahora que eres tú. No se eliminó nada.

history_nobody = No se sabe quién lo pidió

history_none = No hay nada con este filtro.

history_not_allowed = No permitido

history_not_known = No se sabe si { $computer } lo ha eliminado. Compruébalo cuando el equipo vuelva a responder.

history_not_reached = No se eliminó. No se pudo conectar con { $computer }.

history_not_read = Esta vez no se pudo leer el historial de { $computer }.

history_not_shown = Ahora no se pueden mostrar las respuestas guardadas en { $computer }.

history_not_verified = No se eliminó. La verificación de que eres tú no se completó.

history_not_whole = La lista no está completa.

history_nothing = Todavía no hay nada aquí. Cuando respondas a una solicitud, aparecerá aquí.

history_older = Leyendo respuestas anteriores…

history_on_the_page = En la página «Permisos»

history_page = Solicitud respondida

history_permissions = Permisos de { $fonso }

history_pull = Desliza hacia abajo para reintentar.

history_reading = Leyendo el historial…

history_refused = No se eliminó. { $computer } lo rechazó.

history_removed = Quitado

history_revoked = Revocado

history_shortened = Se acortó al guardarse.

history_show_all = Mostrar todo

history_still_reading = Todavía leyendo las respuestas guardadas en { $computer }…

history_still_there = El historial sigue en { $computer }.

history_this_device = { WORDS($device, -this-device) }

history_this_device_first = { WORDS($device, -this-device-first) }

history_time = { $time }

history_title = Historial

history_unpaired = un dispositivo que ya no está vinculado

history_unpaired_alfonso_on = Alfonso en { $computer }, ya sin vincular

history_unpaired_first = Un dispositivo que ya no está vinculado

history_unpaired_named = { $device_name }, ya sin vincular

history_unreadable = { $count ->
    [one] Esta versión no puede mostrar { NUMBER($count) } respuesta del historial de { $computer }.
    [many] Esta versión no puede mostrar { NUMBER($count) } de respuestas del historial de { $computer }.
   *[other] Esta versión no puede mostrar { NUMBER($count) } respuestas del historial de { $computer }.
}

history_verified = Confirmado

history_verify = Verificación de que eres tú

history_was_deleted = Historial eliminado

history_when = Cuándo

history_worker = Agente auxiliar de { $fonso }

history_worker_asked_on = Lo pidió un agente auxiliar de { $fonso }, en { $computer }

history_you = Tú

history_your_answer = Tu respuesta

history_your_fonsos = Tus Fonsos
