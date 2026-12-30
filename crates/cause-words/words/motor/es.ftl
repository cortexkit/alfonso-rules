account_not_enabled = Esta cuenta no tiene acceso a «{ -remote-builds }».
    .help = Inicia sesión con una cuenta que tenga acceso.
account_permission_missing = «{ -remote-builds }» no tiene permiso para usar tu cuenta de { -cortexkit }.
    .help = Comprueba la instalación de «{ -remote-builds }».
account_unavailable = El servicio de cuentas no pudo confirmar tu sesión para «{ -remote-builds }».
    .help = Comprueba la conexión de red. «{ -remote-builds }» lo seguirá intentando.
build_service_unavailable = El servicio de compilación no está disponible, así que no se pudo comprobar tu cuenta. La comprobación fallida no detiene las compilaciones que ya están en marcha.
    .help = Comprueba la conexión de red. «{ -remote-builds }» lo seguirá intentando.
checking_sign_in = «{ -remote-builds }» está comprobando tu sesión. Esta comprobación no detiene las compilaciones que ya están en marcha.
clock_behind = { $computer ->
        [here] No se pueden iniciar compilaciones nuevas porque el reloj de este equipo va atrasado.
        [unnamed] No se pueden iniciar compilaciones nuevas porque el reloj de un equipo va atrasado.
       *[other] No se pueden iniciar compilaciones nuevas porque el reloj de { $computer } va atrasado.
    }
    .help = Pon bien la fecha y la hora.
job_records_kept = «{ -remote-builds }» empezó un nuevo historial de compilaciones porque faltaba el archivo principal.
    .help = { $folder ->
        [missing] Los demás archivos están en una carpeta aparte, dentro de la carpeta de datos de «{ -remote-builds }». Consérvalos si necesitas los registros anteriores.
       *[other] Los demás archivos están en la carpeta { $folder }, dentro de la carpeta de datos de «{ -remote-builds }». Consérvalos si necesitas los registros anteriores.
    }
job_store_missing = Falta el archivo principal del historial de compilaciones.
    .help = La próxima vez que se inicie, «{ -remote-builds }» guardará los demás archivos en una carpeta aparte y empezará un historial nuevo. Las compilaciones anteriores no estarán en el historial nuevo.
job_store_newer = El historial de compilaciones se guardó con una versión más reciente de «{ -remote-builds }». La versión en uso no puede abrirlo.
    .help = Actualiza «{ -remote-builds }».
job_store_not_created = { $computer ->
        [here] En este equipo aún no hay ningún historial de compilaciones que comprobar.
        [unnamed] En ese equipo aún no hay ningún historial de compilaciones que comprobar.
       *[other] En { $computer } aún no hay ningún historial de compilaciones que comprobar.
    }
job_store_unreadable = «{ -remote-builds }» no puede iniciarse porque no puede leer el historial de compilaciones.
    .help = Conserva los archivos. Prepara un informe de diagnóstico y revísalo antes de compartirlo.
low_disk_space = { $computer ->
        [here] En este equipo solo quedan { $free } para archivos de compilación. Es posible que fallen las subidas grandes.
        [unnamed] En un equipo solo quedan { $free } para archivos de compilación. Es posible que fallen las subidas grandes.
       *[other] En { $computer } solo quedan { $free } para archivos de compilación. Es posible que fallen las subidas grandes.
    }
    .help = Libera espacio hasta que haya al menos { $minimum }.
module_not_ready = El servicio de «{ -remote-builds }» no está listo para iniciar compilaciones.
    .help = Espera un momento. Si sigue así, reinicia «{ -remote-builds }».
sign_in_required = Tienes que iniciar sesión en { -cortexkit } para iniciar compilaciones.
    .help = Inicia sesión para empezar compilaciones nuevas.
sign_in_unconfirmed = «{ -remote-builds }» no pudo confirmar tu sesión.
    .help = Comprueba la conexión de red y que tengas la sesión abierta en { -cortexkit }.
update_required = Los servidores de compilación ya no aceptan la versión en uso de «{ -remote-builds }».
    .help = Actualiza «{ -remote-builds }».
vault_locked = No se pueden iniciar compilaciones nuevas porque la bóveda no puede abrir la clave de la cuenta.
    .help = { $computer ->
        [here] Mira el estado de la bóveda en este equipo.
        [unnamed] Mira el estado de la bóveda en ese equipo.
       *[other] Mira el estado de la bóveda en { $computer }.
    }
