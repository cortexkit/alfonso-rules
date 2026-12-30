post_sending = Enviando…

cant_reach = { $computer ->
     [here] No se puede conectar con este equipo
     [unnamed] No se puede conectar con ese equipo
    *[other] No se puede conectar con { $computer }
}

post_cant_reach_text = { $computer ->
     [here] Alfonso no puede conectarse a un servicio de este equipo. Seguirá intentándolo.
     [unnamed] { WORDS($device, -this-device-first) } no puede conectarse con ese equipo en este momento. Seguirá intentándolo y enviará el mensaje cuando se conecte.
    *[other] { WORDS($device, -this-device-first) } no puede conectarse con { $computer } en este momento. Seguirá intentándolo y enviará el mensaje cuando se conecte.
}

post_offline = Sin conexión a internet

post_offline_text = { WORDS($device, -this-device-first) } no tiene conexión. El mensaje se enviará cuando la recupere.

post_not_ready = { $computer ->
     [here] Este equipo no está listo
     [unnamed] Ese equipo no está listo
    *[other] El equipo { $computer } no está listo
}

post_not_ready_text = { $computer ->
     [here] Un servicio de este equipo se está iniciando o está ocupado. El mensaje se enviará cuando el servicio esté listo.
     [unnamed] Un servicio de ese equipo se está iniciando o está ocupado. El mensaje se enviará cuando el servicio esté listo.
    *[other] Un servicio de { $computer } se está iniciando o está ocupado. El mensaje se enviará cuando el servicio esté listo.
}

post_sends_when_it_can = { $reason } El mensaje se enviará en cuanto sea posible.

post_computer_restored = { $computer ->
     [here] Se está restaurando este equipo desde una copia de seguridad
     [unnamed] Se está restaurando ese equipo desde una copia de seguridad
    *[other] Se está restaurando el equipo { $computer } desde una copia de seguridad
}

post_computer_restored_text = Tu mensaje se enviará cuando termine.

post_dropped = Aún sin confirmación

post_dropped_text = Puede que ya haya llegado. { WORDS($device, -this-device-first) } sigue intentando enviarlo. El Fonso no lo recibirá dos veces.

post_dropped_room = Puede que ya haya llegado. { WORDS($device, -this-device-first) } sigue intentando enviarlo. El mensaje no aparecerá dos veces.

post_waiting_fonso = En espera del Fonso

post_place_text = { WORDS($device, -this-device-first) } está comprobando en qué equipo está { $recipient }.

post_move_text = { $recipient } se está trasladando. Tu mensaje se enviará cuando termine el traslado.

post_agree = { $recipient } está ahora en otro equipo

post_agree_text = { $computer ->
     [here] Este mensaje se escribió para otro equipo. ¿Enviarlo a { $recipient } en este equipo?
     [unnamed] Este mensaje se escribió para otro equipo. ¿Enviarlo a { $recipient } en su equipo actual?
    *[other] Este mensaje se escribió para otro equipo. ¿Enviarlo a { $recipient } en { $computer }?
}

post_waiting_account = En espera de una cuenta

post_waiting_models = En espera de la lista de modelos de IA

post_keeps_trying = { $reason } Se seguirá intentando hasta: { $time }.

post_sends_at = { $reason } Próximo intento: { $time }.

short_limit = Límite de uso alcanzado.
short_busy = La cuenta está ocupada.
short_no_account = Todavía no hay ninguna cuenta libre.

post_limit = La cuenta del Fonso ha alcanzado su límite de uso.

post_busy_account = La cuenta del Fonso está ocupada con otras respuestas.

post_no_account_now = Ninguna cuenta puede procesar este mensaje todavía.

post_busy = { $computer ->
     [here] Un servicio de este equipo se está iniciando o está ocupado.
     [unnamed] Un servicio de ese equipo se está iniciando o está ocupado.
    *[other] Un servicio de { $computer } se está iniciando o está ocupado.
}

post_models_withdrawn = CortexKit ya no confía en su lista de modelos de IA.

post_models_unchecked = { $computer ->
     [here] Este equipo no puede comprobar la lista de modelos de IA en este momento.
     [unnamed] Ese equipo no puede comprobar la lista de modelos de IA en este momento.
    *[other] { $computer } no puede comprobar la lista de modelos de IA en este momento.
}

post_models_changed = La lista de modelos de IA acaba de cambiar.

post_models_other = La lista de modelos de IA no se puede usar en este momento.

post_files = Enviando los archivos…

post_storage = { WORDS($device, -this-device-first) } no puede guardar nada en este momento

post_storage_text = El mensaje no puede salir hasta que se guarde.

post_restarting = El programa del Fonso se está reiniciando. Tu mensaje espera a que esté listo.

post_vault = { $computer ->
     [here] No se puede conectar ahora con la «{ -credential-vault }» de este equipo.
     [unnamed] No se puede conectar ahora con la «{ -credential-vault }» de ese equipo.
    *[other] No se puede conectar ahora con la «{ -credential-vault }» de { $computer }.
}

post_waiting_asleep = En espera hasta que { $recipient } despierte.

post_vault_blocked = { $computer ->
     [here] La «{ -credential-vault }» de este equipo está bloqueada o todavía se está iniciando.
     [unnamed] La «{ -credential-vault }» de ese equipo está bloqueada o todavía se está iniciando.
    *[other] La «{ -credential-vault }» de { $computer } está bloqueada o todavía se está iniciando.
}

post_restore_wait = { $reason } Tu mensaje se enviará cuando se restaure el chat.

post_reply_wait = { $reason } Tu mensaje se enviará cuando se reanude la respuesta.

post_spend_check = En espera: tus gastos no se pueden comprobar en este momento.

post_hub = En espera del equipo de la sala compartida

post_taken_waits = { $computer ->
     [here] Este equipo tiene el mensaje y se lo entregará a { $recipient } en cuanto pueda.
     [unnamed] Ese equipo tiene el mensaje y se lo entregará a { $recipient } en cuanto pueda.
    *[other] { $computer } tiene el mensaje y se lo entregará a { $recipient } en cuanto pueda.
}

details_paused = En pausa
