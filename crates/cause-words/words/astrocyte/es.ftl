approvals_unavailable = «{ -approvals }» no está disponible, así que no puede empezar ningún trabajo de pago que necesite aprobación.
    .help = Vuelve a intentarlo en un momento.
breakdown_unavailable = Esta categoría no está disponible para este informe.
    .help = Elige otra categoría.
breakdowns_incompatible = Estas categorías no se pueden usar juntas en un informe.
    .help = Elige otra combinación.
call_not_found = «{ -spending-tracker }» no encontró esta solicitud.
combined_read_unavailable = «{ -spending-tracker }» no pudo reunir los datos de todos tus equipos.
    .help = Elige un solo equipo o vuelve a intentarlo más tarde.
filter_empty = Un filtro no tiene ningún valor seleccionado.
    .help = Selecciona un valor o quita el filtro.
freshness_unknown = «{ -spending-tracker }» no pudo comprobar hasta qué punto están al día sus registros.
    .help = Si sigue así, deja que CortexKit se revise a sí mismo.
history_not_supported = La versión en uso de «{ -spending-tracker }» no puede mostrar el historial de la caché de ese programa.
hour_offset_unsupported = Solo hay datos por hora si la diferencia con UTC es de horas completas durante todo el periodo.
    .help = Elige datos por día o usa UTC.
invalid_date_range = La fecha de inicio del informe debe ser anterior a la fecha de fin.
limits_not_updated = «{ -spending-tracker }» no pudo actualizar los totales. Los gastos podrían superar un límite.
limits_use_utc = { $computer ->
        [here] No se conoce la zona horaria de este equipo. Los límites de gasto por día y por mes se renuevan a medianoche UTC.
        [unnamed] No se conoce la zona horaria de un equipo. Los límites de gasto por día y por mes se renuevan allí a medianoche UTC.
       *[other] No se conoce la zona horaria de { $computer }. Los límites de gasto por día y por mes se renuevan allí a medianoche UTC.
    }
    .help = { $computer ->
        [here] Revisa la zona horaria de este equipo.
        [unnamed] Revisa la zona horaria de ese equipo.
       *[other] Revisa la zona horaria de { $computer }.
    }
period_too_long = El periodo elegido es demasiado largo para este informe.
    .help = Elige un periodo más corto.
recording_failed = { $program ->
        [missing] { $module ->
            [missing] «{ -spending-tracker }» tuvo problemas para registrar las solicitudes nuevas.
           *[other] «{ -spending-tracker }» tuvo problemas para registrar las solicitudes nuevas de «{ $module }».
        }
       *[other] { $module ->
            [missing] «{ -spending-tracker }» tuvo problemas para registrar las solicitudes nuevas de { $program }.
           *[other] «{ -spending-tracker }» tuvo problemas para registrar las solicitudes nuevas de { $program } en «{ $module }».
        }
    }
    .help = Mira el estado de «{ -spending-tracker }» para ver los detalles.
records_late = { $program ->
        [missing] { $module ->
            [missing] «{ -spending-tracker }» no ha recibido datos recientes. Lo sigue intentando.
           *[other] «{ -spending-tracker }» no ha recibido datos recientes de «{ $module }». Lo sigue intentando.
        }
       *[other] { $module ->
            [missing] «{ -spending-tracker }» no ha recibido datos recientes de { $program }. Lo sigue intentando.
           *[other] «{ -spending-tracker }» no ha recibido datos recientes de { $program } en «{ $module }». Lo sigue intentando.
        }
    }
records_skipped = { $program ->
        [missing] { $module ->
            [missing] «{ -spending-tracker }» no pudo leer algunos registros nuevos. Es posible que falten gastos.
           *[other] «{ -spending-tracker }» no pudo leer algunos registros nuevos de «{ $module }». Es posible que falten gastos.
        }
       *[other] { $module ->
            [missing] «{ -spending-tracker }» no pudo leer algunos registros nuevos de { $program }. Es posible que falten gastos.
           *[other] «{ -spending-tracker }» no pudo leer algunos registros nuevos de { $program } en «{ $module }». Es posible que falten gastos.
        }
    }
    .help = Mira si hay una actualización de CortexKit.
reply_too_large = El resultado es demasiado grande para enviarlo en una sola respuesta.
    .help = Pide menos datos de una vez.
run_not_found = No se encontró esta ejecución.
    .help = Es posible que su equipo ya no esté en la lista.
settings_not_applied = «{ -spending-tracker }» no pudo aplicar los ajustes nuevos. Los anteriores siguen vigentes.
    .help = Revisa tus ajustes de gasto.
shared_totals_unavailable = { $computer ->
        [here] Este equipo no pudo intercambiar los totales de gasto con tus otros equipos. No permitirá trabajos de pago nuevos que tengan un límite de gasto.
        [unnamed] Un equipo no pudo intercambiar los totales de gasto con tus otros equipos. No permitirá trabajos de pago nuevos que tengan un límite de gasto.
       *[other] { $computer } no pudo intercambiar los totales de gasto con tus otros equipos. No permitirá trabajos de pago nuevos que tengan un límite de gasto.
    }
    .help = Comprueba la conexión con el equipo principal. Los trabajos de pago con límite se podrán reanudar cuando los totales de gasto estén al día.
shared_totals_unreadable = { $computer ->
        [here] Este equipo no pudo leer los totales de gasto de otro equipo. No permitirá trabajos de pago nuevos que tengan un límite de gasto.
        [unnamed] Un equipo no pudo leer los totales de gasto de otro equipo. No permitirá trabajos de pago nuevos que tengan un límite de gasto.
       *[other] { $computer } no pudo leer los totales de gasto de otro equipo. No permitirá trabajos de pago nuevos que tengan un límite de gasto.
    }
    .help = Mira en todos tus equipos si hay una actualización de CortexKit.
spending_history_here = { $computer ->
        [here] En este equipo ya hay gastos registrados. Se han conservado, y los de la copia de seguridad no se han añadido.
        [unnamed] En ese equipo ya hay gastos registrados. Se han conservado, y los de la copia de seguridad no se han añadido.
       *[other] En { $computer } ya hay gastos registrados. Se han conservado, y los de la copia de seguridad no se han añadido.
    }
    .help = Restaura los de la copia de seguridad en un equipo que aún no tenga gastos registrados.
step_position_expired = La posición guardada ya no está en el historial en directo.
    .help = Vuelve a cargar los pasos.
store_damaged = { $computer ->
        [here] Los registros de gastos de este equipo están dañados.
        [unnamed] Los registros de gastos de ese equipo están dañados.
       *[other] Los registros de gastos de { $computer } están dañados.
    }
    .help = Detén «{ -spending-tracker }», mueve la carpeta «{ $folder }» a otro lugar y vuelve a iniciar la restauración. La carpeta anterior queda como está.
unknown_time_zone = «{ -spending-tracker }» no reconoce esta zona horaria.
    .help = Elige otra zona horaria.

### Phrases: the texts of the cards that ask whether money may be spent

add_with_reservation = Contando la reserva anterior, esto sumaría { $amount } al total.
allow_from_total = Permitir hasta { $extra } por encima de los { $total } actuales
allow_once = Permitir una vez
allow_over_limit = Permitir hasta { $extra } por encima del límite
allow_run = Permitir hasta { $extra } extra
allow_search = «Permitir una vez» inicia esta búsqueda.
already_counted = { $period ->
        [day] El total de hoy ya es de { $total }, contando las reservas.
       *[month] El total de este mes ya es de { $total }, contando las reservas.
    }
amount = { $amount }
approval_ceiling = { $period ->
        [day] Total máximo hoy con esta aprobación
       *[month] Total máximo este mes con esta aprobación
    }
ask_once = ¿Permitirlo una vez?
blocked_at = El gasto seguirá bloqueado mientras el límite esté agotado.
blocked_media = Sin aprobación, la solicitud de contenido multimedia seguirá bloqueada.
blocked_over = El gasto seguirá bloqueado mientras supere el límite.
blocked_request = Sin aprobación, la solicitud seguirá bloqueada.
blocked_step = Sin aprobación, el paso seguirá bloqueado.
cost = Coste
daily_limit = Límite diario
deny = No permitir
estimated_request = Coste estimado de la solicitud
estimated_step = Coste estimado del paso
exceeds_allowance = Esto superaría un presupuesto de contenido multimedia.
exceeds_limit = Esto superaría un límite de gasto.
extra_run = Extra solo para esta ejecución
extra_step = Extra solo para este paso
images = { $count ->
        [one] { $count } imagen
        [many] { $count } de imágenes
       *[other] { $count } imágenes
    }
limit_amount = { $period ->
        [day] { $scope ->
            [overall] Tu límite diario es de { $limit }.
            [sign_in] El límite diario de esta sesión es de { $limit }.
            [project] El límite diario de este proyecto es de { $limit }.
           *[alfonso] El límite diario de este Fonso es de { $limit }.
        }
       *[month] { $scope ->
            [overall] Tu límite mensual es de { $limit }.
            [sign_in] El límite mensual de esta sesión es de { $limit }.
            [project] El límite mensual de este proyecto es de { $limit }.
           *[alfonso] El límite mensual de este Fonso es de { $limit }.
        }
    }
limit_balance = Límite { $limit }; contabilizado { $counted }; restante { $left }
limit_remaining = { $period ->
        [day] { $scope ->
            [overall] De tu límite diario de { $limit } quedan { $left } tras descontar las reservas.
            [sign_in] Del límite diario de { $limit } de esta sesión quedan { $left } tras descontar las reservas.
            [project] Del límite diario de { $limit } de este proyecto quedan { $left } tras descontar las reservas.
           *[alfonso] Del límite diario de { $limit } de este Fonso quedan { $left } tras descontar las reservas.
        }
       *[month] { $scope ->
            [overall] De tu límite mensual de { $limit } quedan { $left } tras descontar las reservas.
            [sign_in] Del límite mensual de { $limit } de esta sesión quedan { $left } tras descontar las reservas.
            [project] Del límite mensual de { $limit } de este proyecto quedan { $left } tras descontar las reservas.
           *[alfonso] Del límite mensual de { $limit } de este Fonso quedan { $left } tras descontar las reservas.
        }
    }
limit_used = { $period ->
        [day] { $scope ->
            [overall] Tu límite diario de { $limit } está agotado.
            [sign_in] El límite diario de { $limit } de esta sesión está agotado.
            [project] El límite diario de { $limit } de este proyecto está agotado.
           *[alfonso] El límite diario de { $limit } de este Fonso está agotado.
        }
       *[month] { $scope ->
            [overall] Tu límite mensual de { $limit } está agotado.
            [sign_in] El límite mensual de { $limit } de esta sesión está agotado.
            [project] El límite mensual de { $limit } de este proyecto está agotado.
           *[alfonso] El límite mensual de { $limit } de este Fonso está agotado.
        }
    }
make_for = ¿Crear «{ $output }» por { $amount }?
make_images = { $count ->
        [one] ¿Crear { $count } imagen?
        [many] ¿Crear { $count } de imágenes?
       *[other] ¿Crear { $count } imágenes?
    }
make_music = { $count ->
        [one] ¿Crear { $count } pieza musical?
        [many] ¿Crear { $count } de piezas musicales?
       *[other] ¿Crear { $count } piezas musicales?
    }
make_output = ¿Crear «{ $output }»?
make_speech = ¿Convertir el texto en voz?
make_transcript = ¿Transcribir lo que se dice en la grabación?
make_videos = { $count ->
        [one] ¿Crear { $count } vídeo?
        [many] ¿Crear { $count } de vídeos?
       *[other] ¿Crear { $count } vídeos?
    }
media_allowance = { $kind ->
        [media] { $media_scope ->
            [overall] Presupuesto general de contenido multimedia
            [project] Presupuesto de contenido multimedia del proyecto
            [alfonso] Presupuesto de contenido multimedia del Fonso
           *[workspace] Presupuesto de contenido multimedia del espacio de trabajo
        }
        [image] { $media_scope ->
            [overall] Presupuesto general de imágenes
            [project] Presupuesto de imágenes del proyecto
            [alfonso] Presupuesto de imágenes del Fonso
           *[workspace] Presupuesto de imágenes del espacio de trabajo
        }
        [video] { $media_scope ->
            [overall] Presupuesto general de vídeo
            [project] Presupuesto de vídeo del proyecto
            [alfonso] Presupuesto de vídeo del Fonso
           *[workspace] Presupuesto de vídeo del espacio de trabajo
        }
        [speech] { $media_scope ->
            [overall] Presupuesto general de voz
            [project] Presupuesto de voz del proyecto
            [alfonso] Presupuesto de voz del Fonso
           *[workspace] Presupuesto de voz del espacio de trabajo
        }
        [transcription] { $media_scope ->
            [overall] Presupuesto general de transcripción
            [project] Presupuesto de transcripción del proyecto
            [alfonso] Presupuesto de transcripción del Fonso
           *[workspace] Presupuesto de transcripción del espacio de trabajo
        }
       *[music] { $media_scope ->
            [overall] Presupuesto general de música
            [project] Presupuesto de música del proyecto
            [alfonso] Presupuesto de música del Fonso
           *[workspace] Presupuesto de música del espacio de trabajo
        }
    }
media_balance = Límite { $limit }; restante { $left }
media_cost = Coste estimado: { $estimate }; importe que se reservaría: { $reserve }
media_length = { $duration }
media_limit = { $period ->
        [day] { $scope ->
            [overall] Límite diario general
            [sign_in] Límite diario de la sesión
            [project] Límite diario del proyecto
           *[alfonso] Límite diario del Fonso
        }
       *[month] { $scope ->
            [overall] Límite mensual general
            [sign_in] Límite mensual de la sesión
            [project] Límite mensual del proyecto
           *[alfonso] Límite mensual del Fonso
        }
    }
media_reservation = Coste estimado: { $estimate }. Importe que se reservaría: { $reserve }.
media_size = { $width } × { $height }
media_title = ¿Permitir el gasto en contenido multimedia?
model = Modelo
monthly_limit = Límite mensual
music_pieces = { $count ->
        [one] { $count } pieza musical
        [many] { $count } de piezas musicales
       *[other] { $count } piezas musicales
    }
need_approval = Por qué se necesita aprobación
no_allowance = No hay ningún presupuesto de contenido multimedia fijado.
not_known = Desconocido
other_limit = { $period ->
        [day] { $scope ->
            [overall] Límite diario general
            [sign_in] Límite diario de la sesión
            [project] Límite diario del proyecto
           *[alfonso] Límite diario del Fonso
        }
       *[month] { $scope ->
            [overall] Límite mensual general
            [sign_in] Límite mensual de la sesión
            [project] Límite mensual del proyecto
           *[alfonso] Límite mensual del Fonso
        }
    }
output = Resultado
paid_month = Pagado este mes
paid_today = Pagado hoy
pending_price = Estimación, a la espera del precio definitivo
price = Precio
price_unknown = No se conoce el precio de esta solicitud.
provider = Proveedor
request_cost = Esta solicitud podría costar { $amount }.
request_title = ¿Permitir que esta solicitud supere un límite de gasto?
reserved = Reservado
restored_reservation = Contando la reserva anterior para este trabajo, el total aumentaría en { $amount }.
resume_search = Si el Fonso ya no está esperando, la búsqueda se hará cuando la retome.
rule_asks = Una regla sobre contenido multimedia exige aprobación.
run_above_limit = { $period ->
        [day] ¿Permitir que esta ejecución supere hoy el límite hasta en { $extra }?
       *[month] ¿Permitir que esta ejecución supere este mes el límite hasta en { $extra }?
    }
run_above_total = { $period ->
        [day] ¿Permitir que esta ejecución supere hoy hasta en { $extra } el total actual de { $total }?
       *[month] ¿Permitir que esta ejecución supere este mes hasta en { $extra } el total actual de { $total }?
    }
run_from_total = ¿Permitir a esta ejecución hasta { $extra } por encima de los { $total } actuales?
run_over_limit = ¿Permitir a esta ejecución hasta { $extra } por encima del límite?
run_title = ¿Permitir hasta { $extra } extra para esta ejecución?
search_resume = De lo contrario, ese programa tendrá que retomar la misma búsqueda.
search_waiting = «Permitir una vez» inicia esta búsqueda si el programa que la solicitó sigue esperando.
speech_clips = { $count ->
        [one] { $count } clip de voz
        [many] { $count } de clips de voz
       *[other] { $count } clips de voz
    }
spending_limit = Límite de gasto
spoken_characters = { $count ->
        [one] { $count } carácter
        [many] { $count } de caracteres
       *[other] { $count } caracteres
    }
step_above_limit = { $period ->
        [day] ¿Permitir solo este paso, aunque supere hoy el límite en { $extra }?
       *[month] ¿Permitir solo este paso, aunque supere este mes el límite en { $extra }?
    }
step_above_total = { $period ->
        [day] ¿Permitir solo este paso, aunque supere hoy en { $extra } el total actual de { $total }?
       *[month] ¿Permitir solo este paso, aunque supere este mes en { $extra } el total actual de { $total }?
    }
step_cost = El siguiente paso podría costar { $amount }.
step_from_total = ¿Permitir a este paso hasta { $extra } por encima de los { $total } actuales?
step_over_limit = ¿Permitir a este paso hasta { $extra } por encima del límite?
step_title = ¿Permitir { $extra } extra para este paso?
tracker = { -spending-tracker }
transcripts = { $count ->
        [one] { $count } transcripción
        [many] { $count } de transcripciones
       *[other] { $count } transcripciones
    }
videos = { $count ->
        [one] { $count } vídeo
        [many] { $count } de vídeos
       *[other] { $count } vídeos
    }
