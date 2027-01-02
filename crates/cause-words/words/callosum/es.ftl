account_deleted = { $computer ->
        [here] Este equipo ya no tiene la sesión iniciada, porque su cuenta de CortexKit se eliminó. Sus vinculaciones se conservan.
        [unnamed] Ese equipo ya no tiene la sesión iniciada, porque su cuenta de CortexKit se eliminó. Sus vinculaciones se conservan.
       *[other] { $computer } ya no tiene la sesión iniciada, porque su cuenta de CortexKit se eliminó. Sus vinculaciones se conservan.
    }
account_key_changed = { $computer ->
        [here] Tu cuenta presenta una clave de firma distinta de la que conoce este equipo, así que el equipo no se conecta a la cuenta.
        [unnamed] Tu cuenta presenta una clave de firma distinta de la que conoce ese equipo, así que el equipo no se conecta a la cuenta.
       *[other] Tu cuenta presenta una clave de firma distinta de la que conoce { $computer }, así que el equipo no se conecta a la cuenta.
    }
    .help = { $computer ->
        [here] Esto nunca ocurre por sí solo. No inicies sesión en este equipo y pide ayuda en cortexkit.io/support.
        [unnamed] Esto nunca ocurre por sí solo. No inicies sesión en ese equipo y pide ayuda en cortexkit.io/support.
       *[other] Esto nunca ocurre por sí solo. No inicies sesión en { $computer } y pide ayuda en cortexkit.io/support.
    }
account_refused_computer = { $computer ->
        [here] Tu cuenta de CortexKit rechazó la conexión de este equipo. Las conexiones directas siguen funcionando.
        [unnamed] Tu cuenta de CortexKit rechazó la conexión de ese equipo. Las conexiones directas siguen funcionando.
       *[other] Tu cuenta de CortexKit rechazó la conexión de { $computer }. Las conexiones directas siguen funcionando.
    }
    .help = Comprueba que el equipo siga siendo uno de tus dispositivos.
account_unreachable = { $computer ->
        [here] { $since ->
                [missing] No hay conexión con tu cuenta de CortexKit en este momento. En la misma red, tus dispositivos se siguen conectando.
               *[other] No hay conexión con tu cuenta de CortexKit desde: { $since }. En la misma red, tus dispositivos se siguen conectando.
            }
        [unnamed] { $since ->
                [missing] Ese equipo no tiene conexión con tu cuenta de CortexKit en este momento. En la misma red, tus dispositivos se siguen conectando.
               *[other] Ese equipo no tiene conexión con tu cuenta de CortexKit desde: { $since }. En la misma red, tus dispositivos se siguen conectando.
            }
       *[other] { $since ->
                [missing] { $computer } no tiene conexión con tu cuenta de CortexKit en este momento. En la misma red, tus dispositivos se siguen conectando.
               *[other] { $computer } no tiene conexión con tu cuenta de CortexKit desde: { $since }. En la misma red, tus dispositivos se siguen conectando.
            }
    }
    .help = Comprueba si un cortafuegos o un proxy bloquea rdv.cortexkit.io.
add_computer_already_connected = { $computer ->
        [here] Este equipo ya está en tu cuenta y funciona junto con tus otros equipos.
        [unnamed] Ese equipo ya está en tu cuenta y funciona junto con tus otros equipos.
       *[other] { $computer } ya está en tu cuenta y funciona junto con tus otros equipos.
    }
add_computer_in_other_account = { $computer ->
        [here] Este equipo ya está en una cuenta.
        [unnamed] Ese equipo ya está en una cuenta.
       *[other] { $computer } ya está en una cuenta.
    }
    .help = Antes de usarlo en otra cuenta, quítalo de la cuenta en la que está.
add_computer_not_confirmed = { $computer ->
        [here] Nadie confirmó en este equipo, así que no muestra ningún código.
        [unnamed] Nadie confirmó en ese equipo, así que no muestra ningún código.
       *[other] Nadie confirmó en { $computer }, así que el equipo no muestra ningún código.
    }
add_computer_over = Este código ya no sirve.
    .help = Muestra uno nuevo.
add_computer_too_many_codes = { $computer ->
        [here] Se gastaron demasiados códigos sin que se añadiera este equipo.
        [unnamed] Se gastaron demasiados códigos sin que se añadiera ese equipo.
       *[other] Se gastaron demasiados códigos sin que se añadiera el equipo { $computer }.
    }
    .help = Espera un rato y después muestra uno nuevo.
add_computer_waiting = { $computer ->
        [here] Ya está permitido añadir este equipo, pero todavía no se ha terminado de añadir.
        [unnamed] Ya está permitido añadir ese equipo, pero todavía no se ha terminado de añadir.
       *[other] Ya está permitido añadir { $computer }, pero todavía no se ha terminado de añadir.
    }
    .help = Primero termina de añadirlo. Para deshacerlo, ejecuta el comando.
address_unusable = { $why ->
        [in_use] Otro programa usa { $address }, así que los dispositivos se conectan a través de tu cuenta y no directamente.
        [not_here] { $computer ->
                [here] Este equipo no tiene la dirección { $address }, así que los dispositivos se conectan a través de tu cuenta y no directamente.
                [unnamed] Ese equipo no tiene la dirección { $address }, así que los dispositivos se conectan a través de tu cuenta y no directamente.
               *[other] { $computer } no tiene la dirección { $address }, así que los dispositivos se conectan a través de tu cuenta y no directamente.
            }
        [not_allowed] { $computer ->
                [here] Este equipo no permite usar { $address }, así que los dispositivos se conectan a través de tu cuenta y no directamente.
                [unnamed] Ese equipo no permite usar { $address }, así que los dispositivos se conectan a través de tu cuenta y no directamente.
               *[other] { $computer } no permite usar { $address }, así que los dispositivos se conectan a través de tu cuenta y no directamente.
            }
       *[other] No se puede usar { $address }, así que los dispositivos se conectan a través de tu cuenta y no directamente.
    }
    .help = Libera el puerto o cambia la dirección y reinicia «{ -connected-devices }».
app_proof_missing = El teléfono no pudo demostrar que usa una versión publicada de Alfonso.
    .help = Instala Alfonso desde la tienda de aplicaciones del teléfono y empieza de nuevo.
backup_list_old = Falta la lista de lo que las copias de seguridad deben incluir de «{ -connected-devices }», o está anticuada. Es posible que en las copias hechas desde entonces falten tus dispositivos vinculados.
    .help = Reinicia «{ -connected-devices }».
bus_unreachable = «{ -connected-devices }» lleva { $for } sin poder conectar con el «{ -message-bus }». Mientras tanto, otras partes de CortexKit no se enteran de qué dispositivos has quitado.
    .help = Comprueba que el «{ -message-bus }» esté en marcha.
changes_full = { $computer ->
        [here] Un dispositivo vinculado no puede cambiar nada en este equipo, porque demasiados de sus cambios anteriores siguen sin confirmar.
        [unnamed] Un dispositivo vinculado no puede cambiar nada en ese equipo, porque demasiados de sus cambios anteriores siguen sin confirmar.
       *[other] Un dispositivo vinculado no puede cambiar nada en { $computer }, porque demasiados de sus cambios anteriores siguen sin confirmar.
    }
    .help = Abre Alfonso en ese dispositivo y déjalo abierto un minuto.
check_failed = «{ -connected-devices }» no pudo comprobar su propio estado.
    .help = Si sigue así, reinicia «{ -connected-devices }».
check_unfinished = Esta vez no se pudieron comprobar los datos de «{ -connected-devices }». Eso no significa que tengan algún problema.
    .help = Deja que CortexKit se revise a sí mismo otra vez.
code_expired = Este código ya no es válido.
    .help = Muestra uno nuevo en el equipo.
code_not_from_account = El equipo que muestra este código no está en tu cuenta.
    .help = Comprueba que los dos tengan la sesión iniciada en la misma cuenta.
code_too_new = Este código viene de una versión más reciente de CortexKit.
    .help = Actualiza Alfonso.
code_unknown = Esto no es un código de vinculación.
    .help = Escanea el que muestra el equipo.
codes_differ = Los códigos de los dos dispositivos no coinciden, así que no se vinculó nada. Es posible que alguien se haya interpuesto entre ellos.
    .help = Vuelve a intentarlo en una red de confianza.
companion_not_accepted = { $computer ->
        [here] Este equipo todavía no se ha añadido del todo.
        [unnamed] Ese equipo todavía no se ha añadido del todo.
       *[other] { $computer } todavía no se ha añadido del todo.
    }
    .help = Pulsa primero «Continuar».
companion_not_added_by_code = { $computer ->
        [here] Este equipo no se añadió con un código, así que Alfonso no se puede añadir automáticamente junto con el equipo.
        [unnamed] Ese equipo no se añadió con un código, así que Alfonso no se puede añadir automáticamente junto con el equipo.
       *[other] { $computer } no se añadió con un código, así que Alfonso no se puede añadir automáticamente junto con el equipo.
    }
    .help = { $computer ->
        [here] Inicia sesión en Alfonso.
        [unnamed] Inicia sesión en Alfonso en ese equipo.
       *[other] Inicia sesión en Alfonso en ese equipo.
    }
companion_not_allowed = { $computer ->
        [here] El Alfonso de este equipo no se pudo añadir automáticamente a tu cuenta.
        [unnamed] El Alfonso de ese equipo no se pudo añadir automáticamente a tu cuenta.
       *[other] El Alfonso de { $computer } no se pudo añadir automáticamente a tu cuenta.
    }
    .help = { $computer ->
        [here] Inicia sesión en Alfonso.
        [unnamed] Inicia sesión en Alfonso en ese equipo.
       *[other] Inicia sesión en Alfonso en ese equipo.
    }
computer_add_unfinished = { $reason ->
        [code_unreadable] Esto no es un código para añadir un equipo. Escribe los 12 dígitos que muestra el equipo nuevo o escanea su código.
        [wrong_code] El código no coincide. El equipo nuevo muestra ahora otro; usa ese.
        [too_many_codes] Demasiados códigos no sirvieron. Espera un rato antes de volver a intentarlo.
        [no_answer] El equipo nuevo no respondió a tiempo. Comprueba que esté encendido y que siga mostrando un código.
        [update_here] { $computer ->
                [here] La versión de «{ -connected-devices }» de este equipo es demasiado antigua para esto. Actualízala en este equipo y vuelve a intentarlo.
                [unnamed] La versión de «{ -connected-devices }» del equipo que debe añadir el nuevo es demasiado antigua para esto. Actualízala allí y vuelve a intentarlo.
               *[other] La versión de «{ -connected-devices }» de { $computer } es demasiado antigua para esto. Actualízala allí y vuelve a intentarlo.
            }
        [update_there] La versión de «{ -connected-devices }» del equipo nuevo es demasiado antigua para esto. Actualízala en el equipo nuevo y vuelve a intentarlo.
        [in_other_account] El equipo nuevo ya está en otra cuenta. Quítalo primero de esa cuenta.
        [this_computer] { $computer ->
                [here] Este es el código de este mismo equipo. Escríbelo en un dispositivo que ya tengas en tu cuenta.
                [unnamed] Este es el código del mismo equipo en el que lo escribiste. Escríbelo en un dispositivo que ya tengas en tu cuenta.
               *[other] Este es el código del propio equipo { $computer }. Escríbelo en un dispositivo que ya tengas en tu cuenta.
            }
        [not_enrolled] { $computer ->
                [here] Este equipo no está en tu cuenta de CortexKit, así que no puede añadir otro.
                [unnamed] El equipo que debe añadir el nuevo no está en tu cuenta de CortexKit, así que no puede añadir otro.
               *[other] { $computer } no está en tu cuenta de CortexKit, así que no puede añadir otro equipo.
            }
        [not_offered] Todavía no se pueden añadir equipos a tu cuenta con un código.
        [not_connected] No hay conexión con tu cuenta en este momento. Comprueba la conexión a internet.
        [busy] { $computer ->
                [here] Este equipo ya está añadiendo otro. Termina eso primero.
                [unnamed] Ese equipo ya está añadiendo otro. Termina eso primero.
               *[other] { $computer } ya está añadiendo otro. Termina eso primero.
            }
        [changed] Mientras tanto, algo cambió en el equipo nuevo. Vuelve a mirarlo antes de permitir que se añada.
        [over] Esta solicitud ya se respondió o caducó.
        [already_joined] El equipo nuevo ya está en tu cuenta. Si quieres deshacerlo, quítalo de tu cuenta.
        [declined] No permitiste añadir el equipo nuevo, así que no se añadió.
        [not_stored] El equipo nuevo no pudo guardar tu respuesta, así que no se añadió. Vuelve a intentarlo con un código nuevo.
        [interrupted] { $computer ->
                [here] Este equipo se reinició demasiado pronto, así que el nuevo no se añadió. Vuelve a intentarlo con un código nuevo.
                [unnamed] El equipo que debía añadir el nuevo se reinició demasiado pronto, así que el nuevo no se añadió. Vuelve a intentarlo con un código nuevo.
               *[other] { $computer } se reinició demasiado pronto, así que el equipo nuevo no se añadió. Vuelve a intentarlo con un código nuevo.
            }
        [ended] El equipo nuevo no se unió a tu cuenta a tiempo, así que no se añadió. Vuelve a intentarlo con un código nuevo.
        [add_not_found] Ya no hay ningún equipo esperando con este código. Muestra uno nuevo en el equipo nuevo.
        [enroll_limit] Tu cuenta ha alcanzado el límite de dispositivos. Quita uno primero.
        [key_limit] Tu cuenta ha alcanzado el límite de dispositivos. Quita uno primero.
        [account_deletion_pending] Tu cuenta está a punto de eliminarse, así que no se puede añadir ningún equipo.
        [approval_unavailable] Tu cuenta no acepta aprobaciones en este momento. Vuelve a intentarlo más tarde.
        [add_limit] Tu cuenta te pide que esperes antes de añadir otro equipo.
        [rate_limited] Tu cuenta te pide que esperes antes de volver a intentarlo.
        [challenge_limit] Tu cuenta te pide que esperes antes de volver a intentarlo.
        [enrolled_elsewhere] El equipo nuevo ya está en otra cuenta. Quítalo primero de esa cuenta.
        [enroll_conflict] El equipo nuevo ya está en tu cuenta.
        [key_retired] El equipo nuevo necesita una clave nueva para tu cuenta. Vuelve a empezar en el equipo nuevo.
       *[other] No se pudo añadir el equipo nuevo. Vuelve a intentarlo con un código nuevo.
    }
computer_away = { $target ->
        [unnamed] { $since ->
                [missing] No se puede conectar con ese equipo. Es posible que esté apagado, en reposo o sin conexión.
               *[other] No hay conexión con ese equipo desde: { $since }. Es posible que esté apagado, en reposo o sin conexión.
            }
       *[other] { $since ->
                [missing] No se puede conectar con { $target }. Es posible que esté apagado, en reposo o sin conexión.
               *[other] No hay conexión con { $target } desde: { $since }. Es posible que esté apagado, en reposo o sin conexión.
            }
    }
computer_hung_up = { $target ->
        [unnamed] La conexión con ese equipo se cerró sin indicar el motivo.
       *[other] La conexión con { $target } se cerró sin indicar el motivo.
    }
computer_lists_failed = Un equipo vinculado no pudo comunicar lo que ofrece, así que es posible que aquí no se muestre todo lo que ofrece.
    .help = Actualiza CortexKit en los dos equipos.
computer_needs_permission = { $computer ->
        [here] { $target ->
                [unnamed] Otro equipo no permite que este equipo añada dispositivos.
               *[other] { $target } no permite que este equipo añada dispositivos.
            }
        [unnamed] { $target ->
                [unnamed] Otro equipo no permite que ese equipo añada dispositivos.
               *[other] { $target } no permite que ese equipo añada dispositivos.
            }
       *[other] { $target ->
                [unnamed] Otro equipo no permite que { $computer } añada dispositivos.
               *[other] { $target } no permite que { $computer } añada dispositivos.
            }
    }
    .help = { $target ->
        [unnamed] Permítelo allí.
       *[other] Permítelo en { $target }.
    }
computer_needs_update = { $target ->
        [unnamed] La versión de CortexKit de ese equipo es demasiado antigua para esto.
       *[other] La versión de CortexKit de { $target } es demasiado antigua para esto.
    }
    .help = Actualízala allí.
computer_removed = { $computer ->
        [here] Se ha quitado este equipo de tu cuenta.
        [unnamed] Se ha quitado ese equipo de tu cuenta.
       *[other] Se ha quitado el equipo { $computer } de tu cuenta.
    }
    .help = { $computer ->
        [here] Para volver a añadirlo, inicia sesión en él y después vincúlalo.
        [unnamed] Para volver a añadirlo, inicia sesión allí y después vincúlalo.
       *[other] Para volver a añadirlo, inicia sesión allí y después vincúlalo.
    }
computer_replaced = { $computer ->
        [here] Otro de tus equipos sustituyó a este el { DAY($at) }. Los Fonsos del equipo sustituido trabajan ahora en el que lo reemplazó.
        [unnamed] Otro de tus equipos sustituyó a ese equipo el { DAY($at) }. Los Fonsos del equipo sustituido trabajan ahora en el que lo reemplazó.
       *[other] Otro de tus equipos sustituyó a { $computer } el { DAY($at) }. Los Fonsos del equipo sustituido trabajan ahora en el que lo reemplazó.
    }
    .help = { $computer ->
        [here] También puedes conservar este equipo como un equipo nuevo. Los Fonsos se quedan en el equipo que lo reemplazó.
        [unnamed] También puedes conservar ese equipo como un equipo nuevo. Los Fonsos se quedan en el equipo que lo reemplazó.
       *[other] También puedes conservar { $computer } como un equipo nuevo. Los Fonsos se quedan en el equipo que lo reemplazó.
    }
computer_restarting = { $target ->
        [unnamed] CortexKit se está reiniciando en ese equipo.
       *[other] CortexKit se está reiniciando en { $target }.
    }
    .help = Vuelve a intentarlo en un minuto.
computer_waiting_for_continue = { $target ->
        [unnamed] Ese equipo espera a que alguien pulse allí «Continuar».
       *[other] { $target } espera a que alguien pulse allí «Continuar».
    }
connection_lost = { $target ->
        [unnamed] La conexión con ese equipo se perdió antes de que llegara la respuesta.
       *[other] La conexión con { $target } se perdió antes de que llegara la respuesta.
    }
device_changed = Algo del dispositivo cambió durante la vinculación, así que no se vinculó.
    .help = Empieza de nuevo.
device_gone = El dispositivo ya no está en tu cuenta, así que no se vinculó.
    .help = Comprueba que tenga la sesión iniciada en tu cuenta.
device_key_unusable = Este dispositivo no pudo usar su propia clave.
    .help = Reinicia la aplicación. Si sigue así, vuelve a vincular el dispositivo.
device_link_failed = La conexión con un dispositivo vinculado terminó con un error.
    .help = Si sigue así, actualiza CortexKit en los dos dispositivos.
device_list_missing = Aún no se ha podido leer la lista de tus dispositivos.
    .help = Comprueba la conexión a internet y espera un momento.
device_needs_update = La versión en uso de Alfonso es demasiado antigua para esto.
    .help = Actualiza Alfonso.
device_not_pairable = El dispositivo que elegiste no se puede vincular en este momento.
    .help = Mira la lista otra vez y vuelve a elegirlo.
device_settings_unread = No se pudieron leer los ajustes guardados de tus dispositivos vinculados.
    .help = Reinicia «{ -connected-devices }». Si sigue así, deja que CortexKit se revise a sí mismo.
devices_cannot_connect = Ninguno de tus dispositivos vinculados está conectado, y al menos uno no se puede conectar.
    .help = Mira los dispositivos para ver el motivo.
devices_held = Se recuperó una lista de dispositivos antigua y no se sabe cuáles habías desvinculado desde entonces. Por eso no se permite que se conecte ningún dispositivo.
    .help = Vuelve a vincular los dispositivos que quieras usar.
history_broken = { $computer ->
        [here] El registro de lo que hicieron los dispositivos en este equipo está dañado. Algo en él se modificó o falta.
        [unnamed] El registro de lo que hicieron los dispositivos en ese equipo está dañado. Algo en él se modificó o falta.
       *[other] El registro de lo que hicieron los dispositivos en { $computer } está dañado. Algo en él se modificó o falta.
    }
    .help = Envía un informe de diagnóstico para que se pueda encontrar la causa.
history_not_kept = { $computer ->
        [here] En este momento no se registra lo que hacen los dispositivos en este equipo.
        [unnamed] En este momento no se registra lo que hacen los dispositivos en ese equipo.
       *[other] En este momento no se registra lo que hacen los dispositivos en { $computer }.
    }
    .help = Deja que CortexKit se revise a sí mismo.
identity_in_two_places = { $computer ->
        [here] Otro equipo usa la misma identidad de CortexKit que este. Esto ocurre, por ejemplo, después de copiar una carpeta de usuario. Mientras sea así, tus dispositivos se conectan unas veces a uno y otras veces al otro.
        [unnamed] Otro equipo usa la misma identidad de CortexKit que ese equipo. Esto ocurre, por ejemplo, después de copiar una carpeta de usuario. Mientras sea así, tus dispositivos se conectan unas veces a uno y otras veces al otro.
       *[other] Otro equipo usa la misma identidad de CortexKit que { $computer }. Esto ocurre, por ejemplo, después de copiar una carpeta de usuario. Mientras sea así, tus dispositivos se conectan unas veces a uno y otras veces al otro.
    }
    .help = Quita CortexKit del equipo en el que no quieras conservarlo. Sus ajustes y datos se conservan.
identity_missing = { $computer ->
        [here] La identidad de este equipo ya no está en la bóveda, así que ningún dispositivo puede conectarse al equipo.
        [unnamed] La identidad de ese equipo ya no está en la bóveda, así que ningún dispositivo puede conectarse al equipo.
       *[other] La identidad de { $computer } ya no está en la bóveda, así que ningún dispositivo puede conectarse al equipo.
    }
    .help = { $computer ->
        [here] Recupera los datos anteriores de la bóveda. Si no los tienes, este equipo puede empezar de cero como un equipo nuevo. Entonces tendrás que volver a vincular tus dispositivos.
        [unnamed] Recupera los datos anteriores de la bóveda. Si no los tienes, ese equipo puede empezar de cero como un equipo nuevo. Entonces tendrás que volver a vincular tus dispositivos con él.
       *[other] Recupera los datos anteriores de la bóveda. Si no los tienes, { $computer } puede empezar de cero como un equipo nuevo. Entonces tendrás que volver a vincular tus dispositivos con él.
    }
identity_of_another_computer = { $computer ->
        [here] La bóveda de este equipo contiene la identidad de otro equipo, así que ningún dispositivo puede conectarse.
        [unnamed] La bóveda de ese equipo contiene la identidad de otro equipo, así que ningún dispositivo puede conectarse.
       *[other] La bóveda de { $computer } contiene la identidad de otro equipo, así que ningún dispositivo puede conectarse.
    }
    .help = { $computer ->
        [here] Recupera los datos de la bóveda propios de este equipo. Si no los tienes, este equipo puede empezar de cero como un equipo nuevo. Entonces tendrás que volver a vincular tus dispositivos.
        [unnamed] Recupera los datos de la bóveda propios de ese equipo. Si no los tienes, ese equipo puede empezar de cero como un equipo nuevo. Entonces tendrás que volver a vincular tus dispositivos con él.
       *[other] Recupera los datos de la bóveda propios de { $computer }. Si no los tienes, { $computer } puede empezar de cero como un equipo nuevo. Entonces tendrás que volver a vincular tus dispositivos con él.
    }
identity_put_aside = { $computer ->
        [here] La identidad de este equipo se guardó aparte en la bóveda, así que ningún dispositivo puede conectarse al equipo.
        [unnamed] La identidad de ese equipo se guardó aparte en la bóveda, así que ningún dispositivo puede conectarse al equipo.
       *[other] La identidad de { $computer } se guardó aparte en la bóveda, así que ningún dispositivo puede conectarse al equipo.
    }
    .help = { $computer ->
        [here] Ejecuta el comando para volver a ponerla en su sitio. Después, reinicia «{ -connected-devices }» con este comando: ck module restart callosum
        [unnamed] Ejecuta el comando en ese equipo para volver a ponerla en su sitio. Después, reinicia allí «{ -connected-devices }» con este comando: ck module restart callosum
       *[other] Ejecuta el comando en { $computer } para volver a ponerla en su sitio. Después, reinicia allí «{ -connected-devices }» con este comando: ck module restart callosum
    }
identity_waiting = «{ -connected-devices }» espera a la «{ -credential-vault }». Hasta que responda, ningún dispositivo puede conectarse.
internal_fault = Se produjo un error en «{ -connected-devices }».
    .help = Si vuelve a pasar, envía un informe de diagnóstico.
no_answer_in_time = { $target ->
        [unnamed] Ese equipo no respondió a tiempo.
       *[other] { $target } no respondió a tiempo.
    }
no_network = Este dispositivo no está conectado a ninguna red.
no_network_address = { $computer ->
        [here] No se pudieron leer las direcciones de red de este equipo, así que es posible que los dispositivos no lo encuentren directamente.
        [unnamed] No se pudieron leer las direcciones de red de ese equipo, así que es posible que los dispositivos no lo encuentren directamente.
       *[other] No se pudieron leer las direcciones de red de { $computer }, así que es posible que los dispositivos no lo encuentren directamente.
    }
    .help = Comprueba la conexión de red del equipo.
no_way_to_computer = No se pudo establecer ninguna conexión con el equipo.
    .help = Comprueba la conexión a internet de los dos dispositivos.
nobody_can_connect = { $computer ->
        [here] En este momento, un teléfono no puede conectarse a este equipo.
        [unnamed] En este momento, un teléfono no puede conectarse a ese equipo.
       *[other] En este momento, un teléfono no puede conectarse a { $computer }.
    }
    .help = Comprueba la conexión a internet del equipo.
not_allowed_there = { $device ->
        [missing] { $target ->
                [unnamed] Ese equipo no permite que este dispositivo haga eso.
               *[other] { $target } no permite que este dispositivo haga eso.
            }
        [unnamed] { $target ->
                [unnamed] Ese equipo no tiene permiso para hacer eso en el otro.
               *[other] Ese equipo no tiene permiso para hacer eso en { $target }.
            }
       *[other] { $target ->
                [unnamed] { $device } no tiene permiso para hacer eso en el otro equipo.
               *[other] { $device } no tiene permiso para hacer eso en { $target }.
            }
    }
    .help = { $device ->
        [missing] { $target ->
                [unnamed] Permíteselo a este dispositivo allí.
               *[other] Permíteselo a este dispositivo en { $target }.
            }
        [unnamed] { $target ->
                [unnamed] Permítelo en el otro equipo.
               *[other] Permíteselo a ese equipo en { $target }.
            }
       *[other] { $target ->
                [unnamed] Permíteselo a { $device } en el otro equipo.
               *[other] Permíteselo a { $device } en { $target }.
            }
    }
not_from_this_program = Este programa no tiene permiso para pedir eso.
not_in_account = { $computer ->
        [here] Este equipo aún no está en tu cuenta de CortexKit.
        [unnamed] Ese equipo aún no está en tu cuenta de CortexKit.
       *[other] { $computer } aún no está en tu cuenta de CortexKit.
    }
    .help = { $computer ->
        [here] Primero inicia sesión en él.
        [unnamed] Primero inicia sesión allí.
       *[other] Primero inicia sesión allí.
    }
not_paired = { $target ->
        [unnamed] Este dispositivo no está vinculado con ese equipo.
       *[other] Este dispositivo no está vinculado con { $target }.
    }
    .help = Vincúlalos.
not_sent = { $target ->
        [unnamed] La conexión con ese equipo se perdió antes de que se enviara esto.
       *[other] La conexión con { $target } se perdió antes de que se enviara esto.
    }
older_data_here = { $computer ->
        [here] Un dispositivo vinculado conoce claves de este equipo más recientes que las que conoce el propio equipo. Quizá se recuperó una copia de seguridad antigua. Por ahora, es posible que las notificaciones y los mensajes de ese dispositivo no lleguen al equipo.
        [unnamed] Un dispositivo vinculado conoce claves de ese equipo más recientes que las que conoce el propio equipo. Quizá se recuperó una copia de seguridad antigua. Por ahora, es posible que las notificaciones y los mensajes de ese dispositivo no lleguen al equipo.
       *[other] Un dispositivo vinculado conoce claves de { $computer } más recientes que las que conoce el propio equipo. Quizá se recuperó una copia de seguridad antigua. Por ahora, es posible que las notificaciones y los mensajes de ese dispositivo no lleguen al equipo.
    }
    .help = { $device ->
        [missing] Desvincula los dos y vuelve a vincularlos.
        [unnamed] Desvincula los dos y vuelve a vincularlos.
       *[other] Desvincula { $device } y vuelve a vincular ese dispositivo.
    }
outcome_forgotten = { $target ->
        [unnamed] Ese equipo ya no sabe cómo terminó esto.
       *[other] { $target } ya no sabe cómo terminó esto.
    }
    .help = Mira allí cómo quedó.
paired_otherwise = El dispositivo ya está vinculado de otra forma.
    .help = Primero desvincúlalo.
pairing_busy = { $for ->
        [missing] Otra vinculación sigue en curso.
       *[other] Otra vinculación sigue en curso. Vuelve a intentarlo dentro de { $for }.
    }
pairing_changed_meanwhile = { $target ->
        [unnamed] La vinculación con ese equipo cambió mientras tanto, así que no se hizo nada.
       *[other] La vinculación con { $target } cambió mientras tanto, así que no se hizo nada.
    }
    .help = Vuelve a mirar el dispositivo y repite lo que habías pedido.
pairing_declined = { $where ->
        [here] Rechazaste la vinculación.
        [there] La vinculación se rechazó en el otro dispositivo.
       *[other] La vinculación se rechazó.
    }
pairing_expired = Nadie respondió a tiempo, así que no se vinculó nada.
    .help = Empieza de nuevo en los dos dispositivos.
pairing_failed = La vinculación falló.
    .help = Empieza de nuevo en los dos dispositivos.
pairing_failed_there = { $target ->
        [unnamed] La vinculación con ese equipo no se pudo completar.
       *[other] La vinculación con { $target } no se pudo completar.
    }
    .help = Mira allí el motivo.
pairing_interrupted = La vinculación se interrumpió.
    .help = Si el otro dispositivo muestra este como vinculado, desvincúlalo allí. Después empieza de nuevo.
pairing_not_confirmed = No confirmaste las palabras, así que aquí no se vinculó nada.
    .help = Si el equipo muestra este dispositivo como vinculado, desvincúlalo allí.
pairing_over = Este intento de vinculación ha terminado.
    .help = Empieza uno nuevo.
pairing_refused = El equipo puso fin a este intento de vinculación.
    .help = Mira el motivo en el equipo y empieza de nuevo con otro código.
pairing_unanswered = El otro dispositivo no completó la vinculación.
    .help = Empieza de nuevo con otro código.
part_not_answering = { $target ->
        [unnamed] «{ $part }» no responde en ese equipo.
       *[other] «{ $part }» no responde en { $target }.
    }
part_not_offered = { $target ->
        [unnamed] Ese equipo no ofrece «{ $part }».
       *[other] { $target } no ofrece «{ $part }».
    }
part_restoring = { $target ->
        [unnamed] Los datos de «{ $part }» se están restaurando desde una copia de seguridad en ese equipo. Puede tardar horas.
       *[other] Los datos de «{ $part }» se están restaurando desde una copia de seguridad en { $target }. Puede tardar horas.
    }
part_starting = { $target ->
        [unnamed] «{ $part }» se está iniciando en ese equipo.
       *[other] «{ $part }» se está iniciando en { $target }.
    }
permissions_paused = { $computer ->
        [here] Los permisos que diste para todos tus equipos no valen por ahora en este equipo. El equipo estuvo un tiempo fuera de tu cuenta y primero tiene que preguntar a otro de tus equipos si has revocado alguno desde entonces.
        [unnamed] Los permisos que diste para todos tus equipos no valen por ahora en ese equipo. El equipo estuvo un tiempo fuera de tu cuenta y primero tiene que preguntar a otro de tus equipos si has revocado alguno desde entonces.
       *[other] Los permisos que diste para todos tus equipos no valen por ahora en { $computer }. El equipo estuvo un tiempo fuera de tu cuenta y primero tiene que preguntar a otro de tus equipos si has revocado alguno desde entonces.
    }
    .help = Enciende otro de tus equipos.
permissions_unread = { $computer ->
        [here] Es posible que un permiso que revocaste en otro equipo aún valga en este equipo, porque no se han podido leer los cambios de tus otros equipos. Sin leer desde: { $since }.
        [unnamed] Es posible que un permiso que revocaste en otro sitio aún valga en ese equipo, porque no se han podido leer los cambios de tus otros equipos. Sin leer desde: { $since }.
       *[other] Es posible que un permiso que revocaste en otro equipo aún valga en { $computer }, porque no se han podido leer los cambios de tus otros equipos. Sin leer desde: { $since }.
    }
    .help = Comprueba que tu equipo principal esté encendido. Si lo está, envía un informe de diagnóstico.
permissions_wait_for_main = { $computer ->
        [here] { $target ->
                [unnamed] Por ahora, los permisos que diste para todos tus equipos no se aplican a algunas partes de { -cortexkit } en este equipo, porque no hay conexión con tu equipo principal.
               *[other] Por ahora, los permisos que diste para todos tus equipos no se aplican a algunas partes de { -cortexkit } en este equipo, porque no hay conexión con tu equipo principal, { $target }.
            }
        [unnamed] { $target ->
                [unnamed] Por ahora, los permisos que diste para todos tus equipos no se aplican a algunas partes de { -cortexkit } en ese equipo, porque no hay conexión con tu equipo principal.
               *[other] Por ahora, los permisos que diste para todos tus equipos no se aplican a algunas partes de { -cortexkit } en ese equipo, porque no hay conexión con tu equipo principal, { $target }.
            }
       *[other] { $target ->
                [unnamed] Por ahora, los permisos que diste para todos tus equipos no se aplican a algunas partes de { -cortexkit } en { $computer }, porque no hay conexión con tu equipo principal.
               *[other] Por ahora, los permisos que diste para todos tus equipos no se aplican a algunas partes de { -cortexkit } en { $computer }, porque no hay conexión con tu equipo principal, { $target }.
            }
    }
    .help = { $target ->
        [unnamed] Enciende tu equipo principal y comprueba su conexión.
       *[other] Enciende { $target } y comprueba su conexión.
    }
phone_not_verified = { $computer ->
        [here] El teléfono ya no está vinculado y verificado en este equipo.
        [unnamed] El teléfono ya no está vinculado y verificado en ese equipo.
       *[other] El teléfono ya no está vinculado y verificado en { $computer }.
    }
    .help = Vuelve a vincularlo.
port_moved = El puerto { $taken } estaba ocupado, así que «{ -connected-devices }» usa el puerto { $used }.
    .help = No tienes que hacer nada, salvo si creaste una regla del cortafuegos para el puerto anterior. En ese caso, cámbiala.
remote_tools_off = { $computer ->
        [here] Las herramientas de otros equipos están desactivadas para este equipo.
        [unnamed] Las herramientas de otros equipos están desactivadas para ese equipo.
       *[other] Las herramientas de otros equipos están desactivadas para { $computer }.
    }
    .help = Puedes activarlas en los ajustes de «{ -connected-devices }».
removal_too_new = { $computer ->
        [here] Este equipo no puede leer qué permiso revocaste, porque se hizo en un equipo con una versión más reciente de CortexKit.
        [unnamed] Ese equipo no puede leer qué permiso revocaste, porque se hizo en un equipo con una versión más reciente de CortexKit.
       *[other] { $computer } no puede leer qué permiso revocaste, porque se hizo en un equipo con una versión más reciente de CortexKit.
    }
    .help = { $computer ->
        [here] Actualiza CortexKit en este equipo. Hasta entonces, es posible que el permiso aún valga aquí.
        [unnamed] Actualiza CortexKit en el equipo que tiene la versión antigua. Hasta entonces, es posible que el permiso aún valga allí.
       *[other] Actualiza CortexKit en { $computer }. Hasta entonces, es posible que el permiso aún valga allí.
    }
removed_by_computer = { $target ->
        [unnamed] Ese equipo ya no acepta este dispositivo.
       *[other] { $target } ya no acepta este dispositivo.
    }
    .help = Vuelve a vincularlos.
router_port_lost = El router ya no deja entrar directamente a tus dispositivos desde fuera, así que desde fuera se conectan a través de tu cuenta.
    .help = Comprueba el ajuste UPnP de tu router.
same_computer_id = { $target ->
        [unnamed] Ese equipo tiene el mismo ID que otro de tus equipos. Probablemente uno de ellos es una copia del otro.
       *[other] { $target } tiene el mismo ID que otro de tus equipos. Probablemente uno de ellos es una copia del otro.
    }
    .help = Configura CortexKit desde cero en la copia.
saved_request_unreadable = { $computer ->
        [here] No se puede leer la solicitud guardada de este equipo para unirse a tu cuenta.
        [unnamed] No se puede leer la solicitud guardada de ese equipo para unirse a tu cuenta.
       *[other] No se puede leer la solicitud guardada de { $computer } para unirse a tu cuenta.
    }
    .help = { $computer ->
        [here] Quita la solicitud y vuelve a iniciar sesión.
        [unnamed] Quita allí la solicitud y vuelve a iniciar sesión.
       *[other] Quita allí la solicitud y vuelve a iniciar sesión.
    }
settings_not_approved = «{ -connected-devices }» usa los ajustes predeterminados hasta que apruebes los tuyos.
    .help = Revisa tus ajustes y apruébalos.
settings_refused = Los ajustes de «{ -connected-devices }» tienen un error, así que no se usan.
    .help = Corrígelos.
sharing_switch_gone = Esta opción ya no existe para ese dispositivo.
    .help = Mira el dispositivo otra vez.
sign_in_ending = { $computer ->
        [here] No se pudo renovar la sesión en tu cuenta de CortexKit. Termina el { DAY($at) }.
        [unnamed] No se pudo renovar la sesión de ese equipo en tu cuenta de CortexKit. Termina el { DAY($at) }.
       *[other] No se pudo renovar la sesión de { $computer } en tu cuenta de CortexKit. Termina el { DAY($at) }.
    }
    .help = { $computer ->
        [here] Se volverá a intentar automáticamente. Si la sesión ha terminado, vuelve a iniciar sesión.
        [unnamed] Se volverá a intentar automáticamente. Si la sesión ha terminado, vuelve a iniciar sesión allí.
       *[other] Se volverá a intentar automáticamente. Si la sesión ha terminado, vuelve a iniciar sesión allí.
    }
sign_in_needed = { $computer ->
        [here] Este equipo tiene que volver a iniciar sesión en tu cuenta de CortexKit.
        [unnamed] Ese equipo tiene que volver a iniciar sesión en tu cuenta de CortexKit.
       *[other] { $computer } tiene que volver a iniciar sesión en tu cuenta de CortexKit.
    }
    .help = { $computer ->
        [here] Vuelve a iniciar sesión.
        [unnamed] Vuelve a iniciar sesión allí.
       *[other] Vuelve a iniciar sesión allí.
    }
some_devices_cannot_connect = { $count ->
        [one] Dispositivos vinculados: { $total }. No se puede conectar uno.
       *[other] Dispositivos vinculados: { $total }. No se pueden conectar: { $count }.
    }
    .help = Mira los dispositivos para ver el motivo de cada uno.
still_starting = { $target ->
        [unnamed] CortexKit aún se está iniciando en ese equipo.
       *[other] CortexKit aún se está iniciando en { $target }.
    }
store_damaged = { $computer ->
        [here] En este equipo, los datos sobre tus dispositivos vinculados están dañados o no se pueden leer.
        [unnamed] En ese equipo, los datos sobre tus dispositivos vinculados están dañados o no se pueden leer.
       *[other] En { $computer }, los datos sobre tus dispositivos vinculados están dañados o no se pueden leer.
    }
    .help = Repara los datos con el comando de abajo. Tus dispositivos suelen seguir vinculados tras la reparación. Si los datos no se pueden reparar, consulta las instrucciones del enlace.
store_log_large = La base de datos de «{ -connected-devices }» ocupa mucho más espacio del necesario.
    .help = Reinicia «{ -connected-devices }».
target_left_account = { $target ->
        [unnamed] Ese equipo ya no está en tu cuenta.
       *[other] { $target } ya no está en tu cuenta.
    }
too_large = { $most ->
        [missing] Esto es demasiado grande para la conexión.
       *[other] Esto es demasiado grande para la conexión. El máximo es { $most }.
    }
too_many_unconfirmed = { $device ->
        [missing] { $target ->
                [unnamed] Ese equipo no acepta más cambios de este dispositivo, porque demasiados cambios anteriores siguen sin confirmar.
               *[other] { $target } no acepta más cambios de este dispositivo, porque demasiados cambios anteriores siguen sin confirmar.
            }
        [unnamed] { $target ->
                [unnamed] Ese equipo no puede enviar más cambios al otro, porque demasiados cambios anteriores siguen sin confirmar.
               *[other] { $target } no acepta más cambios de ese equipo, porque demasiados cambios anteriores siguen sin confirmar.
            }
       *[other] { $target ->
                [unnamed] El otro equipo no acepta más cambios de { $device }, porque demasiados cambios anteriores siguen sin confirmar.
               *[other] { $target } no acepta más cambios de { $device }, porque demasiados cambios anteriores siguen sin confirmar.
            }
    }
    .help = { $device ->
        [missing] Deja la aplicación abierta un minuto para que se confirmen.
        [unnamed] Deja ese equipo encendido un minuto para que se confirmen.
       *[other] Deja { $device } encendido un minuto para que se confirmen.
    }
too_much_at_once = { $target ->
        [unnamed] Hay demasiadas cosas en curso a la vez con ese equipo.
       *[other] Hay demasiadas cosas en curso a la vez con { $target }.
    }
    .help = Espera un momento.
unpaired_again = { $count ->
        [one] Se recuperó una lista de dispositivos antigua. Por eso se volvió a desvincular un dispositivo que ya habías desvinculado.
        [many] Se recuperó una lista de dispositivos antigua. Por eso se volvieron a desvincular { $count } de dispositivos que ya habías desvinculado.
       *[other] Se recuperó una lista de dispositivos antigua. Por eso se volvieron a desvincular { $count } dispositivos que ya habías desvinculado.
    }
    .help = { $count ->
        [one] Si quieres usarlo, vuelve a vincularlo.
       *[other] Si quieres usar alguno, vuelve a vincularlo.
    }
unpaired_device_fault = Un dispositivo que aún no está vinculado no se puede conectar.
    .help = Mira el dispositivo para ver el motivo.
unpaired_record_damaged = El registro de los dispositivos que desvinculaste está dañado o no se puede leer. Hasta que se repare, no se pueden recuperar dispositivos vinculados de una copia de seguridad. Todo lo demás funciona.
    .help = Envía un informe de diagnóstico para que se pueda reparar.
vault_too_old = «{ -connected-devices }» no puede iniciarse, porque la «{ -credential-vault }» es demasiado antigua.
    .help = Actualiza la «{ -credential-vault }».
words_wrong = Las palabras escritas no coinciden con las del teléfono.
    .help = Empieza de nuevo con otro código.
work_not_confirmed = { $computer ->
        [here] Este equipo está ahora en otra cuenta. Hasta que lo permitas, los Fonsos de este equipo no pueden usar las claves guardadas ni los permisos que les diste.
        [unnamed] Ese equipo está ahora en otra cuenta. Hasta que lo permitas allí, los Fonsos de ese equipo no pueden usar las claves guardadas ni los permisos que les diste.
       *[other] { $computer } está ahora en otra cuenta. Hasta que lo permitas allí, los Fonsos de ese equipo no pueden usar las claves guardadas ni los permisos que les diste.
    }
    .help = { $computer ->
        [here] No se ha borrado nada. Cuando lo permitas, continuará el trabajo de este equipo. Después, vuelve a vincular los dispositivos de la cuenta anterior.
        [unnamed] No se ha borrado nada. Cuando lo permitas allí, continuará el trabajo de ese equipo. Después, vuelve a vincular con él los dispositivos de la cuenta anterior.
       *[other] No se ha borrado nada. Cuando lo permitas en { $computer }, continuará allí el trabajo. Después, vuelve a vincular con ese equipo los dispositivos de la cuenta anterior.
    }
wrong_kind_of_device = El tipo de dispositivo no coincide con el que elegiste.
    .help = Elige el tipo correcto y empieza de nuevo.

### Phrases: the texts of the card that a computer files after its return into the account

ask_until_then = Hasta entonces, los Fonsos en { $target } te preguntan cada vez
back_in_account = { $target }, de vuelta en tu cuenta desde el { DAY($since) }
could_not_reach = No se pudo contactar con
go_on_asking = Los Fonsos en { $target } seguirán preguntándote cada vez hasta que otro de tus equipos esté encendido.
removed_allowed_again = Los permisos que mientras tanto hayas revocado en otro equipo volverían a valer en { $target } hasta que ese otro equipo esté encendido
stop_asking = Los Fonsos en { $target } dejan de preguntarte por lo que permitiste para todos tus equipos
this_computer = Este equipo
unreached_computers = { $computers }
use_permissions_again = ¿Volver a usar los permisos para todos tus equipos?
use_permissions_here = ¿Permitir que los Fonsos en { $target } usen lo que permitiste para todos tus equipos?
use_them_now = Usarlos ahora
wait_for_others = Esperar a los otros equipos
what_can_happen = Qué puede pasar

### Phrases: the questions of "Verify it's you"

accept_new_account_key = { $computer ->
        [here] ¿Aceptar en este equipo la nueva clave de firma de tu cuenta de CortexKit? Confirma solo si el equipo de soporte de CortexKit te lo pidió. Si no, es posible que alguien se esté haciendo pasar por el servicio de cuentas.
        [unnamed] ¿Aceptar en uno de tus equipos la nueva clave de firma de tu cuenta de CortexKit? Confirma solo si el equipo de soporte de CortexKit te lo pidió. Si no, es posible que alguien se esté haciendo pasar por el servicio de cuentas.
       *[other] ¿Aceptar en { $computer } la nueva clave de firma de tu cuenta de CortexKit? Confirma solo si el equipo de soporte de CortexKit te lo pidió. Si no, es posible que alguien se esté haciendo pasar por el servicio de cuentas.
    }
add_computer_that_may_add = { $network ->
        [other] { $replacement ->
                [yes] ¿Añadir «{ $name }»? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API, funcionará con este equipo y otros y podrá añadir otros después.
                                        [unnamed] Podrá usar tus sesiones y claves de API, funcionará con el equipo que pide permiso y otros y podrá añadir otros después.
                                       *[other] Podrá usar tus sesiones y claves de API, funcionará con { $computer } y otros equipos y podrá añadir otros después.
                                    }
                                [1] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API, funcionará con este equipo y uno más y podrá añadir otros después.
                                        [unnamed] Podrá usar tus sesiones y claves de API, funcionará con el equipo que pide permiso y uno más y podrá añadir otros después.
                                       *[other] Podrá usar tus sesiones y claves de API, funcionará con { $computer } y un equipo más y podrá añadir otros después.
                                    }
                               *[other] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API, funcionará con este equipo y { $others } más y podrá añadir otros después.
                                        [unnamed] Podrá usar tus sesiones y claves de API, funcionará con el equipo que pide permiso y { $others } más y podrá añadir otros después.
                                       *[other] Podrá usar tus sesiones y claves de API, funcionará con { $computer } y { $others } equipos más y podrá añadir otros después.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Podrá usar tus sesiones y claves de API, funcionará con este equipo y podrá añadir otros después.
                                [unnamed] Podrá usar tus sesiones y claves de API, funcionará con el equipo que pide permiso y podrá añadir otros después.
                               *[other] Podrá usar tus sesiones y claves de API, funcionará con { $computer } y podrá añadir otros equipos después.
                            }
                    } Otra red: debe esperar 10 min. { $replaces ->
                        [missing] Sustituye una entrada anterior.
                       *[other] Sustituye a «{ $replaces }».
                    }
               *[no] ¿Añadir «{ $name }»? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otros. Podrá añadir otros equipos más adelante.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otros. Podrá añadir otros equipos más adelante.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otros. Podrá añadir otros equipos más adelante.
                                    }
                                [1] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otro. Podrá añadir otros equipos más adelante.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otro. Podrá añadir otros equipos más adelante.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otro. Podrá añadir otros equipos más adelante.
                                    }
                               *[other] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y { $others } más. Podrá añadir otros equipos más adelante.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y { $others } más. Podrá añadir otros equipos más adelante.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y { $others } más. Podrá añadir otros equipos más adelante.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo. Podrá añadir otros equipos más adelante.
                                [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso. Podrá añadir otros equipos más adelante.
                               *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer }. Podrá añadir otros equipos más adelante.
                            }
                    } Está en otra red y esperará diez minutos.
            }
       *[same] { $replacement ->
                [yes] ¿Añadir «{ $name }»? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otros. Podrá añadir otros equipos más adelante.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otros. Podrá añadir otros equipos más adelante.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otros. Podrá añadir otros equipos más adelante.
                                    }
                                [1] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otro. Podrá añadir otros equipos más adelante.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otro. Podrá añadir otros equipos más adelante.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otro. Podrá añadir otros equipos más adelante.
                                    }
                               *[other] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y { $others } más. Podrá añadir otros equipos más adelante.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y { $others } más. Podrá añadir otros equipos más adelante.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y { $others } más. Podrá añadir otros equipos más adelante.
                                    }
                            } { $replaces ->
                                [missing] Sustituye una entrada anterior.
                               *[other] Sustituye la entrada «{ $replaces }».
                            }
                       *[this_only] { $computer ->
                                [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo. Podrá añadir otros equipos más adelante.
                                [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso. Podrá añadir otros equipos más adelante.
                               *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer }. Podrá añadir otros equipos más adelante.
                            } { $replaces ->
                                [missing] Sustituye una entrada anterior.
                               *[other] Sustituye la entrada anterior «{ $replaces }».
                            }
                    }
               *[no] ¿Añadir «{ $name }»? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otros. Podrá añadir otros equipos más adelante.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otros. Podrá añadir otros equipos más adelante.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otros. Podrá añadir otros equipos más adelante.
                                    }
                                [1] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otro. Podrá añadir otros equipos más adelante.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otro. Podrá añadir otros equipos más adelante.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otro. Podrá añadir otros equipos más adelante.
                                    }
                               *[other] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y { $others } más. Podrá añadir otros equipos más adelante.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y { $others } más. Podrá añadir otros equipos más adelante.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y { $others } más. Podrá añadir otros equipos más adelante.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo. Podrá añadir otros equipos más adelante.
                                [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso. Podrá añadir otros equipos más adelante.
                               *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer }. Podrá añadir otros equipos más adelante.
                            }
                    }
            }
    }
add_computer_to_account = { $network ->
        [other] { $replacement ->
                [yes] ¿Añadir «{ $name }»? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otros.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otros.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otros.
                                    }
                                [1] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otro.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otro.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otro.
                                    }
                               *[other] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y { $others } más.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y { $others } más.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y { $others } más.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo.
                                [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso.
                               *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer }.
                            }
                    } Al estar fuera de tu red, debe esperar 10 min. { $replaces ->
                        [missing] Sustituye una entrada anterior.
                       *[other] Sustituye la entrada «{ $replaces }».
                    }
               *[no] ¿Añadir «{ $name }»? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otros.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otros.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otros.
                                    }
                                [1] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otro.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otro.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otro.
                                    }
                               *[other] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y { $others } más.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y { $others } más.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y { $others } más.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo.
                                [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso.
                               *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer }.
                            }
                    } No está en tu red, así que debe esperar diez minutos.
            }
       *[same] { $replacement ->
                [yes] ¿Añadir «{ $name }»? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otros.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otros.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otros.
                                    }
                                [1] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otro.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otro.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otro.
                                    }
                               *[other] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y { $others } más.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y { $others } más.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y { $others } más.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo.
                                [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso.
                               *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer }.
                            }
                    } { $replaces ->
                        [missing] Sustituye una entrada anterior.
                       *[other] Sustituye la entrada anterior «{ $replaces }».
                    }
               *[no] ¿Añadir «{ $name }»? { $scope ->
                        [more] { $others ->
                                [missing] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otros.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otros.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otros.
                                    }
                                [1] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y otro.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y otro.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y otro.
                                    }
                               *[other] { $computer ->
                                        [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo y { $others } más.
                                        [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso y { $others } más.
                                       *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer } y { $others } más.
                                    }
                            }
                       *[this_only] { $computer ->
                                [here] Podrá usar tus sesiones y claves de API y funcionará junto con este equipo.
                                [unnamed] Podrá usar tus sesiones y claves de API y funcionará junto con el equipo que pide permiso.
                               *[other] Podrá usar tus sesiones y claves de API y funcionará junto con { $computer }.
                            }
                    }
            }
    }
allow_alfonso_to_answer_approvals = { $computer ->
        [here] ¿Permitir que el Alfonso de este equipo responda a las solicitudes de aprobación de «{ $target }»?
        [unnamed] ¿Permitir que el Alfonso de uno de tus equipos responda a las solicitudes de aprobación de «{ $target }»?
       *[other] ¿Permitir que el Alfonso de { $computer } responda a las solicitudes de aprobación de «{ $target }»?
    }
allow_device_actions = { $availability ->
        [future_unlisted] { $computer ->
                [here] ¿Permitir que «{ $device }» use estas acciones en este equipo cuando estén disponibles?
                [unnamed] ¿Permitir que «{ $device }» use estas acciones en uno de tus equipos cuando estén disponibles?
               *[other] ¿Permitir que «{ $device }» use estas acciones en { $computer } cuando estén disponibles?
            }
        [future_listed] { $actions ->
                [missing] { $computer ->
                        [here] ¿Permitir que «{ $device }» use estas acciones en este equipo cuando estén disponibles?
                        [unnamed] ¿Permitir que «{ $device }» use estas acciones en uno de tus equipos cuando estén disponibles?
                       *[other] ¿Permitir que «{ $device }» use estas acciones en { $computer } cuando estén disponibles?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] ¿Permitir que «{ $device }» use estas acciones en este equipo cuando estén disponibles: { $actions }?
                                [unnamed] ¿Permitir que «{ $device }» use estas acciones en uno de tus equipos cuando estén disponibles: { $actions }?
                               *[other] ¿Permitir que «{ $device }» use estas acciones en { $computer } cuando estén disponibles: { $actions }?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] ¿Permitir que «{ $device }» use estas acciones en este equipo cuando estén disponibles: { $actions } y más?
                                        [unnamed] ¿Permitir que «{ $device }» use estas acciones en uno de tus equipos cuando estén disponibles: { $actions } y más?
                                       *[other] ¿Permitir que «{ $device }» use estas acciones en { $computer } cuando estén disponibles: { $actions } y más?
                                    }
                               *[other] { $computer ->
                                        [here] ¿Permitir que «{ $device }» use estas acciones en este equipo cuando estén disponibles: { $actions } y { $more } más?
                                        [unnamed] ¿Permitir que «{ $device }» use estas acciones en uno de tus equipos cuando estén disponibles: { $actions } y { $more } más?
                                       *[other] ¿Permitir que «{ $device }» use estas acciones en { $computer } cuando estén disponibles: { $actions } y { $more } más?
                                    }
                            }
                       *[no] { $computer ->
                                [here] ¿Permitir que «{ $device }» use estas acciones en este equipo cuando estén disponibles: { $actions }?
                                [unnamed] ¿Permitir que «{ $device }» use estas acciones en uno de tus equipos cuando estén disponibles: { $actions }?
                               *[other] ¿Permitir que «{ $device }» use estas acciones en { $computer } cuando estén disponibles: { $actions }?
                            }
                    }
            }
       *[available] { $actions ->
                [missing] { $computer ->
                        [here] ¿Permitir que «{ $device }» vuelva a poder hacer esto en este equipo?
                        [unnamed] ¿Permitir que «{ $device }» vuelva a poder hacer esto en uno de tus equipos?
                       *[other] ¿Permitir que «{ $device }» vuelva a poder hacer esto en { $computer }?
                    }
               *[other] { $has_more ->
                        [missing] { $computer ->
                                [here] ¿Permitir que «{ $device }» vuelva a poder hacer esto en este equipo: { $actions }?
                                [unnamed] ¿Permitir que «{ $device }» vuelva a poder hacer esto en uno de tus equipos: { $actions }?
                               *[other] ¿Permitir que «{ $device }» vuelva a poder hacer esto en { $computer }: { $actions }?
                            }
                        [yes] { $more ->
                                [missing] { $computer ->
                                        [here] ¿Permitir que «{ $device }» vuelva a poder hacer esto en este equipo: { $actions } y más?
                                        [unnamed] ¿Permitir que «{ $device }» vuelva a poder hacer esto en uno de tus equipos: { $actions } y más?
                                       *[other] ¿Permitir que «{ $device }» vuelva a poder hacer esto en { $computer }: { $actions } y más?
                                    }
                               *[other] { $computer ->
                                        [here] ¿Permitir que «{ $device }» vuelva a poder hacer esto en este equipo: { $actions } y { $more } más?
                                        [unnamed] ¿Permitir que «{ $device }» vuelva a poder hacer esto en uno de tus equipos: { $actions } y { $more } más?
                                       *[other] ¿Permitir que «{ $device }» vuelva a poder hacer esto en { $computer }: { $actions } y { $more } más?
                                    }
                            }
                       *[no] { $computer ->
                                [here] ¿Permitir que «{ $device }» vuelva a poder hacer esto en este equipo: { $actions }?
                                [unnamed] ¿Permitir que «{ $device }» vuelva a poder hacer esto en uno de tus equipos: { $actions }?
                               *[other] ¿Permitir que «{ $device }» vuelva a poder hacer esto en { $computer }: { $actions }?
                            }
                    }
            }
    }
allow_device_sign_ins_and_keys = { $identity ->
        [named] { $device ->
                [missing] { $computer ->
                        [here] ¿Permitir que el dispositivo con la clave { $key } use las sesiones y las claves de API en este equipo?
                        [unnamed] ¿Permitir que el dispositivo con la clave { $key } use las sesiones y las claves de API en uno de tus equipos?
                       *[other] ¿Permitir que el dispositivo con la clave { $key } use las sesiones y las claves de API en { $computer }?
                    }
               *[other] { $computer ->
                        [here] ¿Permitir que «{ $device }» (clave { $key }) use las sesiones y las claves de API en este equipo?
                        [unnamed] ¿Permitir que «{ $device }» (clave { $key }) use las sesiones y las claves de API en uno de tus equipos?
                       *[other] ¿Permitir que «{ $device }» (clave { $key }) use las sesiones y las claves de API en { $computer }?
                    }
            }
       *[key_only] { $computer ->
                [here] ¿Permitir que el dispositivo con la clave { $key } use las sesiones y las claves de API en este equipo?
                [unnamed] ¿Permitir que el dispositivo con la clave { $key } use las sesiones y las claves de API en uno de tus equipos?
               *[other] ¿Permitir que el dispositivo con la clave { $key } use las sesiones y las claves de API en { $computer }?
            }
    }
allow_named_computer_to_add_devices = { $kinds ->
        [all] { $computer ->
                [here] ¿Permitir que «{ $target }» (clave { $key }) añada a este equipo teléfonos, aplicaciones de escritorio y equipos nuevos? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas aquí. Los equipos compartirán igual que los equipos que vinculas a mano.
                [unnamed] ¿Permitir que «{ $target }» (clave { $key }) añada a uno de tus equipos teléfonos, aplicaciones de escritorio y equipos nuevos? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas en ese equipo. Los equipos compartirán igual que los equipos que vinculas a mano.
               *[other] ¿Permitir que «{ $target }» (clave { $key }) añada a { $computer } teléfonos, aplicaciones de escritorio y equipos nuevos? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas en { $computer }. Los equipos compartirán igual que los equipos que vinculas a mano.
            }
        [phones_and_desktops] { $computer ->
                [here] ¿Permitir que «{ $target }» (clave { $key }) añada a este equipo teléfonos y aplicaciones de escritorio nuevos? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas aquí.
                [unnamed] ¿Permitir que «{ $target }» (clave { $key }) añada a uno de tus equipos teléfonos y aplicaciones de escritorio nuevos? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas en ese equipo.
               *[other] ¿Permitir que «{ $target }» (clave { $key }) añada a { $computer } teléfonos y aplicaciones de escritorio nuevos? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas en { $computer }.
            }
        [phones_and_computers] { $computer ->
                [here] ¿Permitir que «{ $target }» (clave { $key }) añada a este equipo teléfonos y equipos nuevos? Los teléfonos podrán entonces confirmar cosas aquí. Los equipos compartirán igual que los equipos que vinculas a mano.
                [unnamed] ¿Permitir que «{ $target }» (clave { $key }) añada a uno de tus equipos teléfonos y equipos nuevos? Los teléfonos podrán entonces confirmar cosas en ese equipo. Los equipos compartirán igual que los equipos que vinculas a mano.
               *[other] ¿Permitir que «{ $target }» (clave { $key }) añada a { $computer } teléfonos y equipos nuevos? Los teléfonos podrán entonces confirmar cosas en { $computer }. Los equipos compartirán igual que los equipos que vinculas a mano.
            }
        [desktops_and_computers] { $computer ->
                [here] ¿Permitir que «{ $target }» (clave { $key }) añada a este equipo aplicaciones de escritorio y equipos nuevos? Las aplicaciones de escritorio podrán entonces confirmar cosas aquí. Los equipos compartirán igual que los equipos que vinculas a mano.
                [unnamed] ¿Permitir que «{ $target }» (clave { $key }) añada a uno de tus equipos aplicaciones de escritorio y equipos nuevos? Las aplicaciones de escritorio podrán entonces confirmar cosas en ese equipo. Los equipos compartirán igual que los equipos que vinculas a mano.
               *[other] ¿Permitir que «{ $target }» (clave { $key }) añada a { $computer } aplicaciones de escritorio y equipos nuevos? Las aplicaciones de escritorio podrán entonces confirmar cosas en { $computer }. Los equipos compartirán igual que los equipos que vinculas a mano.
            }
        [phones] { $computer ->
                [here] ¿Permitir que «{ $target }» (clave { $key }) añada a este equipo teléfonos nuevos? Los teléfonos podrán entonces confirmar cosas aquí.
                [unnamed] ¿Permitir que «{ $target }» (clave { $key }) añada a uno de tus equipos teléfonos nuevos? Los teléfonos podrán entonces confirmar cosas en ese equipo.
               *[other] ¿Permitir que «{ $target }» (clave { $key }) añada a { $computer } teléfonos nuevos? Los teléfonos podrán entonces confirmar cosas en { $computer }.
            }
        [desktops] { $computer ->
                [here] ¿Permitir que «{ $target }» (clave { $key }) añada a este equipo aplicaciones de escritorio nuevas? Las aplicaciones de escritorio podrán entonces confirmar cosas aquí.
                [unnamed] ¿Permitir que «{ $target }» (clave { $key }) añada a uno de tus equipos aplicaciones de escritorio nuevas? Las aplicaciones de escritorio podrán entonces confirmar cosas en ese equipo.
               *[other] ¿Permitir que «{ $target }» (clave { $key }) añada a { $computer } aplicaciones de escritorio nuevas? Las aplicaciones de escritorio podrán entonces confirmar cosas en { $computer }.
            }
       *[computers] { $computer ->
                [here] ¿Permitir que «{ $target }» (clave { $key }) añada a este equipo equipos nuevos? Esos equipos compartirán igual que los equipos que vinculas a mano.
                [unnamed] ¿Permitir que «{ $target }» (clave { $key }) añada a uno de tus equipos equipos nuevos? Esos equipos compartirán igual que los equipos que vinculas a mano.
               *[other] ¿Permitir que «{ $target }» (clave { $key }) añada a { $computer } equipos nuevos? Esos equipos compartirán igual que los equipos que vinculas a mano.
            }
    }
allow_sharing_switch = { $count ->
        [one] { $computer ->
                [here] ¿Permitir esto a «{ $target }» (clave { $key }) en este equipo: { $switch } ({ $count } acción)?
                [unnamed] ¿Permitir esto a «{ $target }» (clave { $key }) en uno de tus equipos: { $switch } ({ $count } acción)?
               *[other] ¿Permitir esto a «{ $target }» (clave { $key }) en { $computer }: { $switch } ({ $count } acción)?
            }
        [many] { $computer ->
                [here] ¿Permitir esto a «{ $target }» (clave { $key }) en este equipo: { $switch } ({ $count } de acciones)?
                [unnamed] ¿Permitir esto a «{ $target }» (clave { $key }) en uno de tus equipos: { $switch } ({ $count } de acciones)?
               *[other] ¿Permitir esto a «{ $target }» (clave { $key }) en { $computer }: { $switch } ({ $count } de acciones)?
            }
       *[other] { $computer ->
                [here] ¿Permitir esto a «{ $target }» (clave { $key }) en este equipo: { $switch } ({ $count } acciones)?
                [unnamed] ¿Permitir esto a «{ $target }» (clave { $key }) en uno de tus equipos: { $switch } ({ $count } acciones)?
               *[other] ¿Permitir esto a «{ $target }» (clave { $key }) en { $computer }: { $switch } ({ $count } acciones)?
            }
    }
allow_unnamed_computer_to_add_devices = { $devices ->
        [none] { $computers ->
                [yes] { $computer ->
                        [here] ¿Permitir que el equipo con la clave { $key } añada aquí otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano.
                        [unnamed] ¿Permitir que el equipo con la clave { $key } añada otros equipos a uno de tus equipos? Esos equipos compartirán igual que los equipos que vinculas a mano.
                       *[other] ¿Permitir que el equipo con la clave { $key } añada otros equipos a { $computer }? Esos equipos compartirán igual que los equipos que vinculas a mano.
                    }
               *[no] { $computer ->
                        [here] ¿Permitir que el equipo con la clave { $key } añada aquí otros equipos?
                        [unnamed] ¿Permitir que el equipo con la clave { $key } añada otros equipos a uno de tus equipos?
                       *[other] ¿Permitir que el equipo con la clave { $key } añada otros equipos a { $computer }?
                    }
            }
        [phones] { $computers ->
                [yes] { $computer ->
                        [here] ¿Permitir que el equipo con la clave { $key } confirme teléfonos nuevos para este equipo? Los teléfonos podrán entonces confirmar cosas aquí. ¿Y permitir que añada también otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano. Un solo sí permite ambas cosas.
                        [unnamed] ¿Permitir que el equipo con la clave { $key } confirme teléfonos nuevos para uno de tus equipos? Los teléfonos podrán entonces confirmar cosas en ese equipo. ¿Y permitir que añada también otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano. Un solo sí permite ambas cosas.
                       *[other] ¿Permitir que el equipo con la clave { $key } confirme teléfonos nuevos para { $computer }? Los teléfonos podrán entonces confirmar cosas en { $computer }. ¿Y permitir que añada también otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano. Un solo sí permite ambas cosas.
                    }
               *[no] { $computer ->
                        [here] ¿Permitir que el equipo con la clave { $key } confirme teléfonos nuevos para este equipo? Los teléfonos podrán entonces confirmar cosas aquí.
                        [unnamed] ¿Permitir que el equipo con la clave { $key } confirme teléfonos nuevos para uno de tus equipos? Los teléfonos podrán entonces confirmar cosas en ese equipo.
                       *[other] ¿Permitir que el equipo con la clave { $key } confirme teléfonos nuevos para { $computer }? Los teléfonos podrán entonces confirmar cosas en { $computer }.
                    }
            }
        [desktops] { $computers ->
                [yes] { $computer ->
                        [here] ¿Permitir que el equipo con la clave { $key } confirme aplicaciones de escritorio nuevas para este equipo? Las aplicaciones de escritorio podrán entonces confirmar cosas aquí. ¿Y permitir que añada también otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano. Un solo sí permite ambas cosas.
                        [unnamed] ¿Permitir que el equipo con la clave { $key } confirme aplicaciones de escritorio nuevas para uno de tus equipos? Las aplicaciones de escritorio podrán entonces confirmar cosas en ese equipo. ¿Y permitir que añada también otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano. Un solo sí permite ambas cosas.
                       *[other] ¿Permitir que el equipo con la clave { $key } confirme aplicaciones de escritorio nuevas para { $computer }? Las aplicaciones de escritorio podrán entonces confirmar cosas en { $computer }. ¿Y permitir que añada también otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano. Un solo sí permite ambas cosas.
                    }
               *[no] { $computer ->
                        [here] ¿Permitir que el equipo con la clave { $key } confirme aplicaciones de escritorio nuevas para este equipo? Las aplicaciones de escritorio podrán entonces confirmar cosas aquí.
                        [unnamed] ¿Permitir que el equipo con la clave { $key } confirme aplicaciones de escritorio nuevas para uno de tus equipos? Las aplicaciones de escritorio podrán entonces confirmar cosas en ese equipo.
                       *[other] ¿Permitir que el equipo con la clave { $key } confirme aplicaciones de escritorio nuevas para { $computer }? Las aplicaciones de escritorio podrán entonces confirmar cosas en { $computer }.
                    }
            }
       *[phones_and_desktops] { $computers ->
                [yes] { $computer ->
                        [here] ¿Permitir que el equipo con la clave { $key } confirme teléfonos y aplicaciones de escritorio nuevos para este equipo? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas aquí. ¿Y permitir que añada también otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano. Un solo sí permite ambas cosas.
                        [unnamed] ¿Permitir que el equipo con la clave { $key } confirme teléfonos y aplicaciones de escritorio nuevos para uno de tus equipos? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas en ese equipo. ¿Y permitir que añada también otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano. Un solo sí permite ambas cosas.
                       *[other] ¿Permitir que el equipo con la clave { $key } confirme teléfonos y aplicaciones de escritorio nuevos para { $computer }? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas en { $computer }. ¿Y permitir que añada también otros equipos? Esos equipos compartirán igual que los equipos que vinculas a mano. Un solo sí permite ambas cosas.
                    }
               *[no] { $computer ->
                        [here] ¿Permitir que el equipo con la clave { $key } confirme teléfonos y aplicaciones de escritorio nuevos para este equipo? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas aquí.
                        [unnamed] ¿Permitir que el equipo con la clave { $key } confirme teléfonos y aplicaciones de escritorio nuevos para uno de tus equipos? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas en ese equipo.
                       *[other] ¿Permitir que el equipo con la clave { $key } confirme teléfonos y aplicaciones de escritorio nuevos para { $computer }? Los teléfonos y las aplicaciones de escritorio podrán entonces confirmar cosas en { $computer }.
                    }
            }
    }
choose_computer_hub = { $choice ->
        [set] { $target ->
                [missing] ¿Convertir un equipo en el principal de todos tus equipos?
               *[other] ¿Convertir «{ $target }» en el equipo principal de todos tus equipos?
            }
        [rejoin] { $target ->
                [missing] { $computer ->
                        [here] ¿Mantener este equipo sincronizado con el otro equipo a partir de ahora? Tus otros equipos no cambian.
                        [unnamed] ¿Mantener el equipo que pide la aprobación sincronizado con el otro equipo a partir de ahora? Tus otros equipos no cambian.
                       *[other] ¿Mantener el equipo { $computer } sincronizado con el otro equipo a partir de ahora? Tus otros equipos no cambian.
                    }
               *[other] { $computer ->
                        [here] ¿Mantener este equipo sincronizado con «{ $target }» a partir de ahora? Los demás no cambian.
                        [unnamed] ¿Mantener el equipo que pide la aprobación sincronizado con «{ $target }» a partir de ahora? Tus otros equipos no cambian.
                       *[other] ¿Mantener el equipo { $computer } sincronizado con «{ $target }» a partir de ahora? Tus otros equipos no cambian.
                    }
            }
        [rejoin_unnamed] { $computer ->
                [here] ¿Mantener este equipo sincronizado con el otro equipo a partir de ahora? Tus otros equipos no cambian.
                [unnamed] ¿Mantener el equipo que pide la aprobación sincronizado con el otro equipo a partir de ahora? Tus otros equipos no cambian.
               *[other] ¿Mantener el equipo { $computer } sincronizado con el otro equipo a partir de ahora? Tus otros equipos no cambian.
            }
        [leave] { $target ->
                [missing] { $computer ->
                        [here] ¿Renunciar a sincronizar este equipo con el otro equipo? Volverá a lo que tenía antes. Tus otros equipos no cambian.
                        [unnamed] ¿Renunciar a sincronizar el equipo que pide la aprobación con el otro equipo? Volverá a lo que tenía antes. Tus otros equipos no cambian.
                       *[other] ¿Renunciar a sincronizar { $computer } con el otro equipo? Volverá a lo que tenía antes. Tus otros equipos no cambian.
                    }
               *[other] { $computer ->
                        [here] ¿Renunciar a sincronizar este equipo con «{ $target }»? Volverá a lo que tenía antes. Tus otros equipos no cambian.
                        [unnamed] ¿Renunciar a sincronizar el equipo que pide la aprobación con «{ $target }»? Volverá a lo que tenía antes. Tus otros equipos no cambian.
                       *[other] ¿Renunciar a sincronizar { $computer } con «{ $target }»? Volverá a lo que tenía antes. Tus otros equipos no cambian.
                    }
            }
        [leave_unnamed] { $computer ->
                [here] ¿Renunciar a sincronizar este equipo con el otro equipo? Volverá a lo que tenía antes. Tus otros equipos no cambian.
                [unnamed] ¿Renunciar a sincronizar el equipo que pide la aprobación con el otro equipo? Volverá a lo que tenía antes. Tus otros equipos no cambian.
               *[other] ¿Renunciar a sincronizar { $computer } con el otro equipo? Volverá a lo que tenía antes. Tus otros equipos no cambian.
            }
       *[clear] ¿Seguir sin equipo principal? Tus equipos no se mantendrán sincronizados.
    }
confirm_pairing_with_other_computer = ¿Vincular «{ $device }» ({ $platform ->
        [ios] iOS
        [android] Android
        [macos] macOS
        [windows] Windows
        [linux] Linux
       *[unknown] sistema desconocido
    }, clave { $key }) con «{ $target }»? Confirma solo si en «{ $device }» aparece el código { $digits }. { $class ->
        [phone] El dispositivo tendrá en «{ $target }» el acceso estándar de los teléfonos. Para usar las sesiones y las claves de API, necesitará una confirmación allí.
       *[app] El dispositivo tendrá en «{ $target }» el acceso estándar de las aplicaciones de escritorio. Para usar las sesiones y las claves de API, es posible que necesite una confirmación allí.
    }
give_device_more_operations = { $count ->
        [one] ¿Dar a «{ $device }» acceso a { $count } acción más?
        [many] ¿Dar a «{ $device }» acceso a { $count } de acciones más?
       *[other] ¿Dar a «{ $device }» acceso a { $count } acciones más?
    }
give_future_devices_more_operations = { $class ->
        [phone] { $count ->
                [one] ¿Dar a los teléfonos que añada otro equipo, con el grupo «{ $group }», acceso a { $count } acción más?
                [many] ¿Dar a los teléfonos que añada otro equipo, con el grupo «{ $group }», acceso a { $count } de acciones más?
               *[other] ¿Dar a los teléfonos que añada otro equipo, con el grupo «{ $group }», acceso a { $count } acciones más?
            }
       *[app] { $count ->
                [one] ¿Dar a las aplicaciones de escritorio que añada otro equipo, con el grupo «{ $group }», acceso a { $count } acción más?
                [many] ¿Dar a las aplicaciones de escritorio que añada otro equipo, con el grupo «{ $group }», acceso a { $count } de acciones más?
               *[other] ¿Dar a las aplicaciones de escritorio que añada otro equipo, con el grupo «{ $group }», acceso a { $count } acciones más?
            }
    }
give_group_operation = { $grant ->
        [share_sheet] ¿Dar al grupo «{ $group }» 1 acción más en el menú Compartir: { $operation }?
       *[operation] ¿Dar al grupo «{ $group }» 1 acción más: { $operation }?
    } { $used_by ->
        [future] Usan este grupo los dispositivos que añada otro equipo.
        [current_and_future] { $devices ->
                [missing] Usan este grupo algunos de tus dispositivos, además de los dispositivos que añada otro equipo.
               *[other] { $has_more ->
                        [missing] Usan este grupo: { $devices }, además de los dispositivos que añada otro equipo.
                        [yes] { $more ->
                                [missing] Usan este grupo: { $devices } y más dispositivos, además de los dispositivos que añada otro equipo.
                                [one] Usan este grupo: { $devices } y { $more } dispositivo más, además de los dispositivos que añada otro equipo.
                                [many] Usan este grupo: { $devices } y { $more } de dispositivos más, además de los dispositivos que añada otro equipo.
                               *[other] Usan este grupo: { $devices } y { $more } dispositivos más, además de los dispositivos que añada otro equipo.
                            }
                       *[no] Usan este grupo: { $devices }, además de los dispositivos que añada otro equipo.
                    }
            }
       *[current] { $devices ->
                [missing] Usan este grupo algunos de tus dispositivos.
               *[other] { $has_more ->
                        [missing] Usan este grupo: { $devices }.
                        [yes] { $more ->
                                [missing] Usan este grupo: { $devices } y más dispositivos.
                                [one] Usan este grupo: { $devices } y { $more } dispositivo más.
                                [many] Usan este grupo: { $devices } y { $more } de dispositivos más.
                               *[other] Usan este grupo: { $devices } y { $more } dispositivos más.
                            }
                       *[no] Usan este grupo: { $devices }.
                    }
            }
    }
introduce_two_computers = { $computer ->
        [here] ¿Vincular «{ $left }» y «{ $right }» entre sí? Este equipo responderá entonces por cada uno de ellos. Los dos compartirán igual que los equipos que vinculas a mano.
        [unnamed] ¿Vincular «{ $left }» y «{ $right }» entre sí? Otro de tus equipos responderá entonces por cada uno de ellos. Los dos compartirán igual que los equipos que vinculas a mano.
       *[other] ¿Vincular «{ $left }» y «{ $right }» entre sí? { $computer } responderá entonces por cada uno de ellos. Los dos compartirán igual que los equipos que vinculas a mano.
    }
join_computer_to_account = ¿Permitir que el equipo «{ $device }» ({ $platform }) se una a tu cuenta y se conecte a tus otros dispositivos?
join_device_to_account = ¿Permitir que «{ $device }» ({ $platform }) se una a tu cuenta?
keep_account_device = { $request ->
        [sign_in] ¿Dejar la sesión de «{ $device }» ({ $platform }) como está? Alguien ha pedido sustituirla por otra.
       *[membership] ¿Conservar «{ $device }» ({ $platform }) en tu cuenta? Alguien ha pedido quitar ese dispositivo.
    }
keep_replaced_computer = { $identity ->
        [named] { $target ->
                [missing] { $computer ->
                        [here] ¿Conservar este equipo como un equipo nuevo? Los Fonsos y las sesiones que pasaron a tu otro equipo se quedan allí.
                        [unnamed] ¿Conservar uno de tus equipos como un equipo nuevo? Los Fonsos y las sesiones que pasaron a tu otro equipo se quedan allí.
                       *[other] ¿Conservar { $computer } como un equipo nuevo? Los Fonsos y las sesiones que pasaron a tu otro equipo se quedan allí.
                    }
               *[other] { $computer ->
                        [here] ¿Conservar este equipo como un equipo nuevo? Los Fonsos y las sesiones que pasaron a { $target } se quedan allí.
                        [unnamed] ¿Conservar uno de tus equipos como un equipo nuevo? Los Fonsos y las sesiones que pasaron a { $target } se quedan allí.
                       *[other] ¿Conservar { $computer } como un equipo nuevo? Los Fonsos y las sesiones que pasaron a { $target } se quedan allí.
                    }
            }
       *[unnamed] { $computer ->
                [here] ¿Conservar este equipo como un equipo nuevo? Los Fonsos y las sesiones que pasaron a tu otro equipo se quedan allí.
                [unnamed] ¿Conservar uno de tus equipos como un equipo nuevo? Los Fonsos y las sesiones que pasaron a tu otro equipo se quedan allí.
               *[other] ¿Conservar { $computer } como un equipo nuevo? Los Fonsos y las sesiones que pasaron a tu otro equipo se quedan allí.
            }
    }
keep_work_in_new_account = { $computer ->
        [here] Este equipo estaba antes en otra cuenta de CortexKit. ¿Conservar los chats, proyectos, claves guardadas y permisos de este equipo, y seguir aquí con la cuenta nueva?
        [unnamed] El equipo que pide la confirmación estaba antes en otra cuenta de CortexKit. ¿Conservar los chats, proyectos, claves guardadas y permisos de ese equipo, y seguir allí con la cuenta nueva?
       *[other] { $computer } estaba antes en otra cuenta de CortexKit. ¿Conservar los chats, proyectos, claves guardadas y permisos de ese equipo, y seguir allí con la cuenta nueva?
    }
leave_account_keeps_keys = { $main ->
        [yes] { $last_approver ->
                [yes] ¿Quitar «{ $target }» de tu cuenta? Pierde vinculaciones y sesiones compartidas. Conserva las claves guardadas. Es el equipo principal de los demás. Ningún dispositivo podrá aprobar otro nuevo.
               *[no] ¿Quitar «{ $target }» de tu cuenta? Pierde vinculaciones y sesiones compartidas. Conserva las claves guardadas. Es el equipo principal de los demás.
            }
       *[no] { $last_approver ->
                [yes] ¿Quitar «{ $target }» de tu cuenta? Pierde vinculaciones y sesiones compartidas. Conserva las claves guardadas. Ningún dispositivo podrá aprobar otro nuevo.
               *[no] ¿Quitar «{ $target }» de tu cuenta? Pierde vinculaciones y sesiones compartidas. Conserva las claves guardadas.
            }
    }
leave_account_on_this_computer = { $main ->
        [yes] { $last_approver ->
                [yes] ¿Quitar «{ $target }» de tu cuenta? Perderá las sesiones y claves de API compartidas y todas sus vinculaciones. Es el equipo principal de los demás. Ningún dispositivo podrá aprobar otro nuevo.
               *[no] ¿Quitar «{ $target }» de tu cuenta? Perderá las sesiones y claves de API compartidas y todas sus vinculaciones. Es el equipo principal de los demás.
            }
       *[no] { $last_approver ->
                [yes] ¿Quitar «{ $target }» de tu cuenta? Perderá las sesiones y claves de API compartidas y todas sus vinculaciones. Ningún dispositivo podrá aprobar otro nuevo.
               *[no] ¿Quitar «{ $target }» de tu cuenta? Perderá las sesiones y claves de API compartidas y todas sus vinculaciones.
            }
    }
pair_approved_computer = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] ¿Vincular «{ $target }» (clave { $key }) con este equipo? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo autorizó.
                        [unnamed] ¿Vincular «{ $target }» (clave { $key }) con uno de tus equipos? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo autorizó.
                       *[other] ¿Vincular «{ $target }» (clave { $key }) con { $computer }? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo autorizó.
                    }
               *[other] ¿Vincular «{ $target }» (clave { $key }) con «{ $local_computer }»? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo autorizó.
            }
       *[this_computer] { $computer ->
                [here] ¿Vincular «{ $target }» (clave { $key }) con este equipo? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo autorizó.
                [unnamed] ¿Vincular «{ $target }» (clave { $key }) con uno de tus equipos? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo autorizó.
               *[other] ¿Vincular «{ $target }» (clave { $key }) con { $computer }? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo autorizó.
            }
    }
pair_computer = { $access ->
        [add_devices] { $computer ->
                [here] ¿Vincular este equipo con «{ $target }» (clave { $key })? «{ $target }» podrá entonces añadir tus teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar aquí las sesiones y las claves de API, y confirmar cosas.
                [unnamed] ¿Vincular uno de tus equipos con «{ $target }» (clave { $key })? «{ $target }» podrá entonces añadir tus teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar en el equipo que solicita la vinculación las sesiones y las claves de API, y confirmar cosas.
               *[other] ¿Vincular { $computer } con «{ $target }» (clave { $key })? «{ $target }» podrá entonces añadir tus teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar en { $computer } las sesiones y las claves de API, y confirmar cosas.
            }
        [add_devices_and_computers] { $computer ->
                [here] ¿Vincular este equipo con «{ $target }» (clave { $key })? «{ $target }» podrá entonces añadir equipos, que compartirán igual que «{ $target }». También podrá añadir teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar aquí las sesiones y las claves de API, y confirmar cosas.
                [unnamed] ¿Vincular uno de tus equipos con «{ $target }» (clave { $key })? «{ $target }» podrá entonces añadir equipos, que compartirán igual que «{ $target }». También podrá añadir teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar en el equipo que solicita la vinculación las sesiones y las claves de API, y confirmar cosas.
               *[other] ¿Vincular { $computer } con «{ $target }» (clave { $key })? «{ $target }» podrá entonces añadir equipos, que compartirán igual que «{ $target }». También podrá añadir teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar en { $computer } las sesiones y las claves de API, y confirmar cosas.
            }
        [add_computers] { $computer ->
                [here] ¿Vincular este equipo con «{ $target }» (clave { $key })? «{ $target }» podrá entonces añadir aquí otros equipos. Esos equipos compartirán igual que los equipos que vinculas a mano.
                [unnamed] ¿Vincular uno de tus equipos con «{ $target }» (clave { $key })? «{ $target }» podrá entonces añadir otros equipos al equipo que solicita la vinculación. Esos equipos compartirán igual que los equipos que vinculas a mano.
               *[other] ¿Vincular { $computer } con «{ $target }» (clave { $key })? «{ $target }» podrá entonces añadir otros equipos a { $computer }. Esos equipos compartirán igual que los equipos que vinculas a mano.
            }
        [alfonso_and_add_computers] { $answers ->
                [missing] { $computer ->
                        [here] ¿Vincular este equipo y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }». «{ $target }» podrá añadir aquí otros equipos, que compartirán igual que «{ $target }».
                        [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }». «{ $target }» podrá añadir al equipo que solicita la vinculación otros equipos, que compartirán igual que «{ $target }».
                       *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }». «{ $target }» podrá añadir a { $computer } otros equipos, que compartirán igual que «{ $target }».
                    }
                [yes] { $computer ->
                        [here] ¿Vincular este equipo y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación. «{ $target }» podrá añadir aquí otros equipos, que compartirán igual que «{ $target }».
                        [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación. «{ $target }» podrá añadir al equipo que solicita la vinculación otros equipos, que compartirán igual que «{ $target }».
                       *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación. «{ $target }» podrá añadir a { $computer } otros equipos, que compartirán igual que «{ $target }».
                    }
               *[no] { $computer ->
                        [here] ¿Vincular este equipo y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }». «{ $target }» podrá añadir aquí otros equipos, que compartirán igual que «{ $target }».
                        [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }». «{ $target }» podrá añadir al equipo que solicita la vinculación otros equipos, que compartirán igual que «{ $target }».
                       *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }». «{ $target }» podrá añadir a { $computer } otros equipos, que compartirán igual que «{ $target }».
                    }
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] ¿Vincular este equipo y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }».
                        [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }».
                       *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }».
                    }
                [yes] { $computer ->
                        [here] ¿Vincular este equipo y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación.
                        [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación.
                       *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación.
                    }
               *[no] { $computer ->
                        [here] ¿Vincular este equipo y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }».
                        [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }».
                       *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key })? Alfonso podrá entonces usar «{ $target }».
                    }
            }
       *[pair_only] { $computer ->
                [here] ¿Vincular este equipo con «{ $target }» (clave { $key })?
                [unnamed] ¿Vincular uno de tus equipos con «{ $target }» (clave { $key })?
               *[other] ¿Vincular { $computer } con «{ $target }» (clave { $key })?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] El equipo «{ $target }» también quedará vinculado con tus otros equipos. Confirma solo si los dos equipos muestran el código { $digits }.
                [1] El equipo «{ $target }» también quedará vinculado con tu otro equipo. Confirma solo si los dos equipos muestran el código { $digits }.
                [many] El equipo «{ $target }» también quedará vinculado con tus otros { $others } de equipos. Confirma solo si los dos equipos muestran el código { $digits }.
               *[other] El equipo «{ $target }» también quedará vinculado con tus otros { $others } equipos. Confirma solo si los dos equipos muestran el código { $digits }.
            }
       *[none] Confirma solo si los dos equipos muestran el código { $digits }.
    }
pair_computer_replacing = { $access ->
        [add_devices] { $computer ->
                [here] ¿Desvincular «{ $old }» y vincular «{ $target }» (clave { $key })? Podrá añadir tus teléfonos y Alfonso para usar aquí sesiones y claves de API y confirmar cosas.
                [unnamed] ¿Vincular uno de tus equipos con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? «{ $target }» podrá entonces añadir tus teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar en el equipo que solicita la vinculación las sesiones y las claves de API, y confirmar cosas.
               *[other] ¿Vincular { $computer } con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? «{ $target }» podrá entonces añadir tus teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar en { $computer } las sesiones y las claves de API, y confirmar cosas.
            }
        [add_computers] { $computer ->
                [here] ¿Desvincular «{ $old }» y vincular «{ $target }» (clave { $key })? «{ $target }» podrá añadir aquí equipos, que compartirán igual que los que vinculas a mano.
                [unnamed] ¿Vincular uno de tus equipos con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? «{ $target }» podrá entonces añadir otros equipos al equipo que solicita la vinculación. Esos equipos compartirán igual que los equipos que vinculas a mano.
               *[other] ¿Vincular { $computer } con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? «{ $target }» podrá entonces añadir otros equipos a { $computer }. Esos equipos compartirán igual que los equipos que vinculas a mano.
            }
        [alfonso] { $answers ->
                [missing] { $computer ->
                        [here] ¿Vincular este equipo y Alfonso con «{ $target }» (clave { $key }) en vez de «{ $old }»? Alfonso podrá entonces usar «{ $target }».
                        [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }».
                       *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }».
                    }
                [yes] { $computer ->
                        [here] ¿Vincular este equipo y Alfonso con «{ $target }» (clave { $key }) en vez de «{ $old }»? Alfonso podrá usar «{ $target }» y responder a sus solicitudes de confirmación.
                        [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación.
                       *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación.
                    }
               *[no] { $computer ->
                        [here] ¿Vincular este equipo y Alfonso con «{ $target }» (clave { $key }) en vez de «{ $old }»? Alfonso podrá entonces usar «{ $target }».
                        [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }».
                       *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }».
                    }
            }
       *[pair_only] { $computer ->
                [here] ¿Vincular este equipo con «{ $target }» (clave { $key }) y desvincularlo de «{ $old }»?
                [unnamed] ¿Vincular uno de tus equipos con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»?
               *[other] ¿Vincular { $computer } con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»?
            }
    } { $introduces ->
        [some] { $others ->
                [missing] El equipo «{ $target }» también quedará vinculado con tus otros equipos.
                [1] El equipo «{ $target }» también quedará vinculado con tu otro equipo.
                [many] El equipo «{ $target }» también quedará vinculado con tus otros equipos ({ $others } en total).
               *[other] El equipo «{ $target }» también quedará vinculado con tus otros { $others } equipos.
            } { $computer ->
                [here] { $access ->
                        [add_devices] Solo si ambos muestran { $digits }.
                        [add_computers] Solo si ambos muestran { $digits }.
                        [alfonso] Solo si ambos muestran { $digits }.
                       *[pair_only] Confirma solo si ambos muestran { $digits }.
                    }
                [unnamed] Confirma solo si los dos equipos muestran el código { $digits }.
               *[other] Confirma solo si los dos equipos muestran el código { $digits }.
            }
       *[none] { $computer ->
                [here] { $access ->
                        [add_devices] Solo si ambos muestran { $digits }.
                        [add_computers] Confirma solo si ambos muestran { $digits }.
                        [alfonso] { $answers ->
                                [missing] Confirma solo si los dos equipos muestran el código { $digits }.
                                [yes] Solo si ambos muestran { $digits }.
                               *[no] Confirma solo si los dos equipos muestran el código { $digits }.
                            }
                       *[pair_only] Confirma solo si los dos equipos muestran el código { $digits }.
                    }
                [unnamed] Confirma solo si los dos equipos muestran el código { $digits }.
               *[other] Confirma solo si los dos equipos muestran el código { $digits }.
            }
    }
pair_computer_replacing_and_add_devices_and_computers = { $computer ->
        [here] En vez de «{ $old }», ¿vincular «{ $target }» (clave { $key })? Podrá añadir equipos que compartan como él, y teléfonos y Alfonso para usar aquí credenciales y confirmar. Solo si ambos muestran { $digits }.
        [unnamed] ¿Vincular uno de tus equipos con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? «{ $target }» podrá entonces añadir equipos, que compartirán igual que «{ $target }». También podrá añadir teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar en el equipo que solicita la vinculación las sesiones y las claves de API, y confirmar cosas. Confirma solo si los dos equipos muestran el código { $digits }.
       *[other] ¿Vincular { $computer } con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? «{ $target }» podrá entonces añadir equipos, que compartirán igual que «{ $target }». También podrá añadir teléfonos y Alfonso. Los teléfonos y Alfonso podrán usar en { $computer } las sesiones y las claves de API, y confirmar cosas. Confirma solo si los dos equipos muestran el código { $digits }.
    }
pair_computer_replacing_with_alfonso_and_add_computers = { $answers ->
        [yes] { $computer ->
                [here] En vez de «{ $old }», ¿vincular «{ $target }» (clave { $key })? Podrá añadir aquí equipos que compartan como él, y Alfonso podrá usarlo y responder a sus confirmaciones.
                [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación. «{ $target }» podrá añadir al equipo que solicita la vinculación otros equipos, que compartirán igual que «{ $target }».
               *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }» y responder a sus solicitudes de confirmación. «{ $target }» podrá añadir a { $computer } otros equipos, que compartirán igual que «{ $target }».
            }
       *[no] { $computer ->
                [here] ¿Desvincular «{ $old }» y vincular «{ $target }» (clave { $key })? Alfonso podrá usar «{ $target }». «{ $target }» podrá añadir aquí equipos que compartan como él.
                [unnamed] ¿Vincular uno de tus equipos y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }». «{ $target }» podrá añadir al equipo que solicita la vinculación otros equipos, que compartirán igual que «{ $target }».
               *[other] ¿Vincular { $computer } y Alfonso con «{ $target }» (clave { $key }) y terminar la vinculación con «{ $old }»? Alfonso podrá entonces usar «{ $target }». «{ $target }» podrá añadir a { $computer } otros equipos, que compartirán igual que «{ $target }».
            }
    } { $introduces ->
        [some] { $others ->
                [missing] El equipo «{ $target }» también quedará vinculado con tus otros equipos.
                [1] El equipo «{ $target }» también quedará vinculado con tu otro equipo.
                [many] El equipo «{ $target }» también quedará vinculado con tus otros equipos ({ $others } en total).
               *[other] El equipo «{ $target }» también quedará vinculado con tus otros { $others } equipos.
            } { $computer ->
                [here] Solo si ambos muestran { $digits }.
                [unnamed] Confirma solo si los dos equipos muestran el código { $digits }.
               *[other] Confirma solo si los dos equipos muestran el código { $digits }.
            }
       *[none] { $computer ->
                [here] { $answers ->
                        [yes] Solo si ambos muestran { $digits }.
                       *[no] Confirma solo si ambos muestran { $digits }.
                    }
                [unnamed] Confirma solo si los dos equipos muestran el código { $digits }.
               *[other] Confirma solo si los dos equipos muestran el código { $digits }.
            }
    }
pair_device_with_computers = { $class ->
        [phone] { $targets ->
                [none] ¿Dar al teléfono «{ $device }» (clave { $key }) acceso estándar? No valdrá en ningún equipo, porque ahora mismo no hay ninguno disponible.
               *[listed] { $computers ->
                        [missing] ¿Dar al teléfono «{ $device }» (clave { $key }) acceso estándar a tus equipos? Para las sesiones y las claves de API, aún hará falta una confirmación en cada equipo.
                       *[other] ¿Dar al teléfono «{ $device }» (clave { $key }) acceso estándar a estos equipos: { $computers }? Para las sesiones y las claves de API, aún hará falta una confirmación en cada equipo.
                    }
            }
       *[app] { $targets ->
                [none] ¿Dar a la aplicación de escritorio «{ $device }» (clave { $key }) acceso estándar? No valdrá en ningún equipo, porque ahora mismo no hay ninguno disponible.
               *[listed] { $computers ->
                        [missing] ¿Dar a la aplicación de escritorio «{ $device }» (clave { $key }) acceso estándar a tus equipos? Para las sesiones y las claves de API, es posible que aún haga falta una confirmación en cada equipo.
                       *[other] ¿Dar a la aplicación de escritorio «{ $device }» (clave { $key }) acceso estándar a estos equipos: { $computers }? Para las sesiones y las claves de API, es posible que aún haga falta una confirmación en cada equipo.
                    }
            }
    }
# Asked before pairing a phone or desktop app to one or more computers. Yes gives the named device standard access to them.
# $class: phone or desktop app. $key: its short fingerprint. $computers: every name in straight quotes; if two computers have the same name,
# each has its short key in brackets after it.
pair_device_with_listed_computers = { $class ->
        [phone] { $computers ->
                [one] ¿Dar al teléfono «{ $device }» (clave { $key }) acceso estándar al equipo { $computers }? Para las sesiones y las claves de API, aún hará falta una confirmación en ese equipo.
               *[other] ¿Dar al teléfono «{ $device }» (clave { $key }) acceso estándar a estos equipos: { $computers }? Para las sesiones y las claves de API, aún hará falta una confirmación en cada equipo.
            }
       *[app] { $computers ->
                [one] ¿Dar a la aplicación de escritorio «{ $device }» (clave { $key }) acceso estándar al equipo { $computers }? Para las sesiones y las claves de API, es posible que aún haga falta una confirmación en ese equipo.
               *[other] ¿Dar a la aplicación de escritorio «{ $device }» (clave { $key }) acceso estándar a estos equipos: { $computers }? Para las sesiones y las claves de API, es posible que aún haga falta una confirmación en cada equipo.
            }
    }

pair_introduced_computer = { $here ->
        [named] { $local_computer ->
                [missing] ¿Vincular este equipo con «{ $target }» (clave { $key })? «{ $introducer }» responde por «{ $target }». «{ $target }» compartirá igual que un equipo que vinculas a mano.
               *[other] ¿Vincular «{ $local_computer }» con «{ $target }» (clave { $key })? «{ $introducer }» responde por «{ $target }». «{ $target }» compartirá igual que un equipo que vinculas a mano.
            }
       *[this_computer] ¿Vincular este equipo con «{ $target }» (clave { $key })? «{ $introducer }» responde por «{ $target }». «{ $target }» compartirá igual que un equipo que vinculas a mano.
    }
pair_introduced_computer_with_alfonso = { $here ->
        [named] { $local_computer ->
                [missing] { $computer ->
                        [here] ¿Vincular «{ $target }» (clave { $key }) con este equipo? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo avala.
                        [unnamed] ¿Vincular «{ $target }» (clave { $key }) con uno de tus equipos? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo avala.
                       *[other] ¿Vincular «{ $target }» (clave { $key }) con { $computer }? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo avala.
                    }
               *[other] ¿Vincular «{ $target }» (clave { $key }) con «{ $local_computer }»? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo avala.
            }
       *[this_computer] { $computer ->
                [here] ¿Vincular «{ $target }» (clave { $key }) con este equipo? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo avala.
                [unnamed] ¿Vincular «{ $target }» (clave { $key }) con uno de tus equipos? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo avala.
               *[other] ¿Vincular «{ $target }» (clave { $key }) con { $computer }? El equipo nuevo comparte como si lo vincularas a mano y puede traer su app Alfonso. «{ $introducer }» lo avala.
            }
    }
pair_qr_device = { $proof ->
        [verified] { $class ->
                [app] ¿Vincular «{ $device }» (clave { $key }) como aplicación?
                [sim] ¿Vincular «{ $device }» (clave { $key }) como teléfono simulado?
               *[phone] ¿Vincular «{ $device }» (clave { $key }) como teléfono?
            } Se ha verificado que la aplicación es una versión publicada.
        [waiting] { $class ->
                [app] ¿Vincular «{ $device }» (clave { $key }) como aplicación?
                [sim] ¿Vincular «{ $device }» (clave { $key }) como teléfono simulado?
               *[phone] ¿Vincular «{ $device }» (clave { $key }) como teléfono?
            } El dispositivo no podrá aprobar nada hasta que se cargue la lista de claves de Google.
        [unlocked] { $class ->
                [app] ¿Vincular «{ $device }» (clave { $key }) como aplicación?
                [sim] ¿Vincular «{ $device }» (clave { $key }) como teléfono simulado?
               *[phone] ¿Vincular «{ $device }» (clave { $key }) como teléfono?
            } El gestor de arranque está desbloqueado, así que el dispositivo no puede aprobar nada.
        [no_hardware] { $class ->
                [app] ¿Vincular «{ $device }» (clave { $key }) como aplicación?
                [sim] ¿Vincular «{ $device }» (clave { $key }) como teléfono simulado?
               *[phone] ¿Vincular «{ $device }» (clave { $key }) como teléfono?
            } No hay hardware seguro, así que el dispositivo no puede aprobar nada.
        [other_app] { $class ->
                [app] ¿Vincular «{ $device }» (clave { $key }) como aplicación?
                [sim] ¿Vincular «{ $device }» (clave { $key }) como teléfono simulado?
               *[phone] ¿Vincular «{ $device }» (clave { $key }) como teléfono?
            } No es nuestra aplicación, así que el dispositivo no puede aprobar nada.
        [withdrawn] { $class ->
                [app] ¿Vincular «{ $device }» (clave { $key }) como aplicación?
                [sim] ¿Vincular «{ $device }» (clave { $key }) como teléfono simulado?
               *[phone] ¿Vincular «{ $device }» (clave { $key }) como teléfono?
            } La clave del dispositivo se ha revocado, así que el dispositivo no puede aprobar nada.
        [not_proven] { $class ->
                [app] ¿Vincular «{ $device }» (clave { $key }) como aplicación?
                [sim] ¿Vincular «{ $device }» (clave { $key }) como teléfono simulado?
               *[phone] ¿Vincular «{ $device }» (clave { $key }) como teléfono?
            } No está demostrado que la aplicación sea auténtica, así que el dispositivo no puede aprobar nada.
       *[none] { $class ->
                [app] ¿Vincular «{ $device }» (clave { $key }) como aplicación?
                [sim] ¿Vincular «{ $device }» (clave { $key }) como teléfono simulado?
               *[phone] ¿Vincular «{ $device }» (clave { $key }) como teléfono?
            }
    } { $access ->
        [group] { $group ->
                [missing] { $approves ->
                        [yes] { $computer ->
                                [here] El dispositivo tendrá el acceso de un grupo. El dispositivo podrá entonces usar aquí las sesiones y las claves de API, y confirmar cosas.
                                [unnamed] El dispositivo tendrá el acceso de un grupo. El dispositivo podrá entonces usar en uno de tus equipos las sesiones y las claves de API, y confirmar cosas.
                               *[other] El dispositivo tendrá el acceso de un grupo. El dispositivo podrá entonces usar en { $computer } las sesiones y las claves de API, y confirmar cosas.
                            }
                       *[no] El dispositivo tendrá el acceso de un grupo.
                    }
               *[other] { $approves ->
                        [yes] { $computer ->
                                [here] El dispositivo tendrá el acceso del grupo «{ $group }». El dispositivo podrá entonces usar aquí las sesiones y las claves de API, y confirmar cosas.
                                [unnamed] El dispositivo tendrá el acceso del grupo «{ $group }». El dispositivo podrá entonces usar en uno de tus equipos las sesiones y las claves de API, y confirmar cosas.
                               *[other] El dispositivo tendrá el acceso del grupo «{ $group }». El dispositivo podrá entonces usar en { $computer } las sesiones y las claves de API, y confirmar cosas.
                            }
                       *[no] El dispositivo tendrá el acceso del grupo «{ $group }».
                    }
            }
        [none] { $approves ->
                [yes] { $computer ->
                        [here] No se compartirá ninguna acción con el dispositivo. El dispositivo podrá entonces usar aquí las sesiones y las claves de API, y confirmar cosas.
                        [unnamed] No se compartirá ninguna acción con el dispositivo. El dispositivo podrá entonces usar en uno de tus equipos las sesiones y las claves de API, y confirmar cosas.
                       *[other] No se compartirá ninguna acción con el dispositivo. El dispositivo podrá entonces usar en { $computer } las sesiones y las claves de API, y confirmar cosas.
                    }
               *[no] No se compartirá ninguna acción con el dispositivo.
            }
       *[declared] { $approves ->
                [yes] { $computer ->
                        [here] El dispositivo tendrá el acceso estándar. El dispositivo podrá entonces usar aquí las sesiones y las claves de API, y confirmar cosas.
                        [unnamed] El dispositivo tendrá el acceso estándar. El dispositivo podrá entonces usar en uno de tus equipos las sesiones y las claves de API, y confirmar cosas.
                       *[other] El dispositivo tendrá el acceso estándar. El dispositivo podrá entonces usar en { $computer } las sesiones y las claves de API, y confirmar cosas.
                    }
               *[no] El dispositivo tendrá el acceso estándar.
            }
    }
record_phone_release_build = { $verification ->
        [waiting] { $computer ->
                [here] ¿Considerar que «{ $phone }» (clave { $key }) usa una versión publicada de Alfonso? Cuando se haya cargado la lista de Google con las claves revocadas, y no antes, el teléfono podrá usar aquí las sesiones y las claves de API, y confirmar cosas.
                [unnamed] ¿Considerar que «{ $phone }» (clave { $key }) usa una versión publicada de Alfonso? Cuando se haya cargado la lista de Google con las claves revocadas, y no antes, el teléfono podrá usar en uno de tus equipos las sesiones y las claves de API, y confirmar cosas.
               *[other] ¿Considerar que «{ $phone }» (clave { $key }) usa una versión publicada de Alfonso? Cuando se haya cargado la lista de Google con las claves revocadas, y no antes, el teléfono podrá usar en { $computer } las sesiones y las claves de API, y confirmar cosas.
            }
       *[verified] { $computer ->
                [here] ¿Considerar que «{ $phone }» (clave { $key }) usa una versión publicada y verificada de Alfonso? El teléfono podrá entonces usar aquí las sesiones y las claves de API, y confirmar cosas.
                [unnamed] ¿Considerar que «{ $phone }» (clave { $key }) usa una versión publicada y verificada de Alfonso? El teléfono podrá entonces usar en uno de tus equipos las sesiones y las claves de API, y confirmar cosas.
               *[other] ¿Considerar que «{ $phone }» (clave { $key }) usa una versión publicada y verificada de Alfonso? El teléfono podrá entonces usar en { $computer } las sesiones y las claves de API, y confirmar cosas.
            }
    }
remove_account_device = ¿Quitar «{ $device }» ({ $platform }) de tu cuenta?
restore_device_access = { $shows_count ->
        [yes] { $count ->
                [missing] { $computer ->
                        [here] ¿Devolver a «{ $device }» todo lo que se desactivó aquí?
                        [unnamed] ¿Devolver a «{ $device }» todo lo que se desactivó en uno de tus equipos?
                       *[other] ¿Devolver a «{ $device }» todo lo que se desactivó en { $computer }?
                    }
                [one] { $computer ->
                        [here] ¿Devolver a «{ $device }» todo lo que se desactivó aquí ({ $count } acción)?
                        [unnamed] ¿Devolver a «{ $device }» todo lo que se desactivó en uno de tus equipos ({ $count } acción)?
                       *[other] ¿Devolver a «{ $device }» todo lo que se desactivó en { $computer } ({ $count } acción)?
                    }
                [many] { $computer ->
                        [here] ¿Devolver a «{ $device }» todo lo que se desactivó aquí ({ $count } de acciones)?
                        [unnamed] ¿Devolver a «{ $device }» todo lo que se desactivó en uno de tus equipos ({ $count } de acciones)?
                       *[other] ¿Devolver a «{ $device }» todo lo que se desactivó en { $computer } ({ $count } de acciones)?
                    }
               *[other] { $computer ->
                        [here] ¿Devolver a «{ $device }» todo lo que se desactivó aquí ({ $count } acciones)?
                        [unnamed] ¿Devolver a «{ $device }» todo lo que se desactivó en uno de tus equipos ({ $count } acciones)?
                       *[other] ¿Devolver a «{ $device }» todo lo que se desactivó en { $computer } ({ $count } acciones)?
                    }
            }
       *[no] { $computer ->
                [here] ¿Devolver a «{ $device }» todo lo que se desactivó aquí?
                [unnamed] ¿Devolver a «{ $device }» todo lo que se desactivó en uno de tus equipos?
               *[other] ¿Devolver a «{ $device }» todo lo que se desactivó en { $computer }?
            }
    }
review_pair_device_with_computers = { $class ->
        [phone] { $count ->
                [one] ¿Dar al teléfono «{ $device }» (clave { $key }) acceso estándar a { $count } equipo? Para las sesiones y las claves de API, aún hará falta una confirmación en cada equipo.
                [many] ¿Dar al teléfono «{ $device }» (clave { $key }) acceso estándar a { $count } de equipos? Para las sesiones y las claves de API, aún hará falta una confirmación en cada equipo.
               *[other] ¿Dar al teléfono «{ $device }» (clave { $key }) acceso estándar a { $count } equipos? Para las sesiones y las claves de API, aún hará falta una confirmación en cada equipo.
            }
       *[app] { $count ->
                [one] ¿Dar a la aplicación de escritorio «{ $device }» (clave { $key }) acceso estándar a { $count } equipo? Para las sesiones y las claves de API, es posible que aún haga falta una confirmación en cada equipo.
                [many] ¿Dar a la aplicación de escritorio «{ $device }» (clave { $key }) acceso estándar a { $count } de equipos? Para las sesiones y las claves de API, es posible que aún haga falta una confirmación en cada equipo.
               *[other] ¿Dar a la aplicación de escritorio «{ $device }» (clave { $key }) acceso estándar a { $count } equipos? Para las sesiones y las claves de API, es posible que aún haga falta una confirmación en cada equipo.
            }
    }
set_device_class = { $class ->
        [phone] ¿Definir «{ $device }» como teléfono?
        [sim] ¿Definir «{ $device }» como teléfono simulado?
        [app] ¿Definir «{ $device }» como aplicación?
       *[computer] ¿Definir «{ $device }» como equipo?
    }
set_local_approval_key = { $change ->
        [replace] { $computer ->
                [here] ¿Sustituir la clave de aprobación que Alfonso usa para aprobar las solicitudes de este equipo?
                [unnamed] ¿Sustituir la clave de aprobación que Alfonso usa para aprobar las solicitudes de uno de tus equipos?
               *[other] ¿Sustituir la clave de aprobación que Alfonso usa para aprobar las solicitudes de { $computer }?
            }
       *[register] { $computer ->
                [here] ¿Permitir que Alfonso use una clave de aprobación nueva para aprobar las solicitudes de este equipo?
                [unnamed] ¿Permitir que Alfonso use una clave de aprobación nueva para aprobar las solicitudes de uno de tus equipos?
               *[other] ¿Permitir que Alfonso use una clave de aprobación nueva para aprobar las solicitudes de { $computer }?
            }
    }
set_local_approval_key_on_computers = { $computer ->
        [here] ¿Permitir que Alfonso use una clave de aprobación nueva? Lo que permitas con ella también puede valer en tus otros equipos. Puedes desactivarlo en cada uno de ellos.
        [unnamed] ¿Permitir que Alfonso use una clave de aprobación nueva en uno de tus equipos? Lo que permitas con ella también puede valer en tus otros equipos. Puedes desactivarlo en cada uno de ellos.
       *[other] ¿Permitir que Alfonso use una clave de aprobación nueva en { $computer }? Lo que permitas con ella también puede valer en tus otros equipos. Puedes desactivarlo en cada uno de ellos.
    }
show_add_computer_code = { $computer ->
        [here] ¿Mostrar el código para añadir este equipo a una cuenta?
        [unnamed] ¿Mostrar el código para añadir el equipo que pide permiso a una cuenta?
       *[other] ¿Mostrar el código para añadir { $computer } a una cuenta?
    }
start_as_new_computer = { $computer ->
        [here] ¿Dar a este equipo una identidad nueva en «{ -connected-devices }»? Todas sus vinculaciones terminarán.
        [unnamed] ¿Dar a uno de tus equipos una identidad nueva en «{ -connected-devices }»? Todas sus vinculaciones terminarán.
       *[other] ¿Dar a { $computer } una identidad nueva en «{ -connected-devices }»? Todas sus vinculaciones terminarán.
    }
use_shared_permissions_before_sync = { $computer ->
        [here] ¿Volver a usar aquí los permisos para todos tus equipos? Los permisos que mientras tanto hayas revocado en otro equipo volverían a valer aquí hasta que ese otro equipo esté encendido.
        [unnamed] ¿Volver a usar en uno de tus equipos los permisos para todos tus equipos? Los permisos que mientras tanto hayas revocado en otro equipo volverían a valer en el equipo que pide la confirmación hasta que el otro equipo esté encendido.
       *[other] ¿Volver a usar en { $computer } los permisos para todos tus equipos? Los permisos que mientras tanto hayas revocado en otro equipo volverían a valer en { $computer } hasta que el otro equipo esté encendido.
    }
