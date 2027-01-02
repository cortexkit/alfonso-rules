answer_empty = La respuesta está vacía.
    .help = Escribe algo o elige una de las respuestas.
answer_without_pictures = La respuesta a esta pregunta no puede llevar imágenes.
    .help = Envíala sin ellas.
app_mixes_up_skills = Hay dos habilidades con el mismo nombre y esta aplicación no puede distinguir a cuál te refieres.
    .help = Actualiza la aplicación.
app_repeated_wrongly = La aplicación envió esto dos veces con contenido distinto.
    .help = Vuelve a intentarlo.
app_too_old_for_change = La versión en uso de la aplicación es demasiado antigua para este cambio.
    .help = Actualiza la aplicación y vuelve a intentarlo.
asker_gone = La tarea para la que se hizo esta pregunta ha terminado, así que ya no puede recibir tu respuesta.
    .help = Si todavía importa, díselo al Fonso en su chat.
automation_being_set_up = Esta automatización todavía se está configurando.
    .help = Vuelve a mirar en un momento.
automation_change_open = Tu cambio está guardado, pero la automatización aún no está configurada.
    .help = Vuelve a mirar en un momento.
automation_conflict = { $automations ->
        [missing] Una automatización está en pausa porque dos de sus versiones se contradicen.
        [one] { $automations } está en pausa porque dos de sus versiones se contradicen.
       *[other] { $automations } están en pausa porque dos versiones de cada una se contradicen.
    }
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
bus_unreachable = «{ -agent-coordination }» no puede conectar con el «{ -message-bus }», así que es posible que las aplicaciones y tus otros equipos muestren algo antiguo.
    .help = Si sigue así, deja que { -cortexkit } se revise a sí mismo.
change_not_confirmed = Se respondió que no a «Verifica que eres tú».
change_not_made = No se pudo conectar con una parte de { -cortexkit }, así que no se cambió nada.
    .help = Vuelve a intentarlo.
change_unknown = Aún no se sabe si este cambio se hizo.
    .help = Mira otra vez en un minuto, antes de volver a intentarlo.
chat_already_here = Uno de estos chats ya se había importado.
    .help = Déjalo fuera y vuelve a intentarlo.
chat_module_unusable = «{ $module }» tiene permiso para mirar tus chats, pero en este no puede hacerlo, así que el chat no empezó.
    .help = Actualiza «{ $module }» o desactiva esa parte.
chat_moving = El chat se está trasladando a otro equipo o está cambiando a otro programa.
    .help = Vuelve a intentarlo cuando haya terminado.
chat_program_not_running = { $program ->
        [missing] El programa del chat no responde.
       *[other] { $program } no responde.
    }
    .help = Comprueba que esté en marcha y vuelve a intentarlo.
chat_program_too_old = { $program ->
        [missing] El programa del chat necesita una actualización para usar la nueva carpeta.
       *[other] { $program } necesita una actualización para usar la nueva carpeta.
    }
    .help = Instala las actualizaciones y vuelve a intentarlo.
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
        [missing] No existe esa carpeta.
       *[other] No hay ninguna carpeta en { $folder }.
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
fonso_admission_wait = { $reason ->
        [computer_replaced] Otro equipo tomó el relevo. Ahora los mensajes se responden allí.
        [residence_pending] Después de copiar o restaurar los datos, { -cortexkit } todavía tiene que comprobar dónde trabaja este Fonso.
        [replacement_summary_pending] El equipo original vuelve a estar en uso. { -cortexkit } está comprobando qué trabajo se interrumpió.
        [folder_not_approved] Después de la restauración, todavía hay que aprobar la carpeta del proyecto.
        [restored_chat_pending] { -cortexkit } está comprobando el chat restaurado con el programa que lo ejecuta.
        [restored_chat_missing] Este Fonso no puede responder porque falta su chat después de la restauración.
       *[other] Este Fonso todavía no puede recibir mensajes.
    }
    .help = { $reason ->
        [computer_replaced] Continúa en el equipo que tomó el relevo.
        [residence_pending] Asegúrate de que el equipo esté en línea. Si la comprobación no termina, busca actualizaciones.
        [replacement_summary_pending] Los mensajes esperan hasta que termine la comprobación.
        [folder_not_approved] Aprueba la carpeta del proyecto o elige su ubicación actual.
        [restored_chat_pending] Los mensajes esperan hasta que termine la comprobación.
        [restored_chat_missing] Restaura una copia de seguridad que incluya el chat o contrata a un nuevo Fonso para el trabajo.
       *[other] Consulta el estado del Fonso en su equipo.
    }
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
    .help = Cambia sus ajustes allí.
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
       *[other] Jubila a este Fonso y contrata uno nuevo.
    }
hire_choices_open = En esta tarjeta todavía queda algo por elegir.
    .help = Elígelo y aprueba después la contratación.
hire_first_message_unsent = El chat empezó, pero no se pudo enviar su primer mensaje.
    .help = { $again ->
        [by_itself] Se volverá a intentar automáticamente.
       *[other] Jubila a este Fonso y contrata uno nuevo.
    }
hire_folder_left_project = La carpeta en la que empieza este Fonso ya no pertenece a su proyecto.
    .help = { $again ->
        [by_itself] Vuelve a añadirla al proyecto. Después se volverá a intentar automáticamente.
       *[other] Vuelve a añadirla al proyecto. Después, jubila a este Fonso y contrata uno nuevo.
    }
hire_folder_missing = La carpeta en la que empieza este Fonso ya no está.
    .help = { $again ->
        [by_itself] Devuélvela a su sitio. Después se volverá a intentar automáticamente.
       *[other] Jubila a este Fonso y contrata uno nuevo con otra carpeta.
    }
hire_folder_not_approved = La carpeta en la que empieza este Fonso no está aprobada para su proyecto.
    .help = { $again ->
        [by_itself] Apruébala en el proyecto. Después se volverá a intentar automáticamente.
       *[other] Apruébala en el proyecto. Después, jubila a este Fonso y contrata uno nuevo.
    }
hire_install_changed = Lo que instala esta «persona» ha cambiado, así que no se contrató a nadie.
    .help = { $by ->
        [missing] Pide que te vuelvan a proponer la contratación para ver qué hay de nuevo.
        [unnamed] Pide que te vuelvan a proponer la contratación para ver qué hay de nuevo.
       *[other] Pídele a { $by } que te vuelva a proponer la contratación para ver qué hay de nuevo.
    }
hire_install_expired = Esta contratación esperó demasiado, así que no se contrató a nadie.
    .help = { $by ->
        [missing] Pide que te la vuelvan a proponer.
        [unnamed] Pide que te la vuelvan a proponer.
       *[other] Pídele a { $by } que te la vuelva a proponer.
    }
hire_install_refused = No se pudo instalar esta «persona», así que no se contrató a nadie.
hire_model_not_offered = { $computer ->
        [here] El modelo de este Fonso ya no está disponible en este equipo.
        [unnamed] El modelo de este Fonso ya no está disponible en ese equipo.
       *[other] El modelo de este Fonso ya no está disponible en { $computer }.
    }
    .help = { $again ->
        [by_itself] Se volverá a intentar automáticamente. Si el modelo no va a volver, jubila a este Fonso y contrata uno nuevo con otro modelo.
       *[other] Jubila a este Fonso y contrata uno nuevo con otro modelo.
    }
hire_own_folder_unavailable = No se puede abrir la carpeta propia de este Fonso.
    .help = { $again ->
        [by_itself] Comprueba que el disco funcione y que quede espacio libre. El inicio se volverá a intentar automáticamente.
       *[other] Comprueba que el disco funcione y que quede espacio libre. Después, jubila a este Fonso y contrata uno nuevo.
    }
hire_persona_changed = Esta «persona» cambió después de proponerse la contratación, así que no se contrató a nadie.
    .help = { $by ->
        [missing] Pide que te la vuelvan a proponer para ver la versión nueva.
        [unnamed] Pide que te la vuelvan a proponer para ver la versión nueva.
       *[other] Pídele a { $by } que te la vuelva a proponer para ver la versión nueva.
    }
hire_persona_not_allowed = No se puede contratar un Fonso con esta «persona».
    .help = Elige una de { -cortexkit }.
hire_persona_not_ready = La «persona» de este Fonso aún no está lista.
    .help = { $again ->
        [by_itself] Se volverá a intentar automáticamente.
       *[other] Jubila a este Fonso y contrata uno nuevo.
    }
hire_place_not_possible = Aquí no se puede contratar un Fonso como este.
    .help = Elige otro proyecto u otro espacio de trabajo.
hire_program_busy = { $program ->
        [missing] El programa con el que funciona el chat de este Fonso está ocupado.
       *[other] { $program }, el programa con el que funciona el chat de este Fonso, está ocupado.
    }
    .help = { $again ->
        [by_itself] Se volverá a intentar automáticamente.
       *[other] Jubila a este Fonso y contrata uno nuevo.
    }
hire_program_too_old = { $program ->
        [missing] El programa con el que funciona el chat de este Fonso no puede empezar chats nuevos.
       *[other] { $program }, el programa con el que funciona el chat de este Fonso, no puede empezar chats nuevos.
    }
    .help = { $again ->
        [by_itself] Instala las actualizaciones. Después se volverá a intentar automáticamente.
       *[other] Instala las actualizaciones. Después, jubila a este Fonso y contrata uno nuevo.
    }
hire_program_unreachable = { $program ->
        [missing] El programa con el que funciona el chat de este Fonso no responde.
       *[other] { $program }, el programa con el que funciona el chat de este Fonso, no responde.
    }
    .help = { $again ->
        [by_itself] Comprueba que el programa esté en marcha. El inicio se volverá a intentar automáticamente.
       *[other] Jubila a este Fonso y contrata uno nuevo.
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
               *[other] Elige una carpeta que esté en este equipo. Después, jubila a este Fonso y contrata uno nuevo.
            }
        [unnamed] { $again ->
                [by_itself] Elige una carpeta que esté en ese equipo. Después se volverá a intentar automáticamente.
               *[other] Elige una carpeta que esté en ese equipo. Después, jubila a este Fonso y contrata uno nuevo.
            }
       *[other] { $again ->
                [by_itself] Elige una carpeta que esté en { $computer }. Después se volverá a intentar automáticamente.
               *[other] Elige una carpeta que esté en { $computer }. Después, jubila a este Fonso y contrata uno nuevo.
            }
    }
hire_workspace_folder_not_approved = La carpeta del espacio de trabajo aún no está aprobada.
    .help = { $again ->
        [by_itself] Apruébala en el espacio de trabajo. Después se volverá a intentar automáticamente.
       *[other] Apruébala en el espacio de trabajo. Después, jubila a este Fonso y contrata uno nuevo.
    }
hire_workspace_without_folder = El espacio de trabajo aún no tiene carpeta.
    .help = { $again ->
        [by_itself] Elige una para el espacio de trabajo. Después se volverá a intentar automáticamente.
       *[other] Elige una para el espacio de trabajo. Después, jubila a este Fonso y contrata uno nuevo.
    }
import_cannot_repeat = Volver a intentarlo no sirve para la importación de este chat.
    .help = Empieza una importación nueva para él.
import_chat_too_new = Este chat viene de una versión de su programa que { -cortexkit } aún no puede leer.
    .help = Actualiza { -cortexkit } y vuelve a intentarlo.
import_chat_unreadable = No se pudo convertir este chat, así que no se creó nada para él.
import_copy_changed = Este chat cambió después de comprobarse, así que su importación se detuvo.
    .help = Empieza una importación nueva para él.
import_gone = Esta importación ya no está disponible.
    .help = Vuelve a mirar tus importaciones.
import_main_fonso_gone = El Fonso del que iba a depender este chat está jubilado.
    .help = Vuelve a importar el chat.
import_model_not_usable = { $model ->
        [missing] El programa de este chat no puede usar aquí el modelo del chat.
       *[other] El programa de este chat no puede usar { $model } aquí.
    }
    .help = Elige otro modelo o inténtalo de nuevo.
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
import_program_missing = { $program ->
        [missing] { $computer ->
            [here] El programa del que viene este chat no está instalado en este equipo.
            [unnamed] El programa del que viene este chat no está instalado en ese equipo.
           *[other] El programa del que viene este chat no está instalado en { $computer }.
        }
       *[other] { $computer ->
            [here] Este chat viene de { $program }, que no está instalado en este equipo.
            [unnamed] Este chat viene de { $program }, que no está instalado en ese equipo.
           *[other] Este chat viene de { $program }, que no está instalado en { $computer }.
        }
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
    .help = Jubila a ese Fonso y vuelve a importar el chat.
import_summaries_stopped = La importación se detuvo mientras copiaba los resúmenes de este chat.
    .help = Vuelve a intentarlo. La importación sigue donde se quedó, con el mismo Fonso.
import_undo_history_stopped = La importación se detuvo mientras copiaba el historial para deshacer cambios de este chat.
    .help = Vuelve a intentarlo. La importación sigue donde se quedó, con el mismo Fonso.
import_waits_for_main_fonso = Este chat espera al Fonso principal de su proyecto, cuya importación se detuvo.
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
move_part_missing = { $problem ->
        [switched_off] «{ $module }» está desactivado en el equipo al que se iba a trasladar el Fonso, y el Fonso lo necesita.
        [too_old] «{ $module }» es demasiado antiguo en el equipo al que se iba a trasladar el Fonso, y el Fonso lo necesita.
        [not_running] «{ $module }» no se está ejecutando en el equipo al que se iba a trasladar el Fonso, y el Fonso lo necesita.
        [not_installed] «{ $module }» no está instalado en el equipo al que se iba a trasladar el Fonso, y el Fonso lo necesita.
       *[other] «{ $module }» no se puede usar en el equipo al que se iba a trasladar el Fonso, y el Fonso lo necesita.
    }
    .help = { $problem ->
        [switched_off] Actívalo allí y vuelve a trasladar el Fonso.
        [too_old] Actualízalo allí y vuelve a trasladar el Fonso.
        [not_running] Inícialo allí y vuelve a trasladar el Fonso.
        [not_installed] Instálalo allí y vuelve a trasladar el Fonso.
       *[other] Revísalo allí y vuelve a trasladar el Fonso.
    }
needed_by_persona = La «persona» de este Fonso necesita esto, así que sigue activado.
no_account_usable = No se puede usar ninguna cuenta para los modelos de esta tarea.
    .help = Comprueba tus sesiones.
no_model_available = No había ningún modelo disponible para esta tarea.
    .help = Pídele al Fonso de la tarea que la vuelva a iniciar más tarde.
no_model_fits = Ninguno de los modelos que permites puede hacer esta tarea.
    .help = Permite más modelos o inicia sesión en otra cuenta.
no_model_free = Ahora mismo, todos los modelos que podrían hacer esta tarea están ocupados o han agotado su límite.
    .help = Pídele al Fonso de la tarea que la vuelva a iniciar más tarde.
no_program_fits = { $computer ->
        [here] Ningún programa de este equipo puede ejecutar esta tarea.
        [unnamed] Ningún programa de ese equipo puede ejecutar esta tarea.
       *[other] Ningún programa de { $computer } puede ejecutar esta tarea.
    }
    .help = Comprueba que «{ -model-runner }» esté en marcha o instala otro programa de agentes.
no_program_for_messages = No se pudieron entregar los mensajes para un Fonso porque no había ningún programa que los recibiera. Se conservan y se entregarán en cuanto haya un programa.
older_messages_cannot_move_now = { $fonso ->
        [unnamed] El chat de este Fonso no puede pasar a otro programa en este momento.
       *[other] El chat de { $fonso } no puede pasar a otro programa en este momento.
    }
    .help = Vuelve a intentarlo más tarde.
older_messages_damaged = { $fonso ->
        [unnamed] Algunos mensajes antiguos de este Fonso faltan o están dañados, así que el chat no puede pasar a otro programa. El Fonso sigue trabajando en su programa actual.
       *[other] Algunos mensajes antiguos de { $fonso } faltan o están dañados, así que el chat no puede pasar a otro programa. { $fonso } sigue trabajando en su programa actual.
    }
older_messages_need_summary = { $fonso ->
        [unnamed] Algunos mensajes antiguos de este Fonso no pueden pasar al otro programa hasta que se vuelva a resumir el historial del chat.
       *[other] Algunos mensajes antiguos de { $fonso } no pueden pasar al otro programa hasta que se vuelva a resumir el historial del chat.
    }
    .help = El resumen se genera automáticamente. Vuelve a intentarlo más tarde.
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
    .help = Ponle otro nombre a tu opción.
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
program_change_gone = Este cambio ya no está disponible.
program_change_needs_part = { $module ->
        [missing] Una parte de { -cortexkit } no está en marcha, así que el cambio al otro programa no puede empezar.
       *[other] «{ $module }» no está en marcha, así que el cambio al otro programa no puede empezar.
    }
    .help = { $module ->
        [missing] Vuelve a intentarlo cuando todo esté en marcha.
       *[other] Vuelve a intentarlo cuando «{ $module }» esté en marcha.
    }
program_change_past_stop = Ya es tarde para detener este cambio. O termina, o el Fonso vuelve por sí solo a su programa anterior.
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
project_folder_changing = La carpeta de este proyecto se está moviendo ahora mismo, así que no empieza nada nuevo en ella.
    .help = Vuelve a intentarlo en un momento.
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
        [missing] Contrata al Fonso nuevo de forma que dependa del responsable del proyecto.
        [unnamed] Contrata al Fonso nuevo de forma que dependa del responsable del proyecto.
       *[other] Contrata al Fonso nuevo de forma que dependa de { $fonso }.
    }
project_has_unfinished_hire = { $fonso ->
        [unnamed] Se empezó a contratar un Fonso para este proyecto, pero la contratación no terminó.
       *[other] Se empezó a contratar a { $fonso } para este proyecto, pero la contratación no terminó.
    }
    .help = { $fonso ->
        [unnamed] Jubila a ese Fonso y contrata después uno nuevo.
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
purpose_missing = Di qué tarea tendrá este Fonso.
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
question_gone = Esta pregunta ya no está disponible.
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
release_has_local_skills = Esta «persona» no se puede publicar porque usa carpetas de habilidades que solo existen en este equipo.
    .help = Publica primero esas habilidades o quítalas de la «persona».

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
    .help = Actualiza { -cortexkit } o contrata al Fonso sin que dependa de nadie.
reports_to_not_possible = Este Fonso no puede depender del que elegiste.
    .help = Elige otro del mismo espacio de trabajo.
request_slow = Una solicitud a «{ -agent-coordination }» está tardando mucho más de lo normal.
restore_cut_off = La restauración se quedó a medias, así que tus Fonsos aún no han vuelto.
    .help = { $computer ->
        [here] Deshaz la restauración y vuelve a iniciarla. Los datos que había antes en este equipo siguen ahí.
        [unnamed] Deshaz la restauración y vuelve a iniciarla. Los datos que había antes en ese equipo siguen ahí.
       *[other] Deshaz la restauración y vuelve a iniciarla. Los datos que había antes en { $computer } siguen ahí.
    }
fonso_not_made_here = { $fonsos ->
        [missing] { $computer ->
                [here] Un Fonso que ahora vive en este equipo perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
                [unnamed] Un Fonso que ahora vive en ese equipo perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
               *[other] Un Fonso que ahora vive en { $computer } perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
            }
        [one] { $computer ->
                [here] { $fonsos } vive ahora en este equipo y perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
                [unnamed] { $fonsos } vive ahora en ese equipo y perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
               *[other] { $fonsos } vive ahora en { $computer } y perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
            }
       *[other] { $computer ->
                [here] { $fonsos } viven ahora en este equipo y perderían datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
                [unnamed] { $fonsos } viven ahora en ese equipo y perderían datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
               *[other] { $fonsos } viven ahora en { $computer } y perderían datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
            }
    }
    .help = { $fonsos ->
        [missing] Restaura la copia de seguridad en otro equipo, o traslada primero este Fonso a otro equipo.
        [one] Restaura la copia de seguridad en otro equipo, o traslada primero este Fonso a otro equipo.
       *[other] Restaura la copia de seguridad en otro equipo, o traslada primero estos Fonsos a otro equipo.
    }
review_gone = Esta revisión ya no está disponible.
review_note_too_long = Esta nota es demasiado larga.
    .help = Acórtala o escribe dos.
room_being_created = Esta sala todavía se está creando.
    .help = Vuelve a intentarlo en un momento.
room_being_repaired = Esta sala ya se está reparando.
    .help = Recibirás un aviso cuando esté lista.
room_busy = Hay demasiada actividad en esta sala ahora mismo.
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
room_gone = Esta sala ya no está disponible.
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
shared_rooms_unreachable = No hay conexión con tus otros equipos para las salas compartidas. Los mensajes esperan hasta que vuelva la conexión.
skill_unreadable = Ahora mismo no se puede leer esta habilidad.
    .help = Vuelve a intentarlo.
spending_not_checked = { -cortexkit } no puede comprobar tus límites de gasto en este momento, así que no se inició nada.
    .help = Vuelve a intentarlo en unos minutos.
spending_unsettled = «{ -spending-tracker }» todavía está sumando lo que has gastado hasta ahora, así que no se inició nada.
    .help = Vuelve a intentarlo en un minuto.
starts_failed = «{ -agent-coordination }» no pudo iniciarse bien varias veces, así que solo lee y no cambia nada.
    .help = Instala una versión más reciente o deja que { -cortexkit } se revise a sí mismo.
switch_check_stalled = La comprobación de la memoria de este Fonso no terminó en una hora, así que no ha cambiado nada.
    .help = Vuelve a intentarlo más tarde.
switch_not_enough_space = { $needed ->
        [missing] { $computer ->
            [here] Este equipo no tiene suficiente espacio libre en el disco para el cambio. No se ha trasladado nada.
            [unnamed] Ese equipo no tiene suficiente espacio libre en el disco para el cambio. No se ha trasladado nada.
           *[other] { $computer } no tiene suficiente espacio libre en el disco para el cambio. No se ha trasladado nada.
        }
       *[other] { $free ->
            [missing] { $computer ->
                [here] Este equipo no tiene suficiente espacio libre en el disco para el cambio. No se ha trasladado nada.
                [unnamed] Ese equipo no tiene suficiente espacio libre en el disco para el cambio. No se ha trasladado nada.
               *[other] { $computer } no tiene suficiente espacio libre en el disco para el cambio. No se ha trasladado nada.
            }
           *[other] { $computer ->
                [here] El cambio necesita { $needed } de espacio libre en el disco y este equipo tiene { $free }. No se ha trasladado nada.
                [unnamed] El cambio necesita { $needed } de espacio libre en el disco y ese equipo tiene { $free }. No se ha trasladado nada.
               *[other] El cambio necesita { $needed } de espacio libre en el disco y { $computer } tiene { $free }. No se ha trasladado nada.
            }
        }
    }
    .help = Libera espacio y vuelve a intentarlo.
switch_part_not_understood = «{ $module }» dio una respuesta que la versión en uso de { -cortexkit } no puede leer.
    .help = Actualiza { -cortexkit } y vuelve a intentarlo.
switch_part_refused = «{ $module }» rechazó un paso del cambio a otro programa.
switch_part_silent = «{ $module }» no respondió durante diez minutos, así que el cambio a otro programa se detuvo.
    .help = Comprueba que «{ $module }» esté en marcha y vuelve a intentarlo.
switch_saving_stalled = El guardado de los mensajes antiguos de este Fonso no avanzó en una hora, así que no ha cambiado nada.
    .help = Vuelve a intentarlo más tarde.
switch_stopped = El cambio a otro programa se detuvo antes de terminar.
    .help = Vuelve a intentarlo más tarde.
switch_summary_spend_limit = { $resets ->
        [missing] Primero había que resumir el chat del Fonso, pero se ha alcanzado un límite de gasto. No se ha trasladado nada.
       *[other] Primero había que resumir el chat del Fonso, pero se ha alcanzado un límite de gasto. No se ha trasladado nada. Próxima renovación del límite: { $resets }.
    }
    .help = Aumenta el límite o espera a que se renueve antes de iniciar otro cambio.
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
task_cost_declined = No autorizaste el gasto del siguiente paso, así que la tarea se detuvo.
task_goes_on_without_extra_cost = Se ha alcanzado un límite de gasto. La tarea continúa con un modelo que no supone ningún coste adicional. No tienes que hacer nada.
task_waits_for_model = { $waits_for ->
    [missing] La tarea está esperando un modelo.
    [paid_choice] La tarea espera tu decisión sobre el uso de una clave de pago por uso.
    [concurrency_full] La tarea espera porque el modelo ya ejecuta tantas tareas a la vez como permite la cuenta.
    [routing_outage] La tarea espera porque «{ -ai-model-routing }» no responde.
   *[other] La tarea está esperando un modelo.
}

work_waits_for_paid_choice = Hay trabajo pendiente de tu decisión sobre una clave de pago por uso.
work_waits_for_paid_choice_more = El único modelo que puede hacer este trabajo necesita una clave por la que pagas cada vez que se usa. Decide en «Sesiones y claves de API» si los Fonsos pueden usarla. Sin tu autorización, el trabajo seguirá en espera.

task_account_used_up = La cuenta de esta tarea ha agotado su límite.
    .help = Puede seguir cuando el límite se renueve, o antes con otro modelo.
task_changed_at_start = Esta tarea se modificó mientras se elegía su modelo, así que no empezó.
    .help = Pídele a su Fonso que la vuelva a iniciar.
task_cost_changed = Lo que puede costar esta tarea ha cambiado desde que se aprobó, así que se detuvo antes del paso siguiente.
    .help = Pídele a su Fonso que la vuelva a iniciar. Entonces se volverá a comprobar cuánto puede costar.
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
task_program_too_old = El programa que ejecuta esta tarea no puede hacer lo que la tarea necesita.
    .help = Actualiza { -cortexkit } y pídele después al Fonso de la tarea que la vuelva a iniciar.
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
turn_running = Hay una respuesta en curso.
    .help = Vuelve a intentarlo cuando haya terminado.
updates_waiting = Los cambios de «{ -agent-coordination }» tardan en enviarse, así que es posible que las aplicaciones y tus otros equipos muestren algo antiguo durante un rato.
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
work_running = { $count ->
        [0] Todavía hay tareas en curso en esta carpeta.
        [one] Todavía hay una tarea en curso en esta carpeta.
        [many] Todavía hay { $count } de tareas en curso en esta carpeta.
       *[other] Todavía hay { $count } tareas en curso en esta carpeta.
    }
    .help = Vuelve a intentarlo cuando el trabajo haya terminado.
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
allow = Permitir
allow_module = ¿Permitir «{ $module }» en tus chats de { $on }?
allow_module_more = ¿Permitir que «{ $module }» haga más cosas en tus chats de { $on }?
change_given_up = { $fonso } sigue en { $from }
change_not_possible = Se abandonó el cambio de { $from } a { $to }. { $why ->
        [unknown_chat] «{ -context-and-memory-manager }» no conoce el chat del Fonso, así que la memoria no puede acompañarlo.
        [memory_moving] La memoria del Fonso ya se está trasladando.
        [memory_moved] La memoria del Fonso ya se trasladó a otro sitio.
        [busy] El chat del Fonso estaba ocupado con otro trabajo. Vuelve a intentarlo más tarde.
        [needs_an_answer] El Fonso tiene que responder una vez en el chat antes de que la memoria pueda acompañarlo. Envíale un mensaje y vuelve a intentarlo.
        [memory_behind] Los mensajes más recientes del Fonso aún no están en su memoria. Vuelve a intentarlo en unos minutos.
        [summaries_off] Los resúmenes están desactivados en el chat del Fonso, así que la memoria no puede acompañarlo.
        [other_change_open] Ya hay otro cambio abierto en el chat del Fonso.
        [no_cut] Ahora mismo no se puede dividir el historial del Fonso de forma segura. Vuelve a intentarlo después de su próxima respuesta.
        [no_history] El chat del Fonso aún no tiene historial, así que no hay nada que llevar.
        [memory_not_ready] La memoria del Fonso no estuvo lista en 15 minutos. Vuelve a intentarlo más tarde.
        [memory_refused] «{ -context-and-memory-manager }» encontró en la memoria del Fonso algo que aún no puede acompañarlo.
        [older_messages_differ] La lista de mensajes antiguos del Fonso no coincide con la de su último cambio. Volver a intentarlo no servirá hasta que haya una actualización.
        [older_messages_not_saved] { $from } aún no puede guardar los mensajes antiguos del Fonso para { $to }.
        [older_messages_not_read] { $to } aún no puede leer los mensajes antiguos del Fonso. Actualiza { -cortexkit } y vuelve a intentarlo.
        [not_enough_space] { $computer ->
            [here] Este equipo no tiene suficiente espacio libre en el disco. Libera espacio y vuelve a intentarlo.
            [unnamed] Uno de tus equipos no tiene suficiente espacio libre en el disco. Libera espacio y vuelve a intentarlo.
           *[other] { $computer } no tiene suficiente espacio libre en el disco. Libera espacio y vuelve a intentarlo.
        }
        [memory_left_behind] { $to } no recibió la memoria del Fonso. Vuelve a intentarlo. Si se detiene otra vez ahí, { $from } necesita una actualización.
        [spending_limit] Primero había que resumir el chat del Fonso, pero se ha alcanzado un límite de gasto. Aumenta el límite o vuelve a intentarlo cuando se renueve.
       *[other] No se trasladó nada. En la página del Fonso hay más información.
    }
change_part_failed = { $how ->
        [refused] «{ $module }» rechazó un paso del cambio a { $to }, así que no se trasladó nada.
        [silent] «{ $module }» no respondió durante diez minutos, así que se abandonó el cambio a { $to } y no se trasladó nada.
       *[not_understood] «{ $module }» dio una respuesta que la versión en uso de { -cortexkit } no puede leer, así que se abandonó el cambio a { $to } y no se trasladó nada.
    }
change_stalled = { $step ->
        [summary] El resumen del historial no avanzó en una hora, así que se abandonó el cambio a { $to }.
        [check] La comprobación de la memoria no terminó en una hora, así que se abandonó el cambio a { $to }.
       *[saving] El guardado de los mensajes antiguos no avanzó en una hora, así que se abandonó el cambio a { $to }.
    } Vuelve a intentarlo más tarde.
change_stuck = El cambio de { $fonso } a { $to } se quedó a medias
change_stuck_more = Los mensajes esperan hasta que termine el cambio. Abre la página de { $fonso } para ver por qué se detuvo y vuelve a intentarlo allí.
change_turn_paused = { $why ->
        [limit] Hay una respuesta a medias que espera a que se renueve el límite de la cuenta, y el cambio solo puede empezar cuando termine la respuesta en curso. Detén esa respuesta y vuelve a intentarlo.
        [spending] Hay una respuesta a medias que espera tu decisión sobre un límite de gasto, y el cambio solo puede empezar cuando termine la respuesta en curso. Decide o detén esa respuesta, y vuelve a intentarlo.
        [sign_in] Hay una respuesta a medias que espera a que vuelvas a iniciar sesión en la cuenta del modelo, y el cambio solo puede empezar cuando termine la respuesta en curso. Inicia sesión o detén esa respuesta, y vuelve a intentarlo.
       *[other] Hay una respuesta en pausa, y el cambio solo puede empezar cuando termine la respuesta en curso. Detén esa respuesta y vuelve a intentarlo.
    }
change_turn_too_long = Después de 15 minutos aún había una respuesta en curso, así que se abandonó el cambio a { $to }. Vuelve a intentarlo cuando haya terminado.
change_waits = { $to } aún no puede recibir a { $fonso }
change_waits_more = El chat está guardado y el cambio continuará por sí solo en cuanto { $to } responda. No tienes que hacer nada.
chat_module_gone = { $how ->
        [removed] { $computer ->
            [here] «{ $module }» se quitó de este equipo
            [unnamed] «{ $module }» se quitó de un equipo
           *[other] «{ $module }» se quitó de { $computer }
        }
       *[stopped] { $computer ->
            [here] «{ $module }» se desactivó en este equipo
            [unnamed] «{ $module }» se desactivó en un equipo
           *[other] «{ $module }» se desactivó en { $computer }
        }
    }
chat_module_gone_more = Tus chats siguen sin este módulo. Lo que habría comprobado o modificado llega ahora al modelo tal como está.
chat_module_gone_needed = { $how ->
        [removed] { $computer ->
            [here] «{ $module }» se quitó de este equipo
            [unnamed] «{ $module }» se quitó de un equipo
           *[other] «{ $module }» se quitó de { $computer }
        }
       *[stopped] { $computer ->
            [here] «{ $module }» se desactivó en este equipo
            [unnamed] «{ $module }» se desactivó en un equipo
           *[other] «{ $module }» se desactivó en { $computer }
        }
    }
chat_module_gone_needed_more = { $fonsos ->
        [missing] Un Fonso necesita este módulo y, hasta que vuelva, no puede usar las herramientas que el módulo comprueba.
        [one] { $fonsos } necesita este módulo y, hasta que vuelva, no puede usar las herramientas que el módulo comprueba.
       *[other] { $fonsos } necesitan este módulo y, hasta que vuelva, no pueden usar las herramientas que el módulo comprueba.
    } Tus otros chats siguen sin él.
do_not_allow = No permitir
fonso_admission_wait_notice = { $computer ->
        [here] { $fonsos } no { $fonsos ->
                [one] puede
               *[other] pueden
            } recibir mensajes en este equipo ahora mismo
        [unnamed] { $fonsos } no { $fonsos ->
                [one] puede
               *[other] pueden
            } recibir mensajes en uno de tus equipos ahora mismo
       *[other] { $fonsos } no { $fonsos ->
                [one] puede
               *[other] pueden
            } recibir mensajes en { $computer } ahora mismo
    }
fonso_admission_wait_notice_more = { $reason ->
        [computer_replaced] El equipo fue sustituido por otro. Ahora los mensajes se responden allí.
        [residence_pending] Los datos del equipo se copiaron o restauraron, y { -cortexkit } todavía tiene que confirmar qué Fonsos trabajan en él. Los mensajes esperan hasta entonces. Asegúrate de que el equipo esté en línea. Si la situación no cambia, busca actualizaciones.
        [replacement_summary_pending] El equipo vuelve a estar en uso después de que otro lo sustituyera, y { -cortexkit } todavía está comprobando qué trabajo se interrumpió. Los mensajes esperan hasta que termine la comprobación.
        [folder_not_approved] Los datos proceden de una copia de seguridad y la carpeta del proyecto todavía no está aprobada en el equipo. Aprueba la carpeta o elige su ubicación actual. Los mensajes esperan hasta entonces.
        [restored_chat_pending] Los mensajes esperan mientras { -cortexkit } comprueba el chat restaurado con el programa que lo ejecuta.
       *[restored_chat_missing] El chat no está en el equipo, y sin él nadie puede responder. Restaura una copia de seguridad que incluya el chat o contrata a un nuevo Fonso para el trabajo.
    }
fonso_chat_missing = El chat de { $fonso } no está en la copia de seguridad.
fonso_chat_missing_more = El tablero, las tareas y los mensajes están aquí, pero sin el chat no puede responder. Restaura otra copia de seguridad que tenga el chat o contrata a un nuevo Fonso para su trabajo.
fonso_chat_takes_no_changes = A { $fonso } ya no le llegan nuevas instrucciones ni herramientas
fonso_chat_takes_no_changes_more = CortexKit cambió un ajuste que ya no se puede modificar una vez iniciado el chat. { $fonso } sigue trabajando como antes. Para aplicar el cambio, traslada el Fonso a otro programa. Allí se iniciará un chat nuevo y se conservará el historial.
fonso_chat_not_started = El chat de { $fonso } no se inició
fonso_chat_not_started_more = Los mensajes en espera se conservan. El próximo intento será dentro de una hora como máximo, o enseguida si cambias el modelo o la carpeta del proyecto.
fonso_chat_refuses_messages = El chat de { $fonso } rechaza los mensajes
fonso_chat_refuses_messages_more = { $waiting ->
        [1] El mensaje en espera se conserva. Se volverá a intentar enviarlo cuando se reinicie el programa con el que funciona el chat, o cuando cambies los ajustes de { $fonso }.
       *[other] Se conservan todos los mensajes en espera ({ $waiting }). Se volverá a intentar enviarlos cuando se reinicie el programa con el que funciona el chat, o cuando cambies los ajustes de { $fonso }.
    }
fonso_files_kept = { $computer ->
        [here] Los archivos propios de { $fonso } siguen en este equipo
        [unnamed] Los archivos propios de { $fonso } siguen en un equipo
       *[other] Los archivos propios de { $fonso } siguen en { $computer }
    }
fonso_files_kept_more = { $fonso } se jubiló, pero sus archivos no se han eliminado. Están en { $folder }. Copia lo que quieras conservar. Después puedes eliminar la carpeta.
fonso_files_stayed = { $computer ->
        [here] Los archivos propios de { $fonso } se quedaron en este equipo
        [unnamed] Los archivos propios de { $fonso } se quedaron en el equipo anterior
       *[other] Los archivos propios de { $fonso } se quedaron en { $computer }
    }
fonso_files_stayed_more = Están en { $folder }. Copia al equipo nuevo los archivos que el Fonso necesite y pregúntale allí a { $fonso } en qué carpeta trabaja.
fonso_files_left_more = Todos los archivos siguen en { $folder }. { $count ->
        [1] Se omitió este archivo: { $files }
       *[other] Se omitieron { $count } archivos: { $files }
    }
fonso_files_not_archived = { $how ->
        [all] Los archivos propios de { $fonso } no se archivaron
       *[some] Algunos archivos propios de { $fonso } no se archivaron
    }
fonso_files_not_archived_more = Los archivos siguen en { $folder }. Al archivar el Fonso, no se borran.
fonso_files_not_written = { $computer ->
        [here] No se pudieron guardar algunos archivos propios de { $fonso } en este equipo
        [unnamed] No se pudieron guardar algunos archivos propios de { $fonso } en el equipo nuevo
       *[other] No se pudieron guardar algunos archivos propios de { $fonso } en { $computer }
    }
fonso_files_not_written_more = Todos los archivos siguen en el equipo de origen de { $fonso }. { $count ->
        [1] Se omitió este archivo: { $files }
       *[other] Se omitieron { $count } archivos: { $files }
    }
fonso_files_stayed_some = { $computer ->
        [here] Algunos archivos propios de { $fonso } se quedaron en este equipo
        [unnamed] Algunos archivos propios de { $fonso } se quedaron en el equipo anterior
       *[other] Algunos archivos propios de { $fonso } se quedaron en { $computer }
    }
fonso_folder_not_approved = { $fonso } espera a que apruebes su carpeta
fonso_folder_not_approved_more = { $waiting ->
        [1] El mensaje en espera se conserva.
       *[other] Se conservan todos los mensajes en espera ({ $waiting }).
    } En cuanto apruebes la carpeta en su proyecto, se enviará todo.
fonso_gets_no_messages = { $fonso } no recibe mensajes
fonso_gets_no_messages_more = El programa con el que funciona el chat los rechaza una y otra vez. { $waiting ->
        [1] Se conserva el mensaje en espera y se volverá a intentar el envío.
       *[other] Se conservan todos los mensajes en espera ({ $waiting }) y se volverá a intentar el envío.
    }
fonso_messages_on_hold = Los mensajes para { $fonso } están retenidos
fonso_messages_on_hold_more = El programa con el que funciona el chat los rechazó, y volver a intentarlo no sirve. { $waiting ->
        [1] El mensaje en espera se conserva.
       *[other] Se conservan todos los mensajes en espera ({ $waiting }).
    } Todo se enviará cuando el chat se configure de nuevo, por ejemplo, cuando { $fonso } cambie a otro programa.
fonso_needs_sign_in = { $fonso } necesita que inicies sesión
fonso_needs_sign_in_more = { $computer ->
        [here] El modelo es de { $company }, y en este equipo nadie ha iniciado sesión en { $company }.
        [unnamed] El modelo es de { $company }, y en ese equipo nadie ha iniciado sesión en { $company }.
       *[other] El modelo es de { $company }, y en { $computer } nadie ha iniciado sesión en { $company }.
    } Inicia sesión o elige otro modelo. Los mensajes esperan hasta entonces.
fonso_needs_spending_check = { $fonso } espera que se compruebe otra vez el coste
fonso_needs_spending_check_more = La aprobación anterior ya no vale para este trabajo, así que no se envió nada. Escribe a { $fonso } para continuar. Entonces se comprobará otra vez el coste.
fonso_runs_again = { $fonso } vuelve a funcionar y los mensajes en espera se están enviando
fonso_turns_fail = { $count ->
        [1] { $fonso } no puede responder: la última respuesta terminó con un error
        [many] { $fonso } no puede responder: las últimas { $count } de respuestas terminaron con un error
   *[other] { $fonso } no puede responder: las últimas { $count } respuestas terminaron con un error
    }
fonso_turns_fail_more = Inicio: { $since }. Los mensajes esperan hasta que una respuesta vuelva a funcionar.
fonso_waits_for_answer = { $fonso } lleva { $waited } esperando tu respuesta
fonso_waits_for_module = { $fonso } espera a «{ $module }», que no has permitido en sus chats
fonso_waits_for_module_more = Permítelo allí o dale otra «persona» a { $fonso }.
fonso_without_account = { $fonso } no puede funcionar porque no hay ninguna cuenta libre para su modelo
fonso_without_account_more = Los mensajes se conservan y se enviarán en cuanto quede libre una cuenta o cuando elijas otro modelo.
fonsos_reported_elsewhere = { $computer ->
        [here] Varios Fonsos de este equipo se detectaron a la vez en otro
        [unnamed] Varios Fonsos de un equipo se detectaron a la vez en otro
       *[other] Varios Fonsos de { $computer } se detectaron a la vez en otro equipo
    }
fonsos_reported_elsewhere_more = No es un traslado normal, así que no se cerró ninguno de sus chats. Mira en la página de cada uno dónde funciona. Si alguno se ha trasladado de verdad, reinicia «{ -agent-coordination }» cuando termine el traslado.
fonsos_without_chat = { $fonsos ->
        [one] { $fonsos } no puede responder porque se incorporó después de ese momento. Jubila a este Fonso y vuelve a contratarlo.
       *[other] { $fonsos } no pueden responder porque se incorporaron después de ese momento. Jubílalos y vuelve a contratarlos.
    }
hire_again_approve = ¿Contratar a { $name } aunque haya cambiado lo que instala la «persona»?
hire_changed = Lo que instala la «persona» cambió después de tu primera aprobación, así que la contratación espera una nueva.
hire_fonso = ¿Contratar un nuevo Fonso llamado { $name }?
hire_lives_on = El nuevo Fonso trabajará en { $on }, el equipo del Fonso que lo propone.
hire_model = Modelo: { $model }.
hire_persona = «Persona»: { $persona }.
hire_program = Programa: { $program }.
hire_purpose = Finalidad:
hire_starts_in = Empieza en la carpeta { $folder }.
hire_tag = Etiqueta: { $tag }.
hire_workspace_head = ¿Contratar un nuevo responsable del espacio de trabajo llamado { $name }?
hook_answer_add = Puede leer las respuestas del modelo y añadirles texto.
hook_answer_read = Puede leer las respuestas del modelo.
hook_call_ask = Puede preguntarte antes de que se ejecute una llamada a una herramienta.
hook_call_change = Puede modificar una llamada a una herramienta antes de que se ejecute.
hook_call_stop = Puede detener una llamada a una herramienta antes de que se ejecute.
hook_message_add = Puede leer tus mensajes y añadirles texto.
hook_message_change = Puede leer tus mensajes y modificarlos antes de que el modelo los vea.
hook_message_read = Puede leer tus mensajes.
hook_new = Nuevo:
hook_only_count = { $count ->
        [one] Solo para { $count } herramienta.
        [many] Solo para { $count } de herramientas.
   *[other] Solo para { $count } herramientas.
    }
hook_only_tools = Solo para { $tools }.
hook_result_add = Puede leer los resultados de las herramientas y añadirles texto.
hook_result_change = Puede leer los resultados de las herramientas y modificarlos antes de que los vea el modelo o un programa.
hook_result_read = Puede leer los resultados de las herramientas.
hook_tools = { $what ->
        [call_stop] Herramientas cuyas llamadas puede detener
        [call_ask] Herramientas sobre cuyas llamadas puede preguntarte
        [call_change] Herramientas cuyas llamadas puede modificar
        [result_change] Herramientas cuyos resultados puede leer y modificar
        [result_add] Herramientas cuyos resultados puede leer y a los que puede añadir texto
       *[result_read] Herramientas cuyos resultados puede leer
    }
hook_until_removed = Este permiso vale para todos tus Fonsos en { $on } y para el trabajo que encargan, hasta que lo revoques en la página «Permisos».
hook_waits_calls = Si el módulo no está en marcha, estas llamadas a herramientas no se ejecutan.
hook_waits_messages = Si el módulo no está en marcha, tus mensajes no se pueden enviar.
hook_waits_results = Si el módulo no está en marcha, el modelo no recibe los resultados de estas herramientas.
import_brought_nothing = { $chats ->
        [0] No se pudieron traer los recuerdos y las notas de tus proyectos
        [1] No se pudo traer el chat
        [many] No se trajo ninguno de los { $chats } de chats
   *[other] No se trajo ninguno de los { $chats } chats
    }
import_brought_nothing_more = { $again ->
        [yes] Mira en la importación qué la detuvo y vuelve a intentarlo.
       *[no] Mira en la importación qué la detuvo.
    }
import_finished = { $computer ->
        [here] { $chats ->
            [0] Ya están aquí los recuerdos y las notas de tus proyectos
            [1] El chat ya está aquí
            [many] Los { $chats } de chats ya están aquí
           *[other] Los { $chats } chats ya están aquí
        }
        [unnamed] { $chats ->
            [0] Se han traído los recuerdos y las notas de tus proyectos
            [1] Se ha traído el chat
            [many] Se han traído los { $chats } de chats
           *[other] Se han traído los { $chats } chats
        }
       *[other] { $chats ->
            [0] Ya están en { $computer } los recuerdos y las notas de tus proyectos
            [1] El chat ya está en { $computer }
            [many] Los { $chats } de chats ya están en { $computer }
           *[other] Los { $chats } chats ya están en { $computer }
        }
    }
import_finished_in_part = Chats importados: { $ready } de { $chats }
import_finished_in_part_more = { $again ->
        [yes] Mira en la importación qué detuvo los demás y vuelve a intentarlo con ellos.
       *[no] Mira en la importación qué detuvo los demás.
    }
import_finished_more = Todos los Fonsos de estos proyectos pueden usar esos recuerdos y notas.
import_long_chats = Un chat largo puede tardar unos minutos en mostrar todos sus mensajes.
import_projects_failed = { $projects ->
        [1] No se pudieron traer los recuerdos y las notas de un proyecto.
        [many] No se pudieron traer los recuerdos y las notas de { $projects } de proyectos.
   *[other] No se pudieron traer los recuerdos y las notas de { $projects } proyectos.
    }
import_projects_in_part = Proyectos con recuerdos y notas importados: { $ready } de { $projects }
import_projects_missing = { $computer ->
        [here] { $chats ->
            [1] El chat ya está aquí, pero falta algo
            [many] Los { $chats } de chats ya están aquí, pero falta algo
           *[other] Los { $chats } chats ya están aquí, pero falta algo
        }
        [unnamed] { $chats ->
            [1] Se ha traído el chat, pero falta algo
            [many] Se han traído los { $chats } de chats, pero falta algo
           *[other] Se han traído los { $chats } chats, pero falta algo
        }
       *[other] { $chats ->
            [1] El chat ya está en { $computer }, pero falta algo
            [many] Los { $chats } de chats ya están en { $computer }, pero falta algo
           *[other] Los { $chats } chats ya están en { $computer }, pero falta algo
        }
    }
import_see_why = { $again ->
        [yes] Mira en la importación el motivo y vuelve a intentarlo allí.
       *[no] Mira en la importación el motivo.
    }
install_persona = «Persona» { $name } { $version }:
install_persona_needed = «Persona» { $name } { $version }, en la que se basa otra:
install_role = Rol para agentes auxiliares { $name } { $version }:
install_skill = Habilidad { $name } { $version }:
message_delivered_late = Tu mensaje a { $fonso } al final sí llegó
message_delivered_late_more = { $computer ->
        [here] { $to ->
            [missing] El otro equipo lo aceptó a tiempo, pero este equipo no se ha enterado hasta ahora.
            [unnamed] El otro equipo lo aceptó a tiempo, pero este equipo no se ha enterado hasta ahora.
           *[other] { $to } lo aceptó a tiempo, pero este equipo no se ha enterado hasta ahora.
        }
        [unnamed] { $to ->
            [missing] El otro equipo lo aceptó a tiempo, pero el equipo que lo reenvió no se ha enterado hasta ahora.
            [unnamed] El otro equipo lo aceptó a tiempo, pero el equipo que lo reenvió no se ha enterado hasta ahora.
           *[other] { $to } lo aceptó a tiempo, pero el equipo que lo reenvió no se ha enterado hasta ahora.
        }
       *[other] { $to ->
            [missing] El otro equipo lo aceptó a tiempo, pero { $computer } no se ha enterado hasta ahora.
            [unnamed] El otro equipo lo aceptó a tiempo, pero { $computer } no se ha enterado hasta ahora.
           *[other] { $to } lo aceptó a tiempo, pero { $computer } no se ha enterado hasta ahora.
        }
    } No lo envíes otra vez.
message_not_delivered = Tu mensaje no llegó a { $fonso }
message_not_delivered_file = { $to ->
        [missing] { $fonso } funciona en otro equipo, y un mensaje con un archivo todavía no se puede reenviar allí.
        [unnamed] { $fonso } funciona en otro equipo, y un mensaje con un archivo todavía no se puede reenviar allí.
       *[other] { $fonso } funciona en { $to }, y un mensaje con un archivo todavía no se puede reenviar allí.
    } Envíalo mejor en el chat de { $fonso } en Alfonso.
message_not_delivered_long = { $to ->
        [missing] { $fonso } funciona en otro equipo, y tu mensaje es demasiado largo para reenviarlo allí.
        [unnamed] { $fonso } funciona en otro equipo, y tu mensaje es demasiado largo para reenviarlo allí.
       *[other] { $fonso } funciona en { $to }, y tu mensaje es demasiado largo para reenviarlo allí.
    } Divídelo o envíalo en el chat de { $fonso } en Alfonso.
message_not_delivered_offline = { $to ->
        [missing] { $fonso } funciona en otro equipo, y ese equipo lleva { $waited } sin estar disponible.
        [unnamed] { $fonso } funciona en otro equipo, y ese equipo lleva { $waited } sin estar disponible.
       *[other] { $fonso } funciona en { $to }, y ese equipo lleva { $waited } sin estar disponible.
    } Vuelve a enviar tu mensaje cuando { $to ->
        [missing] ese equipo
        [unnamed] ese equipo
       *[other] { $to }
    } esté encendido.
module = Módulo
module_as_before_until_answer = Hasta que respondas, «{ $module }» solo hace lo que permitiste antes.
module_unused_until_answer = Hasta que respondas, «{ $module }» no se usa en ningún chat.
move_unconfirmed = { $to ->
        [missing] El traslado de { $fonso } a otro equipo no ha terminado
        [unnamed] El traslado de { $fonso } a otro equipo no ha terminado
       *[other] El traslado de { $fonso } a { $to } no ha terminado
    }
move_unconfirmed_more = El Fonso ya funciona allí, pero ese equipo aún no ha confirmado que tiene todos los datos. { $computer ->
        [here] La copia de aquí se queda como está.
        [unnamed] La copia del equipo anterior se queda como está.
       *[other] La copia de { $computer } se queda como está.
    }
program = Programa
program_takes_no_messages = A «{ $module }» no le llegan los mensajes
program_takes_no_messages_more = { $fonsos ->
        [one] { $fonsos } lleva { $stuck } sin recibir mensajes.
       *[other] { $fonsos } llevan { $stuck } sin recibir mensajes.
    } Los mensajes esperan y llegarán cuando el programa vuelva a funcionar.
project_folder_gone = Algunos chats se han quedado sin la carpeta de su proyecto
project_folder_gone_more = La carpeta { $folder } se quitó de su proyecto y ninguna otra ocupó su lugar. Los Fonsos y los chats rápidos que trabajaban allí esperan. Para que puedan continuar, vuelve a añadir esta carpeta al proyecto.
records_set_back = Los registros de { -cortexkit } son de un momento anterior
records_set_back_more = Falta lo que pasó entre estos dos momentos: { $from } y { $to }. Puede que se pierdan mensajes o lleguen dos veces y que trabajos terminados parezcan pendientes. Las preguntas que respondiste están abiertas de nuevo.
retire_fonso = ¿Jubilar al Fonso contratado { $fonso }?
retire_means = La jubilación es definitiva. El chat del Fonso se elimina, su trabajo se detiene y sus preguntas se cierran, así que guarda antes lo que aún necesites del chat.
room_copy_removed = { $computer ->
        [here] Se quitó de este equipo la copia de la sala «{ $room }» porque no se pudo reconstruir
        [unnamed] Se quitó de un equipo la copia de la sala «{ $room }» porque no se pudo reconstruir
       *[other] Se quitó de { $computer } la copia de la sala «{ $room }» porque no se pudo reconstruir
    }
room_flows_again = Los mensajes vuelven a circular.
room_gets_nothing = { $computer ->
        [here] Sala «{ $room }»: ya no llegan mensajes de tus otros equipos
        [unnamed] Sala «{ $room }»: a un equipo ya no le llegan mensajes de los otros
       *[other] Sala «{ $room }»: a { $computer } ya no le llegan mensajes de tus otros equipos
    }
room_holds_posts = La sala «{ $room }» retiene mensajes
room_holds_posts_more = Desde hace diez minutos no se sabe en qué equipo están algunos de los miembros. Los mensajes se enviarán en cuanto se sepa.
room_only_here = { $computer ->
        [here] La sala «{ $room }» sigue activa solo en este equipo, con todo su historial
        [unnamed] La sala «{ $room }» sigue activa solo en un equipo, con todo su historial
       *[other] La sala «{ $room }» sigue activa solo en { $computer }, con todo su historial
    }
room_only_here_more = Los mensajes nuevos de la sala ya no llegan a tus otros equipos.
room_partly_rebuilt = { $computer ->
        [here] La copia de la sala «{ $room }» solo se ha reconstruido en parte en este equipo
        [unnamed] La copia de la sala «{ $room }» solo se ha reconstruido en parte en un equipo
       *[other] La copia de la sala «{ $room }» solo se ha reconstruido en parte en { $computer }
    }
room_partly_rebuilt_more = { $before ->
        [missing] Mensajes recuperados: { $back }.
       *[other] Mensajes recuperados: { $back } de { $before }.
    } { $computer ->
        [here] Los demás ya no se pueden leer en este equipo.
        [unnamed] Los demás ya no se pueden leer en ese equipo.
       *[other] Los demás ya no se pueden leer en { $computer }.
    }
room_paused_damaged = La sala «{ $room }» está en pausa
room_paused_damaged_more = Un mensaje de otro equipo está dañado, y los siguientes esperan.
room_posts_carried = { $computer ->
        [here] Los mensajes que solo tenía este equipo ya están en tus otros equipos.
        [unnamed] Los mensajes que solo tenía ese equipo ya están en tus otros equipos.
       *[other] Los mensajes que solo tenía { $computer } ya están en tus otros equipos.
    }
room_rebuilt = { $computer ->
        [here] La copia de la sala «{ $room }» se ha reconstruido en este equipo
        [unnamed] La copia de la sala «{ $room }» se ha reconstruido en un equipo
       *[other] La copia de la sala «{ $room }» se ha reconstruido en { $computer }
    }
room_rebuilt_more = Contiene todos los mensajes que comparten tus equipos.
room_still_damaged = { $computer ->
        [here] La copia de la sala «{ $room }» sigue dañada en este equipo
        [unnamed] La copia de la sala «{ $room }» sigue dañada en un equipo
       *[other] La copia de la sala «{ $room }» sigue dañada en { $computer }
    }
room_still_damaged_more = { $computer ->
        [here] Los mensajes de aquí no han cambiado.
        [unnamed] Los mensajes de allí no han cambiado.
       *[other] Los mensajes de { $computer } no han cambiado.
    }
room_why = { $why ->
        [incomplete] Los otros equipos ya no tienen todos los mensajes necesarios para reconstruirla.
        [gap] En el historial compartido falta una parte, o dos equipos tienen versiones distintas de la misma sala.
        [unreadable] Un mensaje del historial compartido no se pudo abrir o guardar.
       *[not_received] El historial compartido llegó incompleto o ilegible.
    }
rooms_not_allowed = { $computer ->
        [here] Este equipo no tiene permiso para las salas compartidas
        [unnamed] Uno de tus equipos no tiene permiso para las salas compartidas
       *[other] { $computer } no tiene permiso para las salas compartidas
    }
rooms_not_allowed_more = Sus salas compartidas no reciben mensajes de los otros equipos.
rooms_paused_identity = { $computer ->
        [here] Las salas compartidas están en pausa en este equipo
        [unnamed] Las salas compartidas están en pausa en un equipo
       *[other] Las salas compartidas están en pausa en { $computer }
    }
rooms_paused_identity_more = { $computer ->
        [here] Las salas conocen este equipo con otra identidad.
        [unnamed] Las salas conocen ese equipo con otra identidad.
       *[other] Las salas conocen { $computer } con otra identidad.
    }
rooms_stuck = { $computer ->
        [here] Los mensajes de las salas compartidas no salen de este equipo
        [unnamed] Los mensajes de las salas compartidas no salen de uno de tus equipos
       *[other] Los mensajes de las salas compartidas no salen de { $computer }
    }
rooms_stuck_more = El próximo mensaje por enviar lo escribió otro equipo.
runs_scripts = Puede ejecutar estos scripts: { $scripts }
spend_limit_too_little_left = { $period ->
        [day] El siguiente paso puede superar lo que queda. Límite de gasto: { $limit } al día
        [month] El siguiente paso puede superar lo que queda. Límite de gasto: { $limit } al mes
       *[other] El siguiente paso puede superar lo que queda. Límite de gasto: { $limit } por periodo
    }
spend_limit_too_little_left_more = { $covers ->
        [everything] El límite cuenta todo el trabajo de pago.
        [fonso] { $name ->
            [missing] El límite cuenta lo que gasta uno de tus Fonsos.
           *[other] El límite cuenta lo que gasta el Fonso { $name }.
        }
        [project] { $name ->
            [missing] El límite cuenta lo que gasta uno de tus proyectos.
           *[other] El límite cuenta lo que gasta el proyecto { $name }.
        }
        [sign_in] { $name ->
            [missing] El límite cuenta lo que se gasta con una de tus cuentas conectadas.
           *[other] El límite cuenta lo que se gasta con la sesión { $name }.
        }
       *[other] El límite cuenta una parte de tu trabajo de pago.
    } Restante: { $left }. Usado o reservado para trabajo en curso: { $used }. El trabajo continuará por sí solo cuando termine otro trabajo, cuando subas el límite o cuando el límite se renueve. Renovación: { $resets }.
spend_limit_used_up = { $period ->
        [day] Límite de gasto agotado: { $limit } al día
        [month] Límite de gasto agotado: { $limit } al mes
       *[other] Límite de gasto agotado: { $limit } por periodo
    }
spend_limit_used_up_more = { $covers ->
        [everything] El límite cuenta todo el trabajo de pago.
        [fonso] { $name ->
            [missing] El límite cuenta lo que gasta uno de tus Fonsos.
           *[other] El límite cuenta lo que gasta el Fonso { $name }.
        }
        [project] { $name ->
            [missing] El límite cuenta lo que gasta uno de tus proyectos.
           *[other] El límite cuenta lo que gasta el proyecto { $name }.
        }
        [sign_in] { $name ->
            [missing] El límite cuenta lo que se gasta con una de tus cuentas conectadas.
           *[other] El límite cuenta lo que se gasta con la sesión { $name }.
        }
       *[other] El límite cuenta una parte de tu trabajo de pago.
    } Usado o reservado para trabajo en curso: { $used }. El trabajo de pago se rechaza hasta que el límite se renueve o hasta que lo subas. Renovación: { $resets }.
turn_too_long = La última solicitud superó el máximo del modelo. Tokens aproximados de la solicitud: { $requested }. Máximo del modelo: { $window }.
turn_too_long_unknown = La última solicitud era más larga de lo que admite el modelo.
work_stuck = { $kind ->
        [worker] Un agente auxiliar de { $fonso } no avanza
        [research] Una investigación de { $fonso } no avanza
        [review] Una revisión de varios modelos para { $fonso } no avanza
       *[other] Un trabajo de { $fonso } no avanza
    }
work_stuck_more = No hubo ningún avance durante { $stuck }, y { $fonso } no lo resolvió después de dos alertas. Pregúntale a { $fonso } por ello.
work_waits_for_any_room = Hay trabajo esperando un modelo libre
work_waits_for_any_room_more = { $count ->
        [1] Hay una tarea en espera.
        [many] Hay { $count } de tareas en espera.
   *[other] Hay { $count } tareas en espera.
    } Inicio de la espera: { $since }. Todos los modelos que puede usar este trabajo están ocupados o han agotado su límite. Próximo intento: { $next }. El trabajo continuará por sí solo.
work_waits_for_room = Hay trabajo esperando a que { $model } quede libre
work_waits_for_room_more = { $count ->
        [1] Hay una tarea en espera.
        [many] Hay { $count } de tareas en espera.
   *[other] Hay { $count } tareas en espera.
    } Inicio de la espera: { $since }. Próximo intento: { $next }. El trabajo continuará por sí solo.
worker_folder_not_joined = La carpeta de un agente auxiliar de programación no está conectada al proyecto que se movió
worker_folder_not_joined_more = Todos los archivos siguen en { $folder }. Se vuelve a intentar automáticamente cada minuto. Si quieres repararlo tú, abre la carpeta nueva del proyecto en un terminal y ejecuta: git worktree repair
hook_removed_both = A partir de ahora, las llamadas a herramientas de tus Fonsos se ejecutan sin que este módulo las compruebe, y tus Fonsos ven tus mensajes y los resultados de las herramientas sin sus cambios.
hook_removed_changes = A partir de ahora, tus Fonsos ven tus mensajes y los resultados de las herramientas sin los cambios de este módulo.
hook_removed_checks = A partir de ahora, las llamadas a herramientas de tus Fonsos se ejecutan sin que este módulo las compruebe.
module_answer_faulty = El módulo «{ $module }» está en marcha, pero su descripción de lo que hace en los chats es incorrecta. Otra versión del módulo puede solucionarlo.
module_chats_go_on = Tus chats continúan, pero sin este módulo.
module_chats_wait = Los chats nuevos esperan hasta que eso cambie, o hasta que desactives el módulo o revoques su permiso en la página «Permisos». Los chats que ya están en marcha siguen como están.
module_denied = «{ $module }» no tiene permiso para actuar en tus chats.
module_denied_more = «{ $module }» no tiene permiso para hacer en tus chats más de lo que permitiste antes.
module_needs_newer = { $programs ->
        [broca] El módulo «{ $module }» necesita algo que «{ -model-runner }» no puede hacer. Una versión más reciente de «{ -model-runner }» o del módulo puede cambiarlo.
        [thalamus] El módulo «{ $module }» necesita algo que «{ -third-party-harnesses }» no puede hacer. Una versión más reciente de «{ -third-party-harnesses }» o del módulo puede cambiarlo.
       *[both] El módulo «{ $module }» necesita algo que «{ -model-runner }» y «{ -third-party-harnesses }» no pueden hacer. Unas versiones más recientes de ambos o del módulo pueden cambiarlo.
    }
module_not_answering = El módulo «{ $module }» está en marcha, pero no respondió la última vez que un chat le preguntó qué hace.
module_not_supported = { $programs ->
        [broca] «{ -model-runner }» no puede trabajar con módulos como «{ $module }». Una actualización de «{ -model-runner }» puede cambiarlo.
        [thalamus] «{ -third-party-harnesses }» no puede trabajar con módulos como «{ $module }». Una actualización de «{ -third-party-harnesses }» puede cambiarlo.
       *[both] «{ -model-runner }» y «{ -third-party-harnesses }» no pueden trabajar con módulos como «{ $module }». Una actualización de ambos puede cambiarlo.
    }
module_program_too_old = { $programs ->
        [broca] Lo que el módulo «{ $module }» hace en los chats necesita una versión más reciente de «{ -model-runner }».
        [thalamus] Lo que el módulo «{ $module }» hace en los chats necesita una versión más reciente de «{ -third-party-harnesses }».
       *[both] Lo que el módulo «{ $module }» hace en los chats necesita versiones más recientes de «{ -model-runner }» y «{ -third-party-harnesses }».
    }
module_refused_to_say = El módulo «{ $module }» está en marcha, pero se negó a decir qué hace en los chats.
your_chats = Tus chats

fonso_persona_missing = { $computer ->
        [here] La «persona» de { $fonso } ya no está instalada en este equipo.
        [unnamed] La «persona» de { $fonso } ya no está instalada en su equipo.
       *[other] La «persona» de { $fonso } ya no está instalada en { $computer }.
    }
fonso_persona_missing_more = { $fonso } sigue trabajando con las instrucciones y herramientas que tiene. Para hacer cambios, vuelve a instalar la «persona» desde el Catálogo o elige otra en la página de { $fonso }.
fonso_newest_chat = { $state ->
        [goes_on] { $fonso } sigue en su chat más reciente.
        [not_yet] { $fonso } todavía no puede seguir en su chat más reciente.
        [not_found] Aún no se ha encontrado el chat más reciente de { $fonso }.
        [not_known] { $fonso } todavía no puede seguir.
       *[newer_gone] { $fonso } se queda en su chat actual.
    }
fonso_newest_chat_more = { $state ->
        [goes_on] Al volver a un estado anterior, { -cortexkit } solo tenía constancia de un chat anterior de { $fonso }. Ya ha encontrado el más reciente y { $fonso } ha retomado el trabajo allí.
        [not_yet] { -cortexkit } volvió a un estado anterior. { $fonso } tiene que retomar su chat más reciente, pero el programa que lo lleva aún no puede reanudarlo. Los mensajes para { $fonso } quedan pendientes de entrega y { -cortexkit } sigue intentándolo.
        [not_found] Al volver a un estado anterior, { -cortexkit } solo tiene constancia de un chat anterior de { $fonso } que ya terminó. Los mensajes para { $fonso } quedan pendientes de entrega y { -cortexkit } vuelve a buscar cada hora. Si { $fonso } trabajó en otro de tus equipos, enciéndelo.
        [not_known] Al volver a un estado anterior, { -cortexkit } tiene que averiguar cuál es el chat más reciente de { $fonso }, pero el programa que puede indicárselo aún no responde. Los mensajes para { $fonso } quedan pendientes de entrega y { -cortexkit } sigue intentando obtener una respuesta.
       *[newer_gone] Elegiste el chat más reciente, pero ya no está. { $fonso } sigue en su chat actual.
    }
