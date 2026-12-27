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
freshness_unknown = «{ -spending-tracker }» no pudo comprobar si sus registros están al día.
    .help = Si sigue así, deja que CortexKit se revise a sí mismo.
history_not_supported = Esta versión de «{ -spending-tracker }» no puede mostrar el historial de la caché de ese programa.
hour_offset_unsupported = Solo hay datos por hora si la diferencia con UTC es de horas completas durante todo el periodo.
    .help = Elige datos por día o usa UTC.
invalid_date_range = El informe debe empezar antes de su fecha de fin.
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
unknown_time_zone = «{ -spending-tracker }» no reconoce esta zona horaria.
    .help = Elige otra zona horaria.
