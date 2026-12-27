answered_slowly = { $fonso } tardó { $took } en responder en { $project }. Es un proyecto grande.
backup_away = { $computer ->
        [unnamed] No se puede conectar con uno de tus equipos.
       *[other] No se puede conectar con { $computer }.
    }
    .help = { $since ->
        [missing] Enciéndelo.
       *[other] Enciéndelo. Última conexión: { DAY($since) }, { $since }.
    }
files_changed = { $files ->
        [one] { $files } ha cambiado.
       *[other] { $files } han cambiado.
    }
no_space = Al disco le quedan { $free } y se necesitan { $needed }.
    .help = Libera espacio.
refused = { $why ->
        [missing] { $company } se negó: «{ $said }»
        [too_long] El texto es demasiado largo para { $model }. { $company } dice: «{ $said }»
        [too_many] Hubo demasiadas solicitudes para { $model }. { $company } dice: «{ $said }»
       *[other] { $company } se negó a usar { $model }: «{ $said }»
    }
spent = El límite de { $amount } está agotado.
    .help = Se renueva en { LEFT($ends) }.
    .short = Límite agotado
two_keys_stored = { $count ->
        [missing] Hay varias claves guardadas para { $provider }
        [2] Hay dos claves guardadas para { $provider }
        [one] Hay una clave de más guardada para { $provider }
        [many] Hay { $count } de claves guardadas para { $provider }
       *[other] Hay { $count } claves guardadas para { $provider }
    }, y «{ $module }» no sabe de quién es cada una.
    .help = Quita la que no uses.
    .short = Varias claves, un proveedor
wrong_setting = { $program } no conoce un ajuste de { $file }.
    .help = Deja que CortexKit busque qué falla.

# Approval card phrases.
about_report = Sobre el informe
allow_once = Permitir una vez
allow_over_limit = Permitir { $amount } por encima del límite
allow_settings_change = { $count ->
    [1] permitir el cambio de un ajuste para { $plugin }
    [many] permitir el cambio de { $count } de ajustes para { $plugin }
   *[other] permitir el cambio de { $count } ajustes para { $plugin }
}
    .alone = { $count ->
        [1] ¿Permitir el cambio de un ajuste para { $plugin }?
        [many] ¿Permitir el cambio de { $count } de ajustes para { $plugin }?
       *[other] ¿Permitir el cambio de { $count } ajustes para { $plugin }?
    }
always_allow_recipient = { $where ->
    [this_computer] Permitir siempre enviar correos a { $recipient } en este equipo
   *[signed_computers] Permitir siempre enviar correos a { $recipient }
}
amount = { $amount }
calendar_heading = Calendarios
calendar_noun = calendarios
card_count = { $count ->
    [one] { $count } calendario
    [many] { $count } de calendarios
   *[other] { $count } calendarios
}
card_ignored_optional = Continúa.
card_names = { $names }
card_optional = { $folder ->
    [missing] Continúa.
   *[other] Continúa en { $folder }.
}
card_quote = Dice «{ $quote }».
card_set = { WORDS($permissions, -example-permission) }
card_system = { $computer ->
        [here] enviar un mensaje
        [unnamed] enviar un mensaje en uno de tus equipos
       *[other] enviar un mensaje en { $computer }
    }
    .alone = { $computer ->
        [here] ¿Enviar un mensaje?
        [unnamed] ¿Enviar un mensaje en uno de tus equipos?
       *[other] ¿Enviar un mensaje en { $computer }?
    }
card_time = { $at }
choose_calendars = Elige calendarios
confirm_amount_over_limit = ¿Confirmas un gasto de { $amount } por encima del límite diario?
daily = Cada día
daily_limit = Límite diario
dont_send = No enviar
dry_run = Simulación
enter_one_use_password = Introduce una contraseña de un solo uso
hourly = Cada hora
interval = Intervalo
may_send_more_mail = Este informe puede enviar más correos.
not_now = Ahora no
over_daily_limit = ¿Superar el límite diario en { $amount }?
password_opens_for_this_command = La contraseña solo se abre para este comando.
report_interval = El informe ahora se ejecuta cada { $interval }.
run_over_daily_limit = ¿Permitir que esta ejecución gaste { $amount } por encima del límite de hoy?
send = Enviar
send_email = Enviar un correo
send_one_email = Enviar un solo correo a { $recipient }
sudo_password = Contraseña de sudo
total_with_run = Total con esta ejecución
update_report = ¿Actualizar { $report }?
version = Versión { $number }
wants_to_send_email = { $sender } quiere enviar un correo con { $plugin }.
which_calendars_to_read = ¿Qué calendarios puede leer { $agent }?
