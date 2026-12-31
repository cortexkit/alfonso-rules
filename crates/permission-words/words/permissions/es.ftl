a_computer = un equipo

a_computer_marked = { $mark } (equipo sin nombre)

a_fonso = un Fonso

a_fonso_first = Un Fonso

a_service = un servicio sin nombre

a_service_first = Un servicio sin nombre

alone = { $name }

another_computer = Otro equipo

another_computer_inside = otro equipo

another_computer_marked = { $mark } (otro equipo)

beside = { $left } · { $right }

comma = { $left }, { $right }

computer_unnamed = Equipo sin nombre

holder_project = Todos en «{ $project }»

holder_unknown = Fonso desconocido

holder_with_workers = { $name } y sus agentes auxiliares

holder_with_workers_unknown = Fonso desconocido y sus agentes auxiliares

one_worker = Uno de los agentes auxiliares de { $fonso }

perm_a_project = Todos los de un proyecto

perm_again = Volver a permitir…

perm_again_not = No se pudo volver a permitir. Sigue sin estar permitido.

perm_again_not_known = No se sabe si esto vuelve a estar permitido. Puede que ya lo esté. La lista lo mostrará.

perm_again_not_reached = { $computer ->
    [unnamed] No se pudo conectar con el equipo. Allí sigue sin estar permitido. Inténtalo de nuevo cuando el equipo vuelva a responder.
   *[other] No se pudo conectar con { $computer }. Allí sigue sin estar permitido. Inténtalo de nuevo cuando el equipo vuelva a responder.
}

perm_again_pending = { $computer } todavía no ha quitado esta prohibición. Hasta entonces, sigue sin estar permitido.

perm_all_computers = En todos los equipos

perm_also_allowed = También permitido, según lo que saben los otros equipos

perm_also_denied = Tampoco permitido, según lo que saben los otros equipos

perm_also_ends = También terminan estos permisos:

perm_linked = Estos permisos terminan junto con el permiso de arriba.

perm_linked_bot = Estos permisos terminan cuando el bot pierde el acceso al repositorio.

perm_any_fonso = Cualquier Fonso

perm_ask_again = ¿Volver a permitir esto?

perm_ask_cant_sign = Esta versión de Alfonso no puede confirmar esto. Hazlo en un equipo.

perm_ask_changed = Esta regla cambió mientras tanto.

perm_ask_counts_again = Lo que permitiste antes vuelve a ser válido, salvo si lo impide otra regla de «No permitir».

perm_ask_for = Para: { $holder }

perm_ask_gone = Esta regla ya no existe.

perm_ask_module_away = { $computer ->
    [unnamed] { $service } no responde en el equipo. Inténtalo de nuevo en un momento.
   *[other] { $service } no responde en { $computer }. Inténtalo de nuevo en un momento.
}

perm_ask_must_ask = { $fonso } tendrá que volver a pedir permiso.

perm_ask_must_ask_something = Algo en el equipo tendrá que volver a pedir permiso.

perm_ask_must_ask_unknown = Un Fonso tendrá que volver a pedir permiso.

perm_ask_must_ask_with_workers = { $fonso } y sus agentes auxiliares tendrán que volver a pedir permiso.

perm_ask_must_ask_with_workers_unknown = Un Fonso y sus agentes auxiliares tendrán que volver a pedir permiso.

perm_ask_no_answer = { $computer ->
    [unnamed] No se pudo conectar con el equipo. No se cambió nada.
   *[other] No se pudo conectar con { $computer }. No se cambió nada.
}

perm_ask_not_before = Esta prohibición se podrá quitar a partir de esta hora: { $time }. El reloj del dispositivo donde se denegó el permiso marca una hora incorrecta.

perm_ask_not_ready = Esta prohibición se podrá quitar en un momento. Inténtalo de nuevo.

perm_ask_not_yet = Esta prohibición todavía no se puede quitar. El reloj del dispositivo donde se denegó el permiso marca una hora incorrecta.

perm_ask_over = Esto ya terminó.

perm_ask_revoke = ¿Revocar este permiso?

perm_ask_will_ask = { $fonso } te preguntará la próxima vez.

perm_ask_will_ask_unknown = La próxima vez, te preguntará quien esté sujeto a esta regla.

perm_broad = Acceso amplio

perm_by_itself = Termina por sí solo

perm_changed = Esto cambió mientras tanto, así que no se hizo nada. Vuelve a revisarlo.

perm_checked_days = { $count ->
    [1] Comprobado hace 1 día
    [many] Comprobado hace { NUMBER($count) } de días
   *[other] Comprobado hace { NUMBER($count) } días
}

perm_checked_hours = Comprobado hace { NUMBER($count) } h

perm_checked_minutes = Comprobado hace { NUMBER($count) } min

perm_checked_now = Comprobado hace un momento

perm_confirm = Confirmar…

perm_confirm_all = Confirmar todos…

perm_count = { $count ->
    [one] { NUMBER($count) } permiso
    [many] { NUMBER($count) } de permisos
   *[other] { NUMBER($count) } permisos
}

perm_doesnt_count = No es válido por ahora

perm_effect_unknown = Esta aplicación no puede saber qué permite esta regla

perm_elsewhere_not_known = { WORDS($device, -this-device-first) } no sabe si es uno de los equipos que aparecen aquí.

perm_elsewhere_not_paired = Ese equipo no está vinculado con { WORDS($device, -this-device) }.

perm_elsewhere_not_paired_allowed = Ese equipo no está vinculado con { WORDS($device, -this-device) }. Revoca el permiso allí.

perm_elsewhere_not_paired_refused = Ese equipo no está vinculado con { WORDS($device, -this-device) }. Cámbialo allí.

perm_elsewhere_not_read = { WORDS($device, -this-device-first) } no puede comprobar ese equipo ahora.

perm_flows = Automatizaciones

perm_heading_fonsos = Fonsos

perm_heading_other = Otros

perm_here_not_accepted = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } aún no está configurado para aprobar permisos en el equipo.
   *[other] { WORDS($device, -this-device-first) } aún no está configurado para aprobar permisos en { $computer }.
}

perm_installed = Complemento instalado

perm_intro = Lo que tus Fonsos pueden hacer sin preguntarte.

perm_keeps = Este permiso sigue vigente en { $computers }.

perm_latest = Como muy tarde: { $time }

perm_left = { $computer ->
    [unnamed] { $other_computer ->
        [unnamed] Se quedó en el equipo. Ahora { $fonso } funciona en otro equipo.
       *[other] Se quedó en el equipo. Ahora { $fonso } funciona en { $other_computer }.
    }
   *[other] { $other_computer ->
        [unnamed] Se quedó en { $computer }. Ahora { $fonso } funciona en otro equipo.
       *[other] Se quedó en { $computer }. Ahora { $fonso } funciona en { $other_computer }.
    }
}

perm_mail_account = Cuenta: { $address }

perm_mail_anyone = Cualquiera

perm_mail_anyone_at = Cualquiera de { $site }

perm_mail_from = De: { $address }

perm_mail_replies = Solo respuestas a los correos enviados a { $address }

perm_mail_rule_id = ID de la regla: { $id }

perm_mail_same = Otra regla dice lo mismo, pero usa otra sesión de Google.

perm_mail_sent_from = { $computer ->
    [unnamed] Enviado desde el equipo
   *[other] Enviado desde { $computer }
}

perm_mail_sent_from_unknown = Enviado desde otro equipo

perm_mail_sent_from_unknown_with_id = Enviado desde otro equipo · { $id }

perm_mail_to = Para: { $recipient }

perm_mail_unreadable = El remitente y los destinatarios no están disponibles.

perm_needs_confirm = { $computer ->
    [unnamed] Necesita tu confirmación para el equipo
   *[other] Necesita tu confirmación para { $computer }
}

perm_no_match = Ningún permiso coincide con «{ $query }»

perm_no_matches = No hay permisos que coincidan

perm_none = Sin permisos.

perm_none_here = Aquí no aparece ningún permiso.

perm_not_checked = Todavía sin comprobar

perm_not_counting_yet = { $computer ->
    [unnamed] Todavía no es válido en el equipo
   *[other] Todavía no es válido en { $computer }
}

perm_not_known = No se sabe si esto se revocó. Puede que siga permitido.

perm_not_known_only = No se sabe si esto se revocó.

perm_not_reached = { $computer ->
    [unnamed] No se pudo conectar con el equipo, así que allí no se revocó nada.
   *[other] No se pudo conectar con { $computer }, así que allí no se revocó nada.
}

perm_not_revoked = No se pudo revocar. Sigue permitido.

perm_not_revoked_only = No se pudo revocar.

perm_not_since = Última comprobación: { $time }

perm_not_verified = No se cambió nada. La verificación de que eres tú no se completó.

perm_note_from = Última lectura de sus permisos: { $time }.

perm_note_incomplete = { $service ->
    [unnamed] { $computer ->
        [unnamed] No se pudieron leer algunos permisos de un servicio sin nombre en el equipo. No se aplican hasta que se puedan leer.
       *[other] No se pudieron leer algunos permisos de un servicio sin nombre en { $computer }. No se aplican hasta que se puedan leer.
    }
   *[other] { $computer ->
        [unnamed] No se pudieron leer algunos permisos de «{ $service }» en el equipo. No se aplican hasta que se puedan leer.
       *[other] No se pudieron leer algunos permisos de «{ $service }» en { $computer }. No se aplican hasta que se puedan leer.
    }
}

perm_note_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } no tiene permiso para ver los permisos del equipo.
   *[other] { WORDS($device, -this-device-first) } no tiene permiso para ver los permisos de { $computer }.
}

perm_note_not_kept = { $count ->
    [one] { $computer ->
        [unnamed] Aquí falta { NUMBER($count) } regla sobre el correo hasta que el equipo responda.
       *[other] Aquí falta { NUMBER($count) } regla sobre el correo hasta que { $computer } responda.
    }
    [many] { $computer ->
        [unnamed] Aquí faltan { NUMBER($count) } de reglas sobre el correo hasta que el equipo responda.
       *[other] Aquí faltan { NUMBER($count) } de reglas sobre el correo hasta que { $computer } responda.
    }
   *[other] { $computer ->
        [unnamed] Aquí faltan { NUMBER($count) } reglas sobre el correo hasta que el equipo responda.
       *[other] Aquí faltan { NUMBER($count) } reglas sobre el correo hasta que { $computer } responda.
    }
}

perm_note_not_yet = { $computer } todavía no ha respondido

perm_note_off = { $service ->
    [unnamed] { $computer ->
        [unnamed] Un servicio sin nombre está desactivado en el equipo
       *[other] Un servicio sin nombre está desactivado en { $computer }
    }
   *[other] { $computer ->
        [unnamed] El servicio «{ $service }» está desactivado en el equipo
       *[other] El servicio «{ $service }» está desactivado en { $computer }
    }
}

perm_note_off_from = Última lectura: { $time }.

perm_note_quiet = { $computer } no responde

perm_note_rows = { $count ->
    [one] { $computer ->
        [unnamed] { NUMBER($count) } permiso no se puede mostrar. Míralo en el equipo.
       *[other] { NUMBER($count) } permiso no se puede mostrar. Míralo en { $computer }.
    }
    [many] { $computer ->
        [unnamed] { NUMBER($count) } de permisos no se pueden mostrar. Míralos en el equipo.
       *[other] { NUMBER($count) } de permisos no se pueden mostrar. Míralos en { $computer }.
    }
   *[other] { $computer ->
        [unnamed] { NUMBER($count) } permisos no se pueden mostrar. Míralos en el equipo.
       *[other] { NUMBER($count) } permisos no se pueden mostrar. Míralos en { $computer }.
    }
}

perm_note_silent = { $computer } no responde, así que sus permisos no aparecen aquí.

perm_note_silent_many = Estos equipos no responden, así que sus permisos no aparecen aquí: { $computers }.

perm_note_starting = { $computer } todavía se está iniciando, así que puede que aquí falten algunos de sus permisos.

perm_note_starting_long = { $computer } todavía no ha iniciado todo, así que puede que aquí falten algunos de sus permisos.

perm_note_unread = { $service ->
    [unnamed] { $computer ->
        [unnamed] No se pudo leer lo que un servicio sin nombre permite en el equipo, así que puede que falte aquí.
       *[other] No se pudo leer lo que un servicio sin nombre permite en { $computer }, así que puede que falte aquí.
    }
   *[other] { $computer ->
        [unnamed] No se pudo leer lo que «{ $service }» permite en el equipo, así que puede que falte aquí.
       *[other] No se pudo leer lo que «{ $service }» permite en { $computer }, así que puede que falte aquí.
    }
}

perm_note_unread_older = { $service ->
    [unnamed] { $computer ->
        [unnamed] No se pudo leer lo que un servicio sin nombre permite en el equipo, así que lo que se muestra aquí de este servicio puede estar desactualizado.
       *[other] No se pudo leer lo que un servicio sin nombre permite en { $computer }, así que lo que se muestra aquí de este servicio puede estar desactualizado.
    }
   *[other] { $computer ->
        [unnamed] No se pudo leer lo que «{ $service }» permite en el equipo, así que lo que se muestra aquí de este servicio puede estar desactualizado.
       *[other] No se pudo leer lo que «{ $service }» permite en { $computer }, así que lo que se muestra aquí de este servicio puede estar desactualizado.
    }
}

perm_nothing = No se permite nada sin preguntar.

perm_on_computer = Cambia esto en un equipo.

perm_only_on = { $computer ->
    [unnamed] Solo en el equipo
   *[other] Solo en { $computer }
}

perm_others = Otros

perm_pending = Revocación pendiente. Puede que el acceso siga permitido.

perm_programs = Programas

perm_reading = Leyendo los permisos…

perm_refused = No permitido

perm_removal_unreadable = No se puede leer en qué equipos se ha quitado ya.

perm_removed_failed = { $computer ->
    [unnamed] Quitado en el equipo. No se pudo confirmar en otros equipos. Quítalo en los equipos de abajo donde siga activo.
   *[other] Quitado en { $computer }. No se pudo confirmar en otros equipos. Quítalo en los equipos de abajo donde siga activo.
}

perm_removed_everywhere = Quitado en todos los equipos.

perm_removed_here = { $computer ->
    [unnamed] Se quitó en el equipo.
   *[other] Se quitó en { $computer }.
}

perm_removed_not_confirmed = { $computer ->
    [unnamed] Quitado en el equipo. No se pudo confirmar en otros equipos.
   *[other] Quitado en { $computer }. No se pudo confirmar en otros equipos.
}

perm_removed_only_here = { $computer ->
    [unnamed] Se quitó solo en el equipo.
   *[other] Se quitó solo en { $computer }.
}

perm_removing = { $computer ->
    [unnamed] Quitado en el equipo. Quitando en otros equipos…
   *[other] Quitado en { $computer }. Quitando en otros equipos…
}

perm_revoke = Revocar

perm_revoke_unreadable = No se puede leer en qué equipos se ha revocado ya.

perm_revoked = Revocado

perm_revoked_everywhere = Revocado en todos los equipos.

perm_revoked_everywhere_stopping = Se revocó en todos los equipos. Se está deteniendo el trabajo que usaba el permiso.

perm_revoked_failed = { $computer ->
    [unnamed] Revocado en el equipo. No se pudo confirmar en otros equipos. Revoca el permiso en los equipos de abajo donde siga activo.
   *[other] Revocado en { $computer }. No se pudo confirmar en otros equipos. Revoca el permiso en los equipos de abajo donde siga activo.
}

perm_revoked_here = { $computer ->
    [unnamed] Se revocó en el equipo.
   *[other] Se revocó en { $computer }.
}

perm_revoked_not_confirmed = { $computer ->
    [unnamed] Revocado en el equipo. No se pudo confirmar en otros equipos.
   *[other] Revocado en { $computer }. No se pudo confirmar en otros equipos.
}

perm_revoked_only_here = { $computer ->
    [unnamed] Se revocó solo en el equipo.
   *[other] Se revocó solo en { $computer }.
}

perm_revoked_stopping = Se revocó. Se está deteniendo el trabajo que usaba el permiso.

perm_revoked_stopping_on = { $computer ->
    [unnamed] Se revocó en el equipo. Se está deteniendo el trabajo que usaba el permiso.
   *[other] Se revocó en { $computer }. Se está deteniendo el trabajo que usaba el permiso.
}

perm_revoked_stopping_only_on = { $computer ->
    [unnamed] Se revocó solo en el equipo. Se está deteniendo el trabajo que usaba el permiso.
   *[other] Se revocó solo en { $computer }. Se está deteniendo el trabajo que usaba el permiso.
}

perm_revoking = Revocando…

perm_revoking_elsewhere = { $computer ->
    [unnamed] Revocado en el equipo. Revocando en otros equipos…
   *[other] Revocado en { $computer }. Revocando en otros equipos…
}

perm_says = { $computer }:

perm_search = Buscar permisos

perm_services = Servicios de CortexKit

perm_sheet_again = ¿Dejar que { $fonso } vuelva a pedirlo?

perm_sheet_again_unknown = ¿Dejar que un Fonso vuelva a pedirlo?

perm_sheet_older = Si allí hay un permiso anterior para esto, { $fonso } puede usarlo sin preguntar.

perm_sheet_older_unknown = Si allí hay un permiso anterior para esto, volverá a aplicarse allí sin que se te pregunte.

perm_sheet_again_yes = { $check_by ->
    [icon] Volver a permitir
    [then_verify] Volver a permitir y luego verificar que eres tú
   *[other] Volver a permitir con { WORDS($check_by, -check-method) }
}

perm_sheet_confirm_title = { $count ->
    [1] ¿Confirmar este permiso?
    [many] ¿Confirmar estos permisos ({ NUMBER($count) })?
   *[other] ¿Confirmar estos { NUMBER($count) } permisos?
}

perm_sheet_confirm_yes = { $check_by ->
    [icon] Confirmar
    [then_verify] Confirmar y luego verificar que eres tú
   *[other] Confirmar con { WORDS($check_by, -check-method) }
}

perm_sheet_goes_away_all = Este «no» deja de aplicarse en todos tus equipos.

perm_sheet_goes_away_on = Este «no» deja de aplicarse en { $computers }.

perm_sheet_not_signed = { WORDS($device, -this-device-first) } no pudo firmar, así que no cambió nada. Inténtalo de nuevo.

perm_sheet_scroll = Desplázate hasta el final para confirmar

perm_sheet_scroll_again = Desplázate hasta el final para volver a permitirlo

perm_sheet_some = { NUMBER($count) } de { NUMBER($total) }

perm_sheet_whole_again = Estos permisos van juntos y solo se pueden volver a permitir todos a la vez.

perm_sheet_whole_confirm = Estos permisos van juntos y solo se pueden confirmar todos a la vez.

perm_signed_again = Enviado. Falta que los equipos lo apliquen.

perm_signed_confirmed = { $computer ->
    [unnamed] Confirmado. Falta que el equipo lo aplique.
   *[other] Confirmado. Falta que { $computer } lo aplique.
}

perm_signed_not_confirmed = { $computer ->
    [unnamed] No se pudo confirmar. Sigue sin ser válido en el equipo.
   *[other] No se pudo confirmar. Sigue sin ser válido en { $computer }.
}

perm_signed_not_known = No se sabe si esto llegó. Alfonso no lo volverá a enviar por sí solo.

perm_signed_unsure = Todavía no se sabe si esto llegó. Alfonso lo sigue intentando.

perm_state_active = Activo

perm_state_changing = Se está cambiando

perm_state_expired = Caducado

perm_state_not_confirmed = Sin confirmar

perm_state_not_there_yet = Todavía no ha llegado

perm_state_on = { $computer }: { $state }

perm_state_other = Estado no disponible

perm_state_pending = Se está quitando

perm_state_queued = En espera del equipo

perm_state_refused = Rechazado

perm_state_removed = Quitado

perm_state_replaced = Sustituido

perm_state_revoking = Se está revocando

perm_still_allowed = Sigue permitido en { $computers }: no se puede conectar.

perm_still_counts = Esta regla sigue vigente en { $computers } hasta que el cambio se confirme allí.

perm_still_counts_and_another = Esta regla sigue vigente en { $computers } y en otro equipo hasta que el cambio se confirme allí.

perm_still_counts_another = Esta regla sigue vigente en otro equipo hasta que el cambio se confirme allí.

perm_still_not = Sigue sin estar permitido en { $computers }.

perm_still_refused = Sigue sin estar permitido en { $computers }: no se puede conectar.

perm_stopped_by = Bloqueado por «{ $rule }»

perm_stopped_by_other = Bloqueado por otra regla

perm_these_computers = En estos equipos

perm_time_over = Se acabó su tiempo

perm_title = Permisos

perm_unavailable = { $computer } no puede hacer eso en este momento, así que no se cambió nada. Inténtalo de nuevo más tarde.

perm_until_worker = Hasta que termine este agente auxiliar

perm_unread = { $service ->
    [unnamed] { $computer ->
        [unnamed] No se pudo leer lo que un servicio sin nombre permite en el equipo.
       *[other] No se pudo leer lo que un servicio sin nombre permite en { $computer }.
    }
   *[other] { $computer ->
        [unnamed] No se pudo leer lo que «{ $service }» permite en el equipo.
       *[other] No se pudo leer lo que «{ $service }» permite en { $computer }.
    }
}

perm_went_back = { $computer ->
    [unnamed] Se restauraron en el equipo los permisos de la copia de seguridad ({ DAY($date) }). Algunos que revocaste desde entonces podrían estar activos de nuevo.
   *[other] Se restauraron en { $computer } los permisos de la copia de seguridad ({ DAY($date) }). Algunos que revocaste desde entonces podrían estar activos de nuevo.
}

perm_went_back_dismiss = Descartar

perm_yes_again_all = Volver a permitir en todos los equipos

perm_yes_again_on = { $computer ->
    [unnamed] Volver a permitir en el equipo
   *[other] Volver a permitir en { $computer }
}

perm_yes_again_these = Volver a permitir en estos equipos

perm_yes_all = Revocar en todos los equipos

perm_yes_on = { $computer ->
    [unnamed] Revocar en el equipo
   *[other] Revocar en { $computer }
}

perm_yes_these = Revocar en estos equipos

perm_yours = Tuyos

state_with_reason = { $state } · { $reason }

the_computer = El equipo
