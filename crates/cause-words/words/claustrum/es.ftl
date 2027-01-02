account_changed = La nueva sesión es de otra cuenta, organización, espacio de trabajo o persona.
    .help = Mira qué sesión quieres conservar. No se ha reemplazado nada.
account_deletion_requested = Alguien ha pedido eliminar tu cuenta.
    .help = Si no fuiste tú, cancela la solicitud ahora.
account_device_requested = Un dispositivo nuevo quiere unirse a tu cuenta.
    .help = Si no lo reconoces, detén la solicitud.
account_link_requested = Alguien ha pedido vincular otra cuenta a la tuya.
    .help = Si no fuiste tú, detén la solicitud.
account_password_missing = { $computer ->
        [here] Tu cuenta de usuario en este equipo no tiene contraseña, así que la bóveda no puede comprobar que eres tú.
        [unnamed] Tu cuenta de usuario en ese equipo no tiene contraseña, así que la bóveda no puede comprobar que eres tú.
       *[other] Tu cuenta de usuario en { $computer } no tiene contraseña, así que la bóveda no puede comprobar que eres tú.
    }
    .help = Ponle una contraseña y vuelve a intentarlo.
account_removal_requested = Alguien ha pedido quitar un dispositivo de tu cuenta.
    .help = Si no fuiste tú, detén la solicitud.
approval_declined = Rechazaste la solicitud de confirmación.
approval_unavailable = La bóveda no pudo obtener la confirmación.
    .help = Antes de volver a intentar el cambio, comprueba si ya se aplicó.
bus_unreachable = Tus equipos no pueden compartir cambios en este momento.
    .help = Es posible que los cambios tarden más en llegar a tus otros equipos.
claude_ended = Una sesión de Claude ha terminado.
    .help = Vuelve a iniciar sesión para seguir usándola.
claude_ending = Una sesión de Claude caducará pronto.
    .help = Vuelve a iniciar sesión para seguir usándola.
connected_devices_update_needed = { $computer ->
        [here] Los permisos que valen en todos tus equipos están en pausa porque «{ -connected-devices }» es demasiado antiguo en este equipo.
        [unnamed] Los permisos que valen en todos tus equipos están en pausa porque «{ -connected-devices }» es demasiado antiguo en ese equipo.
       *[other] Los permisos que valen en todos tus equipos están en pausa porque «{ -connected-devices }» es demasiado antiguo en { $computer }.
    }
    .help = { $computer ->
        [here] Actualiza CortexKit en este equipo.
        [unnamed] Actualiza CortexKit en ese equipo.
       *[other] Actualiza CortexKit en { $computer }.
    }
earlier_recovery_key = Se está usando otra vez una clave de recuperación anterior.
    .help = Comprueba qué clave de recuperación abre esta bóveda. Es posible que una más reciente ya no funcione.
empty_vault_key_missing = Falta la clave de esta bóveda.
    .help = No has guardado nada en esta bóveda. Empieza de nuevo con otra.
grant_revocations_pending = «{ -credential-vault }» está comprobando los permisos que se revocaron mientras estaba apagada.
    .help = Algunos permisos ya concedidos tienen que esperar. Si sigue así, deja que CortexKit se revise a sí mismo.
key_file_missing = Falta el archivo con la clave de la bóveda o el archivo que hay no la abre.
    .help = Vuelve a poner el archivo original con la clave en su sitio.
key_file_recoverable = Falta el archivo con la clave de la bóveda o el archivo que hay no la abre.
    .help = Vuelve a poner el archivo original con la clave en su sitio o usa tu clave de recuperación.
key_missing_recoverable = { $computer ->
        [here] Este equipo no encuentra ninguna clave que abra la bóveda.
        [unnamed] Un equipo no encuentra ninguna clave que abra la bóveda.
       *[other] { $computer } no encuentra ninguna clave que abra la bóveda.
    }
    .help = Abre la bóveda con tu clave de recuperación.
key_missing_without_recovery = { $computer ->
        [here] Este equipo no puede abrir la bóveda y no hay clave de recuperación.
        [unnamed] Un equipo no puede abrir la bóveda y no hay clave de recuperación.
       *[other] { $computer } no puede abrir la bóveda y no hay clave de recuperación.
    }
    .help = Sin la clave original, no se puede abrir lo que hay guardado en ella.
key_name_not_current = El registro que ayuda a la bóveda a volver a encontrar su propia clave no está al día.
    .help = Reinicia «{ -credential-vault }». Si sigue así, reinicia el equipo.
key_name_unreadable = La bóveda no puede comprobar el registro que la ayuda a volver a encontrar su propia clave.
    .help = No elimines el registro. Deja que CortexKit se revise a sí mismo para saber qué hacer.
key_source_not_this_computer = { $computer ->
        [here] El registro que indica dónde se guarda la clave de la bóveda no pertenece a este equipo.
        [unnamed] El registro que indica dónde se guarda la clave de la bóveda no pertenece a ese equipo.
       *[other] El registro que indica dónde se guarda la clave de la bóveda no pertenece a { $computer }.
    }
    .help = No elimines el registro. Mira el estado de la clave de la bóveda para ver el siguiente paso.
key_source_unreadable = La bóveda no puede leer el registro que indica dónde se guarda su clave.
    .help = Envía un informe de diagnóstico para que se pueda reparar ese registro.
key_store_unavailable = { $computer ->
        [here] El almacén de contraseñas de este equipo está bloqueado o no responde.
        [unnamed] El almacén de contraseñas de un equipo está bloqueado o no responde.
       *[other] El almacén de contraseñas de { $computer } está bloqueado o no responde.
    }
    .help = Desbloquéalo para que la bóveda pueda leer su clave.
restore_no_recovery_key = La bóveda de esta copia de seguridad nunca tuvo una clave de recuperación, así que nadie puede abrirla. Tus demás datos sí se pueden recuperar.
    .help = Vuelve a iniciar sesión en este equipo y guarda de nuevo tus claves y contraseñas.
needs_recovery_key = La bóveda necesita la clave de recuperación de esta copia de seguridad.
    .help = Introduce la clave de recuperación que tenías cuando se hizo la copia de seguridad.
needs_sign_in = Hay un problema con una clave de API guardada o una sesión.
    .help = Mira qué clave tienes que reemplazar o en qué cuenta tienes que volver a iniciar sesión.
password_needed = La bóveda necesita su contraseña.
    .help = Escribe la contraseña de la bóveda, no la de un archivo de recuperación.
recovery_busy = La bóveda está ocupada con otra recuperación.
    .help = Espera a que termine.
recovery_change_unfinished = El cambio de la clave de recuperación no se completó.
    .help = Comprueba la clave de recuperación antes de confiar en ella.
recovery_file_invalid = La bóveda no puede leer este archivo de recuperación.
    .help = Elige el archivo de recuperación original.
recovery_input_invalid = La bóveda no pudo abrir los datos de recuperación.
    .help = Revisa tus palabras de recuperación, la contraseña del archivo o la llave de acceso. También es posible que el archivo haya cambiado.
recovery_key_absent = Esta bóveda no tiene clave de recuperación.
    .help = Crea una antes de que necesites restaurar la bóveda.
recovery_key_changed = { $computer ->
        [here] La clave de recuperación de este equipo cambió mientras la solicitud estaba abierta.
        [unnamed] La clave de recuperación de ese equipo cambió mientras la solicitud estaba abierta.
       *[other] La clave de recuperación de { $computer } cambió mientras la solicitud estaba abierta.
    }
    .help = Mira el estado de la bóveda para ver qué clave de recuperación se guarda ahora.
recovery_key_differs_from_fleet = { $computer ->
        [here] La clave de recuperación de este equipo es distinta de la de tus otros equipos.
        [unnamed] La clave de recuperación de uno de tus equipos es distinta de la de los demás.
       *[other] La clave de recuperación de { $computer } es distinta de la de tus otros equipos.
    }
    .help = Usa la misma clave de recuperación en todos ellos. Es posible que tus copias de seguridad en la nube aún necesiten la que reemplaces.
recovery_key_earlier = Las sesiones y claves de esta copia de seguridad solo se abren con una clave de recuperación anterior.
    .help = { $needs_key_id ->
        [missing] Introduce también las palabras de recuperación de una clave de recuperación anterior. Una clave equivocada no cambia nada, y puedes introducir otra.
       *[other] Introduce también las palabras de recuperación de una clave de recuperación anterior. Si anotaste los ID de tus claves, busca { $needs_key_id }. Una clave equivocada no cambia nada, y puedes introducir otra.
    }
recovery_key_elsewhere = Otro equipo tiene una clave de recuperación que esta bóveda aún no usa.
    .help = { $computer ->
        [here] Usa aquí la misma clave de recuperación.
        [unnamed] Usa la misma clave de recuperación para esta bóveda.
       *[other] Usa en { $computer } la misma clave de recuperación.
    }
recovery_key_exists = { $computer ->
        [here] Este equipo ya tiene otra clave de recuperación.
        [unnamed] Ese equipo ya tiene otra clave de recuperación.
       *[other] { $computer } ya tiene otra clave de recuperación.
    }
    .help = Reemplázala solo si de verdad quieres hacerlo. Es posible que tus copias de seguridad en la nube aún la necesiten.
recovery_key_unreadable = La bóveda no puede leer la clave de recuperación que tiene guardada.
    .help = Comprueba la clave de recuperación antes de confiar en ella.
recovery_key_wrong = Esta clave de recuperación no abre la copia de seguridad.
    .help = Introduce la que tenías cuando se hizo esta copia de seguridad. Es posible que sea más antigua que la que usas ahora.
recovery_lock_mismatch = { $computer ->
        [here] El registro de tu copia de seguridad en la nube no coincide con la clave de recuperación que indica. Por eso, este equipo no puede usar esa clave. Nada cambia en este equipo.
        [unnamed] El registro de tu copia de seguridad en la nube no coincide con la clave de recuperación que indica. Por eso, ese equipo no puede usar esa clave. Nada cambia en ese equipo.
       *[other] El registro de tu copia de seguridad en la nube no coincide con la clave de recuperación que indica. Por eso, { $computer } no puede usar esa clave. Nada cambia en ese equipo.
    }
    .help = Si el problema persiste, comprueba si hay algún equipo que no reconozcas en tu copia de seguridad.
recovery_lock_needs_person = { $computer ->
        [here] La clave de recuperación de tu cuenta aún no abre las sesiones y claves de este equipo en la copia de seguridad en la nube.
        [unnamed] La clave de recuperación de tu cuenta aún no abre las sesiones y claves de ese equipo en la copia de seguridad en la nube.
       *[other] La clave de recuperación de tu cuenta aún no abre las sesiones y claves de { $computer } en la copia de seguridad en la nube.
    }
    .help = Si esta clave de recuperación es tuya, pide a la bóveda que la acepte y confirma que eres tú. Para eso no necesitas tus palabras de recuperación.
recovery_lock_wrong_entry = { $own_words ->
        [open] El registro de tu clave de recuperación en la copia de seguridad en la nube no es tuyo. Es posible que alguien controle uno de tus equipos. { $computer ->
                [here] Tus 24 palabras siguen abriendo la copia de seguridad de este equipo.
                [unnamed] Tus 24 palabras siguen abriendo la copia de seguridad de ese equipo.
               *[other] Tus 24 palabras siguen abriendo la copia de seguridad de { $computer }.
            }
        [missing] El registro de tu clave de recuperación en la copia de seguridad en la nube no es tuyo. Es posible que alguien controle uno de tus equipos.
       *[other] El registro de tu clave de recuperación en la copia de seguridad en la nube no es tuyo. Es posible que alguien controle uno de tus equipos.
    }
    .help = Revisa los equipos de tu copia de seguridad y quita los que no conozcas.
recovery_write_failed = La bóveda no pudo terminar de comprobar o guardar sus datos de recuperación.
    .help = Comprueba el espacio en el disco y los permisos de la carpeta. Después, reinicia «{ -credential-vault }».
renewal_delayed = La renovación de una sesión está tardando demasiado.
    .help = Reinicia «{ -credential-vault }» para ver si tienes que volver a iniciar sesión.
renewal_failing = La bóveda lleva más de un día sin poder renovar una sesión.
    .help = Si la sesión deja de funcionar, vuelve a iniciar sesión.
renewal_interrupted = «{ -credential-vault }» se detuvo mientras renovaba una sesión.
    .help = Vuelve a iniciar sesión. Es posible que el servicio ya haya reemplazado la sesión anterior.
restore_chat_key_conflict = { $count ->
        [one] Es posible que algunos chats antiguos no se abran, porque no se pudo incorporar una de sus claves desde la copia de seguridad.
       *[other] Es posible que algunos chats antiguos no se abran, porque no se pudieron incorporar { $count } de sus claves desde la copia de seguridad.
    }
    .help = Conserva la copia de seguridad. Es posible que lo que falta no esté en ningún otro sitio.
restore_earlier_recovery_key = Las sesiones y claves de esta copia de seguridad no se restauraron, porque solo se abren con una clave de recuperación anterior.
    .help = { $needs_key_id ->
        [missing] Vuelve a restaurar esta copia de seguridad e introduce también las palabras de recuperación de una clave de recuperación anterior.
       *[other] Vuelve a restaurar esta copia de seguridad e introduce también las palabras de recuperación de una clave de recuperación anterior. Si anotaste los ID de tus claves, busca { $needs_key_id }.
    }
restore_not_accepted = { $count ->
        [one] La bóveda no pudo recuperar un elemento guardado de la copia de seguridad.
        [many] La bóveda no pudo recuperar { $count } de elementos guardados de la copia de seguridad.
       *[other] La bóveda no pudo recuperar { $count } elementos guardados de la copia de seguridad.
    }
    .help = Conserva la copia de seguridad. Si un servicio ya no funciona, revisa sus ajustes o pide ayuda en cortexkit.io/support.
restore_sign_in_again = { $count ->
        [one] Una sesión de la copia de seguridad no se pudo recuperar de forma segura, porque es posible que haya terminado o cambiado desde entonces.
        [many] { $count } de sesiones de la copia de seguridad no se pudieron recuperar de forma segura, porque es posible que hayan terminado o cambiado desde entonces.
       *[other] { $count } sesiones de la copia de seguridad no se pudieron recuperar de forma segura, porque es posible que hayan terminado o cambiado desde entonces.
    }
    .help = Mira qué servicios faltan en tus sesiones y claves, y vuelve a iniciar sesión en ellos.
restore_unreadable = { $count ->
        [one] La bóveda no pudo leer un elemento guardado de la copia de seguridad. Lo omitió y siguió con los demás.
        [many] La bóveda no pudo leer { $count } de elementos guardados de la copia de seguridad. Los omitió y siguió con los demás.
       *[other] La bóveda no pudo leer { $count } elementos guardados de la copia de seguridad. Los omitió y siguió con los demás.
    }
    .help = Conserva la copia de seguridad. Si falta algo que necesitas, pide ayuda en cortexkit.io/support.
saved_account_unknown = La bóveda no sabe de qué cuenta es la sesión guardada.
    .help = Compruébalo antes de reemplazarla. No se ha reemplazado nada.
saved_item_unreadable = La bóveda no puede leer un elemento guardado.
    .help = Mira qué elemento hay que reemplazar.
secret_key_placeholder = Esto parece más un texto de ejemplo que una clave de API.
    .help = Pega la clave que te dio el servicio.
secret_key_too_short = Esta clave de API es demasiado corta.
    .help = Pega la clave completa que te dio el servicio.
secret_key_unsendable = La clave de API contiene un carácter que no se puede enviar al servicio.
    .help = Vuelve a copiar la clave y comprueba que no sobren caracteres.
shared_login_update_needed = { $computer ->
        [here] En este equipo faltan algunas sesiones compartidas o no están al día.
        [unnamed] En un equipo faltan algunas sesiones compartidas o no están al día.
       *[other] En { $computer } faltan algunas sesiones compartidas o no están al día.
    }
    .help = { $computer ->
        [here] Actualiza CortexKit en este equipo.
        [unnamed] Actualiza CortexKit en ese equipo.
       *[other] Actualiza CortexKit en { $computer }.
    }
store_damaged = Los datos de la bóveda están dañados.
    .help = Envía un informe de diagnóstico antes de cambiar nada. Una clave de recuperación no puede reparar datos dañados.
store_newer = Estos datos se guardaron con una versión más reciente de «{ -credential-vault }».
    .help = Actualiza CortexKit para abrirlos.
store_not_private = { $computer ->
        [here] Otras cuentas de este equipo pueden acceder a algunos archivos de la bóveda.
        [unnamed] Otras cuentas de ese equipo pueden acceder a algunos archivos de la bóveda.
       *[other] Otras cuentas de { $computer } pueden acceder a algunos archivos de la bóveda.
    }
    .help = Asegúrate de que solo tu propia cuenta de usuario pueda abrir la carpeta de la bóveda y sus archivos.
store_unreadable = La bóveda no puede leer sus datos.
    .help = Comprueba que el disco no esté lleno. Después, reinicia «{ -credential-vault }».
sync_failed = Las claves de API guardadas no se sincronizan con otro equipo.
    .help = Mira el estado de la sincronización para saber por qué.
sync_item_unreadable = { $computer ->
        [here] Una clave de API guardada no se puede abrir aquí, así que este equipo no envía cambios.
        [unnamed] Una clave de API guardada no se puede abrir en un equipo, así que desde allí no se envían cambios.
       *[other] Una clave de API guardada no se puede abrir en { $computer }, así que desde allí no se envían cambios.
    }
    .help = Mira el estado de la sincronización para ver cuál es el problema.
sync_key_unverified = La bóveda no puede verificar la clave que se usa para sincronizar con otro equipo.
    .help = Actualiza CortexKit en los dos equipos.
sync_too_many_keys = { $computer ->
        [here] Este equipo tiene demasiadas claves de API guardadas para sincronizarlas.
        [unnamed] Un equipo tiene demasiadas claves de API guardadas para sincronizarlas.
       *[other] { $computer } tiene demasiadas claves de API guardadas para sincronizarlas.
    }
    .help = Mira qué claves de API ya no necesitas.
sync_update_needed = Esta bóveda no puede leer un cambio hecho en otro equipo.
    .help = { $computer ->
        [here] Actualiza CortexKit en este equipo.
        [unnamed] Actualiza CortexKit en el equipo donde está la bóveda.
       *[other] Actualiza CortexKit en { $computer }.
    }
transfer_approval_invalid = La bóveda del otro equipo no pudo verificar la aprobación.
    .help = Comprueba que el dispositivo con el que apruebas siga conectado allí y vuelve a intentarlo.
transfer_approvals_unavailable = La bóveda del otro equipo no pudo comprobar si puede pedir una aprobación allí.
    .help = Revisa Alfonso en ese equipo y vuelve a intentarlo.
transfer_binding_changed = Ya no se pudo verificar la conexión con el otro equipo.
    .help = Revisa el otro equipo en «{ -connected-devices }» antes de volver a intentarlo.
transfer_capacity = La bóveda del otro equipo no puede recibir más solicitudes en este momento.
    .help = Vuelve a intentarlo cuando terminen las que tiene abiertas.
transfer_clock = Es posible que los relojes de los dos equipos no marquen la misma hora.
    .help = Comprueba la fecha y la hora en los dos equipos y vuelve a intentarlo.
transfer_computer_removed = { $computer ->
        [here] Se ha quitado este equipo de tu cuenta.
        [unnamed] Se ha quitado ese equipo de tu cuenta.
       *[other] Se ha quitado el equipo { $computer } de tu cuenta.
    }
    .help = { $computer ->
        [here] Vuelve a iniciar sesión en tu cuenta desde este equipo y después inténtalo de nuevo.
        [unnamed] Vuelve a iniciar sesión en tu cuenta desde ese equipo y después inténtalo de nuevo.
       *[other] Vuelve a iniciar sesión en tu cuenta desde ese equipo y después inténtalo de nuevo.
    }
transfer_expired = Se acabó el tiempo para aprobar la solicitud.
    .help = Vuelve a pedir la clave de recuperación si aún la necesitas.
transfer_key_unavailable = El otro equipo no puede compartir la clave de recuperación solicitada.
    .help = Comprueba la clave de recuperación de ese equipo antes de volver a intentarlo.
transfer_name_unusable = La bóveda no pudo usar los nombres de los equipos que envió el otro equipo.
    .help = Revisa los nombres en «{ -connected-devices }» y vuelve a intentarlo.
transfer_no_reader = En este momento, nadie puede aprobar esto en el otro equipo.
    .help = Abre Alfonso allí e inicia sesión si te lo pide, o usa un teléfono vinculado con ese equipo. Puede que haya que actualizar Alfonso.
transfer_process_changed = La bóveda del otro equipo se reinició durante la solicitud.
    .help = Vuelve a intentarlo cuando esté en marcha.
transfer_receiver_busy = { $computer ->
        [here] El otro equipo ya tiene abierta una solicitud de este equipo.
        [unnamed] El otro equipo ya tiene abierta una solicitud del mismo equipo.
       *[other] El otro equipo ya tiene abierta una solicitud de { $computer }.
    }
    .help = Vuelve a intentarlo cuando esa solicitud se cierre o recházala allí.
transfer_reply_invalid = La bóveda no pudo verificar la respuesta del otro equipo.
    .help = Comprueba que Alfonso esté al día en los dos equipos y vuelve a intentarlo.
transfer_request_conflict = La bóveda del otro equipo tiene información diferente sobre esta solicitud.
    .help = Mira el estado de la bóveda antes de volver a intentarlo.
transfer_request_unknown = La bóveda del otro equipo no encontró la solicitud.
    .help = Mira el estado de la bóveda antes de volver a intentarlo.
transfer_sender_changed = La conexión con el otro equipo cambió durante la solicitud, por ejemplo porque ese equipo se reinició.
    .help = Vuelve a intentarlo cuando ese equipo esté conectado de nuevo. Si vuelve a ocurrir, revísalo en «{ -connected-devices }».
transfer_sender_unavailable = La bóveda del otro equipo no respondió.
    .help = Asegúrate de que ese equipo esté en línea y su bóveda esté abierta. Después, vuelve a intentarlo.
transfer_version = La «{ -credential-vault }» del otro equipo no admite esta solicitud.
    .help = Actualízala en ese equipo.
vault_folder_moved = La clave de la bóveda solo funciona si la carpeta está en su ubicación original.
    .help = Devuelve la carpeta a su ubicación original. Un acceso directo no sirve.
vault_folder_moved_recoverable = La clave de la bóveda solo funciona si la carpeta está en su ubicación original.
    .help = Devuelve la carpeta a su ubicación original o usa tu clave de recuperación.
vault_in_roaming_folder = La bóveda sigue en la carpeta Roaming de Windows.
    .help = Muévela a la carpeta Local antes de iniciar «{ -credential-vault }».
vault_locked = La bóveda está bloqueada.
    .help = { $computer ->
        [here] Mira el estado de la bóveda en este equipo.
        [unnamed] Mira el estado de la bóveda en ese equipo.
       *[other] Mira el estado de la bóveda en { $computer }.
    }
vault_stalled = «{ -credential-vault }» ha dejado de comprobar su propio estado.
    .help = Reinicia «{ -credential-vault }».
vault_update_needed = La «{ -credential-vault }» del otro equipo no admite esta solicitud.
    .help = Actualízala en ese equipo.
writer_changed = Otro programa se ha hecho cargo de los datos de la bóveda. Esta bóveda ya no guarda los cambios.
    .help = Reinicia «{ -credential-vault }».
