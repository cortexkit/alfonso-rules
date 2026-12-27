account_not_confirmed = No se pudo confirmar a tiempo la cuenta necesaria para esto.
    .help = Vuelve a intentarlo.
app_request_unusable = La aplicación pidió algo que la versión en uso de «{ -voice-and-media }» no puede hacer.
    .help = Actualiza { -cortexkit } y la aplicación.
bus_unreachable = «{ -voice-and-media }» no puede conectar con «{ -message-bus }».
    .help = Todo sigue funcionando, pero es posible que los gastos aparezcan más tarde.
call_dropped = { $company ->
        [missing] Se perdió la conexión de esta llamada.
       *[other] Se perdió la conexión de esta llamada con { $company }.
    }
    .help = Vuelve a llamar.
call_model_needs_app_update = La versión en uso de la aplicación no puede usar el modelo de llamadas elegido.
    .help = Actualiza la aplicación o elige otro modelo de llamadas.
call_model_needs_update = Las llamadas están desactivadas porque la versión en uso de { -cortexkit } no puede usar el modelo de llamadas elegido.
    .help = Actualiza { -cortexkit } o elige el modelo de llamadas predeterminado.
call_model_not_ready = El modelo de llamadas elegido aún no está listo.
    .help = Suele tardar menos de un minuto.
call_over = Esta llamada ya ha terminado.
calls_full = Hay demasiadas llamadas y dictados al mismo tiempo.
    .help = Termina una llamada o un dictado y vuelve a intentar lo que estabas haciendo.
certificate_untrusted = { $company ->
        [missing] No hay una conexión segura con este proveedor porque el equipo no confía en su certificado.
       *[other] No hay una conexión segura con { $company } porque el equipo no confía en su certificado.
    }
    .help = Comprueba la fecha y la hora del equipo. Si tu red o un antivirus inspecciona las conexiones, su certificado tiene que estar entre los certificados de confianza del equipo.
engine_switched_off = { $model ->
        [missing] Un modelo está desactivado durante un día como máximo, porque no se pudieron leer sus respuestas.
       *[other] El modelo { $model } está desactivado durante un día como máximo, porque no se pudieron leer sus respuestas.
    }
    .help = Mientras tanto, elige otro modelo.
file_kind_unusable = Este modelo no puede usar este tipo de archivo.
    .help = Elige otro modelo o guarda el archivo en otro formato.
fonso_cannot_take_calls = { $fonso ->
        [missing] Este Fonso aún no puede recibir llamadas.
       *[other] { $fonso } aún no puede recibir llamadas.
    }
fonso_has_no_chat = { $fonso ->
        [missing] { $computer ->
            [here] Este Fonso no tiene aquí ningún chat al que se pueda unir una llamada.
            [unnamed] Este Fonso no tiene en ese equipo ningún chat al que se pueda unir una llamada.
           *[other] Este Fonso no tiene en { $computer } ningún chat al que se pueda unir una llamada.
        }
       *[other] { $computer ->
            [here] { $fonso } no tiene aquí ningún chat al que se pueda unir una llamada.
            [unnamed] { $fonso } no tiene en ese equipo ningún chat al que se pueda unir una llamada.
           *[other] { $fonso } no tiene en { $computer } ningún chat al que se pueda unir una llamada.
        }
    }
fonso_not_ready_for_call = { $fonso ->
        [missing] Este Fonso no puede recibir llamadas en este momento.
       *[other] { $fonso } no puede recibir llamadas en este momento.
    }
    .help = Vuelve a intentarlo en un momento.
internal_fault = «{ -voice-and-media }» no pudo hacerlo por un error propio.
    .help = Si vuelve a pasar, deja que { -cortexkit } se revise a sí mismo.
key_not_for_this = { $provider ->
        [missing] La clave de API guardada no se puede usar para esto.
       *[other] La clave de API guardada para { $provider } no se puede usar para esto.
    }
    .help = Guarda una clave nueva o elige un modelo de otro proveedor.
key_refused = { $company ->
        [missing] El proveedor no acepta la clave de API guardada.
       *[other] { $company } no acepta la clave de API guardada.
    }
    .help = Guarda una clave nueva.
key_spending_limit_reached = Se ha alcanzado el límite de gasto de esta clave de API.
    .help = { $resets_at ->
        [missing] Sube el límite, espera al siguiente periodo o elige un modelo de otro proveedor.
       *[other] Sube el límite, elige un modelo de otro proveedor o espera a que el límite se renueve: { $resets_at }.
    }
keys_unreadable = Las claves de API guardadas no se pueden leer en este momento.
    .help = Si la bóveda está bloqueada, desbloquéala.
language_unknown_to_model = Este modelo no conoce el idioma.
    .help = Elige otro modelo.
local_engine_busy = «{ -local-ai-engine }» está demasiado ocupado para esto en este momento.
    .help = Vuelve a intentarlo en unos minutos.
local_engine_unavailable = «{ -local-ai-engine }» no puede convertir esto en texto en este momento.
    .help = Comprueba que esté en marcha o usa un servicio en línea para los mensajes de voz.
model_list_unchecked = En este momento no se puede comprobar si la lista de modelos sigue siendo válida, así que no se usa.
    .help = Vuelve a intentarlo en unos minutos.
model_list_withdrawn = La lista de modelos se retiró para protegerte y ya no se usa.
    .help = Actualiza «{ -model-catalog }».
no_model_available = Ningún modelo puede encargarse de esto en este momento.
    .help = Vuelve a intentarlo más tarde o elige otro modelo.
no_words_found = No se detectaron palabras en la grabación.
    .help = Habla más cerca del micrófono y vuelve a intentarlo.
not_allowed_here = Esta aplicación no tiene permiso para hacer esto.
out_of_time = Esto tardó más de lo permitido.
part_unavailable = Otra parte de { -cortexkit } no responde en este momento.
    .help = Vuelve a intentarlo en un momento.
provider_answer_unusable = { $company ->
        [missing] El proveedor no envió ningún resultado útil.
       *[other] { $company } no envió ningún resultado útil.
    }
    .help = Es posible que haya tenido un coste. Puedes elegir otro modelo.
provider_credit_used_up = { $company ->
        [missing] No queda saldo en la cuenta con el proveedor o ha fallado un pago.
       *[other] No queda saldo en la cuenta con { $company } o ha fallado un pago.
    }
    .help = Añade saldo allí o elige un modelo de otro proveedor.
provider_limit_reached = { $company ->
        [missing] Por ahora, el proveedor no acepta más solicitudes de esta cuenta.
       *[other] Por ahora, { $company } no acepta más solicitudes de esta cuenta.
    }
    .help = Vuelve a intentarlo en unos minutos.
provider_refused = { $company ->
        [missing] El proveedor lo rechazó.
       *[other] { $company } lo rechazó.
    }
    .help = Cambia lo que pediste o elige otro modelo.
provider_too_slow = { $company ->
        [missing] El proveedor tardó demasiado, así que esto se detuvo.
       *[other] { $company } tardó demasiado, así que esto se detuvo.
    }
    .help = Es posible que haya tenido un coste.
provider_unavailable = { $company ->
        [missing] No se puede conectar con el proveedor o tiene un problema en este momento.
       *[other] No se puede conectar con { $company } o tiene un problema en este momento.
    }
    .help = Vuelve a intentarlo en unos minutos o elige un modelo de otro proveedor.
proxy_refused = { $company ->
        [missing] El proxy de tu red no deja pasar esta conexión.
       *[other] El proxy de tu red no deja pasar conexiones con { $company }.
    }
    .help = Pídele a quien administra tu red que lo permita.
proxy_sign_in = { $company ->
        [missing] El proxy de tu red pide iniciar sesión, así que no hay conexión.
       *[other] El proxy de tu red pide iniciar sesión, así que no se puede conectar con { $company }.
    }
    .help = Pídele a quien administra tu red que deje pasar a { -cortexkit } sin iniciar sesión.
proxy_unreachable = { $company ->
        [missing] El proxy de tu red no responde, así que no hay conexión.
       *[other] El proxy de tu red no responde, así que no se puede conectar con { $company }.
    }
    .help = Comprueba su dirección en los ajustes de red del equipo o pregúntale a quien administra tu red.
restarted = «{ -voice-and-media }» se detuvo o se reinició antes de que esto terminara.
result_gone = Este resultado ya no se conserva.
    .help = Los resultados se conservan durante un día.
routing_unavailable = «{ -ai-model-routing }» no responde, así que no se pudo elegir ningún modelo.
    .help = Vuelve a intentarlo en un momento.
speech_model_missing = { $model ->
        [missing] El modelo que convierte los mensajes de voz en texto ya no está instalado.
       *[other] { $model }, el modelo que convierte los mensajes de voz en texto, ya no está instalado.
    }
    .help = Vuelve a descargarlo o elige otro.
spending_approval_open = La solicitud supera uno de tus límites de gasto y está pendiente de tu aprobación.
    .help = Responde primero a la pregunta y después vuelve a pedirlo.
spending_limit_reached = Se ha alcanzado uno de tus límites de gasto.
    .help = { $resets_at ->
        [missing] Sube el límite o espera al siguiente periodo.
       *[other] Sube el límite o espera a que se renueve: { $resets_at }.
    }
spending_not_checked = No se pudieron comprobar tus límites de gasto.
    .help = Vuelve a intentarlo en un momento.
spending_refused = «{ -spending-tracker }» no lo permitió.
    .help = Revisa tus límites de gasto.
spending_total_unknown = En este momento no se sabe cuánto han gastado tus otros equipos, así que no se puede comprobar tu límite.
    .help = Vuelve a intentarlo cuando tus otros equipos estén conectados.
spending_unsettled = «{ -spending-tracker }» todavía está sumando lo que has gastado hasta ahora, así que tus límites aún no se pueden comprobar.
    .help = Vuelve a intentarlo en un momento.
starting = «{ -voice-and-media }» se está iniciando.
    .help = Vuelve a intentarlo en un momento.
stays_on_devices = { $kind ->
        [missing] Según tus ajustes de privacidad, esto se queda en tus propios dispositivos.
        [voice_message] Según tus ajustes de privacidad, los mensajes de voz se quedan en tus propios dispositivos.
        [dictation] Según tus ajustes de privacidad, los dictados se quedan en tus propios dispositivos.
        [speech] Según tus ajustes de privacidad, los textos para leer en voz alta se quedan en tus propios dispositivos.
        [image] Según tus ajustes de privacidad, tus solicitudes de imágenes se quedan en tus propios dispositivos.
        [video] Según tus ajustes de privacidad, tus solicitudes de vídeos se quedan en tus propios dispositivos.
       *[other] Según tus ajustes de privacidad, esto se queda en tus propios dispositivos.
    }
    .help = Si quieres usar un servicio en línea para ello, cambia ese ajuste.
too_large_for_model = Esto es demasiado grande o demasiado largo para este modelo.
    .help = Elige otro modelo o divídelo en partes.
too_many_waiting = Hay demasiadas solicitudes en espera.
    .help = Vuelve a intentarlo en unos minutos.
upload_incomplete = La grabación o el archivo solo se recibió en parte.
    .help = Vuelve a enviar la grabación o el archivo.
