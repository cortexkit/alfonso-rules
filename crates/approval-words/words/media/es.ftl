media_a_day = { $amount } al día
media_a_month = { $amount } al mes
media_a_project = Un proyecto
media_a_provider = un proveedor que { WORDS($device, -this-device) } no conoce
media_a_sign_in = Una sesión
media_a_workspace = Un espacio de trabajo
media_all = Todo el contenido multimedia generado
media_ask_every_time = Preguntar cada vez
media_asked_by = Por qué se te pide permiso
media_cost = Coste
media_cost_short = Coste: { $amount }
media_default_ask = Sin presupuesto fijado · Preguntar cada vez (predeterminado)
media_estimate_short = Estimación: { $amount } · Por reservar: { $reserved }
media_estimated_cost = Coste estimado
media_everyone = Todos los Fonsos
media_exceeds = { $allowances ->
    [0] { $limits ->
        [1] Esta solicitud supera un límite de gasto.
        [many] Esta solicitud supera { $limits } de límites de gasto.
       *[other] Esta solicitud supera { $limits } límites de gasto.
    }
    [1] { $limits ->
        [0] Esta solicitud supera un presupuesto.
        [1] Esta solicitud supera un presupuesto y un límite de gasto.
        [many] Esta solicitud supera un presupuesto y { $limits } de límites de gasto.
       *[other] Esta solicitud supera un presupuesto y { $limits } límites de gasto.
    }
    [many] { $limits ->
        [0] Esta solicitud supera { $allowances } de presupuestos.
        [1] Esta solicitud supera { $allowances } de presupuestos y un límite de gasto.
        [many] Esta solicitud supera { $allowances } de presupuestos y { $limits } de límites de gasto.
       *[other] Esta solicitud supera { $allowances } de presupuestos y { $limits } límites de gasto.
    }
   *[other] { $limits ->
        [0] Esta solicitud supera { $allowances } presupuestos.
        [1] Esta solicitud supera { $allowances } presupuestos y un límite de gasto.
        [many] Esta solicitud supera { $allowances } presupuestos y { $limits } de límites de gasto.
       *[other] Esta solicitud supera { $allowances } presupuestos y { $limits } límites de gasto.
    }
}
media_images = Imágenes
media_left = Restante: { $amount }
media_may_cost_more = El proveedor puede cobrar más que el importe reservado.
media_model = Modelo
media_fonso_label = { $fonso ->
    [unnamed] Un Fonso
   *[other] { $fonso }
}
media_music = Música
media_one_off = Sin renovación: { $amount }
media_only_this_one = «Aprobar una vez» se aplica solo a esta solicitud.
media_other = Otro contenido multimedia
media_speech = Voz
media_spending_limit = Límite de gasto
media_to_reserve = { $amount } · { $reserved } por reservar
media_transcription = Transcripción
media_unshown = No se puede mostrar en { WORDS($device, -this-device) }
media_video = Vídeo
media_wants = { $fonso ->
    [unnamed] Un Fonso quiere crear «{ $output }»
   *[other] { $fonso } quiere crear «{ $output }»
}
media_wants_unnamed = { $fonso ->
    [unnamed] Un Fonso quiere generar contenido multimedia
   *[other] { $fonso } quiere generar contenido multimedia
}
spending_for = Para { $fonso }
