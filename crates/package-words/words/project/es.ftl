project_ask_clear = ¿Quitar el tipo de proyecto?

project_ask_default = ¿Usar el paquete de memoria predeterminado?

project_ask_pack = ¿Usar este paquete de memoria?

project_back_none = Volver a dejarlo sin tipo…

project_cant_check = No se pudo comprobar este cambio.

project_cant_verify = { $computer ->
    [unnamed] El equipo no pudo pedirte que verificaras que eres tú, así que no se cambió nada.
   *[other] { $computer } no pudo pedirte que verificaras que eres tú, así que no se cambió nada.
}

project_certified = Versión oficial verificada

project_change_link = Cambiar…

project_changed_there = El proyecto cambió en el equipo. La página muestra su estado actual. Vuelve a elegir si todavía quieres hacer este cambio.

project_checking = Consultando el equipo…

project_declined = Se conserva la opción anterior. La verificación de que eres tú no se completó.

project_default_built_in = El predeterminado integrado

project_default_chosen = Elegido para este proyecto

project_default_kind = El predeterminado para este tipo de proyecto

project_folders = Carpetas

project_folders_not_read = No se pudieron leer las carpetas.

project_folders_old = No se pudieron volver a leer las carpetas. Estas son las últimas que se conocen.

project_follow = Seguir el predeterminado del tipo

project_follows = Sigue el predeterminado del tipo

project_fonsos = Fonsos

project_fonsos_not_read = No se pudo leer qué Fonsos trabajan aquí.

project_fonsos_old = No se pudo volver a leer qué Fonsos trabajan aquí. Estos son los últimos que se conocen.

project_gone = { $computer ->
    [unnamed] El equipo ya no tiene este proyecto.
   *[other] { $computer } ya no tiene este proyecto.
}

project_head = Fonso responsable del proyecto

project_in_use = En uso

project_kind = Tipo

project_kind_unread = No se pudo leer el tipo

project_left_behind = { $count ->
    [one] { NUMBER($count) } recuerdo de este proyecto está en categorías que ese paquete no tiene. Seguirá guardado, pero el mantenimiento nocturno lo omitirá.
    [many] { NUMBER($count) } de recuerdos de este proyecto están en categorías que ese paquete no tiene. Seguirán guardados, pero el mantenimiento nocturno los omitirá.
   *[other] { NUMBER($count) } recuerdos de este proyecto están en categorías que ese paquete no tiene. Seguirán guardados, pero el mantenimiento nocturno los omitirá.
}

project_left_uncounted = Ahora no se puede saber cuántos recuerdos quedarían fuera. Los que estén en categorías que ese paquete no tiene seguirán guardados, pero el mantenimiento nocturno los omitirá.

project_looking = Comprobando si el equipo guardó el cambio…

project_maybe_old = No se pudo volver a leer, así que puede haber cambiado.

project_new_default = Los recuerdos nuevos se guardarán con el paquete predeterminado para este tipo.

project_new_pack = Los recuerdos nuevos se guardarán con este paquete.

project_no_default = No hay un paquete predeterminado para este proyecto, así que no guarda recuerdos nuevos.

project_no_folders = No hay carpetas para este proyecto.

project_no_folders_here = { $computer ->
    [unnamed] Ninguna de las carpetas de este proyecto está en el equipo.
   *[other] Ninguna de las carpetas de este proyecto está en { $computer }.
}

project_no_fonsos = Ningún Fonso trabaja en este proyecto.

project_no_pack = { $computer ->
    [unnamed] Este paquete ya no está en el equipo. Instálalo allí o elige otro.
   *[other] Este paquete ya no está en { $computer }. Instálalo allí o elige otro.
}

project_no_replacement = El equipo no pudo indicar qué paquete usaría el proyecto en su lugar.

project_none_outside = Ese paquete incluye todas las categorías de los recuerdos de este proyecto.

project_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } no puede modificar proyectos en el equipo. Haz el cambio allí, en Alfonso.
   *[other] { WORDS($device, -this-device-first) } no puede modificar proyectos en { $computer }. Haz el cambio allí, en Alfonso.
}

project_not_checked_kind = No se pudo comprobar si este proyecto seguirá guardando recuerdos.

project_not_for_projects = Este paquete no es un paquete de memoria para proyectos.

project_not_sent = El cambio no se envió.

project_not_set = Sin definir

project_not_trusted = { $computer ->
    [unnamed] El equipo no confía en el editor de este paquete.
   *[other] { $computer } no confía en el editor de este paquete.
}

project_only_there = Cambia el tipo o el paquete de memoria desde Alfonso en un equipo.

project_pack = Paquete de memoria

project_pack_not_there = { $computer ->
    [unnamed] No está en el equipo
   *[other] No está en { $computer }
}

project_pack_stays = El paquete de memoria no cambia.

project_pack_unavailable = { $computer ->
    [unnamed] No disponible en el equipo
   *[other] No disponible en { $computer }
}

project_pack_unknown = Estado desconocido

project_pack_unread = No se pudo leer el paquete de memoria

project_packs = Paquetes de memoria

project_pick = Elige uno para revisar el cambio antes de verificar que eres tú.

project_question_kind = ¿Cambiar el tipo a «{ $kind }»?

project_reading = Leyendo…

project_reading_folders = Leyendo carpetas…

project_refused = El equipo rechazó este cambio.

project_reply_lost = Se perdió la respuesta del equipo. Todavía no se sabe si el cambio se guardó.

project_return_to = Volver a «{ $pack }»…

project_return_to_default = Volver al paquete predeterminado del tipo…

project_return_to_kind = Volver a «{ $kind }»…

project_saved = Guardado

project_show = Mostrar

project_status_checking = Esperando a que el equipo compruebe un cambio.

project_status_ended = El último cambio requiere atención.

project_stops_saving = Este proyecto dejará de guardar recuerdos nuevos. Los que ya existen seguirán guardados. Para volver a guardar recuerdos nuevos, elige un paquete de memoria o vuelve al tipo anterior.

project_stops_skips = { $count ->
    [one] El mantenimiento nocturno omitirá { NUMBER($count) } recuerdo.
    [many] El mantenimiento nocturno omitirá { NUMBER($count) } de recuerdos.
   *[other] El mantenimiento nocturno omitirá { NUMBER($count) } recuerdos.
}

project_title = Proyecto

project_use_default = Usar el predeterminado

project_verifying_another = { $computer ->
    [unnamed] El equipo está pidiendo otra verificación en este momento. Inténtalo de nuevo cuando termine.
   *[other] { $computer } está pidiendo otra verificación en este momento. Inténtalo de nuevo cuando termine.
}

project_version = Versión { $version }

project_version_blocked = { $computer ->
    [unnamed] Esta versión no se puede usar en el equipo. Elige otro paquete de memoria.
   *[other] Esta versión no se puede usar en { $computer }. Elige otro paquete de memoria.
}

project_waiting = { $computer ->
    [unnamed] Esperando al equipo…
   *[other] Esperando a { $computer }…
}

project_yes_clear = Quitar tipo y luego verificar que eres tú

project_yes_default = Usar el predeterminado y luego verificar que eres tú

project_yes_kind = Cambiar tipo y luego verificar que eres tú

project_yes_pack = Usar «{ $pack }» y luego verificar que eres tú
