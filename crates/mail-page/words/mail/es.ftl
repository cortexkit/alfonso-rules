a_computer = otro equipo
a_computer_first = Otro equipo
a_fonso = otro Fonso
a_fonso_first = Otro Fonso

mail = Correo
addresses = { $count ->
    [one] { $count } dirección
    [many] { $count } de direcciones
   *[other] { $count } direcciones
}
none_assigned = No hay direcciones asignadas
only_assigned = Solo las direcciones de la página «Correo»

told = { $fonso } recibe avisos sobre el correo nuevo que llega a estas direcciones y puede leerlo.
assign_address = Asignar una dirección…
assign_address_title = Asignar una dirección
reading = Leyendo las direcciones…
read_failed = No se pueden leer las direcciones en este momento.
try_again = Reintentar
not_checked_since = Sin comprobar desde { $at }
at_most_addresses = { $count ->
    [one] Como máximo, { $count } dirección.
    [many] Como máximo, { $count } de direcciones.
   *[other] Como máximo, { $count } direcciones.
}

rule_all = Todo el correo nuevo
rule_from = De { $from }
rule_subject = «{ $subject }» en el asunto
rule_both = De { $from }, «{ $subject }» en el asunto
last_checked = Última comprobación: { $at }
less_often = Alfonso comprueba el correo con menos frecuencia cuando esta bandeja de entrada recibe muchos mensajes.

unknown = Ahora no se puede comprobar esta dirección.
starting = Las comprobaciones todavía no han empezado.
mail_closed = Mail está cerrado en { $computer }. Ábrelo en ese equipo y deja que reciba el correo nuevo.
sign_in_again = Google pide que vuelvas a iniciar sesión en { $computer }.
mail_lost_account = Esta dirección ya no aparece en Mail en { $computer }. Revisa la cuenta en Mail.
gmail_gone = Gmail ya no está conectado.
limit_reached = Se alcanzó el límite diario de Google.
limit_reached_today = Se alcanzó el límite diario de Google. Alfonso volverá a comprobar el correo hoy a las { $time }.
limit_reached_tomorrow = Se alcanzó el límite diario de Google. Alfonso volverá a comprobar el correo mañana a las { $time }.
limit_reached_later = Se alcanzó el límite diario de Google. Próxima comprobación de Alfonso: { $at }.
cant_reach = Alfonso no puede conectar con { $computer } para comprobar el correo.
not_answering = { $computer } no responde. Alfonso comprueba esta dirección desde ese equipo.
missed = Es posible que a Alfonso se le haya pasado algún correo.
missed_between = Es posible que a Alfonso se le haya pasado algún correo en este periodo: { $from } – { $to }.
elsewhere_now_gmail = { $fonso } trabaja ahora en { $works }. Este correo solo está en el Gmail de { $computer }.
elsewhere_now_apple = { $fonso } trabaja ahora en { $works }. Este correo solo está en el Mail de { $computer }.
not_allowed = En { $computer }, macOS aún no permite leer el correo. Da permiso desde Alfonso en ese equipo.
not_allowed_here = macOS todavía no ha permitido leer el correo de este equipo.
denied_here = macOS no lo permite. En «Ajustes del Sistema» → «Privacidad y seguridad» → «Automatización», activa «Mail» en «{ -browser-and-computer-use }».
too_old = Actualiza CortexKit en { $computer } para que Alfonso pueda comprobar si hay correo nuevo para esta dirección.
clock_wrong = La hora de { $computer } es incorrecta. Corrígela para que Alfonso pueda comprobar este correo.

pending = Pendiente de confirmación.
pending_off = Pendiente. Enciende { $computers } para terminar.
pending_update = Pendiente. Actualiza CortexKit en { $computers } para terminar.
pending_confirmation = { $count ->
    [one] Pendiente. { $computers } lo confirmará en un momento.
   *[other] Pendiente. { $computers } lo confirmarán en un momento.
}

limit_unreachable = { $count ->
    [one] Alfonso no puede conectar con { $computers }. Hasta que ese equipo confirme el límite de acceso, { $fonso } aún podría leer allí buzones enteros.
   *[other] Alfonso no puede conectar con { $computers }. Hasta que esos equipos confirmen el límite de acceso, { $fonso } aún podría leer allí buzones enteros.
}
limit_update = { $count ->
    [one] CortexKit necesita una actualización en { $computers }. Hasta que ese equipo confirme el límite de acceso, { $fonso } aún podría leer allí buzones enteros.
   *[other] CortexKit necesita una actualización en { $computers }. Hasta que esos equipos confirmen el límite de acceso, { $fonso } aún podría leer allí buzones enteros.
}
limit_confirmation = { $count ->
    [one] { $computers } todavía no ha confirmado el límite de acceso. Hasta entonces, { $fonso } aún podría leer allí buzones enteros.
   *[other] { $computers } todavía no han confirmado el límite de acceso. Hasta entonces, { $fonso } aún podría leer allí buzones enteros.
}

sign_in = Iniciar sesión…
connect_gmail_again = Volver a conectar Gmail…
open_gmail = Abrir Gmail
checked = Ya lo he revisado
open_mail = Abrir Mail
turn_on = Activar…
open_system_settings = Abrir Ajustes del Sistema…

search = Buscar direcciones
no_match = No coincide ninguna dirección
reading_addresses = Leyendo las direcciones…
has_it = { $fonso } ya la tiene
gets_it_now = Los avisos de correo le llegan ahora a { $fonso }
use_gmail = Usa la de Gmail
use_home = Usa la de { $computer }
twice = Dos cuentas en Mail en { $computer }
elsewhere_gmail = { $fonso } trabaja en { $works }. Este correo solo está en el Gmail de { $computer }.
elsewhere_apple = { $fonso } trabaja en { $works }. Este correo solo está en el Mail de { $computer }.
pick_mail_closed = Mail está cerrado en { $computer }
pick_not_readable = No se puede leer esta dirección
pick_unreachable = No se puede conectar con { $computer }
pick_too_old = Actualiza CortexKit en { $computer }
pick_not_yet = Llegará con una versión posterior
pick_unknown = No se puede comprobar esta dirección
account_on = { $account } · { $computer }

pick_not_answering = { $count ->
    [one] { $computers } no responde, así que sus direcciones no aparecen en la lista.
   *[other] { $computers } no responden, así que sus direcciones no aparecen en la lista.
}
pick_closed_there = Mail está cerrado en { $computers }, así que las direcciones de allí no aparecen en la lista. Ábrelo allí.
pick_not_allowed_there = En { $computers }, macOS aún no permite leer el correo. Da permiso desde Alfonso allí.
pick_incomplete = Alfonso no pudo comprobar las direcciones de { $computers }.
twice_two = El Mail de { $computer } tiene dos cuentas llamadas «{ $name }» con esta dirección. Cambia el nombre de una de ellas en Mail y luego elígela aquí.
twice_many = { $count ->
    [one] El Mail de { $computer } tiene { $count } cuenta llamada «{ $name }» con esta dirección. Cambia el nombre de una de ellas en Mail y luego elígela aquí.
    [many] El Mail de { $computer } tiene { $count } de cuentas llamadas «{ $name }» con esta dirección. Cambia el nombre de una de ellas en Mail y luego elígela aquí.
   *[other] El Mail de { $computer } tiene { $count } cuentas llamadas «{ $name }» con esta dirección. Cambia el nombre de una de ellas en Mail y luego elígela aquí.
}
twice_other = El Mail de { $computer } tiene más de una cuenta con esta dirección. Cambia el nombre de una de ellas en Mail y luego elígela aquí.
home_unknown = Alfonso no sabe en qué equipo trabaja { $fonso }, así que ahora no se puede asignar ninguna dirección.
connect_account = Conectar una cuenta de correo…
add_there = Para Apple Mail, añade la cuenta en el Mail de { $computer }.

assign_to = Asignar a { $fonso }
receiving = Correo entrante
what_counts = ¿Qué mensajes cuentan?
from = De
subject = El asunto contiene
add_address = Añadir una dirección
add_rule = Añadir una regla
remove_rule = Quitar esta regla, { $field }
remove_address = Quitar { $address }
invalid_from = Escribe una sola dirección de correo, de 100 caracteres como máximo.
at_most_characters = { $count ->
    [one] Como máximo, { $count } carácter.
    [many] Como máximo, { $count } de caracteres.
   *[other] Como máximo, { $count } caracteres.
}
refused_from = «De» contiene una dirección que no se aceptó.

means_all = Cuando Alfonso encuentra correo nuevo para esta dirección, { $fonso } recibe un aviso y puede leerlo. Los archivos adjuntos no se incluyen.
means_subject = Cuando Alfonso encuentra correo nuevo para esta dirección con «{ $subject }» en el asunto, { $fonso } recibe un aviso y puede leerlo. Con esta regla, el Fonso no recibe avisos sobre el resto del correo de esta dirección ni puede leerlo. No se incluyen los archivos adjuntos.
means_from = Cuando Alfonso encuentra correo nuevo de { $from } para esta dirección, { $fonso } recibe un aviso y puede leerlo. Con esta regla, el Fonso no recibe avisos sobre el resto del correo de esta dirección ni puede leerlo. No se incluyen los archivos adjuntos.
means_both = Cuando Alfonso encuentra correo nuevo de { $from } para esta dirección con «{ $subject }» en el asunto, { $fonso } recibe un aviso y puede leerlo. Con esta regla, el Fonso no recibe avisos sobre el resto del correo de esta dirección ni puede leerlo. No se incluyen los archivos adjuntos.
only_while_open = Alfonso solo comprueba el correo mientras Mail está abierto en { $computer }, así que se le puede pasar algún mensaje.

moves_from = { $owner ->
    [unnamed] Ahora otro Fonso recibe avisos sobre este correo. Si reasignas la dirección, dejará de recibir esos avisos y de poder abrir los mensajes. Lo que ya está en sus chats se queda ahí.
   *[other] Ahora { $owner } recibe avisos sobre este correo. Si reasignas la dirección, dejará de recibir esos avisos y de poder abrir los mensajes. Lo que ya está en sus chats se queda ahí.
}
limits_gmail = Con las herramientas de Gmail, { $fonso } solo podrá acceder al correo asignado. El límite se aplica a todas las cuentas.
limits_apple = Con las herramientas de Apple Mail, { $fonso } solo podrá acceder al correo asignado. El límite se aplica a todas las cuentas.
limits_both = Con las herramientas de Gmail y Apple Mail, { $fonso } solo podrá acceder al correo asignado. El límite se aplica a todas las cuentas.
limits_not = No limita el navegador, los archivos, los comandos ni los servidores que hayas añadido tú. El correo que ya está en los chats de { $fonso } se queda ahí.
limit_starts_today = El límite empieza hoy a las { $time }.
limit_starts_tomorrow = El límite empieza mañana a las { $time }.
limit_starts_later = Inicio del límite: { $at }.
also_on = Esto también cambia el acceso en { $computers }.
wider = La regla más amplia vale para el correo que llegue después de guardar.

assign = Asignar
limit_and_assign = Limitar el acceso y asignar
move_to = Reasignar a { $fonso }
save = Guardar
scroll_to_assign = Bajar para asignar
scroll_to_move = Bajar para reasignar
scroll_to_save = Bajar para guardar
verify = Verifica que eres tú
unassign_ask = Quitar la asignación…

unassign_title = ¿Quitar la asignación de { $address }?
unassign_text = { $fonso } ya no recibirá avisos sobre el correo de esta dirección ni podrá abrirlo. Lo que ya está en sus chats se queda. Su acceso al buzón entero no se restablece automáticamente.
hears_later = { $computer } se enterará cuando vuelva a conectarse.
unassign = Quitar la asignación
cancel = Cancelar

changing = Esperando el cambio…
uncertain = Es posible que este cambio no se haya hecho. Alfonso lo está comprobando.
result_unknown = Alfonso no sabe si este cambio se hizo.
check_again = Volver a comprobar
taken = { $fonso } tiene ahora esta dirección.
changed = Algo cambió. Revísalo antes de volver a intentarlo.
review_ended = Ha tardado demasiado, así que no ha cambiado nada. Revísalo y vuelve a intentarlo.
not_verified = No se confirmó que eres tú. No se cambió nada.
refused_unreachable = Alfonso no puede conectar con { $computer }.
cant_reach_others = { $computer } no puede conectar ahora con tus otros equipos, así que no se cambió nada. Vuelve a intentarlo más tarde.
refused_too_old = Actualiza CortexKit en { $computer } para hacer este cambio. Si ya no tienes ese equipo, quítalo en «Equipos».
refused = No se pudo hacer el cambio.
address_changed = Esta dirección cambió mientras la editabas.
assignment_changed = Esta asignación cambió mientras la editabas.
assignment_ended = Esta asignación terminó mientras la editabas.

help_recipient = Esta dirección tiene que estar en «Para» o «Cc».
help_from = El dato que aparece en «De» viene del propio mensaje. No demuestra quién lo escribió.
help_subject = La regla «El asunto contiene» no tiene en cuenta el cuerpo del mensaje.
help_quotes = Un correo puede citar otros anteriores. { $fonso } también ve esas citas.
help_moved = Un correo que se mueve a la bandeja de entrada puede contar como nuevo. Uno que se saca de ella antes de que Alfonso lo compruebe puede pasarse por alto.
help_google = Google no da acceso a todos los correos.
help_tools = Estas reglas se aplican a las herramientas de correo de Alfonso, no al navegador, los archivos, los comandos ni los servidores que hayas añadido tú.
