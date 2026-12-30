bubblewrap_blocked = { $computer ->
        [here] Linux no permite que bubblewrap funcione en este equipo. Los comandos de los Fonsos están menos protegidos aquí.
        [unnamed] Linux no permite que bubblewrap funcione en ese equipo. Los comandos de los Fonsos están menos protegidos allí.
       *[other] Linux no permite que bubblewrap funcione en { $computer }. Los comandos de los Fonsos están menos protegidos allí.
    }
    .short = Los comandos están menos protegidos

bubblewrap_install_apt = Los comandos de los Fonsos necesitan bubblewrap para estar mejor protegidos.
    .help = Instala bubblewrap con apt.

bubblewrap_install_dnf = Los comandos de los Fonsos necesitan bubblewrap para estar mejor protegidos.
    .help = Instala bubblewrap con dnf.

bubblewrap_missing = { $computer ->
        [here] Los comandos de los Fonsos están menos protegidos en este equipo. Falta el programa bubblewrap.
        [unnamed] Los comandos de los Fonsos están menos protegidos en ese equipo. Falta el programa bubblewrap.
       *[other] Los comandos de los Fonsos están menos protegidos en { $computer }. Falta el programa bubblewrap.
    }
    .short = Los comandos están menos protegidos
    .help = Instala el paquete bubblewrap y deja que CortexKit vuelva a comprobar su estado.

bubblewrap_needs_ubuntu_setup = { $computer ->
        [here] Los comandos de los Fonsos están menos protegidos en este equipo. Ubuntu necesita ajustes adicionales para bubblewrap.
        [unnamed] Los comandos de los Fonsos están menos protegidos en ese equipo. Ubuntu necesita ajustes adicionales para bubblewrap.
       *[other] Los comandos de los Fonsos están menos protegidos en { $computer }. Ubuntu necesita ajustes adicionales para bubblewrap.
    }
    .short = Los comandos están menos protegidos
    .help = Instala bubblewrap y carga las reglas que Ubuntu proporciona para este programa.

bubblewrap_needs_update = { $computer ->
        [here] Los comandos de los Fonsos están menos protegidos en este equipo. La versión de bubblewrap es demasiado antigua.
        [unnamed] Los comandos de los Fonsos están menos protegidos en ese equipo. La versión de bubblewrap es demasiado antigua.
       *[other] Los comandos de los Fonsos están menos protegidos en { $computer }. La versión de bubblewrap es demasiado antigua.
    }
    .short = Los comandos están menos protegidos
    .help = { $computer ->
        [here] Una versión principal más reciente del sistema Linux de este equipo debería incluir un bubblewrap más nuevo. Hasta entonces, puedes seguir usando CortexKit tal como está.
        [unnamed] Una versión principal más reciente del sistema Linux de ese equipo debería incluir un bubblewrap más nuevo. Hasta entonces, puedes seguir usando CortexKit tal como está.
       *[other] Una versión principal más reciente del sistema Linux de { $computer } debería incluir un bubblewrap más nuevo. Hasta entonces, puedes seguir usando CortexKit tal como está.
    }

call_graph_late = «{ -agent-foundational-toolkit }» lleva más de una hora sin tener lista la información sobre qué funciones llaman a otras. Los archivos y los comandos funcionan, pero las búsquedas de esas llamadas pueden quedar incompletas.
    .short = Pueden faltar resultados al buscar llamadas entre funciones

card_check_moved = El ajuste para verificar que eres tú antes de una aprobación está ahora en «{ -approvals }». «{ -agent-foundational-toolkit }» ya no lee approvals.card_check.
    .short = Verificación de identidad ahora en «{ -approvals }»

chat_busy = El historial para deshacer cambios de este chat está en uso.
    .help = Vuelve a intentarlo en un minuto.

command_lookup_unconfirmed = «{ -agent-foundational-toolkit }» no sabe si este comando sigue en marcha, así que no envió ninguna orden para detenerlo.
    .short = No se pudo confirmar el estado del comando
    .help = Consulta el estado del comando.

command_message_check = «{ -agent-foundational-toolkit }» está comprobando si se perdió un mensaje sobre un comando en marcha. No tienes que hacer nada.
    .short = Comprobando si se perdió un mensaje de un comando

command_message_missed = Puede que «{ -agent-foundational-toolkit }» no haya recibido un mensaje sobre un comando. El comando no se ve afectado: consulta su salida directamente.
    .short = Puede faltar un mensaje sobre el comando

command_record_gone = { $computer ->
        [here] Este comando no aparece en la lista de aquí.
        [unnamed] Este comando no aparece en la lista de ese equipo.
       *[other] Este comando no aparece en la lista de { $computer }.
    }
    .help = Actualiza la lista de comandos.

command_results_delayed = «{ -agent-foundational-toolkit }» no puede entregar ahora algunos resultados de los comandos en segundo plano. Los archivos y los comandos funcionan. Sigue intentando entregarlos sin que tengas que hacer nada.
    .short = Algunos resultados de comandos se retrasan

command_stop_unconfirmed = «{ -agent-foundational-toolkit }» no pudo confirmar que el comando se haya detenido.
    .help = Comprueba el estado del comando antes de volver a intentarlo.

data_folder_unusable = «{ -agent-foundational-toolkit }» no puede iniciarse porque no puede usar su carpeta de datos.
    .help = Comprueba que el disco esté disponible y que no esté protegido contra escritura.

data_format_file_unreadable = { $path ->
        [missing] «{ -agent-foundational-toolkit }» no puede leer el archivo que indica el formato de los datos, así que no puede iniciarse.
       *[other] «{ -agent-foundational-toolkit }» no puede leer el archivo { $path }, que indica el formato de los datos, así que no puede iniciarse.
    }
    .short = No se inicia: no se puede leer el formato de los datos
    .help = Envíanos un informe para que podamos revisarlo.

data_format_needs_update = Los datos guardados necesitan una versión más reciente de «{ -agent-foundational-toolkit }».
    .help = Actualiza «{ -agent-foundational-toolkit }».

database_damaged = «{ -agent-foundational-toolkit }» no puede editar archivos ni ejecutar comandos porque su base de datos está dañada.
    .short = No puede editar archivos ni ejecutar comandos
    .help = Deja que CortexKit compruebe su estado. Te dirá qué hacer.

database_part_damaged = Una parte de la base de datos de «{ -agent-foundational-toolkit }» está dañada, así que es posible que se rechacen algunos cambios o comandos.
    .short = Es posible que se rechacen algunos cambios o comandos
    .help = Deja que CortexKit compruebe su estado. Te dirá qué hacer.

disk_almost_full = Solo quedan { $free } libres en el disco que guarda los datos de «{ -agent-foundational-toolkit }».
    .help = Libera algo de espacio.

disk_check_unavailable = «{ -agent-foundational-toolkit }» no pudo comprobar cuánto espacio queda libre en su disco.

first_check_pending = «{ -agent-foundational-toolkit }» funciona, pero su primera comprobación aún no ha terminado.
    .help = Vuelve a mirar dentro de unos minutos.

first_settings_wait_for_approval = «{ -agent-foundational-toolkit }» te está esperando: revisa y aprueba sus ajustes en CortexKit para que se inicien sus herramientas.
    .short = Aprueba los ajustes para iniciar las herramientas

github_bot_unconfirmed = Los Fonsos no pueden escribir en GitHub en nombre de tu bot por ahora, porque «{ -service-connections }» no puede confirmar el bot. Las demás funciones de «{ -agent-foundational-toolkit }» no se ven afectadas.
    .short = Los Fonsos no pueden escribir como tu bot de GitHub

head_landlock_unavailable = Tus Fonsos no pueden ejecutar comandos por sí mismos con el nivel de aislamiento elegido. El entorno aislado necesita Linux 5.13 o posterior con Landlock activado.
    .short = Los Fonsos no pueden ejecutar comandos con ese nivel

head_sandbox_needs_landlock = Los comandos propios de tus Fonsos se ejecutan sin un entorno aislado porque Landlock no está disponible. El entorno aislado necesita Linux 5.13 o posterior con Landlock activado.
    .short = Los comandos de los Fonsos se ejecutan sin aislamiento

index_from_newer_version = Un índice de búsqueda se creó con una versión más reciente de «{ -agent-foundational-toolkit }».
    .help = Actualiza «{ -agent-foundational-toolkit }».

index_update_failed = { $projects ->
        [0] «{ -agent-foundational-toolkit }» no pudo actualizar los índices de búsqueda de algunos proyectos. Los archivos y los comandos funcionan, pero las búsquedas allí pueden tardar más u omitir los cambios más recientes.
        [1] «{ -agent-foundational-toolkit }» no pudo actualizar el índice de búsqueda de un proyecto. Los archivos y los comandos funcionan, pero las búsquedas allí pueden tardar más u omitir los cambios más recientes.
       *[other] «{ -agent-foundational-toolkit }» no pudo actualizar los índices de búsqueda de { $projects } proyectos. Los archivos y los comandos funcionan, pero las búsquedas allí pueden tardar más u omitir los cambios más recientes.
    }
    .short = Algunas búsquedas en proyectos pueden omitir cambios

indexes_preparing = «{ -agent-foundational-toolkit }» está preparando los índices de búsqueda de tus proyectos. Mientras tanto, puedes seguir usando sus herramientas.

landlock_unavailable = { $computer ->
        [here] Los agentes auxiliares no pueden ejecutar comandos en este equipo. El entorno aislado de «{ -agent-foundational-toolkit }» necesita Linux 5.13 o posterior con Landlock activado.
        [unnamed] Los agentes auxiliares no pueden ejecutar comandos en ese equipo. El entorno aislado de «{ -agent-foundational-toolkit }» necesita Linux 5.13 o posterior con Landlock activado.
       *[other] Los agentes auxiliares no pueden ejecutar comandos en { $computer }. El entorno aislado de «{ -agent-foundational-toolkit }» necesita Linux 5.13 o posterior con Landlock activado.
    }
    .short = Los agentes auxiliares no pueden ejecutar comandos

meaning_engine_missing = La búsqueda por significado está desactivada porque «{ $module }» no está instalado. La búsqueda de texto sigue funcionando.
    .help = Instala «{ $module }».

meaning_graphics_unsupported = { $computer ->
        [here] La búsqueda por significado está desactivada porque los gráficos de este equipo no son compatibles. La búsqueda de texto sigue funcionando.
        [unnamed] La búsqueda por significado está desactivada porque los gráficos de ese equipo no son compatibles. La búsqueda de texto sigue funcionando.
       *[other] La búsqueda por significado está desactivada porque los gráficos de { $computer } no son compatibles. La búsqueda de texto sigue funcionando.
    }
    .short = Solo está disponible la búsqueda de texto

meaning_index_late = «{ -agent-foundational-toolkit }» lleva más de una hora sin tener lista la búsqueda por significado. Los archivos y los comandos funcionan, pero las búsquedas pueden tardar más o encontrar menos resultados.
    .short = La búsqueda por significado aún no está lista

meaning_model_missing = La búsqueda por significado está desactivada porque el modelo { $model } no está instalado. La búsqueda de texto sigue funcionando.
    .help = Descarga el modelo ({ $download }).

page_file_closed = { $file ->
        [missing] «{ -agent-foundational-toolkit }» no puede abrir el archivo de la página porque tus reglas de acceso no lo permiten.
       *[other] «{ -agent-foundational-toolkit }» no puede abrir { $file } porque tus reglas de acceso no lo permiten.
    }
    .short = Las reglas de acceso bloquean el archivo de la página

page_file_missing = { $file ->
        [missing] No se encontró el archivo de la página.
       *[other] No se encontró el archivo de la página { $file }.
    }
    .help = Comprueba que el archivo seleccionado exista.

page_file_unconfirmed = { $file ->
        [missing] «{ -agent-foundational-toolkit }» no pudo averiguar por qué no pudo leer el archivo de la página.
       *[other] «{ -agent-foundational-toolkit }» no pudo averiguar por qué no pudo leer { $file }.
    }
    .short = No se sabe por qué no se puede leer el archivo
    .help = Comprueba que el archivo esté disponible.

page_too_big = La página supera los { $limit } y no se puede mostrar.

permission_gone = Este permiso guardado ya no aparece en la lista.
    .help = Actualiza la lista de permisos.

plugin_needs_update = El complemento { $plugin } es más antiguo que la versión instalada de «{ -agent-foundational-toolkit }». Ya no puede editar archivos ni ejecutar comandos.
    .short = Actualiza { $plugin } para editar archivos o ejecutar comandos
    .help = Actualiza el complemento.

sandbox_sockets_open = Un comando puede acceder a tus claves de API guardadas y a tus contraseñas, y también a los archivos propios de CortexKit, porque puede iniciar programas fuera de sus límites.
    .short = Los comandos pueden acceder a claves y contraseñas guardadas

sandbox_sockets_restricted = Los comandos aún pueden cambiar la mayoría de tus archivos y leer los archivos propios de CortexKit. No pueden usar Docker, tu agente SSH ni otros programas externos al proyecto.
    .short = Los comandos aún tienen acceso a muchos archivos

saved_folder_moved = «{ -agent-foundational-toolkit }» ya no actualiza el índice de búsqueda de una carpeta guardada porque esa carpeta ahora apunta a otro lugar. Puede seguir creando índices de otras carpetas.
    .short = El índice de una carpeta movida ya no se actualiza

saved_keys_memory_unsupported = { $computer ->
        [here] Los Fonsos no pueden usar claves de API guardadas en este equipo porque este sistema Linux no puede impedir que los programas lean la memoria de otros programas.
        [unnamed] Los Fonsos no pueden usar claves de API guardadas en ese equipo porque su sistema Linux no puede impedir que los programas lean la memoria de otros programas.
       *[other] Los Fonsos no pueden usar claves de API guardadas en { $computer } porque su sistema Linux no puede impedir que los programas lean la memoria de otros programas.
    }
    .short = Claves guardadas bloqueadas: protección de memoria no disponible

saved_keys_need_memory_protection = { $computer ->
        [here] Los Fonsos no pueden usar claves de API guardadas en este equipo porque Linux permite que los programas lean la memoria de otros programas.
        [unnamed] Los Fonsos no pueden usar claves de API guardadas en ese equipo porque Linux permite que los programas lean la memoria de otros programas.
       *[other] Los Fonsos no pueden usar claves de API guardadas en { $computer } porque Linux permite que los programas lean la memoria de otros programas.
    }
    .short = Claves guardadas bloqueadas: protección de memoria desactivada
    .help = Usa este comando para impedir que los programas lean la memoria de otros programas.

search_paused_disk_full = El disco está lleno. «{ -agent-foundational-toolkit }» funciona, pero la búsqueda puede omitir los cambios más recientes hasta que haya espacio libre.
    .short = Disco lleno: la búsqueda puede omitir cambios

service_setup_unfinished = «{ -agent-foundational-toolkit }» no puede iniciar sus herramientas porque no ha terminado de configurarse con el servicio de CortexKit. Sigue intentándolo sin que tengas que hacer nada.
    .short = Las herramientas no se inician hasta terminar la configuración

service_too_old = Algunas funciones de «{ -agent-foundational-toolkit }» necesitan una versión más reciente de CortexKit. Los archivos, la búsqueda y los comandos funcionan.
    .short = Algunas herramientas necesitan un CortexKit más reciente
    .help = Actualiza CortexKit.

settings_disagree = «{ -agent-foundational-toolkit }» no puede iniciarse porque sus ajustes no coinciden con los de CortexKit.
    .short = No se inicia: los ajustes no coinciden
    .help = Revisa sus ajustes y después actualiza CortexKit.

settings_file_could_not_read = { $path ->
        [missing] «{ -agent-foundational-toolkit }» no pudo leer su archivo de ajustes.
       *[other] «{ -agent-foundational-toolkit }» no pudo leer su archivo de ajustes { $path }.
    }
    .help = Comprueba que el archivo esté disponible y que se pueda leer.

settings_file_not_utf8 = { $path ->
        [missing] El archivo de ajustes no está guardado en el formato de texto UTF-8.
       *[other] El archivo de ajustes { $path } no está guardado en el formato de texto UTF-8.
    }
    .help = Guarda el archivo como UTF-8.

settings_file_too_large = { $path ->
        [missing] El archivo de ajustes es demasiado grande para poder leerlo.
       *[other] El archivo de ajustes { $path } es demasiado grande para poder leerlo.
    }
    .help = Reduce el tamaño del archivo.

settings_file_unusable = «{ -agent-foundational-toolkit }» no puede usar su archivo de ajustes. Está usando los ajustes predeterminados y puede aplicar restricciones más estrictas.
    .short = Se usan los ajustes predeterminados
    .help = Comprueba qué ajustes no se pudieron leer.

settings_invalid_jsonc = { $path ->
        [missing] El archivo de ajustes de «{ -agent-foundational-toolkit }» tiene un error de escritura.
       *[other] El archivo de ajustes { $path } tiene un error de escritura.
    }
    .help = { $line ->
        [missing] Busca una coma, unas comillas, un corchete o una llave que falten.
       *[other] Cerca de la línea { $line }, busca una coma, unas comillas, un corchete o una llave que falten.
    }

settings_retired_keys = El archivo de ajustes de «{ -agent-foundational-toolkit }» usa nombres de ajustes antiguos.
    .help = Deja que CortexKit cambie esos nombres.

settings_skipped = «{ -agent-foundational-toolkit }» omite algunos ajustes de su archivo porque no puede usarlos. Los demás funcionan.
    .short = Se han omitido algunos ajustes
    .help = Revisa los ajustes omitidos.

settings_wait_for_approval = Los nuevos ajustes de «{ -agent-foundational-toolkit }» esperan tu aprobación. Mientras tanto, se usan los últimos que aprobaste.
    .short = Nuevos ajustes pendientes de aprobación

starting = «{ -agent-foundational-toolkit }» se está iniciando. Sus herramientas aún no están listas.

stop_not_allowed_here = { $computer ->
        [here] Desde aquí puedes ver los comandos, pero no detenerlos.
        [unnamed] Así puedes ver los comandos de ese equipo, pero no detenerlos.
       *[other] Así puedes ver los comandos de { $computer }, pero no detenerlos.
    }

text_index_late = «{ -agent-foundational-toolkit }» lleva más de una hora sin tener listo el índice de búsqueda de texto. Los archivos y los comandos funcionan, pero la búsqueda puede tardar más o encontrar menos resultados.
    .short = La búsqueda de texto puede quedar incompleta

too_busy_to_check = «{ -agent-foundational-toolkit }» funciona, pero ahora está demasiado ocupado para comprobar su estado.
    .help = Vuelve a mirar dentro de unos minutos.

tools_not_ready = «{ -agent-foundational-toolkit }» no pudo preparar sus herramientas.
    .help = Reinicia «{ -agent-foundational-toolkit }». Si eso no ayuda, deja que CortexKit compruebe su estado.

undo_history_exists = El chat que iba a recibir el historial para deshacer cambios ya tiene uno propio.

undo_history_of_another_fonso = El historial para deshacer cambios no se puede copiar de un Fonso a otro.

undo_history_unconfirmed = «{ -agent-foundational-toolkit }» no pudo confirmar que se haya copiado el historial para deshacer cambios.
    .help = Comprueba si puedes deshacer cambios en el nuevo chat antes de volver a intentarlo.

windows_sandbox_launcher_invalid = «{ -agent-foundational-toolkit }» no pudo verificar el programa { $program } que inicia el entorno aislado de Windows.
    .help = Vuelve a instalar «{ -agent-foundational-toolkit }».

windows_sandbox_launcher_missing = Falta el programa { $program } que inicia el entorno aislado de Windows.
    .help = Vuelve a instalar «{ -agent-foundational-toolkit }».

windows_sandbox_needs_shell = El entorno aislado de Windows necesita PowerShell 7 o Git Bash.
    .help = Instala PowerShell 7 con este comando o instala Git Bash.

windows_sandbox_needs_update = El entorno aislado necesita Windows 11 con las últimas actualizaciones.
    .help = Ejecuta Windows Update y reinicia el equipo.

local_secret_allow_hour = Permitir durante una hora

local_secret_allow_hours = { $hours ->
        [1] Permitir durante una hora
        [many] Permitir durante { $hours } de horas
       *[other] Permitir durante { $hours } horas
    }
local_secret_allow_once = Permitir una vez
local_secret_allow_session = Permitir hasta que termine este chat
local_secret_command = Comando
local_secret_decline = Rechazar
local_secret_expects = Resultado que espera el Fonso
local_secret_folder = Carpeta
local_secret_git_fetch_prompt = ¿Permitir que Git descargue datos de { $repository } con tus datos de acceso guardados?
local_secret_git_fetch_title = ¿Permitir descargar con Git?
local_secret_git_how = Cómo funciona
local_secret_git_push_prompt = ¿Permitir que Git suba cambios a { $repository } con tus datos de acceso guardados?
local_secret_git_push_title = ¿Permitir subir cambios con Git?
local_secret_git_token = Git nunca ve tus datos de acceso. «{ -agent-foundational-toolkit }» solo los añade a las solicitudes enviadas a { $host }.
local_secret_purpose = El Fonso dice
local_secret_send = Enviar
local_secret_ssh_allows = Qué autorizas al aceptar
local_secret_ssh_passphrase = Contraseña de la clave SSH { $file }
local_secret_ssh_passphrase_prompt = «{ -agent-foundational-toolkit }» recibe la contraseña y desbloquea con ella la clave SSH. Ni el Fonso ni el programa SSH ven nunca la contraseña. Después de iniciar sesión, el Fonso puede ejecutar cualquier comando en { $host } como { $user }.
local_secret_ssh_passphrase_title = ¿Escribir la contraseña de la clave SSH { $file } para iniciar sesión en { $user }@{ $host }?
local_secret_ssh_prompt = ¿Iniciar sesión en { $user }@{ $host } con tu clave SSH?
local_secret_ssh_shell = Después de iniciar sesión, el Fonso puede ejecutar cualquier comando en { $host } como { $user }.
local_secret_ssh_title = ¿Permitir el inicio de sesión por SSH?
local_secret_sudo_password = Contraseña de { $user } en { $computer }
local_secret_sudo_prompt = Se ejecuta como administrador y fuera del entorno aislado, con acceso completo a todo el equipo. La contraseña solo se usa para este comando y el Fonso nunca la ve.
local_secret_sudo_title = ¿Escribir la contraseña para ejecutar un comando como administrador en { $computer }?
local_secret_undoable = ¿Se puede deshacer, según el Fonso?
local_secret_undoable_no = No
local_secret_undoable_unknown = El Fonso no lo sabe
local_secret_undoable_yes = Sí
sandbox_escape_agent_writable = Se te pide permiso cada vez porque un Fonso podría modificar un programa que este comando pueda iniciar.

permission_bash = Este comando necesita tu permiso.
permission_macos_steps = En «Ajustes del Sistema» → «Privacidad y seguridad» → «Archivos y carpetas», permite que { $program } acceda a esta carpeta y vuelve a intentarlo.
permission_read_file = Solo se aplica a la lectura de este archivo.
permission_read_tree = Se aplica a la lectura de todo lo que hay en esta carpeta y sus subcarpetas, excepto las ubicaciones que siempre están bloqueadas, como los accesos guardados.
permission_remote_read = { $agent }, en { $computer }, quiere leer archivos de { $folder }.
permission_remote_write = { $agent }, en { $computer }, quiere leer y modificar archivos de { $folder }.
permission_write_file = Solo se aplica a la lectura y modificación de este archivo.
permission_write_tree = Se aplica a la lectura y modificación de todo lo que hay en esta carpeta y sus subcarpetas, excepto las ubicaciones que siempre están bloqueadas, como los accesos guardados.

permission_row_programs = Ejecución permitida fuera del entorno aislado: { $programs }
permission_row_programs_with_checkouts = Ejecución permitida fuera del entorno aislado: { $programs }. También en estas copias de trabajo: { $checkouts }
permission_row_read_file = leer el archivo { $file }
permission_row_read_tree = leer archivos en { $folder }
permission_row_remote_read = { $agent } en { $computer }, solo lectura
permission_row_remote_write = { $agent } en { $computer }, lectura y modificación
permission_row_write_file = leer y modificar el archivo { $file }
permission_row_write_tree = leer y modificar archivos en { $folder }

only_this_program_runs_outside = Solo este programa se ejecuta fuera del entorno aislado. El resto del comando se queda dentro.
program_door_can_change_whole_login = «{ $program }» puede modificar todo lo que tu cuenta de usuario puede modificar.
program_door_can_open_any_folder = «{ $program }» puede dar a un comando acceso a cualquier carpeta de este equipo.
program_door_pin_changed = «{ $program }» ha cambiado desde que lo permitiste.
program_door_runs_project_code = «{ $program }» ejecuta archivos de este proyecto. Con «Permitir siempre», un Fonso puede ejecutar cualquier cosa fuera del entorno aislado a través de ese programa.
program_door_runs_project_files = «{ $program }» ejecuta archivos de este proyecto.
sudo_consent_dont_run = No ejecutar
sudo_consent_fingerprint = El comando obtiene acceso completo a todo el equipo. Después de tu sí, tu Mac te pedirá en su propia pantalla la huella o la contraseña.
sudo_consent_full_access = El comando obtiene acceso completo a todo el equipo.
sudo_consent_run_once = Ejecutar una vez
sudo_consent_title = ¿Ejecutar un comando como administrador en { $computer }?
