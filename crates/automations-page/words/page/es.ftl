needs_you = TE NECESITAN
running = ACTIVAS
paused_heading = EN PAUSA
today_heading = HOY
tomorrow_heading = MAÑANA
later_heading = MÁS ADELANTE
runs_heading = EJECUCIONES
paused = En pausa
paused_list = En pausa
removed_list = Quitadas
can_set_up = Qué pueden configurar los Fonsos
nothing_yet = Todavía no hay automatizaciones.
waits_for_approval = { $count ->
    [one] { $count } espera tu aprobación
   *[other] { $count } esperan tu aprobación
}
waits_for_approval_of = { $count ->
    [one] { $count } de { NUMBER($whole) } espera tu aprobación
   *[other] { $count } de { NUMBER($whole) } esperan tu aprobación
}
waits_for_update = { $count ->
    [one] { $count } espera a que apruebes una actualización
   *[other] { $count } esperan a que apruebes una actualización
}
waits_for_update_of = { $count ->
    [one] { $count } de { NUMBER($whole) } espera a que apruebes una actualización
   *[other] { $count } de { NUMBER($whole) } esperan a que apruebes una actualización
}
waits_for_key = { $count ->
    [one] { $count } espera una clave de API
   *[other] { $count } esperan una clave de API
}
waits_for_key_of = { $count ->
    [one] { $count } de { NUMBER($whole) } espera una clave de API
   *[other] { $count } de { NUMBER($whole) } esperan una clave de API
}
waits_for_sign_in = { $count ->
    [one] { $count } espera a que inicies sesión
   *[other] { $count } esperan a que inicies sesión
}
waits_for_sign_in_of = { $count ->
    [one] { $count } de { NUMBER($whole) } espera a que inicies sesión
   *[other] { $count } de { NUMBER($whole) } esperan a que inicies sesión
}
failed = { $count ->
    [one] { $count } falló
   *[other] { $count } fallaron
}
failed_of = { $count ->
    [one] { $count } de { NUMBER($whole) } falló
   *[other] { $count } de { NUMBER($whole) } fallaron
}
needs_decision = { $count ->
    [one] { $count } necesita tu decisión
   *[other] { $count } necesitan tu decisión
}
needs_decision_of = { $count ->
    [one] { $count } de { NUMBER($whole) } necesita tu decisión
   *[other] { $count } de { NUMBER($whole) } necesitan tu decisión
}
stopped = { $count ->
    [one] { $count } detenida automáticamente
   *[other] { $count } detenidas automáticamente
}
stopped_of = { $count ->
    [one] { $count } de { NUMBER($whole) } detenida automáticamente
   *[other] { $count } de { NUMBER($whole) } detenidas automáticamente
}
stopped_by_move = { $count ->
    [one] { $count } detenida: Fonso trasladado
   *[other] { $count } detenidas: Fonso trasladado
}
stopped_by_move_of = { $count ->
    [one] { $count } de { NUMBER($whole) } detenida: Fonso trasladado
   *[other] { $count } de { NUMBER($whole) } detenidas: Fonso trasladado
}
next_today = Próxima: hoy, { $time }
next_tomorrow = Próxima: mañana, { $time }
next_date = Próxima: { $date }, { $time }
last_runs = { $count ->
    [one] Última ejecución
   *[other] Últimas { $count } ejecuciones
}
all_fine = Todo bien
runs_failed = { $count ->
    [one] { $count } falló
   *[other] { $count } fallaron
}
never_ran = Todavía no se ha ejecutado.
