account_check_pending = «{ -ai-model-routing }» aún no ha terminado de comprobar tus cuentas.
    .help = { $delay ->
        [missing] Vuelve a intentarlo en un momento.
       *[other] Vuelve a intentarlo dentro de { $delay }.
    }
account_choice_changed = La elección de cuenta para este chat ya no es válida.
    .help = El programa que hizo la solicitud tiene que volver a elegir una cuenta.
account_lists_differ = Ninguna cuenta está permitida a la vez en los ajustes de «{ -ai-model-routing }» y para el programa que se encarga de esto.
    .help = Permite la misma cuenta en los dos sitios.
account_paused = La cuenta prevista para esto está en pausa durante un rato.
    .help = { $delay ->
        [missing] Vuelve a intentarlo más tarde.
       *[other] Vuelve a intentarlo dentro de { $delay }.
    }
account_unavailable = Ninguna de tus cuentas se puede usar para esto con el modelo elegido.
    .help = Elige otro modelo o añade una cuenta que lo tenga.
admission_conflict = Algo falló al elegir una cuenta. El error es nuestro, no tuyo.
    .help = Si vuelve a pasar, envía un informe de diagnóstico para que se pueda encontrar la causa.
caller_not_allowed = No está permitido usar ninguna de tus cuentas para esto.
    .help = Volver a iniciar sesión no cambiará nada. Elige otro modelo. Si vuelve a pasar, envía un informe de diagnóstico para que se pueda encontrar la causa.
catalog_not_confirmed = La primera lista de modelos aún no está disponible, así que no hay modelos disponibles.
    .help = { $computer ->
        [here] Comprueba la conexión a internet de este equipo. Después, la lista se cargará automáticamente.
        [unnamed] Comprueba la conexión a internet de ese equipo. Después, la lista se cargará automáticamente.
       *[other] Comprueba la conexión a internet de { $computer }. Después, la lista se cargará automáticamente.
    }
catalog_reloading = «{ -ai-model-routing }» está cargando una nueva lista de modelos.
    .help = Vuelve a intentarlo en un momento.
catalog_unreachable = «{ -model-catalog }» no responde, así que «{ -ai-model-routing }» no puede comprobar la lista de modelos.
    .help = { $computer ->
        [here] Vuelve a intentarlo en un momento. Si sigue así, reinicia «{ -model-catalog }» en este equipo.
        [unnamed] Vuelve a intentarlo en un momento. Si sigue así, reinicia «{ -model-catalog }» en ese equipo.
       *[other] Vuelve a intentarlo en un momento. Si sigue así, reinicia «{ -model-catalog }» en { $computer }.
    }
catalog_unreadable = En este momento no se puede comprobar si la lista de modelos sigue siendo válida, así que no se usa.
    .help = { $computer ->
        [here] Vuelve a intentarlo en un minuto. Si sigue así, mira el estado de «{ -model-catalog }» en este equipo.
        [unnamed] Vuelve a intentarlo en un minuto. Si sigue así, mira el estado de «{ -model-catalog }» en ese equipo.
       *[other] Vuelve a intentarlo en un minuto. Si sigue así, mira el estado de «{ -model-catalog }» en { $computer }.
    }
catalog_withdrawn = La lista de modelos se retiró por seguridad, así que no hay modelos disponibles. Cuando haya una corregida, se cargará automáticamente.
    .help = Si sigue así, mira si hay actualizaciones.
concurrent_limit = Hay demasiadas solicitudes en curso a la vez, así que esta no pudo empezar.
    .help = { $delay ->
        [missing] Vuelve a intentarlo cuando termine alguna.
       *[other] Vuelve a intentarlo dentro de { $delay }.
    }
credit_exhausted = { $company ->
        [missing] No hay saldo suficiente para esto.
       *[other] Tu saldo en { $company } no es suficiente para esto.
    }
    .help = { $company ->
        [missing] Añade saldo o elige otro modelo.
       *[other] Añade saldo allí o elige otro modelo.
    }
current_speed_unavailable = Esto no puede seguir a la misma velocidad, porque ninguna de tus cuentas la ofrece ya.
    .help = Vuelve a intentarlo o elige otra velocidad.
effort_unavailable = { $provider ->
        [missing] El modelo elegido no tiene el nivel de razonamiento que se ha fijado para él.
       *[other] El modelo elegido de { $provider } no tiene el nivel de razonamiento que se ha fijado para él.
    }
    .help = Elige otro nivel u otro modelo.
engine_unavailable = { $kind ->
        [missing] Ninguno de tus modelos para imágenes, vídeo y voz puede encargarse de esto en este momento.
        [transcribe] Ninguno de tus modelos puede convertir una grabación en texto en este momento.
        [stream_transcribe] Ahora mismo, ninguno de tus modelos puede pasar a texto lo que se dice en directo.
        [synthesize] Ninguno de tus modelos puede leer texto en voz alta en este momento.
        [image] Ninguno de tus modelos puede crear imágenes en este momento.
        [video] Ninguno de tus modelos puede crear vídeos en este momento.
        [realtime] Ninguno de tus modelos puede atender una llamada de voz en este momento.
       *[other] Ninguno de tus modelos para imágenes, vídeo y voz puede encargarse de esto en este momento.
    }
history_access = «{ -ai-model-routing }» no puede iniciarse, porque no se pudo leer su archivo de historial.
    .help = Comprueba que el archivo y su carpeta se puedan abrir.
history_check_due = «{ -ai-model-routing }» revisará su archivo de historial la próxima vez que se inicie.
history_copy_found = Se encontró un segundo archivo de historial de «{ -ai-model-routing }».
    .help = Eso no significa que ya se esté usando un historial nuevo.
history_repair_pending = «{ -ai-model-routing }» empezará con un historial vacío la próxima vez que se inicie.
    .help = No tienes que reparar nada.
keys_withheld = { $category ->
        [llm-gateway] «{ -ai-model-routing }» no tiene permiso para consultar las claves de API que pueda haber guardadas para servicios como OpenRouter, que pasan las solicitudes a muchos proveedores de IA.
        [media-provider] «{ -ai-model-routing }» no tiene permiso para consultar las claves de API que pueda haber guardadas para imágenes, vídeo y voz.
       *[other] «{ -ai-model-routing }» no tiene permiso para consultar las claves de API que pueda haber guardadas para proveedores de IA como Anthropic.
    }
    .help = { $computer ->
        [here] Permite esa consulta en este equipo, en los ajustes de «{ -ai-model-routing }».
        [unnamed] Permite esa consulta en ese equipo, en los ajustes de «{ -ai-model-routing }».
       *[other] Permite esa consulta en { $computer }, en los ajustes de «{ -ai-model-routing }».
    }
loading_data = «{ -ai-model-routing }» todavía se está iniciando y está cargando sus datos.
    .help = Vuelve a intentarlo en un momento.
loading_settings = «{ -ai-model-routing }» todavía se está iniciando y está cargando sus ajustes.
    .help = Vuelve a intentarlo en un momento.
login_check_failed = Se produjo un error en «{ -ai-model-routing }», así que no puede leer las sesiones ni las claves de API.
    .help = Reinicia «{ -ai-model-routing }».
login_needed = No hay ninguna sesión ni ninguna clave de API que se pueda usar para el modelo elegido.
    .help = Añade una o elige un modelo para el que ya tengas una sesión.
login_without_provider = No se sabe a qué proveedor pertenece una de tus sesiones o claves de API. Por eso, no se ofrecen modelos a través de esa sesión o clave.
logins_loading = «{ -ai-model-routing }» todavía está cargando las sesiones y las claves de API.
    .help = Vuelve a intentarlo en un momento.
logins_missing = «{ -ai-model-routing }» no encontró ninguna sesión ni ninguna clave de API que pueda usar.
    .help = Inicia sesión en un proveedor de IA o guarda una clave de API.
logins_refresh_delayed = «{ -ai-model-routing }» está esperando novedades de tus sesiones y claves de API, y mientras tanto usa una lista anterior.
    .help = Se volverá a intentar automáticamente.
logins_stale = «{ -ai-model-routing }» no puede usar su lista de sesiones y claves de API, porque no está actualizada.
    .help = { $computer ->
        [here] Vuelve a intentarlo en un momento. Si sigue así, comprueba que la «{ -credential-vault }» esté en marcha y desbloqueada en este equipo.
        [unnamed] Vuelve a intentarlo en un momento. Si sigue así, comprueba que la «{ -credential-vault }» esté en marcha y desbloqueada en ese equipo.
       *[other] Vuelve a intentarlo en un momento. Si sigue así, comprueba que la «{ -credential-vault }» esté en marcha y desbloqueada en { $computer }.
    }
logins_unreadable = «{ -ai-model-routing }» no pudo leer todas las entradas de la «{ -credential-vault }».
    .help = Lo que sí pudo leer se puede seguir usando.
model_choice_disabled = Tus ajustes no permiten ningún modelo de los que se podrían elegir.
    .help = Mira en los ajustes de «{ -ai-model-routing }» qué modelos están permitidos.
model_choice_invalid = { $field ->
        [missing] El modelo que se eligió para esto no se puede usar.
        [pin] No hay ningún modelo con el nombre que se eligió para esto.
        [pin_slot] La elección de modelo para esto no está disponible.
       *[other] El modelo que se eligió para esto no se puede usar.
    }
    .help = { $field ->
        [missing] Elige otro modelo.
        [pin] Elige otro modelo.
        [pin_slot] Vuelve a elegir un modelo en los ajustes de «{ -ai-model-routing }».
       *[other] Elige otro modelo.
    }
model_list_pending = { $module ->
        [missing] La lista de modelos aún no está lista.
       *[other] «{ $module }» todavía está preparando la lista de modelos.
    }
    .help = Vuelve a intentarlo en un par de minutos.
model_missing = { $provider ->
        [missing] El modelo elegido no está en la lista de modelos.
       *[other] El modelo elegido de { $provider } no está en la lista de modelos.
    }
    .help = Elige otro modelo.
model_not_in_plan = { $provider ->
        [missing] Tu cuenta no puede usar el modelo elegido.
       *[other] Tu cuenta de { $provider } no puede usar el modelo elegido.
    }
    .help = Elige otro modelo o añade una cuenta que lo tenga.
model_paused = { $provider ->
        [missing] El modelo previsto para esto tuvo errores, así que está en pausa durante un rato.
       *[other] El modelo de { $provider } previsto para esto tuvo errores, así que está en pausa durante un rato.
    }
    .help = { $delay ->
        [missing] Vuelve a intentarlo más tarde o elige otro modelo.
       *[other] Vuelve a intentarlo dentro de { $delay } o elige otro modelo.
    }
model_retired = { $company ->
        [missing] El modelo elegido ya no se ofrece.
       *[other] { $company } ya no ofrece el modelo elegido.
    }
    .help = Elige otro modelo.
no_matching_login = { $provider ->
        [missing] Ninguna de tus sesiones ni claves de API funciona con el programa elegido.
       *[other] Ninguna de tus sesiones ni claves de API de { $provider } funciona con el programa elegido.
    }
    .help = Añade otra o elige otro programa.
no_suitable_model = Ninguno de los modelos que podrían hacer esto se puede usar en este momento.
    .help = Permite más modelos en los ajustes de «{ -ai-model-routing }» o inicia sesión en otra cuenta.
paid_use_not_allowed = { $provider ->
        [missing] Un modelo que puede hacer esto necesita una clave de API que cuesta dinero cada vez que se usa. No has permitido que la clave se use automáticamente, así que no se ha gastado nada.
       *[other] Un modelo que puede hacer esto necesita tu clave de API de { $provider }, que cuesta dinero cada vez que se usa. No has permitido que la clave se use automáticamente, así que no se ha gastado nada.
    }
    .help = Si quieres, permítelo en los ajustes de «{ -ai-model-routing }».
prices_pending = Los precios de los modelos aún no se han cargado, así que no puede empezar nada nuevo.
    .help = Vuelve a intentarlo en un momento.
program_disabled = { $computer ->
        [here] El programa para esto está desactivado en este equipo.
        [unnamed] El programa para esto está desactivado en ese equipo.
       *[other] El programa para esto está desactivado en { $computer }.
    }
    .help = { $module ->
        [missing] Actívalo o elige otro programa.
       *[other] Actívalo en los ajustes de «{ $module }» o elige otro programa.
    }
program_missing = { $computer ->
        [here] El programa para esto no está instalado en este equipo.
        [unnamed] El programa para esto no está instalado en ese equipo.
       *[other] El programa para esto no está instalado en { $computer }.
    }
    .help = Instálalo o elige otro programa.
project_provider_not_allowed = { $provider ->
        [missing] Los ajustes de este proyecto no permiten esta elección de modelo para esta tarea.
       *[other] Este proyecto no permite que esta tarea use { $provider }.
    }
    .help = Mira qué proveedores permiten los ajustes del proyecto.
project_provider_rule_unusable = «{ -ai-model-routing }» no puede usar la lista de proveedores permitidos de este proyecto.
    .help = Mira la lista en los ajustes del proyecto y corrígela.
prompt_too_large = Los modelos que se pueden usar en este momento no tienen espacio suficiente para esta solicitud.
    .help = Elige un modelo que pueda leer más. Si tu mensaje es largo, también puede servir acortarlo.
provider_verification_required = { $company ->
        [missing] El proveedor de este modelo pide que verifiques primero tu cuenta.
       *[other] { $company } pide que verifiques primero tu cuenta.
    }
    .help = { $company ->
        [missing] Abre la cuenta en tus sesiones y claves, y sigue las instrucciones del proveedor. Después, vuelve a intentarlo.
       *[other] Abre tu cuenta de { $company } en tus sesiones y claves, y sigue las instrucciones del proveedor. Después, vuelve a intentarlo.
    }
quality_unavailable = Ninguno de los modelos que se pueden usar en este momento es lo bastante bueno para esto.
    .help = Permite más modelos en los ajustes de «{ -ai-model-routing }» o inicia sesión en otra cuenta.
quota_exhausted = { $provider ->
        [missing] Una cuenta ha alcanzado su límite de uso.
       *[other] Una cuenta de { $provider } ha alcanzado su límite de uso.
    }
    .help = { $when ->
        [missing] Espera a que el límite se renueve o elige otro modelo.
       *[other] Próxima renovación conocida: { $when }. Hasta entonces puedes elegir otro modelo.
    }
quota_reserved = { $provider ->
        [missing] Lo que queda de tu suscripción se reserva para otros trabajos, así que no se usó para esto. Es un ajuste tuyo.
       *[other] Lo que queda de tu suscripción de { $provider } se reserva para otros trabajos, así que no se usó para esto. Es un ajuste tuyo.
    }
    .help = Espera a que el límite se renueve, elige otro modelo o reserva menos en los ajustes de «{ -ai-model-routing }».
quota_unknown = No se sabe cuánto queda de tu suscripción, así que no se usa en este momento.
    .help = Vuelve a intentarlo en unos minutos. Si sigue así, mira la suscripción en «{ -usage-limits }».
requested_speed_unavailable = Ninguna de tus cuentas puede usar el modelo elegido a la velocidad elegida.
    .help = Elige otra velocidad.
required_feature_missing = Ninguno de los modelos que se pueden usar en este momento tiene todo lo que hace falta para esto.
    .help = Permite más modelos en los ajustes de «{ -ai-model-routing }» o inicia sesión en otra cuenta.
reset_in_progress = { $provider ->
        [missing] Se ha agotado el límite de este modelo, así que ahora mismo se está usando un restablecimiento guardado.
       *[other] El límite de este modelo en tu suscripción de { $provider } se ha agotado, así que ahora mismo se está usando un restablecimiento guardado.
    }
    .help = Con él, los límites empiezan de cero. Vuelve a intentarlo en un momento.
runner_unavailable = { $computer ->
        [here] Ninguno de los programas permitidos en este equipo puede encargarse de esto.
        [unnamed] Ninguno de los programas permitidos en ese equipo puede encargarse de esto.
       *[other] Ninguno de los programas permitidos en { $computer } puede encargarse de esto.
    }
    .help = Comprueba que «{ -model-runner }» esté en marcha y mira en los ajustes de «{ -ai-model-routing }» qué programas están permitidos.
runner_update_needed = El programa que ejecuta este modelo es demasiado antiguo para la comprobación de gastos, así que no se envió nada.
    .help = Mira si hay actualizaciones.
settings_check_failed = Uno de los ajustes de «{ -ai-model-routing }» no es válido.
    .help = Este comando indica cuál es.
settings_invalid = { $previous ->
        [kept] El último cambio en los ajustes de «{ -ai-model-routing }» tiene un error, así que no se aplica. Todo funciona como antes, con los ajustes anteriores.
       *[other] «{ -ai-model-routing }» no puede iniciarse, porque sus ajustes tienen un error.
    }
    .help = Mira cuál es el problema y corrígelo.
settings_not_delivered = { $previous ->
        [kept] El último cambio en los ajustes de «{ -ai-model-routing }» aún no ha llegado, así que todavía no se aplica. Todo funciona como antes, con los ajustes anteriores.
       *[other] «{ -ai-model-routing }» aún no ha recibido sus ajustes, así que no puede iniciarse.
    }
    .help = { $previous ->
        [kept] Si sigue así, mira por qué no han llegado los ajustes.
       *[other] Vuelve a intentarlo en un momento. Si sigue así, mira por qué no han llegado los ajustes.
    }
settings_unreadable = «{ -ai-model-routing }» no pudo leer su archivo de ajustes.
    .help = Comprueba que el archivo esté en su sitio y se pueda abrir. Si «{ -ai-model-routing }» ya está en marcha, sigue con los últimos ajustes válidos.
spending_approval_pending = Esta solicitud necesitaba permiso para gastar más.
    .help = Comprueba si la aprobación sigue esperando tu respuesta.
spending_check_refused = La comprobación de gastos no permitió esta solicitud.
    .help = Revisa los ajustes de gasto.
spending_declined = No autorizaste el gasto de esta solicitud.
spending_limit = { $until ->
        [missing] Un límite de gasto impide esta solicitud.
       *[other] Un límite de gasto impide esta solicitud. Inicio del siguiente periodo: { $until }.
    }
    .help = Revisa el límite o espera al siguiente periodo de gasto.
spending_placement_changed = El precio o la clave de API cambió después de comprobar el límite de gasto, así que esto no se envió.
    .help = Vuelve a enviar tu mensaje. El límite se comprobará de nuevo.
spending_totals_unavailable = No se pudieron comprobar los gastos de otros equipos.
    .help = Comprueba la conexión de esos equipos.
spending_tracker_update_needed = La versión de «{ -spending-tracker }» es demasiado antigua para comprobar esta solicitud, así que no se envió nada.
    .help = Mira si hay actualizaciones.
task_missing = «{ -ai-model-routing }» no sabe para qué es esto, así que no eligió ningún modelo. El error es nuestro, no tuyo.
    .help = Vuelve a intentarlo en un momento. Si sigue así, envía un informe de diagnóstico para que se pueda encontrar la causa.
task_not_allowed = Una parte de { -cortexkit } pidió un modelo para algo que no le corresponde, así que no recibió ninguno. El error es nuestro, no tuyo.
    .help = Envía un informe de diagnóstico para que se pueda encontrar la causa.
unrelated_journal = { $file ->
        [history] No se pudo revisar el historial de «{ -ai-model-routing }», porque lo impide un archivo que quedó de otra base de datos.
        [store] No se pudo revisar la base de datos de «{ -ai-model-routing }», porque lo impide un archivo que quedó de otra base de datos.
       *[other] No se pudo revisar una base de datos de «{ -ai-model-routing }», porque lo impide un archivo que quedó de otra base de datos.
    }
    .help = «{ -ai-model-routing }» apartará ese archivo automáticamente la próxima vez que se inicie.
usage_check_failed = Se produjo un error en «{ -ai-model-routing }», así que no puede leer los límites de uso.
    .help = Reinicia «{ -ai-model-routing }».
usage_stale = «{ -ai-model-routing }» lleva más de 15 minutos sin recibir cifras nuevas de «{ -usage-limits }».
    .help = Se siguen eligiendo modelos, pero quizá no se sepa cuánto queda de un límite.
usage_unreachable = «{ -ai-model-routing }» no pudo obtener las últimas cifras de «{ -usage-limits }».
    .help = Se volverá a intentar automáticamente.
