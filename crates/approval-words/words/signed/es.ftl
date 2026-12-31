access_add = ¿Añadir el complemento «{ $name }»?
access_asked_name = Pidió el nombre «{ $name }».
access_can = Podrá:
access_give = ¿Dar más acceso al complemento «{ $name }»?
access_give_part = { $module ->
    [aft] ¿Dar más acceso a «{ -agent-foundational-toolkit }»?
    [astrocyte] ¿Dar más acceso a «{ -spending-tracker }»?
    [basal] ¿Dar más acceso a «{ -automations }»?
    [broca] ¿Dar más acceso a «{ -model-runner }»?
    [callosum] ¿Dar más acceso a «{ -connected-devices }»?
    [cerebellum] ¿Dar más acceso a «{ -browser-and-computer-use }»?
    [cingulate] ¿Dar más acceso a «{ -approvals }»?
    [ckbus] ¿Dar más acceso a «{ -message-bus }»?
    [claustrum] ¿Dar más acceso a «{ -credential-vault }»?
    [colliculus] ¿Dar más acceso a «{ -voice-and-media }»?
    [core] ¿Dar más acceso a { -cortexkit }?
    [engram] ¿Dar más acceso a «{ -backup-and-restore }»?
    [entorhinal] ¿Dar más acceso a «{ -fonsos-and-projects }»?
    [fusiform] ¿Dar más acceso a «{ -model-catalog }»?
    [inspect] ¿Dar más acceso a «{ -process-inspector }»?
    [insula] ¿Dar más acceso a «{ -usage-limits }»?
    [magic_context] ¿Dar más acceso a «{ -context-and-memory-manager }»?
    [motor] ¿Dar más acceso a «{ -remote-builds }»?
    [nats_hub] ¿Dar más acceso a «{ -message-bus-hub }»?
    [nats_server] ¿Dar más acceso a «{ -message-bus-server }»?
    [occipital] ¿Dar más acceso a «{ -chat-views }»?
   *[other_service] ¿Dar más acceso a { -unnamed-service(case: "a") }?
    [plexus] ¿Dar más acceso a «{ -service-connections }»?
    [prefrontal] ¿Dar más acceso a «{ -agent-coordination }»?
    [striatum] ¿Dar más acceso a «{ -ai-model-routing }»?
    [mcp] ¿Dar más acceso a «{ -mcp-gateway }»?
    [synapse] ¿Dar más acceso a «{ -local-ai-engine }»?
    [thalamus] ¿Dar más acceso a «{ -third-party-harnesses }»?
    [wernicke] ¿Dar más acceso a «{ -chat-bots }»?
}
access_give_unknown = ¿Dar más acceso a «{ $name }»?
access_list_all = Ver qué secretos hay en «{ $name }», sin leer su contenido
access_list_one = Ver que «{ $name }» existe, sin leer su contenido
access_nothing = No pide ningún acceso. Puedes dárselo más adelante.
access_read_all = Leer todos los secretos de «{ $name }»
access_read_one = Leer «{ $name }»
act_allow_revoked = Permitir hasta que lo revoques
another_computer = otro equipo
asked_from = { $home ->
    [unnamed] Se pidió desde otro equipo
   *[other] Se pidió desde { $home }
}
asker_not_yours = No es uno de tus Fonsos.
check_everywhere = en todos los equipos
code_changed = Algo cambió en el equipo desde que se creó esta tarjeta. Empieza de nuevo donde lo iniciaste.
code_decided = Ya se respondió a esta solicitud.
code_expired = Esta solicitud caducó. El Fonso tiene que enviar otra solicitud.
code_grant_conflict = Otro permiso impide conceder este. Mira en «Permisos».
code_home_elsewhere = Los secretos se guardan en otro equipo.
code_invalid = El equipo no aceptó la aprobación. Puede que la solicitud haya caducado o que ya tenga respuesta.
code_key_unproven = El equipo todavía no ha confirmado la clave de aprobación de { WORDS($device, -this-device) }. Inténtalo de nuevo en un momento.
code_name_used = Otro complemento ya tiene este nombre. Empieza de nuevo con otro nombre.
code_no_keys = El equipo todavía no tiene las claves de { WORDS($device, -this-device) }. Inténtalo de nuevo.
code_no_pairing = El equipo no pudo comprobar en este momento la vinculación de { WORDS($device, -this-device) }. Inténtalo de nuevo.
code_no_programs = { $home ->
    [unnamed] El equipo todavía no acepta contraseñas de sudo.
   *[other] { $home } todavía no acepta contraseñas de sudo.
}
code_not_found = El equipo no tiene ese secreto o no permite que { WORDS($device, -this-device) } use secretos.
code_not_genuine = Solo una versión publicada de Alfonso puede aprobar esto.
code_not_understood = El equipo no aceptó la solicitud. Puede que esta versión de Alfonso no sea compatible con la del equipo.
code_other = El equipo rechazó la solicitud.
code_other_keys = El equipo tiene otras claves para { WORDS($device, -this-device) }. { WORDS($device, -this-device-first) } no puede guardar secretos ni aprobar su uso hasta que se vuelva a vincular.
code_remote_setup = El equipo no puede determinar qué equipo guarda los secretos.
code_replaced = La clave de API guardada cambió o se quitó.
code_revoking = El equipo todavía está revocando otros permisos. Inténtalo de nuevo en un momento.
code_setup = El equipo todavía no está configurado para guardar secretos.
code_store = El equipo no pudo guardar eso. No cambió nada. Inténtalo de nuevo.
code_sync_not_ready = { $home ->
    [unnamed] El equipo todavía no comparte claves con tus otros equipos.
   *[other] { $home } todavía no comparte claves con tus otros equipos.
}
code_too_large = Esto supera el tamaño que admite el equipo.
covers_fonso = Se aplica solo a este Fonso, no a sus agentes auxiliares.
covers_what_asked = Se aplica solo a quien lo pidió.
covers_worker = Se aplica solo a este agente auxiliar.
covers_workers = Se aplica al Fonso y a todos sus agentes auxiliares.
effect_change = Modificar
effect_read = Leer
effect_send = Enviar
expects_in_words = { $fonso ->
    [unnamed] Lo que el Fonso espera que pase
   *[other] Lo que { $fonso } espera que pase
}
far_text = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agente auxiliar de un Fonso podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
       *[other] Un agente auxiliar de { $fonso } podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
       *[other] { $fonso } podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    }
    [unknown_worker] Un agente auxiliar podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } no conoce podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    [program_on_home] { $home ->
        [unnamed] Un programa en el equipo podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
       *[other] Un programa en { $home } podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    }
    [something_on_home] { $home ->
        [unnamed] Algo en el equipo podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
       *[other] Algo en { $home } podrá usar «{ $secret }» hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    }
}
far_text_many = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agente auxiliar de un Fonso podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
       *[other] Un agente auxiliar de { $fonso } podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
       *[other] { $fonso } podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    }
    [unknown_worker] Un agente auxiliar podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } no conoce podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    [program_on_home] { $home ->
        [unnamed] Un programa en el equipo podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
       *[other] Un programa en { $home } podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    }
    [something_on_home] { $home ->
        [unnamed] Algo en el equipo podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
       *[other] Algo en { $home } podrá usarlos hasta que revoques el permiso. Es más de lo que esta solicitud necesita ahora. Puedes revocarlo en «Permisos».
    }
}
far_title = Dura hasta que lo revoques
here_away = { $home ->
    [unnamed] No se puede conectar con el equipo.
   *[other] No se puede conectar con { $home }.
}
here_confirm = { $home ->
    [unnamed] Primero confirma { WORDS($device, -this-device) } en el equipo de la bóveda. Hasta entonces, los secretos de ese equipo no se pueden usar desde { WORDS($device, -this-device) }. En el equipo de la bóveda, abre «Equipos» y permite que { WORDS($device, -this-device) } use la bóveda, o ejecuta el comando de abajo.
   *[other] Primero confirma { WORDS($device, -this-device) } en { $home }. Hasta entonces, los secretos de ese equipo no se pueden usar desde { WORDS($device, -this-device) }. En { $home }, abre «Equipos» y permite que { WORDS($device, -this-device) } use la bóveda, o ejecuta el comando de abajo.
}
here_elsewhere = Esto está en un equipo que no está vinculado con { WORDS($device, -this-device) }. Responde desde un equipo.
here_no_finger = Para aprobar esto, añade una huella o tu rostro en { WORDS($device, -device-settings) }. En { WORDS($device, -this-device) } no basta con { WORDS($device, -screen-lock) }.
here_no_lock = Para aprobar esto, configura { WORDS($device, -screen-lock) } en { WORDS($device, -this-device) }.
here_no_phones = { $home ->
    [unnamed] El acceso desde teléfonos está desactivado en la bóveda del equipo.
   *[other] El acceso desde teléfonos está desactivado en la bóveda de { $home }.
}
here_no_sensor = { WORDS($device, -this-device-first) } no puede aprobar esto. Para verificar que eres tú necesita una huella o tu rostro, y no tiene sensor para ninguno de los dos. Aprueba desde otro dispositivo.
here_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } todavía no está configurado para aprobar en el equipo. Aun así, puedes rechazar la solicitud.
   *[other] { WORDS($device, -this-device-first) } todavía no está configurado para aprobar en { $home }. Aun así, puedes rechazar la solicitud.
}
here_preparing = { $home ->
    [unnamed] Configurando las aprobaciones del equipo desde { WORDS($device, -this-device) }…
   *[other] Configurando las aprobaciones de { $home } desde { WORDS($device, -this-device) }…
}
here_refused = { WORDS($device, -this-device-first) } no puede aprobar solicitudes para esta bóveda. Usa un equipo.
holder_automation = La automatización «{ $flow }», versión { $version }
holder_computer = Cada equipo
holder_package = El paquete «{ $package }»
holder_project = Todos en el proyecto «{ $project }»
holder_fonso = { $workers ->
    [with_workers] { $fonso ->
        [unnamed] Un Fonso que { WORDS($device, -this-device) } no conoce, con todos sus agentes auxiliares
       *[other] { $fonso } y todos sus agentes auxiliares
    }
    [only] { $fonso ->
        [unnamed] Solo un Fonso que { WORDS($device, -this-device) } no conoce, sin sus agentes auxiliares
       *[other] Solo { $fonso }
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso que { WORDS($device, -this-device) } no conoce
       *[other] { $fonso }
    }
}
how_long = Duración
install_runs_elsewhere = Se ejecuta en otro equipo
install_runs_on = { $home ->
    [unnamed] Se ejecuta en el equipo
   *[other] Se ejecuta en { $home }
}
install_says_itself = Lo que dice de sí misma
install_text = Si lo permites, se instalará esta versión de la automatización. La automatización podrá usar todo lo que figura en la lista hasta que se desinstale o cambie de versión.
install_title = ¿Instalar la automatización «{ $flow }»?
install_version = Versión { $version }
key_basic = Inicio de sesión como «{ $name }» con este token
key_bearer = La clave de API va en el encabezado Authorization, como token de portador
key_header = La clave de API va en el encabezado «{ $name }»
key_json = La clave de API va en el cuerpo JSON, en «{ $name }»
key_place_unknown = La clave de API va en un lugar que esta aplicación no conoce.
key_query = La clave de API va en el parámetro de consulta «{ $name }»
lasts_day = Durante un día
lasts_hour = Durante una hora
lasts_hour_from_now = Durante una hora desde que lo permitas
lasts_installed = Mientras esta versión esté instalada
lasts_once = Una vez
lasts_revoked = Hasta que lo revoques
lasts_until = Hasta: { $time }
login_never_seen = El Fonso nunca ve la contraseña. El equipo la escribe en el formulario de inicio de sesión.
login_pressed = El Fonso nunca ve la contraseña. El equipo la escribe en el formulario de inicio de sesión y pulsa el botón para iniciar sesión.
login_presses = El equipo también pulsa el botón para iniciar sesión
neither_never_seen = El Fonso nunca ve estos secretos.
no_contradicts = Esta solicitud se contradice, así que no se puede permitir. Recházala.
no_fonso = Esta solicitud no dice qué Fonso la hace, así que no se puede permitir.
no_hidden_value = Esta solicitud tiene un valor oculto y { WORDS($device, -this-device) } no puede saber si es distinto del anterior. Por eso no se puede permitir desde aquí.
no_more_than_shown = Esta solicitud contiene más de lo que esta versión de Alfonso puede mostrar, así que no se puede permitir desde aquí.
no_needs_more = Esta solicitud necesita algo más que tu aprobación, y esta versión de Alfonso no puede pedirlo.
no_newer = Esta solicitud necesita una versión más reciente de Alfonso. Actualiza la aplicación o responde desde otro dispositivo.
no_other_computer = Esta automatización está configurada para ejecutarse en otro equipo, así que no se puede permitir desde aquí.
no_other_vault = Esta solicitud se refiere a la bóveda de otro equipo, así que solo puedes rechazarla.
no_request_over = Esta solicitud caducó. El Fonso tiene que enviar otra solicitud.
no_too_many = Firmas necesarias: { $count }. Responde desde un equipo.
no_unreadable = Esta solicitud no se puede leer aquí, así que no se puede permitir.
no_words_unreadable = No se puede leer lo que esta automatización dice de sí misma, así que no se puede permitir desde aquí.
nothing_allowed = No se permitió nada. { $reason }
on_no_length = Las solicitudes activadas no tienen ninguna duración en común. Desactiva una para permitir las demás.
on_none = Activa al menos una solicitud para permitirla.
on_not_usable = Esta solicitud cambió. Vuelve a abrirla.
only_methods = Solo solicitudes de red { $methods }
open_settings = Abrir ajustes
perm_sheet_on = En { $computers }
permission_install = ¿Instalar esto?
permission_install_use = ¿Instalar y permitir este acceso?
permission_keep = ¿Conservar este permiso?
permission_many = { $count ->
    [1] ¿Conceder este permiso?
   *[other] ¿Conceder estos { $count } permisos?
}
permission_many_install = { $count ->
    [one] ¿Instalar esto y conceder { $count } permiso?
   *[other] ¿Instalar esto y conceder { $count } permisos?
}
permission_many_keep = { $count ->
    [1] ¿Conservar este permiso?
   *[other] ¿Conservar estos { $count } permisos?
}
permission_replaces = { $count ->
    [one] Reemplaza un permiso anterior
    [many] Reemplaza { $count } de permisos anteriores
   *[other] Reemplaza { $count } permisos anteriores
}
permission_use = ¿Permitir este acceso?
reach_only = { $home ->
    [unnamed] Solo en el equipo
   *[other] Solo en { $home }
}
resource_account = Cuenta
resource_email = Correo
resource_folder = Carpeta
resource_host = Servidor
resource_mail_domain = Dominio de correo
resource_repository = Repositorio
resource_target = Destino
resource_website = Sitio web
secret_never_seen = El Fonso nunca ve el secreto. El equipo lo añade a las solicitudes de red del Fonso.
secret_sent_only = Solo se envía a
secret_signs_in = Para iniciar sesión en
secret_sudo_on = { $home ->
    [unnamed] Lo usa sudo en el equipo
   *[other] Lo usa sudo en { $home }
}
secrets_never_seen = El Fonso nunca los ve. El equipo los añade a las solicitudes de red del Fonso.
settings_change = { $count ->
    [one] Cambio en un ajuste de CortexKit
    [many] Cambios en { $count } de ajustes de CortexKit
   *[other] Cambios en { $count } ajustes de CortexKit
}

settings_changed_in_files = { $count ->
    [one] Se modificó un ajuste en los archivos de CortexKit
    [many] Se modificaron { $count } de ajustes en los archivos de CortexKit
   *[other] Se modificaron { $count } ajustes en los archivos de CortexKit
}
settings_not_yet = { $count ->
    [one] No tiene efecto hasta que lo apruebes.
   *[other] No tienen efecto hasta que los apruebes.
}
settings_on = { $home ->
    [unnamed] Ajustes en el equipo
   *[other] Ajustes en { $home }
}
sign_settings_title = Aprobar este cambio de ajustes
signed_cannot = Esto no se puede aprobar desde { WORDS($device, -this-device) }.
signed_changed = La solicitud cambió. No se envió nada.
signed_check_clock = Comprueba la fecha y la hora de { WORDS($device, -this-device) }.
signed_delivery_over = El plazo para enviar la respuesta terminó.
signed_not_verified = No se pudo verificar la aprobación. No se cambió nada.
signed_permission_over = Este permiso caducó.
signed_tap_not_set_up = { $home ->
    [unnamed] No se pudo configurar esto en el equipo. Inténtalo de nuevo.
   *[other] No se pudo configurar esto en { $home }. Inténtalo de nuevo.
}
signed_vault_away = No se pudo conectar a tiempo con la bóveda. No se permitió nada.
signed_vault_not_all = La bóveda no permitió todo lo que necesita esta automatización, así que no se instaló.
signed_vault_refused = La bóveda no permitió esto. No cambió nada.
signed_wrong = La firma no funcionó. No se envió nada.
subject_ability = Capacidad
subject_bot = Bot
subject_connection = Conexión
subject_credential = Clave de API guardada
subject_package = Paquete
subject_secret = Secreto
thing_left_out = Queda fuera. El equipo no permitirá esta solicitud.
thing_over = El plazo de esta solicitud terminó.
undo_no = { $fonso ->
    [unnamed] El Fonso dice que no se puede deshacer
   *[other] { $fonso } dice que no se puede deshacer
}
undo_unknown = { $fonso ->
    [unnamed] El Fonso no sabe si se puede deshacer
   *[other] { $fonso } no sabe si se puede deshacer
}
undo_yes = { $fonso ->
    [unnamed] El Fonso dice que se puede deshacer
   *[other] { $fonso } dice que se puede deshacer
}
unnamed_thing = No tiene un nombre que { WORDS($device, -this-device) } pueda comprobar.
wants_login = ¿Iniciar sesión en { $site } con el acceso guardado «{ $login }»?
wants_login_quoted_site = ¿Iniciar sesión en «{ $site }» con el acceso guardado «{ $login }»?
wants_login_several = ¿Iniciar sesión con el acceso guardado «{ $login }»?
wants_secret = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agente auxiliar de un Fonso quiere usar un secreto
       *[other] Un agente auxiliar de { $fonso } quiere usar un secreto
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso quiere usar un secreto
       *[other] { $fonso } quiere usar un secreto
    }
    [unknown_worker] Un agente auxiliar quiere usar un secreto
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } no conoce quiere usar un secreto
    [program_on_home] { $home ->
        [unnamed] Un programa en el equipo quiere usar un secreto
       *[other] Un programa en { $home } quiere usar un secreto
    }
    [something_on_home] { $home ->
        [unnamed] Algo en el equipo quiere usar un secreto
       *[other] Algo en { $home } quiere usar un secreto
    }
}
wants_secrets = { $asker ->
    [worker] { $fonso ->
        [unnamed] { $count ->
            [one] Un agente auxiliar de un Fonso quiere usar { $count } secreto
           *[other] Un agente auxiliar de un Fonso quiere usar { $count } secretos
        }
       *[other] { $count ->
            [one] Un agente auxiliar de { $fonso } quiere usar { $count } secreto
           *[other] Un agente auxiliar de { $fonso } quiere usar { $count } secretos
        }
    }
   *[other] { $fonso ->
        [unnamed] { $count ->
            [one] Un Fonso quiere usar { $count } secreto
           *[other] Un Fonso quiere usar { $count } secretos
        }
       *[other] { $count ->
            [one] { $fonso } quiere usar { $count } secreto
           *[other] { $fonso } quiere usar { $count } secretos
        }
    }
    [unknown_worker] { $count ->
        [one] Un agente auxiliar quiere usar { $count } secreto
       *[other] Un agente auxiliar quiere usar { $count } secretos
    }
    [unknown_fonso] { $count ->
        [one] Un Fonso que { WORDS($device, -this-device) } no conoce quiere usar { $count } secreto
       *[other] Un Fonso que { WORDS($device, -this-device) } no conoce quiere usar { $count } secretos
    }
    [program_on_home] { $home ->
        [unnamed] { $count ->
            [one] Un programa en el equipo quiere usar { $count } secreto
           *[other] Un programa en el equipo quiere usar { $count } secretos
        }
       *[other] { $count ->
            [one] Un programa en { $home } quiere usar { $count } secreto
           *[other] Un programa en { $home } quiere usar { $count } secretos
        }
    }
    [something_on_home] { $home ->
        [unnamed] { $count ->
            [one] Algo en el equipo quiere usar { $count } secreto
           *[other] Algo en el equipo quiere usar { $count } secretos
        }
       *[other] { $count ->
            [one] Algo en { $home } quiere usar { $count } secreto
           *[other] Algo en { $home } quiere usar { $count } secretos
        }
    }
}
wants_ssh = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agente auxiliar de un Fonso quiere iniciar sesión en «{ $host }»
       *[other] Un agente auxiliar de { $fonso } quiere iniciar sesión en «{ $host }»
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso quiere iniciar sesión en «{ $host }»
       *[other] { $fonso } quiere iniciar sesión en «{ $host }»
    }
    [unknown_worker] Un agente auxiliar quiere iniciar sesión en «{ $host }»
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } no conoce quiere iniciar sesión en «{ $host }»
    [program_on_home] { $home ->
        [unnamed] Un programa en el equipo quiere iniciar sesión en «{ $host }»
       *[other] Un programa en { $home } quiere iniciar sesión en «{ $host }»
    }
    [something_on_home] { $home ->
        [unnamed] Algo en el equipo quiere iniciar sesión en «{ $host }»
       *[other] Algo en { $home } quiere iniciar sesión en «{ $host }»
    }
}
wants_program = { $home ->
    [unnamed] No se sabe a qué equipo se refiere esta solicitud
   *[other] { $asker ->
        [worker] { $fonso ->
            [unnamed] Un agente auxiliar de un Fonso quiere ejecutar { $program } en { $home }
           *[other] Un agente auxiliar de { $fonso } quiere ejecutar { $program } en { $home }
        }
        [unknown_worker] Un agente auxiliar quiere ejecutar { $program } en { $home }
        [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } no conoce quiere ejecutar { $program } en { $home }
        [program_on_home] Un programa en { $home } quiere ejecutar { $program }
       *[other] { $fonso ->
            [unnamed] Un Fonso quiere ejecutar { $program } en { $home }
           *[other] { $fonso } quiere ejecutar { $program } en { $home }
        }
    }
}
program_gets_password = { $program } recibe la contraseña llamada «{ $password }». CortexKit no puede comprobar qué hace { $program } con ella.
program_path = Programa
program_file = Archivo real del programa
program_arguments = Argumentos
program_no_arguments = Argumentos: ninguno
program_computer = Equipo
wants_sudo = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agente auxiliar de un Fonso quiere ejecutar un comando como administrador
       *[other] Un agente auxiliar de { $fonso } quiere ejecutar un comando como administrador
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso quiere ejecutar un comando como administrador
       *[other] { $fonso } quiere ejecutar un comando como administrador
    }
    [unknown_worker] Un agente auxiliar quiere ejecutar un comando como administrador
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } no conoce quiere ejecutar un comando como administrador
    [program_on_home] { $home ->
        [unnamed] Un programa en el equipo quiere ejecutar un comando como administrador
       *[other] Un programa en { $home } quiere ejecutar un comando como administrador
    }
    [something_on_home] { $home ->
        [unnamed] Algo en el equipo quiere ejecutar un comando como administrador
       *[other] Algo en { $home } quiere ejecutar un comando como administrador
    }
}
wants_sudo_as = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agente auxiliar de un Fonso quiere ejecutar un comando como «{ $user }»
       *[other] Un agente auxiliar de { $fonso } quiere ejecutar un comando como «{ $user }»
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso quiere ejecutar un comando como «{ $user }»
       *[other] { $fonso } quiere ejecutar un comando como «{ $user }»
    }
    [unknown_worker] Un agente auxiliar quiere ejecutar un comando como «{ $user }»
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } no conoce quiere ejecutar un comando como «{ $user }»
    [program_on_home] { $home ->
        [unnamed] Un programa en el equipo quiere ejecutar un comando como «{ $user }»
       *[other] Un programa en { $home } quiere ejecutar un comando como «{ $user }»
    }
    [something_on_home] { $home ->
        [unnamed] Algo en el equipo quiere ejecutar un comando como «{ $user }»
       *[other] Algo en { $home } quiere ejecutar un comando como «{ $user }»
    }
}
confirm_action = { $action ->
    [use_new] { $check_by ->
        [icon] Usar los ajustes nuevos
        [then_verify] Usar los ajustes nuevos y verificar que eres tú
       *[other] Usar los ajustes nuevos con { WORDS($check_by, -check-method) }
    }
    [approve] { $check_by ->
        [icon] Aprobar
        [then_verify] Aprobar y verificar que eres tú
       *[other] Aprobar con { WORDS($check_by, -check-method) }
    }
    [allow_some] { $check_by ->
        [icon] Permitir { NUMBER($selected) } de { NUMBER($total) }
        [then_verify] Permitir { NUMBER($selected) } de { NUMBER($total) } y verificar que eres tú
       *[other] Permitir { NUMBER($selected) } de { NUMBER($total) } con { WORDS($check_by, -check-method) }
    }
    [allow_both] { $check_by ->
        [icon] Permitir las 2 solicitudes
        [then_verify] Permitir las 2 solicitudes y verificar que eres tú
       *[other] Permitir las 2 solicitudes con { WORDS($check_by, -check-method) }
    }
    [allow_all] { $check_by ->
        [icon] { $total ->
            [1] Permitir la solicitud
           *[other] Permitir las { $total } solicitudes
        }
        [then_verify] { $total ->
            [1] Permitir la solicitud y verificar que eres tú
           *[other] Permitir las { $total } solicitudes y verificar que eres tú
        }
       *[other] { $total ->
            [1] Permitir la solicitud con { WORDS($check_by, -check-method) }
           *[other] Permitir las { $total } solicitudes con { WORDS($check_by, -check-method) }
        }
    }
    [allow_once] { $check_by ->
        [icon] Permitir una vez
        [then_verify] Permitir una vez y verificar que eres tú
       *[other] Permitir una vez con { WORDS($check_by, -check-method) }
    }
   *[allow] { $check_by ->
        [icon] Permitir
        [then_verify] Permitir y verificar que eres tú
       *[other] Permitir con { WORDS($check_by, -check-method) }
    }
}
requester_label = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agente auxiliar de un Fonso
       *[other] Un agente auxiliar de { $fonso }
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso
       *[other] { $fonso }
    }
    [unknown_worker] Un agente auxiliar
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } no conoce
    [program_on_home] { $home ->
        [unnamed] Un programa en el equipo
       *[other] Un programa en { $home }
    }
    [something_on_home] { $home ->
        [unnamed] Algo en el equipo
       *[other] Algo en { $home }
    }
}
