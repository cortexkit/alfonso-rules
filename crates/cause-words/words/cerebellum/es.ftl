removal_refused = { $computer ->
        [here] Un permiso que revocaste sigue valiendo en este equipo, porque no se pudo guardar la revocación.
        [unnamed] Un permiso que revocaste sigue valiendo en ese equipo, porque no se pudo guardar la revocación.
       *[other] Un permiso que revocaste sigue valiendo en { $computer }, porque no se pudo guardar la revocación.
    }
    .help = { $computer ->
        [here] Desactiva «{ -browser-and-computer-use }» por ahora para que nada pueda usar el permiso. Después, pide ayuda en cortexkit.io/support.
        [unnamed] Desactiva «{ -browser-and-computer-use }» en ese equipo por ahora para que nada pueda usar el permiso. Después, pide ayuda en cortexkit.io/support.
       *[other] Desactiva «{ -browser-and-computer-use }» en { $computer } por ahora para que nada pueda usar el permiso. Después, pide ayuda en cortexkit.io/support.
    }
shared_change_not_saved = { $computer ->
        [here] No se pudo guardar un cambio en los permisos que comparten tus equipos, así que en este equipo aún valen los anteriores.
        [unnamed] No se pudo guardar un cambio en los permisos que comparten tus equipos, así que en ese equipo aún valen los anteriores.
       *[other] No se pudo guardar un cambio en los permisos que comparten tus equipos, así que en { $computer } aún valen los anteriores.
    }
    .help = { $computer ->
        [here] Comprueba que el disco de este equipo no esté lleno.
        [unnamed] Comprueba que el disco de ese equipo no esté lleno.
       *[other] Comprueba que el disco de { $computer } no esté lleno.
    }
removal_unfinished = { $computer ->
        [here] Es posible que un permiso que revocaste aún valga en este equipo, porque la revocación no ha terminado. Mientras tanto, lo que permitiste en tarjetas de aprobación tiene que esperar.
        [unnamed] Es posible que un permiso que revocaste aún valga en ese equipo, porque la revocación no ha terminado. Mientras tanto, lo que permitiste en tarjetas de aprobación tiene que esperar.
       *[other] Es posible que un permiso que revocaste aún valga en { $computer }, porque la revocación no ha terminado. Mientras tanto, lo que permitiste en tarjetas de aprobación tiene que esperar.
    }
    .help = { $computer ->
        [here] Desactiva «{ -browser-and-computer-use }» hasta que se complete la revocación. Si esto dura más de unos minutos, reinicia «{ -connected-devices }».
        [unnamed] Desactiva «{ -browser-and-computer-use }» en ese equipo hasta que se complete la revocación. Si esto dura más de unos minutos, reinicia «{ -connected-devices }».
       *[other] Desactiva «{ -browser-and-computer-use }» en { $computer } hasta que se complete la revocación. Si esto dura más de unos minutos, reinicia «{ -connected-devices }».
    }
deny_unread = { $computer ->
        [here] Algo que has prohibido en varios equipos no está prohibido en este equipo, porque la versión en uso de «{ -browser-and-computer-use }» no puede leer la prohibición.
        [unnamed] Algo que has prohibido en varios equipos no está prohibido en ese equipo, porque la versión en uso de «{ -browser-and-computer-use }» no puede leer la prohibición.
       *[other] Algo que has prohibido en varios equipos no está prohibido en { $computer }, porque la versión en uso de «{ -browser-and-computer-use }» no puede leer la prohibición.
    }
    .help = { $computer ->
        [here] Actualiza «{ -browser-and-computer-use }». Hasta entonces, desactívalo si ningún Fonso debe hacer eso.
        [unnamed] Actualiza «{ -browser-and-computer-use }». Hasta entonces, desactívalo allí si ningún Fonso debe hacer eso.
       *[other] Actualiza «{ -browser-and-computer-use }». Hasta entonces, desactívalo en { $computer } si ningún Fonso debe hacer eso.
    }
deny_of_another_group = { $computer ->
        [here] Algo que has prohibido en varios equipos ya no está prohibido en este equipo, porque este ya no pertenece a ese grupo de equipos.
        [unnamed] Algo que has prohibido en varios equipos ya no está prohibido en ese equipo, porque ese equipo ya no pertenece al grupo.
       *[other] Algo que has prohibido en varios equipos ya no está prohibido en { $computer }, porque { $computer } ya no pertenece a ese grupo de equipos.
    }
    .help = { $computer ->
        [here] Si todavía quieres prohibirlo, desactiva en este equipo la capacidad de tus Fonsos de escribir y enviar correos con Apple Mail.
        [unnamed] Si todavía quieres prohibirlo, desactiva en ese equipo la capacidad de tus Fonsos de escribir y enviar correos con Apple Mail.
       *[other] Si todavía quieres prohibirlo, desactiva en { $computer } la capacidad de tus Fonsos de escribir y enviar correos con Apple Mail.
    }
deny_without_effect = { $computer ->
        [here] La prohibición que configuraste en varios equipos no se aplica en este equipo o se aplica solo en parte.
        [unnamed] La prohibición que configuraste en varios equipos no se aplica en ese equipo o se aplica solo en parte.
       *[other] La prohibición que configuraste en varios equipos no se aplica en { $computer } o se aplica solo en parte.
    }
    .help = { $computer ->
        [here] En varios equipos a la vez solo puedes prohibir el envío de correos con Apple Mail, y solo para todas las cuentas de correo juntas. Para lo demás, en este equipo revoca el permiso o desactiva la capacidad.
        [unnamed] En varios equipos a la vez solo puedes prohibir el envío de correos con Apple Mail, y solo para todas las cuentas de correo juntas. Para lo demás, en ese equipo revoca el permiso o desactiva la capacidad.
       *[other] En varios equipos a la vez solo puedes prohibir el envío de correos con Apple Mail, y solo para todas las cuentas de correo juntas. Para lo demás, en { $computer } revoca el permiso o desactiva la capacidad.
    }
permissions_were_open = { $computer ->
        [here] Otras cuentas de este equipo podían modificar tus permisos guardados. Ahora ya no pueden.
        [unnamed] Otras cuentas de ese equipo podían modificar tus permisos guardados. Ahora ya no pueden.
       *[other] Otras cuentas de { $computer } podían modificar tus permisos guardados. Ahora ya no pueden.
    }
    .help = Revisa tus permisos, porque es posible que otra cuenta los haya modificado.
signer_unread = { $computer ->
        [here] Si permites, prohíbes o revocas algo con uno de tus teléfonos o equipos, es posible que tu decisión aún no se aplique en este equipo, porque la versión en uso de «{ -browser-and-computer-use }» no puede comprobarla.
        [unnamed] Si permites, prohíbes o revocas algo con uno de tus teléfonos o equipos, es posible que tu decisión aún no se aplique en ese equipo, porque la versión en uso de «{ -browser-and-computer-use }» no puede comprobarla.
       *[other] Si permites, prohíbes o revocas algo con uno de tus teléfonos o equipos, es posible que tu decisión aún no se aplique en { $computer }, porque la versión en uso de «{ -browser-and-computer-use }» no puede comprobarla.
    }
    .help = { $computer ->
        [here] Actualiza «{ -browser-and-computer-use }». Hasta entonces, permítelo o revócalo directamente en este equipo.
        [unnamed] Actualiza «{ -browser-and-computer-use }». Hasta entonces, permítelo o revócalo directamente en ese equipo.
       *[other] Actualiza «{ -browser-and-computer-use }». Hasta entonces, permítelo o revócalo directamente en { $computer }.
    }
connected_devices_silent = { $computer ->
        [here] «{ -connected-devices }» no responde, así que este equipo no se entera de lo que permites, prohíbes o revocas en tus otros dispositivos.
        [unnamed] «{ -connected-devices }» no responde, así que ese equipo no se entera de lo que permites, prohíbes o revocas en tus otros dispositivos.
       *[other] «{ -connected-devices }» no responde, así que { $computer } no se entera de lo que permites, prohíbes o revocas en tus otros dispositivos.
    }
    .help = { $computer ->
        [here] Mientras tanto, permite o revoca directamente en este equipo. Si sigue así, reinicia «{ -connected-devices }».
        [unnamed] Mientras tanto, permite o revoca directamente en ese equipo. Si sigue así, reinicia «{ -connected-devices }».
       *[other] Mientras tanto, permite o revoca directamente en { $computer }. Si sigue así, reinicia «{ -connected-devices }».
    }
permission_dated_ahead = { $computer ->
        [here] Una de tus decisiones de permitir, prohibir o revocar algo aún no vale en este equipo, porque tiene una fecha futura.
        [unnamed] Una de tus decisiones de permitir, prohibir o revocar algo aún no vale en ese equipo, porque tiene una fecha futura.
       *[other] Una de tus decisiones de permitir, prohibir o revocar algo aún no vale en { $computer }, porque tiene una fecha futura.
    }
    .help = Comprueba que los relojes de tus equipos y teléfonos vayan bien.
message_service_unreachable = «{ -browser-and-computer-use }» no recibe nada de las otras partes de { -cortexkit } en este momento, así que un permiso que revoques puede seguir valiendo un tiempo.
    .help = { $computer ->
        [here] Si sigue así, reinicia este equipo.
        [unnamed] Si sigue así, reinicia ese equipo.
       *[other] Si sigue así, reinicia { $computer }.
    }
permission_files_unsafe = { $computer ->
        [here] Tus permisos guardados no valen en este momento, porque otras cuentas de este equipo podrían modificarlos.
        [unnamed] Tus permisos guardados no valen en este momento, porque otras cuentas de ese equipo podrían modificarlos.
       *[other] Tus permisos guardados no valen en este momento, porque otras cuentas de { $computer } podrían modificarlos.
    }
    .help = Deja que { -cortexkit } se revise a sí mismo. Te dirá qué hacer.
permissions_unreadable = No se pueden leer tus permisos guardados, así que tus Fonsos vuelven a preguntar por lo que ya habías permitido.
    .help = Deja que { -cortexkit } se revise a sí mismo. Te dirá qué hacer.
removal_newer = { $computer ->
        [here] Lo que permitiste en tarjetas de aprobación no vale en este equipo, porque la versión en uso de «{ -browser-and-computer-use }» no puede leer una de tus revocaciones.
        [unnamed] Lo que permitiste en tarjetas de aprobación no vale en ese equipo, porque la versión en uso de «{ -browser-and-computer-use }» no puede leer una de tus revocaciones.
       *[other] Lo que permitiste en tarjetas de aprobación no vale en { $computer }, porque la versión en uso de «{ -browser-and-computer-use }» no puede leer una de tus revocaciones.
    }
    .help = Actualiza «{ -browser-and-computer-use }».
removal_not_saved = Lo que permitiste en tarjetas de aprobación no vale por ahora, porque no se pudo guardar una de tus revocaciones.
    .help = { $computer ->
        [here] Comprueba que el disco de este equipo no esté lleno.
        [unnamed] Comprueba que el disco de ese equipo no esté lleno.
       *[other] Comprueba que el disco de { $computer } no esté lleno.
    }
removals_unreachable = Lo que permitiste en tarjetas de aprobación no vale por ahora, porque «{ -browser-and-computer-use }» no puede averiguar qué has revocado.
    .help = { $computer ->
        [here] Si sigue así, reinicia este equipo.
        [unnamed] Si sigue así, reinicia ese equipo.
       *[other] Si sigue así, reinicia { $computer }.
    }
removals_still_checked = Lo que permitiste en tarjetas de aprobación no vale por ahora, porque «{ -browser-and-computer-use }» todavía está comprobando qué has revocado.
    .help = { $computer ->
        [here] Si sigue así, reinicia este equipo.
        [unnamed] Si sigue así, reinicia ese equipo.
       *[other] Si sigue así, reinicia { $computer }.
    }
permission_change_interrupted = Se interrumpió un cambio en tus permisos, así que por ahora no puedes permitir ni revocar nada para sitios web y aplicaciones.
    .help = Reinicia «{ -browser-and-computer-use }» para completar el cambio. Si eso no ayuda, pide ayuda en cortexkit.io/support.
shared_permissions_unreadable = { $computer ->
        [here] No se pueden leer los permisos que comparten tus equipos, así que en este equipo no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
        [unnamed] No se pueden leer los permisos que comparten tus equipos, así que en ese equipo no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
       *[other] No se pueden leer los permisos que comparten tus equipos, así que en { $computer } no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
    }
    .help = Reinicia «{ -browser-and-computer-use }». Si eso no ayuda, pide ayuda en cortexkit.io/support.
shared_permissions_newer = { $computer ->
        [here] Una versión más reciente de «{ -browser-and-computer-use }» guardó los permisos que comparten tus equipos, así que en este equipo no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
        [unnamed] Una versión más reciente de «{ -browser-and-computer-use }» guardó los permisos que comparten tus equipos, así que en ese equipo no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
       *[other] Una versión más reciente de «{ -browser-and-computer-use }» guardó los permisos que comparten tus equipos, así que en { $computer } no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
    }
    .help = Actualiza «{ -browser-and-computer-use }».
shared_permissions_not_opened = { $computer ->
        [here] No se pudieron guardar los permisos que comparten tus equipos, así que en este equipo no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
        [unnamed] No se pudieron guardar los permisos que comparten tus equipos, así que en ese equipo no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
       *[other] No se pudieron guardar los permisos que comparten tus equipos, así que en { $computer } no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
    }
    .help = { $computer ->
        [here] Comprueba que el disco de este equipo no esté lleno. Se volverán a intentar guardar los permisos automáticamente.
        [unnamed] Comprueba que el disco de ese equipo no esté lleno. Se volverán a intentar guardar los permisos automáticamente.
       *[other] Comprueba que el disco de { $computer } no esté lleno. Se volverán a intentar guardar los permisos automáticamente.
    }
shared_permissions_missing = { $computer ->
        [here] En este equipo faltan los permisos que comparten tus equipos, así que aquí no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
        [unnamed] En ese equipo faltan los permisos que comparten tus equipos, así que allí no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
       *[other] En { $computer } faltan los permisos que comparten tus equipos, así que allí no vale ninguno. Si es un Mac, tus Fonsos tampoco pueden enviar correos desde él. Lo que has prohibido sigue prohibido.
    }
    .help = Si esto dura más de unos minutos, reinicia «{ -connected-devices }».
shared_permissions_paused = { $computer ->
        [here] Los permisos que comparten tus equipos no valen en este equipo hasta que reciba todas tus revocaciones, así que tus Fonsos vuelven a preguntar.
        [unnamed] Los permisos que comparten tus equipos no valen en ese equipo hasta que reciba todas tus revocaciones, así que tus Fonsos vuelven a preguntar.
       *[other] Los permisos que comparten tus equipos no valen en { $computer } hasta que reciba todas tus revocaciones, así que tus Fonsos vuelven a preguntar.
    }
    .help = { $computer ->
        [here] Si sigue así, comprueba que este equipo esté conectado.
        [unnamed] Si sigue así, comprueba que ese equipo esté conectado.
       *[other] Si sigue así, comprueba que { $computer } esté conectado.
    }
email_still_handed_over = Lo que permitiste en tarjetas de aprobación no vale por ahora, porque Apple Mail sigue ocupado con un correo.
    .help = { $computer ->
        [here] Si esto dura más de unos minutos, cierra Mail en este equipo y vuelve a abrirlo.
        [unnamed] Si esto dura más de unos minutos, cierra Mail en ese equipo y vuelve a abrirlo.
       *[other] Si esto dura más de unos minutos, cierra Mail en { $computer } y vuelve a abrirlo.
    }
deleted_fonso_browser_left = { $computer ->
        [here] Aún no se ha podido quitar el navegador de un Fonso eliminado, así que es posible que sus sesiones sigan en este equipo.
        [unnamed] Aún no se ha podido quitar el navegador de un Fonso eliminado, así que es posible que sus sesiones sigan en ese equipo.
       *[other] Aún no se ha podido quitar el navegador de un Fonso eliminado, así que es posible que sus sesiones sigan en { $computer }.
    }
    .help = { $computer ->
        [here] Reinicia este equipo. Después se volverá a intentar quitar el navegador.
        [unnamed] Reinicia ese equipo. Después se volverá a intentar quitar el navegador.
       *[other] Reinicia { $computer }. Después se volverá a intentar quitar el navegador.
    }
mail_text_left_no_permission = Es posible que el texto de un correo siga en Mail, y Alfonso no tiene permiso para quitarlo.
    .help = { $computer ->
        [here] Elimina la firma «Alfonso temporary text» de Mail en este equipo.
        [unnamed] Elimina la firma «Alfonso temporary text» de Mail en ese equipo.
       *[other] Elimina la firma «Alfonso temporary text» de Mail en { $computer }.
    }
mail_text_left = Es posible que el texto de un correo siga en Mail, como la firma «Alfonso temporary text».
    .help = { $computer ->
        [here] Abre Mail en este equipo y Alfonso quitará la firma.
        [unnamed] Abre Mail en ese equipo y Alfonso quitará la firma.
       *[other] Abre Mail en { $computer } y Alfonso quitará la firma.
    }
service_too_old = { -cortexkit } es demasiado antiguo para «{ -browser-and-computer-use }», así que algunas cosas no funcionan.
    .help = Actualiza { -cortexkit }.
settings_refused = «{ -browser-and-computer-use }» no puede usar sus ajustes, así que rechaza todo lo que piden tus Fonsos.
    .help = Mira cuál es el problema.
settings_missing = «{ -browser-and-computer-use }» aún no ha recibido sus ajustes. Hasta entonces, rechaza todo lo que piden tus Fonsos.
    .help = Si sigue así, mira por qué faltan.
still_starting = «{ -browser-and-computer-use }» está tardando mucho en iniciarse. Hasta entonces, rechaza todo lo que piden tus Fonsos.
    .help = Si sigue así, mira si está esperando sus ajustes.
moves_unreadable = «{ -browser-and-computer-use }» rechaza todo lo que piden tus Fonsos, porque no puede leer qué Fonsos se trasladaron a otro equipo.
    .help = Si sigue así, pide ayuda en cortexkit.io/support.
activity_not_saved = No se puede guardar el registro de lo que hacen tus Fonsos en navegadores y aplicaciones. Aun así, pueden seguir trabajando.
    .help = { $computer ->
        [here] Comprueba que el disco de este equipo no esté lleno.
        [unnamed] Comprueba que el disco de ese equipo no esté lleno.
       *[other] Comprueba que el disco de { $computer } no esté lleno.
    }
calls_not_saved = «{ -browser-and-computer-use }» rechaza todo lo que piden tus Fonsos, porque no puede guardar sus registros.
    .help = Si sigue así, libera espacio en el disco y reinicia «{ -browser-and-computer-use }». Si eso no ayuda, deja que { -cortexkit } se revise a sí mismo.
cards_newer = Tus Fonsos no pueden pedirte nada nuevo, porque una versión más reciente de «{ -browser-and-computer-use }» guardó la lista de tarjetas de aprobación abiertas.
    .help = Actualiza «{ -browser-and-computer-use }».
cards_unreadable = Tus Fonsos no pueden pedirte nada nuevo, porque no se puede leer la lista de tarjetas de aprobación abiertas.
    .help = Deja que { -cortexkit } se revise a sí mismo. Te dirá qué hacer.
chrome_not_listened = { $computer ->
        [here] Tus Fonsos no pueden acceder a tu Chrome en este equipo, porque no se pudo abrir la conexión con la extensión de Alfonso.
        [unnamed] Tus Fonsos no pueden acceder a tu Chrome en ese equipo, porque no se pudo abrir la conexión con la extensión de Alfonso.
       *[other] Tus Fonsos no pueden acceder a tu Chrome en { $computer }, porque no se pudo abrir la conexión con la extensión de Alfonso.
    }
    .help = { $computer ->
        [here] Si sigue así, reinicia este equipo.
        [unnamed] Si sigue así, reinicia ese equipo.
       *[other] Si sigue así, reinicia { $computer }.
    }
private_record_unreadable = «{ -browser-and-computer-use }» no puede leer en qué chats ha aparecido algo privado, como un correo. Por ahora, todos los chats cuentan como privados, así que es posible que se te pregunte antes de enviar un chat a un proveedor de IA.
    .help = Deja que { -cortexkit } se revise a sí mismo. Te dirá qué hacer.
computer_id_missing = { $computer ->
        [here] No se puede leer el ID de este equipo, así que los permisos no se pueden guardar ni revocar de forma permanente.
        [unnamed] No se puede leer el ID de ese equipo, así que los permisos no se pueden guardar ni revocar de forma permanente.
       *[other] No se puede leer el ID de { $computer }, así que los permisos no se pueden guardar ni revocar de forma permanente.
    }
    .help = { $computer ->
        [here] Reinicia este equipo. Si eso no ayuda, pide ayuda en cortexkit.io/support.
        [unnamed] Reinicia ese equipo. Si eso no ayuda, pide ayuda en cortexkit.io/support.
       *[other] Reinicia { $computer }. Si eso no ayuda, pide ayuda en cortexkit.io/support.
    }
shared_permissions_nearly_full = Casi no queda sitio para cambios en los permisos que comparten tus equipos. Por ahora, todo funciona.
    .help = Revocar permisos no libera sitio. Pide ayuda en cortexkit.io/support antes de que se llene.
action_doesnt_end = Una acción en una aplicación o un navegador no termina, así que es posible que las siguientes tengan que esperar.
    .help = Si esto dura más de unos minutos, reinicia «{ -browser-and-computer-use }».
action_takes_long = Una acción de un Fonso en una aplicación o un navegador está tardando más de lo normal, así que es posible que otras tengan que esperar.
    .help = Si no termina, reinicia «{ -browser-and-computer-use }».
answers_slowly = «{ -browser-and-computer-use }» responde despacio en este momento, así que es posible que tus Fonsos tengan que esperar.
    .help = Si esto dura más de unos minutos, reinicia «{ -browser-and-computer-use }».
saves_slowly = «{ -browser-and-computer-use }» tarda mucho en guardar cada cosa, así que algunas acciones de tus Fonsos se rechazan.
    .help = { $computer ->
        [here] Si sigue así, comprueba que el disco no esté lleno y reinicia este equipo.
        [unnamed] Si sigue así, comprueba que el disco no esté lleno y reinicia ese equipo.
       *[other] Si sigue así, comprueba que el disco no esté lleno y reinicia { $computer }.
    }
abilities_being_checked = Se está comprobando la lista de capacidades instaladas.
    .help = Vuelve a intentarlo en un momento.
ability_changed = Esta capacidad, o lo que puedes elegir para ella, ha cambiado mientras tanto.
    .help = Vuelve a mirarla antes de activarla.
ability_copy_invalid = Esta capacidad no funciona, porque sus archivos faltan o se han modificado.
    .help = Quita la capacidad y vuelve a instalarla.
ability_host_unavailable = La versión en uso de «{ -browser-and-computer-use }» solo puede usar capacidades integradas, no las que se instalan aparte.
    .help = Usa una capacidad integrada o actualiza «{ -browser-and-computer-use }».
ability_not_installed = Esta capacidad ya no está instalada.
    .help = Vuelve a instalarla si todavía quieres usarla.
ability_permissions_newer = Una versión más reciente de «{ -browser-and-computer-use }» guardó qué capacidades están activadas y la versión en uso no puede leer esa información.
    .help = Actualiza «{ -browser-and-computer-use }».
ability_permissions_not_saved = No se pudo guardar el cambio.
    .help = { $computer ->
        [here] Comprueba que el disco de este equipo no esté lleno. Después, mira si la capacidad está activada o desactivada.
        [unnamed] Comprueba que el disco de ese equipo no esté lleno. Después, mira si la capacidad está activada o desactivada.
       *[other] Comprueba que el disco de { $computer } no esté lleno. Después, mira si la capacidad está activada o desactivada.
    }
ability_permissions_unreadable = «{ -browser-and-computer-use }» no puede leer qué capacidades están activadas, así que no se puede usar, activar ni desactivar ninguna.
    .help = Deja que { -cortexkit } se revise a sí mismo. Te dirá qué hacer.
ability_unknown = { $computer ->
        [here] Esta capacidad no existe en este equipo.
        [unnamed] Esta capacidad no existe en ese equipo.
       *[other] Esta capacidad no existe en { $computer }.
    }
    .help = Vuelve a mirar la lista de capacidades.
ability_version_revoked = El editor ha retirado esta versión de la capacidad.
    .help = Quita la capacidad o instala una versión corregida.
address_invalid = Esto no es una única dirección de correo completa.
    .help = Escribe una sola dirección de correo, como billing@example.com.
address_taken = Otro Fonso ya tiene esta dirección.
    .help = Escribe otra o desactiva antes la capacidad en el otro Fonso.
nothing_to_pick = { $computer ->
        [here] En este equipo no hay nada que puedas elegir para esta capacidad.
        [unnamed] En ese equipo no hay nada que puedas elegir para esta capacidad.
       *[other] En { $computer } no hay nada que puedas elegir para esta capacidad.
    }
    .help = Añade algo antes, por ejemplo un calendario. Después, vuelve a intentarlo.
platform_unlisted = { $computer ->
        [here] El editor no ofrece esta capacidad para el sistema de este equipo.
        [unnamed] El editor no ofrece esta capacidad para el sistema de ese equipo.
       *[other] El editor no ofrece esta capacidad para el sistema de { $computer }.
    }
    .help = Úsala en un equipo compatible.
reach_unenforceable = { $computer ->
        [here] «{ -browser-and-computer-use }» no puede garantizar que esta capacidad use en este equipo solo las aplicaciones y los sitios web permitidos, así que sigue desactivada.
        [unnamed] «{ -browser-and-computer-use }» no puede garantizar que esta capacidad use en ese equipo solo las aplicaciones y los sitios web permitidos, así que sigue desactivada.
       *[other] «{ -browser-and-computer-use }» no puede garantizar que esta capacidad use en { $computer } solo las aplicaciones y los sitios web permitidos, así que sigue desactivada.
    }
    .help = Usa esta capacidad en otro equipo.
mail_may_still_finish = Lo que desactivaste o revocaste ya no vale. Como mucho, todavía se enviará o se guardará como borrador un correo que Apple Mail ya tenía.
store_setup_needed = { $store ->
        [calendar] «{ -browser-and-computer-use }» aún no tiene permiso para leer tus calendarios.
        [contacts] «{ -browser-and-computer-use }» aún no tiene permiso para leer tus contactos.
        [mail] «{ -browser-and-computer-use }» aún no tiene permiso para leer tu correo.
        [messages] «{ -browser-and-computer-use }» aún no tiene permiso para leer tus chats de «Mensajes».
        [reminders] «{ -browser-and-computer-use }» aún no tiene permiso para leer tus recordatorios.
       *[other] «{ -browser-and-computer-use }» aún no tiene permiso para leer esto.
    }
    .help = { $computer ->
        [here] Permítelo directamente en este equipo y vuelve a intentarlo.
        [unnamed] Permítelo directamente en ese equipo y vuelve a intentarlo.
       *[other] Permítelo directamente en { $computer } y vuelve a intentarlo.
    }
store_setup_declined = { $store ->
        [calendar] No se permitió que «{ -browser-and-computer-use }» accediera a tus calendarios.
        [contacts] No se permitió que «{ -browser-and-computer-use }» accediera a tus contactos.
        [mail] No se permitió que «{ -browser-and-computer-use }» accediera a tu correo.
        [messages] No se permitió que «{ -browser-and-computer-use }» accediera a tus chats de «Mensajes».
        [reminders] No se permitió que «{ -browser-and-computer-use }» accediera a tus recordatorios.
       *[other] No se permitió que «{ -browser-and-computer-use }» accediera a esto.
    }
    .help = { $computer ->
        [here] Permítelo en los ajustes del sistema de este equipo y vuelve a intentarlo.
        [unnamed] Permítelo en los ajustes del sistema de ese equipo y vuelve a intentarlo.
       *[other] Permítelo en los ajustes del sistema de { $computer } y vuelve a intentarlo.
    }
store_slow = { $store ->
        [calendar] Se tardó demasiado en leer tus calendarios.
        [contacts] Se tardó demasiado en leer tus contactos.
        [mail] Se tardó demasiado en leer tu correo.
        [messages] Se tardó demasiado en leer tus chats de «Mensajes».
        [reminders] Se tardó demasiado en leer tus recordatorios.
       *[other] Se tardó demasiado en leer esto.
    }
    .help = Vuelve a intentarlo en un momento.
store_unsupported = { $computer ->
        [here] { $store ->
            [calendar] Con el sistema de este equipo no se pueden leer tus calendarios.
            [contacts] Con el sistema de este equipo no se pueden leer tus contactos.
            [mail] Con el sistema de este equipo no se puede leer tu correo.
            [messages] Con el sistema de este equipo no se pueden leer tus chats de «Mensajes».
            [reminders] Con el sistema de este equipo no se pueden leer tus recordatorios.
           *[other] Con el sistema de este equipo no se puede leer esto.
        }
        [unnamed] { $store ->
            [calendar] Con el sistema de ese equipo no se pueden leer tus calendarios.
            [contacts] Con el sistema de ese equipo no se pueden leer tus contactos.
            [mail] Con el sistema de ese equipo no se puede leer tu correo.
            [messages] Con el sistema de ese equipo no se pueden leer tus chats de «Mensajes».
            [reminders] Con el sistema de ese equipo no se pueden leer tus recordatorios.
           *[other] Con el sistema de ese equipo no se puede leer esto.
        }
       *[other] { $store ->
            [calendar] Con el sistema de { $computer } no se pueden leer tus calendarios.
            [contacts] Con el sistema de { $computer } no se pueden leer tus contactos.
            [mail] Con el sistema de { $computer } no se puede leer tu correo.
            [messages] Con el sistema de { $computer } no se pueden leer tus chats de «Mensajes».
            [reminders] Con el sistema de { $computer } no se pueden leer tus recordatorios.
           *[other] Con el sistema de { $computer } no se puede leer esto.
        }
    }
    .help = Puede que ayude actualizar el sistema. Si no, usa otro equipo.
store_format_unknown = { $store ->
        [calendar] No se pueden leer tus calendarios, porque la versión en uso de «{ -browser-and-computer-use }» no sabe cómo están guardados.
        [contacts] No se pueden leer tus contactos, porque la versión en uso de «{ -browser-and-computer-use }» no sabe cómo están guardados.
        [mail] No se puede leer tu correo, porque la versión en uso de «{ -browser-and-computer-use }» no sabe cómo está guardado.
        [messages] No se pueden leer tus chats de «Mensajes», porque la versión en uso de «{ -browser-and-computer-use }» no sabe cómo están guardados.
        [reminders] No se pueden leer tus recordatorios, porque la versión en uso de «{ -browser-and-computer-use }» no sabe cómo están guardados.
       *[other] No se puede leer esto, porque la versión en uso de «{ -browser-and-computer-use }» no sabe cómo está guardado.
    }
    .help = Actualiza «{ -browser-and-computer-use }».
store_failed = { $store ->
        [calendar] No se pueden leer tus calendarios en este momento.
        [contacts] No se pueden leer tus contactos en este momento.
        [mail] No se puede leer tu correo en este momento.
        [messages] No se pueden leer tus chats de «Mensajes» en este momento.
        [reminders] No se pueden leer tus recordatorios en este momento.
       *[other] No se puede leer esto en este momento.
    }
    .help = Vuelve a intentarlo en un momento. Si sigue así, comprueba que la aplicación con estos datos todavía funcione.
reader_unverified = { $store ->
        [calendar] No se pueden leer tus calendarios, porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
        [contacts] No se pueden leer tus contactos, porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
        [mail] No se puede leer tu correo, porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
        [messages] No se pueden leer tus chats de «Mensajes», porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
        [reminders] No se pueden leer tus recordatorios, porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
       *[other] No se puede leer esto, porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
    }
    .help = Actualiza «{ -browser-and-computer-use }» o repite su instalación.
mail_missing = { $computer ->
        [here] En este equipo no hay correos en Apple Mail.
        [unnamed] En ese equipo no hay correos en Apple Mail.
       *[other] En { $computer } no hay correos en Apple Mail.
    }
    .help = { $computer ->
        [here] Abre Mail en este equipo, añade una cuenta de correo y espera a que aparezcan tus correos. Después, vuelve a intentarlo.
        [unnamed] Abre Mail en ese equipo, añade una cuenta de correo y espera a que aparezcan tus correos. Después, vuelve a intentarlo.
       *[other] Abre Mail en { $computer }, añade una cuenta de correo y espera a que aparezcan tus correos. Después, vuelve a intentarlo.
    }
messages_missing = { $computer ->
        [here] En este equipo no hay chats en «Mensajes».
        [unnamed] En ese equipo no hay chats en «Mensajes».
       *[other] En { $computer } no hay chats en «Mensajes».
    }
    .help = { $computer ->
        [here] Abre «Mensajes» en este equipo, inicia sesión y espera a que aparezcan tus chats. Después, vuelve a intentarlo.
        [unnamed] Abre «Mensajes» en ese equipo, inicia sesión y espera a que aparezcan tus chats. Después, vuelve a intentarlo.
       *[other] Abre «Mensajes» en { $computer }, inicia sesión y espera a que aparezcan tus chats. Después, vuelve a intentarlo.
    }
calendar_missing = { $computer ->
        [here] En este equipo no hay ningún calendario que se pueda leer.
        [unnamed] En ese equipo no hay ningún calendario que se pueda leer.
       *[other] En { $computer } no hay ningún calendario que se pueda leer.
    }
    .help = Instala GNOME Calendar o Evolution y añade un calendario. Después, vuelve a intentarlo.
reminders_missing = { $computer ->
        [here] En este equipo no hay ninguna lista de tareas que se pueda leer.
        [unnamed] En ese equipo no hay ninguna lista de tareas que se pueda leer.
       *[other] En { $computer } no hay ninguna lista de tareas que se pueda leer.
    }
    .help = Instala Evolution y añade una lista de tareas. Después, vuelve a intentarlo.
contacts_missing = { $computer ->
        [here] En este equipo no hay ninguna libreta de direcciones que se pueda leer.
        [unnamed] En ese equipo no hay ninguna libreta de direcciones que se pueda leer.
       *[other] En { $computer } no hay ninguna libreta de direcciones que se pueda leer.
    }
    .help = Instala GNOME Contacts o Evolution y añade una libreta de direcciones. Después, vuelve a intentarlo.
check_declined = Se respondió que no a «Verifica que eres tú», o la verificación falló demasiadas veces.
    .help = Vuelve a intentarlo si todavía quieres activar la capacidad.
check_not_completed = «Verifica que eres tú» se cerró, o nadie respondió a tiempo.
    .help = Vuelve a intentarlo y responde a la pregunta.
check_unavailable = { $computer ->
        [here] En este momento no se puede mostrar «Verifica que eres tú» en este equipo.
        [unnamed] En este momento no se puede mostrar «Verifica que eres tú» en ese equipo.
       *[other] En este momento no se puede mostrar «Verifica que eres tú» en { $computer }.
    }
    .help = { $computer ->
        [here] Si la pantalla de este equipo está bloqueada, desbloquéala. Después, vuelve a intentarlo.
        [unnamed] Si la pantalla de ese equipo está bloqueada, desbloquéala. Después, vuelve a intentarlo.
       *[other] Si la pantalla de { $computer } está bloqueada, desbloquéala. Después, vuelve a intentarlo.
    }
check_failed = No se pudo mostrar «Verifica que eres tú» por un error nuestro.
    .help = Vuelve a intentarlo. Si sigue así, mira si hay una versión más reciente.
deny_needs_your_device = Has prohibido esto en varios de tus equipos, así que no puedes quitar la prohibición sin más.
    .help = Elige «Volver a permitir» y verifica que eres tú.
email_permissions_unavailable = Lo que has permitido o prohibido para el envío de correos no se puede leer ni modificar en este momento.
    .help = { $computer ->
        [here] Comprueba que el disco de este equipo no esté lleno. Después, vuelve a intentarlo.
        [unnamed] Comprueba que el disco de ese equipo no esté lleno. Después, vuelve a intentarlo.
       *[other] Comprueba que el disco de { $computer } no esté lleno. Después, vuelve a intentarlo.
    }
permission_gone = Este permiso ya no existe, o solo vale en un equipo.
    .help = Vuelve a mirar tus permisos.
permission_not_removed = No se pudo guardar la revocación, así que es posible que este permiso aún valga.
    .help = { $computer ->
        [here] Comprueba que el disco de este equipo no esté lleno y vuelve a intentar revocar el permiso. Si eso no ayuda, pide ayuda en cortexkit.io/support.
        [unnamed] Comprueba que el disco de ese equipo no esté lleno y vuelve a intentar revocar el permiso. Si eso no ayuda, pide ayuda en cortexkit.io/support.
       *[other] Comprueba que el disco de { $computer } no esté lleno y vuelve a intentar revocar el permiso. Si eso no ayuda, pide ayuda en cortexkit.io/support.
    }
shared_permission_unusable = { $computer ->
        [here] Tus equipos comparten este permiso, pero este equipo no puede usarlo.
        [unnamed] Tus equipos comparten este permiso, pero ese equipo no puede usarlo.
       *[other] Tus equipos comparten este permiso, pero { $computer } no puede usarlo.
    }
    .help = { $computer ->
        [here] Comprueba que este equipo siga conectado con tus otros equipos.
        [unnamed] Comprueba que ese equipo siga conectado con tus otros equipos.
       *[other] Comprueba que { $computer } siga conectado con tus otros equipos.
    }
data_newer = { $computer ->
        [here] Una versión más reciente de «{ -browser-and-computer-use }» guardó sus datos en este equipo y la versión en uso no puede abrirlos.
        [unnamed] Una versión más reciente de «{ -browser-and-computer-use }» guardó sus datos en ese equipo y la versión en uso no puede abrirlos.
       *[other] Una versión más reciente de «{ -browser-and-computer-use }» guardó sus datos en { $computer } y la versión en uso no puede abrirlos.
    }
    .help = Actualiza «{ -browser-and-computer-use }».
data_unreadable = { $computer ->
        [here] «{ -browser-and-computer-use }» no puede leer una parte de sus datos en este equipo, por ejemplo permisos. Por eso rechaza algunas de las cosas que piden tus Fonsos. Lo que has prohibido sigue prohibido.
        [unnamed] «{ -browser-and-computer-use }» no puede leer una parte de sus datos en ese equipo, por ejemplo permisos. Por eso rechaza algunas de las cosas que piden tus Fonsos. Lo que has prohibido sigue prohibido.
       *[other] «{ -browser-and-computer-use }» no puede leer una parte de sus datos en { $computer }, por ejemplo permisos. Por eso rechaza algunas de las cosas que piden tus Fonsos. Lo que has prohibido sigue prohibido.
    }
    .help = Restaura «{ -browser-and-computer-use }» desde una copia de seguridad.
data_folder_open = { $computer ->
        [here] Otras cuentas de este equipo pueden leer lo que ha guardado «{ -browser-and-computer-use }».
        [unnamed] Otras cuentas de ese equipo pueden leer lo que ha guardado «{ -browser-and-computer-use }».
       *[other] Otras cuentas de { $computer } pueden leer lo que ha guardado «{ -browser-and-computer-use }».
    }
    .help = Deja que { -cortexkit } se revise a sí mismo. Puede impedirlo a partir de ahora.
permission_folder_unsafe = { $computer ->
        [here] Tus permisos guardados no valen en este momento, porque otras cuentas de este equipo podrían modificarlos.
        [unnamed] Tus permisos guardados no valen en este momento, porque otras cuentas de ese equipo podrían modificarlos.
       *[other] Tus permisos guardados no valen en este momento, porque otras cuentas de { $computer } podrían modificarlos.
    }
    .help = { $folder ->
        [missing] Asegúrate de que solo tu cuenta pueda modificar la carpeta donde están guardados. Después, reinicia «{ -browser-and-computer-use }».
       *[other] Asegúrate de que solo tu cuenta pueda modificar { $folder }. Después, reinicia «{ -browser-and-computer-use }».
    }
fonso_browser_moved = { $computer ->
        [here] Tus Fonsos no pueden abrir su navegador en este equipo, porque la carpeta del navegador se movió o se recuperó de una copia de seguridad.
        [unnamed] Tus Fonsos no pueden abrir su navegador en ese equipo, porque la carpeta del navegador se movió o se recuperó de una copia de seguridad.
       *[other] Tus Fonsos no pueden abrir su navegador en { $computer }, porque la carpeta del navegador se movió o se recuperó de una copia de seguridad.
    }
    .help = Pide a un Fonso que use su navegador. Recibirás una tarjeta de aprobación en la que puedes indicar que la carpeta es correcta.
calendar_reader_missing = { $computer ->
        [here] En este equipo falta uno de los programas de «{ -browser-and-computer-use }», así que tus Fonsos no pueden leer tus calendarios, recordatorios ni contactos.
        [unnamed] En ese equipo falta uno de los programas de «{ -browser-and-computer-use }», así que tus Fonsos no pueden leer tus calendarios, recordatorios ni contactos.
       *[other] En { $computer } falta uno de los programas de «{ -browser-and-computer-use }», así que tus Fonsos no pueden leer tus calendarios, recordatorios ni contactos.
    }
    .help = Vuelve a configurar «{ -browser-and-computer-use }». Así se vuelve a instalar el programa que falta.
mail_reader_missing = { $computer ->
        [here] En este equipo falta uno de los programas de «{ -browser-and-computer-use }», así que tus Fonsos no pueden leer tu correo ni tus chats de «Mensajes».
        [unnamed] En ese equipo falta uno de los programas de «{ -browser-and-computer-use }», así que tus Fonsos no pueden leer tu correo ni tus chats de «Mensajes».
       *[other] En { $computer } falta uno de los programas de «{ -browser-and-computer-use }», así que tus Fonsos no pueden leer tu correo ni tus chats de «Mensajes».
    }
    .help = Vuelve a configurar «{ -browser-and-computer-use }». Así se vuelve a instalar el programa que falta.
mail_text_may_be_left = { $computer ->
        [here] Es posible que el texto de un correo siga en Mail en este equipo, como la firma «Alfonso temporary text».
        [unnamed] Es posible que el texto de un correo siga en Mail en ese equipo, como la firma «Alfonso temporary text».
       *[other] Es posible que el texto de un correo siga en Mail en { $computer }, como la firma «Alfonso temporary text».
    }
    .help = { $computer ->
        [here] Abre Mail en este equipo y Alfonso quitará la firma si tiene permiso para controlar Mail. Si no, elimínala en los ajustes de Mail.
        [unnamed] Abre Mail en ese equipo y Alfonso quitará la firma si tiene permiso para controlar Mail. Si no, elimínala en los ajustes de Mail.
       *[other] Abre Mail en { $computer } y Alfonso quitará la firma si tiene permiso para controlar Mail. Si no, elimínala en los ajustes de Mail.
    }
chrome_folder_open = { $computer ->
        [here] Otros programas de este equipo pueden modificar el Chrome que usan tus Fonsos. Alfonso solo comprueba el archivo principal de Chrome, así que no notaría todos los cambios.
        [unnamed] Otros programas de ese equipo pueden modificar el Chrome que usan tus Fonsos. Alfonso solo comprueba el archivo principal de Chrome, así que no notaría todos los cambios.
       *[other] Otros programas de { $computer } pueden modificar el Chrome que usan tus Fonsos. Alfonso solo comprueba el archivo principal de Chrome, así que no notaría todos los cambios.
    }
    .help = Instala Chrome para todos los usuarios del equipo. Así se protege esa instalación contra esos cambios.
chrome_folder_not_checked = { $computer ->
        [here] No se pudo comprobar si otros programas de este equipo pueden modificar el Chrome que usan tus Fonsos. Eso no significa que haya un problema.
        [unnamed] No se pudo comprobar si otros programas de ese equipo pueden modificar el Chrome que usan tus Fonsos. Eso no significa que haya un problema.
       *[other] No se pudo comprobar si otros programas de { $computer } pueden modificar el Chrome que usan tus Fonsos. Eso no significa que haya un problema.
    }
chrome_for_everyone_not_used = { $computer ->
        [here] En este equipo hay un Chrome protegido contra cambios, pero tus Fonsos usan otro.
        [unnamed] En ese equipo hay un Chrome protegido contra cambios, pero tus Fonsos usan otro.
       *[other] En { $computer } hay un Chrome protegido contra cambios, pero tus Fonsos usan otro.
    }
    .help = Elige el Chrome que está instalado para todos los usuarios.
fonso_chrome_left_open = { $computer ->
        [here] Es posible que una ventana de Chrome que se abrió para un Fonso siga abierta en este equipo.
        [unnamed] Es posible que una ventana de Chrome que se abrió para un Fonso siga abierta en ese equipo.
       *[other] Es posible que una ventana de Chrome que se abrió para un Fonso siga abierta en { $computer }.
    }
    .help = No tiene tus marcadores ni tus sesiones iniciadas. Ciérrala o reinicia «{ -browser-and-computer-use }».
fonso_chrome_not_checked = { $computer ->
        [here] No se pudo averiguar si una ventana de Chrome que se abrió para un Fonso en este equipo sigue en uso. Eso no significa que haya un problema.
        [unnamed] No se pudo averiguar si una ventana de Chrome que se abrió para un Fonso en ese equipo sigue en uso. Eso no significa que haya un problema.
       *[other] No se pudo averiguar si una ventana de Chrome que se abrió para un Fonso en { $computer } sigue en uso. Eso no significa que haya un problema.
    }
    .help = Si sigue así, reinicia «{ -browser-and-computer-use }».
