app_too_old = Para esto hace falta una versión más reciente de Alfonso.
    .help = Actualiza Alfonso y vuelve a intentarlo.
approvals_unavailable = { $computer ->
        [here] En este momento no se puede aprobar nada. Tus permisos se quedan como están.
        [unnamed] En este momento no se puede aprobar nada en ese equipo. Tus permisos se quedan como están.
       *[other] En este momento no se puede aprobar nada en { $computer }. Tus permisos se quedan como están.
    }
database_open_to_others = { $folder ->
        [missing] Otras personas con una cuenta en el equipo pueden leer los datos de «{ -approvals }».
       *[other] Otras personas con una cuenta en el equipo pueden leer los datos de «{ -approvals }» en { $folder }.
    }
    .help = Cambia los permisos de la carpeta con estos datos para que solo tú puedas abrirla.
modules_unknown = «{ -approvals }» no pudo averiguar qué partes de CortexKit hay.
    .help = Vuelve a intentarlo en un momento.
never_started = «{ -approvals }» aún no se ha iniciado nunca, así que no hay nada que comprobar.
not_verified = No se ha cambiado nada, porque no se terminó de verificar que eres tú.
    .help = Vuelve a intentarlo.
permission_too_large = Este permiso no se puede confirmar. Es demasiado largo o ha reemplazado demasiados permisos anteriores.
    .help = Revócalo y vuelve a permitirlo, si puedes con menos contenido.
permissions_expired = { $count ->
        [one] Un permiso para tus otros equipos caducó antes de poder enviarse.
        [many] { $count } de permisos para tus otros equipos caducaron antes de poder enviarse.
       *[other] { $count } permisos para tus otros equipos caducaron antes de poder enviarse.
    }
    .help = Asegúrate de que esos equipos estén conectados y vuelve a permitirlo cuando se te pregunte.
removals_waiting = { $count ->
        [one] Hace más de seis días que revocaste un permiso, pero «{ $module }» aún no lo ha confirmado. Hasta entonces, es posible que siga usando ese permiso.
        [many] Hace más de seis días que revocaste { $count } de permisos, pero «{ $module }» aún no lo ha confirmado. Hasta entonces, es posible que siga usando esos permisos.
       *[other] Hace más de seis días que revocaste { $count } permisos, pero «{ $module }» aún no lo ha confirmado. Hasta entonces, es posible que siga usando esos permisos.
    }
    .help = Inicia «{ $module }» o, si ya está en marcha, reinícialo. Si lo desinstalaste, no tienes que hacer nada.
settings_unreadable = «{ -approvals }» no puede leer sus ajustes. Mientras siga así, también tendrás que verificar que eres tú en las aprobaciones cotidianas.
    .help = Revisa los ajustes de «{ -approvals }».
too_many_permissions = Son demasiados permisos para confirmarlos a la vez.
    .help = Elige menos.
