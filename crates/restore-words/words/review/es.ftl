brought_back = { $computer ->
     [here] Se restauró este equipo
     [unnamed] Se restauró este equipo
    *[other] Se restauró { $computer }
    }
choose = Sus automatizaciones están desactivadas. Elige si quieres volver a activarlas.
off = Sus automatizaciones están desactivadas.
zero = No hay automatizaciones que volver a activar.
can_go_on_label = Automatizaciones que pueden continuar
reminders_label = Recordatorios por revisar
switch_back_on = Volver a activar { NUMBER($count) }
keep_all_off = Dejar todas desactivadas
done = Listo
advice = Si las vuelves a activar, continuarán a partir de ahora. Las ejecuciones omitidas no se repiten. También puedes activar automatizaciones por separado más adelante.

changed = Esto cambió desde que lo consultaste. Revísalo de nuevo.
checking = Comprobando tu elección.
confirmed_on = Elección registrada: Volver a activar.
confirmed_off = Elección registrada: Dejar todas desactivadas.
unconfirmed = No se pudo confirmar qué elección se registró.
check_again = Comprobar de nuevo
not_sent = No se envió tu elección.
refused = El equipo no aceptó tu elección.

can_go_on_title = Pueden continuar
can_go_on_intro = { $computer ->
     [here] Desactivadas desde que se restauró este equipo. Si las vuelves a activar, continuarán a partir de ahora.
     [unnamed] Desactivadas desde que se restauró este equipo. Si las vuelves a activar, continuarán a partir de ahora.
    *[other] Desactivadas desde que se restauró { $computer }. Si las vuelves a activar, continuarán a partir de ahora.
    }
some_not_listed = { $count ->
     [1] No se puede mostrar aquí. El botón la vuelve a activar igualmente.
    *[other] Aquí solo se pueden mostrar { NUMBER($shown) } de { NUMBER($count) }. El botón vuelve a activar las { NUMBER($count) }.
    }
row_off = { $computer ->
     [here] Desactivada desde que se restauró este equipo
     [unnamed] Desactivada desde que se restauró este equipo
    *[other] Desactivada desde que se restauró { $computer }
    }

reminders_intro = { $computer ->
     [here] Estaban previstos para antes de que se restaurara este equipo. No se repetirán por sí solos.
     [unnamed] Estaban previstos para antes de que se restaurara este equipo. No se repetirán por sí solos.
    *[other] Estaban previstos para antes de que se restaurara { $computer }. No se repetirán por sí solos.
    }
incomplete = Esta lista no está completa.
reminder_named = Recordatorio para { $agent } · { $moment }
reminder = Recordatorio · { $moment }
not_started = La copia de seguridad no indica que se iniciara. Es posible que el equipo anterior lo enviara más tarde.
started_unknown = Se inició, pero la copia de seguridad no tiene el resultado. Puede que ya hayas recibido el recordatorio.
outcome_unknown = La copia de seguridad no indica qué pasó con este recordatorio.
