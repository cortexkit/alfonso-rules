pkg_a_file = Un archivo

pkg_a_permission = Un permiso

pkg_access_erases = Esta automatización borrará sus datos guardados la primera vez que se ejecute después de la actualización.

pkg_access_no_more = Sin acceso adicional.

pkg_access_unchecked = No se pudo comprobar cómo cambia el acceso en esta versión.

pkg_action_unavailable = No disponible en esta versión.

pkg_action_unnamed = Una acción

pkg_actions_changed = Cambios en las acciones del complemento

pkg_after = Después

pkg_also_destinations = Cambiaron los campos que identifican los destinos.

pkg_also_inputs = Cambiaron los requisitos de los datos de entrada.

pkg_also_other = Cambiaron otros detalles.

pkg_also_preview = Cambió la vista previa de la solicitud de aprobación.

pkg_also_risk_source = Cambió el origen de la valoración del riesgo.

pkg_also_wording = Cambió el texto de la solicitud de aprobación.

pkg_and_more = y { NUMBER($count) } más

pkg_approve_before_all = Puedes dar tu aprobación antes de conectar los servicios. Cada servicio empieza a funcionar cuando se conecta.

pkg_asks_first = Pide permiso antes

pkg_asks_not = No pide permiso antes

pkg_asks_once_more = { $computer ->
    [unnamed] Después, el equipo te pide confirmarlo una vez más, porque no todo esto es de CortexKit.
   *[other] Después, { $computer } te pide confirmarlo una vez más, porque no todo esto es de CortexKit.
}

pkg_aspect_access = Acceso

pkg_aspect_checks = Comprobaciones

pkg_aspect_files = Archivos

pkg_aspect_package = Paquete

pkg_aspect_publisher = Editor

pkg_aspect_signins = Sesiones

pkg_aspect_skills = Habilidades incluidas

pkg_aspect_version = Versión

pkg_aspect_warnings = Advertencias

pkg_aspect_words = Título y resumen

pkg_before = Antes

pkg_blocked = Bloqueada

pkg_can_change = Puede modificar

pkg_can_read = Puede leer

pkg_cancel = Cancelar

pkg_cant_compare = Estas versiones no se pueden comparar línea por línea en { WORDS($device, -this-device) }.

pkg_change_added = Añadido

pkg_change_changed = Modificado

pkg_change_other = Otro cambio

pkg_change_removed = Quitado

pkg_changes = Cambios

pkg_check_again = Volver a comprobar

pkg_check_status = Comprobar estado

pkg_checking_status = Comprobando el estado…

pkg_checksum = Suma de comprobación

pkg_choice_unnamed = Una opción

pkg_choices_heading = Opciones

pkg_close = Cerrar

pkg_compare_cut = Comparación incompleta. Solo se muestra parte de los cambios en los archivos.

pkg_compare_title = Comparar archivos

pkg_connect_heading = Conecta los servicios necesarios

pkg_connection_goes = { $service ->
    [missing] Esta versión quita la conexión. Tu sesión y sus permisos se mantienen.
   *[other] Esta versión quita la conexión. Tu sesión de { $service } y sus permisos se mantienen.
}

pkg_connection_removed_title = Conexión quitada

pkg_details = Detalles

pkg_done_approval = La aprobación se guardó.

pkg_earlier_missing = Es posible que falten cambios anteriores.

pkg_end_not_known = No se sabe cuándo termina esta revisión.

pkg_explanation = Explicación

pkg_fail_compare = No se pudieron comparar estas versiones.

pkg_fail_source = No se pudo cargar el código fuente de esta versión.

pkg_failure_no_answer = { $computer ->
    [unnamed] No se pudo comprobar en el equipo.
   *[other] No se pudo comprobar en { $computer }.
}

pkg_failure_old = { $computer ->
    [unnamed] El equipo envió una revisión anterior. Vuelve a comprobar los paquetes.
   *[other] { $computer } envió una revisión anterior. Vuelve a comprobar los paquetes.
}

pkg_file_changes = Cambios en archivos

pkg_file_mismatch = Este archivo no coincide con la revisión. Vuelve a comprobar los paquetes.

pkg_flow_allow_first = Primero permite el acceso adicional de arriba.

pkg_flow_allow_more = Permitir que «{ $flow }» tenga más acceso

pkg_flow_can_more = «{ $flow }» puede hacer más después de esta actualización

pkg_flow_erases = Esta actualización elimina lo que ha guardado la automatización. Apruébala en Alfonso, en un equipo.

pkg_flow_not_compared = { $computer ->
    [unnamed] El equipo no pudo comparar lo que puede hacer esta actualización. Apruébala en Alfonso, en un equipo.
   *[other] { $computer } no pudo comparar lo que puede hacer esta actualización. Apruébala en Alfonso, en un equipo.
}

pkg_for_proposal = Esta revisión corresponde a una propuesta.

pkg_grows_change_data = Ahora puede modificar datos con { $operation }

pkg_grows_claims = Pide reservar { $kind } para { $fonso }. «Coordinación de agentes» no tiene en cuenta esta reserva.

pkg_grows_claims_audience = Pide reservar { $kind } para los Fonsos a los que está destinada. «Coordinación de agentes» no tiene en cuenta esta reserva.

pkg_grows_claims_self = Pide reservar { $kind } para el Fonso que ejecuta esta automatización. «Coordinación de agentes» no tiene en cuenta esta reserva.

pkg_grows_event = Puede iniciarse cuando { $source } comunica un evento.

pkg_grows_folder = Puede acceder a una carpeta más: { $folder }

pkg_grows_folder_wider = Tiene más acceso a esta carpeta: { $folder }

pkg_grows_folder_write = Ahora puede escribir en esta carpeta: { $folder }

pkg_grows_mentions = Puede mencionar a más Fonsos en { $room }.

pkg_grows_operation = Puede usar una operación nueva: { $operation }

pkg_grows_private_provider = Puede enviar contenido privado a otro proveedor de modelos: { $provider }

pkg_grows_site = Puede conectarse con otro sitio: { $site }

pkg_grows_site_method = Ahora puede usar { $method } en { $site }

pkg_grows_spend_with = Puede gastar dinero en llamadas a modelos con { $operation }

pkg_grows_use_on_behalf = Puede usar { $operation } en nombre de otro Fonso.

pkg_incomplete_title = Algunos paquetes no se pudieron comprobar.

pkg_keeps_access = Los Fonsos que ahora pueden usar este complemento podrán seguir usándolo después de la actualización.

pkg_limited_inputs = El complemento fija o limita algunos datos de entrada.

pkg_line_no_answer = { $computer ->
    [unnamed] El equipo no respondió.
   *[other] { $computer } no respondió.
}

pkg_loaded = { $here } de { $total }

pkg_loading_compare = Comparando archivos…

pkg_loading_source = Cargando el código fuente…

pkg_loses_plugin = Los Fonsos pierden el acceso a este servicio a través del complemento.

pkg_mark_kept = Se mantiene

pkg_mark_new = Nuevo

pkg_mark_removed = Quitado

pkg_more_aud_agent = Puede dirigirse a otro Fonso.

pkg_more_aud_global = Puede dirigirse a Fonsos de todos los espacios de trabajo.

pkg_more_aud_ws = Puede dirigirse a Fonsos de un espacio de trabajo nuevo.

pkg_more_break = Puede despertar a { $fonso } en sus horas de silencio.

pkg_more_break_audience = Puede despertar en sus horas de silencio a los Fonsos a los que está destinada.

pkg_more_break_self = Puede despertar en sus horas de silencio al Fonso que ejecuta esta automatización.

pkg_more_cap_removed = Se quitó un límite de gasto en modelos.

pkg_more_cap_run = Puede gastar más en llamadas a modelos en cada ejecución.

pkg_more_cap_usd = Puede gastar más en llamadas a modelos.

pkg_more_cap_window = Puede volver a gastar antes el importe permitido.

pkg_more_digest_piggy = Puede incluir un resumen en otro mensaje sin despertar al Fonso.

pkg_more_digest_silent = Puede guardar un resumen en silencio.

pkg_more_digest_wake = Puede despertar a un Fonso para entregarle un resumen.

pkg_more_facts = Puede leer datos sobre los Fonsos.

pkg_more_facts_target = Puede leer datos sobre { $fonso }.

pkg_more_facts_target_audience = Puede leer datos sobre los Fonsos a los que está destinada.

pkg_more_facts_target_self = Puede leer datos sobre el Fonso que ejecuta esta automatización.

pkg_more_facts_text = Puede leer el texto privado de esos datos.

pkg_more_max_targets = Ahora puede actuar sobre { NUMBER($count) } Fonsos como máximo en cada ejecución.

pkg_more_notice_louder = Puede marcar avisos para señalar que requieren atención.

pkg_more_notice_sink = Puede enviar avisos al propietario.

pkg_more_secret_added = Puede usar una clave de API más.

pkg_more_secret_changed = Puede usar una clave de API para más tipos de solicitudes.

pkg_more_sink_digest = Puede enviar resúmenes a un destinatario más.

pkg_more_sink_room = Puede publicar mensajes en una sala más.

pkg_more_sink_wait = Puede poner fin a la espera de elementos de un tablero.

pkg_more_spend_money = Puede gastar dinero en llamadas a modelos.

pkg_more_target_board = Puede actuar en más tableros.

pkg_more_target_board_read = Puede leer más tableros.

pkg_more_target_status = Puede consultar el estado de más Fonsos.

pkg_more_template_body = Cambió la plantilla de la automatización.

pkg_more_template_params = Cambiaron los ajustes de la plantilla.

pkg_needs_newer_app = Actualiza Alfonso en { WORDS($device, -this-device) } para ver esta revisión.

pkg_needs_permission_again = Los Fonsos volverán a necesitar permiso para usar este complemento después de la actualización.

pkg_never_arrived = { $computer ->
    [unnamed] El equipo no tiene constancia de esta solicitud. Vuelve a comprobarlo antes de instalarlo.
   *[other] { $computer } no tiene constancia de esta solicitud. Vuelve a comprobarlo antes de instalarlo.
}

pkg_new_in = Novedades de la versión { $version }

pkg_no_computer = { WORDS($device, -this-device-first) } no sabe de qué equipo se trata, así que no puede instalar nada aquí.

pkg_no_connection = No añade ninguna conexión con un servicio.

pkg_no_diff_lines = Las líneas modificadas no se muestran aquí. Compáralas en un equipo.

pkg_no_notes = No hay notas de la versión.

pkg_no_notes_compare = No hay notas de la versión. En «Detalles» puedes comparar los archivos.

pkg_no_yes_hidden = Esta revisión tiene caracteres que nadie puede ver. Están marcados.

pkg_no_yes_incomplete = { $count ->
    [one] { $computer ->
        [unnamed] El equipo no pudo comprobarlo todo: falta { NUMBER($count) } paquete.
       *[other] { $computer } no pudo comprobarlo todo: falta { NUMBER($count) } paquete.
    }
    [many] { $computer ->
        [unnamed] El equipo no pudo comprobarlo todo: faltan { NUMBER($count) } de paquetes.
       *[other] { $computer } no pudo comprobarlo todo: faltan { NUMBER($count) } de paquetes.
    }
   *[other] { $computer ->
        [unnamed] El equipo no pudo comprobarlo todo: faltan { NUMBER($count) } paquetes.
       *[other] { $computer } no pudo comprobarlo todo: faltan { NUMBER($count) } paquetes.
    }
}

pkg_no_yes_not_clear = Hay partes de esta revisión que no concuerdan entre sí, así que no se puede aprobar aquí. Vuelve a comprobar.

pkg_no_yes_update_app = Esta revisión tiene algo que esta versión de Alfonso no puede mostrar. Actualiza Alfonso y vuelve a comprobar.

pkg_not_accepted = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } todavía no está configurado para aprobar en el equipo.
   *[other] { WORDS($device, -this-device-first) } todavía no está configurado para aprobar en { $computer }.
}

pkg_not_sent_over = No se envió: la revisión ya había terminado. No se instaló nada.

pkg_not_sent_stored = No se envió: { WORDS($device, -this-device) } no pudo guardar la solicitud primero. No se instaló nada.

pkg_not_sent_way = { $computer ->
    [unnamed] No se envió: no se pudo conectar con el equipo. No se instaló nada.
   *[other] No se envió: no se pudo conectar con { $computer }. No se instaló nada.
}

pkg_nothing_installed = No se instaló nada.

pkg_nothing_value = Nada

pkg_only_on = { $computer ->
    [unnamed] Solo en el equipo
   *[other] Solo en { $computer }
}

pkg_outside_publisher = { $count ->
    [one] Este paquete es de un editor externo.
    [many] Estos paquetes son de editores externos.
   *[other] Estos paquetes son de editores externos.
}

pkg_overview = Resumen

pkg_package_of = { $package } { $version }

pkg_package_version = { $package } · { $version }

pkg_parent = Lo necesita: { $parent }

pkg_part_of_request = Esto forma parte de una solicitud

pkg_permissions_changed = Los permisos cambiaron mientras tanto. No se instaló nada.

pkg_permissions_count = { $count ->
    [one] { NUMBER($count) } permiso
    [many] { NUMBER($count) } de permisos
   *[other] { NUMBER($count) } permisos
}

pkg_permissions_size = Ocupan { $size }

pkg_permissions_too_many = { NUMBER($count) } permisos; con una aprobación se firman { NUMBER($most) } como máximo.

pkg_persona_note = Se instala en tus equipos. El Fonso se contrata aparte.

pkg_pick_at_least_in = Elige al menos { NUMBER($count) } en «{ $heading }»

pkg_pick_between_in = Elige entre { NUMBER($low) } y { NUMBER($high) } en «{ $heading }»

pkg_pick_exactly_in = Elige { NUMBER($count) } en «{ $heading }»

pkg_pick_none_in = No elijas nada en «{ $heading }»

pkg_pick_one_or_two_in = Elige 1 o 2 en «{ $heading }»

pkg_pick_up_to_in = Elige hasta { NUMBER($count) } en «{ $heading }»

pkg_reads_fact = Acciones de lectura

pkg_refusal_applying = Otra solicitud para esta revisión todavía está en curso.

pkg_refusal_changed = La revisión cambió. Vuelve a comprobar los paquetes.

pkg_refusal_held = Otro paquete instalado necesita justo la versión actual de este. Cambia primero ese otro paquete en el equipo.

pkg_refusal_key = Esta solicitud ya se envió antes. Vuelve a comprobar los paquetes para continuar.

pkg_refusal_mod_broken = «{ $service }» dio una respuesta que no se puede usar.

pkg_refusal_mod_broken_unknown = Un servicio dio una respuesta que no se puede usar.

pkg_refusal_mod_refused = «{ $service }» no aceptó los paquetes.

pkg_refusal_mod_refused_unknown = Un servicio no aceptó los paquetes.

pkg_refusal_mod_silent = «{ $service }» no respondió mientras se comprobaba este paquete.

pkg_refusal_mod_silent_unknown = Un servicio no respondió mientras se comprobaba este paquete.

pkg_refusal_nobody = El equipo no puede verificar en este momento que eres tú.

pkg_refusal_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } no tiene permiso para hacer esto en el equipo.
   *[other] { WORDS($device, -this-device-first) } no tiene permiso para hacer esto en { $computer }.
}

pkg_refusal_not_needed = { $computer ->
    [unnamed] Esta versión ya no necesita aprobación en el equipo.
   *[other] Esta versión ya no necesita aprobación en { $computer }.
}

pkg_refusal_not_there = El equipo ya no tiene esta revisión. Vuelve a comprobar los paquetes.

pkg_refusal_over = La revisión caducó. Vuelve a comprobar los paquetes.

pkg_refusal_permissions = Los permisos de las casillas marcadas cambiaron mientras tanto.

pkg_refusal_too_large = Esta revisión es demasiado grande. Elige menos paquetes.

pkg_refusal_wrong_choice = Lo que se eligió no está entre las opciones que ofrece el equipo. Revisa las opciones.

pkg_refused_request = Esta solicitud se rechazó.

pkg_reply_missing = Todavía no hemos recibido respuesta. Comprueba el estado antes de intentarlo de nuevo.

pkg_requested_by = Solicitado por { $fonso }

pkg_requested_by_unknown = Solicitado por un Fonso

pkg_returns_keys = Bloqueada porque puede devolver contraseñas o claves de API.

pkg_review_mismatch = La revisión no coincide con las versiones elegidas de los paquetes.

pkg_review_replaced = La revisión cambió. Comprueba la lista nueva antes de decidir otra vez.

pkg_review_unreadable = No se pudo comprobar. El equipo devolvió datos de la revisión que esta aplicación no puede usar.

pkg_risk_destructive = Destructiva

pkg_risk_other = Riesgo desconocido

pkg_risk_read = Leer

pkg_risk_write = Modificar

pkg_runs = Se ejecuta

pkg_saved_no_hire = No se contrató a ningún Fonso.

pkg_saved_version = La versión { $version } está seleccionada para tus equipos.

pkg_saving_approval = Guardando la aprobación…

pkg_saving_selection = Guardando la selección…

pkg_scopes_asked = Acceso solicitado a la cuenta

pkg_scopes_changed = Cambios en el acceso a la cuenta

pkg_scopes_fewer = { $service ->
    [missing] El complemento solicita menos acceso. Esta actualización no revoca permisos en tu cuenta.
   *[other] El complemento solicita menos acceso. Esta actualización no revoca permisos en tu cuenta de { $service }.
}

pkg_scopes_new = { $count ->
    [one] Actualizar el complemento no le concede el permiso nuevo.
    [many] Actualizar el complemento no le concede los permisos nuevos.
   *[other] Actualizar el complemento no le concede los permisos nuevos.
}

pkg_scopes_note = Estos son los permisos que solicita el complemento. Instalarlo no los concede.

pkg_scopes_same = El complemento solicita los mismos permisos que antes.

pkg_scopes_untouched = { $service ->
    [missing] Esta actualización no concede ni revoca permisos en tu cuenta.
   *[other] Esta actualización no concede ni revoca permisos en tu cuenta de { $service }.
}

pkg_sends_email = Envía correos. Requiere «Enviar una vez» o una regla de correo aplicable.

pkg_service_label = Conexión con un servicio

pkg_signin_fallback = Una sesión

pkg_signin_label = Inicio de sesión

pkg_signin_method_changed = Cambió el método de inicio de sesión.

pkg_source_title = Código fuente

pkg_state_checking = Comprobando este paquete y lo que necesita…

pkg_status_there = Ya instalado

pkg_status_will_go = Se quitará

pkg_status_will_install = Se instalará

pkg_status_will_update = Se actualizará

pkg_target_email = Dirección de correo

pkg_target_other = Otro destino

pkg_target_web = Sitio web

pkg_targets = { $count ->
    [one] Destino: { $targets }
    [many] Destinos: { $targets }
   *[other] Destinos: { $targets }
}

pkg_ticks_too_large = Los permisos ocupan más de lo que cabe. Marca menos casillas.

pkg_title_approval = Revisar aprobación

pkg_title_install = Revisar instalación

pkg_title_update = Revisar actualización

pkg_tools_from_server = El servidor proporciona la lista de herramientas.

pkg_tools_label = Herramientas

pkg_tools_other = No se sabe de dónde vienen sus herramientas.

pkg_tools_reviewed_label = Revisadas

pkg_unchecked = No se pudo comprobar { $package }.

pkg_unchecked_dependency = No se comprobó { $package } porque no se pudo comprobar uno de los paquetes que necesita.

pkg_unchecked_no_answer = «{ $service }» no respondió sobre { $package }. Vuelve a revisarlo en un momento.

pkg_unchecked_no_role = { $computer ->
    [unnamed] Ningún servicio del equipo ofrece lo que { $package } necesita.
   *[other] Ningún servicio de { $computer } ofrece lo que { $package } necesita.
}

pkg_unchecked_no_service = { $computer ->
    [unnamed] Ningún servicio del equipo puede ejecutar { $package }.
   *[other] Ningún servicio de { $computer } puede ejecutar { $package }.
}

pkg_unchecked_off = { $computer ->
    [unnamed] No se pudo comprobar { $package } porque «{ $service }» está desactivado en el equipo.
   *[other] No se pudo comprobar { $package } porque «{ $service }» está desactivado en { $computer }.
}

pkg_unchecked_on = { $computer ->
    [unnamed] No se pudo comprobar { $package } en el equipo.
   *[other] No se pudo comprobar { $package } en { $computer }.
}

pkg_unchecked_too_old = { $computer ->
    [unnamed] La versión de «{ $service }» en el equipo es demasiado antigua para comprobar { $package }. Actualiza «{ $service }» y vuelve a revisarlo.
   *[other] La versión de «{ $service }» en { $computer } es demasiado antigua para comprobar { $package }. Actualiza «{ $service }» y vuelve a revisarlo.
}

pkg_url_label = URL

pkg_usage_not_reported = Uso no indicado.

pkg_used_by = Usado por

pkg_used_by_fonsos = { $count ->
    [one] Usado por { NUMBER($count) } Fonso
    [many] Usado por { NUMBER($count) } de Fonsos
   *[other] Usado por { NUMBER($count) } Fonsos
}

pkg_used_by_nobody = Ningún Fonso

pkg_detach_auto = Automático
pkg_detach_other = Otro

pkg_uses_unlisted = { $count ->
    [one] Hay { NUMBER($count) } uso más que no aparece en la lista.
    [many] Hay { NUMBER($count) } de usos más que no aparecen en la lista.
   *[other] Hay { NUMBER($count) } usos más que no aparecen en la lista.
}

pkg_verify_incomplete = La verificación de que eres tú no se completó.

pkg_version_change = Versión { $before } → { $after }

pkg_what_changed = Qué cambió

pkg_whats_new = Novedades

pkg_writes_fact = Acciones de modificación

pkg_written_by = Escrito por { $publisher }

pkg_written_by_publisher = Escrito por su editor

pkg_wrong_contradicts = Dos partes de la revisión se contradicen.

pkg_wrong_hidden = Aquí hay caracteres que nadie puede ver.

pkg_wrong_newer = Aquí hay algo más reciente que esta versión de Alfonso.

pkg_wrong_unreadable = No se puede leer una parte de la revisión.

pkg_yes_approve = { $check_by ->
    [icon] { $computer ->
        [unnamed] Aprobar para el equipo
       *[other] Aprobar para { $computer }
    }
    [then_verify] { $computer ->
        [unnamed] Aprobar para el equipo y luego verificar que eres tú
       *[other] Aprobar para { $computer } y luego verificar que eres tú
    }
   *[other] { $computer ->
        [unnamed] Aprobar para el equipo con { WORDS($check_by, -check-method) }
       *[other] Aprobar para { $computer } con { WORDS($check_by, -check-method) }
    }
}

pkg_yes_install = { $check_by ->
    [icon] Instalar
    [then_verify] Instalar y luego verificar que eres tú
   *[other] Instalar con { WORDS($check_by, -check-method) }
}

pkg_yes_update = { $check_by ->
    [icon] Actualizar
    [then_verify] Actualizar y luego verificar que eres tú
   *[other] Actualizar con { WORDS($check_by, -check-method) }
}

pkg_you_can_close = Ya puedes cerrar esta página.
