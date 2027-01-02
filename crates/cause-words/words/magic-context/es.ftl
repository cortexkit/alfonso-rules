memories_unreadable = Los recuerdos no se pueden leer en este momento.
    .help = Vuelve a intentarlo en un momento. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
chats_unreadable = Los datos de este chat no se pueden leer en este momento.
    .help = Vuelve a intentarlo en un momento. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
search_unreadable = En este momento no se puede buscar en los mensajes de este chat.
    .help = Vuelve a intentarlo en un momento. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
messages_lost = No se puede buscar en algunos mensajes antiguos de este chat porque su copia guardada no se puede leer.
chat_ready_with_next_message = Esto aparecerá después del próximo mensaje del chat.
    .help = Envía un mensaje en el chat para ver esto.
chat_not_started = Esto aparecerá después de la próxima respuesta del chat.
    .help = Envía un mensaje en el chat para ver esto.
project_without_chats = { $project ->
        [missing] Ningún chat de este proyecto ha usado aún «{ -context-and-memory-manager }».
        [unnamed] Ningún chat de este proyecto ha usado aún «{ -context-and-memory-manager }».
       *[other] Ningún chat de { $project } ha usado aún «{ -context-and-memory-manager }».
    }
memory_gone = Este recuerdo ya no está disponible.
summary_gone = Este resumen ya no está disponible.
chat_unknown = «{ -context-and-memory-manager }» no conoce este chat.
    .help = Esto no afecta al chat en sí.
chat_not_unique = Dos chats tienen el mismo ID, así que no se puede mostrar ninguno de los dos. El error es nuestro, y no hay nada que puedas hacer.
    .help = Tus chats funcionan como antes.
head_changed_meanwhile = El contexto de este chat ha cambiado mientras tanto.
    .help = Vuelve a abrirlo para verlo como está ahora.
answer_too_large = Esto es demasiado grande para mostrarlo.
chat_being_deleted = Este chat se está eliminando.
function_unknown = La versión en uso de «{ -context-and-memory-manager }» todavía no puede hacer eso.
    .help = Actualiza «{ -context-and-memory-manager }».
store_unreadable = { $computer ->
        [here] «{ -context-and-memory-manager }» no pudo leer sus datos de la copia de seguridad, así que aquí todo sigue como estaba antes.
        [unnamed] «{ -context-and-memory-manager }» no pudo leer sus datos de la copia de seguridad, así que en ese equipo todo sigue como estaba antes.
       *[other] «{ -context-and-memory-manager }» no pudo leer sus datos de la copia de seguridad, así que en { $computer } todo sigue como estaba antes.
    }
    .help = Prueba con otra copia de seguridad.
kept_not_written = { $computer ->
        [here] «{ -context-and-memory-manager }» no pudo añadir a la copia de seguridad lo que has hecho en este equipo, así que aquí todo sigue como estaba antes.
        [unnamed] «{ -context-and-memory-manager }» no pudo añadir a la copia de seguridad lo que has hecho en ese equipo, así que allí todo sigue como estaba antes.
       *[other] «{ -context-and-memory-manager }» no pudo añadir a la copia de seguridad lo que has hecho en { $computer }, así que allí todo sigue como estaba antes.
    }
    .help = Vuelve a intentarlo. Si sigue así, deja que { -cortexkit } se revise a sí mismo.
fonso_not_made_here = { $computer ->
        [here] Un Fonso que ahora vive en este equipo perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
        [unnamed] Un Fonso que ahora vive en ese equipo perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
       *[other] Un Fonso que ahora vive en { $computer } perdería datos más recientes con esta copia de seguridad, así que no se ha cambiado nada.
    }
    .help = Restaura la copia de seguridad en otro equipo, o traslada primero este Fonso a otro equipo.
summary_without_model = Ningún modelo de IA puede resumir este chat en este momento.
summary_approval_changed = El precio o la cuenta para el resumen de este chat cambió después de comprobar tu límite de gasto.
    .help = El límite se vuelve a comprobar para el próximo resumen.
summary_totals_missing = Los resúmenes de este chat están en espera porque no se pudo comprobar lo que has gastado en tus otros equipos.
    .help = Se vuelve a intentar cada pocos minutos.
database_damaged = { $computer ->
        [here] Una base de datos de «{ -context-and-memory-manager }» está dañada, así que los chats de este equipo no pueden continuar.
        [unnamed] Una base de datos de «{ -context-and-memory-manager }» está dañada, así que los chats de ese equipo no pueden continuar.
       *[other] Una base de datos de «{ -context-and-memory-manager }» está dañada, así que los chats de { $computer } no pueden continuar.
    }
    .help = Elige una copia de seguridad. Si no tienes ninguna, envía un informe de diagnóstico. No elimines el archivo: quizá aún se pueda recuperar su contenido.
database_missing = { $computer ->
        [here] No se encuentra la base de datos con tus recuerdos, notas y resúmenes (mc.db), así que los chats de este equipo no pueden continuar.
        [unnamed] No se encuentra la base de datos con tus recuerdos, notas y resúmenes (mc.db), así que los chats de ese equipo no pueden continuar.
       *[other] No se encuentra la base de datos con tus recuerdos, notas y resúmenes (mc.db), así que los chats de { $computer } no pueden continuar.
    }
    .help = Si moviste el archivo, vuelve a ponerlo en su sitio. De lo contrario, elige una copia de seguridad. Si no tienes ninguna, envía un informe de diagnóstico.
