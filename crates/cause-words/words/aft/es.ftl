local_secret_allow_hours = { $hours ->
        [1] Permitir durante una hora
        [many] Permitir durante { $hours } de horas
       *[other] Permitir durante { $hours } horas
    }
local_secret_allow_once = Permitir una vez
local_secret_allow_session = Permitir para este chat
local_secret_command = Comando
local_secret_decline = Rechazar
local_secret_expects = Resultado que espera el Fonso
local_secret_folder = Carpeta
local_secret_git_fetch_prompt = ¿Permitir que Git descargue datos de { $repository } con tu sesión guardada?
local_secret_git_fetch_title = ¿Permitir descargar con Git?
local_secret_git_how = Cómo funciona
local_secret_git_push_prompt = ¿Permitir que Git suba cambios a { $repository } con tu sesión guardada?
local_secret_git_push_title = ¿Permitir subir cambios con Git?
local_secret_git_token = Git nunca ve el token de tu sesión. «{ -agent-foundational-toolkit }» añade tu sesión guardada solo a las solicitudes de red enviadas a { $host }.
local_secret_purpose = El Fonso dice
local_secret_send = Enviar
local_secret_ssh_allows = Qué permite
local_secret_ssh_passphrase = Contraseña de la clave SSH { $file }
local_secret_ssh_passphrase_prompt = «{ -agent-foundational-toolkit }» recibe la contraseña y desbloquea con ella la clave SSH. El programa SSH nunca ve la contraseña. Después de iniciar sesión, el Fonso puede ejecutar cualquier comando en { $host } como { $user }.
local_secret_ssh_passphrase_title = ¿Escribir la contraseña de la clave SSH { $file } para iniciar sesión en { $user }@{ $host }?
local_secret_ssh_prompt = ¿Iniciar sesión en { $user }@{ $host } con tu clave SSH?
local_secret_ssh_shell = Después de iniciar sesión, el Fonso puede ejecutar cualquier comando en { $host } como { $user }.
local_secret_ssh_title = ¿Permitir el inicio de sesión por SSH?
local_secret_sudo_password = Contraseña de { $user } en { $computer }
local_secret_sudo_prompt = Se ejecuta como administrador y fuera del entorno aislado, con acceso completo a todo el equipo.
local_secret_sudo_title = ¿Escribir la contraseña para ejecutar un comando como administrador en { $computer }?
local_secret_undoable = ¿Se puede deshacer, según el Fonso?
local_secret_undoable_no = No
local_secret_undoable_unknown = El Fonso no lo sabe
local_secret_undoable_yes = Sí
permission_bash = Este comando necesita tu permiso.
permission_macos_steps = En «Ajustes del Sistema» → «Privacidad y seguridad» → «Archivos y carpetas», permite que { $program } acceda a esta carpeta y vuelve a intentarlo.
permission_read_file = Solo se aplica a la lectura de este archivo.
permission_read_tree = Se aplica a la lectura de todo lo que hay en esta carpeta, excepto los lugares que siempre están cerrados, como los accesos guardados.
permission_remote_read = { $agent }, en { $computer }, quiere leer archivos de { $folder }.
permission_remote_write = { $agent }, en { $computer }, quiere leer y modificar archivos de { $folder }.
permission_write_file = Solo se aplica a la lectura y modificación de este archivo.
permission_write_tree = Se aplica a la lectura y modificación de todo lo que hay en esta carpeta, excepto los lugares que siempre están cerrados, como los accesos guardados.

permission_row_programs = Pueden ejecutarse fuera del entorno aislado: { $programs }
permission_row_programs_with_checkouts = Pueden ejecutarse fuera del entorno aislado: { $programs }. También en estas copias de trabajo: { $checkouts }
permission_row_read_file = leer el archivo { $file }
permission_row_read_tree = leer archivos en { $folder }
permission_row_remote_read = { $agent } en { $computer }
permission_row_remote_write = { $agent } en { $computer }
permission_row_write_file = leer y modificar el archivo { $file }
permission_row_write_tree = leer y modificar archivos en { $folder }
