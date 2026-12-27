plan_used_up = { $window ->
        [missing] { $provider ->
                [missing] Se ha agotado el límite de tu suscripción.
               *[other] Por ahora se ha agotado el límite de tu suscripción de { $provider }.
            }
        [five_hour] { $provider ->
                [missing] Se ha agotado tu límite de cinco horas.
               *[other] Se ha agotado tu límite de cinco horas de { $provider }.
            }
        [seven_day] { $provider ->
                [missing] Se ha agotado tu límite semanal.
               *[other] Se ha agotado tu límite semanal de { $provider }.
            }
        [monthly] { $provider ->
                [missing] Se ha agotado tu límite mensual.
               *[other] Se ha agotado tu límite mensual de { $provider }.
            }
       *[other] { $provider ->
                [missing] Se ha agotado el límite de tu suscripción.
               *[other] Por ahora se ha agotado el límite de tu suscripción de { $provider }.
            }
    }
    .help = { $until ->
        [missing] Espera a que el límite se renueve o elige un modelo de otra suscripción.
       *[other] Próxima renovación del límite: { $until }. Hasta entonces puedes elegir un modelo de otra suscripción.
    }
waits_for_plan = { $provider ->
        [missing] Se ha agotado el límite de tu suscripción. Esto continuará por sí solo cuando el límite se renueve.
       *[other] Se ha agotado el límite de tu suscripción de { $provider }. Esto continuará por sí solo cuando el límite se renueve.
    }
    .help = { $until ->
        [missing] También puedes elegir un modelo de otra suscripción.
       *[other] Próxima renovación del límite: { $until }. También puedes elegir un modelo de otra suscripción.
    }
sign_in_ended = { $provider ->
        [missing] La sesión para este modelo ya no es válida.
       *[other] Tu sesión de { $provider } ya no es válida.
    }
    .help = Vuelve a iniciar sesión.
waits_for_sign_in = { $provider ->
        [missing] La sesión para este modelo ya no es válida. Esto continuará por sí solo cuando vuelvas a iniciar sesión.
       *[other] Tu sesión de { $provider } ya no es válida. Esto continuará por sí solo cuando vuelvas a iniciar sesión.
    }
key_refused = { $company ->
        [missing] La clave de API para este modelo no se acepta.
       *[other] { $company } no acepta tu clave de API.
    }
    .help = Guarda una clave nueva.
no_sign_in = No hay ninguna sesión ni ninguna clave de API de { $provider }.
    .help = Añade una o elige un modelo para el que ya tengas una sesión.
credit_used_up = { $company ->
        [missing] A esta clave de API no le queda saldo.
       *[other] No te queda saldo en { $company }.
    }
    .help = { $company ->
        [missing] Añade saldo o elige otro modelo.
       *[other] Añade saldo allí o elige otro modelo.
    }
access_ended = { $company ->
        [missing] Esta cuenta ya no tiene permiso para usar el modelo.
       *[other] { $company } le ha retirado el acceso a esta cuenta.
    }
    .help = { $company ->
        [missing] Solo la empresa que ofrece este modelo puede cambiarlo. Mientras tanto, elige otro modelo.
       *[other] Solo { $company } puede cambiarlo. Mientras tanto, elige otro modelo.
    }
places_taken = Este modelo está escribiendo demasiadas respuestas a la vez, así que esta no pudo empezar.
    .help = Vuelve a intentarlo cuando termine alguna.
waits_for_place = Este modelo está escribiendo demasiadas respuestas a la vez. Esto continuará por sí solo cuando haya sitio.
no_account_yet = No se encontró a tiempo una cuenta para esta respuesta.
    .help = Vuelve a intentarlo en un momento.
waits_for_account = Aún no hay ninguna cuenta libre. Esto continuará por sí solo cuando haya una.
no_account_fits = { $provider ->
        [missing] Ninguna de tus cuentas puede usar este modelo.
       *[other] Ninguna de tus cuentas de { $provider } puede usar este modelo.
    }
    .help = Elige otro modelo o añade una cuenta que lo tenga.
spending_limit = Has alcanzado tu límite de gasto.
    .help = { $until ->
        [missing] Sube el límite o espera a que se renueve.
       *[other] Sube el límite o espera a que se renueve: { $until }.
    }
spending_approval_pending = Esto espera tu respuesta a la pregunta sobre el límite de gasto.
spending_placement_changed = El precio o la clave de API cambió después de comprobar el límite de gasto, así que esto no se envió.
    .help = Vuelve a enviar tu mensaje. El límite se comprobará de nuevo.
spending_check_away = Esto cuesta dinero y «{ -spending-tracker }» no responde, así que aún no se ha enviado nada. Se volverá a intentar automáticamente.

model_missing = { $computer ->
        [here] { $model } no está disponible aquí.
        [unnamed] { $model } no está disponible en ese equipo.
       *[other] { $model } no está disponible en { $computer }.
    }
    .help = Elige otro modelo.
model_retired = { $company ->
        [missing] { $model } ya no se ofrece.
       *[other] { $company } ya no ofrece { $model }.
    }
    .help = Elige otro modelo.
model_list_waits = En este momento no se puede comprobar la lista de modelos, así que no empieza nada nuevo. Esto continuará por sí solo.
model_list_changed = La lista de modelos se reemplazó mientras se escribía esta respuesta, así que la respuesta se interrumpió.
    .help = Vuelve a preguntar.
spending_unsettled = «{ -spending-tracker }» todavía está sumando lo que has gastado hasta ahora, así que tus límites aún no se pueden comprobar.
    .help = Vuelve a intentarlo en un minuto.
replaced_send_unproven = No se sabe si el primer mensaje llegó al modelo. No se volverá a enviar automáticamente.
    .help = Revisa el chat. Si no hay respuesta, vuelve a enviar el mensaje.
selection_changed = El modelo volvió a cambiar antes del envío. No se envió el mensaje.
    .help = Vuelve a enviar el mensaje para usar el modelo seleccionado ahora.
speed_not_available = { $model ->
        [missing] Este modelo no puede funcionar a la velocidad que elegiste.
       *[other] { $model } no puede funcionar a la velocidad que elegiste.
    }
    .help = Elige otra velocidad.
effort_not_available = { $model ->
        [missing] Este modelo no tiene el nivel de razonamiento que elegiste.
       *[other] { $model } no tiene el nivel de razonamiento que elegiste.
    }
    .help = Elige otro nivel.
provider_busy = { $company ->
        [missing] El proveedor de este modelo tiene demasiadas solicitudes en este momento.
       *[other] { $company } tiene demasiadas solicitudes en este momento.
    }
    .help = Vuelve a intentarlo en unos minutos o elige otro modelo.
provider_has_a_fault = { $company ->
        [missing] El proveedor de este modelo tiene un problema.
       *[other] { $company } tiene un problema.
    }
    .help = Vuelve a intentarlo más tarde o elige otro modelo.
provider_silent = { $company ->
        [missing] El modelo tardó demasiado en responder.
       *[other] { $company } tardó demasiado en responder.
    }
    .help = Vuelve a intentarlo o elige otro modelo.
provider_unreachable = { $company ->
        [missing] No se puede conectar con el proveedor de este modelo.
       *[other] No se puede conectar con { $company }.
    }
    .help = { $computer ->
        [here] Comprueba la conexión a internet de este equipo.
        [unnamed] Comprueba la conexión a internet de ese equipo.
       *[other] Comprueba la conexión a internet de { $computer }.
    }
no_network = { $computer ->
        [here] Este equipo no tiene conexión a internet. Esto continuará por sí solo cuando vuelva la conexión.
        [unnamed] Ese equipo no tiene conexión a internet. Esto continuará por sí solo cuando vuelva la conexión.
       *[other] { $computer } no tiene conexión a internet. Esto continuará por sí solo cuando vuelva la conexión.
    }
provider_refused = { $company ->
        [missing] El proveedor de este modelo rechazó la solicitud.
       *[other] { $company } rechazó la solicitud.
    }
    .help = Vuelve a intentarlo o elige otro modelo.
content_refused = { $about ->
        [missing] { $company ->
                [missing] Las normas de este modelo detuvieron la respuesta.
               *[other] Las normas de { $company } detuvieron la respuesta.
            }
        [security] { $company ->
                [missing] Las normas de este modelo sobre seguridad informática detuvieron la respuesta.
               *[other] Las normas de { $company } sobre seguridad informática detuvieron la respuesta.
            }
        [biology] { $company ->
                [missing] Las normas de este modelo sobre biología detuvieron la respuesta.
               *[other] Las normas de { $company } sobre biología detuvieron la respuesta.
            }
       *[other] { $company ->
                [missing] Las normas de este modelo detuvieron la respuesta.
               *[other] Las normas de { $company } detuvieron la respuesta.
            }
    }
    .help = Dilo con otras palabras o elige otro modelo.

chat_too_long = { $model ->
        [missing] Este chat es demasiado largo para el modelo.
       *[other] Este chat es demasiado largo para { $model }.
    }
    .help = Elige un modelo que pueda leer más o empieza un chat nuevo.
chat_at_its_ceiling = Este chat ha llegado a la longitud máxima que tiene fijada.
    .help = Empieza un chat nuevo.
answer_too_long = La respuesta llegó a su longitud máxima y por eso se corta.
    .help = Pídele que siga.
too_much_attached = { $limit ->
        [missing] Hay demasiadas imágenes o archivos para una sola solicitud.
        [one] El modelo solo admite una imagen o un archivo a la vez.
       *[other] Hay demasiadas imágenes o archivos para una sola solicitud. El modelo admite como máximo { $limit } a la vez.
    }
    .help = Envía menos o empieza un chat nuevo.
file_kind_not_read = { $kind ->
        [missing] Este modelo no puede leer este tipo de archivo.
        [picture] Este modelo no puede ver imágenes.
        [pdf] Este modelo no puede leer archivos PDF.
        [sound] Este modelo no puede escuchar grabaciones.
        [video] Este modelo no puede ver vídeos.
       *[other] Este modelo no puede leer este tipo de archivo.
    }
    .help = Elige otro modelo o envía el mensaje sin el archivo.
file_too_large = { $limit ->
        [missing] { $size ->
                [missing] Este archivo es demasiado grande.
               *[other] Este archivo es demasiado grande. Ocupa { $size }.
            }
       *[other] { $size ->
                [missing] Este archivo es demasiado grande. Se pueden enviar como máximo { $limit }.
               *[other] Este archivo es demasiado grande. Ocupa { $size } y se pueden enviar como máximo { $limit }.
            }
    }
    .help = Envía uno más pequeño.
file_unreadable = Un archivo de este chat ya no se puede leer.
    .help = Vuelve a enviar el archivo.
message_too_long = { $limit ->
        [missing] Este mensaje es demasiado largo.
       *[other] Este mensaje es demasiado largo. Se pueden enviar como máximo { $limit }.
    }
    .help = Envía uno más corto o pon el texto en un archivo.

chat_moving = Este chat se está trasladando.
    .help = Vuelve a enviar tu mensaje cuando termine el traslado del chat.
chat_elsewhere = { $place ->
        [missing] Este chat continúa en otro de tus equipos.
        [unnamed] Este chat continúa en otro de tus equipos.
       *[other] Este chat continúa en { $place }.
    }
chat_switched = { $program ->
        [missing] Este chat continúa ahora en otro programa.
       *[other] Este chat continúa ahora en { $program }.
    }
    .help = Vuelve a abrirlo para ver los mensajes más recientes.
chat_deleted = Este chat ya no se conserva.
message_expired = Este mensaje esperó más de lo permitido, así que no se envió.
chat_on_hold = Este chat está en pausa. Tu mensaje espera hasta que se reanude.
chat_at_work = Este chat está ocupado. Solo puedes hacer eso cuando el chat deje de trabajar.
    .help = Espera la respuesta o detenla.
chat_without_fonso = { $computer ->
        [here] Nadie lleva este chat en este equipo.
        [unnamed] Nadie lleva este chat en ese equipo.
       *[other] Nadie lleva este chat en { $computer }.
    }
    .help = Primero, asígnaselo a un Fonso.
folder_missing = La carpeta del proyecto no está: { $folder }.
    .help = Devuélvela a su sitio, conecta la unidad en la que está o elige otra carpeta.
message_withdrawn = Este mensaje se retiró antes de que se leyera.
message_already_started = Ya es tarde para cambiar este mensaje. Ya tiene respuesta o está en camino.
message_not_delivered = { $program ->
        [missing] Este mensaje no llegó al modelo.
       *[other] Este mensaje no llegó a { $program }.
    }
    .help = Envíalo otra vez.
message_uncertain = No se sabe si este mensaje llegó. No se volverá a enviar automáticamente.
    .help = Mira el chat antes de volver a enviarlo.

program_not_there = { $computer ->
        [here] Este chat funciona con { $program }, que no está instalado en este equipo.
        [unnamed] Este chat funciona con { $program }, que no está instalado en ese equipo.
       *[other] Este chat funciona con { $program }, que no está instalado en { $computer }.
    }
    .help = Instálalo y vuelve a enviar tu mensaje.
program_off = Este chat funciona con { $program }, que está desactivado.
    .help = Actívalo y vuelve a enviar tu mensaje.
program_not_allowed = Las normas de tu empresa no permiten usar { $program } en este chat.
    .help = Pregunta a la persona que administra el equipo o empieza un chat en otro programa.
program_broken = Este chat funciona con { $program }, que no se inicia.
    .help = Deja que { -cortexkit } se revise a sí mismo. Te dirá qué falla.
program_starting = { $program ->
        [missing] El programa con el que funciona este chat se está iniciando. Esto continuará por sí solo.
       *[other] { $program } se está iniciando. Esto continuará por sí solo.
    }
program_ended = { $program ->
        [missing] El programa con el que funciona este chat se cerró en mitad de la respuesta.
       *[other] { $program } se cerró en mitad de la respuesta.
    }
    .help = Mira lo que hay y pídele que siga.
part_not_answering = «{ $part }» no responde, y este chat lo necesita.
    .help = Vuelve a intentarlo en un momento. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
part_refused = «{ $part }» rechazó algo que este chat necesita.
    .help = Vuelve a intentarlo en un momento. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
memory_unavailable = No se pudieron preparar los mensajes anteriores de este chat para la respuesta, así que la respuesta se interrumpió.
    .help = Vuelve a intentarlo en un momento. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
restarting = { -cortexkit } se está reiniciando. Esto continuará por sí solo cuando termine.
cut_by_restart = Un reinicio cortó esta respuesta y no se pudo retomar.
    .help = Mira lo que hay y pídele que siga.
repeats_itself = { $tool ->
        [missing] El modelo repitió el mismo paso una y otra vez, así que la respuesta se detuvo.
       *[other] El modelo usó { $tool } de la misma forma una y otra vez, así que la respuesta se detuvo.
    }
    .help = Di con otras palabras lo que quieres.
steps_used_up = { $limit ->
        [missing] La respuesta llegó al número de pasos que tiene fijado.
        [one] La respuesta ya dio el único paso que tiene fijado.
        [many] La respuesta llegó a los { $limit } de pasos que tiene fijados.
       *[other] La respuesta llegó a los { $limit } pasos que tiene fijados.
    }
    .help = Pídele que siga.
time_used_up = La respuesta agotó el tiempo que tiene fijado.
    .help = Pídele que siga.
stop_not_finished = { $chats ->
        [missing] Aún no se ha podido detener todo.
        [one] Aún no se ha podido detener un chat.
        [many] Aún no se han podido detener { $chats } de chats.
       *[other] Aún no se han podido detener { $chats } chats.
    }
    .help = Pulsa «Detener» otra vez.
stop_too_old = Desde que pulsaste «Detener» ha empezado algo más reciente, y eso sigue en marcha.
    .help = Pulsa «Detener» otra vez para terminarlo también.
work_ended = El trabajo del que esto formaba parte ha terminado, así que esto también se terminó.
tool_not_run = { $tool ->
        [missing] La herramienta no se usó.
       *[other] No se usó { $tool }.
    }
tool_uncertain = { $tool ->
        [missing] No se sabe si la herramienta hizo su trabajo.
       *[other] No se sabe si { $tool } hizo su trabajo.
    }
    .help = Comprueba el resultado antes de que se vuelva a usar la herramienta.
newer_part_needed = { $part ->
        [missing] Una parte de { -cortexkit } es demasiado antigua para esto.
       *[other] La versión de «{ $part }» es demasiado antigua para esto.
    }
    .help = Instala las actualizaciones.
runner_fault = Algo falló en { -cortexkit }.
    .help = Vuelve a intentarlo. Si vuelve a pasar, deja que { -cortexkit } se revise a sí mismo.
