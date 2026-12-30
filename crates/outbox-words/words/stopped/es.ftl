stop_title = No se pudo enviar

stop_not_reached = No llegó a { $recipient }

stop_not_reached_sender_unknown = No llegó al chat

stop_not_reached_room = { $room ->
     [missing] No llegó a la sala
    *[other] No llegó a { $room }
}

stop_maybe = Puede que no haya llegado

stop_maybe_text = { $computer ->
     [here] Puede que este equipo ya tenga este mensaje. Desaparecerá de aquí cuando el equipo confirme que llegó.
     [unnamed] Puede que ese equipo ya tenga este mensaje. Desaparecerá de aquí cuando el equipo confirme que llegó.
    *[other] Puede que { $computer } ya tenga este mensaje. Desaparecerá de aquí cuando el equipo confirme que llegó.
}

stop_busy_account = La cuenta del Fonso estaba ocupada con otras respuestas.

stop_no_account_now = Ninguna cuenta pudo procesar este mensaje.

stop_busy = { $computer ->
     [here] Un servicio de este equipo se estaba iniciando o estaba ocupado.
     [unnamed] Un servicio de ese equipo se estaba iniciando o estaba ocupado.
    *[other] Un servicio de { $computer } se estaba iniciando o estaba ocupado.
}

stop_models_unchecked = { $computer ->
     [here] Este equipo no pudo comprobar la lista de modelos de IA.
     [unnamed] Ese equipo no pudo comprobar la lista de modelos de IA.
    *[other] { $computer } no pudo comprobar la lista de modelos de IA.
}

stop_models_changed = La lista de modelos de IA cambió antes de que se enviara este mensaje.

stop_until = { $reason } Puedes enviar el mensaje de nuevo después de esta hora: { $time }.

stop_taken_back = Mensaje recuperado

stop_taken_back_text = No llegará a { $recipient }. El texto y los archivos siguen aquí.

stop_too_long = { WORDS($device, -this-device-first) } no pudo enviarlo durante una semana y ha dejado de intentarlo. Puedes enviarlo de nuevo.

stop_moved = { $recipient } se trasladó a otro equipo con el que { WORDS($device, -this-device) } no puede conectarse.

stop_not_there = { $computer ->
     [here] { $recipient } ya no está en este equipo.
     [unnamed] { $recipient } ya no está en ese equipo.
    *[other] { $recipient } ya no está en { $computer }.
}

stop_not_paired = El equipo ya no está vinculado

stop_not_paired_text = Este mensaje iba a un equipo que ya no está vinculado con { WORDS($device, -this-device) }. Edítalo para enviarlo de nuevo o elimínalo.

stop_not_running = { $recipient } ya no está en funcionamiento.

stop_paused = { $recipient } está en pausa.

stop_spending_placement_changed = La comprobación del gasto era para otra clave de API u otro coste. Envía el mensaje de nuevo para comprobar el coste actual.

stop_spend_check_unavailable = No se pudieron comprobar tus gastos, así que esto no se envió.

stop_no_program = { $program ->
     [missing] { $computer ->
             [here] El programa de este chat no está instalado en este equipo. Instálalo y envía el mensaje de nuevo.
             [unnamed] El programa de este chat no está instalado en ese equipo. Instálalo y envía el mensaje de nuevo.
            *[other] El programa de este chat no está instalado en { $computer }. Instálalo y envía el mensaje de nuevo.
        }
    *[other] { $computer ->
             [here] { $program } no está instalado en este equipo. Instálalo y envía el mensaje de nuevo.
             [unnamed] { $program } no está instalado en ese equipo. Instálalo y envía el mensaje de nuevo.
            *[other] { $program } no está instalado en { $computer }. Instálalo y envía el mensaje de nuevo.
        }
}

stop_program_switched_off = { $program ->
     [missing] { $computer ->
             [here] El programa de este chat está desactivado en este equipo. Actívalo y envía el mensaje de nuevo.
             [unnamed] El programa de este chat está desactivado en ese equipo. Actívalo y envía el mensaje de nuevo.
            *[other] El programa de este chat está desactivado en { $computer }. Actívalo y envía el mensaje de nuevo.
        }
    *[other] { $computer ->
             [here] { $program } está desactivado en este equipo. Actívalo y envía el mensaje de nuevo.
             [unnamed] { $program } está desactivado en ese equipo. Actívalo y envía el mensaje de nuevo.
            *[other] { $program } está desactivado en { $computer }. Actívalo y envía el mensaje de nuevo.
        }
}

stop_program_broken = { $program ->
     [missing] { $computer ->
             [here] El programa de este chat no funciona en este equipo. Repáralo y envía el mensaje de nuevo.
             [unnamed] El programa de este chat no funciona en ese equipo. Repáralo y envía el mensaje de nuevo.
            *[other] El programa de este chat no funciona en { $computer }. Repáralo y envía el mensaje de nuevo.
        }
    *[other] { $computer ->
             [here] { $program } no funciona en este equipo. Repáralo y envía el mensaje de nuevo.
             [unnamed] { $program } no funciona en ese equipo. Repáralo y envía el mensaje de nuevo.
            *[other] { $program } no funciona en { $computer }. Repáralo y envía el mensaje de nuevo.
        }
}

stop_no_folder = { $path ->
     [missing] La carpeta de este chat ya no está. Vuelve a ponerla en su sitio y envía el mensaje de nuevo.
    *[other] Este chat trabaja en { $path }, y esa carpeta ya no está. Vuelve a ponerla en su sitio y envía el mensaje de nuevo.
}

stop_vault = { $computer ->
     [here] No se pudo conectar a tiempo con la «{ -credential-vault }» de este equipo.
     [unnamed] No se pudo conectar a tiempo con la «{ -credential-vault }» de ese equipo.
    *[other] No se pudo conectar a tiempo con la «{ -credential-vault }» de { $computer }.
}

stop_restarted = { $recipient } se estaba reiniciando y no volvió a tiempo.

stop_host_file = El programa del Fonso no puede leer un archivo de este mensaje.

stop_host_setup = El programa del Fonso no está bien configurado.

stop_host_version = El programa del Fonso usa una versión no compatible.

stop_host_policy = Una norma del programa del Fonso no permite este mensaje.

stop_host_other = El programa en el que funciona { $recipient } rechazó el mensaje.

stop_archived = { $recipient } se archivó.

stop_released = Este chat se está cerrando. Ya no acepta mensajes nuevos.

stop_released_at = Este chat se está cerrando y no admite mensajes nuevos. Eliminación: { $time }.

stop_not_allowed = { $computer ->
     [here] Este equipo no permite que Alfonso envíe mensajes a este Fonso.
     [unnamed] Ese equipo no permite que { WORDS($device, -this-device) } envíe mensajes a este Fonso.
    *[other] { $computer } no permite que { WORDS($device, -this-device) } envíe mensajes a este Fonso.
}

stop_not_allowed_room = No tienes permiso para hacer eso aquí.

stop_runner = El programa de este Fonso rechazó el mensaje.

stop_invalid = { $computer ->
     [here] Este equipo no pudo aceptar el texto o los archivos adjuntos de este mensaje.
     [unnamed] Ese equipo no pudo aceptar el texto o los archivos adjuntos de este mensaje.
    *[other] { $computer } no pudo aceptar el texto o los archivos adjuntos de este mensaje.
}

stop_too_large = Mensaje demasiado grande

stop_too_large_text = Este mensaje es demasiado grande para enviarlo. Acórtalo o quita un archivo adjunto.

message_too_long = { $computer ->
     [here] Demasiado largo: { $size }. Este equipo admite { $most } como máximo. Guarda el texto en un archivo y adjúntalo.
     [unnamed] Demasiado largo: { $size }. Ese equipo admite { $most } como máximo. Guarda el texto en un archivo y adjúntalo.
    *[other] Demasiado largo: { $size }. { $computer } admite { $most } como máximo. Guarda el texto en un archivo y adjúntalo.
}

stop_conflict = { $computer ->
     [here] Este equipo rechazó este mensaje porque ya lo tiene con otro texto u otros archivos adjuntos. Edítalo para enviarlo como un mensaje nuevo.
     [unnamed] Ese equipo rechazó este mensaje porque ya lo tiene con otro texto u otros archivos adjuntos. Edítalo para enviarlo como un mensaje nuevo.
    *[other] { $computer } rechazó este mensaje porque ya lo tiene con otro texto u otros archivos adjuntos. Edítalo para enviarlo como un mensaje nuevo.
}

stop_files = Archivo adjunto no aceptado

stop_files_text = { $computer ->
     [here] Este equipo rechazó un archivo adjunto.
     [unnamed] Ese equipo rechazó un archivo adjunto.
    *[other] { $computer } rechazó un archivo adjunto.
}

stop_file_too_large = Archivo demasiado grande

stop_file_too_large_text = Un archivo adjunto es demasiado grande.

stop_file_too_large_limit = { $computer ->
     [here] Este equipo acepta archivos de hasta { $size }.
     [unnamed] Ese equipo acepta archivos de hasta { $size }.
    *[other] { $computer } acepta archivos de hasta { $size }.
}

stop_file_no_space = { $computer ->
     [here] Este equipo no tiene espacio suficiente para el archivo.
     [unnamed] Ese equipo no tiene espacio suficiente para el archivo.
    *[other] { $computer } no tiene espacio suficiente para el archivo.
}

stop_file_not_taken = El modelo no puede leer este tipo de archivo y el chat no tiene una carpeta de proyecto donde guardarlo.

stop_file_damaged = El archivo llegó dañado varias veces. Vuelve a añadirlo antes de enviar.

stop_file_lost = { $computer ->
     [here] Este equipo ya no tenía el archivo cuando llegó el mensaje. Envía el mensaje de nuevo.
     [unnamed] Ese equipo ya no tenía el archivo cuando llegó el mensaje. Envía el mensaje de nuevo.
    *[other] { $computer } ya no tenía el archivo cuando llegó el mensaje. Envía el mensaje de nuevo.
}

stop_file_not_permitted = { $computer ->
     [here] Este equipo no tiene permiso para guardar archivos en la carpeta del proyecto. Concede primero el permiso para este proyecto.
     [unnamed] Ese equipo no tiene permiso para guardar archivos en la carpeta del proyecto. Concede primero el permiso para este proyecto.
    *[other] { $computer } no tiene permiso para guardar archivos en la carpeta del proyecto. Concede primero el permiso para este proyecto.
}

stop_file_folder_changed = El proyecto tiene ahora otra carpeta. Vuelve a añadir el archivo antes de enviar.

stop_file_folder_unsafe = { $computer ->
     [here] Este equipo no guarda archivos en la carpeta del proyecto, porque la carpeta no es segura.
     [unnamed] Ese equipo no guarda archivos en la carpeta del proyecto, porque la carpeta no es segura.
    *[other] { $computer } no guarda archivos en la carpeta del proyecto, porque la carpeta no es segura.
}

stop_file_gone = Archivo adjunto perdido

stop_file_gone_text = El archivo ya no está en { WORDS($device, -this-device) }. Vuelve a añadirlo antes de enviar.

stop_too_many_files = Demasiados archivos

stop_too_many_files_text = Este mensaje tiene demasiadas fotos o archivos para este modelo. Quita algunos y envíalo de nuevo.

stop_files_too_large = Archivos demasiado grandes

stop_files_too_large_text = Los archivos juntos son demasiado grandes. Quita algunos y envía el mensaje de nuevo.

stop_files_too_large_limit = Los archivos juntos pueden ocupar { $size } como máximo. Quita algunos y envía el mensaje de nuevo.

stop_room_closed = { $room ->
     [missing] La sala se ha cerrado.
    *[other] { $room } se ha cerrado.
}

stop_not_in_room = { $room ->
     [missing] Ya no estás en esta sala.
    *[other] Ya no estás en { $room }.
}

stop_unknown = { $computer ->
     [here] Este equipo rechazó este mensaje.
     [unnamed] Ese equipo rechazó este mensaje.
    *[other] { $computer } rechazó este mensaje.
}

stop_model_gone = { $model ->
     [missing] El modelo de este Fonso ya no está disponible. Elige otro modelo y envía el mensaje de nuevo.
    *[other] { $computer ->
             [here] { $model } ya no está disponible en este equipo. Elige otro modelo y envía el mensaje de nuevo.
             [unnamed] { $model } ya no está disponible en ese equipo. Elige otro modelo y envía el mensaje de nuevo.
            *[other] { $model } ya no está disponible en { $computer }. Elige otro modelo y envía el mensaje de nuevo.
        }
}

stop_model_no_sign_in = { $provider ->
     [missing] { $computer ->
             [here] No queda ninguna clave de API ni sesión para el modelo de este Fonso. Añade una en este equipo o elige otro modelo, y envía el mensaje de nuevo.
             [unnamed] No queda ninguna clave de API ni sesión para el modelo de este Fonso. Añade una en ese equipo o elige otro modelo, y envía el mensaje de nuevo.
            *[other] No queda ninguna clave de API ni sesión para el modelo de este Fonso. Añade una en { $computer } o elige otro modelo, y envía el mensaje de nuevo.
        }
    *[other] { $computer ->
             [here] En este equipo no queda ninguna clave de API ni sesión de { $provider }. Añade una aquí o elige otro modelo, y envía el mensaje de nuevo.
             [unnamed] En ese equipo no queda ninguna clave de API ni sesión de { $provider }. Añade una allí o elige otro modelo, y envía el mensaje de nuevo.
            *[other] En { $computer } no queda ninguna clave de API ni sesión de { $provider }. Añade una allí o elige otro modelo, y envía el mensaje de nuevo.
        }
}
