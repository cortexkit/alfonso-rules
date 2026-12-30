certificate_expired = { $services ->
        [missing] El certificado de este servicio ha caducado o aún no es válido.
       *[other] No se puede conectar con { $services } porque un certificado ha caducado o aún no es válido.
    }
    .help = { $computer ->
        [here] Comprueba que la fecha y la hora de este equipo sean correctas.
        [unnamed] Comprueba que la fecha y la hora de ese equipo sean correctas.
       *[other] Comprueba que la fecha y la hora de { $computer } sean correctas.
    }
certificate_untrusted = { $services ->
        [missing] No hay conexión con este servicio porque el equipo no confía en su certificado.
       *[other] No se puede conectar con { $services } porque el equipo no confía en un certificado.
    }
    .help = { $computer ->
        [here] Si tu red o un antivirus inspecciona las conexiones, este equipo también tiene que confiar en su certificado.
        [unnamed] Si tu red o un antivirus inspecciona las conexiones, ese equipo también tiene que confiar en su certificado.
       *[other] Si tu red o un antivirus inspecciona las conexiones, { $computer } también tiene que confiar en su certificado.
    }
certificate_wrong_host = { $services ->
        [missing] Respondió otro servidor en lugar de este servicio.
       *[other] No se puede conectar con { $services } porque respondió otro servidor.
    }
    .help = Comprueba la dirección o pregúntale a quien administra tu red.
proxy_refused = { $services ->
        [missing] El proxy de tu red no deja pasar esta conexión.
       *[other] El proxy de tu red no deja pasar conexiones con { $services }.
    }
    .help = Pídele a quien administra tu red que lo permita.
proxy_sign_in = { $services ->
        [missing] El proxy de tu red pide iniciar sesión, así que no hay conexión.
       *[other] El proxy de tu red pide iniciar sesión, así que no se puede conectar con { $services }.
    }
    .help = Pídele a quien administra tu red que deje pasar a { -cortexkit } sin iniciar sesión.
proxy_unreachable = { $services ->
        [missing] El proxy de tu red no responde, así que no hay conexión.
       *[other] El proxy de tu red no responde, así que no se puede conectar con { $services }.
    }
    .help = { $computer ->
        [here] Comprueba su dirección en los ajustes de red de este equipo o pregúntale a quien administra tu red.
        [unnamed] Comprueba su dirección en los ajustes de red de ese equipo o pregúntale a quien administra tu red.
       *[other] Comprueba su dirección en los ajustes de red de { $computer } o pregúntale a quien administra tu red.
    }
sign_in_elsewhere = { $services ->
        [missing] Esta sesión se guarda en otro de tus equipos, con el que ahora no se puede conectar.
        [one] La sesión de { $services } se guarda en otro de tus equipos, con el que ahora no se puede conectar.
       *[other] Las sesiones de { $services } se guardan en otro de tus equipos, con el que ahora no se puede conectar.
    }
    .help = Podrás volver a conectarte cuando ese equipo esté encendido.

asks_each_time = { $tool ->
        [missing] Esta herramienta puede destruir algo, así que te pregunta cada vez.
       *[other] { $tool } puede destruir algo, así que te pregunta cada vez.
    }
busy = «{ -service-connections }» tiene demasiado que hacer en este momento.
    .help = Vuelve a intentarlo en un momento.
catching_up = { $computer ->
        [here] Este equipo aún está recibiendo los permisos de tus otros equipos.
        [unnamed] Ese equipo aún está recibiendo los permisos de tus otros equipos.
       *[other] { $computer } aún está recibiendo los permisos de tus otros equipos.
    }
    .help = Vuelve a intentarlo en unos minutos.
changed_meanwhile = Esto ha cambiado mientras tanto, así que no se ha hecho nada.
    .help = Vuelve a mirarlo y decide de nuevo.
check_not_completed = No se ha cambiado nada, porque no se terminó de verificar que eres tú.
connection_gone = Esta conexión ya no está disponible.
destination_unusable = { $kind ->
        [email] Esto no es una dirección de correo ni un dominio que se pueda usar aquí.
        [web_host] Esto no es la dirección de un sitio web que se pueda usar aquí.
       *[other] Esto no se puede usar aquí.
    }
device_unknown = { $computer ->
        [here] Este equipo aún no conoce tu dispositivo.
        [unnamed] Ese equipo aún no conoce tu dispositivo.
       *[other] { $computer } aún no conoce tu dispositivo.
    }
    .help = Vuelve a intentarlo en unos minutos. Los dos tienen que estar en línea.
email_allowed_on_card = Aquí no se puede permitir el envío de correos.
    .help = Permítelo en la tarjeta de aprobación de un correo o prohíbelo aquí.
fonso_gone = { $fonso ->
        [missing] Este Fonso ya no está disponible.
        [unnamed] Este Fonso ya no está disponible.
       *[other] { $fonso } ya no está disponible.
    }
fonsos_unavailable = «{ -fonsos-and-projects }» no responde, así que no se pueden mostrar tus Fonsos.
    .help = Vuelve a intentarlo en un momento.
forbidden_everywhere = { $target ->
        [missing] Has prohibido esto en todos tus equipos.
       *[other] Has prohibido { $target } en todos tus equipos.
    }
    .help = Quita antes esa prohibición.
forbidden_here = { $target ->
        [missing] Has prohibido esto.
       *[other] Has prohibido { $target }.
    }
    .help = Quita antes esa prohibición.
keys_not_allowed = «{ -service-connections }» no tiene permiso para ver tus claves de API en la bóveda.
    .help = Mira los permisos de «{ -service-connections }».
key_gone = La clave de API que elegiste ya no está disponible.
    .help = Elige otra o vuelve a guardarla.
keys_unavailable = La «{ -credential-vault }» no responde, así que no se pueden leer tus claves de API.
    .help = Vuelve a intentarlo en un momento.
local_program_changed = Los ajustes de este programa han cambiado desde que los miraste.
    .help = Vuelve a mirarlos antes de permitir el programa.
limited_to_assigned_mail = Este Fonso solo puede leer el correo que le asignaste.
local_program_gone = Este programa ya no está en los ajustes.
local_programs_failed = { $computer ->
        [here] Por un error de { -cortexkit }, no se pueden mostrar los programas que ofrecen herramientas en este equipo.
        [unnamed] Por un error de { -cortexkit }, no se pueden mostrar los programas que ofrecen herramientas en ese equipo.
       *[other] Por un error de { -cortexkit }, no se pueden mostrar los programas que ofrecen herramientas en { $computer }.
    }
    .help = Mira si hay una versión más reciente.
local_programs_unavailable = { $computer ->
        [here] { -cortexkit } no puede conectar con la parte que inicia los programas con herramientas en este equipo.
        [unnamed] { -cortexkit } no puede conectar con la parte que inicia los programas con herramientas en ese equipo.
       *[other] { -cortexkit } no puede conectar con la parte que inicia los programas con herramientas en { $computer }.
    }
    .help = Vuelve a intentarlo en un momento.
only_on_this_computer = { $computer ->
        [here] Esto solo funciona en la aplicación Alfonso de este mismo equipo.
        [unnamed] Esto solo funciona en la aplicación Alfonso de ese mismo equipo.
       *[other] Esto solo funciona en la aplicación Alfonso de { $computer }.
    }
permission_outdated = Lo que confirmaste ha cambiado, así que no se ha permitido nada.
    .help = Vuelve a abrirlo y confírmalo otra vez.
plugin_gone = { $plugin ->
        [missing] Este complemento ya no está instalado.
       *[other] El complemento { $plugin } ya no está instalado.
    }
public_mail_domain = Cualquiera puede tener una dirección en { $domain }, así que no se puede permitir todo el dominio.
    .help = Permite en su lugar direcciones concretas.
server_already_added = Ya habías añadido este servidor.
server_name_taken = Otro servidor que añadiste ya tiene este nombre.
    .help = Elige otro nombre.
shared_permissions_wait = Los permisos que has concedido para varios equipos no se aplican de momento en este equipo porque «{ -connected-devices }» no ha respondido desde el último inicio.
shared_permissions_full = No queda sitio para otro permiso que valga en todos tus equipos.
    .help = Revoca los que ya no necesites.
too_many_rules = Este servicio tiene más reglas de las que se pueden mostrar.
    .help = Quita las que ya no necesites.
tool_changed = Mientras tanto, el servicio ha cambiado { $tool }.
    .help = Vuelve a mirar la herramienta antes de permitirla.
tool_gone = El servicio ya no ofrece { $tool }.
tool_off = { $tool ->
        [missing] Esta herramienta está desactivada, así que no hay nada que permitir.
       *[other] La herramienta { $tool } está desactivada, así que no hay nada que permitir.
    }
    .help = Actívala primero.
tool_returns_secrets = { $tool } devuelve contraseñas o claves de API, así que no se puede permitir.

plugin_conflicts = { $other ->
        [missing] { $name ->
                [missing] Un nombre que usa este complemento ya está ocupado.
               *[other] Este complemento usa el nombre { $name }, que ya está ocupado.
            }
       *[other] { $name ->
                [missing] { $other } ya usa el mismo nombre para una herramienta.
               *[other] { $other } ya usa el nombre { $name }.
            }
    }
    .help = { $other ->
        [missing] Solo el editor del complemento puede cambiar el nombre.
       *[other] Quita primero { $other }.
    }
plugin_damaged = Los archivos de este complemento no son los que firmó su editor, así que no se instala.
    .help = Vuelve a intentarlo más tarde.
plugin_invalid = Este complemento tiene un error que solo su editor puede corregir.
plugin_review_slow = La revisión de este complemento tardó demasiado.
    .help = Vuelve a intentarlo.
plugin_unreadable = No se pudieron leer los archivos de este complemento.
    .help = Vuelve a intentarlo en un momento.
sign_in_only_cortexkit = Por ahora, solo los complementos de { -cortexkit } pueden usar este tipo de sesión.
too_many_fonsos = Tienes más Fonsos de los que caben en una sola pregunta.
    .help = Jubila los Fonsos que ya no necesites.
too_many_plugins = Son demasiados complementos a la vez.
    .help = Elige menos.

answer_not_passed_on = { $computer ->
        [here] Tus otros equipos no pueden ver qué permisos valen en este equipo, porque «{ -connected-devices }» lleva más de una hora sin transmitirlo.
        [unnamed] Tus otros equipos no pueden ver qué permisos valen en ese equipo, porque «{ -connected-devices }» lleva más de una hora sin transmitirlo.
       *[other] Tus otros equipos no pueden ver qué permisos valen en { $computer }, porque «{ -connected-devices }» lleva más de una hora sin transmitirlo.
    }
    .help = Comprueba que «{ -connected-devices }» esté en marcha.
bot_app_inactive = El bot de GitHub { $bot } aún no se puede usar, porque su sesión no está activa.
    .help = Si se eliminó su aplicación en GitHub, dale un bot nuevo al Fonso.
bot_has_several_apps = { $fonso ->
        [unnamed] El bot de GitHub { $bot } aún no se puede usar: su Fonso tiene varios bots nuevos, pero un Fonso solo puede tener uno.
       *[other] El bot de GitHub { $bot } aún no se puede usar: { $fonso } tiene varios bots nuevos, pero un Fonso solo puede tener uno.
    }
    .help = Elimina los que no quieras.
bot_has_several_owners = El bot de GitHub de { $fonso } tiene permisos para repositorios de varios propietarios ({ $owners }), así que no cambia nada en él.
    .help = Revoca los que ya no sean correctos. Hasta entonces, el bot conserva los permisos que tiene.
bot_home_unknown = { $computer ->
        [here] Al menos un bot de GitHub no puede escribir desde este equipo, porque { -cortexkit } no sabe en qué equipo está su Fonso. Tiempo transcurrido: { $for }.
        [unnamed] Al menos un bot de GitHub no puede escribir desde ese equipo, porque { -cortexkit } no sabe en qué equipo está su Fonso. Tiempo transcurrido: { $for }.
       *[other] Al menos un bot de GitHub no puede escribir desde { $computer }, porque { -cortexkit } no sabe en qué equipo está su Fonso. Tiempo transcurrido: { $for }.
    }
    .help = Suele resolverse por sí solo. Si no, reinicia { -cortexkit }.
bot_identity_taken = { $computer ->
        [here] El bot de GitHub { $bot } no se puede usar, porque en este equipo ya hay un bot con la misma identidad.
        [unnamed] El bot de GitHub { $bot } no se puede usar, porque en ese equipo ya hay un bot con la misma identidad.
       *[other] El bot de GitHub { $bot } no se puede usar, porque en { $computer } ya hay un bot con la misma identidad.
    }
    .help = Elimina el que no quieras.
bot_is_second = { $fonso ->
        [unnamed] El bot de GitHub { $bot } no se puede usar: su Fonso ya tiene { $other }, y un Fonso solo puede tener uno.
       *[other] El bot de GitHub { $bot } no se puede usar: { $fonso } ya tiene { $other }, y un Fonso solo puede tener uno.
    }
    .help = Elimina el que no quieras.
bot_permissions_waiting = { $computer ->
        [here] Los permisos nuevos para los bots de GitHub aún no valen en este equipo.
        [unnamed] Los permisos nuevos para los bots de GitHub aún no valen en ese equipo.
       *[other] Los permisos nuevos para los bots de GitHub aún no valen en { $computer }.
    }
    .help = Si sigue así, deja que { -cortexkit } se revise a sí mismo. Lo que permitiste antes sigue valiendo.
bus_unreachable = «{ -service-connections }» lleva { $for } sin poder conectar con el «{ -message-bus }». Los avisos llegarán más tarde a tus Fonsos.
    .help = Si sigue así, deja que { -cortexkit } se revise a sí mismo.
denial_not_passed_on = Es posible que algo que has prohibido aún no esté prohibido en tus otros equipos, porque «{ -connected-devices }» no lo ha transmitido.
    .help = Comprueba que «{ -connected-devices }» esté en marcha. Mientras no lo haya transmitido, prohíbelo directamente en los otros equipos.
fault_recovered = «{ -service-connections }» tuvo un error y ya lo ha corregido automáticamente.
github_app_sign_in = No llegan avisos de GitHub, porque la aplicación de GitHub de { -cortexkit } ya no está conectada.
    .help = Vuelve a conectar GitHub.
github_key_sign_in = { $repositories ->
        [missing] GitHub ya no acepta la clave de API guardada, así que los Fonsos no pueden leer el registro de una compilación fallida.
       *[other] GitHub ya no acepta la clave de API guardada, así que ya no llegan avisos de { $repositories }.
    }
    .help = Guarda una clave nueva.
hub_unreachable = { $computer ->
        [here] Los avisos de GitHub llevan { $for } sin poder llegar a este equipo. Llegarán más tarde.
        [unnamed] Los avisos de GitHub llevan { $for } sin poder llegar a ese equipo. Llegarán más tarde.
       *[other] Los avisos de GitHub llevan { $for } sin poder llegar a { $computer }. Llegarán más tarde.
    }
    .help = Si sigue así, deja que { -cortexkit } se revise a sí mismo.
newer_version_for_denial = { $computer ->
        [here] Algo que has prohibido en otro equipo no se puede leer en este, así que aquí no está prohibido.
        [unnamed] Algo que has prohibido no se puede leer en ese equipo, así que allí no está prohibido.
       *[other] Algo que has prohibido en otro equipo no se puede leer en { $computer }, así que allí no está prohibido.
    }
    .help = Actualiza «{ -service-connections }».
newer_version_for_device = { $computer ->
        [here] Uno de tus dispositivos o equipos no se puede comprobar en este equipo.
        [unnamed] Uno de tus dispositivos o equipos no se puede comprobar en ese equipo.
       *[other] Uno de tus dispositivos o equipos no se puede comprobar en { $computer }.
    }
    .help = { $computer ->
        [here] Actualiza «{ -service-connections }». Hasta entonces, los permisos nuevos que confirmes con el dispositivo afectado no valen aquí. Los anteriores siguen valiendo.
        [unnamed] Actualiza «{ -service-connections }». Hasta entonces, los permisos nuevos que confirmes con el dispositivo afectado no valen allí. Los anteriores siguen valiendo.
       *[other] Actualiza «{ -service-connections }». Hasta entonces, los permisos nuevos que confirmes con el dispositivo afectado no valen allí. Los anteriores siguen valiendo.
    }
not_watching = Ninguno de tus equipos vigila GitHub, así que no llegan avisos de allí.
    .help = Si sigue así más de un minuto, elige el equipo que debe vigilar GitHub y ejecuta el comando en ese mismo equipo.
notices_failing = En este momento no se pueden pasar los avisos a tus Fonsos. Se volverá a intentar automáticamente.
notices_skipped = { $count ->
        [one] No se pudo pasar un aviso y se omitió.
        [many] No se pudieron pasar { $count } de avisos y se omitieron.
       *[other] No se pudieron pasar { $count } avisos y se omitieron.
    }
notices_stopped = Los avisos ya no se pasan a tus Fonsos.
    .help = Reinicia «{ -service-connections }».
reading_fails = { $subject ->
        [builds] No se pueden leer en GitHub las compilaciones de { $repositories }, así que no hay avisos sobre ellas.
        [issues] No se pueden leer en GitHub los issues de { $repositories }, así que no hay avisos sobre ellos.
        [pull_requests] No se pueden leer en GitHub los pull requests de { $repositories }, así que no hay avisos sobre ellos.
        [releases] No se pueden leer en GitHub las versiones publicadas de { $repositories }, así que no hay avisos sobre ellas.
       *[other] No se puede leer en GitHub algo de { $repositories }, así que no hay avisos sobre ello.
    }
    .help = Se vuelve a intentar cada hora. Si sigue así, es posible que a la clave de API guardada le falte un permiso en GitHub.
relay_not_for_account = Tu cuenta no recibe avisos de GitHub a través de { -cortexkit }.
    .help = Vuelve a conectar GitHub.
relay_replaced = Otro de tus equipos se encarga ahora de los avisos de GitHub.
relay_sign_in = { -cortexkit } ya no acepta la sesión para los avisos de GitHub.
    .help = Vuelve a conectar GitHub.
relay_silent = En este momento, los avisos de GitHub no llegan enseguida. En lugar de eso, se consultan cada pocos minutos.
relay_unreachable = En este momento no pueden llegar avisos de GitHub.
    .help = Se volverá a intentar automáticamente. Los avisos esperan hasta 7 días. Después se pierden.
removal_not_passed_on = Es posible que un permiso que revocaste aún valga en tus otros equipos, porque «{ -connected-devices }» lleva más de una hora sin transmitirlo.
    .help = Comprueba que «{ -connected-devices }» esté en marcha. Mientras no lo haya transmitido, revoca el permiso directamente en los otros equipos.
repositories_unknown = { $repositories ->
        [one] No se puede vigilar { $repositories }, porque se quitó la conexión «GitHub Actions».
       *[other] No se pueden vigilar { $repositories }, porque se quitó la conexión «GitHub Actions».
    }
    .help = Quita la clave de API de GitHub guardada y vuelve a guardarla.
repositories_unreadable = La clave de API de GitHub guardada no puede leer { $repositories }, así que no llegan avisos de allí.
    .help = Dale acceso a la clave en GitHub o guarda otra.
service_changed_tools = { $affects ->
        [notices] { $service } ha cambiado algo que «{ -service-connections }» necesita, así que no llegan algunos de sus avisos.
        [code_search] { $service } ha cambiado algo que «{ -service-connections }» necesita, así que la búsqueda en código público no funciona.
       *[other] { $service } ha cambiado algo que «{ -service-connections }» necesita, así que la búsqueda web con ese servicio no funciona.
    }
    .help = Actualiza «{ -service-connections }».
service_lost_tools = { $affects ->
        [notices] En este momento, { $service } no ofrece algo que «{ -service-connections }» necesita, así que no llegan algunos de sus avisos.
        [code_search] En este momento, { $service } no ofrece algo que «{ -service-connections }» necesita, así que la búsqueda en código público no funciona.
       *[other] En este momento, { $service } no ofrece algo que «{ -service-connections }» necesita, así que la búsqueda web con ese servicio no funciona.
    }
sign_in_broken = { $services ->
        [one] La sesión o la clave de API de { $services } ya no funciona.
       *[other] Las sesiones o las claves de API de { $services } ya no funcionan.
    }
    .help = Vuelve a iniciar sesión o a guardar la clave.
starting = «{ -service-connections }» se está iniciando.
vault_too_old = Los bots de GitHub no funcionan, porque la «{ -credential-vault }» es demasiado antigua para la versión en uso de «{ -service-connections }».
    .help = Actualiza la «{ -credential-vault }».
watched_elsewhere = { $watcher ->
        [missing] Otro de tus equipos vigila GitHub.
        [unnamed] Otro de tus equipos vigila GitHub.
       *[other] { $watcher } vigila GitHub para todos tus equipos.
    }
watching_not_allowed = Aún no se vigila GitHub, porque «{ -fonsos-and-projects }» no lo ha permitido.
    .help = Suele tardar menos de un minuto.
watching_stalled = Hace { $for } que no se consultan GitHub ni otros servicios.
    .help = Si sigue así, deja que { -cortexkit } se revise a sí mismo.
watching_stopped = Ya no se vigilan GitHub ni otros servicios.
    .help = Reinicia «{ -service-connections }».
watching_through_app = { $watched ->
        [missing] GitHub se vigila a través de la aplicación de { -cortexkit }.
       *[other] { $repositories ->
                [missing] GitHub se vigila a través de la aplicación de { -cortexkit }.
               *[other] Repositorios que se vigilan a través de la aplicación de GitHub de { -cortexkit }: { $watched } de { $repositories }.
            }
    }

add_local_servers = { $servers ->
        [one] { $computer ->
                [here] { $servers } se ejecutaba en tu equipo anterior, pero aún no puede iniciarse en este equipo.
                [unnamed] { $servers } se ejecutaba en tu equipo anterior, pero aún no puede iniciarse en ese equipo.
               *[other] { $servers } se ejecutaba en tu equipo anterior, pero aún no puede iniciarse en { $computer }.
            }
       *[other] { $computer ->
                [here] { $servers } se ejecutaban en tu equipo anterior, pero aún no pueden iniciarse en este equipo.
                [unnamed] { $servers } se ejecutaban en tu equipo anterior, pero aún no pueden iniciarse en ese equipo.
               *[other] { $servers } se ejecutaban en tu equipo anterior, pero aún no pueden iniciarse en { $computer }.
            }
    }
    .help = { $servers ->
        [one] Vuelve a añadirlo con el mismo nombre como servidor MCP.
       *[other] Vuelve a añadirlos con los mismos nombres como servidores MCP.
    }

catalog_unreadable = «{ -service-connections }» no puede iniciarse porque no se pueden leer los archivos con sus servicios.
    .help = Deja que { -cortexkit } vuelva a poner esos archivos en su sitio.
list_damaged = «{ -service-connections }» no puede iniciarse porque su lista de permisos revocados está dañada ({ $files }).
    .help = { $files ->
        [one] Saca el archivo dañado de { $folder } y vuelve a iniciar «{ -service-connections }». Si restauraste una base de datos más antigua, revisa tus permisos justo después: es posible que algunos que revocaste vuelvan a valer.
       *[other] Saca los archivos dañados de { $folder } y vuelve a iniciar «{ -service-connections }». Si restauraste una base de datos más antigua, revisa tus permisos justo después: es posible que algunos que revocaste vuelvan a valer.
    }

damaged_backup = Un archivo de esta copia de seguridad está dañado, así que «{ -service-connections }» no ha restaurado nada.
    .help = Aquí no ha cambiado nada. Elige otra copia de seguridad.
tool_on_plugin = { $tool } en { $plugin }
allow_tool_once = ¿Permitir que { $tool } se ejecute una vez en { $plugin } con la información que se muestra?
allow_tool_once_cut = ¿Permitir que { $tool } se ejecute una vez en { $plugin }? Aquí no se muestra todo lo que se enviará, porque es demasiado largo.
secret_is_hidden = También se enviará algo que parece una contraseña o una clave de API, aunque aquí esté oculto.
reads_only = La herramienta solo lee datos de { $plugin } y no modifica nada.
changes_data = La herramienta modifica datos en { $plugin }.
can_delete_data = La herramienta puede eliminar o sobrescribir datos en { $plugin }. Eso no siempre se puede deshacer.
may_change_data = { $plugin } no indica si la herramienta modifica datos.
service_asks_too = { $plugin } te pide confirmación antes de responder.
action = Acción
use_plugin_for = Usar «{ $plugin }» para { $tool }
effect = Efecto
effect_reads = Solo lee
effect_changes = Modifica datos
effect_deletes = Puede eliminar datos
effect_unknown = Desconocido
allow_once = Permitir una vez
do_not_allow = No permitir
always_allow_this = { $where ->
        [missing] Permitir siempre que { $fonso } use esta herramienta
       *[this_computer] Permitir siempre que { $fonso } use esta herramienta en este equipo
    }
always_allow_this_fonso = { $where ->
        [missing] Permitir siempre que este Fonso use esta herramienta
       *[this_computer] Permitir siempre que este Fonso use esta herramienta en este equipo
    }
always_allow_this_fonsos_emails = { $where ->
        [missing] Permitir siempre que este Fonso envíe correos a { $address }
       *[this_computer] Permitir siempre que este Fonso envíe correos a { $address } en este equipo
    }
will_send = Se enviará
what_it_sends = Qué se envía
tool_in_plugin = { $tool } en { $plugin }
preview_is_cut = Aquí no se muestra todo, solo el principio: { $shown } de { $total }. Se envía todo.
unseen_characters = Los caracteres que no se ven se muestran como códigos, por ejemplo \u202e.
sends_nothing = (no se envía nada)

send_email_with = Enviar un correo con { $plugin }
send_this_email_with = ¿Enviar este correo con { $plugin }?
send = Enviar
do_not_send = No enviar
always_allow_emails = { $where ->
        [missing] Permitir siempre que { $fonso } envíe correos a { $address }
       *[this_computer] Permitir siempre que { $fonso } envíe correos a { $address } en este equipo
    }
signature = Firma
none_added = No se ha añadido ninguna
email = Correo

needs_more_access = { $plugin } necesita más acceso
needs_permission_at = { $plugin } necesita un permiso en { $service }
needs_another_permission = { $plugin } necesita otro permiso
wants_to_use_tool = { $fonso } quiere usar «{ $tool }» en { $plugin }.
a_fonso_wants_tool = Un Fonso quiere usar «{ $tool }» en { $plugin }.
a_fonso_wants_plugin = Un Fonso quiere usar { $plugin }.
sign_in_lacks_it = La sesión aún no lo permite.
your_sign_in_lacks_it = Tu sesión de { $service } aún no lo permite.
signed_in_without = Has iniciado sesión en { $service }, pero allí aún falta marcar esto: { $missing }.
signed_in_without_permissions = { $how ->
        [tick] Has iniciado sesión en { $service }, pero allí aún falta marcar esto: { WORDS($permissions, -plexus-permission) }.
       *[allow] Has iniciado sesión en { $service }, pero allí aún falta permitir esto: { WORDS($permissions, -plexus-permission) }.
    }
you_decide_there = Lo decides tú en la propia página de { $service }, y solo allí se añade un permiso.
missing = Lo que falta
missing_permissions = { WORDS($permissions, -plexus-permission) }
and_more = y { $count } más
counts_for = Vale para
every_fonso_with = Todos los Fonsos que pueden usar { $plugin }
on_that_page = En esa página
tick_each_box = Marca la casilla de cada permiso; es posible que { $service } no lo haga por ti
choose_allow = Confírmalo allí
tick_the_missing = { $count ->
        [1] Marca el permiso que falta; es posible que { $service } no lo haga por ti
        [many] Marca los { $count } de permisos que faltan; es posible que { $service } no lo haga por ti
       *[other] Marca los { $count } permisos que faltan; es posible que { $service } no lo haga por ti
    }
tick_again = Marca «{ $missing }» y vuelve a marcar lo que ya habías permitido. Es posible que la página no lo recuerde.
tick_all_again = Marca lo que falta y vuelve a marcar lo que ya habías permitido. Es posible que la página no lo recuerde.
also_waiting = También en espera
waiting_fonsos = { $fonsos }
waiting_count = { $count ->
        [one] { $count } Fonso
        [many] { $count } de Fonsos
       *[other] { $count } Fonsos
    }
add_permission = Añadir permiso…
add_access = Añadir acceso…
not_now = Ahora no
do_not_ask_again = No volver a preguntar
after_do_not_ask = «No volver a preguntar» vale para todos los Fonsos. Las herramientas que necesitan esto desaparecen entonces de sus listas hasta que vuelvas a activar las preguntas en la página del complemento.

calls_service = Se conecta con { $host }
sign_in_with = { $how ->
       *[oauth] Inicias sesión en la página del propio servicio
        [api_key] Necesita una clave de API tuya
        [none] No necesita que inicies sesión
    }
server_tools_ask_first = Sus herramientas se muestran cuando te conectas. Cada una te pregunta antes, salvo que el servicio indique que solo lee.
server_tools_with_exceptions = Sus herramientas se muestran cuando te conectas. Las que modifican datos te preguntan antes. Si el servicio indica que no eliminan ni sobrescriben nada, estas no preguntan: { $tools }.
sign_in_access = Permisos de la sesión: { WORDS($permissions, -plexus-permission) }
sign_in_access_names = Permisos de la sesión: { $names }
already_installed = { $plugin }: el complemento ya está instalado y no se modifica.
no_service_connection = No añade ninguna conexión con un servicio.
skill_has_scripts = La habilidad «{ $skill }» incluye archivos de script. No se ejecutan por sí solos, pero un Fonso puede ejecutarlos.
skills_have_scripts = { $skills ->
        [one] Esta habilidad incluye archivos de script: { $skills }. No se ejecutan por sí solos, pero un Fonso puede ejecutarlos.
       *[other] Estas habilidades incluyen archivos de script: { $skills }. No se ejecutan por sí solos, pero un Fonso puede ejecutarlos.
    }
which_fonsos_may_use = ¿Qué Fonsos pueden usar { $plugins }?
which_fonsos_after_update = ¿Qué Fonsos pueden usar { $plugins } después de esta actualización? Los que no elijas pierden el acceso.
more_fonsos_may_use = ¿Dar acceso a { $plugin } a más Fonsos?
keep_their_access = Los Fonsos que ya tienen acceso lo conservan.

# --- Rows on the page of the permissions

row_can_use_plugin = Puede usar { $plugin }.
row_tool = { $plugin }: { $tool }
row_all_tools = { $plugin }: Todas las herramientas
row_may_use_tool = { $who } puede, sin preguntarte, usar «{ $tool }» en { $plugin }
row_may_use_tool_for = { $place ->
        [subdomains] { $who } puede, sin preguntarte, usar «{ $tool }» en { $plugin } con destino a { $address } o a uno de sus subdominios
        [everyone_at] { $who } puede, sin preguntarte, usar «{ $tool }» en { $plugin } con destino a cualquier dirección de correo de { $address }
       *[exact] { $who } puede, sin preguntarte, usar «{ $tool }» en { $plugin } con destino a { $address }
    }
row_may_use_all = { $who } puede, sin preguntarte, usar todas las herramientas de { $plugin }
row_may_use_all_for = { $place ->
        [subdomains] { $who } puede, sin preguntarte, usar todas las herramientas de { $plugin } con destino a { $address } o a uno de sus subdominios
        [everyone_at] { $who } puede, sin preguntarte, usar todas las herramientas de { $plugin } con destino a cualquier dirección de correo de { $address }
       *[exact] { $who } puede, sin preguntarte, usar todas las herramientas de { $plugin } con destino a { $address }
    }
row_may_do = { $address ->
        [missing] { $who } puede, sin preguntarte, hacer esto: «{ $what }»
       *[other] { $place ->
                [missing] { $who } puede, sin preguntarte, hacer esto: «{ $what }»
                [subdomains] { $who } puede, sin preguntarte, hacer esto con destino a { $address } y a cualquiera de sus subdominios: «{ $what }»
                [everyone_at] { $who } puede, sin preguntarte, hacer esto con destino a cualquier dirección de correo de { $address }: «{ $what }»
               *[exact] { $who } puede, sin preguntarte, hacer esto con destino a { $address }: «{ $what }»
            }
    }
row_may_not_use_tool = { $who } no puede usar «{ $tool }» en { $plugin }
row_may_not_use_tool_for = { $place ->
        [subdomains] { $who } no puede usar «{ $tool }» en { $plugin } con destino a { $address } ni a ninguno de sus subdominios
        [everyone_at] { $who } no puede usar «{ $tool }» en { $plugin } con destino a ninguna dirección de correo de { $address }
       *[exact] { $who } no puede usar «{ $tool }» en { $plugin } con destino a { $address }
    }
row_may_not_use_all = { $who } no puede usar ninguna herramienta de { $plugin }
row_may_not_use_all_for = { $place ->
        [subdomains] { $who } no puede usar ninguna herramienta de { $plugin } con destino a { $address } ni a ninguno de sus subdominios
        [everyone_at] { $who } no puede usar ninguna herramienta de { $plugin } con destino a ninguna dirección de correo de { $address }
       *[exact] { $who } no puede usar ninguna herramienta de { $plugin } con destino a { $address }
    }
row_may_not_do = { $address ->
        [missing] { $who } no puede hacer esto: «{ $what }»
       *[other] { $place ->
                [missing] { $who } no puede hacer esto: «{ $what }»
                [subdomains] { $who } no puede hacer esto con destino a { $address } ni a ninguno de sus subdominios: «{ $what }»
                [everyone_at] { $who } no puede hacer esto con destino a ninguna dirección de correo de { $address }: «{ $what }»
               *[exact] { $who } no puede hacer esto con destino a { $address }: «{ $what }»
            }
    }
row_may_use_tool_any = Cualquier Fonso puede, sin preguntarte, usar «{ $tool }» en { $plugin }
row_may_use_tool_for_any = { $place ->
        [subdomains] Cualquier Fonso puede, sin preguntarte, usar «{ $tool }» en { $plugin } con destino a { $address } o a uno de sus subdominios
        [everyone_at] Cualquier Fonso puede, sin preguntarte, usar «{ $tool }» en { $plugin } con destino a cualquier dirección de correo de { $address }
       *[exact] Cualquier Fonso puede, sin preguntarte, usar «{ $tool }» en { $plugin } con destino a { $address }
    }
row_may_use_all_any = Cualquier Fonso puede, sin preguntarte, usar todas las herramientas de { $plugin }
row_may_use_all_for_any = { $place ->
        [subdomains] Cualquier Fonso puede, sin preguntarte, usar todas las herramientas de { $plugin } con destino a { $address } o a uno de sus subdominios
        [everyone_at] Cualquier Fonso puede, sin preguntarte, usar todas las herramientas de { $plugin } con destino a cualquier dirección de correo de { $address }
       *[exact] Cualquier Fonso puede, sin preguntarte, usar todas las herramientas de { $plugin } con destino a { $address }
    }
row_may_do_any = { $address ->
        [missing] Cualquier Fonso puede, sin preguntarte, hacer esto: «{ $what }»
       *[other] { $place ->
                [missing] Cualquier Fonso puede, sin preguntarte, hacer esto: «{ $what }»
                [subdomains] Cualquier Fonso puede, sin preguntarte, hacer esto con destino a { $address } y a cualquiera de sus subdominios: «{ $what }»
                [everyone_at] Cualquier Fonso puede, sin preguntarte, hacer esto con destino a cualquier dirección de correo de { $address }: «{ $what }»
               *[exact] Cualquier Fonso puede, sin preguntarte, hacer esto con destino a { $address }: «{ $what }»
            }
    }
row_may_not_use_tool_any = Ningún Fonso puede usar «{ $tool }» en { $plugin }
row_may_not_use_tool_for_any = { $place ->
        [subdomains] Ningún Fonso puede usar «{ $tool }» en { $plugin } con destino a { $address } ni a ninguno de sus subdominios
        [everyone_at] Ningún Fonso puede usar «{ $tool }» en { $plugin } con destino a ninguna dirección de correo de { $address }
       *[exact] Ningún Fonso puede usar «{ $tool }» en { $plugin } con destino a { $address }
    }
row_may_not_use_all_any = Ningún Fonso puede usar ninguna herramienta de { $plugin }
row_may_not_use_all_for_any = { $place ->
        [subdomains] Ningún Fonso puede usar ninguna herramienta de { $plugin } con destino a { $address } ni a ninguno de sus subdominios
        [everyone_at] Ningún Fonso puede usar ninguna herramienta de { $plugin } con destino a ninguna dirección de correo de { $address }
       *[exact] Ningún Fonso puede usar ninguna herramienta de { $plugin } con destino a { $address }
    }
row_may_not_do_any = { $address ->
        [missing] Ningún Fonso puede hacer esto: «{ $what }»
       *[other] { $place ->
                [missing] Ningún Fonso puede hacer esto: «{ $what }»
                [subdomains] Ningún Fonso puede hacer esto con destino a { $address } ni a ninguno de sus subdominios: «{ $what }»
                [everyone_at] Ningún Fonso puede hacer esto con destino a ninguna dirección de correo de { $address }: «{ $what }»
               *[exact] Ningún Fonso puede hacer esto con destino a { $address }: «{ $what }»
            }
    }
row_may_use_tool_no_fonso = Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, usar «{ $tool }» en { $plugin }
row_may_use_tool_for_no_fonso = { $place ->
        [subdomains] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, usar «{ $tool }» en { $plugin } con destino a { $address } o a uno de sus subdominios
        [everyone_at] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, usar «{ $tool }» en { $plugin } con destino a cualquier dirección de correo de { $address }
       *[exact] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, usar «{ $tool }» en { $plugin } con destino a { $address }
    }
row_may_use_all_no_fonso = Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, usar todas las herramientas de { $plugin }
row_may_use_all_for_no_fonso = { $place ->
        [subdomains] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, usar todas las herramientas de { $plugin } con destino a { $address } o a uno de sus subdominios
        [everyone_at] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, usar todas las herramientas de { $plugin } con destino a cualquier dirección de correo de { $address }
       *[exact] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, usar todas las herramientas de { $plugin } con destino a { $address }
    }
row_may_do_no_fonso = { $address ->
        [missing] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, hacer esto: «{ $what }»
       *[other] { $place ->
                [missing] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, hacer esto: «{ $what }»
                [subdomains] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, hacer esto con destino a { $address } y a cualquiera de sus subdominios: «{ $what }»
                [everyone_at] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, hacer esto con destino a cualquier dirección de correo de { $address }: «{ $what }»
               *[exact] Las llamadas a herramientas hechas sin un Fonso pueden, sin preguntarte, hacer esto con destino a { $address }: «{ $what }»
            }
    }
row_may_not_use_tool_no_fonso = Las llamadas a herramientas hechas sin un Fonso no pueden usar «{ $tool }» en { $plugin }
row_may_not_use_tool_for_no_fonso = { $place ->
        [subdomains] Las llamadas a herramientas hechas sin un Fonso no pueden usar «{ $tool }» en { $plugin } con destino a { $address } ni a ninguno de sus subdominios
        [everyone_at] Las llamadas a herramientas hechas sin un Fonso no pueden usar «{ $tool }» en { $plugin } con destino a ninguna dirección de correo de { $address }
       *[exact] Las llamadas a herramientas hechas sin un Fonso no pueden usar «{ $tool }» en { $plugin } con destino a { $address }
    }
row_may_not_use_all_no_fonso = Las llamadas a herramientas hechas sin un Fonso no pueden usar ninguna herramienta de { $plugin }
row_may_not_use_all_for_no_fonso = { $place ->
        [subdomains] Las llamadas a herramientas hechas sin un Fonso no pueden usar ninguna herramienta de { $plugin } con destino a { $address } ni a ninguno de sus subdominios
        [everyone_at] Las llamadas a herramientas hechas sin un Fonso no pueden usar ninguna herramienta de { $plugin } con destino a ninguna dirección de correo de { $address }
       *[exact] Las llamadas a herramientas hechas sin un Fonso no pueden usar ninguna herramienta de { $plugin } con destino a { $address }
    }
row_may_not_do_no_fonso = { $address ->
        [missing] Las llamadas a herramientas hechas sin un Fonso no pueden hacer esto: «{ $what }»
       *[other] { $place ->
                [missing] Las llamadas a herramientas hechas sin un Fonso no pueden hacer esto: «{ $what }»
                [subdomains] Las llamadas a herramientas hechas sin un Fonso no pueden hacer esto con destino a { $address } ni a ninguno de sus subdominios: «{ $what }»
                [everyone_at] Las llamadas a herramientas hechas sin un Fonso no pueden hacer esto con destino a ninguna dirección de correo de { $address }: «{ $what }»
               *[exact] Las llamadas a herramientas hechas sin un Fonso no pueden hacer esto con destino a { $address }: «{ $what }»
            }
    }
row_may_email = { $place ->
        [exact] { $address ->
                [missing] { $who } puede, sin preguntarte, enviar correos desde { $from } a una dirección que no se indica aquí
               *[other] { $who } puede, sin preguntarte, enviar correos desde { $from } a { $address }
            }
        [everyone_at] { $address ->
                [missing] { $who } puede, sin preguntarte, enviar correos desde { $from } a cualquier dirección de un dominio que no se indica aquí
               *[other] { $who } puede, sin preguntarte, enviar correos desde { $from } a cualquier dirección de { $address }
            }
       *[anyone] { $who } puede, sin preguntarte, enviar correos desde { $from } a cualquier persona
    }
row_may_not_email = { $place ->
        [exact] { $address ->
                [missing] { $who } no puede enviar correos desde { $from } a una dirección que no se indica aquí
               *[other] { $who } no puede enviar correos desde { $from } a { $address }
            }
        [everyone_at] { $address ->
                [missing] { $who } no puede enviar correos desde { $from } a nadie de un dominio que no se indica aquí
               *[other] { $who } no puede enviar correos desde { $from } a nadie de { $address }
            }
       *[anyone] { $who } no puede enviar correos desde { $from } a nadie
    }
row_connections = Conexiones «{ $label }»
row_label_use = { $actions ->
        [one] { $connections ->
                [one] Puede usar { $actions } acción en { $connections } conexión.
                [many] Puede usar { $actions } acción en { $connections } de conexiones.
               *[other] Puede usar { $actions } acción en { $connections } conexiones.
            }
        [many] { $connections ->
                [one] Puede usar { $actions } de acciones en { $connections } conexión.
                [many] Puede usar { $actions } de acciones en { $connections } de conexiones.
               *[other] Puede usar { $actions } de acciones en { $connections } conexiones.
            }
       *[other] { $connections ->
                [one] Puede usar { $actions } acciones en { $connections } conexión.
                [many] Puede usar { $actions } acciones en { $connections } de conexiones.
               *[other] Puede usar { $actions } acciones en { $connections } conexiones.
            }
    }
row_label_check = { $connections ->
        [one] Puede comprobar si hay cambios en { $connections } conexión.
        [many] Puede comprobar si hay cambios en { $connections } de conexiones.
       *[other] Puede comprobar si hay cambios en { $connections } conexiones.
    }
row_label_events = { $connections ->
        [one] Puede leer lo que ha pasado en { $connections } conexión.
        [many] Puede leer lo que ha pasado en { $connections } de conexiones.
       *[other] Puede leer lo que ha pasado en { $connections } conexiones.
    }
row_web_search = Búsqueda web
row_code_search = Búsqueda de código en GitHub
row_can_search_web = Puede buscar en la web.
row_can_search_code = Puede buscar en el código público de GitHub.
row_paired_search_web = Puede buscar en la web
row_paired_search_code = Puede buscar en código público
row_paired_read = Puede leer datos de { $plugin }
row_paired_change = Puede hacer cambios en { $plugin }
row_paired_never_search_web = Nunca puede buscar en la web
row_paired_never_search_code = Nunca puede buscar en código público
row_paired_never_read = Nunca puede leer datos de { $plugin }
row_paired_never_change = Nunca puede hacer cambios en { $plugin }
row_bot_speak_heading = Escribir como { $bot }
row_bot_speak = { $bot } puede comentar, revisar, editar, cerrar y reabrir issues y pull requests, y reaccionar a ellos. Ahora mismo no tiene ningún repositorio.
row_bot_speak_on_heading = Escribir como { $bot } en { $repositories }
row_bot_speak_on = { $bot } puede comentar, revisar, editar, cerrar y reabrir issues y pull requests de { $repositories }, y reaccionar a ellos.
row_bot_issues_heading = Crear issues como { $bot }
row_bot_issues = { $bot } puede abrir issues nuevos. Ahora mismo no tiene ningún repositorio.
row_bot_issues_on = { $bot } puede abrir issues nuevos en { $repositories }.
row_bot_pull_requests_heading = Crear pull requests como { $bot }
row_bot_pull_requests = { $bot } puede abrir pull requests nuevos. Ahora mismo no tiene ningún repositorio.
row_bot_pull_requests_on = { $bot } puede abrir pull requests nuevos en { $repositories }.
row_bot_default = Puede leer issues y comentarios, y añadir reacciones, como { $bot }
row_catching_up = { $computer ->
        [here] Todavía no vale: este equipo aún está recibiendo los permisos de tus otros equipos. Hasta que termine, se te pregunta.
        [unnamed] Todavía no vale: ese equipo aún está recibiendo los permisos de tus otros equipos. Hasta que termine, se te pregunta.
       *[other] Todavía no vale: { $computer } aún está recibiendo los permisos de tus otros equipos. Hasta que termine, se te pregunta.
    }
fonso_not_made_here = { $computer ->
        [here] Un Fonso que ahora vive en este equipo perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
        [unnamed] Un Fonso que ahora vive en ese equipo perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
       *[other] Un Fonso que ahora vive en { $computer } perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
    }
    .help = Restaura la copia de seguridad en otro equipo, o traslada primero este Fonso a otro equipo.
mail_limits_unknown = «{ -service-connections }» acaba de iniciarse y aún no sabe qué correo puede usar este Fonso.
    .help = Vuelve a intentarlo en un momento.

ask_let_use_plugin = permitir que { $fonso } use { $plugin }
    .alone = ¿Permitir que { $fonso } use { $plugin }?
ask_stop_plugin = impedir que { $fonso } siga usando { $plugin }
    .alone = ¿Impedir que { $fonso } siga usando { $plugin }?
ask_let_use_tool = permitir que { $fonso } use la herramienta «{ $tool }» de { $plugin } sin preguntarte
    .alone = ¿Permitir que { $fonso } use la herramienta «{ $tool }» de { $plugin } sin preguntarte?
ask_let_email = permitir que { $fonso } envíe correos a { $address } con { $plugin } sin preguntarte
    .alone = ¿Permitir que { $fonso } envíe correos a { $address } con { $plugin } sin preguntarte?
ask_let_all_use_tool = permitir que cualquier Fonso que use { $plugin } ejecute «{ $tool }» sin preguntarte
    .alone = ¿Permitir que cualquier Fonso que use { $plugin } ejecute «{ $tool }» sin preguntarte?
ask_let_all_read = permitir a todo Fonso que use { $plugin } leer con el complemento sin preguntarte. El Fonso aún te pregunta antes de modificar
    .alone = ¿Permitir a todo Fonso que use { $plugin } leer con el complemento sin preguntarte? El Fonso aún te pregunta antes de modificar.
ask_unblock_tool = dejar de bloquear «{ $tool }» en { $plugin }. La herramienta te preguntará antes, salvo si elegiste «Permitir siempre»
    .alone = ¿Dejar de bloquear «{ $tool }» en { $plugin }? La herramienta te preguntará antes, salvo si elegiste «Permitir siempre».
ask_add_server = añadir el servidor MCP «{ $plugin }» ({ $place }). Ningún Fonso puede usarlo todavía
    .alone = ¿Añadir el servidor MCP «{ $plugin }» ({ $place })? Ningún Fonso puede usarlo todavía.
ask_add_server_for = añadir el servidor MCP «{ $plugin }» ({ $place }) para { $fonsos }
    .alone = ¿Añadir el servidor MCP «{ $plugin }» ({ $place }) para { $fonsos }?
ask_let_use_program = permitir que { $fonsos ->
        [one] { $fonsos } use
       *[other] { $fonsos } usen
    } el programa local «{ $plugin }» ({ $command })
    .alone = ¿Permitir que { $fonsos ->
        [one] { $fonsos } use
       *[other] { $fonsos } usen
    } el programa local «{ $plugin }» ({ $command })?
ask_accept_program = aceptar el programa local modificado «{ $plugin }» ({ $command })
    .alone = ¿Aceptar el programa local modificado «{ $plugin }» ({ $command })?
ask_accept_program_for = aceptar el programa local modificado «{ $plugin }» ({ $command }) para { $fonsos }
    .alone = ¿Aceptar el programa local modificado «{ $plugin }» ({ $command }) para { $fonsos }?
ask_accept_program_and_tools = aceptar el programa local modificado «{ $plugin }» ({ $command }) y aprobar { $count ->
        [one] { $count } herramienta
        [many] { $count } de herramientas
       *[other] { $count } herramientas
    }
    .alone = ¿Aceptar el programa local modificado «{ $plugin }» ({ $command }) y aprobar { $count ->
        [one] { $count } herramienta
        [many] { $count } de herramientas
       *[other] { $count } herramientas
    }?
ask_approve_tools = aprobar { $tools ->
        [one] la herramienta «{ $tools }»
       *[other] las herramientas { $tools }
    } de «{ $plugin }»
    .alone = ¿Aprobar { $tools ->
        [one] la herramienta «{ $tools }»
       *[other] las herramientas { $tools }
    } de «{ $plugin }»?
ask_turn_on_tool = volver a activar la herramienta «{ $tool }» de { $plugin }
    .alone = ¿Volver a activar la herramienta «{ $tool }» de { $plugin }?
ask_mark_read = marcar «{ $tool }» de { $plugin } como de solo lectura. La herramienta no te preguntará antes
    .alone = ¿Marcar «{ $tool }» de { $plugin } como de solo lectura? La herramienta no te preguntará antes.
ask_turn_on_and_mark_read = volver a activar la herramienta «{ $tool }» de { $plugin } y marcarla como de solo lectura
    .alone = ¿Volver a activar la herramienta «{ $tool }» de { $plugin } y marcarla como de solo lectura?
ask_remove_server = quitar el servidor MCP «{ $plugin }» y todos sus permisos
    .alone = ¿Quitar el servidor MCP «{ $plugin }» y todos sus permisos?
ask_take_back_tool = revocar el permiso de { $fonso } para usar la herramienta «{ $tool }» de { $plugin } sin preguntarte
    .alone = ¿Revocar el permiso de { $fonso } para usar la herramienta «{ $tool }» de { $plugin } sin preguntarte?
ask_take_back_email = revocar el permiso de { $fonso } para enviar correos a { $address } sin preguntarte
    .alone = ¿Revocar el permiso de { $fonso } para enviar correos a { $address } sin preguntarte?
ask_lift_deny = volver a permitir que { $fonso } use la herramienta «{ $tool }» de { $plugin }. Lo habías prohibido
    .alone = ¿Volver a permitir que { $fonso } use la herramienta «{ $tool }» de { $plugin }? Lo habías prohibido.
ask_lift_deny_email = volver a permitir que { $fonso } envíe correos a { $address }. Lo habías prohibido
    .alone = ¿Volver a permitir que { $fonso } envíe correos a { $address }? Lo habías prohibido.
ask_remove_unreadable = quitar un permiso que «{ -service-connections }» no pudo leer
    .alone = ¿Quitar un permiso que «{ -service-connections }» no pudo leer?
