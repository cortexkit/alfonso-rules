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
always_let_programs_run_outside = Permitir siempre que estos programas se ejecuten en este proyecto fuera del entorno aislado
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

all_settings = «{ $module }»: todos los ajustes
also_in_worktrees = También en las copias de trabajo del proyecto
always_programs = Programas permitidos siempre
answer_allowed = Permitido
answer_always = Permitido siempre
answer_deleted = Eliminado
answer_for_a_day = Permitido durante un día
answer_for_an_hour = Permitido durante una hora
answer_for_this_run = Permitido para esta ejecución
answer_for_this_task = Permitido para esta tarea
answer_for_this_worker = Permitido hasta que termine este agente auxiliar
answer_in_part = Permitido en parte
answer_not_allowed = No permitido
answer_once = Permitido una vez
automation_version = Versión { $version } en { $computer }
back_to_version = Volver a la versión
can_change = Puede modificar: { $what }
can_change_label = Puede modificar
can_read = Puede leer: { $what }
can_read_label = Puede leer
can_send = Puede enviar: { $what }
can_send_label = Puede enviar
computers = Equipos
covers_fonso_only = Se aplica solo a este Fonso, no a sus agentes auxiliares
covers_workers = Se aplica al Fonso y a todos sus agentes auxiliares
for_a_day = Durante un día
for_an_hour = Durante una hora
history_change_files = { $count ->
    [one] Modificar { $count } archivo o carpeta
    [many] Modificar { $count } de archivos o carpetas
   *[other] Modificar { $count } archivos o carpetas
}
history_change_files_in = { $count ->
    [one] Modificar { $count } archivo o carpeta dentro de { $folder }
    [many] Modificar { $count } de archivos o carpetas dentro de { $folder }
   *[other] Modificar { $count } archivos o carpetas dentro de { $folder }
}
history_change_path = Modificar { $path }
history_change_service_settings = Modificar ajustes del servicio de CortexKit
history_change_settings = Modificar ajustes de «{ $module }»
history_change_settings_of_several = Modificar ajustes de { $modules }
history_change_unnamed_file = Modificar un archivo
history_deleted = Historial eliminado
history_give_program_more_access = Dar al programa «{ $program }» más acceso a la bóveda
history_install_automation = Instalar la automatización «{ $automation }»
history_install_package = Instalar { $package } v{ $version }
history_let_program_use_vault = Dejar que el programa nuevo «{ $program }» use la bóveda
history_permission = { $place ->
        [none] { $is ->
                [secret] Secreto «{ $subject }»
               *[named] { $subject }
            }
        [to] { $is ->
                [secret] Secreto «{ $subject }»
               *[named] { $subject }
            } { $resource ->
                [missing] (para un solo destinatario)
               *[other] (para { $resource })
            }
        [on] { $is ->
                [secret] Secreto «{ $subject }»
               *[named] { $subject }
            } { $resource ->
                [missing] (en un solo sitio web)
               *[other] (en { $resource })
            }
       *[in] { $is ->
                [secret] Secreto «{ $subject }»
               *[named] { $subject }
            } { $resource ->
                [missing] (en un solo lugar)
               *[other] ({ $resource })
            }
    }{ $what ->
        [nothing] .
        [named] : { $named }.
        [read] : leer.
        [change] : modificar.
        [send] : enviar.
        [read_change] : leer y modificar.
        [read_send] : leer y enviar.
        [change_send] : modificar y enviar.
        [all_three] : leer, modificar y enviar.
        [sent_only_to] { $places ->
                [missing] : solo se envía a ciertos destinos.
               *[other] : solo se envía a { $places }.
            }
        [sign_in_to] { $places ->
                [missing] : para iniciar sesión en ciertos sitios web.
               *[other] : para iniciar sesión en { $places }.
            }
       *[sudo_on] { $sudo_computer ->
                [missing] : para sudo en un equipo.
                [unnamed] : para sudo en un equipo.
               *[other] : para sudo en { $sudo_computer }.
            }
    } { $holder ->
        [fonso] { $who ->
                [missing] Para un Fonso
               *[other] Para { $who }
            }, { $computers ->
                [1] { $computer ->
                        [missing] en un equipo
                        [unnamed] en un equipo
                       *[other] en { $computer }
                    }
                [many] en { $computers } de equipos
               *[other] en { $computers } equipos
            }
        [fonso_and_workers] { $who ->
                [missing] Para un Fonso y todos sus agentes auxiliares
               *[other] Para { $who } y todos sus agentes auxiliares
            }, { $computers ->
                [1] { $computer ->
                        [missing] en un equipo
                        [unnamed] en un equipo
                       *[other] en { $computer }
                    }
                [many] en { $computers } de equipos
               *[other] en { $computers } equipos
            }
        [project] { $who ->
                [missing] Para un proyecto
               *[other] Para el proyecto «{ $who }»
            }, { $computers ->
                [1] { $computer ->
                        [missing] en un equipo
                        [unnamed] en un equipo
                       *[other] en { $computer }
                    }
                [many] en { $computers } de equipos
               *[other] en { $computers } equipos
            }
        [package] { $who ->
                [missing] Para un paquete
               *[other] Para el paquete «{ $who }»
            }, { $computers ->
                [1] { $computer ->
                        [missing] en un equipo
                        [unnamed] en un equipo
                       *[other] en { $computer }
                    }
                [many] en { $computers } de equipos
               *[other] en { $computers } equipos
            }
        [automation] { $who ->
                [missing] Para una automatización
               *[other] Para la automatización «{ $who }»
            }, { $computers ->
                [1] { $computer ->
                        [missing] en un equipo
                        [unnamed] en un equipo
                       *[other] en { $computer }
                    }
                [many] en { $computers } de equipos
               *[other] en { $computers } equipos
            }
       *[computer] { $computers ->
                [1] { $computer ->
                        [missing] Para un equipo entero
                        [unnamed] Para un equipo entero
                       *[other] Para todo el equipo { $computer }
                    }
                [many] Para { $computers } de equipos enteros
               *[other] Para { $computers } equipos enteros
            }
    }.
history_permissions = { $fonsos ->
        [missing] { $automations ->
            [missing] { $count ->
                [one] { $count } permiso
                [many] { $count } de permisos
               *[other] { $count } permisos
            }, { $computers ->
                [1] { $computer ->
                        [missing] en un equipo
                        [unnamed] en un equipo
                       *[other] en { $computer }
                    }
                [many] en { $computers } de equipos
               *[other] en { $computers } equipos
            }
           *[other] { $count ->
                [one] { $count } permiso
                [many] { $count } de permisos
               *[other] { $count } permisos
            } para { $automations ->
                [one] { $automations } automatización
                [many] { $automations } de automatizaciones
               *[other] { $automations } automatizaciones
            }, { $computers ->
                [1] { $computer ->
                        [missing] en un equipo
                        [unnamed] en un equipo
                       *[other] en { $computer }
                    }
                [many] en { $computers } de equipos
               *[other] en { $computers } equipos
            }
        }
       *[other] { $automations ->
            [missing] { $count ->
                [one] { $count } permiso
                [many] { $count } de permisos
               *[other] { $count } permisos
            } para { $fonsos ->
                [one] { $fonsos } Fonso
                [many] { $fonsos } de Fonsos
               *[other] { $fonsos } Fonsos
            }, { $computers ->
                [1] { $computer ->
                        [missing] en un equipo
                        [unnamed] en un equipo
                       *[other] en { $computer }
                    }
                [many] en { $computers } de equipos
               *[other] en { $computers } equipos
            }
           *[other] { $count ->
                [one] { $count } permiso
                [many] { $count } de permisos
               *[other] { $count } permisos
            } para { $fonsos ->
                [one] { $fonsos } Fonso
                [many] { $fonsos } de Fonsos
               *[other] { $fonsos } Fonsos
            } y { $automations ->
                [one] { $automations } automatización
                [many] { $automations } de automatizaciones
               *[other] { $automations } automatizaciones
            }, { $computers ->
                [1] { $computer ->
                        [missing] en un equipo
                        [unnamed] en un equipo
                       *[other] en { $computer }
                    }
                [many] en { $computers } de equipos
               *[other] en { $computers } equipos
            }
        }
    }
history_read_files = { $count ->
    [one] Leer { $count } archivo o carpeta
    [many] Leer { $count } de archivos o carpetas
   *[other] Leer { $count } archivos o carpetas
}
history_read_files_in = { $count ->
    [one] Leer { $count } archivo o carpeta dentro de { $folder }
    [many] Leer { $count } de archivos o carpetas dentro de { $folder }
   *[other] Leer { $count } archivos o carpetas dentro de { $folder }
}
history_read_path = Leer { $path }
history_read_unnamed_file = Leer un archivo
history_recovery_file = Crear un archivo de recuperación con llave de acceso para { $computer }
history_run_command = Ejecutar: { $command }
history_run_command_more = Ejecutar: { $command }…
history_run_outside_sandbox = Ejecutar un comando fuera del entorno aislado
history_sign_in_with = Iniciar sesión en { $places } con «{ $secret }»
history_use_secret = Usar «{ $secret }» para { $places }
history_use_secret_for_ssh = Usar «{ $secret }» para conectarse por SSH a { $user }@{ $host }
history_use_secret_for_sudo = Usar «{ $secret }» para sudo
history_use_secrets = { $count ->
        [one] Usar { $count } secreto guardado
        [many] Usar { $count } de secretos guardados
       *[other] Usar { $count } secretos guardados
    }
holder_computer = { $computer ->
    [missing] Este equipo
    [unnamed] Ese equipo
   *[other] { $computer }
}
how_long = Duración
may_read_category = Leer todos los secretos de «{ $category }»
may_read_entry = Leer «{ $entry }»
may_see_category = Ver qué secretos hay en «{ $category }», sin leer su contenido
may_see_entry = Ver que «{ $entry }» existe, sin leer su contenido
module_declares = { $module ->
        [missing] Lo que el módulo dice que necesita
       *[other] «{ $module }»: lo que el módulo dice que necesita
    }
named_in = { $subject } ({ $resource })
named_on = { $subject } (en { $resource })
named_secret = Secreto «{ $secret }»
named_to = { $subject } (para { $resource })
new_program = Programa nuevo
once = Una vez
program = «{ $module }»: programa { $program }
program_changed = «{ $module }»: su programa ha cambiado
project = Proyecto
reviewed_program = { $module ->
    [missing] El programa aprobado
   *[other] «{ $module }»: el programa aprobado
}
safety_level = Nivel de seguridad
sent_to = Solo se envía a { $places }
service_settings = { $module ->
        [missing] El servicio de CortexKit
       *[other] «{ $module }»: el servicio de CortexKit
    }
setting = Ajuste
setting_name = { $project ->
        [missing] «{ $module }»: { $setting }
       *[other] «{ $module }»: { $setting } (proyecto «{ $project }»)
    }
settings_file = Archivo de ajustes
settings_file_accepted = Aceptar { $file } en { $folder } tal como estaba entonces
settings_file_changes = Modificar { $file } en { $folder }
settings_file_deletion_accepted = Aceptar que { $file } se eliminó de { $folder }
settings_file_only = { $module ->
        [missing] Ha cambiado el archivo de ajustes, pero ningún ajuste
       *[other] «{ $module }»: ha cambiado el archivo de ajustes, pero ningún ajuste
    }
sign_in_with_this_login = Iniciar sesión con este acceso
until_revoked = Hasta que lo revoques
used_by_ssh_for = Lo usa SSH para { $user }@{ $host }:{ $port }
used_by_sudo_on = Lo usa sudo en { $computer }

# A program receives a saved password. Only the name of the password is shown.
arguments = Argumentos
history_use_secret_for_program = Usar «{ $secret }» para { $program }
no_arguments = ninguno
program_file = Archivo real del programa
program_path = Programa
used_by_program_on = Lo usa { $program } en { $computer }
warning = Advertencia
what_for = Para qué
a_permission_in = un permiso en «{ $module }»
about = Se refiere a
all_computers = Todos los equipos
and_more = y { $count } más
answer_allowed_again = Permitido de nuevo
answer_removed = Quitado
answer_revoked = Revocado
by_ability_off = Desactivación de la capacidad
by_ability_reduced = Reducción de las opciones de la capacidad
by_command_line = Uso de la línea de comandos
history_allowed = Permitido
history_denial_given = Se estableció un «No permitir»
allowed_with = Permitido por
set_with = Establecido por
counts_on = Se aplica en
by_plugin_on = Activación del complemento
by_server_added = Adición del servidor de herramientas
by_rule_added = Adición de la regla
by_ability_on = Activación de la capacidad
by_ability_widened = Ampliación de las opciones de la capacidad
by_ability_changed = Cambio de las opciones de las capacidades
by_command = Un comando (no se sabe quién lo ejecutó)
by_plugin_off = Desactivación del complemento
by_plugin_only_read = Selección de «Solo lectura»
by_plugin_read_and_write = Selección de «Lectura y escritura»
by_server = Eliminación del servidor de herramientas
by_server_change = Aceptación de un cambio en el servidor de herramientas
do_not_allow_rule = No permitir
every_fonso = Todos los Fonsos
everyone_in = Todos en «{ $project }»
history_denial_removed = Se quitó un «No permitir»
history_denials_lifted = { $count ->
    [1] Se retiró un «No permitir» en todos los equipos
    [many] Se retiraron { $count } de reglas «No permitir» en todos los equipos
   *[other] Se retiraron { $count } reglas «No permitir» en todos los equipos
}
history_revoked = Revocado
kept_by = Guardado por
module_name = { $module }
no_longer_counts = Ya no se aplica
permission = Permiso
removed_on = Quitado en
removed_with = Quitado por
revoke_only_here = { $computer ->
    [here] Puede que esto también se aplique en tus otros equipos. Esta versión de CortexKit solo puede revocarlo en este equipo.
    [unnamed] Puede que esto también se aplique en tus otros equipos. La versión de CortexKit de ese equipo solo puede revocarlo allí.
   *[other] Puede que esto también se aplique en tus otros equipos. La versión de CortexKit de { $computer } solo puede revocarlo allí.
}
revoked_on = Revocado en
revoked_with = Revocado por
stopped_by_a_denial = Ahora no tiene efecto: lo impide un «No permitir».
this_computer = { $computer ->
    [here] Este equipo
    [unnamed] Ese equipo
   *[other] { $computer }
}
you = Tú

recovery_transfer = Clave de recuperación para otro equipo
give_recovery_key_question = ¿Dar la clave de recuperación de { $sender } a { $receiver }?
recovery_transfer_from = De
recovery_transfer_to = A
computer_with_id = { $computer } ({ $id })
recovery_transfer_opens = Qué abre la clave
recovery_key_opens = Cualquier copia de seguridad en la nube o copia de una bóveda que esté protegida por esta clave, incluidas las claves que contiene y que se guardan en un solo equipo.
recovery_transfer_later = Más adelante
recovery_key_stays = Aunque quites el equipo { $receiver }, no podrás retirarle la clave
give_recovery_key = Dar la clave de recuperación
decline = Rechazar
