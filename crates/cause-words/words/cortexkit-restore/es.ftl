folder_unreadable = Los datos de esta parte que se trajeron de la copia de seguridad no se pueden leer. Por eso no se han reemplazado los que hay en el equipo.
    .help = Vuelve a iniciar la restauración de tus datos. Así se traerán otra vez de la copia de seguridad.
here_unreadable = { $computer ->
        [here] En este equipo ya hay datos de esta parte, pero no se pueden leer. Por eso no se han reemplazado.
        [unnamed] En ese equipo ya hay datos de esta parte, pero no se pueden leer. Por eso no se han reemplazado.
       *[other] En { $computer } ya hay datos de esta parte, pero no se pueden leer. Por eso no se han reemplazado.
    }
    .help = Deja que { -cortexkit } se revise a sí mismo para saber cuál es el problema.
in_use = Los datos de esta parte todavía están en uso, así que no se han reemplazado.
    .help = Vuelve a intentarlo en un momento.
no_destination = { -cortexkit } no sabe dónde van los datos de esta parte que hay en la copia de seguridad, así que no se ha reemplazado nada de esta parte. El error es nuestro, no tuyo.
    .help = Envía un informe de diagnóstico para que se pueda encontrar la causa.
no_room = No hay suficiente espacio libre en el disco para los datos de esta parte que hay en la copia de seguridad.
    .help = { $needs_bytes ->
        [missing] Libera espacio y vuelve a intentarlo.
       *[other] { $free_bytes ->
            [missing] Hacen falta { $needs_bytes }. Libera espacio y vuelve a intentarlo.
           *[other] Hacen falta { $needs_bytes } y quedan { $free_bytes }. Libera espacio y vuelve a intentarlo.
        }
    }
other_module = Lo que vino de la copia de seguridad es de otra parte de { -cortexkit }, así que no se ha usado. El error es nuestro, no tuyo.
    .help = Envía un informe de diagnóstico para que se pueda encontrar la causa.
plan_changed = { $computer ->
        [here] Algo ha cambiado en este equipo desde que confirmaste lo que se iba a eliminar. Por eso no se han eliminado los datos de esta parte.
        [unnamed] Algo ha cambiado en ese equipo desde que confirmaste lo que se iba a eliminar. Por eso no se han eliminado los datos de esta parte.
       *[other] Algo ha cambiado en { $computer } desde que confirmaste lo que se iba a eliminar. Por eso no se han eliminado los datos de esta parte.
    }
    .help = Mira lo que se eliminaría ahora y confírmalo otra vez si no necesitas nada de eso.
run_unknown = { -cortexkit } no encuentra la restauración a la que pertenece este paso, así que no se ha reemplazado nada de esta parte. El error es nuestro, no tuyo.
    .help = Envía un informe de diagnóstico para que se pueda encontrar la causa.
undelivered = { $computer ->
        [here] { $module ->
            [missing] { $to_computer ->
                [missing] En este equipo hay algo pendiente de enviar a otra parte de { -cortexkit } o a otro equipo. Para que no se pierda, no se ha reemplazado nada.
                [unnamed] En este equipo hay algo pendiente de enviar al otro equipo. Para que no se pierda, no se ha reemplazado nada.
               *[other] En este equipo hay algo pendiente de enviar a { $to_computer }. Para que no se pierda, no se ha reemplazado nada.
            }
           *[other] En este equipo hay algo pendiente de enviar a «{ $module }». Para que no se pierda, no se ha reemplazado nada.
        }
        [unnamed] { $module ->
            [missing] { $to_computer ->
                [missing] En ese equipo hay algo pendiente de enviar a otra parte de { -cortexkit } o a otro equipo. Para que no se pierda, no se ha reemplazado nada.
                [unnamed] En ese equipo hay algo pendiente de enviar al otro equipo. Para que no se pierda, no se ha reemplazado nada.
               *[other] En ese equipo hay algo pendiente de enviar a { $to_computer }. Para que no se pierda, no se ha reemplazado nada.
            }
           *[other] En ese equipo hay algo pendiente de enviar a «{ $module }». Para que no se pierda, no se ha reemplazado nada.
        }
       *[other] { $module ->
            [missing] { $to_computer ->
                [missing] En { $computer } hay algo pendiente de enviar a otra parte de { -cortexkit } o a otro equipo. Para que no se pierda, no se ha reemplazado nada.
                [unnamed] En { $computer } hay algo pendiente de enviar al otro equipo. Para que no se pierda, no se ha reemplazado nada.
               *[other] En { $computer } hay algo pendiente de enviar a { $to_computer }. Para que no se pierda, no se ha reemplazado nada.
            }
           *[other] En { $computer } hay algo pendiente de enviar a «{ $module }». Para que no se pierda, no se ha reemplazado nada.
        }
    }
    .help = No se perderá nada por esperar. Vuelve a intentar la restauración cuando haya llegado a su destino.
update_required = { $computer ->
        [here] La copia de seguridad viene de una versión de { -cortexkit } más reciente que la de este equipo, así que estos datos aún no se pueden restaurar.
        [unnamed] La copia de seguridad viene de una versión de { -cortexkit } más reciente que la de ese equipo, así que estos datos aún no se pueden restaurar.
       *[other] La copia de seguridad viene de una versión de { -cortexkit } más reciente que la de { $computer }, así que estos datos aún no se pueden restaurar.
    }
    .help = Mira si hay actualizaciones.
would_delete = { $computer ->
        [here] En este equipo hay datos de esta parte que se eliminarían, y aún no lo has confirmado. Por eso no se han eliminado.
        [unnamed] En ese equipo hay datos de esta parte que se eliminarían, y aún no lo has confirmado. Por eso no se han eliminado.
       *[other] En { $computer } hay datos de esta parte que se eliminarían, y aún no lo has confirmado. Por eso no se han eliminado.
    }
    .help = Mira lo que se eliminaría y confírmalo si ya no necesitas nada de eso.
