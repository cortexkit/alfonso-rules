answer_empty = La respuesta está vacía.
    .help = Escribe algo o elige una de las respuestas.
answer_without_pictures = La respuesta a esta pregunta no puede llevar imágenes.
    .help = Envíala sin ellas.
app_mixes_up_skills = Hay dos habilidades con el mismo nombre y esta aplicación no puede distinguir a cuál te refieres.
    .help = Actualiza la aplicación.
app_repeated_wrongly = La aplicación envió esto dos veces con contenido distinto.
    .help = Vuelve a intentarlo.
app_too_old_for_change = Esta aplicación es demasiado antigua para este cambio.
    .help = Actualiza la aplicación y vuelve a intentarlo.
asker_gone = El trabajo que preguntó esto ha terminado, así que tu respuesta ya no puede llegarle.
    .help = Si todavía importa, díselo al Fonso en su chat.
automation_being_set_up = Esta automatización todavía se está configurando.
    .help = Vuelve a mirar en un momento.
automation_change_open = Tu cambio está guardado, pero la automatización aún no está configurada.
    .help = Vuelve a mirar en un momento.
automation_conflict = Una automatización está en pausa porque dos de sus versiones se contradicen.
automation_needs_own_change = Esta automatización no se puede activar junto con otros cambios.
    .help = Actívala primero y cambia después lo demás.
automation_not_installed = { $computer ->
        [here] Esta automatización no está instalada en este equipo.
        [unnamed] Esta automatización no está instalada en ese equipo.
       *[other] Esta automatización no está instalada en { $computer }.
    }
    .help = Primero, instálala.
automation_not_possible_here = { $computer ->
        [here] Esta automatización no puede funcionar en este equipo porque falta algo que necesita.
        [unnamed] Esta automatización no puede funcionar en ese equipo porque falta algo que necesita.
       *[other] Esta automatización no puede funcionar en { $computer } porque falta algo que necesita.
    }
automation_refused = No se pudo activar esta automatización.
background_work_failing = Algunos trabajos que «{ -agent-coordination }» hace con regularidad en segundo plano fallan una y otra vez. Se volverá a intentar automáticamente.
    .help = Si sigue así, deja que { -cortexkit } se revise a sí mismo.
bus_unreachable = «{ -agent-coordination }» no puede conectar con el { -message-bus }, así que es posible que las aplicaciones y tus otros equipos muestren algo antiguo.
    .help = Si sigue así, deja que { -cortexkit } se revise a sí mismo.
change_not_confirmed = Se respondió que no a «Verifica que eres tú».
change_not_made = No se pudo conectar con una parte de { -cortexkit }, así que no se cambió nada.
    .help = Vuelve a intentarlo.
change_unknown = Aún no se sabe si este cambio se hizo.
    .help = Mira otra vez en un minuto, antes de volver a intentarlo.
chat_already_here = Uno de estos chats ya se había importado.
    .help = Déjalo fuera y vuelve a intentarlo.
chat_module_unusable = «{ $module }» tiene permiso para mirar tus chats, pero en este no puede hacerlo, así que el chat no empezó.
    .help = Actualiza «{ $module }» o desactívalo.
chat_state_unreadable = Los mensajes para un Fonso esperan porque su programa no indica si está ocupado. Se conservan.
chat_was_replaced = Este Fonso siguió en otro chat, así que no se cambió nada.
    .help = Vuelve a intentarlo.
computer_starts_nothing = { $computer ->
        [here] Otro de tus equipos sustituyó a este, así que aquí no se inicia nada.
        [unnamed] Otro de tus equipos sustituyó a ese equipo, así que allí no se inicia nada.
       *[other] Otro de tus equipos sustituyó a { $computer }, así que allí no se inicia nada.
    }
    .help = { $computer ->
        [here] Usa tus Fonsos en el otro equipo o conserva este como un equipo nuevo.
        [unnamed] Usa tus Fonsos en el otro equipo o conserva el sustituido como un equipo nuevo.
       *[other] Usa tus Fonsos en el otro equipo o conserva { $computer } como un equipo nuevo.
    }
confirmation_not_ready = Aún no se puede mostrar «Verifica que eres tú».
    .help = Vuelve a intentarlo en un momento.
data_check_unfinished = «{ -agent-coordination }» no pudo terminar de comprobar sus datos. Eso no significa que tengan algún problema.
delivery_not_possible = El Fonso no puede recibir esto de esa forma.
    .help = Elige otra forma.
file_changed_meanwhile = Este archivo cambió mientras se abría.
    .help = Vuelve a abrirlo.
file_not_picture = Una respuesta solo puede llevar imágenes.
    .help = Elige una imagen PNG, JPEG, GIF o WebP.
file_too_large = Este archivo ocupa más de { $most }.
    .help = Elige uno más pequeño.
finished_work_waiting = Hay tareas terminadas que esperan a que se registren. Sus resultados se conservan.
first_message_unknown = Aún no se sabe si tu primer mensaje llegó.
    .help = Mira en un minuto si el chat rápido está ahí, antes de volver a enviarlo.
folder_not_approved = { $folder ->
        [missing] Esta carpeta no está aprobada para el proyecto.
       *[other] La carpeta { $folder } no está aprobada para el proyecto.
    }
    .help = Apruébala en el proyecto o elige otra.
folder_not_found = { $folder ->
        [missing] Esta carpeta no está.
       *[other] La carpeta { $folder } no está.
    }
    .help = Elige otra.
folder_not_readable = { $folder ->
        [missing] No se puede abrir esta carpeta.
       *[other] No se puede abrir la carpeta { $folder }.
    }
    .help = { $computer ->
        [here] Si este equipo pregunta si { -cortexkit } puede abrirla, permítelo. Después, vuelve a intentarlo.
        [unnamed] Si ese equipo pregunta si { -cortexkit } puede abrirla, permítelo allí. Después, vuelve a intentarlo.
       *[other] Si { $computer } pregunta si { -cortexkit } puede abrirla, permítelo allí. Después, vuelve a intentarlo.
    }
folder_too_broad = Esto es todo tu disco o toda tu carpeta personal.
    .help = Elige una carpeta que esté dentro.
fonso_archived = { $fonso ->
        [unnamed] Este Fonso está archivado.
       *[other] El Fonso { $fonso } está archivado.
    }
    .help = Primero, recupera el Fonso.
fonso_data_moving = Este Fonso se está trasladando a otro equipo.
    .help = Vuelve a intentarlo en unos segundos.
fonso_gone = { $computer ->
        [here] Este Fonso ya no está en este equipo.
        [unnamed] Este Fonso ya no está en ese equipo.
       *[other] Este Fonso ya no está en { $computer }.
    }
fonso_has_reports = Otros Fonsos todavía dependen de este.
    .help = Primero, haz que dependan de otro.
fonso_moved_away = Este Fonso se ha trasladado a otro equipo.
    .help = Haz el cambio allí.
fonso_moving = { $fonso ->
        [unnamed] Este Fonso se está trasladando a otro equipo.
       *[other] { $fonso } se está trasladando a otro equipo.
    }
    .help = Haz el cambio después del traslado.
fonso_on_other_computer = { $on ->
        [missing] { $fonso ->
                [unnamed] Este Fonso funciona en otro equipo.
               *[other] { $fonso } funciona en otro equipo.
            }
        [unnamed] { $fonso ->
                [unnamed] Este Fonso funciona en otro equipo.
               *[other] { $fonso } funciona en otro equipo.
            }
       *[other] { $fonso ->
                [unnamed] Este Fonso funciona en { $on }.
               *[other] { $fonso } funciona en { $on }.
            }
    }
    .help = Cámbialo allí.
fonso_still_starting = { $fonso ->
        [unnamed] Este Fonso todavía se está preparando.
       *[other] { $fonso } todavía se está preparando.
    }
    .help = Vuelve a intentarlo cuando haya empezado.
form_incomplete = En este formulario faltan respuestas o hay alguna que no encaja.
    .help = Vuelve a mirarlas.
health_outdated = El estado de «{ -agent-coordination }» no se actualiza desde hace un rato, así que es posible que ya no sea correcto.
hire_chat_not_started = No se pudo iniciar el chat.
    .help = { $again ->
        [by_itself] Se volverá a intentar automáticamente.
       *[other] Jubila este Fonso y contrata uno nuevo.
    }
hire_choices_open = En esta tarjeta todavía queda algo por elegir.
    .help = Elígelo y aprueba después la contratación.
hire_first_message_unsent = El chat empezó, pero no se pudo enviar su primer mensaje.
    .help = { $again ->
        [by_itself] Se volverá a intentar automáticamente.
       *[other] Jubila este Fonso y contrata uno nuevo.
    }
hire_folder_left_project = La carpeta en la que empieza este Fonso ya no pertenece a su proyecto.
    .help = { $again ->
        [by_itself] Vuelve a añadirla al proyecto. Después se volverá a intentar automáticamente.
       *[other] Vuelve a añadirla al proyecto. Después, jubila este Fonso y contrata uno nuevo.
    }
hire_folder_missing = La carpeta en la que empieza este Fonso ya no está.
    .help = { $again ->
        [by_itself] Devuélvela a su sitio. Después se volverá a intentar automáticamente.
       *[other] Jubila este Fonso y contrata uno nuevo con otra carpeta.
    }
hire_folder_not_approved = La carpeta en la que empieza este Fonso no está aprobada para su proyecto.
    .help = { $again ->
        [by_itself] Apruébala en el proyecto. Después se volverá a intentar automáticamente.
       *[other] Apruébala en el proyecto. Después, jubila este Fonso y contrata uno nuevo.
    }
hire_install_changed = Lo que instala esta «persona» ha cambiado, así que no se contrató a nadie.
    .help = Pide que te vuelvan a proponer la contratación para ver qué hay de nuevo.
hire_install_expired = Esta contratación esperó demasiado, así que no se contrató a nadie.
    .help = Pide que te la vuelvan a proponer.
hire_install_refused = No se pudo instalar esta «persona», así que no se contrató a nadie.
hire_model_not_offered = { $computer ->
        [here] El modelo de este Fonso ya no está disponible en este equipo.
        [unnamed] El modelo de este Fonso ya no está disponible en ese equipo.
       *[other] El modelo de este Fonso ya no está disponible en { $computer }.
    }
    .help = { $again ->
        [by_itself] Se volverá a intentar automáticamente. Si el modelo no va a volver, jubila este Fonso y contrata uno nuevo con otro modelo.
       *[other] Jubila este Fonso y contrata uno nuevo con otro modelo.
    }
hire_own_folder_unavailable = No se puede abrir la carpeta propia de este Fonso.
    .help = { $again ->
        [by_itself] Comprueba que el disco funcione y que quede espacio libre. El inicio se volverá a intentar automáticamente.
       *[other] Comprueba que el disco funcione y que quede espacio libre. Después, jubila este Fonso y contrata uno nuevo.
    }
hire_persona_changed = Esta «persona» cambió después de proponerse la contratación, así que no se contrató a nadie.
    .help = Pide que te la vuelvan a proponer para ver la versión nueva.
hire_persona_not_allowed = No se puede contratar un Fonso con esta «persona».
    .help = Elige una de { -cortexkit }.
hire_persona_not_ready = La «persona» de este Fonso aún no está lista.
    .help = { $again ->
        [by_itself] Se volverá a intentar automáticamente.
       *[other] Jubila este Fonso y contrata uno nuevo.
    }
hire_place_not_possible = Aquí no se puede contratar un Fonso como este.
    .help = Elige otro proyecto u otro espacio de trabajo.
hire_program_busy = El programa con el que funciona el chat de este Fonso está ocupado.
    .help = { $again ->
        [by_itself] Se volverá a intentar automáticamente.
       *[other] Jubila este Fonso y contrata uno nuevo.
    }
hire_program_too_old = El programa con el que funciona el chat de este Fonso no puede empezar chats nuevos.
    .help = { $again ->
        [by_itself] Instala las actualizaciones. Después se volverá a intentar automáticamente.
       *[other] Instala las actualizaciones. Después, jubila este Fonso y contrata uno nuevo.
    }
hire_program_unreachable = El programa con el que funciona el chat de este Fonso no responde.
    .help = { $again ->
        [by_itself] Comprueba que el programa esté en marcha. El inicio se volverá a intentar automáticamente.
       *[other] Jubila este Fonso y contrata uno nuevo.
    }
hire_proposal_closed = Esta propuesta ya no está abierta.
hire_publisher_unconfirmed = Esta «persona» trae habilidades de un editor que aún no has confirmado, así que no se contrató a nadie.
    .help = Primero, instala tú la «persona» para poder ver esas habilidades.
hire_workspace_folder_elsewhere = { $computer ->
        [here] La carpeta del espacio de trabajo no está en este equipo.
        [unnamed] La carpeta del espacio de trabajo no está en ese equipo.
       *[other] La carpeta del espacio de trabajo no está en { $computer }.
    }
    .help = { $computer ->
        [here] { $again ->
                [by_itself] Elige una carpeta que esté en este equipo. Después se volverá a intentar automáticamente.
               *[other] Elige una carpeta que esté en este equipo. Después, jubila este Fonso y contrata uno nuevo.
            }
        [unnamed] { $again ->
                [by_itself] Elige una carpeta que esté en ese equipo. Después se volverá a intentar automáticamente.
               *[other] Elige una carpeta que esté en ese equipo. Después, jubila este Fonso y contrata uno nuevo.
            }
       *[other] { $again ->
                [by_itself] Elige una carpeta que esté en { $computer }. Después se volverá a intentar automáticamente.
               *[other] Elige una carpeta que esté en { $computer }. Después, jubila este Fonso y contrata uno nuevo.
            }
    }
hire_workspace_folder_not_approved = La carpeta del espacio de trabajo aún no está aprobada.
    .help = { $again ->
        [by_itself] Apruébala en el espacio de trabajo. Después se volverá a intentar automáticamente.
       *[other] Apruébala en el espacio de trabajo. Después, jubila este Fonso y contrata uno nuevo.
    }
hire_workspace_without_folder = El espacio de trabajo aún no tiene carpeta.
    .help = { $again ->
        [by_itself] Elige una para el espacio de trabajo. Después se volverá a intentar automáticamente.
       *[other] Elige una para el espacio de trabajo. Después, jubila este Fonso y contrata uno nuevo.
    }
import_cannot_repeat = Volver a intentarlo no sirve para la importación de este chat.
    .help = Empieza una importación nueva para él.
import_chat_too_new = Este chat viene de una versión de su programa que { -cortexkit } aún no puede leer.
    .help = Actualiza { -cortexkit } y vuelve a intentarlo.
import_chat_unreadable = No se pudo convertir este chat, así que no se creó nada para él.
import_copy_changed = Este chat cambió después de comprobarse, así que su importación se detuvo.
    .help = Empieza una importación nueva para él.
import_gone = Esta importación ya no existe.
    .help = Vuelve a mirar tus importaciones.
import_main_fonso_gone = El Fonso del que iba a depender este chat está jubilado.
    .help = Vuelve a importar el chat.
import_not_enough_space = No hay suficiente espacio libre para convertir este chat.
    .help = Libera espacio y vuelve a intentarlo.
import_not_stopped = La importación de este chat no se ha detenido, así que no hay nada que reintentar.
import_old_folder = Este chat aún no puede empezar en su carpeta nueva porque su programa todavía busca la antigua.
    .help = Actualiza { -cortexkit } y vuelve a intentarlo.
import_persona_missing = { $computer ->
        [here] La «persona» de este Fonso no está instalada en este equipo.
        [unnamed] La «persona» de este Fonso no está instalada en ese equipo.
       *[other] La «persona» de este Fonso no está instalada en { $computer }.
    }
    .help = Instálala y vuelve a intentarlo. El Fonso y el chat se quedan como están.
import_persona_needs_choices = La «persona» de este Fonso te pide elegir opciones, así que aún no se ha creado nada para este chat.
    .help = Primero, instala tú la «persona» y vuelve a intentarlo.
import_persona_not_installed = No se pudo instalar la «persona» de este Fonso, así que aún no se ha creado nada para este chat.
    .help = Comprueba la conexión a internet y vuelve a intentarlo.
import_persona_refused = Una parte de { -cortexkit } rechazó la «persona» de este Fonso, así que aún no se ha creado nada para este chat.
    .help = Vuelve a intentarlo. Si la importación se detiene otra vez, actualiza { -cortexkit }.
import_program_missing = { $computer ->
        [here] El programa del que viene este chat no está instalado en este equipo.
        [unnamed] El programa del que viene este chat no está instalado en ese equipo.
       *[other] El programa del que viene este chat no está instalado en { $computer }.
    }
    .help = Instálalo y vuelve a intentarlo.
import_project_memories_stopped = No se pudieron traer los recuerdos y las notas de este proyecto.
import_publisher_unconfirmed = La «persona» de este Fonso trae habilidades de un editor que no has confirmado, así que aún no se ha creado nada para este chat.
    .help = Primero, instala tú la «persona» para poder ver esas habilidades. Después, vuelve a intentarlo.
import_running = Ya hay una importación en marcha.
    .help = Espera a que termine y vuelve a intentarlo.
import_stopped = La importación de este chat se detuvo.
import_stopped_early = La importación se detuvo antes de crear un Fonso para este chat.
    .help = Vuelve a intentarlo.
import_stopped_for_good = La importación de este chat se detuvo después de crear su Fonso y no puede seguir.
    .help = Jubila ese Fonso y vuelve a importar el chat.
import_summaries_stopped = La importación se detuvo mientras copiaba los resúmenes de este chat.
    .help = Vuelve a intentarlo. La importación sigue donde se quedó, con el mismo Fonso.
import_undo_history_stopped = La importación se detuvo mientras copiaba el historial para deshacer cambios de este chat.
    .help = Vuelve a intentarlo. La importación sigue donde se quedó, con el mismo Fonso.
import_waits_for_main_fonso = Este chat espera al responsable de su proyecto, cuya importación se detuvo.
    .help = Primero, vuelve a intentar esa importación.
internal_fault = «{ -agent-coordination }» tiene un fallo interno y ahora mismo no puede hacerlo todo.
    .help = Reinicia «{ -agent-coordination }».
item_not_available = { $computer ->
        [here] Ahora mismo nada en este equipo ofrece esto.
        [unnamed] Ahora mismo nada en ese equipo ofrece esto.
       *[other] Ahora mismo nada en { $computer } ofrece esto.
    }
meeting_not_started = Esta reunión aún no ha empezado.
    .help = Empieza automáticamente cuando haya suficientes miembros.
messages_waiting = Los mensajes importantes para tus Fonsos están esperando más de lo normal. Se conservan.
model_not_offered = { $computer ->
        [here] { $model } no está disponible aquí.
        [unnamed] { $model } no está disponible en ese equipo.
       *[other] { $model } no está disponible en { $computer }.
    }
    .help = Elige otro modelo.
needed_by_persona = La «persona» de este Fonso necesita esto, así que sigue activado.
no_account_usable = No se puede usar ninguna cuenta para los modelos de esta tarea.
    .help = Comprueba tus sesiones.
no_model_available = No había ningún modelo disponible para esta tarea.
    .help = Pídele al Fonso de la tarea que la vuelva a iniciar más tarde.
no_model_fits = Ninguno de los modelos que permites puede hacer esta tarea.
    .help = Permite más modelos o inicia sesión en otra cuenta.
no_model_free = Todos los modelos que podrían hacer esta tarea están ocupados o han agotado su límite.
    .help = Pídele al Fonso de la tarea que la vuelva a iniciar más tarde.
no_program_fits = { $computer ->
        [here] Ningún programa de este equipo puede ejecutar esta tarea.
        [unnamed] Ningún programa de ese equipo puede ejecutar esta tarea.
       *[other] Ningún programa de { $computer } puede ejecutar esta tarea.
    }
    .help = Comprueba que «{ -model-runner }» esté en marcha o instala otro programa de agentes.
no_program_for_messages = No se pudieron entregar los mensajes para un Fonso porque no había ningún programa que los recibiera. Se conservan y se entregarán en cuanto haya un programa.
older_messages_need_update = { $fonso ->
        [unnamed] Los mensajes antiguos de este Fonso aún no pueden pasar al otro programa.
       *[other] Los mensajes antiguos de { $fonso } aún no pueden pasar al otro programa.
    }
    .help = Actualiza { -cortexkit } y vuelve a intentarlo.
older_messages_not_readable_there = { $fonso ->
        [unnamed] { $program } no puede leer los mensajes antiguos de este Fonso, así que allí faltarían.
       *[other] { $program } no puede leer los mensajes antiguos de { $fonso }, así que allí faltarían.
    }
    .help = Elige otro programa.
older_messages_not_ready = { $fonso ->
        [unnamed] Los mensajes antiguos de este Fonso se habrían quedado atrás, así que el cambio al otro programa no empezó.
       *[other] Los mensajes antiguos de { $fonso } se habrían quedado atrás, así que el cambio al otro programa no empezó.
    }
    .help = Vuelve a intentarlo en un momento.
only_from_your_apps = Esto solo puedes hacerlo tú, desde tus propias aplicaciones con la sesión iniciada.
other_computers_too_old = No todos tus equipos pueden hacer esto todavía.
    .help = Actualiza { -cortexkit } en los demás.
own_store_damaged = La base de datos de «{ -agent-coordination }» está dañada, así que solo se lee y no se cambia nada.
    .help = Deja que { -cortexkit } se revise a sí mismo para ver qué falla.
own_store_in_use = «{ -agent-coordination }» espera a que otro programa deje libre su base de datos. Suele tardar menos de un minuto.
own_store_unreadable = «{ -agent-coordination }» no pudo leer su propia base de datos.
    .help = Comprueba que el disco funcione y que quede espacio libre.
permission_answers_slow = Tus respuestas a las preguntas sobre permisos se están procesando despacio. No se pierde ninguna.
persona_base_not_possible = Una «persona» propia no puede basarse en esta.
    .help = Elige otra como base.
persona_edited_meanwhile = Esta «persona» ha cambiado desde que la abriste.
    .help = Abre la versión más reciente y haz después tu cambio.
persona_in_move = { $fonsos ->
        [missing] Los Fonsos con esta «persona» se están trasladando a otro equipo.
        [one] { $fonsos } se está trasladando a otro equipo con esta «persona».
       *[other] { $fonsos } se están trasladando a otro equipo con esta «persona».
    }
    .help = Vuelve a intentarlo después del traslado.
persona_in_use = { $fonsos ->
        [missing] Algo sigue usando esta «persona».
        [one] { $fonsos } sigue usando esta «persona».
       *[other] { $fonsos } siguen usando esta «persona».
    }
    .help = { $fonsos ->
        [missing] Primero, elige otra «persona» en el sitio donde se usa esta.
        [one] Primero, dale otra «persona» a este Fonso.
       *[other] Primero, dales otra «persona».
    }
persona_name_taken = Ya tienes una «persona» con este nombre.
    .help = Elige otro nombre.
persona_needed_for_sessions = Los chats rápidos usan esta «persona» y con este cambio ya no podrían empezar.
    .help = Primero, elige otra «persona» para ellos.
persona_not_installed = { $computer ->
        [here] Esta «persona» no está instalada en este equipo.
        [unnamed] Esta «persona» no está instalada en ese equipo.
       *[other] Esta «persona» no está instalada en { $computer }.
    }
    .help = Instálala o elige otra.
persona_not_taken_yet = La nueva «persona» está guardada, pero el chat aún no la usa.
    .help = Elígela otra vez para volver a intentarlo.
persona_only_for_fonsos = Esta «persona» solo sirve para Fonsos, no para chats rápidos.
    .help = Elige otra «persona».
persona_option_fixed = Esta opción no se puede cambiar en una «persona» propia.
persona_option_taken = La «persona» en la que se basa esta ya tiene una opción con este nombre.
    .help = Ponle otro nombre a la tuya.
persona_part_missing = { $computer ->
        [here] Algo que necesita esta «persona» no está disponible en este equipo.
        [unnamed] Algo que necesita esta «persona» no está disponible en ese equipo.
       *[other] Algo que necesita esta «persona» no está disponible en { $computer }.
    }
    .help = Elige otra «persona» o instala lo que falta.
persona_text_has_errors = Las instrucciones de la «persona» tienen errores.
    .help = Corrígelos y vuelve a guardar.
persona_too_many_layers = Esta «persona» se basa en demasiadas otras.
    .help = Elige como base una más cercana a la original.
plan_being_reviewed = Este plan se está revisando otra vez ahora mismo.
    .help = Responde cuando esté la versión nueva.
plugins_unread = No se pudieron comprobar los complementos de este Fonso.
    .help = Vuelve a intentarlo.
program_already_used = { $fonso ->
        [unnamed] Este Fonso ya funciona con { $program }.
       *[other] { $fonso } ya funciona con { $program }.
    }
program_cannot_host = { $program } no puede llevar el chat de este Fonso.
    .help = Elige otro programa.
program_change_gone = Este cambio ya no existe.
program_change_needs_part = { $module ->
        [missing] Una parte de { -cortexkit } no está en marcha, así que el cambio al otro programa no puede empezar.
       *[other] «{ $module }» no está en marcha, así que el cambio al otro programa no puede empezar.
    }
    .help = { $module ->
        [missing] Vuelve a intentarlo cuando todo esté en marcha.
       *[other] Vuelve a intentarlo cuando «{ $module }» esté en marcha.
    }
program_change_past_stop = Ya es tarde para detener este cambio. Terminará o se deshará automáticamente.
program_change_running = { $fonso ->
        [unnamed] Este Fonso ya está cambiando a otro programa.
       *[other] { $fonso } ya está cambiando a otro programa.
    }
program_change_unchecked = { $fonso ->
        [unnamed] No se pudo comprobar si la memoria de este Fonso puede pasar al otro programa.
       *[other] No se pudo comprobar si la memoria de { $fonso } puede pasar al otro programa.
    }
    .help = Vuelve a intentarlo en un momento.
program_keeps_model = El programa con el que funciona este chat no puede cambiar el modelo de un chat en marcha.
    .help = Instala las actualizaciones o empieza un chat nuevo con el otro modelo.
program_not_ready = { $program } no puede empezar un chat ahora mismo.
    .help = Vuelve a intentarlo en un momento o elige otro programa.
project_folder_not_here = { $folder ->
        [missing] { $computer ->
                [here] La carpeta de este proyecto no está en este equipo.
                [unnamed] La carpeta de este proyecto no está en ese equipo.
               *[other] La carpeta de este proyecto no está en { $computer }.
            }
       *[other] { $computer ->
                [here] La carpeta { $folder } de este proyecto no está en este equipo.
                [unnamed] La carpeta { $folder } de este proyecto no está en ese equipo.
               *[other] La carpeta { $folder } de este proyecto no está en { $computer }.
            }
    }
    .help = { $computer ->
        [here] Elige una carpeta que esté en este equipo o elige otro equipo.
        [unnamed] Elige una carpeta que esté en ese equipo o elige otro equipo.
       *[other] Elige una carpeta que esté en { $computer } o elige otro equipo.
    }
project_gets_fonso = Ya se está preparando un Fonso para uno de estos proyectos.
    .help = Vuelve a intentarlo cuando esté listo.
project_has_fonso = { $fonso ->
        [missing] Este proyecto ya tiene responsable.
        [unnamed] Este proyecto ya tiene responsable.
       *[other] Este proyecto ya tiene responsable: { $fonso }.
    }
    .help = { $fonso ->
        [missing] Contrata el Fonso nuevo de forma que dependa del responsable del proyecto.
        [unnamed] Contrata el Fonso nuevo de forma que dependa del responsable del proyecto.
       *[other] Contrata el Fonso nuevo de forma que dependa de { $fonso }.
    }
project_has_unfinished_hire = { $fonso ->
        [unnamed] Se contrató un Fonso para este proyecto, pero esa contratación no terminó.
       *[other] Se contrató a { $fonso } para este proyecto, pero esa contratación no terminó.
    }
    .help = { $fonso ->
        [unnamed] Jubila ese Fonso y contrata después uno nuevo.
       *[other] Jubila a { $fonso } y contrata después un Fonso nuevo.
    }
project_unknown_here = { $computer ->
        [here] Este equipo no conoce este proyecto.
        [unnamed] Ese equipo no conoce este proyecto.
       *[other] { $computer } no conoce este proyecto.
    }
    .help = Si acabas de crearlo, vuelve a intentarlo en un momento.
project_without_folder = Este proyecto o espacio de trabajo aún no tiene carpeta.
    .help = Primero, elige una carpeta para él.
project_without_fonso = Este proyecto aún no tiene un responsable del que pueda depender un Fonso nuevo.
    .help = Primero, contrata al responsable del proyecto.
projects_unreadable = Ahora mismo no se pueden leer tus proyectos, así que no empezó nada.
    .help = Vuelve a intentarlo en un momento.
purpose_missing = Di para qué está este Fonso.
purpose_too_long = { $most ->
        [missing] Lo que has escrito sobre la función de este Fonso es demasiado largo.
        [one] Lo que has escrito sobre la función de este Fonso es demasiado largo. Puede tener como máximo { $most } carácter.
        [many] Lo que has escrito sobre la función de este Fonso es demasiado largo. Puede tener como máximo { $most } de caracteres.
       *[other] Lo que has escrito sobre la función de este Fonso es demasiado largo. Puede tener como máximo { $most } caracteres.
    }
question_answered = Esta pregunta ya tiene respuesta.
question_changed = Esta pregunta cambió mientras respondías.
    .help = Vuelve a mirarla y responde después.
question_closed = Esta pregunta ya está cerrada.
question_gone = Esta pregunta ya no existe.
question_not_saved = No se pudo guardar esto.
    .help = Vuelve a intentarlo.
question_not_yours = No te corresponde a ti responder a esta pregunta.
question_waits_for_fonso = { $fonso ->
        [missing] Esta pregunta es para otro Fonso.
        [unnamed] Esta pregunta es para otro Fonso.
       *[other] Esta pregunta es para { $fonso }.
    }
    .help = { $fonso ->
        [missing] El Fonso puede responder o pasarte la pregunta.
        [unnamed] El Fonso puede responder o pasarte la pregunta.
       *[other] { $fonso } puede responder o pasarte la pregunta.
    }
reason_missing = Di por qué esto no se va a corregir.
records_not_readable_now = «{ -agent-coordination }» no puede acceder a sus registros ahora mismo.
    .help = Vuelve a intentarlo en un momento.
records_skipped = «{ -agent-coordination }» omitió algunos mensajes que no pudo leer.
release_details_wrong = Uno de los datos de esta publicación no se puede usar.
    .help = Comprueba los datos y vuelve a intentarlo.
release_needs_catalog_base = Esta «persona» no se puede publicar porque se basa en una que no está en el Catálogo.
    .help = Primero, elige como base una «persona» del Catálogo.
release_not_written = No se pudo escribir la carpeta de esta publicación.
    .help = Comprueba si hay suficiente espacio libre y vuelve a intentarlo.
release_running = Esta publicación ya se está preparando.
    .help = Espera a que termine.
release_version_taken = Esta versión ya está publicada.
    .help = Elige un número de versión más alto.
release_without_changes = No ha cambiado nada desde la última vez que se publicó esta «persona».
reports_in_a_circle = Estos Fonsos dependerían el uno del otro.
    .help = Elige otro Fonso del que dependa.
reports_to_needs_update = Para que un Fonso dependa de otro hace falta una versión más reciente de { -cortexkit }.
    .help = Actualiza { -cortexkit } o contrata el Fonso sin que dependa de nadie.
reports_to_not_possible = Ningún Fonso puede depender del que elegiste.
    .help = Elige otro del mismo espacio de trabajo.
request_slow = Una solicitud a «{ -agent-coordination }» está tardando mucho más de lo normal.
restore_cut_off = La restauración se quedó a medias, así que tus Fonsos aún no han vuelto.
    .help = { $computer ->
        [here] Deshaz la restauración y vuelve a iniciarla. Los datos que había antes en este equipo siguen ahí.
        [unnamed] Deshaz la restauración y vuelve a iniciarla. Los datos que había antes en ese equipo siguen ahí.
       *[other] Deshaz la restauración y vuelve a iniciarla. Los datos que había antes en { $computer } siguen ahí.
    }
review_gone = Esta revisión ya no existe.
review_note_too_long = Esta nota es demasiado larga.
    .help = Acórtala o escribe dos.
room_being_created = Esta sala todavía se está creando.
    .help = Vuelve a intentarlo en un momento.
room_being_repaired = Esta sala ya se está reparando.
    .help = Recibirás un aviso cuando esté lista.
room_busy = Esta sala está muy ocupada ahora mismo.
    .help = Vuelve a intentarlo en un momento.
room_by_invitation = Solo puedes entrar en esta sala con una invitación.
    .help = Pídesela a alguien que ya esté en la sala.
room_cannot_be_repaired = Esta sala no se puede reparar de forma segura.
    .help = Crea una nueva para continuar.
room_change_unsaved = No se sabe con certeza si este cambio en la sala se guardó.
    .help = Mira la sala antes de volver a intentarlo.
room_closed = Esta sala está cerrada.
    .help = Crea una nueva para continuar.
room_damaged = Esta sala está dañada.
    .help = Repárala y vuelve a intentarlo.
room_entered_already = Ya estás en esta sala.
room_fonso_already_in = { $fonso ->
        [missing] Este Fonso ya está en esta sala.
        [unnamed] Este Fonso ya está en esta sala.
       *[other] { $fonso } ya está en esta sala.
    }
room_fonso_has_no_chat = { $fonso ->
        [missing] Este Fonso no tiene ningún chat en marcha.
        [unnamed] Este Fonso no tiene ningún chat en marcha.
       *[other] { $fonso } no tiene ningún chat en marcha.
    }
    .help = Inicia el chat y vuelve a invitar al Fonso.
room_fonso_not_in = { $fonso ->
        [missing] Este Fonso ya no está en esta sala.
        [unnamed] Este Fonso ya no está en esta sala.
       *[other] { $fonso } ya no está en esta sala.
    }
room_fonso_place_unknown = { $fonso ->
        [missing] Ahora mismo no se puede conectar con este Fonso.
        [unnamed] Ahora mismo no se puede conectar con este Fonso.
       *[other] Ahora mismo no se puede conectar con { $fonso }.
    }
    .help = Vuelve a intentarlo en un minuto.
room_gone = Esta sala ya no existe.
room_member_stays = { $who ->
        [you] No puedes quitarte de una sala. En lugar de eso, sal de ella.
        [person] De una sala solo se pueden quitar Fonsos.
       *[other] El Fonso que dirige una sala no se puede quitar de ella.
    }
room_members_only_here = Solo puedes cambiar los miembros de una reunión en la que participes.
    .help = Primero, únete a ella.
room_messages_stuck = Ahora mismo los mensajes de las salas no llegan a tus Fonsos. Se conservan.
room_not_damaged = Esta sala no está dañada, así que no hay nada que reparar.
room_not_member = No estás en esta sala.
room_only_on_this_computer = { $computer ->
        [here] { $fonso ->
                [missing] Esta sala solo existe en este equipo y este Fonso está en otro.
                [unnamed] Esta sala solo existe en este equipo y este Fonso está en otro.
               *[other] Esta sala solo existe en este equipo y { $fonso } está en otro.
            }
        [unnamed] { $fonso ->
                [missing] Esta sala solo existe en ese equipo y este Fonso está en otro.
                [unnamed] Esta sala solo existe en ese equipo y este Fonso está en otro.
               *[other] Esta sala solo existe en ese equipo y { $fonso } está en otro.
            }
       *[other] { $fonso ->
                [missing] Esta sala solo existe en { $computer } y este Fonso está en otro equipo.
                [unnamed] Esta sala solo existe en { $computer } y este Fonso está en otro equipo.
               *[other] Esta sala solo existe en { $computer } y { $fonso } está en otro equipo.
            }
    }
    .help = Crea una sala nueva para los dos.
room_post_too_long = Este mensaje es demasiado largo.
    .help = Acórtalo o adjunta el texto como archivo.
room_posts_too_fast = Llegaron demasiados mensajes en poco tiempo.
    .help = Vuelve a intentarlo en un momento.
room_repair_unsaved = No se pudo empezar la reparación y no ha cambiado nada.
    .help = Vuelve a intentarlo.
room_summary_too_long = El resumen es demasiado largo.
    .help = Acórtalo y vuelve a cerrar la sala.
room_title_missing = La sala necesita un título.
room_title_too_long = { $most ->
        [one] El título de una sala puede tener como máximo { $most } carácter.
        [many] El título de una sala puede tener como máximo { $most } de caracteres.
       *[other] El título de una sala puede tener como máximo { $most } caracteres.
    }
rooms_not_connected = Ahora mismo no se puede crear una sala porque falta la conexión entre tus equipos.
    .help = Vuelve a intentarlo en un momento.
service_reconnecting = { -cortexkit } se ha actualizado y «{ -agent-coordination }» se está volviendo a conectar con él. Puede tardar un momento.
session_cannot_go_on = Este chat rápido no puede seguir porque ya no están los archivos de su «persona».
    .help = Empieza uno nuevo.
session_deleted_later = Este chat se eliminará en cuanto responda el programa con el que funciona.
    .help = No hace falta que lo elimines otra vez.
session_gone = Este chat rápido ya no existe.
session_starts_with_text = El primer mensaje de un chat rápido tiene que ser texto.
    .help = Envía los archivos con el mensaje siguiente.
settings_changed_meanwhile = Estos ajustes han cambiado desde que los abriste.
    .help = Vuelve a mirarlos y haz después tu cambio.
shared_rooms_unreachable = Las salas compartidas no llegan a tus otros equipos. Los mensajes esperan hasta que vuelva la conexión.
skill_unreadable = Ahora mismo no se puede leer esta habilidad.
    .help = Vuelve a intentarlo.
starts_failed = «{ -agent-coordination }» no pudo iniciarse bien varias veces, así que solo lee y no cambia nada.
    .help = Instala una versión más reciente o deja que { -cortexkit } se revise a sí mismo.
switch_check_stalled = La comprobación de la memoria de este Fonso no terminó en una hora, así que no ha cambiado nada.
    .help = Vuelve a intentarlo más tarde.
switch_part_not_understood = «{ $module }» dio una respuesta que esta versión de { -cortexkit } no puede leer.
    .help = Actualiza { -cortexkit } y vuelve a intentarlo.
switch_part_refused = «{ $module }» rechazó un paso del cambio a otro programa.
switch_part_silent = «{ $module }» no respondió durante diez minutos, así que el cambio a otro programa se detuvo.
    .help = Comprueba que «{ $module }» esté en marcha y vuelve a intentarlo.
switch_saving_stalled = El guardado de los mensajes antiguos de este Fonso no avanzó en una hora, así que no ha cambiado nada.
    .help = Vuelve a intentarlo más tarde.
switch_stopped = El cambio a otro programa se detuvo antes de terminar.
    .help = Vuelve a intentarlo más tarde.
switch_summary_stalled = El resumen de este chat no avanzó en una hora, así que no ha cambiado nada.
    .help = Vuelve a intentarlo más tarde.
switch_turn_paused = Este Fonso está en mitad de una respuesta que está en pausa.
    .help = Detén esa respuesta y vuelve a intentarlo.
switch_turn_too_long = Este Fonso seguía respondiendo después de 15 minutos, así que no ha cambiado nada.
    .help = Vuelve a intentarlo cuando haya terminado.
switch_turn_waits_for_limit = Este Fonso está en mitad de una respuesta que espera a que se renueve el límite de su cuenta.
    .help = Detén esa respuesta y vuelve a intentarlo.
switch_turn_waits_for_sign_in = Este Fonso está en mitad de una respuesta que espera a que vuelvas a iniciar sesión.
    .help = Inicia sesión o detén esa respuesta. Después, vuelve a intentarlo.
switch_turn_waits_for_spending = Este Fonso está en mitad de una respuesta que espera tu decisión sobre un límite de gasto.
    .help = Decide o detén esa respuesta. Después, vuelve a intentarlo.
task_account_used_up = La cuenta de esta tarea ha agotado su límite.
    .help = Puede seguir cuando el límite se renueve, o antes con otro modelo.
task_changed_at_start = Esta tarea se modificó mientras se elegía su modelo, así que no empezó.
    .help = Pídele a su Fonso que la vuelva a iniciar.
task_cost_changed = Lo que puede costar esta tarea ha cambiado desde que se aprobó, así que se detuvo antes del paso siguiente.
    .help = Pídele a su Fonso que la vuelva a iniciar. Entonces se comprobará otra vez el gasto.
task_ended_without_result = Esta tarea terminó con un error y no entregó nada.
task_failed = Esta tarea terminó con un error.
task_files_not_copied = No se pudieron copiar los archivos para esta tarea.
task_folder_failed = No se pudo preparar la copia del proyecto para esta tarea.
task_folder_unsaved = No se pudo guardar la carpeta de una tarea terminada. Se queda donde está.
    .help = Comprueba que quede espacio en el disco.
task_never_answered = Esta tarea empezó, pero nunca respondió.
    .help = Pídele a su Fonso que la vuelva a iniciar.
task_never_started = Esta tarea nunca empezó porque no llegaron sus instrucciones.
    .help = Pídele a su Fonso que la vuelva a iniciar.
task_next_message_lost = Esta tarea no siguió porque no llegaron sus siguientes instrucciones.
    .help = Pídele a su Fonso que la vuelva a iniciar. Seguirá con el trabajo que está guardado.
task_program_unreachable = No se pudo conectar con el programa que ejecuta esta tarea.
    .help = Comprueba que esté en marcha y pídele al Fonso de la tarea que la vuelva a iniciar.
task_refused_by_program = El programa que ejecuta esta tarea la rechazó.
task_refused_by_provider = { $company ->
        [missing] Las normas de este modelo detuvieron esta tarea.
       *[other] Las normas de { $company } detuvieron esta tarea.
    }
    .help = Pídela con otras palabras o con otro modelo.
task_run_failed = El trabajo del modelo en esta tarea terminó con un error.
task_stayed_paused = Esta tarea se puso en pausa y no se reanudó.
    .help = Pídele a su Fonso que la vuelva a iniciar.
task_stopped_from_outside = No fue el Fonso quien detuvo esta tarea, sino otra cosa, por ejemplo un reinicio.
    .help = Pídele al Fonso que la vuelva a iniciar.
task_went_on_elsewhere = La cuenta de esta tarea agotó su límite, así que el trabajo siguió con otro modelo.
time_already_over = Ese momento ya ha pasado.
    .help = Elige uno posterior.
too_many_chats = { $most ->
        [one] En una importación cabe como máximo { $most } chat.
        [many] En una importación caben como máximo { $most } de chats.
       *[other] En una importación caben como máximo { $most } chats.
    }
    .help = Impórtalos en grupos más pequeños.
too_many_skills_at_hand = { $most ->
        [one] Un Fonso puede tener fijada como máximo { $most } habilidad.
        [many] Un Fonso puede tener fijadas como máximo { $most } de habilidades.
       *[other] Un Fonso puede tener fijadas como máximo { $most } habilidades.
    }
    .help = Deja que busque algunas cuando las necesite, en lugar de fijarlas.
tools_with_same_name = { $tool ->
        [missing] Dos herramientas tienen el mismo nombre, así que no pueden estar activadas las dos.
       *[other] Dos herramientas se llaman { $tool }, así que no pueden estar activadas las dos.
    }
    .help = Desactiva una de ellas.
turn_failed = La última respuesta terminó con un error.
    .help = Vuelve a escribir para continuar.
updates_waiting = Las novedades de «{ -agent-coordination }» llegan despacio, así que es posible que las aplicaciones y tus otros equipos muestren algo antiguo durante un rato.
upload_damaged = Este archivo no llegó completo.
    .help = Adjúntalo otra vez.
upload_gone = El archivo ya no está.
    .help = Adjúntalo otra vez.
wake_fonsos = { $count ->
        [one] Tras la restauración hay un Fonso dormido, para que no siga sin más con trabajo antiguo.
        [many] Tras la restauración hay { $count } de Fonsos dormidos, para que no sigan sin más con trabajo antiguo.
       *[other] Tras la restauración hay { $count } Fonsos dormidos, para que no sigan sin más con trabajo antiguo.
    }
    .help = { $count ->
        [one] Despiértalo cuando quieras que vuelva a trabajar.
       *[other] Despierta a cada uno cuando quieras que vuelva a trabajar.
    }
wakeups_stuck = Ahora mismo las automatizaciones no pueden despertar a tus Fonsos. Lo que está pendiente se conserva.
work_records_differ = Lo que «{ -agent-coordination }» sabe del trabajo en marcha no coincide con lo que está guardado.
worker_ended = Esta tarea ya ha terminado.
worker_gone = { $computer ->
        [here] Esta tarea ya no está en este equipo.
        [unnamed] Esta tarea ya no está en ese equipo.
       *[other] Esta tarea ya no está en { $computer }.
    }
worker_part_of_plan = Esta tarea es un paso de un plan más grande.
    .help = { $fonso ->
        [missing] Su Fonso puede pausar o detener todo el plan.
        [unnamed] Su Fonso puede pausar o detener todo el plan.
       *[other] { $fonso } puede pausar o detener todo el plan.
    }
worker_waits_for_fonso = { $fonso ->
        [missing] Solo su Fonso puede volver a iniciar esta tarea.
        [unnamed] Solo su Fonso puede volver a iniciar esta tarea.
       *[other] Solo { $fonso } puede volver a iniciar esta tarea.
    }
    .help = Pídeselo al Fonso en su chat.
worker_without_pause = Este tipo de tarea no se puede pausar.
    .help = Deja que termine o detenla.
