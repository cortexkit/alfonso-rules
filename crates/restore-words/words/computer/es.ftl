running_named = Restaurando { $lost }
running_day = Restaurando una copia de seguridad del { DAY($day) }
running = Restaurando un equipo
interrupted = La restauración se interrumpió
undoing = Deshaciendo la restauración
undo_interrupted = Se interrumpió el proceso de deshacer la restauración
spending_stopped = Este equipo ya tiene registros de gastos
spending_advice = Usa un equipo sin historial de gastos. Alfonso no puede combinar los dos historiales.
download_stopped = La restauración se detuvo durante la descarga
stopped = La restauración se detuvo
partial = Solo se restauró una parte de la copia de seguridad
expired = La restauración caducó
undone = Se deshizo la restauración
done_named = { $lost } está de vuelta
done_day = Restauración completada desde la copia de seguridad del { DAY($day) }
done = La restauración ha terminado
unknown = Estado de la restauración

goes_on = Esto continuará por sí solo.
starts_again = { $computer ->
     [here] Continuará cuando este equipo vuelva a arrancar.
     [unnamed] Continuará cuando este equipo vuelva a arrancar.
    *[other] Continuará cuando { $computer } vuelva a arrancar.
    }
go_on_in_alfonso = { $computer ->
     [here] Puedes continuar en Alfonso en este equipo.
     [unnamed] Puedes continuar en Alfonso en este equipo.
    *[other] Puedes continuar en Alfonso en { $computer }.
    }
unchanged = No cambió nada.
lost_removed = { $lost } ya no forma parte de tu cuenta.

chats = { $computer ->
     [here] No puedes escribir en los chats de este equipo hasta que esto termine.
     [unnamed] No puedes escribir en los chats de este equipo hasta que esto termine.
    *[other] No puedes escribir en los chats de { $computer } hasta que esto termine.
    }
unknown_part = Parte de la copia de seguridad
waiting = En espera
downloading = Descargando
ready = Preparado
placing = Restaurando
back = Restaurado
left_out = Omitido
as_before = Como antes
bytes = { $done } de { $total }

checklist = Lo que queda por hacer
tick_not_sent = No se envió tu cambio en la lista de tareas.
tick_refused = El equipo no aceptó tu cambio en la lista de tareas.
tick_uncertain = Puede que tu cambio en la lista de tareas haya llegado al equipo.
list_label = En restauración
