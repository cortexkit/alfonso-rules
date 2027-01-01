module_name = { $module ->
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
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[core] { -cortexkit }
}
chat_kind = { $chat_kind ->
    [thinking] Razonamiento
    [commentary] Notas de trabajo
    [shell] Comandos
    [edits] Edición de archivos
    [reads] Lectura y búsqueda
    [workers] Agentes auxiliares
    [sent] Mensajes a otros Fonsos
    [arrivals] Lo que llega de otros
    [rides] Lo que llega con un resultado
    [housekeeping] Mantenimiento
   *[other_tools] Otras herramientas
}
chat_short_thinking = Tres líneas de cada fragmento
chat_short_commentary = Una línea
chat_short_shell = Sin su salida
chat_short_messages = Una línea de cada mensaje
chat_short_rides = Una marca en la llamada a la herramienta
chat_stretches = { $stretches ->
    [hidden] Sin mostrar
    [collapsed] Una línea por tramo
    [older] El último desplegado; una línea por tramo anterior
   *[open] Todos desplegados
}
chat_level = { $level ->
    [conversation] Conversación
    [activity] Actividad
    [work] Trabajo
   *[everything] Todo
}
chat_level_conversation = Solo los mensajes. Mientras { $agent } trabaja, una línea dice qué está haciendo.
chat_level_activity = Los mensajes y, entre ellos, una línea por cada tramo de trabajo, que se abre al pulsarla.
chat_level_work = El tramo más reciente se despliega y muestra cada llamada a una herramienta, el razonamiento y la marca de lo que saldrá del contexto. Cada tramo anterior ocupa una línea.
chat_level_work_no_drops = El tramo más reciente se despliega y muestra cada llamada a una herramienta y el razonamiento. Cada tramo anterior ocupa una línea.
chat_level_everything = Todas las llamadas a herramientas, también las de mantenimiento, con todo el razonamiento, las horas, el coste en tokens y lo recibido, todo completo.
chat_width = { $width ->
    [focused] Estrecho
    [comfortable] Cómodo
   *[wide] Ancho
}
chat_not_readable = Este chat no se puede mostrar en la aplicación.
chat_looking = Buscando este chat…
chat_unsupported = Este chat funciona en un servidor que esta aplicación no puede leer.
chat_not_kept = Este chat ya no se conserva.
chat_archived = El Fonso { $agent } está archivado.
chat_unlocking = Este chat todavía se está desbloqueando tras un reinicio. Se volverá a intentar automáticamente.
chat_not_backed_up = { $computer ->
     [here] Faltan los mensajes de este chat en este equipo. Tampoco están en la copia de seguridad.
     [unnamed] Faltan los mensajes de este chat en ese equipo. Tampoco están en la copia de seguridad.
    *[other] Faltan los mensajes de este chat en { $computer }. Tampoco están en la copia de seguridad.
}
chat_restoring = Este chat se está recuperando de la copia de seguridad.
chat_restore_folder = { $computer ->
     [here] { $path ->
            [missing] Este chat volverá cuando se elija su carpeta en este equipo.
           *[other] Este chat volverá cuando se elija su carpeta en este equipo. Carpeta anterior: { $path }.
        }
     [unnamed] { $path ->
             [missing] Este chat volverá cuando se elija su carpeta en ese equipo.
            *[other] Este chat volverá cuando se elija su carpeta en ese equipo. Carpeta anterior: { $path }.
        }
    *[other] { $path ->
             [missing] Este chat volverá cuando se elija su carpeta en { $computer }.
            *[other] Este chat volverá cuando se elija su carpeta en { $computer }. Carpeta anterior: { $path }.
        }
}
chat_restore_in_use = { $computer ->
     [here] El equipo del que salió la copia de seguridad todavía usa este chat. El chat volverá aquí unos minutos después de que { -cortexkit } se detenga allí.
     [unnamed] El equipo del que salió la copia de seguridad todavía usa este chat. El chat volverá unos minutos después de que { -cortexkit } se detenga en el equipo original.
    *[other] El equipo del que salió la copia de seguridad todavía usa este chat. El chat volverá a { $computer } unos minutos después de que { -cortexkit } se detenga en el equipo original.
}
chat_restore_retrying = { -cortexkit } todavía no ha podido recuperar este chat de la copia de seguridad. Lo sigue intentando.
chat_restore_needs_owner = { $computer ->
     [here] Este chat se puede leer aquí, pero en este equipo todavía nadie se hace cargo de su cuenta.
     [unnamed] Este chat se puede leer aquí, pero en ese equipo todavía nadie se hace cargo de su cuenta.
    *[other] Este chat se puede leer aquí, pero en { $computer } todavía nadie se hace cargo de su cuenta.
}
host_note_interrupted = Detuviste la respuesta anterior.
host_note_tool_interrupted = Detuviste la respuesta durante una llamada a una herramienta.
host_note_continued_after_interruption = La respuesta se cortó, así que se le pidió al Fonso que continuara.
host_note_continued_after_restart = El programa anfitrión del Fonso se reinició, así que se le pidió al Fonso que continuara.
host_note_continued_after_output_limit = La respuesta alcanzó su límite de longitud, así que se le pidió al Fonso que continuara.
host_note_answer_check = El Fonso aún no te había respondido, así que se le recordó que lo hiciera.
explanation_runner = su programa de agentes
explanation_plugin = su complemento de inicio de sesión
explanation_host = su programa anfitrión
explanation_provider = el proveedor del modelo
explanation_other = su { $source }
message_error_retry = El proveedor del modelo no pudo responder en ese momento ({ NUMBER($status) }). Puede que funcione si lo envías de nuevo.
message_error_refused = { $status ->
    [missing] El proveedor del modelo rechazó esta solicitud.
   *[other] El proveedor del modelo rechazó esta solicitud ({ NUMBER($status) }).
}
message_error_auth = Hay que volver a iniciar sesión con el proveedor del modelo.
message_error_length = La respuesta se detuvo al alcanzar el límite de longitud del modelo.
message_error_unknown = La respuesta falló.
reply_was_stopped = La respuesta fue detenida antes de completarse.
voice_call_title = Llamada · { $duration }
voice_call_opens = { $began ->
    [missing] Leer toda la conversación
   *[other] { $began } · Leer toda la conversación
}
voice_call_not_kept = { $began ->
    [missing] No se conservó lo que se dijo en esta llamada.
   *[other] { $began } · No se conservó lo que se dijo en esta llamada.
}
voice_call_heading = { $camera ->
    [on] { $began ->
        [missing] { $duration } · Cámara activada
       *[other] { $began } · { $duration } · Cámara activada
    }
   *[other] { $began ->
        [missing] { $duration }
       *[other] { $began } · { $duration }
    }
}
voice_call_start_missing = Falta el inicio de esta llamada. De las llamadas largas solo se conserva la última parte.
run_spending_unchecked = La respuesta se detuvo: no se pudieron comprobar tus gastos.
run_spending_paused = En pausa: se alcanzó un límite de gasto.
run_account_limit = { $time ->
    [missing] En pausa: se alcanzó el límite de uso de la cuenta.
   *[other] En pausa: se alcanzó el límite de uso de la cuenta. Próximo intento: { $time }.
}
fonso_paused = { $time ->
    [missing] En pausa
   *[other] En pausa, próximo intento: { $time }
}
run_sending_again_after = Todavía sin respuesta. Podrás enviar de nuevo a partir de esta hora: { $time }.
run_wait_approval = Esperando tu aprobación.
run_wait_answer = Esperando tu respuesta.
run_wait_person = Esperándote.
run_wait_until = En espera hasta esta hora: { $time }.
run_wait_unknown = En espera.
run_wait_summary = En espera mientras se resume el contexto del Fonso.
run_wait_context_room = Esperando a que haya sitio en el contexto del Fonso.
run_step_limit = El Fonso alcanzó su límite de pasos, así que la respuesta terminó aquí.
run_context_full = El contexto del Fonso está lleno, así que la respuesta terminó aquí.
run_runner_crash = La respuesta quedó incompleta porque se reinició el programa de agentes del Fonso.
run_interrupted = La respuesta se interrumpió antes de completarse.
run_no_account_yet = Todavía sin respuesta: ninguna cuenta pudo encargarse de este turno.
run_concurrency_full = { $time ->
    [missing] Todavía sin respuesta: la cuenta para modelos de este Fonso está ocupada con otras respuestas.
   *[other] Todavía sin respuesta: la cuenta para modelos de este Fonso está ocupada con otras respuestas. Próxima comprobación: { $time }.
}
run_no_vault = Sin respuesta: no se pudo conectar con la «{ -credential-vault }» del equipo del Fonso.
run_no_account = Sin respuesta: ninguna de las cuentas del Fonso puede encargarse de este turno.
run_out_of_credit = Sin respuesta: la cuenta del Fonso se quedó sin saldo.
run_attachment_limit = La respuesta se detuvo: un archivo adjunto supera lo que admite este modelo.
run_tls_untrusted = Sin respuesta: no se pudo verificar la conexión con el proveedor del modelo. Puede que la esté inspeccionando una red de empresa o un programa antivirus.
run_tls_expired = Sin respuesta: el certificado de la conexión con el proveedor del modelo ha caducado. Comprueba la fecha y la hora del equipo del Fonso.
run_tls_wrong_host = Sin respuesta: algo respondió en lugar del proveedor del modelo. Comprueba la red del equipo del Fonso. Por ejemplo, mira si aparece una página para iniciar sesión.
run_proxy_unreachable = Sin respuesta: el proxy del equipo del Fonso no responde. Comprueba la red de ese equipo o sus ajustes de proxy.
run_proxy_refused = Sin respuesta: el proxy del equipo del Fonso no le permite conectarse con el proveedor del modelo. Quien administra esa red puede permitirlo.
run_proxy_sign_in = Sin respuesta: el proxy del equipo del Fonso pide iniciar sesión. Añade los datos de acceso a los ajustes de proxy de ese equipo.
run_reasoning_deadline = La respuesta se detuvo: el modelo alcanzó su límite de tiempo.
run_not_checked = Sin respuesta: una parte de { -cortexkit } no pudo comprobar tu mensaje.
run_scope_ended = La respuesta se detuvo porque terminó la conexión de este chat con { -cortexkit }. Envía un mensaje para continuar.
run_output_limit = La respuesta se detuvo: el modelo alcanzó su límite de longitud tres veces seguidas.
run_tool_loop = La respuesta se detuvo: el Fonso repetía una y otra vez la misma acción con el mismo resultado.
run_provider_refused = El proveedor del modelo rechazó la solicitud.
run_temporary_failure = Un error temporal detuvo la respuesta.
run_provider_auth = El proveedor del modelo necesita que vuelvas a iniciar sesión.
run_provider_unavailable = { $time ->
    [missing] El proveedor del modelo no está disponible en este momento.
   *[other] El proveedor del modelo no estará disponible hasta esta hora: { $time }.
}
run_context_overflow = La respuesta no cabía en el contexto del Fonso.
run_compaction_failed = El Fonso no pudo hacer sitio en su contexto, así que la respuesta no llegó a empezar.
run_plain_failure = La respuesta se detuvo por un error.
wait_key_refused = El proveedor rechazó la clave de API. Revísala en «Sesiones y claves de API».
wait_sign_in = { $account ->
    [missing] Esperando a que inicies sesión con el proveedor del modelo.
   *[other] Esperando a que inicies sesión en «{ $account }».
}
wait_account = { $time ->
    [missing] Esperando a que esté disponible la cuenta del Fonso.
   *[other] Esperando a que esté disponible la cuenta del Fonso. Próxima comprobación: { $time }.
}
wait_concurrency = { $time ->
    [missing] Esperando la cuenta del Fonso, que está ocupada con otras respuestas.
   *[other] Esperando la cuenta del Fonso, que está ocupada con otras respuestas. Próxima comprobación: { $time }.
}
wait_retry = { $time ->
    [missing] Esperando para intentarlo de nuevo.
   *[other] Esperando para intentarlo de nuevo. Próximo intento: { $time }.
}
wait_restart = Esperando a que se reinicie el programa de agentes del Fonso.
wait_account_search = Esperando una de las cuentas del Fonso…
wait_network = El equipo del Fonso no tiene internet en este momento. La respuesta continuará por sí sola.
wait_vault = No se puede conectar con la «{ -credential-vault }» del equipo del Fonso en este momento. La respuesta continuará por sí sola.
wait_compaction = Haciendo sitio en el contexto del Fonso…
wait_context_room = Esperando a que haya sitio en el contexto del Fonso…
wait_automatic = { $time ->
    [missing] El Fonso está en espera y continuará por sí solo.
   *[other] El Fonso está en espera y continuará por sí solo a esta hora: { $time }.
}
run_sending_again = Puede que funcione si lo envías de nuevo.
run_gives_up = Dejará de intentarlo a esta hora: { $time }.
computer_this_start = Este equipo
computer_other_start = El otro equipo
computer_this_within = este equipo
computer_other_within = el otro equipo
model_list_withdrawn = { -cortexkit } ya no confía en su lista de modelos de IA.
model_list_waiting = { $computer } no puede comprobar la lista de modelos de IA en este momento.
model_list_not_sent = { $computer } no pudo comprobar la lista de modelos de IA.
model_list_changed_before_send = La lista de modelos de IA cambió, por eso no se envió este mensaje.
model_list_run_stopped = La respuesta se detuvo: { -cortexkit } ya no confía en su lista de modelos de IA.
model_list_run_unchecked = La respuesta se detuvo. { $computer } no pudo comprobar la lista de modelos de IA.
model_list_run_replaced = La respuesta se detuvo porque cambió la lista de modelos de IA. Envía un mensaje para continuar.
choose_model = Elegir un modelo…
model_gone_sign_in_fonso = { $model_gone_form ->
    [part] no queda ninguna clave de API ni sesión para el modelo de este Fonso
    [no_answer] Sin respuesta: no queda ninguna clave de API ni sesión para el modelo de este Fonso.
   *[sentence] No queda ninguna clave de API ni sesión para el modelo de este Fonso.
}
model_gone_unknown_fonso = { $model_gone_form ->
    [part] el modelo de este Fonso ya no está disponible
    [no_answer] Sin respuesta: el modelo de este Fonso ya no está disponible.
   *[sentence] El modelo de este Fonso ya no está disponible.
}
model_gone_sign_in_session = { $model_gone_form ->
    [part] no queda ninguna clave de API ni sesión para el modelo de este chat
    [no_answer] Sin respuesta: no queda ninguna clave de API ni sesión para el modelo de este chat.
   *[sentence] No queda ninguna clave de API ni sesión para el modelo de este chat.
}
model_gone_unknown_session = { $model_gone_form ->
    [part] el modelo de este chat ya no está disponible
    [no_answer] Sin respuesta: el modelo de este chat ya no está disponible.
   *[sentence] El modelo de este chat ya no está disponible.
}
model_gone_sign_in_provider = { $model_gone_form ->
    [part] { $computer ->
        [missing] no queda ninguna clave de API ni sesión de { $provider }
       *[other] en { $computer } no queda ninguna clave de API ni sesión de { $provider }
    }
    [no_answer] { $computer ->
        [missing] Sin respuesta: no queda ninguna clave de API ni sesión de { $provider }.
       *[other] Sin respuesta: en { $computer } no queda ninguna clave de API ni sesión de { $provider }.
    }
   *[sentence] { $computer ->
        [missing] No queda ninguna clave de API ni sesión de { $provider }.
       *[other] En { $computer } no queda ninguna clave de API ni sesión de { $provider }.
    }
}
model_gone_unknown_model = { $model_gone_form ->
    [part] { $computer ->
        [missing] { $model } ya no está disponible
       *[other] { $model } ya no está disponible en { $computer }
    }
    [no_answer] { $computer ->
        [missing] Sin respuesta: { $model } ya no está disponible.
       *[other] Sin respuesta: { $model } ya no está disponible en { $computer }.
    }
   *[sentence] { $computer ->
        [missing] { $model } ya no está disponible.
       *[other] { $model } ya no está disponible en { $computer }.
    }
}
spend_agent_daily_reached = En pausa: el Fonso alcanzó su límite de gasto diario de { $limit }.
spend_agent_daily_short = En pausa: el siguiente paso del Fonso podría costar más de lo que queda de su límite de gasto diario de { $limit }.
spend_agent_monthly_reached = En pausa: el Fonso alcanzó su límite de gasto mensual de { $limit }.
spend_agent_monthly_short = En pausa: el siguiente paso del Fonso podría costar más de lo que queda de su límite de gasto mensual de { $limit }.
spend_project_daily_reached = En pausa: el proyecto alcanzó su límite de gasto diario de { $limit }.
spend_project_daily_short = En pausa: el siguiente paso podría costar más de lo que queda del límite de gasto diario de { $limit } del proyecto.
spend_project_monthly_reached = En pausa: el proyecto alcanzó su límite de gasto mensual de { $limit }.
spend_project_monthly_short = En pausa: el siguiente paso podría costar más de lo que queda del límite de gasto mensual de { $limit } del proyecto.
spend_sign_in_daily_reached = En pausa: la sesión del Fonso alcanzó su límite de gasto diario de { $limit }.
spend_sign_in_daily_short = En pausa: el siguiente paso podría costar más de lo que queda del límite de gasto diario de { $limit } de la sesión del Fonso.
spend_sign_in_monthly_reached = En pausa: la sesión del Fonso alcanzó su límite de gasto mensual de { $limit }.
spend_sign_in_monthly_short = En pausa: el siguiente paso podría costar más de lo que queda del límite de gasto mensual de { $limit } de la sesión del Fonso.
spend_named_sign_in_daily_reached = En pausa: la sesión «{ $name }» alcanzó su límite de gasto diario de { $limit }.
spend_named_sign_in_daily_short = En pausa: el siguiente paso podría costar más de lo que queda del límite de gasto diario de { $limit } de la sesión «{ $name }».
spend_named_sign_in_monthly_reached = En pausa: la sesión «{ $name }» alcanzó su límite de gasto mensual de { $limit }.
spend_named_sign_in_monthly_short = En pausa: el siguiente paso podría costar más de lo que queda del límite de gasto mensual de { $limit } de la sesión «{ $name }».
spend_overall_daily_reached = En pausa: se alcanzó tu límite de gasto diario de { $limit }.
spend_overall_daily_short = En pausa: el siguiente paso podría costar más de lo que queda de tu límite de gasto diario de { $limit }.
spend_overall_monthly_reached = En pausa: se alcanzó tu límite de gasto mensual de { $limit }.
spend_overall_monthly_short = En pausa: el siguiente paso podría costar más de lo que queda de tu límite de gasto mensual de { $limit }.
spend_counted_today = { $held ->
    [no] Contabilizado hoy: { $total }.
    [unreported] Gastado o reservado hoy: { $total }.
   *[tiny] Contabilizado hoy: { $total }. Incluye una reserva de menos de 0,01 $.
}
spend_counted_month = { $held ->
    [no] Contabilizado este mes: { $total }.
    [unreported] Gastado o reservado este mes: { $total }.
   *[tiny] Contabilizado este mes: { $total }. Incluye una reserva de menos de 0,01 $.
}
spend_counted_today_reserved = Contabilizado hoy: { $total }. Incluye una reserva de { $reserved }.
spend_counted_month_reserved = Contabilizado este mes: { $total }. Incluye una reserva de { $reserved }.
spend_reset_today = El límite ya se restableció: { $clock }.
spend_reset_past = El límite ya se restableció: { $reset_day }, { $clock }.
spend_reset_soon = El límite se restablece en menos de un minuto.
spend_reset_minutes = El límite se restablece dentro de { NUMBER($minutes) } min.
spend_reset_hours = { $minutes ->
    [0] El límite se restablece dentro de { NUMBER($hours) } h ({ $clock }).
   *[other] El límite se restablece dentro de { NUMBER($hours) } h { NUMBER($minutes) } min ({ $clock }).
}
spend_reset_days = { $days ->
    [one] El límite se restablece dentro de { $days } día ({ $reset_day }, { $clock }).
    [many] El límite se restablece dentro de { $days } de días ({ $reset_day }, { $clock }).
   *[other] El límite se restablece dentro de { $days } días ({ $reset_day }, { $clock }).
}
spend_resume_room = Se reanudará cuando haya margen en el límite.
spend_resume_card = Se reanudará cuando des tu aprobación en la tarjeta o cuando haya margen en el límite.
spend_pause_offline = { $card ->
    [shown] En pausa: { -cortexkit } no puede ver lo que han gastado tus otros equipos. Elegiste detener el trabajo que tiene coste hasta que vuelvan a estar conectados. Entonces continuará por sí solo, o cuando des tu aprobación en la tarjeta.
   *[other] En pausa: { -cortexkit } no puede ver lo que han gastado tus otros equipos. Elegiste detener el trabajo que tiene coste hasta que vuelvan a estar conectados. Entonces continuará por sí solo.
}
spend_pause_unknown = { $card ->
    [shown] En pausa: un límite de gasto no permite seguir por ahora. Continuará por sí solo, o cuando des tu aprobación en la tarjeta.
   *[other] En pausa: un límite de gasto no permite seguir por ahora. Continuará por sí solo.
}
spend_worker = En pausa: límite de gasto
spend_voice_limit = No se convirtió en texto: se alcanzó un límite de gasto.
spend_voice_card = No se convirtió en texto: se alcanzó un límite de gasto. Da tu aprobación en la tarjeta y vuelve a intentarlo.
spend_voice_offline = No se convirtió en texto: en este momento no se puede comprobar lo que han gastado tus otros equipos.
spend_voice_unknown = No se convirtió en texto: un límite de gasto lo impide por ahora.
spend_voice_declined = No se convirtió en texto: no autorizaste el gasto.
spend_voice_key = No se convirtió en texto: la clave de API con la que se pagaría ha alcanzado su límite de gasto.
spend_dictation_limit = El dictado se detuvo: se alcanzó un límite de gasto.
spend_dictation_offline = El dictado se detuvo: en este momento no se puede comprobar lo que han gastado tus otros equipos.
spend_dictation_unknown = El dictado se detuvo: un límite de gasto lo impide por ahora.
spend_dictation_declined = El dictado se detuvo: no autorizaste el gasto.
spend_send_changed = La comprobación del gasto era para otra clave de API u otro coste. Envía el mensaje de nuevo para comprobar el coste actual.
spend_send_declined = No autorizaste el gasto de este mensaje, así que no se envió.
spend_send_limit = No se envió: se alcanzó un límite de gasto.
spend_send_offline = No se envió: en este momento no se puede comprobar lo que han gastado tus otros equipos.
spend_run_changed = Sin respuesta: la comprobación del gasto era para otra clave de API u otro coste. Envía un mensaje nuevo para comprobar el coste actual.
spend_run_declined = No autorizaste el gasto del siguiente paso, así que la respuesta se detuvo aquí.
spend_run_limit = La respuesta se detuvo: se alcanzó un límite de gasto.
spend_run_offline = La respuesta se detuvo: en este momento no se puede comprobar lo que han gastado tus otros equipos.
account_limit = { $window ->
    [five_hour] Sin respuesta: la cuenta del Fonso ha alcanzado su límite de 5 horas.
    [seven_day] Sin respuesta: la cuenta del Fonso ha alcanzado su límite semanal.
    [monthly] Sin respuesta: la cuenta del Fonso ha alcanzado su límite mensual.
    [credit] Sin respuesta: la cuenta del Fonso se quedó sin saldo.
   *[other] Sin respuesta: la cuenta del Fonso ha alcanzado su límite de uso.
}
pool_reset_today = El próximo restablecimiento del límite de una cuenta fue a las { $clock }.
pool_reset_past = El próximo restablecimiento del límite de una cuenta fue el { $reset_day } a las { $clock }.
pool_reset_soon = Próximo restablecimiento del límite de una cuenta en menos de un minuto.
pool_reset_minutes = Próximo restablecimiento del límite de una cuenta en { NUMBER($minutes) } min.
pool_reset_hours = { $minutes ->
    [0] Próximo restablecimiento del límite de una cuenta en { NUMBER($hours) } h, a las { $clock }.
   *[other] Próximo restablecimiento del límite de una cuenta en { NUMBER($hours) } h { NUMBER($minutes) } min, a las { $clock }.
}
pool_reset_days = { $days ->
    [one] Próximo restablecimiento del límite de una cuenta en { $days } día, el { $reset_day } a las { $clock }.
   *[other] Próximo restablecimiento del límite de una cuenta en { $days } días, el { $reset_day } a las { $clock }.
}

account_reset_today = Ya se restableció: { $clock }.
account_reset_past = Ya se restableció: { $reset_day }, { $clock }.
account_reset_soon = Se restablece en menos de un minuto.
account_reset_minutes = Se restablece dentro de { NUMBER($minutes) } min.
account_reset_hours = { $minutes ->
    [0] Se restablece dentro de { NUMBER($hours) } h ({ $clock }).
   *[other] Se restablece dentro de { NUMBER($hours) } h { NUMBER($minutes) } min ({ $clock }).
}
account_reset_days = { $days ->
    [one] Se restablece dentro de { $days } día ({ $reset_day }, { $clock }).
    [many] Se restablece dentro de { $days } de días ({ $reset_day }, { $clock }).
   *[other] Se restablece dentro de { $days } días ({ $reset_day }, { $clock }).
}
retry_now = Se está intentando de nuevo…
retry_after = { $attempt ->
    [missing] Se intentará de nuevo dentro de { $span }.
   *[other] Se intentará de nuevo dentro de { $span }. Intento { NUMBER($attempt) }.
}
spend_check_unsent = No se pudieron comprobar tus gastos, así que esto no se envió.
spend_check_wait = { $time ->
    [missing] En espera: tus gastos no se pueden comprobar en este momento.
   *[other] En espera: tus gastos no se pueden comprobar en este momento. Dejará de intentarlo a esta hora: { $time }.
}
spending_unsettled_wait = En espera: todavía se están sumando los gastos anteriores.
spend_check_attention = Puede que haya que revisar «{ -spending-tracker }». Si se desactiva, se trabaja sin límites de gasto hasta que se vuelva a activar.
send_folder_gone = { $path ->
    [missing] La carpeta de este chat ya no está. Vuelve a ponerla en su sitio y envía el mensaje de nuevo.
   *[other] Ya no está la carpeta en la que trabaja este chat: { $path }. Vuelve a ponerla en su sitio y envía el mensaje de nuevo.
}
send_waits_for_wake = En espera hasta que { $agent } despierte.
send_waits_for_runner = El programa de agentes se está reiniciando. Tu mensaje se procesará cuando el programa esté listo.
send_waits_for_vault = No se puede conectar con la «{ -credential-vault }» del equipo del Fonso en este momento. Tu mensaje se procesará cuando la bóveda vuelva a estar disponible.
send_hold_line = { $until ->
    [vault] Esperando la «{ -credential-vault }»
    [restore] Esperando a que se restaure el chat
   *[other] Esperando la respuesta anterior
}
send_hold_vault = { $computer ->
     [here] Está bloqueada o todavía se está iniciando en el equipo del Fonso. Tu mensaje se enviará automáticamente cuando la bóveda esté lista.
     [unnamed] La «{ -credential-vault }» de ese equipo está bloqueada o todavía se está iniciando. Tu mensaje se enviará cuando la bóveda esté lista.
    *[other] La «{ -credential-vault }» de { $computer } está bloqueada o todavía se está iniciando. Tu mensaje se enviará cuando la bóveda esté lista.
}
send_hold_auth = { $hold_form ->
    [part] la última respuesta de este Fonso está en pausa hasta que su sesión o su clave de API vuelva a funcionar
   *[sentence] { $fonso ->
             [missing] La última respuesta de este Fonso está en pausa hasta que su sesión o su clave de API vuelva a funcionar.
            *[other] La última respuesta de { $fonso } está en pausa hasta que su sesión o su clave de API vuelva a funcionar.
        }
}
send_hold_account = { $hold_form ->
    [part] la última respuesta de este Fonso está en pausa hasta que una cuenta para modelos tenga margen
   *[sentence] { $fonso ->
             [missing] La última respuesta de este Fonso está en pausa hasta que una cuenta para modelos tenga margen.
            *[other] La última respuesta de { $fonso } está en pausa hasta que una cuenta para modelos tenga margen.
        }
}
send_hold_spending = { $hold_form ->
    [part] un límite de gasto mantiene en pausa la última respuesta de este Fonso
   *[sentence] { $fonso ->
             [missing] Un límite de gasto mantiene en pausa la última respuesta de este Fonso.
            *[other] Un límite de gasto mantiene en pausa la última respuesta de { $fonso }.
        }
}
send_hold_spend_check = { $hold_form ->
    [part] la última respuesta de este Fonso está en espera hasta que se puedan comprobar tus gastos
   *[sentence] La última respuesta de este Fonso está en espera hasta que se puedan comprobar tus gastos.
}
send_hold_spending_unsettled = { $hold_form ->
    [part] la última respuesta de este Fonso está en espera hasta que se sumen los gastos anteriores
   *[sentence] La última respuesta de este Fonso está en espera hasta que se sumen los gastos anteriores.
}
send_hold_tool = { $hold_form ->
    [part] la última respuesta de este Fonso está en espera de una aprobación
   *[sentence] { $fonso ->
             [missing] La última respuesta de este Fonso está en espera de una aprobación.
            *[other] La última respuesta de { $fonso } está en espera de una aprobación.
        }
}
send_hold_restart = { $hold_form ->
    [part] la última respuesta de este Fonso continuará después de un reinicio
   *[sentence] { $fonso ->
             [missing] La última respuesta de este Fonso continuará después de un reinicio.
            *[other] La última respuesta de { $fonso } continuará después de un reinicio.
        }
}
send_hold_unknown = { $hold_form ->
    [part] la última respuesta de este Fonso está en pausa
   *[sentence] { $fonso ->
             [missing] La última respuesta de este Fonso está en pausa.
            *[other] La última respuesta de { $fonso } está en pausa.
        }
}
read_refused_permission = { $item ->
    [missing] Este equipo no permitió que esta aplicación leyera este chat.
   *[other] Este equipo no permitió que esta aplicación leyera { $item }.
}
read_refused_unsupported = { $item ->
    [missing] En este equipo, «{ $service }» todavía no ofrece este chat.
   *[other] En este equipo, «{ $service }» todavía no ofrece { $item }.
}
read_refused_gone = { $item ->
    [missing] «{ $service }» ya no tiene este chat.
   *[other] «{ $service }» ya no tiene { $item }.
}
read_refused_busy = El servicio «{ $service }» está ocupado en este momento. La aplicación volverá a intentarlo.
read_refused_other = { $item ->
    [missing] No se pudo obtener este chat de «{ $service }».
   *[other] No se pudo obtener { $item } de «{ $service }».
}
ask_recipient_asked = { $recipient ->
    [missing] Preguntó a otro Fonso
   *[other] Preguntó a { $recipient }
}
ask_recipient_waits = { $recipient ->
    [missing] En espera de su respuesta
   *[other] En espera de la respuesta de { $recipient }
}
ask_recipient_answered = { $recipient ->
    [missing] { $option ->
        [missing] El otro Fonso respondió
       *[other] El otro Fonso respondió · { $option }
    }
   *[other] { $option ->
        [missing] { $recipient } respondió
       *[other] { $recipient } respondió · { $option }
    }
}
ask_person_answered = { $option ->
    [missing] Respondiste
   *[other] Respondiste · { $option }
}
ask_not_yours = { $recipient ->
    [missing] { $asker } preguntó a otro Fonso, no a ti. La respuesta la da ese Fonso.
   *[other] { $asker } preguntó a { $recipient }, no a ti. La respuesta la da { $recipient }.
}
ask_checking = Comprobando…
ask_not_filed = Esta pregunta no se registró.
ask_open = Esperando tu respuesta
ask_pruned = Cerrada
ask_dismissed = Descartada
ask_cancelled = Cancelada
ask_form_default = Sin respuesta · continuó con las respuestas recomendadas
ask_question_default = { $option ->
    [missing] Sin respuesta · continuó
   *[other] Sin respuesta · continuó con { $option }
}
context_unreadable = una respuesta de «{ -context-and-memory-manager }» que esta aplicación no puede leer: { $error }
step_no_reply_saved = No se guardó ninguna respuesta
step_no_reply_saved_detail = El programa anfitrión no guardó ninguna respuesta para este paso, así que el programa de agentes escribió esta entrada vacía.
step_written_by_runner = Escrito por el programa de agentes
step_written_by_runner_detail = El programa de agentes escribió esta entrada vacía. Su motivo: { $code }.
step_failed_no_reply = Falló, sin respuesta
step_error_retry = Falló: el proveedor del modelo no pudo responder en ese momento ({ NUMBER($status) }). Puede que funcione si lo envías de nuevo.
step_error_refused = { $status ->
    [missing] Falló: el proveedor del modelo rechazó esta solicitud.
   *[other] Falló: el proveedor del modelo rechazó esta solicitud ({ NUMBER($status) }).
}
step_error_auth = Falló: hay que volver a iniciar sesión con el proveedor del modelo.
step_error_stopped = Falló: la respuesta fue detenida antes de completarse.
step_error_length = Falló: la respuesta se detuvo al alcanzar el límite de longitud del modelo.
step_error_unknown = Falló. No se conoce el motivo.
full_call_unreadable = No se pudo leer la llamada completa a la herramienta.
full_call_missing = El programa anfitrión no devolvió la llamada completa a la herramienta.
full_message_missing = El programa anfitrión no devolvió este mensaje.
decimal_with_point = Escríbelo con punto: { $number }
file_text = Archivo de texto
file_markdown = Archivo Markdown
file_pdf = PDF
file_image = Imagen
file_unknown = Archivo
spoken_on = { $action }: { $target }
spoken_about = { $action }: { $target }
open_conversation = { $peer ->
    [missing] Abrir la conversación
   *[other] Abrir la conversación con { $peer }
}
open_room = { $room ->
    [missing] Abrir la sala en el mensaje { NUMBER($sequence) }
   *[other] Abrir #{ $room } en el mensaje { NUMBER($sequence) }
}
open_worker = Abrir la ventana del agente auxiliar
open_command_report = Leer el informe del comando
open_ask = Abrir la pregunta
open_approval = Abrir la solicitud de aprobación
open_notice = Leer el aviso
model_fallback_label = Respondió { $answering } en lugar de { $requested }
model_fallback_unspecified = Respondió { $answering } en lugar de { $requested }.
model_fallback_this = { $cyber ->
    [reported] { $answering } respondió después de que { $requested } rechazara esta solicitud por motivos de ciberseguridad.
   *[other] { $answering } respondió después de que { $requested } rechazara esta solicitud.
}
model_fallback_earlier = { $cyber ->
    [reported] { $answering } respondió después de que { $requested } rechazara una solicitud anterior por motivos de ciberseguridad.
   *[other] { $answering } respondió después de que { $requested } rechazara una solicitud anterior.
}
