account_changed = { $computer ->
        [here] Este equipo ya no está en la cuenta donde se guardan sus copias de seguridad. Por eso ha dejado de hacerlas. Las copias anteriores siguen en esa cuenta.
        [unnamed] Ese equipo ya no está en la cuenta donde se guardan sus copias de seguridad. Por eso ha dejado de hacerlas. Las copias anteriores siguen en esa cuenta.
       *[other] El equipo { $computer } ya no está en la cuenta donde se guardan sus copias de seguridad. Por eso ha dejado de hacerlas. Las copias anteriores siguen en esa cuenta.
    }
    .short = Copias detenidas: fuera de la cuenta
    .help = Activa las copias de seguridad en la cuenta en la que está ahora el equipo. Si no está en ninguna, añádelo primero a una.

account_gone = { $computer ->
        [here] Se han eliminado la cuenta de copias de seguridad y sus copias en la nube. Este equipo ha dejado de hacer copias de seguridad.
        [unnamed] Se han eliminado la cuenta de copias de seguridad y sus copias en la nube. Ese equipo ha dejado de hacer copias de seguridad.
       *[other] Se han eliminado la cuenta de copias de seguridad y sus copias en la nube. El equipo { $computer } ha dejado de hacer copias de seguridad.
    }
    .short = Cuenta y copias en la nube eliminadas
    .help = No elimines tus archivos originales. Configura de nuevo las copias de seguridad para proteger los cambios nuevos.

account_not_confirmed = { $computer ->
        [here] Este equipo ha vuelto a la cuenta donde se guardan sus copias de seguridad, pero aún no tiene permiso para hacer más.
        [unnamed] Ese equipo ha vuelto a la cuenta donde se guardan sus copias de seguridad, pero aún no tiene permiso para hacer más.
       *[other] El equipo { $computer } ha vuelto a la cuenta donde se guardan sus copias de seguridad, pero aún no tiene permiso para hacer más.
    }
    .short = Copias de seguridad aún no permitidas
    .help = Si el equipo está pendiente de aprobación, apruébalo desde otro equipo o un teléfono de esa misma cuenta.

account_removal_unclear = Más de un equipo de esta copia de seguridad coincide con un equipo que se quitó de tu cuenta.
    .help = Revisa tus equipos y quita de la copia de seguridad el que corresponda.

archive_cleanup_pending = Se interrumpió una tarea con un archivo de respaldo. El equipo aún no ha terminado la limpieza.
    .short = Limpieza tras la tarea de archivo pendiente
    .help = El equipo volverá a intentarlo. No elimines ni muevas los archivos de respaldo.

archive_in_use = El archivo de respaldo está en uso.
    .help = Espera a que termine la otra tarea.

archive_not_found = El archivo de respaldo no está disponible.
    .help = Comprueba si el archivo sigue en el equipo.

archive_protection_unavailable = La protección solicitada para este archivo de respaldo no está disponible.

archive_ticket_unknown = Hay que volver a confirmar la contraseña de este archivo de respaldo.
    .help = Vuelve a introducir la contraseña.

archive_unreadable = No se ha podido abrir el archivo de respaldo.
    .help = No elimines el archivo. Comprueba que estás usando la cuenta o la contraseña correctas.

backup_cleanup_halted = La limpieza automática se ha detenido para proteger los datos de las copias de seguridad. El espacio en la nube podría agotarse.
    .short = Limpieza automática detenida
    .help = Comprueba el espacio disponible y ponte en contacto con el servicio de asistencia antes de eliminar nada.

backup_exclusion_refused = El equipo no ha podido aplicar una regla sobre qué dejar fuera de la copia de seguridad.
    .short = No se ha podido aplicar una regla de copia
    .help = Revisa las reglas de copia de seguridad de los datos afectados.

backup_files_left_out = { $computer ->
        [here] Algunos archivos han quedado fuera de la copia de seguridad. Puede que su contenido más reciente solo esté en este equipo.
        [unnamed] Algunos archivos han quedado fuera de la copia de seguridad. Puede que su contenido más reciente solo esté en ese equipo.
       *[other] Algunos archivos han quedado fuera de la copia de seguridad. Puede que su contenido más reciente solo esté en el equipo { $computer }.
    }
    .short = Algunos archivos no se han incluido
    .help = Revisa los archivos afectados antes de eliminar los originales.

backup_journal_large = La lista de archivos y cambios de esta copia de seguridad se acerca a su límite de tamaño.
    .short = Lista de la copia cerca del límite de tamaño
    .help = Revisa qué has seleccionado para la copia de seguridad antes de añadir más carpetas.

backup_list_rejected = Una parte de { -cortexkit } ha proporcionado una lista que no se ha podido usar para la copia de seguridad. Es posible que falten cambios recientes.
    .short = No se ha podido usar una lista de la copia
    .help = Comprueba la parte afectada y su lista antes de confiar en esta copia de seguridad.

backup_list_write_failed = El equipo no ha podido guardar la lista de la copia de seguridad.
    .help = Comprueba que la unidad tiene espacio libre y permite guardar cambios.

backup_not_ready = Parte de la copia de seguridad no estaba lista.
    .help = Comprueba qué datos se han incluido antes de confiar en esta copia de seguridad.

backup_project_over_limit = La copia de seguridad ha alcanzado el número máximo de piezas que puede contener. Es posible que falten algunos archivos del proyecto o que no estén al día.
    .short = Copia de seguridad del proyecto al límite
    .help = No elimines los originales y reduce la selección antes de la próxima copia de seguridad.

backup_project_skipped = No se ha podido incluir una carpeta de proyecto en esta copia de seguridad.
    .short = Una carpeta de proyecto no se ha incluido
    .help = Comprueba que la carpeta está disponible y que el equipo puede leer su lista de copia de seguridad.

backup_retired_cache_kept = «{ -backup-and-restore }» no pudo eliminar una caché antigua.
    .short = No se pudo eliminar una caché antigua
    .help = Antes de mover nada, comprueba la ubicación de la caché en los detalles del aviso.

backup_source_missing = { $computer ->
        [here] No se han encontrado en este equipo datos de los que antes se hacían copias de seguridad.
        [unnamed] No se han encontrado en ese equipo datos de los que antes se hacían copias de seguridad.
       *[other] No se han encontrado en el equipo { $computer } datos de los que antes se hacían copias de seguridad.
    }
    .short = No se han encontrado los datos que se copiaban
    .help = Comprueba si los archivos se han movido o si se ha desconectado la unidad.

backup_verification_failed = Se ha detectado un problema al comprobar la copia de seguridad en la nube. Puede que algunos archivos no se puedan restaurar desde ella.
    .short = La comprobación de la copia ha detectado un problema
    .help = No elimines los originales ni las copias de seguridad anteriores. Comprueba otro punto de restauración antes de confiar en este.

backup_verification_inconclusive = La última comprobación no ha podido determinar si los datos de la copia de seguridad estaban intactos.
    .short = Comprobación de la copia no concluyente
    .help = No elimines las otras copias. Vuelve a comprobar la copia de seguridad cuando se pueda acceder a la nube.

backup_verification_unknown = No se ha podido leer el resultado de la última comprobación de la copia de seguridad.
    .short = No se ha podido leer el resultado de la comprobación
    .help = No elimines los originales y vuelve a comprobar la copia de seguridad.

busy = El equipo no puede atender esta solicitud de copia de seguridad ahora mismo.
    .help = Comprueba si hay otra tarea en curso. Si el problema continúa, comprueba el servicio.

caller_forbidden = Esta aplicación no tiene permiso para hacer eso.

capture_halted = { $computer ->
        [here] Este equipo ha dejado de hacer nuevas copias de seguridad.
        [unnamed] Ese equipo ha dejado de hacer nuevas copias de seguridad.
       *[other] El equipo { $computer } ha dejado de hacer nuevas copias de seguridad.
    }
    .help = Comprueba si hay subidas pendientes o copias de seguridad fallidas. Soluciona el problema antes de iniciar otra copia de seguridad.

capture_repeated_failures = { $failures ->
        [missing] { $first_failure ->
            [missing] Las copias de seguridad automáticas se han detenido tras varios intentos fallidos seguidos.
           *[other] Las copias de seguridad automáticas se han detenido tras varios intentos fallidos seguidos. Primer intento fallido: { $first_failure }.
        }
        [0] { $first_failure ->
            [missing] Las copias de seguridad automáticas se han detenido tras varios intentos fallidos seguidos.
           *[other] Las copias de seguridad automáticas se han detenido tras varios intentos fallidos seguidos. Primer intento fallido: { $first_failure }.
        }
        [1] { $first_failure ->
            [missing] Las copias de seguridad automáticas se han detenido tras un intento fallido.
           *[other] Las copias de seguridad automáticas se han detenido tras un intento fallido. Primer intento fallido: { $first_failure }.
        }
        [many] { $first_failure ->
            [missing] Las copias de seguridad automáticas se han detenido tras { $failures } de intentos fallidos seguidos.
           *[other] Las copias de seguridad automáticas se han detenido tras { $failures } de intentos fallidos seguidos. Primer intento fallido: { $first_failure }.
        }
       *[other] { $first_failure ->
            [missing] Las copias de seguridad automáticas se han detenido tras { $failures } intentos fallidos seguidos.
           *[other] Las copias de seguridad automáticas se han detenido tras { $failures } intentos fallidos seguidos. Primer intento fallido: { $first_failure }.
        }
    }
    .short = Copias de seguridad automáticas detenidas tras fallos
    .help = Revisa el último error de copia de seguridad. Soluciona el problema e inicia una copia de seguridad para comprobarlo.

capture_waiting_for_uploads = { $computer ->
        [here] { $waiting ->
            [missing] Este equipo ha dejado de hacer nuevas copias de seguridad porque hay copias anteriores pendientes de subir.
            [0] Este equipo ha dejado de hacer nuevas copias de seguridad porque hay copias anteriores pendientes de subir.
            [1] Este equipo ha dejado de hacer nuevas copias de seguridad porque hay una copia anterior pendiente de subir.
            [many] Este equipo ha dejado de hacer nuevas copias de seguridad porque hay { $waiting } de copias anteriores pendientes de subir.
           *[other] Este equipo ha dejado de hacer nuevas copias de seguridad porque hay { $waiting } copias anteriores pendientes de subir.
        }
        [unnamed] { $waiting ->
            [missing] Ese equipo ha dejado de hacer nuevas copias de seguridad porque hay copias anteriores pendientes de subir.
            [0] Ese equipo ha dejado de hacer nuevas copias de seguridad porque hay copias anteriores pendientes de subir.
            [1] Ese equipo ha dejado de hacer nuevas copias de seguridad porque hay una copia anterior pendiente de subir.
            [many] Ese equipo ha dejado de hacer nuevas copias de seguridad porque hay { $waiting } de copias anteriores pendientes de subir.
           *[other] Ese equipo ha dejado de hacer nuevas copias de seguridad porque hay { $waiting } copias anteriores pendientes de subir.
        }
       *[other] { $waiting ->
            [missing] El equipo { $computer } ha dejado de hacer nuevas copias de seguridad porque hay copias anteriores pendientes de subir.
            [0] El equipo { $computer } ha dejado de hacer nuevas copias de seguridad porque hay copias anteriores pendientes de subir.
            [1] El equipo { $computer } ha dejado de hacer nuevas copias de seguridad porque hay una copia anterior pendiente de subir.
            [many] El equipo { $computer } ha dejado de hacer nuevas copias de seguridad porque hay { $waiting } de copias anteriores pendientes de subir.
           *[other] El equipo { $computer } ha dejado de hacer nuevas copias de seguridad porque hay { $waiting } copias anteriores pendientes de subir.
        }
    }
    .short = Las subidas pendientes impiden hacer nuevas copias
    .help = Comprueba la conexión y el límite de almacenamiento. Las copias de seguridad automáticas pueden reanudarse cuando haya espacio en la cola.

clock_wrong = La hora del equipo es incorrecta y por eso no puede usar las copias de seguridad en la nube.
    .short = La hora incorrecta impide las copias en la nube
    .help = Activa la fecha y la hora automáticas.

cloud_purged = { $computer ->
        [here] Se han eliminado estas copias de seguridad en la nube. Los archivos que quedan en este equipo no forman una copia de seguridad completa.
        [unnamed] Se han eliminado estas copias de seguridad en la nube. Los archivos que quedan en ese equipo no forman una copia de seguridad completa.
       *[other] Se han eliminado estas copias de seguridad en la nube. Los archivos que quedan en el equipo { $computer } no forman una copia de seguridad completa.
    }
    .short = Copias en la nube eliminadas, sin copia completa en disco
    .help = No elimines los archivos originales ni las copias que hayas exportado.

cloud_read_error = El equipo no ha podido leer parte de la copia de seguridad en la nube. Eso no significa por sí solo que esté dañada.
    .short = No se ha podido leer parte de la copia en la nube
    .help = Comprueba la conexión y el acceso a la copia de seguridad.

cloud_unavailable = No se ha podido conectar con el servicio de copias de seguridad o el servicio no ha podido responder.

cloud_unreachable = El equipo no ha podido conectar con el servicio de copias de seguridad.

control_chain_full = No se puede añadir otro equipo a esta cuenta porque su lista de cambios está llena. Tu copia de seguridad no se ve afectada.
    .help = Escribe a help@cortexkit.io desde la dirección de correo de tu cuenta y pide más espacio en la lista.

export_cloud_not_configured = { $computer ->
        [here] Este equipo no está configurado para exportar copias de seguridad desde la nube.
        [unnamed] Ese equipo no está configurado para exportar copias de seguridad desde la nube.
       *[other] El equipo { $computer } no está configurado para exportar copias de seguridad desde la nube.
    }

export_failed = La exportación ha fallado. Los archivos del destino podrían estar incompletos.
    .short = Exportación fallida, archivos posiblemente incompletos
    .help = No elimines la copia de seguridad original. Comprueba el destino antes de volver a exportar.

export_incomplete = Faltan archivos en la copia de seguridad exportada.
    .help = No confíes en esta copia. No elimines la copia de seguridad original.

internal_error = Se ha producido un error en «{ -backup-and-restore }».

interrupted_by_restart = Un reinicio ha interrumpido la tarea.
    .help = Comprueba qué hay ya en el destino antes de volver a intentarlo.

invalid_request = No se ha podido usar la solicitud de copia de seguridad.

job_cancelled = Se ha cancelado la tarea.

key_change_needs_person = Hasta que cambien las claves, el equipo retirado aún podría leer las nuevas copias de seguridad si consigue acceder a ellas.
    .short = Debes intervenir para cambiar las claves
    .help = { $computer_name ->
        [missing] Vuelve a quitar ese equipo de las copias de seguridad para terminar de cambiar las claves.
       *[other] Vuelve a quitar el equipo { $computer_name } de las copias de seguridad para terminar de cambiar las claves.
    }

key_change_owed = Hasta que cambien las claves, el equipo retirado aún podría leer las nuevas copias de seguridad si consigue acceder a ellas.
    .short = Cambio de claves pendiente
    .help = Los equipos restantes intentarán terminar de cambiar las claves automáticamente.

keys_missing = { $computer ->
        [here] La bóveda no ha encontrado las claves de copia de seguridad de este equipo. Eso no significa que se hayan eliminado las copias en la nube.
        [unnamed] La bóveda no ha encontrado las claves de copia de seguridad de ese equipo. Eso no significa que se hayan eliminado las copias en la nube.
       *[other] La bóveda no ha encontrado las claves de copia de seguridad del equipo { $computer }. Eso no significa que se hayan eliminado las copias en la nube.
    }
    .short = No se han encontrado las claves de copia
    .help = Si las claves siguen sin aparecer, usa otro equipo incluido en las copias de seguridad o tu clave de recuperación. No elimines la copia de seguridad.

keys_out_of_date = { $computer ->
        [here] Este equipo necesita claves actualizadas para hacer nuevas copias de seguridad. No puede abrir las copias que requieren las claves que le faltan.
        [unnamed] Ese equipo necesita claves actualizadas para hacer nuevas copias de seguridad. No puede abrir las copias que requieren las claves que le faltan.
       *[other] El equipo { $computer } necesita claves actualizadas para hacer nuevas copias de seguridad. No puede abrir las copias que requieren las claves que le faltan.
    }
    .short = Las nuevas copias necesitan claves actualizadas
    .help = Conecta a la red otro equipo vinculado que tenga las claves actuales. Los equipos solicitan las claves automáticamente.

keys_unavailable = El equipo no ha podido obtener de la bóveda las claves de copia de seguridad. Las tareas que las necesitan tienen que esperar.
    .short = En espera de las claves de la bóveda
    .help = Comprueba que la bóveda esté en funcionamiento y desbloqueada. El equipo volverá a comprobarlo automáticamente.

keystore_unreadable = { $computer ->
        [here] Este equipo no puede leer su configuración de copias de seguridad. Quizá aún se pueda acceder a las copias en la nube desde otro equipo.
        [unnamed] Ese equipo no puede leer su configuración de copias de seguridad. Quizá aún se pueda acceder a las copias en la nube desde otro equipo.
       *[other] El equipo { $computer } no puede leer su configuración de copias de seguridad. Quizá aún se pueda acceder a las copias en la nube desde otro equipo.
    }
    .short = No se ha podido leer la configuración de copias
    .help = No elimines los archivos de copia de seguridad. Comprueba que el equipo pueda leer su disco.

keystore_vault_conflict = { $computer ->
        [here] Las claves de la bóveda no coinciden con la configuración de las copias de seguridad de este equipo. No se pueden usar juntas.
        [unnamed] Las claves de la bóveda no coinciden con la configuración de las copias de seguridad de ese equipo. No se pueden usar juntas.
       *[other] Las claves de la bóveda no coinciden con la configuración de las copias de seguridad del equipo { $computer }. No se pueden usar juntas.
    }
    .short = Las claves no coinciden con la configuración de copias
    .help = No elimines ninguna de las dos copias. Comprueba si la bóveda o la configuración de las copias de seguridad se restauraron desde otro equipo.

local_read_error = El equipo no ha podido leer algunos archivos de su copia de seguridad local.
    .short = No se han podido leer algunos archivos de la copia local
    .help = Comprueba la unidad y no elimines los archivos originales.

network_metered = Las subidas automáticas están en espera porque es posible que esta conexión se cobre según la cantidad de datos que uses.
    .short = Subidas en espera: los datos podrían tener coste
    .help = Usa otra red o permite las subidas en redes que pueden cobrar según el consumo de datos.

no_backup = Esta cuenta no tiene ninguna copia de seguridad en la nube.
    .help = Comprueba que has iniciado sesión en la cuenta cuya copia de seguridad quieres restaurar.

not_enough_disk_space = { $computer ->
        [here] No hay espacio suficiente en este equipo para hacer la copia de seguridad.
        [unnamed] No hay espacio suficiente en ese equipo para hacer la copia de seguridad.
       *[other] No hay espacio suficiente en el equipo { $computer } para hacer la copia de seguridad.
    }
    .short = No hay espacio suficiente para la copia de seguridad
    .help = { $free ->
        [missing] { $needed ->
            [missing] Libera espacio en el disco. Las copias de seguridad automáticas volverán a intentarse.
           *[other] La copia de seguridad necesita unos { $needed }. Libera espacio en el disco. Las copias de seguridad automáticas volverán a intentarse.
        }
       *[other] { $needed ->
            [missing] Espacio libre: { $free }. Libera espacio en el disco. Las copias de seguridad automáticas volverán a intentarse.
           *[other] Espacio libre: { $free }. La copia de seguridad necesita unos { $needed }. Libera espacio en el disco. Las copias de seguridad automáticas volverán a intentarse.
        }
    }

not_enrolled = { $computer ->
        [here] Este equipo no forma parte de la copia de seguridad solicitada.
        [unnamed] Ese equipo no forma parte de la copia de seguridad solicitada.
       *[other] El equipo { $computer } no forma parte de la copia de seguridad solicitada.
    }
    .help = Comprueba qué cuenta y qué equipo has seleccionado.

not_in_backup = { $computer ->
        [here] Se ha quitado este equipo de tus copias de seguridad.
        [unnamed] Se ha quitado ese equipo de tus copias de seguridad.
       *[other] Se ha quitado el equipo { $computer } de tus copias de seguridad.
    }

object_corrupt = Parte de la copia de seguridad está dañada o no coincide con los datos esperados.
    .short = Parte de la copia está dañada o no coincide
    .help = No elimines los originales y prueba otro punto de restauración.

objects_unavailable = Parte de los datos necesarios para esta copia de seguridad no está disponible.
    .short = Algunos datos de la copia no están disponibles
    .help = No elimines los archivos originales y prueba otro punto de restauración.

operator_carrier_required = Solo una aplicación de confianza puede hacer esta solicitud.

operator_declined = No se ha aprobado la solicitud.

operator_presence_unavailable = El equipo no ha podido verificar que eres tú.
    .help = Comprueba que puedes responder a la solicitud de verificación en el equipo.

publish_cloud_not_configured = { $computer ->
        [here] Este equipo no está configurado para hacer copias de seguridad en la nube.
        [unnamed] Ese equipo no está configurado para hacer copias de seguridad en la nube.
       *[other] El equipo { $computer } no está configurado para hacer copias de seguridad en la nube.
    }

publish_cloud_purged = { $computer ->
        [here] Se han eliminado las copias de seguridad en la nube. Este equipo no puede añadirles nada.
        [unnamed] Se han eliminado las copias de seguridad en la nube. Ese equipo no puede añadirles nada.
       *[other] Se han eliminado las copias de seguridad en la nube. El equipo { $computer } no puede añadirles nada.
    }
    .short = Copias en la nube eliminadas, no se puede añadir nada
    .help = No elimines los archivos originales y configura de nuevo las copias de seguridad.

publish_device_not_enrolled = { $computer ->
        [here] Este equipo ya no figura en la lista de equipos con copia de seguridad en la nube.
        [unnamed] Ese equipo ya no figura en la lista de equipos con copia de seguridad en la nube.
       *[other] El equipo { $computer } ya no figura en la lista de equipos con copia de seguridad en la nube.
    }

publish_stale = { $computer ->
        [here] { $last_upload ->
            [missing] Este equipo no ha confirmado ninguna copia de seguridad reciente en la nube. Es posible que los cambios recientes solo estén en este equipo.
           *[other] Este equipo no ha confirmado ninguna copia de seguridad reciente en la nube. Es posible que los cambios recientes solo estén en este equipo. Última subida completa confirmada: { $last_upload }.
        }
        [unnamed] { $last_upload ->
            [missing] Ese equipo no ha confirmado ninguna copia de seguridad reciente en la nube. Es posible que los cambios recientes solo estén en ese equipo.
           *[other] Ese equipo no ha confirmado ninguna copia de seguridad reciente en la nube. Es posible que los cambios recientes solo estén en ese equipo. Última subida completa confirmada: { $last_upload }.
        }
       *[other] { $last_upload ->
            [missing] El equipo { $computer } no ha confirmado ninguna copia de seguridad reciente en la nube. Es posible que los cambios recientes solo estén allí.
           *[other] El equipo { $computer } no ha confirmado ninguna copia de seguridad reciente en la nube. Es posible que los cambios recientes solo estén allí. Última subida completa confirmada: { $last_upload }.
        }
    }
    .short = No hay una copia reciente confirmada en la nube
    .help = Comprueba la conexión, las subidas en pausa y el espacio disponible en la nube.

publish_storage_ceiling_exceeded = La subida superaría tu límite de almacenamiento en la nube. Esta nueva copia de seguridad no está en la nube.
    .short = La copia no se ha subido por el límite de almacenamiento
    .help = { $computer ->
        [here] Aumenta el límite o libera espacio en la nube. No elimines los archivos de este equipo.
        [unnamed] Aumenta el límite o libera espacio en la nube. No elimines los archivos de ese equipo.
       *[other] Aumenta el límite o libera espacio en la nube. No elimines los archivos del equipo { $computer }.
    }

quota_above_account_limit = { $maximum ->
        [missing] El nuevo límite de almacenamiento supera el máximo permitido por cuenta en este momento.
       *[other] Por ahora, el máximo por cuenta es de { $maximum }. El nuevo límite de almacenamiento supera ese máximo.
    }
    .help = Elige un límite más bajo. Si necesitas más, escribe a help@cortexkit.io.

quota_below_used = El nuevo límite de almacenamiento es inferior al espacio que ya está en uso.

recovery_lock_wrong = El registro de tu clave de recuperación en la copia de seguridad en la nube no es tuyo. Es posible que alguien controle uno de tus equipos.
    .help = Revisa los equipos de tu copia de seguridad y quita los que no conozcas.

recovery_key_none = Este equipo no tiene clave de recuperación. Si pierdes el equipo, no podrás recuperar sus sesiones ni sus claves guardadas de la copia de seguridad.
    .help = Obtén tu clave de recuperación de otro equipo o introdúcela aquí.

recovery_key_wrong = La clave de recuperación no ha abierto esta copia de seguridad.
    .help = Comprueba que la clave corresponda a esta copia de seguridad.

restore_database_check_problem = Una base de datos estaba dañada o no se ha podido comprobar.
    .help = No elimines el original y comprueba el resultado de la restauración.

restore_database_damaged_as_is = { $module ->
        [missing] Se ha restaurado tal cual una base de datos. Ya estaba dañada cuando se hizo la copia de seguridad.
       *[other] Se ha restaurado tal cual la base de datos de «{ $module }». Ya estaba dañada cuando se hizo la copia de seguridad.
    }
    .short = Base de datos dañada restaurada tal cual
    .help = No elimines otras copias hasta que hayas comprobado los datos restaurados.

restore_database_unchecked = { $module ->
        [missing] No se ha restaurado una base de datos. No se ha podido comprobar si estaba dañada.
       *[other] No se ha restaurado la base de datos de «{ $module }». No se ha podido comprobar si estaba dañada.
    }
    .short = Base de datos sin comprobar: no se ha restaurado
    .help = No elimines el original y comprueba otro punto de restauración.

restore_database_unchecked_as_is = { $module ->
        [missing] Se ha restaurado una base de datos, pero no se ha podido comprobar si estaba dañada.
       *[other] Se ha restaurado la base de datos de «{ $module }», pero no se ha podido comprobar si estaba dañada.
    }
    .short = Base de datos sin comprobar: sí se ha restaurado
    .help = Comprueba los datos restaurados antes de eliminar otras copias.

restore_failed = La restauración ha fallado. Es posible que algunos archivos ya estén en el destino.
    .short = Restauración fallida, puede haber archivos en el destino
    .help = Comprueba el destino antes de volver a intentarlo. No elimines los archivos originales ni las copias recuperadas.

restore_from_another_machine = Esta copia de seguridad se hizo en otro equipo.

restore_installing = La restauración ya está poniendo archivos en el destino y no se puede cancelar.
    .short = Archivos en curso de restauración, no se puede cancelar
    .help = Espera a que termine antes de comprobar los archivos.

restore_journal_failed = El equipo no ha podido guardar qué pasos de la restauración se han completado.
    .short = No se han guardado los pasos de restauración completados
    .help = Comprueba el destino y no elimines ni las copias antiguas ni las nuevas hasta saber qué archivos están completos.

restore_origin_unknown = No se ha podido identificar el equipo en el que se hizo esta copia de seguridad.
    .short = Se desconoce el equipo de origen de la copia

restore_paths_unmatched = Nada de lo que has seleccionado coincide con el contenido de esta copia de seguridad.
    .help = Comprueba la fecha de la copia de seguridad y vuelve a seleccionar los archivos.

restore_pin_failed = El equipo no ha podido mantener disponible esta copia de seguridad para la restauración.
    .short = No se ha podido mantener disponible la copia para restaurarla
    .help = Comprueba que el punto de restauración siga existiendo y que se pueda acceder a la nube.

restore_plan_changed = Los archivos ya no coinciden con la vista previa de la restauración.
    .help = Revisa los cambios de nuevo.

restore_point_changed = El punto de restauración seleccionado ha cambiado.
    .help = Consulta la lista actual antes de volver a elegir.

restore_point_deleted = Este punto de restauración se ha eliminado.
    .help = Elige otro punto de restauración.

restore_point_holds_last_copy = Este punto de restauración protege la última copia de seguridad de algunos datos.
    .short = El punto de restauración protege una última copia
    .help = Comprueba qué copias protege antes de decidir qué eliminar.

restore_point_in_use = Este punto de restauración está en uso.
    .help = Espera a que termine la otra tarea.

restore_point_is_newest = El punto de restauración más reciente está protegido contra la eliminación.

restore_prepared_content_changed = Los archivos apartados para la restauración cambiaron antes del paso que los coloca en el destino.
    .short = Los archivos cambiaron antes de colocarse en el destino
    .help = Comprueba el destino antes de iniciar otra restauración.

restore_prepared_expectation_missing = Al equipo le falta información para comprobar los archivos apartados para esta restauración.
    .short = Falta información para comprobar los archivos
    .help = No elimines los originales y vuelve a elegir el punto de restauración.

restore_recovery_pending = El equipo no puede terminar ni deshacer de forma segura una restauración anterior.
    .short = No se puede terminar ni deshacer con seguridad una restauración anterior
    .help = No elimines ninguna copia. Comprueba los archivos de la restauración anterior antes de reemplazar nada.

restore_target_unsafe = No es seguro restaurar archivos en el destino seleccionado.
    .help = Elige otra carpeta.

restored_database_damaged = { $module ->
        [missing] No se ha restaurado una base de datos. Ya estaba dañada cuando se hizo la copia de seguridad.
       *[other] No se ha restaurado la base de datos de «{ $module }». Ya estaba dañada cuando se hizo la copia de seguridad.
    }
    .short = Base de datos dañada: no se ha restaurado
    .help = No elimines el original y prueba otro punto de restauración.

store_damaged = La base de datos de «Copia de seguridad y restauración» está dañada, así que las copias nuevas se detienen o pueden fallar. Las copias que ya están en la nube no se ven afectadas.
    .short = Base de datos de copias dañada
    .help = Se puede reparar.

target_in_use = Otro programa está usando el destino de la restauración.
    .help = Cierra el programa o elige otra carpeta.

target_unsupported_reparse_point = El destino de la restauración contiene un enlace que no se puede usar de forma segura.
    .short = El destino contiene un enlace que no se puede usar con seguridad
    .help = Elige una carpeta sin enlaces.

unknown_job = El equipo no tiene constancia de esta tarea.

update_required = Hace falta una actualización para continuar.
    .help = Busca actualizaciones.

upload_paused_by_person = La subida se ha detenido porque las copias de seguridad están en pausa.
    .help = Reanuda las copias de seguridad o espera a que termine la pausa.

upload_stepped_aside = La subida se ha detenido temporalmente. Esto no elimina las copias de seguridad que ya están en la nube.
    .short = Subida detenida temporalmente
    .help = Comprueba si las subidas están en pausa o si la red puede cobrar según el consumo de datos. La subida puede reanudarse cuando desaparezca la causa de la espera.

upload_yielded = La subida se ha puesto en pausa para dejar que termine otra solicitud.
    .help = La subida se reanudará automáticamente.

waiting_backup_not_uploaded = { $computer ->
        [here] En este equipo hay una copia anterior pendiente de subir. La copia de seguridad del proyecto no puede continuar hasta que se suba la anterior.
        [unnamed] En ese equipo hay una copia anterior pendiente de subir. La copia de seguridad del proyecto no puede continuar hasta que se suba la anterior.
       *[other] En el equipo { $computer } hay una copia anterior pendiente de subir. La copia de seguridad del proyecto no puede continuar hasta que se suba la anterior.
    }
    .short = Hay que subir primero una copia anterior
    .help = Comprueba qué está retrasando la subida anterior.
