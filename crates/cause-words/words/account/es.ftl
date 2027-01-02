account_deleted = Esta cuenta de CortexKit ya no existe.
account_deletion_pending = La eliminación de esta cuenta está pendiente.
    .help = Revisa la solicitud de eliminación antes de continuar.
account_key_mismatch = { $computer ->
        [here] Este equipo no reconoce la clave de firma de la cuenta.
        [unnamed] Un equipo no reconoce la clave de firma de la cuenta.
       *[other] { $computer } no reconoce la clave de firma de la cuenta.
    }
    .help = { $computer ->
        [here] Esto nunca ocurre por sí solo. No inicies sesión en este equipo y pide ayuda en cortexkit.io/support.
        [unnamed] Esto nunca ocurre por sí solo. No inicies sesión en ese equipo y pide ayuda en cortexkit.io/support.
       *[other] Esto nunca ocurre por sí solo. No inicies sesión en { $computer } y pide ayuda en cortexkit.io/support.
    }
account_key_unproven = { $computer ->
        [here] Este equipo no pudo comprobar si una respuesta venía realmente de CortexKit.
        [unnamed] Ese equipo no pudo comprobar si una respuesta venía realmente de CortexKit.
       *[other] { $computer } no pudo comprobar si una respuesta venía realmente de CortexKit.
    }
    .help = Vuelve a intentarlo. Puede deberse a la red de una empresa. Si vuelve a ocurrir, usa otra red.
account_mismatch = La sesión no es de la cuenta esperada.
    .help = Comprueba la cuenta y vuelve a iniciar sesión.
address_has_account = Esta dirección ya tiene una cuenta de CortexKit.
    .help = Inicia sesión del mismo modo que antes.
already_waiting = { $computer ->
        [here] Otra solicitud de este equipo sigue abierta.
        [unnamed] Otra solicitud de ese equipo sigue abierta.
       *[other] Otra solicitud de { $computer } sigue abierta.
    }
    .help = Revísala antes de empezar una nueva.
binding_pending = La conexión con GitHub aún se está confirmando.
    .help = Vuelve a intentarlo más tarde.
connected_devices_refused = { $computer ->
        [here] «{ -connected-devices }» no permitió añadir este equipo.
        [unnamed] «{ -connected-devices }» no permitió añadir ese equipo.
       *[other] «{ -connected-devices }» no permitió añadir { $computer }.
    }
    .help = { $computer ->
        [here] Para ver el motivo, vuelve a iniciar sesión en un terminal.
        [unnamed] Para ver el motivo, vuelve a iniciar sesión en un terminal de ese equipo.
       *[other] Para ver el motivo, vuelve a iniciar sesión en un terminal de { $computer }.
    }
connected_devices_unavailable = «{ -connected-devices }» no está listo o no respondió.
    .help = Espera un momento y vuelve a comprobar la conexión. Si sigue así, deja que CortexKit se revise a sí mismo.
credential_limit = Esta cuenta ha llegado a su límite de conexiones con GitHub.
    .help = Mira qué conexiones sigues usando.
enroll_limit = No hay sitio para otro equipo o teléfono conectado.
    .help = Quita un equipo o un teléfono que ya no uses y vuelve a iniciar sesión.
enrollment_cancelled = { $computer ->
        [here] La solicitud para añadir este equipo terminó sin aprobación.
        [unnamed] La solicitud para añadir un equipo terminó sin aprobación.
       *[other] La solicitud para añadir { $computer } terminó sin aprobación.
    }
    .help = Vuelve a iniciar sesión para empezar una solicitud nueva.
enrollment_cancelled_wait = { $computer ->
        [here] La solicitud para añadir este equipo terminó sin aprobación.
        [unnamed] La solicitud para añadir un equipo terminó sin aprobación.
       *[other] La solicitud para añadir { $computer } terminó sin aprobación.
    }
    .help = Vuelve a iniciar sesión cuando hayan pasado 24 horas desde que terminó la solicitud.
enrollment_cooldown = Una solicitud anterior se canceló o se rechazó.
    .help = Espera antes de volver a solicitar que el equipo se una a la cuenta.
enrollment_missing = { $computer ->
        [here] La cuenta ya no tiene la solicitud de este equipo.
        [unnamed] La cuenta ya no tiene la solicitud de ese equipo.
       *[other] La cuenta ya no tiene la solicitud de { $computer }.
    }
    .help = Vuelve a iniciar sesión para empezar una solicitud nueva.
github_not_linked = Tu cuenta de CortexKit no está vinculada a GitHub.
    .help = Vincula primero GitHub a tu cuenta.
github_unavailable = GitHub no está disponible en este momento.
    .help = Vuelve a intentarlo más tarde.
installation_not_authorized = Tu cuenta de GitHub no puede administrar esta organización.
    .help = Pídele a un propietario de la organización que la conecte.
invalid_machine_name = { $computer ->
        [here] El nombre de este equipo no se puede usar en tu cuenta.
        [unnamed] El nombre de ese equipo no se puede usar en tu cuenta.
       *[other] El nombre de { $computer } no se puede usar en tu cuenta.
    }
    .help = Cambia el nombre del equipo en los ajustes del sistema y vuelve a iniciar sesión.
key_limit = No hay sitio para otro equipo en tu cuenta de CortexKit.
    .help = Quita de tu cuenta un equipo que ya no uses y vuelve a iniciar sesión.
key_retired = { $computer ->
        [here] La cuenta ya no acepta la clave antigua de este equipo.
        [unnamed] La cuenta ya no acepta la clave antigua de ese equipo.
       *[other] La cuenta ya no acepta la clave antigua de { $computer }.
    }
    .help = Es posible que el equipo se haya quitado de la cuenta o que la cuenta se haya restablecido. Vuelve a iniciar sesión para obtener una clave nueva.
missing_machine_name = { $computer ->
        [here] Este equipo no tiene nombre.
        [unnamed] Un equipo no tiene nombre.
       *[other] En los ajustes del sistema de { $computer } falta el nombre del equipo.
    }
    .help = Ponle un nombre al equipo en los ajustes del sistema y vuelve a iniciar sesión.
nothing_to_resume = No hay ninguna solicitud guardada con la que continuar.
    .help = Inicia sesión desde el principio.
pair_reply_unconfirmed = { $computer ->
        [here] Es posible que ya se haya tramitado la solicitud para añadir este equipo.
        [unnamed] Es posible que ya se haya tramitado la solicitud para añadir un equipo.
       *[other] Es posible que ya se haya tramitado la solicitud para añadir { $computer }.
    }
    .help = Continúa con la solicitud guardada para ver qué pasó.
pair_request_held = { $computer ->
        [here] Tu solicitud para añadir este equipo está guardada, pero aún no se puede completar.
        [unnamed] Tu solicitud para añadir un equipo está guardada, pero aún no se puede completar.
       *[other] Tu solicitud para añadir { $computer } está guardada, pero aún no se puede completar.
    }
    .help = Revisa la solicitud antes de continuar con ella. Es posible que ya se haya tramitado.
rate_limited = El servicio de cuentas está recibiendo demasiadas solicitudes.
    .help = Espera un poco antes de continuar.
shared_permissions_declined = { $computer ->
        [here] Este equipo no se conectó a tu cuenta porque nadie confirmó que se debían conservar sus chats, proyectos, claves guardadas y permisos.
        [unnamed] Ese equipo no se conectó a tu cuenta porque nadie confirmó que se debían conservar sus chats, proyectos, claves guardadas y permisos.
       *[other] { $computer } no se conectó a tu cuenta porque nadie confirmó que se debían conservar sus chats, proyectos, claves guardadas y permisos.
    }
    .help = No se ha eliminado nada. Para conectar el equipo, vuelve a iniciar sesión.
signin_context_required = Esta sesión es demasiado antigua o no sirve para añadir un equipo.
    .help = Vuelve a iniciar sesión.
too_many_waiting = Hay demasiados dispositivos esperando para unirse a tu cuenta.
    .help = Aprueba o cancela una solicitud pendiente desde otro de tus equipos.
unsupported_method = { $computer ->
        [here] Con este método de inicio de sesión no se puede añadir este equipo.
        [unnamed] Con este método de inicio de sesión no se puede añadir un equipo.
       *[other] Con este método de inicio de sesión no se puede añadir { $computer }.
    }
    .help = Prueba con otro método de inicio de sesión que esté vinculado a tu cuenta.
vault_key_gone = { $computer ->
        [here] La clave de cuenta de este equipo ya no está en la bóveda.
        [unnamed] La clave de cuenta de ese equipo ya no está en la bóveda.
       *[other] La clave de cuenta de { $computer } ya no está en la bóveda.
    }
    .help = Vuelve a iniciar sesión.
