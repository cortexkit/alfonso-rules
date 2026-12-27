account_not_enabled = «{ -remote-builds }» no está disponible para esta cuenta.
    .help = Inicia sesión con una cuenta que tenga acceso.
account_unavailable = El servicio de cuentas no pudo confirmar tu sesión para «{ -remote-builds }».
    .help = Comprueba la conexión de red. «{ -remote-builds }» lo seguirá intentando.
build_service_unavailable = El servicio de compilación no está disponible. No se pueden iniciar compilaciones nuevas.
    .help = Comprueba la conexión de red. «{ -remote-builds }» seguirá intentando comprobar tu cuenta. Esta comprobación no detiene las compilaciones que ya están en marcha.
checking_sign_in = «{ -remote-builds }» está comprobando tu sesión.
    .help = Esta comprobación no detiene las compilaciones que ya están en marcha.
clock_behind = { $computer ->
        [here] No se pueden iniciar compilaciones nuevas porque el reloj de este equipo va atrasado.
        [unnamed] No se pueden iniciar compilaciones nuevas porque el reloj de un equipo va atrasado.
       *[other] No se pueden iniciar compilaciones nuevas porque el reloj de { $computer } va atrasado.
    }
    .help = Pon bien la fecha y la hora.
job_records_kept = «{ -remote-builds }» empezó un nuevo historial de compilaciones porque faltaba el archivo principal.
    .help = Los demás archivos están en la carpeta que indica el informe. Consérvalos si necesitas los registros anteriores.
job_store_missing = Falta el archivo principal del historial de compilaciones.
    .help = La próxima vez que se inicie, «{ -remote-builds }» guardará los demás archivos en una carpeta aparte y empezará un historial nuevo. Las compilaciones anteriores no estarán en el historial nuevo.
job_store_newer = El historial de compilaciones se guardó con una versión más reciente de «{ -remote-builds }». Esta versión no puede abrirlo.
    .help = Actualiza «{ -remote-builds }».
job_store_not_created = { $computer ->
        [here] En este equipo aún no hay ningún historial de compilaciones que comprobar.
        [unnamed] En ese equipo aún no hay ningún historial de compilaciones que comprobar.
       *[other] En { $computer } aún no hay ningún historial de compilaciones que comprobar.
    }
job_store_unreadable = «{ -remote-builds }» no puede iniciarse porque no puede leer el historial de compilaciones.
    .help = Conserva los archivos y envía un informe de diagnóstico al equipo de soporte.
low_disk_space = { $computer ->
        [here] En este equipo solo quedan { $free } para archivos de compilación. Es posible que fallen las subidas grandes.
        [unnamed] En un equipo solo quedan { $free } para archivos de compilación. Es posible que fallen las subidas grandes.
       *[other] En { $computer } solo quedan { $free } para archivos de compilación. Es posible que fallen las subidas grandes.
    }
    .help = Libera espacio hasta que haya al menos { $minimum }.
module_not_ready = «{ -remote-builds }» no está listo para iniciar compilaciones.
    .help = Espera un momento. Si sigue así, reinicia «{ -remote-builds }».
sign_in_required = Tienes que iniciar sesión en { -cortexkit } para iniciar compilaciones.
    .help = Inicia sesión para empezar compilaciones nuevas.
sign_in_unconfirmed = «{ -remote-builds }» no pudo confirmar tu sesión.
    .help = Comprueba la conexión de red y que tengas la sesión abierta en { -cortexkit }.
update_required = Los servidores de compilación ya no aceptan esta versión de «{ -remote-builds }».
    .help = Actualiza «{ -remote-builds }».
vault_locked = No se pueden iniciar compilaciones nuevas mientras la bóveda esté bloqueada.
    .help = Desbloquea la bóveda.
