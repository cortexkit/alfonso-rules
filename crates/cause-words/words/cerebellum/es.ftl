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
        [here] Este equipo aún no sabe si hay algún cambio que no haya recibido de tus otros equipos. Mientras tanto, los permisos que comparten tus equipos no valen aquí y los Fonsos vuelven a pedirte permiso.
        [unnamed] Ese equipo aún no sabe si hay algún cambio que no haya recibido de tus otros equipos. Mientras tanto, los permisos que comparten tus equipos no valen allí y los Fonsos vuelven a pedirte permiso.
       *[other] El equipo { $computer } aún no sabe si hay algún cambio que no haya recibido de tus otros equipos. Mientras tanto, los permisos que comparten tus equipos no valen allí y los Fonsos vuelven a pedirte permiso.
    }
    .help = Si esto continúa, la página «Equipos» de Alfonso dice por qué.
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
mail_limits_damaged = «{ -browser-and-computer-use }» no puede leer los límites del acceso a Apple Mail. Los Fonsos no pueden usar las capacidades de Apple Mail.
    .help = Pide ayuda en cortexkit.io/support.
mail_limits_newer = Una versión más reciente guardó los límites del acceso a Apple Mail.
    .help = Actualiza «{ -browser-and-computer-use }».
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
records_not_moved = { $computer ->
        [here] No se puede leer ni mover el registro de las acciones recientes en este equipo. Por eso no se recupera nada de una copia de seguridad y todo queda como está.
        [unnamed] No se puede leer ni mover el registro de las acciones recientes en uno de tus equipos. Por eso no se recupera nada de una copia de seguridad y todo queda como está.
       *[other] No se puede leer ni mover el registro de las acciones recientes en { $computer }. Por eso no se recupera nada de una copia de seguridad y todo queda como está.
    }
    .help = Comprueba que el disco no esté lleno, reinicia «{ -browser-and-computer-use }» e inténtalo de nuevo.
store_setup_needed = { $store ->
        [calendar] «{ -browser-and-computer-use }» aún no tiene permiso para leer tus calendarios.
        [contacts] «{ -browser-and-computer-use }» aún no tiene permiso para leer tus contactos.
        [mail] «{ -browser-and-computer-use }» aún no tiene permiso para leer tu correo.
        [messages] «{ -browser-and-computer-use }» aún no tiene permiso para leer tus chats de «Mensajes».
        [notes] «{ -browser-and-computer-use }» aún no tiene permiso para leer tus notas de «Notas».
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
        [notes] No se permitió que «{ -browser-and-computer-use }» accediera a tus notas de «Notas».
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
        [notes] Se tardó demasiado en leer tus notas de «Notas».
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
            [notes] Con el sistema de este equipo no se pueden leer tus notas de «Notas».
            [reminders] Con el sistema de este equipo no se pueden leer tus recordatorios.
           *[other] Con el sistema de este equipo no se puede leer esto.
        }
        [unnamed] { $store ->
            [calendar] Con el sistema de ese equipo no se pueden leer tus calendarios.
            [contacts] Con el sistema de ese equipo no se pueden leer tus contactos.
            [mail] Con el sistema de ese equipo no se puede leer tu correo.
            [messages] Con el sistema de ese equipo no se pueden leer tus chats de «Mensajes».
            [notes] Con el sistema de ese equipo no se pueden leer tus notas de «Notas».
            [reminders] Con el sistema de ese equipo no se pueden leer tus recordatorios.
           *[other] Con el sistema de ese equipo no se puede leer esto.
        }
       *[other] { $store ->
            [calendar] Con el sistema de { $computer } no se pueden leer tus calendarios.
            [contacts] Con el sistema de { $computer } no se pueden leer tus contactos.
            [mail] Con el sistema de { $computer } no se puede leer tu correo.
            [messages] Con el sistema de { $computer } no se pueden leer tus chats de «Mensajes».
            [notes] Con el sistema de { $computer } no se pueden leer tus notas de «Notas».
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
        [notes] No se pueden leer tus notas de «Notas», porque la versión en uso de «{ -browser-and-computer-use }» no sabe cómo están guardadas.
        [reminders] No se pueden leer tus recordatorios, porque la versión en uso de «{ -browser-and-computer-use }» no sabe cómo están guardados.
       *[other] No se puede leer esto, porque la versión en uso de «{ -browser-and-computer-use }» no sabe cómo está guardado.
    }
    .help = Actualiza «{ -browser-and-computer-use }».
store_failed = { $store ->
        [calendar] No se pueden leer tus calendarios en este momento.
        [contacts] No se pueden leer tus contactos en este momento.
        [mail] No se puede leer tu correo en este momento.
        [messages] No se pueden leer tus chats de «Mensajes» en este momento.
        [notes] No se pueden leer tus notas de «Notas» en este momento.
        [reminders] No se pueden leer tus recordatorios en este momento.
       *[other] No se puede leer esto en este momento.
    }
    .help = Vuelve a intentarlo en un momento. Si sigue así, comprueba que la aplicación con estos datos todavía funcione.
reader_unverified = { $store ->
        [calendar] No se pueden leer tus calendarios, porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
        [contacts] No se pueden leer tus contactos, porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
        [mail] No se puede leer tu correo, porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
        [messages] No se pueden leer tus chats de «Mensajes», porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
        [notes] No se pueden leer tus notas de «Notas», porque uno de los programas de «{ -browser-and-computer-use }» no corresponde a la versión en uso.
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

a_browser_on_this_computer = Un navegador de este equipo.
ability_all_chats = { $ability }: Todos los chats
ability_with_count = { $ability }: { $noun ->
    [noun_app] { $count ->
        [one] { $count } aplicación
        [many] { $count } de aplicaciones
       *[other] { $count } aplicaciones
    }
    [noun_calendar] { $count ->
        [one] { $count } calendario
        [many] { $count } de calendarios
       *[other] { $count } calendarios
    }
    [noun_chat] { $count ->
        [one] { $count } chat
        [many] { $count } de chats
       *[other] { $count } chats
    }
    [noun_command] { $count ->
        [one] { $count } comando
        [many] { $count } de comandos
       *[other] { $count } comandos
    }
    [noun_contact_group] { $count ->
        [one] { $count } lista de contactos
        [many] { $count } de listas de contactos
       *[other] { $count } listas de contactos
    }
    [noun_mail_command] { $count ->
        [one] { $count } comando de correo
        [many] { $count } de comandos de correo
       *[other] { $count } comandos de correo
    }
    [noun_mailbox] { $count ->
        [one] { $count } buzón
        [many] { $count } de buzones
       *[other] { $count } buzones
    }
    [noun_note_folder] { $count ->
        [one] { $count } carpeta de notas
        [many] { $count } de carpetas de notas
       *[other] { $count } carpetas de notas
    }
    [noun_reminder_list] { $count ->
        [one] { $count } lista de recordatorios
        [many] { $count } de listas de recordatorios
       *[other] { $count } listas de recordatorios
    }
   *[noun_site] { $count ->
        [one] { $count } sitio web
        [many] { $count } de sitios web
       *[other] { $count } sitios web
    }
 }
ability_with_two_counts = { $ability }: { $noun ->
    [noun_app] { $count ->
        [one] { $count } aplicación
        [many] { $count } de aplicaciones
       *[other] { $count } aplicaciones
    }
    [noun_calendar] { $count ->
        [one] { $count } calendario
        [many] { $count } de calendarios
       *[other] { $count } calendarios
    }
    [noun_chat] { $count ->
        [one] { $count } chat
        [many] { $count } de chats
       *[other] { $count } chats
    }
    [noun_command] { $count ->
        [one] { $count } comando
        [many] { $count } de comandos
       *[other] { $count } comandos
    }
    [noun_contact_group] { $count ->
        [one] { $count } lista de contactos
        [many] { $count } de listas de contactos
       *[other] { $count } listas de contactos
    }
    [noun_mail_command] { $count ->
        [one] { $count } comando de correo
        [many] { $count } de comandos de correo
       *[other] { $count } comandos de correo
    }
    [noun_mailbox] { $count ->
        [one] { $count } buzón
        [many] { $count } de buzones
       *[other] { $count } buzones
    }
    [noun_note_folder] { $count ->
        [one] { $count } carpeta de notas
        [many] { $count } de carpetas de notas
       *[other] { $count } carpetas de notas
    }
    [noun_reminder_list] { $count ->
        [one] { $count } lista de recordatorios
        [many] { $count } de listas de recordatorios
       *[other] { $count } listas de recordatorios
    }
   *[noun_site] { $count ->
        [one] { $count } sitio web
        [many] { $count } de sitios web
       *[other] { $count } sitios web
    }
 } y { $second_noun ->
    [noun_app] { $second_count ->
        [one] { $second_count } aplicación
        [many] { $second_count } de aplicaciones
       *[other] { $second_count } aplicaciones
    }
    [noun_calendar] { $second_count ->
        [one] { $second_count } calendario
        [many] { $second_count } de calendarios
       *[other] { $second_count } calendarios
    }
    [noun_chat] { $second_count ->
        [one] { $second_count } chat
        [many] { $second_count } de chats
       *[other] { $second_count } chats
    }
    [noun_command] { $second_count ->
        [one] { $second_count } comando
        [many] { $second_count } de comandos
       *[other] { $second_count } comandos
    }
    [noun_contact_group] { $second_count ->
        [one] { $second_count } lista de contactos
        [many] { $second_count } de listas de contactos
       *[other] { $second_count } listas de contactos
    }
    [noun_mail_command] { $second_count ->
        [one] { $second_count } comando de correo
        [many] { $second_count } de comandos de correo
       *[other] { $second_count } comandos de correo
    }
    [noun_mailbox] { $second_count ->
        [one] { $second_count } buzón
        [many] { $second_count } de buzones
       *[other] { $second_count } buzones
    }
    [noun_note_folder] { $second_count ->
        [one] { $second_count } carpeta de notas
        [many] { $second_count } de carpetas de notas
       *[other] { $second_count } carpetas de notas
    }
    [noun_reminder_list] { $second_count ->
        [one] { $second_count } lista de recordatorios
        [many] { $second_count } de listas de recordatorios
       *[other] { $second_count } listas de recordatorios
    }
   *[noun_site] { $second_count ->
        [one] { $second_count } sitio web
        [many] { $second_count } de sitios web
       *[other] { $second_count } sitios web
    }
 }
access_on_listed_sites = { $access ->
    [browse] Navegar en los sitios web indicados en esta tarjeta
    [edit] Editar en los sitios web indicados en esta tarjeta
   *[full] Acceso completo al sitio en los sitios web indicados en esta tarjeta
 }
access_on_public_sites = { $access ->
    [browse] Navegar en todos los sitios web públicos
    [edit] Editar en todos los sitios web públicos
   *[full] Acceso completo al sitio en todos los sitios web públicos
 }
accessibility = Accesibilidad
account = Cuenta
account_without_junk = { $account ->
    [missing] { $number ->
        [missing] { $address ->
            [missing] Otra cuenta · todos los buzones excepto Correo no deseado, Spam y Papelera
           *[other] Otra cuenta ({ $address }) · todos los buzones excepto Correo no deseado, Spam y Papelera
        }
       *[other] { $address ->
            [missing] Otra cuenta { $number } · todos los buzones excepto Correo no deseado, Spam y Papelera
           *[other] Otra cuenta { $number } ({ $address }) · todos los buzones excepto Correo no deseado, Spam y Papelera
        }
    }
   *[other] { $address ->
        [missing] { $account } · todos los buzones excepto Correo no deseado, Spam y Papelera
       *[other] { $account } ({ $address }) · todos los buzones excepto Correo no deseado, Spam y Papelera
    }
 }
added_as_a_list_item = Se añade como elemento de una lista.
added_as_an_unticked_item = Se añade como elemento sin marcar.
all_chats = Todos los chats
all_public_websites_in_browser = { $browser ->
    [own] Todos los sitios web públicos, en el navegador del Fonso.
   *[yours] Todos los sitios web públicos, en tu Chrome.
 }
all_public_websites_permission = Todos los sitios web públicos: { $access ->
    [browse] Navegar
    [edit] Editar
    [full] Acceso completo al sitio
    [read_only] Solo lectura
    [read] Leer
    [read_and_click] Leer y usar enlaces y botones comunes
    [read_and_type] Leer, escribir y cambiar campos de formularios
   *[read_and_change] Leer, rellenar formularios y hacer cambios duraderos
 }
allow = Permitir
allow_ability = ¿Permitir la capacidad «{ $ability }»?
allow_access_in_your_chrome = ¿Permitir el acceso en tu Chrome?
allow_app_control = ¿Permitir el control de una aplicación?
allow_browser_access = ¿Permitir el acceso en el navegador del Fonso?
allow_in_app_for_a_while = { $app ->
    [missing] Permitir durante { $time } usar tu ratón en una aplicación sin nombre legible
   *[other] Permitir durante { $time } usar tu ratón en { $app }
 }
allow_mouse_and_keyboard = ¿Permitir el control del ratón y el teclado?
allow_mouse_in_app = { $app ->
    [missing] ¿Permitir durante { $time } el control del ratón en una aplicación sin nombre legible?
   *[other] ¿Permitir durante { $time } el control del ratón en { $app }?
 }
allow_on_listed_sites_for_a_while = Permitir durante { $time } como máximo en los sitios web que figuran abajo
allow_on_public_sites_for_a_while = Permitir en todos los sitios web públicos durante { $time } como máximo
allow_on_sites_for_a_while = Permitir durante { $time } como máximo solo en estos sitios (sin subdominios): { $sites }
allow_once = Permitir una vez
allow_this_call_once = Permitir una vez, solo para esta acción
allow_this_takeover_once = Permitir una vez el control de tu ratón y tu teclado, solo para esta acción
allow_until_app_closes = Permitir hasta que se cierre la aplicación
always_allow_app = { $app ->
    [missing] Permitir siempre una aplicación sin nombre legible
   *[other] Permitir siempre { $app }
 }
always_allow_change = { $change ->
    [reminders_complete] Permitir siempre marcar como completados los recordatorios de esta lista
    [reminders_reopen] Permitir siempre marcar como no completados los recordatorios de esta lista
    [reminders_create] Permitir siempre crear recordatorios en esta lista
    [reminders_edit] Permitir siempre editar los recordatorios de esta lista
    [events_create] Permitir siempre crear eventos en este calendario
    [events_edit] Permitir siempre editar los eventos de este calendario
    [contacts_create] Permitir siempre crear contactos en la cuenta o lista de contactos indicada
    [contacts_edit] Permitir siempre editar contactos en la cuenta o lista de contactos indicada
    [notes_create] Permitir siempre crear notas en esta carpeta
    [notes_append] Permitir siempre añadir texto a las notas de esta carpeta
   *[notes_edit] Permitir siempre reemplazar texto en las notas de esta carpeta
 }
always_allow_change_note = { $change ->
    [reminders_complete] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá marcar como completados los recordatorios de esta lista sin preguntarte hasta que revoques el permiso en «Permisos».
    [reminders_reopen] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá marcar como no completados los recordatorios de esta lista sin preguntarte hasta que revoques el permiso en «Permisos».
    [reminders_create] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá crear recordatorios en esta lista sin preguntarte hasta que revoques el permiso en «Permisos».
    [reminders_edit] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá editar los recordatorios de esta lista sin preguntarte hasta que revoques el permiso en «Permisos».
    [events_create] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá crear eventos en este calendario sin preguntarte hasta que revoques el permiso en «Permisos».
    [events_edit] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá editar los eventos de este calendario sin preguntarte hasta que revoques el permiso en «Permisos».
    [contacts_create] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá crear contactos en la cuenta o lista de contactos indicada sin preguntarte hasta que revoques el permiso en «Permisos».
    [contacts_edit] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá editar contactos en la cuenta o lista de contactos indicada sin preguntarte hasta que revoques el permiso en «Permisos».
    [notes_create] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá crear notas en esta carpeta sin preguntarte hasta que revoques el permiso en «Permisos».
    [notes_append] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá añadir texto a las notas de esta carpeta sin preguntarte hasta que revoques el permiso en «Permisos».
   *[notes_edit] «Permitir siempre» también aprueba este cambio. A partir de entonces, este Fonso podrá reemplazar texto en las notas de esta carpeta sin preguntarte hasta que revoques el permiso en «Permisos».
 }
always_allow_computer = Permitir siempre todo el equipo, excepto los terminales
always_allow_emails_to = { $where ->
    [this_computer] { $fonso ->
        [missing] Enviar y permitir siempre a este Fonso enviar correos a { $address }, solo en este equipo
       *[other] Enviar y permitir siempre a { $fonso } enviar correos a { $address }, solo en este equipo
    }
   *[unsaid] { $fonso ->
        [missing] Enviar y permitir siempre a este Fonso enviar correos a { $address }
       *[other] Enviar y permitir siempre a { $fonso } enviar correos a { $address }
    }
 }
always_allow_on_listed_sites = { $where ->
    [this_computer] Permitir siempre (solo en este equipo) en los sitios web que figuran abajo
   *[unsaid] Permitir siempre en los sitios web que figuran abajo
 }
always_allow_on_public_sites = { $where ->
    [this_computer] Permitir siempre en todos los sitios web públicos (solo en este equipo)
   *[unsaid] Permitir siempre en todos los sitios web públicos
 }
always_allow_on_sites = { $where ->
    [this_computer] { $domains ->
        [missing] { $sites ->
            [missing] Permitir siempre (solo en este equipo) en estos sitios web
           *[other] Permitir siempre (solo en este equipo) solo en estos sitios (sin subdominios): { $sites }
        }
       *[other] { $sites ->
            [missing] Permitir siempre (solo en este equipo) en estos sitios (con todos los subdominios): { $domains }
           *[other] Permitir siempre (solo en este equipo) en estos sitios (con todos los subdominios): { $domains }; solo en estos sitios (sin subdominios): { $sites }
        }
    }
   *[unsaid] { $domains ->
        [missing] { $sites ->
            [missing] Permitir siempre en estos sitios web
           *[other] Permitir siempre solo en estos sitios (sin subdominios): { $sites }
        }
       *[other] { $sites ->
            [missing] Permitir siempre en estos sitios (con todos los subdominios): { $domains }
           *[other] Permitir siempre en estos sitios (con todos los subdominios): { $domains }; solo en estos sitios (sin subdominios): { $sites }
        }
    }
 }
an_app_without_a_readable_name = Una aplicación sin nombre legible
another_account = { $number ->
    [missing] Otra cuenta
   *[other] Otra cuenta { $number }
 }
app = Aplicación
app_by_identifier = La aplicación { $app }
application_changed = Esta aplicación ha cambiado
apps_it_may_use = Aplicaciones que se pueden usar
ask_for_app = { $app ->
    [missing] ¿Permitir el acceso a una aplicación sin nombre legible?
   *[other] ¿Permitir el acceso a { $app }?
 }
ask_for_more_website_access = { $browser ->
    [own] Navegador propio del Fonso
   *[yours] Tu Chrome
 }: { $access ->
    [edit] { $public ->
        [none] ¿ampliar el permiso a «Editar»?
        [browse] ¿ampliar el permiso a «Editar» en los sitios web indicados en esta tarjeta, o permitir «Navegar» en todos los sitios web públicos?
       *[edit] ¿ampliar el permiso a «Editar» en los sitios web indicados en esta tarjeta, o permitir «Editar» en todos los sitios web públicos?
     }
   *[full] { $public ->
        [none] ¿ampliar el permiso a «Acceso completo al sitio», incluidos los formularios de inicio de sesión y de pago?
        [browse] ¿ampliar el permiso a «Acceso completo al sitio» en los sitios web indicados en esta tarjeta, incluidos los formularios de inicio de sesión y de pago, o permitir «Navegar» en todos los sitios web públicos?
       *[edit] ¿ampliar el permiso a «Acceso completo al sitio» en los sitios web indicados en esta tarjeta, incluidos los formularios de inicio de sesión y de pago, o permitir «Editar» en todos los sitios web públicos?
     }
 }
ask_for_mouse_and_keyboard = ¿Permitir el control de tu ratón y tu teclado?
ask_for_mouse_in_app = { $app ->
    [missing] ¿Permitir durante { $time } que se use tu ratón en una aplicación sin nombre legible?
   *[other] ¿Permitir durante { $time } que se use tu ratón en { $app }?
 }
ask_for_website_access = { $browser ->
    [own] Navegador propio del Fonso
   *[yours] Tu Chrome
 }: { $access ->
    [browse] { $public ->
        [none] ¿permitir «Navegar»?
        [browse] ¿permitir «Navegar» en los sitios web indicados en esta tarjeta, o «Navegar» en todos los sitios web públicos?
       *[edit] ¿permitir «Navegar» en los sitios web indicados en esta tarjeta, o «Editar» en todos los sitios web públicos?
     }
    [edit] { $public ->
        [none] ¿permitir «Editar»?
        [browse] ¿permitir «Editar» en los sitios web indicados en esta tarjeta, o «Navegar» en todos los sitios web públicos?
       *[edit] ¿permitir «Editar» en los sitios web indicados en esta tarjeta, o «Editar» en todos los sitios web públicos?
     }
   *[full] { $public ->
        [none] ¿permitir «Acceso completo al sitio», incluidos los formularios de inicio de sesión y de pago?
        [browse] ¿permitir «Acceso completo al sitio» en los sitios web indicados en esta tarjeta, incluidos los formularios de inicio de sesión y de pago, o «Navegar» en todos los sitios web públicos?
       *[edit] ¿permitir «Acceso completo al sitio» en los sitios web indicados en esta tarjeta, incluidos los formularios de inicio de sesión y de pago, o «Editar» en todos los sitios web públicos?
     }
 }
ask_to_change_item = { $change ->
    [reminders_complete] ¿Marcar este recordatorio como completado?
    [reminders_reopen] ¿Marcar este recordatorio como no completado?
    [reminders_create] ¿Crear este recordatorio?
    [reminders_edit] ¿Editar este recordatorio?
    [events_create] ¿Crear este evento?
    [events_edit] ¿Editar este evento?
    [contacts_create] ¿Crear este contacto?
    [contacts_edit] ¿Editar este contacto?
    [notes_create] ¿Crear esta nota?
    [notes_append] ¿Añadir este texto a la nota?
    [notes_edit] ¿Reemplazar este texto en la nota?
    [reminders_delete] ¿Eliminar este recordatorio?
    [events_delete] ¿Eliminar este evento?
    [contacts_delete] ¿Eliminar este contacto?
   *[notes_delete] ¿Eliminar esta nota?
 }
ask_to_clear_the_record = ¿Olvidar el último navegador del Fonso para que se pueda abrir uno nuevo?
ask_to_copy_login = ¿Copiar tu sesión en { $site } al navegador del Fonso?
ask_to_save_login = ¿Guardar en «{ -credential-vault }» tu sesión en { $site }?
ask_to_send_this_email = ¿Enviar este correo con Apple Mail?
ask_to_send_this_reply = ¿Enviar esta respuesta con Apple Mail?
ask_to_use_profiles_here = ¿Usar los perfiles del navegador de los Fonsos en su nueva ubicación?
before_clearing = Antes de eso
block_email = Bloquear el envío de correo
block_email_anywhere = Bloquear el envío de correo con Apple Mail desde cualquier cuenta
block_email_anywhere_to = Bloquear el envío de correo con Apple Mail desde cualquier cuenta a { $to }
block_email_anywhere_to_anyone = Bloquear el envío de correo con Apple Mail desde cualquier cuenta a cualquier destinatario
block_email_anywhere_to_domain = Bloquear el envío de correo con Apple Mail desde cualquier cuenta a cualquier dirección del dominio { $domain }
block_email_from_this_account = Bloquear el envío de correo desde esta cuenta
browser = Navegador
browser_checks = { $programs ->
    [none_uses_it] Ningún programa en marcha usa el perfil del navegador del Fonso.
    [one_uses_it] Un programa en marcha usa el perfil del navegador del Fonso.
   *[not_all_checked] No se pudieron comprobar todos los programas en marcha.
 } { $lock ->
    [gone] El archivo de bloqueo del navegador ya no está.
    [closed_program] El archivo de bloqueo del navegador señala un programa que ya se ha cerrado.
    [other_program] El archivo de bloqueo del navegador señala un programa que no es un navegador.
    [running_browser] El archivo de bloqueo del navegador señala un navegador en marcha.
    [other_computer] El archivo de bloqueo del navegador se creó en otro equipo.
   *[unreadable] No se pudo leer el archivo de bloqueo del navegador.
 }
browser_launched = Inicio del navegador
browser_profiles_moved = Se han movido los perfiles del navegador
browser_state = { $state ->
    [available] sesión disponible
    [other_keychain] no se puede copiar (otro llavero)
    [temporary] solo hay guardada una sesión temporal
    [nothing_saved] nada guardado
    [protected_by_system] El sistema operativo protege los datos de este navegador
    [unreadable] no se pueden leer las sesiones guardadas
    [safari] no se puede copiar de Safari
   *[not_copyable] no se puede copiar
 }
calendars_it_may_read = Calendarios que se pueden leer
can_read = Puede leer.
can_read_and_act = Puede leer, pulsar botones, rellenar campos y escribir.
change = Cambio
change_cannot_be_undone = { $item ->
    [reminder] Es posible que el recordatorio tenga detalles que no se muestran aquí. La eliminación no se puede deshacer en Alfonso.
    [event] Es posible que el evento tenga detalles que no se muestran aquí. La eliminación no se puede deshacer en Alfonso.
    [contact] Es posible que el contacto tenga detalles que no se muestran aquí. La eliminación no se puede deshacer en Alfonso.
   *[note] Es posible que la nota tenga detalles que no se muestran aquí. La eliminación no se puede deshacer en Alfonso.
 }
change_item = { $change ->
    [reminders_complete] Marcar un recordatorio como completado
    [reminders_reopen] Marcar un recordatorio como no completado
    [reminders_create] Crear un recordatorio
    [reminders_edit] Editar un recordatorio
    [events_create] Crear un evento
    [events_edit] Editar un evento
    [contacts_create] Crear un contacto
    [contacts_edit] Editar un contacto
    [notes_create] Crear una nota
    [notes_append] Añadir texto a una nota
    [notes_edit] Reemplazar texto en una nota
    [reminders_delete] Eliminar un recordatorio
    [events_delete] Eliminar un evento
    [contacts_delete] Eliminar un contacto
   *[notes_delete] Eliminar una nota
 }
change_permission = { $change ->
    [reminders_complete] Marcar recordatorios como completados
    [reminders_reopen] Marcar recordatorios como no completados
    [reminders_create] Crear recordatorios
    [reminders_edit] Editar recordatorios
    [events_create] Crear eventos
    [events_edit] Editar eventos
    [contacts_create] Crear contactos
    [contacts_edit] Editar contactos
    [notes_create] Crear notas
    [notes_append] Añadir texto a notas
    [notes_edit] Reemplazar texto en notas
    [reminders_delete] Eliminar recordatorios
    [events_delete] Eliminar eventos
   *[contacts_delete] Eliminar contactos
 }
change_permission_place = { $kind ->
    [list] { $place ->
        [missing] { $account ->
            [missing] La lista sin nombre
           *[other] La lista sin nombre ({ $account })
        }
       *[other] { $account ->
            [missing] La lista «{ $place }»
           *[other] La lista «{ $place }» ({ $account })
        }
    }
    [calendar] { $place ->
        [missing] { $account ->
            [missing] El calendario sin nombre
           *[other] El calendario sin nombre ({ $account })
        }
       *[other] { $account ->
            [missing] El calendario «{ $place }»
           *[other] El calendario «{ $place }» ({ $account })
        }
    }
    [contacts] { $place ->
        [missing] { $account ->
            [missing] Los contactos de una cuenta o lista sin nombre
           *[other] Los contactos de una cuenta o lista sin nombre ({ $account })
        }
       *[other] { $account ->
            [missing] Los contactos de «{ $place }»
           *[other] Los contactos de «{ $place }» ({ $account })
        }
    }
   *[folder] { $place ->
        [missing] { $account ->
            [missing] La carpeta sin nombre
           *[other] La carpeta sin nombre ({ $account })
        }
       *[other] { $account ->
            [missing] La carpeta «{ $place }»
           *[other] La carpeta «{ $place }» ({ $account })
        }
    }
 }
chats_it_may_read = Chats que se pueden leer
checked = Resultado de la comprobación
checks_run_again = Todo esto se vuelve a comprobar.
choose_people_in_abilities = Si prefieres elegir personas concretas, activa «{ $ability }» en «Capacidades».
chosen_mail_accounts_also_allow_writing = Tu Fonso también puede escribir correos en tu nombre desde cada cuenta que elijas.
clear_it = Olvidarlo
commands = Comandos
contact_groups_it_may_read = Listas de contactos que se pueden leer
contact_leaves_every_group = El contacto se elimina de su cuenta y de todas las listas de contactos a las que pertenece, no solo de la cuenta o lista indicada en esta tarjeta.
copy_a_login = Copiar una sesión
copy_login_from = Copiar mi sesión desde { $browser }
covers = Se aplica a
covers_every_app = Se aplica a todas las aplicaciones y permite también tomar el control de tu ratón y tu teclado.
covers_every_app_but_terminals = Se aplica a todas las aplicaciones excepto los terminales y permite también tomar el control de tu ratón y tu teclado.
create_draft_in_mail = Crear borradores de correo en Mail
decline = Rechazar
different_apps_run_in_it = En este programa pueden ejecutarse distintas aplicaciones. Tu permiso vale para todas ellas.
domains_are = Sitios web con todos los subdominios: { $domains }
dont_allow = No permitir
dont_reply = No enviar la respuesta
dont_send = No enviar
email = Correo
email_already_answered = Este correo ya se ha respondido.
email_looks_automatic = Parece un correo automático. Es posible que nadie lea la respuesta.
email_not_checked = Alfonso no pudo comprobar este correo. Es posible que sea falso o que ya se haya respondido.
email_sender_not_proven = Alfonso no puede saber si este correo viene de verdad de esta dirección.
ends_early_after_a_restart = Termina antes si se reinicia «{ -browser-and-computer-use }».
export_photoshop_document = Exportar un documento abierto de Photoshop a Imágenes › Alfonso
fix_the_fonso_browser = Reparar el navegador del Fonso
from = Se copia de
front_and_pointer_in_any_app = Traer aplicaciones al primer plano, escribir en ellas y mover tu puntero real, en cualquier aplicación de la pantalla.
i_sign_in_myself = Iniciaré sesión yo
in_a_new_empty_window = { $system ->
    [windows] Inicias sesión en una ventana nueva y vacía del navegador. Tu propio navegador no se toca. Durante unos minutos hay una carpeta temporal para este inicio de sesión. En Windows, los programas de copia de seguridad que no sean el del propio Windows pueden copiarla en ese tiempo.
   *[any] Inicias sesión en una ventana nueva y vacía del navegador. Tu propio navegador no se toca.
 }
in_your_login_store = En «{ -credential-vault }», en este equipo.
invitees_may_be_notified = Es posible que las personas invitadas reciban una notificación.
keep_it_locked = Dejarlo bloqueado
keeps_profiles = { $count ->
    [1] Se conserva 1 perfil del navegador.
    [many] Se conservan { $count } de perfiles del navegador.
   *[other] Se conservan { $count } perfiles del navegador.
 }
last_browser_not_confirmed_closed = Después de un reinicio, CortexKit no pudo confirmar que el último navegador del Fonso se hubiera cerrado.
launched_at = { $at }
let_fonso_use_ability = ¿Permitir que { $fonso } use la capacidad «{ $ability }»?
limit = Alcance
location = Nueva ubicación
mail_adds_it_below = Mail lo añade debajo de la respuesta.
mail_drafts_uses_readable_accounts = Para escribir correos, solo puede usar las cuentas en las que tiene permiso de lectura.
mail_it_may_read = Correo que se puede leer
mailboxes_it_may_read = Buzones que se pueden leer
map_place_removed = La ubicación del evento tiene un punto en el mapa. Este cambio elimina ese punto, pero conserva el texto de la ubicación, si lo hay.
may_sign_you_out_elsewhere = Algunos sitios web solo permiten una sesión a la vez. Si inicias sesión aquí, es posible que se cierre tu sesión de este sitio web en tus otros navegadores.
may_submit_forms = Puede enviar { WORDS($forms, -cerebellum-forms) }.
mouse_by_identifier = Usar tu ratón en la aplicación { $app }
mouse_control_in_app = { $app ->
    [missing] Controlar el ratón en una aplicación sin nombre legible
   *[other] Controlar el ratón en { $app }
 }
mouse_in_app_covers = { $app ->
    [missing] El uso de tu ratón en una aplicación sin nombre legible durante { $time }. En ese tiempo, esta aplicación puede pasar al primer plano.
   *[other] El uso de tu ratón en { $app } durante { $time }. En ese tiempo, esta aplicación puede pasar al primer plano.
 }
named_access_covers = { $access ->
    [browse] Navegar: Leer páginas y hacer clic en enlaces y botones corrientes.
    [edit] Editar: Leer páginas, hacer clic en enlaces y botones corrientes, escribir y modificar campos de formularios.
   *[full] Acceso completo al sitio: Leer, hacer clic, rellenar formularios y hacer cambios permanentes. Esto incluye guardar, enviar y publicar, así como enviar formularios de inicio de sesión, formularios de pago y formularios que el navegador no puede comprobar del todo.
 }
no_alert_for_due_time = El recordatorio no te avisará a la hora indicada.
no_cookie_is_read = El Fonso podrá usar este sitio como si fueras tú. Ningún Fonso ni agente auxiliar lee las cookies en sí.
not_audited = CortexKit no la ha revisado.
note = Nota
note_folders_it_may_read = Carpetas de notas que se pueden leer
notes_keeps_recently_deleted = «Notas» conserva la nota en «Recién eliminado» durante un máximo de 30 días.
nothing_would_be_different = { $item ->
    [reminder] No cambiaría nada en este recordatorio.
    [event] No cambiaría nada en este evento.
   *[contact] No cambiaría nada en este contacto.
 }
noun_app = aplicación
noun_calendar = calendario
noun_chat = chat
noun_command = comando
noun_contact_group = lista de contactos
noun_mail_command = comando
noun_mailbox = buzón
noun_note_folder = carpeta de notas
noun_reminder_list = lista de recordatorios
noun_site = sitio web
number_of_profiles = { $count }
only_fonso_profiles = Solo afecta a los perfiles del navegador de los Fonsos, no a tus propios navegadores.
only_over_https = Solo con conexiones cifradas (HTTPS) en el puerto estándar (443).
opened_after_sign_in = Se abre después de iniciar sesión
organizer_turn_on_read_only = Esto solo permite al Fonso leer. Hacer cambios es un ajuste aparte.
original_email = Correo original
other_browsers = Otros navegadores
other_programs_can_change_it = Otros programas pueden modificar los archivos de esta aplicación.
permission_catching_up = Este permiso está en pausa mientras este equipo comprueba si hay cambios.
photoshop_commands = Comandos de Photoshop
photoshop_export_location = Guarda un documento abierto de Photoshop como imagen en Imágenes › Alfonso.
photoshop_permission_prompt = macOS pregunta una vez si «{ -browser-and-computer-use }» puede controlar Photoshop.
privacy = Privacidad
profiles_affected = Perfiles afectados
public_sites_ask_again = El Fonso necesita una aprobación aparte para las acciones que el navegador reconoce como guardar, enviar o publicar algo, o enviar un formulario.
publisher = Editor
publisher_and_version = { $publisher } · versión { $version }
reading_and_acting_in_app = Leer y actuar dentro de esta aplicación.
reminder_lists_it_may_read = Listas de recordatorios que se pueden leer
reply = Enviar la respuesta
reply_to_this_email = ¿Responder a este correo?
save_a_login = Guardar una sesión
see_photoshop_documents = Ver los nombres de los documentos abiertos en Photoshop
send = Enviar
send_email = Enviar correo
send_email_from_this_account = Enviar correo desde esta cuenta
send_email_from_to = Enviar correo desde { $from } a { $to }
send_email_from_to_anyone = Enviar correo desde { $from } a cualquier destinatario
send_email_from_to_domain = Enviar correo desde { $from } a cualquier dirección del dominio { $domain }
send_email_in_mail = Enviar correos con Mail
send_email_with_apple_mail = Enviar un correo con Apple Mail
shows_your_own_network = Esta página también muestra contenido de tu propia red. Si permites el acceso, el Fonso también lo ve.
sign_in_page = Página de inicio de sesión
signature_has_changed = La firma digital de esta aplicación ha cambiado desde que la permitiste. Es posible que no sea la aplicación que permitiste.
site = Sitio web
site_can_save_by_itself = Un sitio web puede guardar cambios cuando el Fonso hace clic o escribe. Estos límites se aplican a lo que hace el Fonso, no a cómo responde el sitio web.
site_with_subdomains_in_browser = { $browser ->
    [own] { $site } con todos los subdominios, en el navegador del Fonso.
   *[yours] { $site } con todos los subdominios, en tu Chrome.
 }
site_without_subdomains_in_browser = { $browser ->
    [own] { $site } sin subdominios, en el navegador del Fonso.
   *[yours] { $site } sin subdominios, en tu Chrome.
 }
sites_are = Sitios web sin subdominios: { $sites }
sites_it_may_open = Sitios web que se pueden abrir
storage = Dónde se guarda
subdomains_only_over_https = Para los sitios web con subdominios: solo con conexiones cifradas (HTTPS) en el puerto estándar (443).
switches_accessibility_on = Esto también activa las funciones de accesibilidad de tu escritorio. Sin ellas, los Fonsos no pueden ver tus aplicaciones.
terminal_runs_commands = { $fonso ->
    [missing] En un terminal, este Fonso puede ejecutar cualquier comando como si fueras tú.
   *[other] En un terminal, { $fonso } puede ejecutar cualquier comando como si fueras tú.
 }
the_ability = { $ability }
the_fonso_browser_profile = Perfil del navegador del Fonso
the_fonso_browser_profiles = Perfiles del navegador de los Fonsos
these_sites = { $sites }
time_not_recorded = Hora no registrada
to_stop = Para detenerlo
touch_mouse_or_keyboard = Mueve el ratón o pulsa una tecla.
unknown = se desconoce
use_app_for_a_while = { $app ->
    [missing] Permitir durante { $time }: una aplicación sin nombre legible
   *[other] Permitir durante { $time }: { $app }
 }
use_computer_for_a_while = Permitir todo el equipo durante { $time }
use_them_here = Usarlos en la nueva ubicación
warning = Advertencia
website_permission = { $reach ->
    [exact] { $site }
   *[with_subdomains] { $site } con todos los subdominios
 }: { $access ->
    [browse] Navegar
    [edit] Editar
    [full] Acceso completo al sitio
    [read_only] Solo lectura
    [read] Leer
    [read_and_click] Leer y usar enlaces y botones comunes
    [read_and_type] Leer, escribir y cambiar campos de formularios
   *[read_and_change] Leer, rellenar formularios y hacer cambios duraderos
 }
what_access_covers = { $access ->
    [browse] Leer páginas y hacer clic en enlaces y botones corrientes.
    [edit] Leer páginas, hacer clic en enlaces y botones corrientes, escribir y modificar campos de formularios.
   *[full] Leer, hacer clic, rellenar formularios y hacer cambios permanentes. Esto incluye guardar, enviar y publicar, así como enviar formularios de inicio de sesión, formularios de pago y formularios que el navegador no puede comprobar del todo.
 }
whole_computer = Todo el equipo
whole_computer_with_mouse = Todo el equipo, incluidos tu ratón y tu teclado
why = Motivo
writing_in_apple_mail = Escribir en Apple Mail
your_chrome = Tu Chrome
your_mouse_and_keyboard = Tu ratón y tu teclado
your_own_chrome = Tu propio Chrome, con tus sesiones iniciadas
your_own_network = Tu propia red
card_site_question = { $access ->
    [browse] { $fonso ->
        [missing] ¿Permitir que este Fonso navegue en { $sites }?
       *[other] ¿Permitir que { $fonso } navegue en { $sites }?
     }
    [edit] { $fonso ->
        [missing] ¿Permitir que este Fonso escriba en { $sites }?
       *[other] ¿Permitir que { $fonso } escriba en { $sites }?
     }
   *[full] { $fonso ->
        [missing] ¿Permitir que este Fonso lo haga todo en { $sites }?
       *[other] ¿Permitir que { $fonso } lo haga todo en { $sites }?
     }
 }
card_site_question_count = { $count ->
    [many] { $access ->
        [browse] { $fonso ->
            [missing] ¿Permitir que este Fonso navegue en estos { $count } de sitios web?
           *[other] ¿Permitir que { $fonso } navegue en estos { $count } de sitios web?
         }
        [edit] { $fonso ->
            [missing] ¿Permitir que este Fonso escriba en estos { $count } de sitios web?
           *[other] ¿Permitir que { $fonso } escriba en estos { $count } de sitios web?
         }
       *[full] { $fonso ->
            [missing] ¿Permitir que este Fonso lo haga todo en estos { $count } de sitios web?
           *[other] ¿Permitir que { $fonso } lo haga todo en estos { $count } de sitios web?
         }
     }
   *[other] { $access ->
        [browse] { $fonso ->
            [missing] ¿Permitir que este Fonso navegue en estos { $count } sitios web?
           *[other] ¿Permitir que { $fonso } navegue en estos { $count } sitios web?
         }
        [edit] { $fonso ->
            [missing] ¿Permitir que este Fonso escriba en estos { $count } sitios web?
           *[other] ¿Permitir que { $fonso } escriba en estos { $count } sitios web?
         }
       *[full] { $fonso ->
            [missing] ¿Permitir que este Fonso lo haga todo en estos { $count } sitios web?
           *[other] ¿Permitir que { $fonso } lo haga todo en estos { $count } sitios web?
         }
     }
 }
card_site_question_this = { $access ->
    [browse] { $fonso ->
        [missing] ¿Permitir que este Fonso navegue en este sitio web?
       *[other] ¿Permitir que { $fonso } navegue en este sitio web?
     }
    [edit] { $fonso ->
        [missing] ¿Permitir que este Fonso escriba en este sitio web?
       *[other] ¿Permitir que { $fonso } escriba en este sitio web?
     }
   *[full] { $fonso ->
        [missing] ¿Permitir que este Fonso lo haga todo en este sitio web?
       *[other] ¿Permitir que { $fonso } lo haga todo en este sitio web?
     }
 }
card_sites = Sitios web
card_site_own_browser = El Fonso usa para ello su propio navegador.
card_site_chrome = El Fonso usa para ello tu Chrome, con tus sesiones iniciadas.
card_site_browse_already = Hasta ahora, solo puede navegar ahí.
card_site_browse = Si lo permites, podrá leer páginas y usar enlaces y botones corrientes.
card_site_browse_can_save = En algunos sitios web, un solo clic ya puede guardar algo.
card_site_edit = Si lo permites, podrá leer, hacer clic y rellenar campos. Te volverá a preguntar antes de enviar un formulario, pero solo si el navegador lo reconoce.
card_site_edit_if_allowed = Si lo permites, podrá leer, hacer clic y rellenar campos. Te volverá a preguntar antes de enviar un formulario, pero solo si el navegador lo reconoce.
card_site_local_network = La página también muestra contenido de tu propia red. { $fonso ->
    [missing] Este Fonso
   *[other] { $fonso }
 } también lo vería.
card_site_edit_can_save = En algunos sitios web, hacer clic o escribir ya puede guardar algo.
card_site_full = Si lo permites, podrá hacer todo lo que tú puedes hacer allí, como iniciar sesión, pagar, enviar y publicar.
card_allow_for_minutes = Permitir durante { $time }
card_allow_always = { $where ->
    [this_computer] Permitir siempre (solo en este equipo)
   *[unsaid] Permitir siempre
 }
card_site_subdomains = { $sites ->
    [one] También en todos los subdominios de este sitio web.
   *[several] También en todos los subdominios de estos sitios web.
 }
card_site_subdomains_some = También en todos los subdominios de { $sites }.
card_site_subdomains_of_domains = También en { $domains }, con todos sus subdominios.
card_allow_public_for_minutes = Permitir en todos los sitios web públicos durante { $time }
card_allow_public_always = { $where ->
    [this_computer] Permitir siempre en todos los sitios web públicos (solo en este equipo)
   *[unsaid] Permitir siempre en todos los sitios web públicos
 }
card_site_public_type_not_send = Ahí el Fonso puede escribir, pero no enviar nada.
card_site_public_chat_exception = En Slack, Discord y Telegram, el Fonso te seguirá preguntando antes de escribir.
card_chat_write_as_you = Ahí el Fonso puede escribir a cualquiera en tu nombre, también a tus otros Fonsos.
card_app_question = { $app ->
    [missing] { $fonso ->
        [missing] ¿Permitir que este Fonso use una aplicación sin nombre legible?
       *[other] ¿Permitir que { $fonso } use una aplicación sin nombre legible?
     }
   *[other] { $fonso ->
        [missing] ¿Permitir que este Fonso use la aplicación { $app }?
       *[other] ¿Permitir que { $fonso } use la aplicación { $app }?
     }
 }
card_app_signature_changed = La firma digital de esta aplicación ha cambiado desde que la autorizaste. Puede que ya no sea la misma aplicación.
card_app_access = El Fonso puede leer el contenido de esta aplicación y actuar en ella.
card_app_access_named = { $fonso ->
    [missing] Este Fonso
   *[other] { $fonso }
 } puede leer el contenido de esta aplicación y actuar en ella.
card_terminal_access = En un terminal, el Fonso puede ejecutar cualquier comando con los permisos de tu cuenta.
card_app_files_can_change = Otros programas pueden modificar los archivos de esta aplicación. Por eso, tu permiso termina cuando la aplicación se cierra.
card_shared_runtime = { $app ->
    [missing] En esta aplicación pueden ejecutarse distintas aplicaciones. Tu permiso vale para todas ellas.
   *[other] En { $app } pueden ejecutarse distintas aplicaciones. Tu permiso vale para todas ellas.
 }
card_allow_once = Permitir una vez
card_allow_until_closed = Permitir hasta que se cierre la aplicación
card_mouse_keyboard_question = { $fonso ->
    [missing] ¿Permitir que este Fonso use tu ratón y tu teclado?
   *[other] ¿Permitir que { $fonso } use tu ratón y tu teclado?
 }
card_mouse_keyboard_access = El Fonso puede traer cualquier aplicación al primer plano, escribir y mover tu puntero.
card_mouse_app_question = { $app ->
    [missing] { $fonso ->
        [missing] ¿Permitir que este Fonso use tu ratón en una aplicación sin nombre legible durante { $time }?
       *[other] ¿Permitir que { $fonso } use tu ratón en una aplicación sin nombre legible durante { $time }?
     }
   *[other] { $fonso ->
        [missing] ¿Permitir que este Fonso use tu ratón en { $app } durante { $time }?
       *[other] ¿Permitir que { $fonso } use tu ratón en { $app } durante { $time }?
     }
 }
card_mouse_app_front = { $app ->
    [missing] Esta aplicación puede pasar al primer plano.
   *[other] { $app } puede pasar al primer plano.
 }
card_mouse_stop = Para detener al Fonso, mueve el ratón o pulsa una tecla.
card_computer_for_minutes = Permitir usar todo el equipo durante { $time }
card_computer_for_minutes_detail = Incluye todas las aplicaciones, tu ratón y tu teclado.
card_computer_always = Permitir usar siempre todo el equipo, excepto los terminales
card_computer_always_detail = Incluye todas las demás aplicaciones, tu ratón y tu teclado.
card_computer_always_with_exceptions = Permitir usar siempre todo el equipo, con excepciones
card_computer_always_exceptions_detail = Incluye todas las aplicaciones, tu ratón y tu teclado. El Fonso te pedirá permiso cada vez que vaya a usar un terminal, Slack, Discord o Telegram.
card_login_capture_question = ¿Guardar en «{ -credential-vault }» tu sesión en { $site }?
card_login_new_window = Eres tú quien inicia sesión, en una ventana nueva del navegador.
card_login_may_sign_out = Después, algunos sitios web cierran tu sesión en tus otros navegadores.
card_login_windows_backup = En Windows, la carpeta temporal del inicio de sesión solo existe unos minutos. La copia de seguridad de Windows la excluye, pero en ese tiempo otros programas de copia de seguridad pueden copiarla junto con tu sesión.
card_login_copy_question = ¿Copiar tu sesión en { $site } al navegador del Fonso?
card_login_copy_access = { $fonso ->
    [missing] Este Fonso
   *[other] { $fonso }
 } podrá usar este sitio web como si fueras tú. No podrá leer las cookies en sí.
card_browser_forget_question = ¿Dar por cerrado el último navegador del Fonso para poder abrir uno nuevo?
card_browser_forget_recheck = Tras un reinicio, CortexKit no pudo confirmar que el último navegador se hubiera cerrado. Lo comprobará una vez más antes de darlo por cerrado.
card_browser_started = Inicio
card_browser_profiles_question = ¿Usar los perfiles del navegador de los Fonsos en su nueva ubicación?
card_browser_profiles_kept = { $count ->
    [1] Se conserva 1 perfil del navegador.
    [many] Se conservan { $count } de perfiles del navegador.
   *[other] Se conservan { $count } perfiles del navegador.
 }
