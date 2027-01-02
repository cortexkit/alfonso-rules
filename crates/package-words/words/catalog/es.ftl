quoted = «{ $text }»

beside = { $left } · { $right }

comma = { $left }, { $right }

cat_a_fonso = Un Fonso

cat_a_fonso_inside = un Fonso

cat_a_package = Un paquete

cat_a_project = Un proyecto

cat_action_tools = Herramientas de acción

cat_another_service = otro servicio

cat_came_by_itself = Actualización automática: { DAY($date) }

cat_can_label = Lo que puede hacer

cat_certified = Versión oficial verificada

cat_changes_label = Cambios

cat_check_incomplete = La última búsqueda de actualizaciones no revisó todos los paquetes.

cat_check_invalid = No se pudo verificar la lista de actualizaciones de un servidor de paquetes.

cat_check_no_registry = Un editor no tiene configurado ningún servidor de paquetes.

cat_check_other = No se pudieron leer los datos de un servidor de paquetes.

cat_check_toomany = Un servidor de paquetes tiene más versiones de las que el equipo puede revisar.

cat_check_unreachable = No se pudo conectar con un servidor de paquetes.

cat_checking = Comprobando…

cat_checksum = Suma de comprobación

cat_chosen_unknown = No se sabe qué versión está seleccionada

cat_computer_by_key = Equipo · Clave { $key }

cat_computer_not_yet = { $computer ->
    [unnamed] El equipo todavía no ha respondido.
   *[other] { $computer } todavía no ha respondido.
}

cat_computer_partial = Faltan resultados de algunos equipos.

cat_computer_refused = { $computer ->
    [unnamed] El equipo no comunica a { WORDS($device, -this-device) } qué hay instalado.
   *[other] { $computer } no comunica a { WORDS($device, -this-device) } qué hay instalado.
}

cat_computer_silent = { $computer ->
    [unnamed] El equipo no responde.
   *[other] { $computer } no responde.
}

cat_computer_silent_at = { $computer ->
    [unnamed] El equipo no responde. Se muestra la última lectura: { $time }.
   *[other] { $computer } no responde. Se muestra la última lectura: { $time }.
}

cat_computer_stale = Se muestran resultados anteriores de algunos equipos.

cat_earlier_results = Se muestran resultados anteriores de los equipos.

cat_filter_abilities = Capacidades

cat_filter_all = Todo

cat_filter_flows = Automatizaciones

cat_filter_memory_packs = Paquetes de memoria

cat_filter_personas = Personas

cat_filter_plugins = Complementos

cat_filter_skills = Habilidades

cat_here_label = Aquí

cat_how_by_itself = Se puede actualizar automáticamente

cat_kind_ability = Capacidad

cat_kind_flow = Automatización

cat_kind_memory_pack = Paquete de memoria

cat_kind_package = Paquete

cat_kind_persona = Persona

cat_kind_plugin = Complemento

cat_kind_skill = Habilidad

cat_label_publisher = Editor

cat_latest_version = Última versión

cat_no_button_no_answer = Ningún equipo responde en este momento.

cat_no_button_no_computer = Añade un equipo para instalar paquetes.

cat_no_button_not_listed = Este paquete ya no está en el catálogo.

cat_no_button_not_phone = Para instalar desde { WORDS($device, -this-device) }, actualiza CortexKit en tu equipo.

cat_no_button_not_understood = Actualiza Alfonso para instalar esto aquí.

cat_no_button_old = Este paquete se podrá instalar cuando se vuelva a leer el catálogo.

cat_no_button_unclear = La respuesta del equipo está incompleta, así que ahora no se puede instalar nada desde aquí.

cat_no_match = Nada del catálogo coincide con «{ $query }».

cat_not_found = No hay ningún «{ $name }» en el catálogo.

cat_no_packages = No hay paquetes que mostrar.

cat_not_in_use = Instalado · Sin usar

cat_not_installed = Sin instalar

cat_not_selected = Sin seleccionar

cat_on_computers = En tus equipos

cat_only_dependency = Solo está aquí porque otros paquetes lo necesitan

cat_package_unavailable = Los detalles del paquete no están disponibles.

cat_personal_on = { $computer ->
    [unnamed] Uso personal en el equipo
   *[other] Uso personal en { $computer }
}

cat_personal_unknown = Uso personal en un equipo

cat_platform_other = Otro

cat_public_partial = Los resultados del catálogo son parciales.

cat_public_reading = Leyendo el catálogo…

cat_public_stale = No se pudo actualizar el catálogo. Se muestran resultados anteriores.

cat_public_unreachable = Ahora no se puede conectar con el catálogo.

cat_publisher_warning = No es de CortexKit. { $publisher } publicó este paquete y escribió su descripción. CortexKit no lo ha revisado.

cat_read_tools = Herramientas de lectura

cat_reads_label = Acciones de lectura

cat_reason_access = El acceso nuevo necesita tu aprobación

cat_reason_choices = Hay que elegir opciones

cat_reason_connection = Necesita una conexión nueva

cat_reason_incomplete = Revisión incompleta

cat_reason_major = Cambio de versión mayor

cat_reason_person = Alguien tiene que decidir

cat_reason_publisher = Hay que aprobar al editor

cat_reason_removes = Quita un paquete

cat_reason_too_new = Actualización automática posible después de: { $time }

cat_reason_tried = Ya se intentó

cat_removal_pending = Retirada pendiente

cat_remove_ability = Abre Alfonso en un equipo para quitar esta capacidad.

cat_remove_on_computer = Abre Alfonso en un equipo para quitarlo.

cat_remove_persona = Abre Alfonso en un equipo y asigna otra persona a { $people } antes de quitar esta.

cat_repository = Repositorio

cat_review_install = Revisar instalación…

cat_review_on = { $computer ->
    [unnamed] Revisar en el equipo…
   *[other] Revisar en { $computer }…
}

cat_review_update = Revisar actualización…

cat_role = Función

cat_role_base = Memoria base

cat_role_fonsos = Para Fonsos

cat_role_other = Esta aplicación no reconoce su función.

cat_role_project = Para proyectos

cat_row_changes = Modificación: { NUMBER($count) }

cat_row_reads = Lectura: { NUMBER($count) }

cat_search = Buscar en el catálogo

cat_section_find = Buscar un complemento

cat_section_in_use = En uso

cat_selected = Seleccionado

cat_selected_versions = Selección: { $version }

cat_selection_unknown = Selección no indicada

cat_show_all = Mostrar todos ({ NUMBER($count) })

cat_state_needs_approval = Necesita aprobación

cat_state_not_available = No disponible

cat_state_not_ready = Todavía no está listo

cat_state_offline = Sin conexión

cat_state_ready = Listo para usar

cat_state_unknown = Estado desconocido

cat_switch_access = Las actualizaciones de CortexKit pueden ampliar el acceso. Las de otros editores necesitan aprobación previa en ese equipo y no pueden ampliarlo.

cat_switch_checking = Comprobando el ajuste…

cat_switch_elsewhere = Sin cambios. Otro dispositivo modificó antes este ajuste.

cat_switch_not_changed = Sin cambios.

cat_switch_not_ready = No se modificó. Los equipos todavía no están conectados entre sí. Inténtalo de nuevo en un momento.

cat_switch_not_verified = Sin cambios. La verificación de que eres tú no se completó.

cat_switch_scope = En todos los equipos. Las actualizaciones se pueden instalar 24 horas después de publicarse.

cat_switch_title = Actualizaciones automáticas de paquetes

cat_switch_unavailable = Ajuste no disponible

cat_switch_unconfirmed = No se pudo confirmar el cambio.

cat_there_at = Se muestra la última lectura: { $time }

cat_title = Catálogo

cat_tools_from_server = Las herramientas vienen de su servidor

cat_tools_later = Las acciones se mostrarán cuando conectes el servicio.

cat_topic_ai_models = Modelos de IA

cat_topic_browser = Navegador y escritorio

cat_topic_calendar = Calendario

cat_topic_code = Código

cat_topic_communication = Mensajes y correo

cat_topic_data = Datos

cat_topic_design = Diseño

cat_topic_documents = Documentos y archivos

cat_topic_finance = Dinero

cat_topic_infrastructure = Servidores y nube

cat_topic_lifestyle = Vida diaria

cat_topic_media = Fotos, vídeo y música

cat_topic_meetings = Reuniones

cat_topic_observability = Supervisión

cat_topic_other = Otros

cat_topic_sales = Ventas y marketing

cat_topic_search = Búsqueda e investigación

cat_topic_tasks = Tareas y proyectos

cat_trouble_chosen = Mientras tanto, cambió la versión seleccionada en ese equipo. El próximo intento será con la nueva versión.

cat_trouble_other = Este paquete todavía no está listo en ese equipo. El equipo volverá a intentarlo automáticamente.

cat_trouble_other_package = El paquete { $package } todavía no está listo en ese equipo. El equipo volverá a intentarlo automáticamente.

cat_trouble_publisher = Todavía no se ha aprobado al editor en ese equipo.

cat_trouble_refused = «{ $service }» no aceptó este paquete. Se volverá a intentar automáticamente.

cat_trouble_refused_package = «{ $service }» no aceptó el paquete { $package }. El equipo volverá a intentarlo automáticamente.

cat_trouble_refused_unknown = Un servicio no aceptó este paquete. Se volverá a intentar automáticamente.

cat_trouble_refused_unknown_package = Un servicio no aceptó el paquete { $package }. El equipo volverá a intentarlo automáticamente.

cat_trouble_registry = El servidor de paquetes no respondió a tiempo. Se volverá a intentar automáticamente.

cat_trouble_silent = «{ $service }» no respondió sobre este paquete. Se volverá a intentar automáticamente.

cat_trouble_silent_package = «{ $service }» no respondió sobre el paquete { $package }. El equipo volverá a intentarlo automáticamente.

cat_trouble_silent_unknown = Un servicio no respondió sobre este paquete. Se volverá a intentar automáticamente.

cat_trouble_silent_unknown_package = Un servicio no respondió sobre el paquete { $package }. El equipo volverá a intentarlo automáticamente.

cat_trouble_unclear = «{ $service }» dio una respuesta que no se pudo usar. Se volverá a intentar automáticamente.

cat_trouble_unclear_package = La respuesta de «{ $service }» sobre el paquete { $package } no se pudo usar. El equipo volverá a intentarlo automáticamente.

cat_trouble_unclear_unknown = Un servicio dio una respuesta que no se pudo usar. Se volverá a intentar automáticamente.

cat_trouble_unclear_unknown_package = La respuesta de un servicio sobre el paquete { $package } no se pudo usar. El equipo volverá a intentarlo automáticamente.

cat_turn_on_for = Activar para un Fonso…

cat_turn_on_title = Activar para un Fonso

cat_update_available = Actualización disponible

cat_update_unknown = No se sabe si hay una versión más reciente

cat_update_version = Actualización disponible · { $version }

cat_use_unknown = No se sabe quién lo usa

cat_used_at_least = Usado al menos por { $fonso }

cat_used_at_least_fonsos = { $count ->
    [one] Usado al menos por { NUMBER($count) } Fonso
    [many] Usado al menos por { NUMBER($count) } de Fonsos
   *[other] Usado al menos por { NUMBER($count) } Fonsos
}

cat_used_at_least_fonsos_and_projects = { $projects ->
    [one] Usado al menos por { NUMBER($fonsos) } Fonsos y { NUMBER($projects) } proyecto
    [many] Usado al menos por { NUMBER($fonsos) } Fonsos y { NUMBER($projects) } de proyectos
   *[other] Usado al menos por { NUMBER($fonsos) } Fonsos y { NUMBER($projects) } proyectos
}

cat_used_at_least_name_and_projects = { $count ->
    [one] Usado al menos por { $fonso } y { NUMBER($count) } proyecto
    [many] Usado al menos por { $fonso } y { NUMBER($count) } de proyectos
   *[other] Usado al menos por { $fonso } y { NUMBER($count) } proyectos
}

cat_used_at_least_one_fonso_and_projects = { $count ->
    [one] Usado al menos por 1 Fonso y { NUMBER($count) } proyecto
    [many] Usado al menos por 1 Fonso y { NUMBER($count) } de proyectos
   *[other] Usado al menos por 1 Fonso y { NUMBER($count) } proyectos
}

cat_used_at_least_projects = { $count ->
    [one] Usado al menos por { NUMBER($count) } proyecto
    [many] Usado al menos por { NUMBER($count) } de proyectos
   *[other] Usado al menos por { NUMBER($count) } proyectos
}

cat_used_by = Usado por { $fonso }

cat_used_by_fonsos = { $count ->
    [one] Usado por { NUMBER($count) } Fonso
    [many] Usado por { NUMBER($count) } de Fonsos
   *[other] Usado por { NUMBER($count) } Fonsos
}

cat_used_by_fonsos_and_projects = { $projects ->
    [one] Usado por { NUMBER($fonsos) } Fonsos y { NUMBER($projects) } proyecto
    [many] Usado por { NUMBER($fonsos) } Fonsos y { NUMBER($projects) } de proyectos
   *[other] Usado por { NUMBER($fonsos) } Fonsos y { NUMBER($projects) } proyectos
}

cat_used_by_name_and_projects = { $count ->
    [one] Usado por { $fonso } y { NUMBER($count) } proyecto
    [many] Usado por { $fonso } y { NUMBER($count) } de proyectos
   *[other] Usado por { $fonso } y { NUMBER($count) } proyectos
}

cat_used_by_one_fonso_and_projects = { $count ->
    [one] Usado por 1 Fonso y { NUMBER($count) } proyecto
    [many] Usado por 1 Fonso y { NUMBER($count) } de proyectos
   *[other] Usado por 1 Fonso y { NUMBER($count) } proyectos
}

cat_used_by_projects = { $count ->
    [one] Usado por { NUMBER($count) } proyecto
    [many] Usado por { NUMBER($count) } de proyectos
   *[other] Usado por { NUMBER($count) } proyectos
}

cat_version_label = Versión { $version }

cat_version_published = { $version }, publicada: { DAY($date) }

cat_waiting_for_services = En espera de: { $services }

cat_works_on = Funciona en
