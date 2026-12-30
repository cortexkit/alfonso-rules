copy_card = Copiar
approval_closed = Esta solicitud de aprobación ya no está en espera.
ask_unavailable = No se puede abrir la pregunta.
mark_message = Mensaje
mark_rooms = Salas
mark_worker = Trabajo entregado
mark_worker_asks = Pregunta de un agente auxiliar
mark_sidekick = Sidekick
mark_approval = Aprobación
mark_automation = Automatización
mark_ask = Pregunta para ti
mark_command = Comando
mark_notice = Aviso
mark_mail = Correo nuevo
delivery_woken = { $clock ->
    [missing] Se despertó al Fonso
   *[other] Se despertó al Fonso: { $clock }
}
delivery_arrived = { $clock ->
    [missing] Recibido
   *[other] Recibido: { $clock }
}
delivery_with_result = { $clock ->
    [missing] Recibido con un resultado
   *[other] Recibido con un resultado: { $clock }
}
event_asked = Pregunta hecha: { $clock }
event_posted = Publicado: { $clock }
event_delivered = Entregado: { $clock }
event_answered = Respondido: { $clock }
event_requested = Solicitado: { $clock }
event_sent = Enviado: { $clock }
message_changed_by = Modificado por: { $modules }
notice_excerpt = Este es solo el comienzo del aviso. El chat no guarda el resto.
notice_others = { $count ->
    [one] Esto llegó junto con { $count } elemento más. Se muestran ambos.
    [many] Esto llegó junto con { $count } de elementos más. Se muestra todo.
   *[other] Esto llegó junto con { $count } elementos más. Se muestra todo.
}
command_running = { $time ->
    [missing] Todavía en curso
   *[other] Todavía en curso, { $time } hasta ahora
}
command_watch_matched = { $time ->
    [missing] Apareció el texto esperado · Todavía en curso
   *[other] Apareció el texto esperado · Todavía en curso, { $time } hasta ahora
}
command_killed = { $time ->
    [missing] Detenido a la fuerza
   *[other] Detenido a la fuerza después de { $time }
}
command_timed_out = { $time ->
    [missing] Se detuvo al agotarse el tiempo
   *[other] Se detuvo al agotarse el tiempo · duró { $time }
}
command_failed = { $time ->
    [missing] Falló
   *[other] Falló · duró { $time }
}
command_ended = { $time ->
    [missing] Terminó
   *[other] Terminó · duró { $time }
}
command_exit = { $time ->
    [missing] Código de salida { $code }
   *[other] Código de salida { $code } · duró { $time }
}
command_output_cut = Solo se guardó el final de la salida.
woke_line = Despertó a { $agent }: { $clock }
call_stopped = Se detuvo
call_refused = Se rechazó
call_not_run = No se ejecutó
call_no_answer = Sin respuesta
call_failed = Falló
thinking = Pensando
writing = Escribiendo
working = Trabajando
stretch_more = y { NUMBER($count) } más
ask_present_person = Te pregunta
ask_past_person = Te preguntó
ask_stub_person = Te preguntó: { $question }
ask_stub_fonso = { $recipient ->
    [missing] Preguntó a otro Fonso: { $question }
   *[other] Preguntó a { $recipient }: { $question }
}
stretch_arrived = { $count ->
    [one] { $count } elemento recibido
    [many] { $count } de elementos recibidos
   *[other] { $count } elementos recibidos
}
stretch_thought = Razonamiento
