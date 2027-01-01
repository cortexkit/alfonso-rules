question = ¿Quitar { $name } de tu cuenta?
for_whom = Para un equipo que perdiste, vendiste o regalaste.
added_on = Este equipo se añadió a tu cuenta con una autorización dada en «{ $by }».
added_elsewhere = Este equipo se añadió a tu cuenta con una autorización dada en otro dispositivo.

loses = Qué pierde
loses_place = Su lugar en tu cuenta
loses_connection = Su conexión con tus otros equipos y teléfonos

stays = Qué se queda en él
stays_files = Sus archivos, y las claves y contraseñas que se sincronizaron con él. Cámbialas después.
stays_backup = Si usaba tu copia de seguridad en la nube, es posible que aún pueda leer tus copias de seguridad.

fonsos_one = { $first }. Trabaja en ese equipo y ya no aparecerá en esta aplicación.
fonsos_two = { $first } y { $second }. Trabajan en ese equipo y ya no aparecerán en esta aplicación.
fonsos_three = { $first }, { $second } y { $third }. Trabajan en ese equipo y ya no aparecerán en esta aplicación.
fonsos_more = { $first }, { $second } y { NUMBER($count) } más. Trabajan en ese equipo y ya no aparecerán en esta aplicación.

lost = Se perderá si lo quitas

last_approver = Después de esto, ninguno de tus dispositivos podrá aprobar uno nuevo.
unreached = Tu cuenta no respondió, así que ahora no se puede quitar nada.
changed = Algo cambió en tu cuenta. Vuelve a leer los detalles.
too_late = Tardó demasiado, así que no se quitó nada. Todavía puedes hacerlo.
no_passcode = Este teléfono no tiene código, así que no puede verificar que eres tú. Configura antes uno en Ajustes.
no_screen_lock = Este teléfono no tiene bloqueo de pantalla, así que no puede verificar que eres tú. Configura antes uno en Ajustes.
remove = Quitar
keep = Conservar
try_again = Reintentar
close = Cerrar
done = Listo

removed_title = { $name } ya no está en tu cuenta
removed_text = Perdió la conexión con tus otros dispositivos.
removed_text_later = Perdió la conexión con tus otros dispositivos. Los que están apagados se enterarán cuando vuelvan a conectarse.

entry_title = Se quitó la conexión de { $name }
entry_text = Puede que su otra entrada siga en tu cuenta. Compruébalo con «ck account» en un equipo.
gone_title = { $name } ya no está en esta lista

unknown_title = No se sabe si se quitó { $name }
unknown_text = Tu cuenta no respondió. Inténtalo de nuevo: no se puede quitar dos veces.

refused_title = No se quitó { $name }
refused = Tu cuenta lo rechazó.
not_allowed_title = Este teléfono no puede quitarlo
not_allowed_text = Quita un teléfono desde uno de tus equipos.
too_many = Hubo demasiados intentos. Inténtalo de nuevo más tarde.
no_key = Este teléfono todavía no puede aprobar nada en tu cuenta.
phone_removed = Este teléfono se quitó de tu cuenta.

others = Otras conexiones
others_text = Alfonso en un equipo, o una versión anterior de CortexKit, puede tener su propia conexión en tu cuenta. Quita una solo si pertenecía a { $name }.
others_remove = Quitar…

keys = Cambia las claves y contraseñas que tenía
keys_text = Quien tenga el equipo quizá pueda usarlas. Cambia cada una en la empresa que te la dio y guarda la nueva en «Sesiones y claves de API».
keys_open = Abrir Sesiones y claves de API

keys_more = { NUMBER($count) } más
keys_incomplete = Puede que esta lista esté incompleta. Revisa también tus otros equipos.
list_open = Abrir la lista
list_title = Claves y contraseñas por cambiar
list_text = { $name } tenía estas. Quien tenga el equipo quizá pueda usarlas. Cambia cada una en la empresa que te la dio y guarda después la nueva en «Sesiones y claves de API».
list_delete = Eliminar esta lista

row_changed = Cambiada
row_open = Sin cambiar

left = { $count ->
    [one] { $count } clave o contraseña por cambiar
    [many] { $count } de claves y contraseñas por cambiar
   *[other] { $count } claves y contraseñas por cambiar
}
left_from = { $count ->
   *[other] Guardado en { $name }.
}

kind_api_key = Clave de API
kind_sign_in = Sesión
kind_fonso_key = Clave de API para los Fonsos
kind_login = Datos de acceso a un sitio web
kind_password_on = Contraseña en { $name }
kind_password = Contraseña en un equipo

offer = ¿Lo perdiste, lo vendiste o lo regalaste? Entonces quítalo también de tu cuenta. Así termina su conexión con tus otros dispositivos.
offer_button = Quitar de tu cuenta…
offer_unpaired = ¿Ya no tienes este equipo?
offer_unpaired_link = Quitarlo de tu cuenta…
