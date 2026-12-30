setting_unusable = { $effect ->
        [not_started] { $setting ->
                [missing] No se puede usar un ajuste de «{ -third-party-harnesses }», así que no empieza ningún chat en los programas de agentes.
               *[other] No se puede usar el ajuste { $setting }, así que no empieza ningún chat en los programas de agentes.
            }
        [part_left_out] { $setting ->
                [missing] No se puede usar un ajuste de «{ -third-party-harnesses }», así que esa parte se omite.
               *[other] No se puede usar el ajuste { $setting }, así que esa parte se omite.
            }
        [defaults] { $setting ->
                [missing] No se puede usar un ajuste de «{ -third-party-harnesses }», así que se aplica el valor predeterminado.
               *[other] No se puede usar el ajuste { $setting }, así que se aplica el valor predeterminado.
            }
       *[other] { $setting ->
                [missing] No se puede usar un ajuste de «{ -third-party-harnesses }».
               *[other] No se puede usar el ajuste { $setting }.
            }
    }
    .help = Corrígelo en los ajustes.
settings_not_approved = Los ajustes de «{ -third-party-harnesses }» esperan tu aprobación. Hasta entonces se aplican los valores predeterminados.
    .help = Revísalos y apruébalos.
vault_not_answering = «{ -third-party-harnesses }» espera a la «{ -credential-vault }», así que aún no empieza ningún chat en los programas de agentes.
    .help = Si la bóveda está bloqueada, desbloquéala.
data_from_much_older = Estos chats vienen de una versión demasiado antigua para la versión en uso.
    .help = Instala primero una versión intermedia y después vuelve a instalar la que usas ahora. Tus chats se conservan.
older_programs_running = Algunos programas de agentes que inició una versión anterior siguen trabajando. Cuando terminen, los chats nuevos empezarán automáticamente.
folder_closed = La carpeta con tus chats no se puede abrir con tu cuenta de usuario: { $folder }.
    .help = Da permiso a tu cuenta de usuario para leer y escribir ahí.
restore_unfinished = La recuperación de los chats desde la copia de seguridad se quedó a medias. No se ha perdido ningún chat.
    .help = Vuelve a iniciar la misma restauración.
data_not_open = Los chats aún no están abiertos. Después de una actualización puede tardar un momento.
start_unclear = «{ -third-party-harnesses }» no se inicia y no se pudo averiguar por qué.
    .help = Deja que { -cortexkit } se revise a sí mismo.
start_failed = «{ -third-party-harnesses }» no pudo iniciarse. Se volverá a intentar automáticamente.
    .help = Si sigue así, deja que { -cortexkit } se revise a sí mismo.
service_not_connected = «{ -third-party-harnesses }» ha perdido la conexión con { -cortexkit }. Se restablecerá automáticamente.
service_too_old = { -cortexkit } es demasiado antiguo para la versión en uso de «{ -third-party-harnesses }».
    .help = Instala las actualizaciones.
bus_not_reachable = No se puede conectar con el «{ -message-bus }». Los chats siguen en marcha, pero es posible que sus novedades lleguen tarde.
program_not_ready = { $program ->
        [missing] Uno de los programas de agentes aún no está en marcha. Se volverá a intentar automáticamente.
       *[other] { $program } aún no está en marcha. Se volverá a intentar automáticamente.
    }
program_silent = { $program ->
        [missing] { $chats ->
                [one] Un programa de agentes lleva mucho tiempo sin dar señales en un chat.
                [many] Un programa de agentes lleva mucho tiempo sin dar señales en { $chats } de chats.
               *[other] Un programa de agentes lleva mucho tiempo sin dar señales en { $chats } chats.
            }
       *[other] { $chats ->
                [one] { $program } lleva mucho tiempo sin dar señales en un chat.
                [many] { $program } lleva mucho tiempo sin dar señales en { $chats } de chats.
               *[other] { $program } lleva mucho tiempo sin dar señales en { $chats } chats.
            }
    }
    .help = Espera o detén lo que no avance.
effort_unavailable = { $program } no pudo usar { $effort } con { $model } en { $provider }.
    .help = Elige otro nivel de razonamiento.
events_not_kept = No se pudieron registrar algunas novedades de los chats, así que es posible que una lista muestre algo antiguo.
    .help = Abre el chat para ver cómo está de verdad.
cleanup_waits = { $program ->
        [missing] Las copias de los chats eliminados aún no se han quitado de un programa de agentes. Se volverá a intentar automáticamente.
       *[other] Las copias de los chats eliminados aún no se han quitado de { $program }. Se volverá a intentar automáticamente.
    }
usage_records_closed = En este momento no se puede registrar lo que cuestan las respuestas de los programas de agentes, así que es posible que «{ -spending-tracker }» muestre de menos.
    .help = Comprueba que el disco no esté lleno.
usage_reports_wait = Los informes sobre tus cuentas esperan a «{ -ai-model-routing }». Se enviarán más tarde automáticamente.
restored_chats_unread = { $chats ->
        [missing] No se pueden leer algunos chats de la copia de seguridad, así que no puedes escribir en ellos.
        [one] No se puede leer un chat de la copia de seguridad, así que no puedes escribir en él.
        [many] No se pueden leer { $chats } de chats de la copia de seguridad, así que no puedes escribir en ellos.
       *[other] No se pueden leer { $chats } chats de la copia de seguridad, así que no puedes escribir en ellos.
    }
    .help = Vuelve a recuperarlos de la copia de seguridad.
moved_chats_differ = { $chats ->
        [missing] Algunos chats trasladados no coinciden con lo que se envió, así que permanecen cerrados.
        [one] Un chat trasladado no coincide con lo que se envió, así que permanece cerrado.
        [many] { $chats } de chats trasladados no coinciden con lo que se envió, así que permanecen cerrados.
       *[other] { $chats } chats trasladados no coinciden con lo que se envió, así que permanecen cerrados.
    }
    .help = Siguen completos en el lugar de donde vinieron. Vuelve a trasladarlos.
backup_waits = { $since ->
        [missing] { $chats ->
                [missing] Hace más de una hora que no se hace copia de seguridad de algunos chats. Se volverá a intentar automáticamente.
                [one] Hace más de una hora que no se hace copia de seguridad de un chat. Se volverá a intentar automáticamente.
                [many] Hace más de una hora que no se hace copia de seguridad de { $chats } de chats. Se volverá a intentar automáticamente.
               *[other] Hace más de una hora que no se hace copia de seguridad de { $chats } chats. Se volverá a intentar automáticamente.
            }
       *[other] { $chats ->
                [missing] Algunos chats llevan tiempo sin copiarse. Sin copia de seguridad desde: { $since }. Se volverá a intentar automáticamente.
                [one] Un chat lleva tiempo sin copiarse. Sin copia de seguridad desde: { $since }. Se volverá a intentar automáticamente.
                [many] { $chats } de chats llevan tiempo sin copiarse. Sin copia de seguridad desde: { $since }. Se volverá a intentar automáticamente.
               *[other] { $chats } chats llevan tiempo sin copiarse. Sin copia de seguridad desde: { $since }. Se volverá a intentar automáticamente.
            }
    }
login_part_failed = { $company ->
        [missing] { $program } no pudo iniciar sesión.
       *[other] { $program } no pudo iniciar sesión en { $company }.
    }
    .help = Comprueba tu sesión y vuelve a intentarlo.
extension_not_loaded = { $program ->
        [missing] No se pudo cargar una parte de { -cortexkit } en un programa de agentes.
       *[other] No se pudo cargar una parte de { -cortexkit } en { $program }.
    }
    .help = Instala las actualizaciones. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
steps_refused = { $chats ->
        [missing] Algunos chats no pudieron avanzar varias veces seguidas.
        [one] Un chat no pudo avanzar varias veces seguidas.
        [many] { $chats } de chats no pudieron avanzar varias veces seguidas.
       *[other] { $chats } chats no pudieron avanzar varias veces seguidas.
    }
    .help = Abre cada chat para ver el motivo.

program_missing = { $program } no está instalado.
    .help = Instálalo para usarlo en tus chats.
program_missing_for_plan = { $provider ->
        [missing] Tu suscripción solo funciona con { $program }, que no está instalado.
       *[other] Tu suscripción de { $provider } solo funciona con { $program }, que no está instalado.
    }
    .help = Instala { $program }.
program_missing_for_chats = Tienes chats en { $program }, pero no está instalado, así que no pueden continuar.
    .help = Instala { $program }.
pi_from_npm_needed = Pi lo tienes que instalar tú. { -cortexkit } no puede hacerlo.
    .help = Instálalo y vuelve a intentarlo.
program_too_old = { $needed ->
        [missing] { $program } es demasiado antiguo para { -cortexkit }.
       *[other] { $program } es demasiado antiguo para { -cortexkit }. Hace falta la versión { $needed } o una más reciente.
    }
    .help = Actualiza { $program }.
program_has_fault = La versión { $version } de { $program } tiene un fallo conocido, así que no se usa.
    .help = Instala otra versión de { $program }.
program_does_not_start = { $program } está instalado, pero no se inicia.
    .help = Vuelve a instalarlo.
program_incomplete = Faltan archivos de { $program } o se han modificado.
    .help = Vuelve a instalarlo.
program_switched_off = { $program } está desactivado.
    .help = Actívalo para usarlo en tus chats.
program_not_for_system = No hay ninguna versión de { $program } para este tipo de equipo.
program_not_offered = { -cortexkit } no tiene ninguna versión probada de { $program } que pueda instalar.
    .help = Vuelve a intentarlo más tarde o instala { $program } por tu cuenta.
company_forbids = Las normas de tu empresa no permiten lo que { -cortexkit } necesita para usar { $program }.
    .help = Pregunta a la persona que administra el equipo.
machine_settings_in_way = { $program } no se inicia, porque unos ajustes que valen para todo el equipo cambiarían su funcionamiento: { $file }.
    .help = Mueve ese archivo a otro sitio o pregunta a la persona que administra el equipo.
download_failed = No se pudo descargar { $program }.
    .help = { $computer ->
        [here] Comprueba la conexión a internet de este equipo y vuelve a intentarlo.
        [unnamed] Comprueba la conexión a internet de ese equipo y vuelve a intentarlo.
       *[other] Comprueba la conexión a internet de { $computer } y vuelve a intentarlo.
    }
download_damaged = Lo que se descargó para { $program } no es el archivo probado, así que no se usó.
    .help = Vuelve a intentarlo. En la red de una empresa, es posible que algo modifique los archivos por el camino.
install_took_too_long = La instalación de { $program } tardó demasiado y se detuvo.
    .help = Cierra otros programas y vuelve a intentarlo.
install_already_running = { $program } ya se está instalando o quitando.
    .help = Espera a que termine.
install_folder_unsafe = Otras personas pueden escribir en la carpeta de los programas instalados, así que { -cortexkit } no la usa: { $folder }.
    .help = Quita a todos menos a ti el permiso para escribir ahí.
install_records_damaged = Los registros de los programas de agentes instalados están dañados.
    .help = Vuelve a instalar los programas. Tus chats se conservan.
program_in_use = Aún no se puede quitar { $program }, porque hay chats que lo usan.
    .help = Espera a que terminen o detenlos.
version_list_old = La lista de programas de agentes probados ha caducado y no se ha podido obtener una más reciente. Fecha de caducidad: { DAY($since) }.
    .help = Comprueba la conexión a internet y vuelve a intentarlo.
version_list_missing = Aún no se ha podido obtener la lista de programas de agentes probados.
    .help = Comprueba la conexión a internet y vuelve a intentarlo.
version_list_damaged = La lista de programas de agentes probados no es de confianza, así que no se instala nada de ella.
    .help = Vuelve a intentarlo más tarde.
clock_wrong = { $computer ->
        [here] Parece que el reloj de este equipo no va bien. Marca esto: { $shown }.
        [unnamed] Parece que el reloj de un equipo no va bien. Marca esto: { $shown }.
       *[other] Parece que el reloj de { $computer } no va bien. Marca esto: { $shown }.
    }
    .help = Pon bien la fecha y la hora.
newer_cortexkit_needed = { $program ->
        [missing] Para esto hace falta una versión más reciente de { -cortexkit }.
       *[other] { $program } necesita una versión más reciente de { -cortexkit }.
    }
    .help = Instala las actualizaciones.
installation_damaged = Falta una parte de «{ -third-party-harnesses }» o se ha modificado.
    .help = Repite la instalación. Tus chats se conservan.
others_can_read = { $computer ->
        [here] Otras personas que usan este equipo pueden leer tus chats: { $folder }.
        [unnamed] Otras personas que usan ese equipo pueden leer tus chats: { $folder }.
       *[other] Otras personas que usan { $computer } pueden leer tus chats: { $folder }.
    }
    .help = Quita a todos menos a ti el permiso para leer esta carpeta.
