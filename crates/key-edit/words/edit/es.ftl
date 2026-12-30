# Labels on the saved key card and its edit page. “Replace” changes only the value, not the websites.
# The page also serves the saved login of a website: a user name with its password. [login] is for that, [key] for an API key.
# What is replaced there is the password. The whole saved thing is the login.
edit = Editar…
websites = Sitios web
key = { $kind ->
        [login] Contraseña
       *[key] Clave
    }
add = Añadir un sitio web…
remove = Quitar
cancel = Cancelar
save_websites = Guardar sitios web
replace = Reemplazar…
replace_key = { $kind ->
        [login] Reemplazar contraseña
       *[key] Reemplazar clave
    }
saved = Guardada
never_shown = La clave nunca se muestra.
# The same two beside the heading of a login’s password. They have lines of their own because some languages need other words there.
saved_password = Guardada
password_never_shown = La contraseña nunca se muestra.
current_websites = Sitios web guardados actualmente
# These titles may name the saved key. $name is a name chosen by the person, not a website or a value.
edit_named = Editar { $name }
edit_unnamed = { $kind ->
        [login] Editar acceso guardado
       *[key] Editar clave
    }
new_key = Nueva clave
new_password = Nueva contraseña
new_key_for = Nueva clave para { $name }
new_password_for = Nueva contraseña para { $name }
# The new value replaces the old one; $name is the computer's display name, supplied by the app.
goes_everywhere = Reemplaza a la anterior en todos tus equipos.
goes_here = Reemplaza a la anterior en ese equipo.
goes_named = Reemplaza a la anterior en { $name }.
# Websites added or removed by the current draft. A Fonso is a person, not software referred to as “it”.
sites_added = { $kind ->
        [login] Los Fonsos piden permiso antes de usar este acceso en un sitio nuevo.
       *[key] Los Fonsos piden permiso antes de usar la clave en un sitio nuevo.
    }
sites_removed = { $kind ->
        [login] Los Fonsos ya no pueden usar este acceso en los sitios que has quitado.
       *[key] Los Fonsos ya no pueden usar la clave en los sitios que has quitado.
    }
sites_removed_shared = { $kind ->
        [login] Los Fonsos ya no pueden usar este acceso en los sitios que has quitado. En los demás equipos se aplica cuando reciben el cambio.
       *[key] Los Fonsos ya no pueden usar la clave en los sitios que has quitado. En los demás equipos se aplica cuando reciben el cambio.
    }
question_too_long = Añade menos sitios web a la vez.
# Field errors, shown right under the address or value the person entered.
website_empty = Introduce un sitio web.
address_space = Quita los espacios y saltos de línea de la dirección.
address_https = Usa una dirección HTTPS.
address_user = No incluyas el nombre de usuario en la dirección.
address_question = Quita el signo de interrogación y lo que sigue.
address_fragment = Quita el signo # y lo que sigue.
address_form = Revisa la dirección del sitio web.
address_long = Esta dirección es demasiado larga.
address_star = Revisa dónde has puesto el asterisco.
address_public = Un asterisco no puede abarcar sitios que cualquiera puede registrar.
address_port = Revisa el número de puerto.
address_login_port = No incluyas el puerto en la dirección de este inicio de sesión.
address_use_name = Usa el nombre del sitio en lugar de su dirección IP.
address_number = Revisa la dirección IP.
address_number_refused = No se puede usar esta dirección IP.
address_twice = Este sitio ya está en la lista.
value_long = El valor nuevo es demasiado largo.
password_unsendable = La contraseña contiene un carácter que no se puede enviar.
# The old copy on another computer. $computer, $first and $second name computers, or stand for an unnamed computer.
another_computer = otro equipo
another_computer_start = Otro equipo
awaits = Cambiando… En espera de { $computer }.
behind_one = { $computer } aún tiene la anterior.
behind_two = { $first } y { $second } aún tienen la anterior.
behind_many = { NUMBER($count) } equipos aún tienen la anterior.
# The permission no longer covers everything this key can do. $sites is a list of addresses.
only_on = Solo en { $sites }
no_coverage = Ya no se aplica a ningún sitio
# A missing answer is not proof of failure or success. A changed notice is only for a known change.
changed = { $kind ->
        [login] Este acceso cambió. Revísalo antes de guardar.
       *[key] Esta clave cambió. Revísala antes de guardar.
    }
websites_stay = Tus cambios siguen en los campos de los sitios web.
value_stays = El valor nuevo sigue en el campo.
missing = { $kind ->
        [login] Este acceso ya no existe.
       *[key] Esta clave ya no existe.
    }
not_reached = La solicitud no llegó a la bóveda.
unclear = No está claro si se guardó el cambio. Compruébalo antes de volver a intentarlo.
left_unclear = No está claro si el cambio se guardó antes de salir.
# These refusals prove no change on this attempt. More vault reasons come from the shared cause words.
refused = «{ -credential-vault }» no pudo guardar el cambio. No cambió nada. Puedes volver a intentarlo.
last_website = { $kind ->
        [login] Un acceso guardado necesita al menos un sitio web.
       *[key] Una clave necesita al menos un sitio web.
    }
limits = La bóveda no pudo guardar tantos sitios o una dirección tan larga.
multi_host_off = { $kind ->
        [login] Esta bóveda no permite usar un acceso en varios sitios.
       *[key] Esta bóveda no permite usar una clave en varios sitios.
    }
basic_off = Esta bóveda no permite el inicio de sesión Basic para este cambio.
ports_off = { $kind ->
        [login] Esta bóveda no puede guardar un acceso para ese puerto o dirección IP.
       *[key] Esta bóveda no puede guardar una clave para ese puerto o dirección IP.
    }
home_elsewhere = { $kind ->
        [login] Cambia este acceso en el equipo que lo guarda.
       *[key] Cambia esta clave en el equipo que la guarda.
    }
home_incomplete = { $kind ->
        [login] { $computer ->
                [unnamed] Ese equipo aún no está listo para cambiar accesos guardados.
               *[other] El equipo { $computer } aún no está listo para cambiar accesos guardados.
            }
       *[key] { $computer ->
                [unnamed] Ese equipo aún no está listo para cambiar claves de API guardadas.
               *[other] { $computer } aún no está listo para cambiar claves de API guardadas.
            }
    }
update_phone = Actualiza Alfonso en este teléfono antes de volver a intentarlo.
not_paired = Este teléfono ya no está vinculado con el equipo.
pairing_unavailable = La bóveda no pudo verificar la vinculación de este teléfono.
not_attested = { $kind ->
        [login] Esta versión de Alfonso no puede cambiar accesos guardados desde un teléfono.
       *[key] Esta versión de Alfonso no puede cambiar claves desde un teléfono.
    }
sync_off = { $kind ->
        [login] { $computer ->
                [unnamed] Ese equipo no puede compartir en este momento los cambios en los accesos guardados.
               *[other] { $computer } no puede compartir en este momento los cambios en los accesos guardados.
            }
       *[key] { $computer ->
                [unnamed] Ese equipo no puede compartir en este momento los cambios en las claves de API guardadas.
               *[other] { $computer } no puede compartir en este momento los cambios en las claves de API guardadas.
            }
    }
no_connection = Sin conexión.
read_only = { $kind ->
        [login] Este teléfono no puede cambiar los accesos guardados en esta bóveda.
       *[key] Este teléfono no puede cambiar claves en esta bóveda.
    }
different_versions = { $kind ->
        [login] Elige qué copia quieres conservar antes de cambiar este acceso.
       *[key] Elige qué copia quieres conservar antes de cambiar esta clave.
    }

# These permissions and automations will use the replacement value. “At least” excludes any counts on other computers.
# For the combined lines, $count is permissions and $other_count is automations.
keeps_permissions = { $kind ->
        [login] { $count ->
                [one] { NUMBER($count) } permiso se mantiene y usa la nueva contraseña.
               *[other] { NUMBER($count) } permisos se mantienen y usan la nueva contraseña.
            }
       *[key] { $count ->
                [one] { NUMBER($count) } permiso se mantiene y usa la nueva clave.
               *[other] { NUMBER($count) } permisos se mantienen y usan la nueva clave.
            }
    }
keeps_automations = { $kind ->
        [login] { $count ->
                [one] { NUMBER($count) } automatización se mantiene y usa la nueva contraseña.
               *[other] { NUMBER($count) } automatizaciones se mantienen y usan la nueva contraseña.
            }
       *[key] { $count ->
                [one] { NUMBER($count) } automatización se mantiene y usa la nueva clave.
               *[other] { NUMBER($count) } automatizaciones se mantienen y usan la nueva clave.
            }
    }
keeps_both = { $kind ->
        [login] { $count ->
                [one] { NUMBER($count) } permiso
               *[other] { NUMBER($count) } permisos
            } y { $other_count ->
                [one] { NUMBER($other_count) } automatización
               *[other] { NUMBER($other_count) } automatizaciones
            } se mantienen y usan la nueva contraseña.
       *[key] { $count ->
                [one] { NUMBER($count) } permiso
               *[other] { NUMBER($count) } permisos
            } y { $other_count ->
                [one] { NUMBER($other_count) } automatización
               *[other] { NUMBER($other_count) } automatizaciones
            } se mantienen y usan la nueva clave.
    }
keeps_at_least_permissions = { $kind ->
        [login] { $count ->
                [one] Al menos { NUMBER($count) } permiso se mantiene y usa la nueva contraseña.
               *[other] Al menos { NUMBER($count) } permisos se mantienen y usan la nueva contraseña.
            }
       *[key] { $count ->
                [one] Al menos { NUMBER($count) } permiso se mantiene y usa la nueva clave.
               *[other] Al menos { NUMBER($count) } permisos se mantienen y usan la nueva clave.
            }
    }
keeps_at_least_automations = { $kind ->
        [login] { $count ->
                [one] Al menos { NUMBER($count) } automatización se mantiene y usa la nueva contraseña.
               *[other] Al menos { NUMBER($count) } automatizaciones se mantienen y usan la nueva contraseña.
            }
       *[key] { $count ->
                [one] Al menos { NUMBER($count) } automatización se mantiene y usa la nueva clave.
               *[other] Al menos { NUMBER($count) } automatizaciones se mantienen y usan la nueva clave.
            }
    }
keeps_at_least_both = { $kind ->
        [login] Al menos { $count ->
                [one] { NUMBER($count) } permiso
               *[other] { NUMBER($count) } permisos
            } y { $other_count ->
                [one] { NUMBER($other_count) } automatización
               *[other] { NUMBER($other_count) } automatizaciones
            } se mantienen y usan la nueva contraseña.
       *[key] Al menos { $count ->
                [one] { NUMBER($count) } permiso
               *[other] { NUMBER($count) } permisos
            } y { $other_count ->
                [one] { NUMBER($other_count) } automatización
               *[other] { NUMBER($other_count) } automatizaciones
            } se mantienen y usan la nueva clave.
    }
