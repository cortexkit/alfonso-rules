catalog_not_confirmed = «{ -model-catalog }» está comprobando y cargando la lista de modelos. Hasta que termine, no hay modelos disponibles.
    .help = { $computer ->
        [here] Vuelve a intentarlo en un minuto. Si tarda más de 15 minutos, reinicia «{ -model-catalog }» en este equipo.
        [unnamed] Vuelve a intentarlo en un minuto. Si tarda más de 15 minutos, reinicia «{ -model-catalog }» en ese equipo.
       *[other] Vuelve a intentarlo en un minuto. Si tarda más de 15 minutos, reinicia «{ -model-catalog }» en { $computer }.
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
        [here] Vuelve a intentarlo en unos minutos. Si sigue así, reinicia «{ -model-catalog }» en este equipo.
        [unnamed] Vuelve a intentarlo en unos minutos. Si sigue así, reinicia «{ -model-catalog }» en ese equipo.
       *[other] Vuelve a intentarlo en unos minutos. Si sigue así, reinicia «{ -model-catalog }» en { $computer }.
    }
catalog_withdrawn = La lista de modelos se retiró por seguridad, así que no hay modelos disponibles. Cuando haya una corregida, se cargará automáticamente.
    .help = Mira si hay una versión más reciente de «{ -model-catalog }».
keys_withheld = { $category ->
        [llm-gateway] «{ -ai-model-routing }» no tiene permiso para ver qué claves de API hay guardadas para servicios como OpenRouter, que pasan las solicitudes a muchos proveedores de IA.
        [media-provider] «{ -ai-model-routing }» no tiene permiso para ver qué claves de API hay guardadas para imágenes, vídeo y voz.
       *[other] «{ -ai-model-routing }» no tiene permiso para ver qué claves de API hay guardadas para proveedores de IA como Anthropic.
    }
    .help = { $computer ->
        [here] Permítelo en este equipo, en los ajustes de «{ -ai-model-routing }».
        [unnamed] Permítelo en ese equipo, en los ajustes de «{ -ai-model-routing }».
       *[other] Permítelo en { $computer }, en los ajustes de «{ -ai-model-routing }».
    }
loading_data = «{ -ai-model-routing }» todavía se está iniciando y está cargando sus datos.
    .help = Vuelve a intentarlo en un momento.
loading_settings = «{ -ai-model-routing }» todavía se está iniciando y está cargando sus ajustes.
    .help = Vuelve a intentarlo en un momento.
logins_loading = «{ -ai-model-routing }» todavía está cargando las sesiones y las claves de API.
    .help = Vuelve a intentarlo en un momento.
logins_missing = «{ -ai-model-routing }» no encontró ninguna sesión ni ninguna clave de API que pueda usar.
    .help = Inicia sesión en un proveedor de IA o guarda una clave de API.
logins_stale = «{ -ai-model-routing }» no puede usar su lista de sesiones y claves de API, porque no está actualizada.
    .help = { $computer ->
        [here] Vuelve a intentarlo en un momento. Si sigue así, comprueba que la { -credential-vault } esté en marcha en este equipo.
        [unnamed] Vuelve a intentarlo en un momento. Si sigue así, comprueba que la { -credential-vault } esté en marcha en ese equipo.
       *[other] Vuelve a intentarlo en un momento. Si sigue así, comprueba que la { -credential-vault } esté en marcha en { $computer }.
    }
prices_pending = Los precios de los modelos aún no se han cargado, así que no puede empezar nada nuevo.
    .help = Vuelve a intentarlo en un momento.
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
spending_approval_pending = Esta solicitud espera permiso para gastar más.
    .help = Revisa la aprobación pendiente.
spending_check_refused = La comprobación de gastos no permitió esta solicitud.
    .help = Revisa los ajustes de gasto.
spending_limit = { $until ->
        [missing] Un límite de gasto impide esta solicitud.
       *[other] Un límite de gasto impide esta solicitud. Inicio del siguiente periodo: { $until }.
    }
    .help = Revisa el límite o espera al siguiente periodo de gasto.
spending_totals_unavailable = No se pudieron comprobar los gastos de otros equipos.
    .help = Comprueba la conexión de esos equipos.
