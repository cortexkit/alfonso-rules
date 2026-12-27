app_too_old = Para esto hace falta una versión más reciente de Alfonso.
    .help = Actualiza Alfonso y vuelve a intentarlo.
approvals_unavailable = { $computer ->
        [here] En este momento no se puede aprobar nada. Tus permisos se quedan como están.
        [unnamed] En este momento no se puede aprobar nada en ese equipo. Tus permisos se quedan como están.
       *[other] En este momento no se puede aprobar nada en { $computer }. Tus permisos se quedan como están.
    }
database_open_to_others = { $folder ->
        [missing] Otras personas con una cuenta en el equipo pueden leer los datos de «{ -approvals }».
       *[other] Otras personas con una cuenta en el equipo pueden leer los datos de «{ -approvals }» en { $folder }.
    }
    .help = Cambia los permisos de la carpeta con estos datos para que solo tú puedas abrirla.
modules_unknown = «{ -approvals }» no pudo averiguar qué partes de CortexKit hay.
    .help = Vuelve a intentarlo en un momento.
never_started = «{ -approvals }» aún no se ha iniciado nunca, así que no hay nada que comprobar.
not_verified = No se ha cambiado nada, porque no se terminó de verificar que eres tú.
    .help = Vuelve a intentarlo.
permission_too_large = Este permiso no se puede confirmar. Es demasiado largo o ha reemplazado demasiados permisos anteriores.
    .help = Revócalo y vuelve a permitirlo con un alcance más limitado, si puedes.
permissions_expired = { $count ->
        [one] Un permiso para tus otros equipos caducó antes de poder enviarse.
        [many] { $count } de permisos para tus otros equipos caducaron antes de poder enviarse.
       *[other] { $count } permisos para tus otros equipos caducaron antes de poder enviarse.
    }
    .help = Asegúrate de que esos equipos estén conectados y vuelve a permitirlo cuando se te pregunte.
removals_waiting = { $count ->
        [one] Hace más de seis días que revocaste un permiso, pero «{ $module }» aún no lo ha confirmado. Hasta entonces, es posible que siga usando ese permiso.
        [many] Hace más de seis días que revocaste { $count } de permisos, pero «{ $module }» aún no ha confirmado la revocación de esos permisos. Hasta entonces, es posible que siga usándolos.
       *[other] Hace más de seis días que revocaste { $count } permisos, pero «{ $module }» aún no ha confirmado la revocación de esos permisos. Hasta entonces, es posible que siga usándolos.
    }
    .help = Inicia «{ $module }» o, si esa parte ya está en marcha, reiníciala. Si la desinstalaste, no tienes que hacer nada.
settings_unreadable = «{ -approvals }» no puede leer sus ajustes. Mientras siga así, también tendrás que verificar que eres tú en las aprobaciones cotidianas.
    .help = Revisa los ajustes de «{ -approvals }».
too_many_permissions = Son demasiados permisos para confirmarlos a la vez.
    .help = Elige menos.

a_worker_wants_to_change = Un agente auxiliar de { $lead } quiere modificar { $path }
a_worker_wants_to_change_in = Un agente auxiliar de { $lead } quiere modificar { $count ->
        [one] { $count } archivo o carpeta en { $folder }
        [many] { $count } de archivos o carpetas en { $folder }
       *[other] { $count } archivos o carpetas en { $folder }
    }
a_worker_wants_to_change_these = Un agente auxiliar de { $lead } quiere modificar { $count ->
        [one] { $count } archivo o carpeta: { $paths }
        [many] { $count } de archivos o carpetas: { $paths }
       *[other] { $count } archivos o carpetas: { $paths }
    }
a_worker_wants_to_change_unnamed_file = Un agente auxiliar de { $lead } quiere modificar un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
a_worker_wants_to_read = Un agente auxiliar de { $lead } quiere leer { $path }
a_worker_wants_to_read_in = Un agente auxiliar de { $lead } quiere leer { $count ->
        [one] { $count } archivo o carpeta en { $folder }
        [many] { $count } de archivos o carpetas en { $folder }
       *[other] { $count } archivos o carpetas en { $folder }
    }
a_worker_wants_to_read_these = Un agente auxiliar de { $lead } quiere leer { $count ->
        [one] { $count } archivo o carpeta: { $paths }
        [many] { $count } de archivos o carpetas: { $paths }
       *[other] { $count } archivos o carpetas: { $paths }
    }
a_worker_wants_to_read_unnamed_file = Un agente auxiliar de { $lead } quiere leer un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
a_worker_wants_to_run = Un agente auxiliar de { $lead } quiere ejecutar: { $command }
action = Acción
allow_changes_covered_for_worker = Hasta que termine este agente auxiliar, permitir modificar todo lo que figura en «Se aplica a»
allow_changes_for_worker = Hasta que termine este agente auxiliar, permitir modificar { $file }
allow_changes_in_for_worker = Hasta que termine este agente auxiliar, permitir modificar todo lo que hay en { $folder }
allow_commands_in_for_worker = Hasta que termine este agente auxiliar, permitir ejecutar comandos en { $folder }
allow_commands_like_for_worker = Hasta que termine este agente auxiliar, permitir ejecutar comandos como { $pattern }
allow_every_command_for_worker = Hasta que termine este agente auxiliar, permitir ejecutar cualquier comando
allow_once = Permitir una vez
allow_reading_covered_for_worker = Hasta que termine este agente auxiliar, permitir leer todo lo que figura en «Se aplica a»
allow_reading_for_worker = Hasta que termine este agente auxiliar, permitir leer { $file }
allow_reading_in_for_worker = Hasta que termine este agente auxiliar, permitir leer todo lo que hay en { $folder }
allow_this_command_for_worker = Hasta que termine este agente auxiliar, permitir ejecutar este comando
always_allow_changes = Permitir siempre modificar { $file }
always_allow_changes_covered = Permitir siempre modificar todo lo que figura en «Se aplica a»
always_allow_changes_in = Permitir siempre modificar todo lo que hay en { $folder }
always_allow_changes_to_everything_in = Permitir siempre modificar todo lo que hay en { $folder }
always_allow_commands_in = Permitir siempre ejecutar comandos en { $folder }
always_allow_commands_like = Permitir siempre ejecutar comandos como { $pattern }
always_allow_every_command = Permitir siempre ejecutar cualquier comando
always_allow_programs = Permitir siempre estos programas para este proyecto
always_allow_reading = Permitir siempre leer { $file }
always_allow_reading_covered = Permitir siempre leer todo lo que figura en «Se aplica a»
always_allow_reading_everything_in = Permitir siempre leer todo lo que hay en { $folder }
always_allow_reading_in = Permitir siempre leer todo lo que hay en { $folder }
always_allow_this_command = Permitir siempre ejecutar este comando
always_let_programs_run_outside = Permitir siempre ejecutar estos programas fuera del entorno aislado en este proyecto
changes_files = Modificar archivos
command = Comando
command_not_read_in_full = «{ -agent-foundational-toolkit }» no pudo leer todas las partes de este comando, así que el comando puede usar archivos que no se muestran aquí.
covers = Se aplica a
do_not_allow = No permitir
do_not_run = No ejecutar
everything = Todo
files_and_folders = Archivos y carpetas
folder = Carpeta
folder_and_everything = { $folder } y todo lo que hay dentro
fonso_note = Nota del Fonso
fonso_permission = Permiso para un Fonso
macos_permission = Permiso de macOS
paths = Archivos y carpetas
program_needs_folder = { $program } necesita el permiso de macOS para acceder a { $folder }
reads_files = Leer archivos
reason = Motivo
run_once = Ejecutar una vez
run_one_command_outside_sandbox = ¿Ejecutar un comando fuera del entorno aislado?
runs_command = Ejecutar un comando
runs_outside_sandbox = { $level ->
        [credentials] Se ejecuta fuera del entorno aislado «Solo credenciales», con acceso completo a tus credenciales y archivos.
        [strict] Se ejecuta fuera del entorno aislado «Estricto», con acceso completo a tus credenciales y archivos.
       *[standard] Se ejecuta fuera del entorno aislado «Estándar», con acceso completo a tus credenciales y archivos.
    }
runs_outside_sandbox_level = { $level ->
        [credentials] Se ejecuta fuera del entorno aislado «Solo credenciales», con acceso completo a tus credenciales y archivos.
        [strict] Se ejecuta fuera del entorno aislado «Estricto», con acceso completo a tus credenciales y archivos.
       *[standard] Se ejecuta fuera del entorno aislado «Estándar», con acceso completo a tus credenciales y archivos.
    }
session_permission = Permiso para un chat rápido
shell_command = Comando de shell
until_worker_ends_changes = Hasta que termine este agente auxiliar, permitir modificar { $file }
until_worker_ends_changes_covered = Hasta que termine este agente auxiliar, permitir modificar todo lo que figura en «Se aplica a»
until_worker_ends_changes_to_everything_in = Hasta que termine este agente auxiliar, permitir modificar todo lo que hay en { $folder }
until_worker_ends_reading = Hasta que termine este agente auxiliar, permitir leer { $file }
until_worker_ends_reading_covered = Hasta que termine este agente auxiliar, permitir leer todo lo que figura en «Se aplica a»
until_worker_ends_reading_everything_in = Hasta que termine este agente auxiliar, permitir leer todo lo que hay en { $folder }
wants_to_change = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere modificar { $path }
           *[other] { $asker } quiere modificar { $path }
        }
        [session] Un chat rápido quiere modificar { $path }
       *[unnamed] Un Fonso quiere modificar { $path }
    }
wants_to_change_in = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere modificar { $count ->
                [one] { $count } archivo o carpeta en { $folder }
                [many] { $count } de archivos o carpetas en { $folder }
               *[other] { $count } archivos o carpetas en { $folder }
            }
           *[other] { $asker } quiere modificar { $count ->
                [one] { $count } archivo o carpeta en { $folder }
                [many] { $count } de archivos o carpetas en { $folder }
               *[other] { $count } archivos o carpetas en { $folder }
            }
        }
        [session] Un chat rápido quiere modificar { $count ->
                [one] { $count } archivo o carpeta en { $folder }
                [many] { $count } de archivos o carpetas en { $folder }
               *[other] { $count } archivos o carpetas en { $folder }
            }
       *[unnamed] Un Fonso quiere modificar { $count ->
                [one] { $count } archivo o carpeta en { $folder }
                [many] { $count } de archivos o carpetas en { $folder }
               *[other] { $count } archivos o carpetas en { $folder }
            }
    }
wants_to_change_these = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere modificar { $count ->
                [one] { $count } archivo o carpeta: { $paths }
                [many] { $count } de archivos o carpetas: { $paths }
               *[other] { $count } archivos o carpetas: { $paths }
            }
           *[other] { $asker } quiere modificar { $count ->
                [one] { $count } archivo o carpeta: { $paths }
                [many] { $count } de archivos o carpetas: { $paths }
               *[other] { $count } archivos o carpetas: { $paths }
            }
        }
        [session] Un chat rápido quiere modificar { $count ->
                [one] { $count } archivo o carpeta: { $paths }
                [many] { $count } de archivos o carpetas: { $paths }
               *[other] { $count } archivos o carpetas: { $paths }
            }
       *[unnamed] Un Fonso quiere modificar { $count ->
                [one] { $count } archivo o carpeta: { $paths }
                [many] { $count } de archivos o carpetas: { $paths }
               *[other] { $count } archivos o carpetas: { $paths }
            }
    }
wants_to_change_unknown = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere modificar un archivo, pero no dijo cuál
           *[other] { $asker } quiere modificar un archivo, pero no dijo cuál
        }
        [session] Un chat rápido quiere modificar un archivo, pero no dijo cuál
       *[unnamed] Un Fonso quiere modificar un archivo, pero no dijo cuál
    }
wants_to_change_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere modificar un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
           *[other] { $asker } quiere modificar un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
        }
        [session] Un chat rápido quiere modificar un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
       *[unnamed] Un Fonso quiere modificar un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
    }
wants_to_read = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere leer { $path }
           *[other] { $asker } quiere leer { $path }
        }
        [session] Un chat rápido quiere leer { $path }
       *[unnamed] Un Fonso quiere leer { $path }
    }
wants_to_read_in = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere leer { $count ->
                [one] { $count } archivo o carpeta en { $folder }
                [many] { $count } de archivos o carpetas en { $folder }
               *[other] { $count } archivos o carpetas en { $folder }
            }
           *[other] { $asker } quiere leer { $count ->
                [one] { $count } archivo o carpeta en { $folder }
                [many] { $count } de archivos o carpetas en { $folder }
               *[other] { $count } archivos o carpetas en { $folder }
            }
        }
        [session] Un chat rápido quiere leer { $count ->
                [one] { $count } archivo o carpeta en { $folder }
                [many] { $count } de archivos o carpetas en { $folder }
               *[other] { $count } archivos o carpetas en { $folder }
            }
       *[unnamed] Un Fonso quiere leer { $count ->
                [one] { $count } archivo o carpeta en { $folder }
                [many] { $count } de archivos o carpetas en { $folder }
               *[other] { $count } archivos o carpetas en { $folder }
            }
    }
wants_to_read_these = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere leer { $count ->
                [one] { $count } archivo o carpeta: { $paths }
                [many] { $count } de archivos o carpetas: { $paths }
               *[other] { $count } archivos o carpetas: { $paths }
            }
           *[other] { $asker } quiere leer { $count ->
                [one] { $count } archivo o carpeta: { $paths }
                [many] { $count } de archivos o carpetas: { $paths }
               *[other] { $count } archivos o carpetas: { $paths }
            }
        }
        [session] Un chat rápido quiere leer { $count ->
                [one] { $count } archivo o carpeta: { $paths }
                [many] { $count } de archivos o carpetas: { $paths }
               *[other] { $count } archivos o carpetas: { $paths }
            }
       *[unnamed] Un Fonso quiere leer { $count ->
                [one] { $count } archivo o carpeta: { $paths }
                [many] { $count } de archivos o carpetas: { $paths }
               *[other] { $count } archivos o carpetas: { $paths }
            }
    }
wants_to_read_unknown = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere leer un archivo, pero no dijo cuál
           *[other] { $asker } quiere leer un archivo, pero no dijo cuál
        }
        [session] Un chat rápido quiere leer un archivo, pero no dijo cuál
       *[unnamed] Un Fonso quiere leer un archivo, pero no dijo cuál
    }
wants_to_read_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere leer un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
           *[other] { $asker } quiere leer un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
        }
        [session] Un chat rápido quiere leer un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
       *[unnamed] Un Fonso quiere leer un archivo, pero no dijo cuál. Permite esta solicitud solo si la esperabas.
    }
wants_to_run = { $who ->
        [named] { $asker ->
            [missing] Un Fonso quiere ejecutar: { $command }
           *[other] { $asker } quiere ejecutar: { $command }
        }
        [session] Un chat rápido quiere ejecutar: { $command }
       *[unnamed] Un Fonso quiere ejecutar: { $command }
    }
worker_permission = Permiso para un agente auxiliar
