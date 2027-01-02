healthy = Todo en orden
need_attention = { $count ->
    [one] { NUMBER($count) } requiere atención
   *[other] { NUMBER($count) } requieren atención
}
off_as_of = Sin conexión · Desde: { $at }
off = Sin conexión
too_old = CortexKit es demasiado antiguo para mostrar aquí sus partes.
refused = No comparte sus partes con este dispositivo.
with = Con { $parts }
missing = –
version_unknown = Desconocida
unnamed_computer = Equipo sin nombre

parts_need_attention = { $count ->
    [one] { NUMBER($count) } parte requiere atención
    [many] { NUMBER($count) } de partes requieren atención
   *[other] { NUMBER($count) } partes requieren atención
}
older_than_on = { $computer ->
    [unnamed] { $count ->
        [one] { NUMBER($count) } parte con versión más antigua que en otro equipo
        [many] { NUMBER($count) } de partes con versiones más antiguas que en otro equipo
       *[other] { NUMBER($count) } partes con versiones más antiguas que en otro equipo
    }
   *[other] { $count ->
        [one] { NUMBER($count) } parte con versión más antigua que en { $computer }
        [many] { NUMBER($count) } de partes con versiones más antiguas que en { $computer }
       *[other] { NUMBER($count) } partes con versiones más antiguas que en { $computer }
    }
}
older_than_on_others = { $count ->
    [one] { NUMBER($count) } parte con versión más antigua que en tus otros equipos
    [many] { NUMBER($count) } de partes con versiones más antiguas que en tus otros equipos
   *[other] { NUMBER($count) } partes con versiones más antiguas que en tus otros equipos
}
version_and_newest = { $version }, última: { $newest }
not_running = No está en marcha.

from_to = { $from } → { $to }
only_to = { $to }
others_first = { $computer ->
    [unnamed] Un equipo sin nombre tiene la versión { $version }
   *[other] { $computer } tiene la versión { $version }
}
others_next = { $computer ->
    [unnamed] { $before }; un equipo sin nombre, la { $version }
   *[other] { $before }; { $computer }, la { $version }
}
others_end = { $before }.
comes_with = Se publica junto con { $part }.
older_notes_missing = Las notas de versiones anteriores no están disponibles.
updates = { $count ->
    [one] { NUMBER($count) } actualización
    [many] { NUMBER($count) } de actualizaciones
   *[other] { NUMBER($count) } actualizaciones
}
up_to_date = Al día
off_updates = { $count ->
    [one] Sin conexión. Quedaba { NUMBER($count) } actualización pendiente
    [many] Sin conexión. Quedaban { NUMBER($count) } de actualizaciones pendientes
   *[other] Sin conexión. Quedaban { NUMBER($count) } actualizaciones pendientes
}
updates_unknown = No se sabe si hay actualizaciones.
switched_off = { $computer ->
    [unnamed] Las actualizaciones desde aquí están desactivadas en ese equipo.
   *[other] Las actualizaciones desde aquí están desactivadas en { $computer }.
}
doesnt_count = { $computer ->
    [unnamed] Las confirmaciones que das aquí aún no cuentan en ese equipo.
   *[other] Las confirmaciones que das aquí aún no cuentan en { $computer }.
}
asks_there = El mensaje «Verifica que eres tú» aparece en la pantalla del equipo. Inicia la actualización allí.
no_room = Su disco no tiene espacio para la copia de seguridad previa a la actualización.
unfinished = Antes, termina en el equipo la actualización anterior o la instalación con Setup.
not_checked = Aún no ha terminado de buscar actualizaciones.
clocks_differ = La hora del equipo difiere demasiado de la de este dispositivo. Comprueba la hora en ambos.
start_there = No se pudo iniciar la actualización desde aquí. Iníciala en ese equipo.
not_from_here = No se puede actualizar desde aquí en este momento.

updating = Actualizando…
downloading = Descargando, { $percent } %
downloading_some = Descargando…
backing_up = Haciendo la copia de seguridad…
installing = Instalando…
restarting = Reiniciando…
checking = Comprobando…

updates_heading = Actualizaciones
your_computers = Tus equipos
whats_new = Novedades
older_heading = Versiones más antiguas que en otro equipo
other_parts = Otras partes
needs_attention_heading = Requieren atención
for_computers = Para { $computers }
for_count = { $count ->
    [one] Para { NUMBER($count) } equipo
    [many] Para { NUMBER($count) } de equipos
   *[other] Para { NUMBER($count) } equipos
}
on_computer = { $computer ->
    [unnamed] en un equipo sin nombre
   *[other] en { $computer }
}

update_all = Actualizar todos los equipos…
update_all_title = ¿Actualizar todos los equipos?
open_one = { $computer ->
    [unnamed] Actualizar el equipo…
   *[other] Actualizar { $computer }…
}
open_one_title = { $computer ->
    [unnamed] ¿Actualizar el equipo?
   *[other] ¿Actualizar { $computer }?
}
what_happens_on_one = { $computer ->
    [unnamed] Los Fonsos del equipo hacen una pausa de aproximadamente un minuto y luego continúan por sí solos.
   *[other] Los Fonsos de { $computer } hacen una pausa de aproximadamente un minuto y luego continúan por sí solos.
}
what_happens = Los Fonsos de cada equipo hacen una pausa de aproximadamente un minuto y luego continúan por sí solos.
what_happens_in_turn = Los Fonsos de cada equipo hacen una pausa de aproximadamente un minuto y luego continúan por sí solos. Los equipos se actualizan uno tras otro.
what_happens_here_last = { $computer ->
    [unnamed] Los Fonsos de cada equipo hacen una pausa de aproximadamente un minuto y luego continúan por sí solos. Este equipo se actualiza al final porque Alfonso se reinicia durante esa actualización.
   *[other] Los Fonsos de cada equipo hacen una pausa de aproximadamente un minuto y luego continúan por sí solos. { $computer } se actualiza al final porque Alfonso se reinicia durante esa actualización.
}
update_some = { $count ->
    [one] Actualizar { NUMBER($count) } equipo
    [many] Actualizar { NUMBER($count) } de equipos
   *[other] Actualizar { NUMBER($count) } equipos
}
update_one = { $computer ->
    [unnamed] Actualizar el equipo
   *[other] Actualizar { $computer }
}
updating_computers = Actualizando tus equipos
may_close_window = Puedes cerrar esta ventana. Las actualizaciones continúan.
may_close_app = Puedes cerrar Alfonso. Vuelve a abrir la app para actualizar el siguiente equipo.
stop_after = { $computer ->
    [unnamed] Detener después de este equipo
   *[other] Detener después de { $computer }
}
stops_after = { $computer ->
    [unnamed] Primero se completará la actualización de este equipo.
   *[other] Primero se completará la actualización de { $computer }.
} { $count ->
    [one] El otro se queda como está.
   *[other] Los demás se quedan como están.
}

waits_for = { $computer ->
    [unnamed] Espera a otro equipo
   *[other] Espera a { $computer }
}
starting = Iniciando…
away_since = { $computer ->
    [unnamed] El equipo sigue sin conexión. Desde: { $at }.
   *[other] { $computer } sigue sin conexión. Desde: { $at }.
}
away = { $computer ->
    [unnamed] El equipo aún no ha vuelto a conectarse.
   *[other] { $computer } aún no ha vuelto a conectarse.
}
updated = Actualizado
updated_not_running = { $count ->
    [one] Actualizado, pero { $parts } no está en marcha allí.
   *[other] Actualizado, pero { $parts } no están en marcha allí.
}
updated_need_attention = { $count ->
    [one] Actualizado, pero { $parts } requiere atención allí.
   *[other] Actualizado, pero { $parts } requieren atención allí.
}
nothing_changed = Falló la actualización. No cambió nada en ese equipo.
not_finished = La actualización no terminó. Revísala en ese equipo.
not_finished_yet = Aún no ha terminado. Inicia la actualización otra vez.
off_now = Sin conexión. Actualízalo cuando vuelva a conectarse.
busy = Allí hay otra actualización en curso.
asks_first = También tienes que permitir este dispositivo en ese equipo.
allow_there = { $computer ->
    [unnamed] Primero permite este dispositivo en ese equipo. Allí ya se muestra la solicitud.
   *[other] Primero permite este dispositivo en { $computer }. Allí ya se muestra la solicitud.
}
doesnt_start = { $computer ->
    [unnamed] El equipo aún no ha iniciado su actualización.
   *[other] { $computer } aún no ha iniciado su actualización.
}
not_started = No se inició.

but_not_running = { $computer ->
    [unnamed] { $count ->
        [one] El equipo se actualizó, pero { $parts } no está en marcha.
       *[other] El equipo se actualizó, pero { $parts } no están en marcha.
    }
   *[other] { $count ->
        [one] { $computer } se actualizó, pero { $parts } no está en marcha.
       *[other] { $computer } se actualizó, pero { $parts } no están en marcha.
    }
}
but_need_attention = { $computer ->
    [unnamed] { $count ->
        [one] El equipo se actualizó, pero { $parts } requiere atención.
       *[other] El equipo se actualizó, pero { $parts } requieren atención.
    }
   *[other] { $count ->
        [one] { $computer } se actualizó, pero { $parts } requiere atención.
       *[other] { $computer } se actualizó, pero { $parts } requieren atención.
    }
}
didnt_finish = { $computer ->
    [unnamed] La actualización del equipo no terminó.
   *[other] La actualización de { $computer } no terminó.
}
all_the_same = { $computer ->
    [unnamed] { $before } ¿Actualizar el siguiente equipo de todos modos?
   *[other] { $before } ¿Actualizar { $computer } de todos modos?
}

again_too_late = Tu confirmación ha caducado. Confirma otra vez para { $computers }.
again_too_late_count = { $count ->
    [one] Tu confirmación ha caducado. Confirma otra vez para { NUMBER($count) } equipo.
    [many] Tu confirmación ha caducado. Confirma otra vez para { NUMBER($count) } de equipos.
   *[other] Tu confirmación ha caducado. Confirma otra vez para { NUMBER($count) } equipos.
}
again_changed = Las actualizaciones pendientes han cambiado. Confirma otra vez para { $computers }.
again_changed_count = { $count ->
    [one] Las actualizaciones pendientes han cambiado. Confirma otra vez para { NUMBER($count) } equipo.
    [many] Las actualizaciones pendientes han cambiado. Confirma otra vez para { NUMBER($count) } de equipos.
   *[other] Las actualizaciones pendientes han cambiado. Confirma otra vez para { NUMBER($count) } equipos.
}
again = Confirma otra vez para { $computers }.
again_count = { $count ->
    [one] Confirma otra vez para { NUMBER($count) } equipo.
    [many] Confirma otra vez para { NUMBER($count) } de equipos.
   *[other] Confirma otra vez para { NUMBER($count) } equipos.
}

refused_changed = { $computer ->
    [unnamed] Han cambiado las actualizaciones pendientes del equipo. Revísalas y confirma otra vez.
   *[other] Han cambiado las actualizaciones pendientes de { $computer }. Revísalas y confirma otra vez.
}
refused_too_late = Tu confirmación ha caducado. Confirma otra vez.
refused_clocks = { $computer ->
    [unnamed] La hora de este dispositivo y la del equipo son demasiado distintas. Comprueba la hora en ambos y confirma otra vez.
   *[other] La hora de este dispositivo y la de { $computer } son demasiado distintas. Comprueba la hora en ambos y confirma otra vez.
}
refused_not_kept = { $computer ->
    [unnamed] El equipo ya no tiene tu confirmación. Confirma otra vez.
   *[other] { $computer } ya no tiene tu confirmación. Confirma otra vez.
}
refused_not_valid = { $computer ->
    [unnamed] El equipo no pudo aceptar tu confirmación, así que no se actualizó.
   *[other] { $computer } no pudo aceptar tu confirmación, así que no se actualizó.
}
rests_on = { $computer ->
        [unnamed] No trabaja por ahora
       *[other] Por ahora no trabaja en { $computer }
    }
rests_removed = { $computer ->
        [unnamed] Este Fonso no trabaja por ahora en el equipo que se quitó de tu cuenta.
       *[other] Este Fonso no trabaja por ahora en { $computer } porque ese equipo se quitó de tu cuenta.
    }
rests_open_there = Si quieres que vuelva a trabajar, abre «Equipos» en Alfonso en ese equipo.
rests_for_now = { $computer ->
        [unnamed] Este Fonso no trabaja por ahora.
       *[other] Este Fonso no trabaja por ahora en { $computer }.
    }
removed_here = Este equipo se quitó de tu cuenta
rest_here_one = { $fonso ->
        [unnamed] El Fonso de este equipo quizá trabaje ya en otro, así que por ahora no trabaja aquí. Sus automatizaciones tampoco se ejecutan aquí. Los mensajes para este Fonso quedan en espera. Vuelve a añadir este equipo y todo continuará por sí solo.
       *[other] { $fonso } quizá trabaje ya en otro equipo, así que por ahora no trabaja aquí. Sus automatizaciones tampoco se ejecutan aquí. Los mensajes para este Fonso quedan en espera. Vuelve a añadir este equipo y todo continuará por sí solo.
    }
rest_here_several = Los { $count } Fonsos de este equipo quizá trabajen ya en otro, así que por ahora no trabajan aquí. Sus automatizaciones tampoco se ejecutan aquí. Los mensajes para estos Fonsos quedan en espera. Vuelve a añadir este equipo y todo continuará por sí solo.
add_again = Añadir este equipo…
let_one_work = Permitir que trabaje aquí
let_several_work = Permitir que trabajen aquí
only_if_one = Permite que este Fonso trabaje aquí solo si no está en ningún otro equipo. Si ya trabaja en otro, el mismo Fonso trabajará en los dos a la vez.
only_if_several = Permite que los Fonsos trabajen aquí solo si ninguno está en otro equipo. Cualquier Fonso que ya trabaje en otro equipo trabajará en los dos a la vez.
rests_here = No trabaja aquí por ahora
rests_here_because = No trabaja aquí por ahora porque este equipo se quitó de tu cuenta.
rests_here_in_chat = { $fonso ->
        [unnamed] Este Fonso no trabaja aquí por ahora porque este equipo se quitó de tu cuenta. Tus mensajes esperan.
       *[other] { $fonso } no trabaja aquí por ahora porque este equipo se quitó de tu cuenta. Tus mensajes esperan.
    }
open_computers = Abrir «Equipos»
waits_while_resting = { $fonso ->
        [unnamed] En espera. Este Fonso no trabaja aquí por ahora.
       *[other] En espera. { $fonso } no trabaja aquí por ahora.
    }
