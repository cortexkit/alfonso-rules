account_gone = Esta cuenta ya no está disponible.
address_not_allowed = La dirección de { $provider } en los ajustes no se puede usar.
    .help = Corrígela. { $computer ->
        [here] Una dirección fuera de este equipo debe empezar por https://
        [unnamed] Una dirección fuera de ese equipo debe empezar por https://
       *[other] Una dirección fuera de { $computer } debe empezar por https://
    }
answer_not_understood = { $company } respondió de una forma que la versión en uso de «{ -usage-limits }» no puede leer.
    .help = Actualiza «{ -usage-limits }».
failed_inside = Se produjo un error en «{ -usage-limits }», así que las cifras pueden ser incorrectas.
    .help = { -cortexkit } reinicia esa parte automáticamente.
internal_fault = «{ -usage-limits }» no pudo leer esta cuenta. Se volverá a intentar automáticamente.
key_lacks_right = Esta clave de API de { $provider } no tiene permiso para leer los límites.
    .help = Dale ese permiso en { $provider } o guarda otra clave.
key_refused = { $company } no acepta esta clave de API.
    .help = Guarda una clave nueva.
key_unreadable = La clave de API guardada para { $provider } no se puede usar. Quizá se pegó otra cosa.
    .help = Vuelve a guardar la clave.
kind_needed = Esta cuenta tiene varios tipos de restablecimientos guardados.
    .help = Elige cuál quieres usar.
local_file_unreadable = El archivo de sesión de { $program } no se puede leer.
    .help = { $computer ->
        [here] Vuelve a iniciar sesión en { $program } en este equipo.
        [unnamed] Vuelve a iniciar sesión en { $program } en ese equipo.
       *[other] Vuelve a iniciar sesión en { $program } en { $computer }.
    }
local_login_ended = La sesión de { $provider } en { $program } ya no es válida.
    .help = { $computer ->
        [here] Vuelve a iniciar sesión en { $program } en este equipo.
        [unnamed] Vuelve a iniciar sesión en { $program } en ese equipo.
       *[other] Vuelve a iniciar sesión en { $program } en { $computer }.
    }
needs_owner = Esta cuenta no tiene permiso para ver la facturación de { $provider }.
    .help = Pídeselo a un propietario de la organización.
no_limits = { $company } no indica límites para esta cuenta.
no_recent_reading = No hay datos recientes de { $program }.
    .help = { $computer ->
        [here] Abre { $program } en este equipo.
        [unnamed] Abre { $program } en ese equipo.
       *[other] Abre { $program } en { $computer }.
    }
no_reset_left = A esta cuenta de { $provider } no le quedan restablecimientos guardados.
not_from_here = Los restablecimientos guardados solo se pueden usar en Alfonso.
not_set_up = No hay ninguna sesión ni ninguna clave de API guardada para { $provider }.
old_settings_file = Todavía hay un archivo de ajustes de una versión antigua. Ya no se usa.
    .help = Puedes eliminarlo.
payment_method_missing = { $company } pide primero un método de pago.
    .help = Añade uno en { $company }.
person_needed = Varias personas comparten este espacio de trabajo.
    .help = Elige de quién es el restablecimiento que quieres usar.
program_not_running = { $program } no está en marcha, así que no se pueden leer sus límites.
    .help = { $computer ->
        [here] Inicia { $program } en este equipo.
        [unnamed] Inicia { $program } en ese equipo.
       *[other] Inicia { $program } en { $computer }.
    }
provider_asks_to_wait = { $until ->
        [missing] { $company } no responderá a más solicitudes durante un rato.
       *[other] { $company } volverá a responder más adelante. Fin de la espera: { $until }.
    }
provider_has_a_fault = { $provider } tiene un problema en este momento.
provider_unreachable = No se puede conectar con { $provider } en este momento.
readings_stopped = No se han leído los límites desde entonces: { $since }.
    .help = Reinicia «{ -usage-limits }».
refused = { $company } se negó a mostrar los límites de esta cuenta.
reset_answer_missing = No llegó ninguna respuesta clara de { $company }.
reset_not_on_plan = { $company } no permite un restablecimiento guardado con el plan de esta cuenta. No se usó nada.
reset_not_recorded = El restablecimiento de { $provider } se usó, pero «{ -usage-limits }» no pudo anotarlo.
    .help = Mira la cuenta antes de usar otro.
reset_refused = { $company } se negó a usar el restablecimiento.
reset_used_recently = Hace poco se usó un restablecimiento guardado en esta cuenta. { $until ->
        [missing] Espera un poco antes del siguiente.
       *[other] Próximo restablecimiento posible: { $until }.
    }
resets_held_back = No se usa ningún restablecimiento guardado automáticamente, porque un ajuste no se puede leer.
    .help = Corrige los ajustes de «{ -usage-limits }».
settings_incomplete = { $setting ->
        [missing] Falta un ajuste para { $provider }.
       *[other] Falta el ajuste { $setting } para { $provider }.
    }
    .help = Añádelo.
sign_in_ended = La sesión de { $provider } ya no es válida.
    .help = Vuelve a iniciar sesión.
vault_locked = La «{ -credential-vault }» está bloqueada, así que faltan datos sobre los límites o no están al día.
    .help = Desbloquéala.
vault_no_access = La «{ -credential-vault }» no deja que «{ -usage-limits }» lea ninguna sesión.
    .help = Revisa los permisos de «{ -usage-limits }».
vault_refused = La «{ -credential-vault }» no entrega lo que está guardado para { $provider }.
    .help = Vuelve a iniciar sesión o vuelve a guardar la clave de API.
vault_silent = La «{ -credential-vault }» no responde, así que faltan datos sobre los límites o no están al día.
web_login_ended = La sesión web de { $provider } ya no es válida.
    .help = Inicia sesión en su sitio web y vuelve a guardar la sesión.
workspace_closed = Este espacio de trabajo de { $provider } está cerrado.
    .help = Quita su sesión.
