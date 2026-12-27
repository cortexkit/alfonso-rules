### The historical spelling of an automation exists only in English, so both spellings read the same here.

check_command_did = { $count ->
    [one] Consulta del estado de { $count } comando
    [many] Consulta del estado de { $count } de comandos
   *[other] Consulta del estado de { $count } comandos
}
check_command_now = { $thing ->
    [missing] Consultando el estado de un comando
   *[other] Consultando el estado del comando: { $thing }
}
list_folder_did = { $count ->
    [one] Listado del contenido de { $count } carpeta
    [many] Listado del contenido de { $count } de carpetas
   *[other] Listado del contenido de { $count } carpetas
}
list_folder_now = { $thing ->
    [missing] Leyendo una carpeta
   *[other] Leyendo { $thing }
}
read_file_did = { $count ->
    [one] { $count } archivo leído
    [many] { $count } de archivos leídos
   *[other] { $count } archivos leídos
}
read_file_now = { $thing ->
    [missing] Leyendo un archivo
   *[other] Leyendo { $thing }
}
read_issue_did = { $count ->
    [one] { $count } issue leído
    [many] { $count } de issues leídos
   *[other] { $count } issues leídos
}
read_issue_now = { $thing ->
    [missing] Leyendo un issue
   *[other] Leyendo { $thing }
}
read_pull_request_did = { $count ->
    [one] { $count } pull request leído
    [many] { $count } de pull requests leídos
   *[other] { $count } pull requests leídos
}
read_pull_request_now = { $thing ->
    [missing] Leyendo un pull request
   *[other] Leyendo { $thing }
}
search_did = { $count ->
    [one] { $count } búsqueda
    [many] { $count } de búsquedas
   *[other] { $count } búsquedas
}
search_now = { $thing ->
    [missing] Buscando
   *[other] Buscando { $thing }
}
stop_command_did = { $count ->
    [one] { $count } comando detenido
    [many] { $count } de comandos detenidos
   *[other] { $count } comandos detenidos
}
stop_command_now = { $thing ->
    [missing] Deteniendo un comando
   *[other] Deteniendo { $thing }
}
try_read_file_did = { $count ->
    [one] Se intentó leer { $count } archivo
    [many] Se intentó leer { $count } de archivos
   *[other] Se intentó leer { $count } archivos
}
try_read_file_now = { $thing ->
    [missing] Leyendo un archivo
   *[other] Leyendo { $thing }
}
try_stop_command_did = { $count ->
    [one] Se intentó detener { $count } comando
    [many] Se intentó detener { $count } de comandos
   *[other] Se intentó detener { $count } comandos
}
try_stop_command_now = { $thing ->
    [missing] Deteniendo un comando
   *[other] Deteniendo { $thing }
}
wait_command_did = { $count ->
    [one] Espera de { $count } comando
    [many] Espera de { $count } de comandos
   *[other] Espera de { $count } comandos
}
wait_command_now = { $thing ->
    [missing] Esperando a un comando
   *[other] Esperando a { $thing }
}
change_automation_did = { $count ->
    [one] { $count } automatización modificada
    [many] { $count } de automatizaciones modificadas
   *[other] { $count } automatizaciones modificadas
}
change_automation_now = { $thing ->
    [missing] Modificando una automatización
   *[other] Modificando { $thing }
}
check_automation_did = { $count ->
    [one] Automatizaciones comprobadas
    [many] Automatizaciones comprobadas { $count } de veces
   *[other] Automatizaciones comprobadas { $count } veces
}
check_automation_now = { $thing ->
    [missing] Comprobando automatizaciones
   *[other] Comprobando automatizaciones: { $thing }
}
preview_automation_did = { $count ->
    [one] { $count } automatización previsualizada
    [many] { $count } de automatizaciones previsualizadas
   *[other] { $count } automatizaciones previsualizadas
}
preview_automation_now = { $thing ->
    [missing] Previsualizando una automatización
   *[other] Previsualizando { $thing }
}
run_program_did = { $count ->
    [one] { $count } programa ejecutado
    [many] { $count } de programas ejecutados
   *[other] { $count } programas ejecutados
}
run_program_now = { $thing ->
    [missing] Ejecutando un programa
   *[other] Ejecutando { $thing }
}
read_result_did = { $count ->
    [one] { $count } parte de un resultado leída
    [many] { $count } de partes de resultados leídas
   *[other] { $count } partes de resultados leídas
}
read_result_now = { $thing ->
    [missing] Leyendo otra parte de un resultado
   *[other] Leyendo { $thing }
}
search_code_did = { $count ->
    [one] Búsqueda en el código
    [many] { $count } de búsquedas en el código
   *[other] { $count } búsquedas en el código
}
search_code_now = { $thing ->
    [missing] Buscando en el código
   *[other] Buscando en el código: { $thing }
}
search_web_did = { $count ->
    [one] Búsqueda en la web
    [many] { $count } de búsquedas en la web
   *[other] { $count } búsquedas en la web
}
search_web_now = { $thing ->
    [missing] Buscando en la web
   *[other] Buscando en la web: { $thing }
}
