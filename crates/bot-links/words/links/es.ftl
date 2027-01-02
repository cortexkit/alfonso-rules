title = Vínculos de bots
not_linked = Aún sin conectar
below = Un bot tiene su propio nombre. Con un complemento, { $fonso } trabaja en tu nombre.
silent_chats = Ahora mismo no se pueden leer Slack, Discord ni Telegram.
silent_one = Ahora mismo no se puede leer { $place }.
newer = Para ver todo lo que hay en esta página, necesitas una versión más reciente de Alfonso.

offer_github = { $fonso } puede escribir allí con su propio nombre.
offer_github_as_you = Escribe desde tu cuenta
offer_slack = { $fonso } responde en tu espacio de trabajo cuando alguien menciona a su bot
offer_discord = { $fonso } responde en un servidor cuando alguien menciona a su bot
offer_telegram = { $fonso } responde cuando escribes a su bot
set_up_there = { $computer ->
    [unnamed] Configúralo en Alfonso, en el equipo del Fonso.
   *[other] Configúralo en Alfonso, en { $computer }.
}
vault_silent = La «{ -credential-vault }» no responde ahora mismo.

writes_as = { $count ->
    [one] Escribe como { $login } en { $count } repositorio
    [many] Escribe como { $login } en { $count } de repositorios
   *[other] Escribe como { $login } en { $count } repositorios
}
writes_unheard = Escribe como { $login }, pero aún no se entera de los comentarios nuevos
waits_for_answer = Su bot espera tu respuesta
being_set_up = Su bot se está configurando
unfinished = La configuración del bot no está completa
nowhere_to_write = { $login } aún no puede escribir en ningún sitio
switched_off = Su bot está desactivado
moves = Su bot se traslada junto con { $fonso }
needs_newer = Para ver el estado del bot, necesitas una versión más reciente de Alfonso

in_workspace = { $fonso } en el espacio de trabajo «{ $workspace }»
in_your_workspace = { $fonso } en tu espacio de trabajo
on_servers = { $count ->
    [one] En { $count } servidor
    [many] En { $count } de servidores
   *[other] En { $count } servidores
}
connected = Conectado
only_you = { $bot } · solo tú puedes escribir al bot
you_and = { $count ->
    [one] { $bot } · con permiso para escribir al bot: tú y { $count } persona
    [many] { $bot } · con permiso para escribir al bot: tú y { $count } de personas
   *[other] { $bot } · con permiso para escribir al bot: tú y { $count } personas
}
nobody = { $bot } · aún nadie puede escribir al bot
others = { $count ->
    [one] { $bot } · { $count } persona puede escribir al bot
    [many] { $bot } · { $count } de personas pueden escribir al bot
   *[other] { $bot } · { $count } personas pueden escribir al bot
}

starting = El bot se está conectando
reconnecting = Se cortó la conexión con { $service }. Se está restableciendo.
service_unreachable = Ahora mismo no se puede acceder a { $service }. El bot se conectará solo en cuanto sea posible.
bot_vault_silent = La «{ -credential-vault }» no responde ahora mismo. El bot se conectará solo en cuanto responda.
connected_elsewhere = Otro programa usa el mismo token. En cuanto se cierre, el bot se conectará solo.
not_in_a_server = Aún no está en ningún servidor
approval_in_slack = Falta instalar el bot en Slack
message_content_off = Discord aún no permite que el bot lea mensajes. Activa «Message Content Intent» en la página del bot.
create_unknown = Puede que Slack ya haya creado la aplicación. Búscala en Slack y elimínala allí. Después quita este bot y conéctalo de nuevo.
token_refused = { $service } ya no acepta el token del bot. Quita el bot y conéctalo de nuevo.
token_missing = El token del bot ya no está en tu bóveda. Quita el bot y conéctalo de nuevo.
fonso_gone = El Fonso de este bot ya no está aquí.
app_deleted = La aplicación del bot se eliminó en Slack. Quita el bot y conéctalo de nuevo.
bot_stopped = El bot ya no está funcionando. Si no vuelve a funcionar por sí solo, quítalo y conéctalo de nuevo.
off_since_restore = Desactivado desde la restauración
came_back = El bot se restauró desde tu copia de seguridad y está desactivado. Antes de activarlo, asegúrate de que el equipo anterior ya no use este bot.

show_its_you = Confirma que eres tú
people_wait = { $count ->
    [one] { $count } persona espera tu permiso
    [many] { $count } de personas esperan tu permiso
   *[other] { $count } personas esperan tu permiso
}
answer_waits = Espera tu respuesta
bots_off = { $count ->
    [1] Su bot en { $service } está desactivado
    [many] { $count } de bots están desactivados
   *[other] { $count } bots están desactivados
}

who_can_write = Quién puede escribir a { $fonso } en { $service }
nobody_yet = Todavía nadie puede escribir a { $fonso } por allí.
only_you_ask = Ahora mismo solo tú puedes preguntar a { $fonso }, aunque aquí haya otras personas con permiso.
name_you = { $name }, tú
unnamed_you = Tú
unnamed_person = Alguien sin nombre visible
unnamed_person_within = alguien sin nombre visible
somebody_on = Alguien en { $service }
handle_and_name = { $handle } · { $name }
counts_as_yours = Para { $fonso }, lo que escribes allí es un encargo tuyo. Tu aprobación solo vale en Alfonso.
sees_its_you = { $fonso } ve que los mensajes son tuyos.
allowed_since = Con permiso desde el { DAY($at) }
allowed = Con permiso
allowed_all_since = Con permiso para todos tus Fonsos desde el { DAY($at) }
allowed_all = Con permiso para todos tus Fonsos
wrote_today = Escribió hoy a { $fonso } y espera tu permiso
wrote_yesterday = Escribió ayer a { $fonso } y espera tu permiso
wrote_on = Escribió a { $fonso } el { DAY($at) } y espera tu permiso
wrote = Escribió a { $fonso } y espera tu permiso
ignored = Se ignora
other_workspace = Del espacio de trabajo de otra empresa en Slack
name_is_free = Cualquiera puede ponerse este nombre.
ignored_people = { $count ->
    [one] Se ignora a { $count } persona
    [many] Se ignora a { $count } de personas
   *[other] Se ignora a { $count } personas
}
everybody_else = A los demás, { $fonso } les responde en inglés que solo pueden hacerle peticiones las personas a las que das permiso. Las solicitudes que requieren tu aprobación solo se responden en Alfonso, nunca en { $service }.

request_comes = La solicitud llega enseguida.
go_on_there = { $computer ->
    [unnamed] Continúa en Alfonso, en el equipo del Fonso.
   *[other] Continúa en Alfonso, en { $computer }.
}
choose_there = { $computer ->
    [unnamed] Elige los repositorios en Alfonso, en el equipo del Fonso.
   *[other] Elige los repositorios en Alfonso, en { $computer }.
}
refused_declined = { $repository }: No lo permitiste.
refused_other_fonso = { $repository }: Lo tiene otro Fonso.
refused_expired = { $repository }: Nadie respondió a tiempo a la solicitud.
refused_for_good = { $repository }: Ya no se puede permitir.
refused_now = { $repository }: Ahora mismo no se puede permitir.

connect_open = Conectar…
connect = Conectar
open_github = Abrir en GitHub
open_service = Abrir { $service }
open_botfather = Abrir BotFather
choose_server = Elegir un servidor
go_on_in_slack = Continuar en Slack
show_request = Mostrar la solicitud
go_on = Continuar…
choose_repositories = Elegir repositorios…
switch_on = Activar
this_is_me = Soy yo
not_me_open = No es mi cuenta…
not_me = No es mi cuenta
allow_for = Permitir para { $fonso }
allow_for_all = Permitir para todos mis Fonsos en { $service }
ignore = Ignorar
remove = Quitar
remove_open = Quitar…
remove_bot_open = Quitar este bot…
stop_open = Dejar de configurar…
stop = Dejar de configurar
give_open = Dárselo a otro Fonso…
give_to = Dárselo a { $other }
cancel = Cancelar
verify = Verifica que eres tú

connect_title = Conectar { $service }
make_telegram = Crea un bot en Telegram
make_telegram_how = Escribe allí «/newbot» a BotFather y ponle un nombre al bot. Te responderá con un token.
make_discord = Crea un bot en Discord
make_discord_how = Pulsa «New Application» y ponle un nombre. En «Bot», activa «Message Content Intent» y después pulsa «Reset Token».
make_slack = Crea la aplicación en Slack
make_slack_how = Allí ya está todo rellenado. Pulsa «Create» y después «Install to Workspace».
easier_on_a_computer = Esto es más fácil en un equipo.
paste_token = Pega el token
paste_token_how = Se guarda en tu bóveda. Ningún Fonso puede leerlo.
paste_tokens = Pega los tres tokens
paste_tokens_how = Se guardan en tu bóveda. Ningún Fonso puede leerlos.
user_token = Token de usuario
user_token_where = En «OAuth & Permissions», como «User OAuth Token». Empieza por xoxp-.
bot_token = Token del bot
bot_token_where = En «OAuth & Permissions», como «Bot User OAuth Token». Empieza por xoxb-.
app_token = Token de la aplicación
app_token_where = Este lo creas tú: en «Basic Information», ve a «App-Level Tokens», pulsa «Generate Token and Scopes» y añade «connections:write». Empieza por xapp-.
choose_server_how = { $fonso } responde allí cuando alguien menciona a su bot.
own_bot = Dale a { $fonso } su propio bot en el espacio de trabajo «{ $workspace }»
own_bot_unnamed = Dale a { $fonso } su propio bot en tu espacio de trabajo
show_me = Confirma que eres tú
show_me_telegram = Alfonso abre el chat con { $fonso } en Telegram. Pulsa «Start» allí. A partir de entonces, { $fonso } sabrá que los mensajes son tuyos.
show_me_code = Envía este código a { $fonso } por mensaje directo en { $service }.
code_until = El código caduca en { COUNTDOWN($until) }.
now_you = A partir de ahora, esta cuenta se reconocerá como tuya: { $who }
workspace_refused = Slack ya no acepta los tokens de tu espacio de trabajo. Pega otros nuevos.

remove_bot_title = ¿Quitar el bot de { $fonso } en { $service }?
remove_from_slack = El bot se elimina de Slack y se borra su token. Ya nadie podrá escribir a { $fonso } desde Slack.
remove_from_other = Se borra el token del bot en todos tus equipos. Ya nadie podrá escribir allí a { $fonso }. El bot en sí sigue en { $service } hasta que lo elimines allí.
remove_unclear = Ya nadie podrá escribir allí a { $fonso }. Si Slack ya ha creado la aplicación, seguirá allí hasta que la elimines.
remove_restored_slack = { $computer ->
    [here] El bot solo se quitará de este equipo. Si el equipo anterior todavía lo usa, el bot seguirá respondiendo desde allí.
    [unnamed] El bot solo se quitará del equipo del Fonso. Si el equipo anterior todavía lo usa, el bot seguirá respondiendo desde allí.
   *[other] El bot solo se quitará de { $computer }. Si el equipo anterior todavía lo usa, el bot seguirá respondiendo desde allí.
}
remove_restored_other = { $computer ->
    [here] El bot solo se quitará de este equipo. Si el equipo anterior todavía lo usa, el bot seguirá respondiendo desde allí. El token del bot se conserva en «Sesiones y claves de API».
    [unnamed] El bot solo se quitará del equipo del Fonso. Si el equipo anterior todavía lo usa, el bot seguirá respondiendo desde allí. El token del bot se conserva en «Sesiones y claves de API».
   *[other] El bot solo se quitará de { $computer }. Si el equipo anterior todavía lo usa, el bot seguirá respondiendo desde allí. El token del bot se conserva en «Sesiones y claves de API».
}
stop_title = ¿Dejar de configurar el bot de { $fonso } en { $service }?
stop_in_slack = El bot se elimina de Slack y se borra su token.
stop_in_other = Se borra el token del bot en todos tus equipos. El bot en sí sigue en { $service } hasta que lo elimines allí.
not_me_title = ¿Esta cuenta de { $service } no es tuya?
not_me_text = Ninguno de tus Fonsos en { $service } sabrá que los mensajes son tuyos hasta que vuelvas a confirmar qué cuenta te pertenece. Lo que un Fonso ya ha empezado sigue adelante.
allow_all_title = ¿Permitir para todos tus Fonsos en { $service }?
allow_all_text = { $who } podrá encargar tareas a todos tus Fonsos con bot en { $service }, incluidos los que tengan un bot allí más adelante.
remove_of_all_title = ¿Quitar a { $who } el permiso para escribir a { $fonso }?
remove_of_all_text = { $who } podrá seguir escribiendo a tus otros Fonsos que ya tienen un bot en { $service }, pero no a los que lo tengan allí más adelante.
give_title = ¿Dar a { $other } el bot de { $fonso } en { $service }?
give_text = Quienes solo tienen permiso para { $fonso } no podrán escribir a { $other } hasta que vuelvas a permitirlo.

not_sent = No ha llegado al equipo, así que no ha cambiado nada.
no_answer = No llegó ninguna respuesta. Así está todo ahora.
started_goes_on = Lo que un Fonso ya ha empezado sigue adelante.
erase_pending = Ya no puede escribir a { $fonso }. Lo que hay guardado sobre { $who } se eliminará lo antes posible.
erase_pending_all = Ya no puede escribir a tus Fonsos en { $service }. Lo que hay guardado sobre { $who } se eliminará lo antes posible.
bot_gone_token_left = El bot ya no está. Su token sigue en «Sesiones y claves de API».
token_stays = El token que no se aceptó sigue en «Sesiones y claves de API».
token_may_stay = Puede que el token que no se aceptó siga en «Sesiones y claves de API».

this_bot_goes = El bot { $bot } en { $service } también se quitará.
bot_of_goes = Esto también quita el bot de { $fonso } en { $service }.
a_bot_goes = Esto también quita un bot en { $service }.
bot_may_stop = Puede que un bot en { $service } use esta clave. Si es así, seguirá funcionando por ahora, pero dejará de hacerlo la próxima vez que se inicie.
no_new_bots = Los bots de tus Fonsos en Slack siguen funcionando. No podrás conectar otros nuevos hasta que vuelvas a guardar una clave.
bot_then = { $fonso } ya no podrá leer ni responder mensajes allí. Para volver a conectar un bot, abre «Vínculos de bots» en los detalles de { $fonso }.
this_bot_uses = { $bot } en { $service } usa esta clave.
bot_of_uses = El bot de { $fonso } en { $service } usa esta clave.
a_bot_uses = Un bot en { $service } usa esta clave.
off_bot_then = El bot está desactivado en tu equipo nuevo desde la restauración, pero puede que tu equipo anterior todavía lo use. Si eliminas la clave, el bot tampoco funcionará la próxima vez que se inicie allí.

only_paired = { $computer ->
    [unnamed] Esto solo se puede cambiar desde un dispositivo emparejado con ese equipo.
   *[other] Esto solo se puede cambiar desde un dispositivo emparejado con { $computer }.
}
not_verified = No se confirmó que eres tú. No se cambió nada.
bad_request = No ha funcionado y no se ha cambiado nada. Puede que Alfonso o CortexKit necesite una actualización.
gone = Ya no está ahí.
fonso_unknown = { $computer ->
    [unnamed] Este Fonso no está en ese equipo. No se ha cambiado nada.
   *[other] Este Fonso no está en { $computer }. No se ha cambiado nada.
}
connected_already = Ya está conectado o se está conectando ahora mismo.
new_token_refused = { $service } no aceptó este token. Cópialo de nuevo y pégalo.
new_tokens_refused = { $service } no aceptó estos tokens. Cópialos de nuevo y pégalos.
new_token_missing = El token ya no está en tu bóveda. Pégalo de nuevo.
new_tokens_missing = Los tokens ya no están en tu bóveda. Pégalos de nuevo.
press_vault_silent = La «{ -credential-vault }» no responde ahora mismo. Inténtalo de nuevo en un momento.
press_unreachable = Ahora mismo no se puede acceder a { $service }. Inténtalo de nuevo en un momento.
one_fonso_per_app = En Slack, cada Fonso tiene su propio bot, así que este no se puede dar a otro.
no_workspace = Tu espacio de trabajo aún no está conectado. Conéctalo primero.
bot_is_off = Este bot está desactivado. Actívalo primero.
person_changed = El nombre ha cambiado desde que lo miraste. Vuelve a mirarlo.
owner_is_for_all = Todos tus Fonsos en { $service } reconocen esta cuenta como tuya. Si no te pertenece, pulsa «No es mi cuenta…».
store_damaged = { $computer ->
    [unnamed] «{ -chat-bots }» no puede leer ni guardar sus datos en ese equipo. No se ha cambiado nada.
   *[other] «{ -chat-bots }» no puede leer ni guardar sus datos en { $computer }. No se ha cambiado nada.
}
did_not_work = No ha funcionado. Así está todo ahora.

stay_behind = { $computer ->
    [unnamed] { $count ->
        [one] El bot de { $fonso } en { $services } no se traslada. Después del traslado, conéctalo de nuevo en el otro equipo.
       *[other] Los bots de { $fonso } en { $services } no se trasladan. Después del traslado, conéctalos de nuevo en el otro equipo.
    }
   *[other] { $count ->
        [one] El bot de { $fonso } en { $services } no se traslada. Después del traslado, conéctalo de nuevo en { $computer }.
       *[other] Los bots de { $fonso } en { $services } no se trasladan. Después del traslado, conéctalos de nuevo en { $computer }.
    }
}
