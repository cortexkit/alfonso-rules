certificate_expired = { $host ->
        [missing] El certificado de un servidor ha caducado o aún no es válido.
       *[other] El certificado de { $host } ha caducado o aún no es válido.
    }
    .help = { $computer ->
        [here] Comprueba que la fecha y la hora de este equipo sean correctas. Si lo son, quien administra el servidor tiene que sustituir el certificado.
        [unnamed] Comprueba que la fecha y la hora de ese equipo sean correctas. Si lo son, quien administra el servidor tiene que sustituir el certificado.
       *[other] Comprueba que la fecha y la hora de { $computer } sean correctas. Si lo son, quien administra el servidor tiene que sustituir el certificado.
    }
certificate_not_trusted = { $host ->
        [missing] El equipo no confía en el certificado de un servidor, así que no hay conexión.
       *[other] El equipo no confía en el certificado de { $host }, así que no hay conexión.
    }
    .help = { $computer ->
        [here] Si tu red o un antivirus inspecciona las conexiones, este equipo también tiene que confiar en su certificado. Puede configurarlo quien administra tu red.
        [unnamed] Si tu red o un antivirus inspecciona las conexiones, ese equipo también tiene que confiar en su certificado. Puede configurarlo quien administra tu red.
       *[other] Si tu red o un antivirus inspecciona las conexiones, { $computer } también tiene que confiar en su certificado. Puede configurarlo quien administra tu red.
    }
certificate_wrong_address = { $host ->
        [missing] El certificado de un servidor es para otra dirección.
       *[other] El certificado de { $host } es para otra dirección.
    }
    .help = Comprueba la dirección. Si es correcta, quien administra el servidor tiene que corregir el certificado.
no_secure_connection = { $host ->
        [missing] No se pudo establecer una conexión segura.
       *[other] No se pudo establecer una conexión segura con { $host }.
    }
    .help = Comprueba la conexión a internet y vuelve a intentar lo que estabas haciendo.
proxy_needs_sign_in = { $host ->
        [missing] El proxy de tu red pide iniciar sesión, así que no hay conexión.
       *[other] El proxy { $host } pide iniciar sesión, así que no hay conexión.
    }
    .help = Comprueba el nombre y la contraseña en los ajustes del proxy o pregúntale a quien administra tu red.
proxy_not_usable = { $host ->
        [missing] { -cortexkit } no puede usar el ajuste de proxy que está guardado.
       *[other] { -cortexkit } no puede usar el ajuste que está guardado para el proxy { $host }.
    }
    .help = Revisa los ajustes del proxy o pregúntale a quien administra tu red.
proxy_refused = { $host ->
        [missing] El proxy de tu red no deja pasar esta conexión.
       *[other] El proxy { $host } no deja pasar esta conexión.
    }
    .help = Pídele a quien administra tu red que lo permita.
proxy_unreachable = { $host ->
        [missing] El proxy de tu red no responde, así que no hay conexión.
       *[other] El proxy { $host } no responde, así que no hay conexión.
    }
    .help = Comprueba su dirección en los ajustes del proxy o pregúntale a quien administra tu red.
