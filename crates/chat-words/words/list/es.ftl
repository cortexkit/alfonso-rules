unreadable_part = Esta parte del chat no se puede leer.
unsupported_part = Esta versión de Alfonso no puede mostrar esto.
failed_no_reply = Falló, sin respuesta
# A divider where another AI model starts replying, not an instruction. $model is its unchanged name.
model_changed = Ahora: { $model }
stopped_without_part = Respuesta detenida. El modelo no recibió esta parte de la respuesta.
stands_still = En este momento no llegan mensajes nuevos. La aplicación volverá a intentarlo.
cannot_reach_views = No se puede conectar con «{ -chat-views }» en este momento.
views_not_running = «{ -chat-views }» no está en funcionamiento en este momento.
computer_restoring = Se está restaurando { $computer }. Podrás seguir escribiendo cuando termine.
update_computer = Para leer este chat, actualiza { -cortexkit } en { $computer }.
moved = Este Fonso está ahora en otro equipo, y esta aplicación todavía no puede leer su chat allí.
backup_restoring = Este chat se está recuperando de la copia de seguridad.
program_not_running = «{ $program }» no está en funcionamiento en este momento. El chat continuará cuando vuelva a funcionar.
older_need_update = { $computer ->
     [here] Los mensajes anteriores necesitan una versión más reciente de { -cortexkit }. Para leerlos, actualiza { -cortexkit } en este equipo.
     [unnamed] Los mensajes anteriores necesitan una versión más reciente de { -cortexkit }. Para leerlos, actualiza { -cortexkit } en ese equipo.
    *[other] Los mensajes anteriores necesitan una versión más reciente de { -cortexkit }. Para leerlos, actualiza { -cortexkit } en { $computer }.
}
older_unavailable = Los mensajes anteriores no se pueden mostrar en este momento.
chat_needs_update = { $computer ->
     [here] Este chat necesita una versión más reciente de { -cortexkit }. Para leerlo, actualiza { -cortexkit } en este equipo.
     [unnamed] Este chat necesita una versión más reciente de { -cortexkit }. Para leerlo, actualiza { -cortexkit } en ese equipo.
    *[other] Este chat necesita una versión más reciente de { -cortexkit }. Para leerlo, actualiza { -cortexkit } en { $computer }.
}
send_sending = Enviando…
send_queued = En espera: se enviará cuando { $recipient } termine este turno
send_unconfirmed = Puede que no haya llegado
send_failed = No se pudo enviar
withdraw_asking = Recuperando el mensaje…
withdraw_checking = Comprobando si se recuperó el mensaje…
withdraw_delivered = Demasiado tarde: el mensaje ya se entregó.
withdraw_removed = Mensaje recuperado
withdraw_unsupported = En este chat no se puede recuperar el mensaje.
withdraw_unavailable = El mensaje sigue en espera. Inténtalo de nuevo.
withdraw_not_saved = No se pudo guardar el cambio. El mensaje sigue en espera.
edit_message = Editar
delete_message = Eliminar
resend_message = Enviar de nuevo
not_deleted = No se eliminó: { $reason }
program_switched_off = El programa de este chat estaba desactivado.
account_limited = Las cuentas para modelos de este Fonso habían alcanzado su límite cuando le llegó el turno.
no_chosen_account = No se pudo elegir ninguna cuenta para modelos cuando le llegó el turno a este Fonso.
account_busy = La cuenta para modelos de este Fonso estaba ocupada con otras respuestas cuando le llegó el turno.
no_allowed_account = No hay ninguna cuenta para modelos que este Fonso pueda usar.
not_checked = Una parte de { -cortexkit } no pudo comprobar tu mensaje.
vault_unreachable = No se pudo conectar con la «{ -credential-vault }» del equipo del Fonso.
attachment_unreadable = El programa anfitrión del Fonso no puede leer un archivo de este mensaje.
host_setup = El programa anfitrión del Fonso no está bien configurado.
host_version = El programa anfitrión del Fonso usa una versión no compatible.
host_policy = Una norma del programa anfitrión del Fonso no permite este mensaje.
host_handover = El programa anfitrión de este Fonso no volvió a tiempo.
runner_restarting = Este Fonso se estaba reiniciando y no volvió a tiempo.
session_moving = Este Fonso todavía se estaba trasladando o cambiando de programa.
message_withdrawn = Se retiró antes de llegar a este Fonso.
message_superseded = Otro mensaje ocupó su lugar.
message_expired = Pasó demasiado tiempo en espera de entrega.
steering_expired = El turno al que iba dirigido terminó antes.
session_ended = El chat terminó antes de que se entregara.
file_gone = Uno de los archivos del mensaje ya no está.
from_your_call = De tu llamada
said_on_call = Dicho en una llamada
on_ask = En una pregunta
form_answered = Preguntas respondidas: { NUMBER($answered) } de { NUMBER($total) }
ask_name_missing = Una pregunta
ask_filed = Preguntó
ask_part_count = { $count ->
    [one] { NUMBER($count) } pregunta
    [many] { NUMBER($count) } de preguntas
   *[other] { NUMBER($count) } preguntas
}
another_session = Otro chat
ask_not_filed = No se registró
sender_unknown = Remitente desconocido
mail_arrived = { $count ->
    [one] { NUMBER($count) } correo nuevo para { $address }
    *[other] { NUMBER($count) } correos nuevos para { $address }
}

room_posts = { $count ->
    [one] { NUMBER($count) } mensaje
    [many] { NUMBER($count) } de mensajes
   *[other] { NUMBER($count) } mensajes
}
ask_no_answer = Sin respuesta
ask_default_applied = Se aplicó la opción predeterminada.
elapsed_so_far = { $duration } hasta ahora
command_printed = Mostró «{ $output }»
watch_matched = Apareció el texto esperado
still_running = Todavía en curso
command_ended = Terminó
notice_sent = Ha enviado un aviso
command_exit = Código de salida { $code }
file_size_bytes = { $number } B
file_size_kilobytes = { $number } KB
file_size_megabytes = { $number } MB
worker_running = En curso
worker_pending = Pendiente
worker_failed = Falló
worker_stopped = Detenido
