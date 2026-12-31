cannot_read_data = «{ -model-catalog }» no tiene permiso para abrir sus datos, así que no hay modelos disponibles.
    .help = Comprueba que tu cuenta de usuario puede abrir y modificar esos archivos. Después, reinicia «{ -model-catalog }».
catalog_installing = «{ -model-catalog }» está comprobando y cargando el catálogo. Hasta que termine, no hay modelos disponibles.
    .help = Si tarda más de 15 minutos, reinicia «{ -model-catalog }».
catalog_problem = «{ -model-catalog }» encontró un problema en su catálogo. Lo sigue comprobando automáticamente.
    .help = Si sigue así, reinicia «{ -model-catalog }».
catalog_rechecking = «{ -model-catalog }» está comprobando de nuevo el catálogo. Tus modelos siguen disponibles.
    .help = Si tarda más de 15 minutos, reinicia «{ -model-catalog }».
catalog_reloaded = «{ -model-catalog }» encontró un error en sus datos y volvió a cargar el catálogo.
    .help = Comprueba que no falte ninguna de tus valoraciones.
catalog_trust_problem = «{ -model-catalog }» no pudo comprobar si su catálogo sigue siendo de confianza. Lo sigue intentando automáticamente.
    .help = Si sigue así, reinicia «{ -model-catalog }».
catalog_update_slow = La actualización del catálogo está tardando más de lo normal. Tus modelos siguen disponibles.
    .help = Si tarda más de 15 minutos, reinicia «{ -model-catalog }».
catalog_update_unusable = «{ -model-catalog }» no pudo usar la última actualización del catálogo. Lo sigue intentando automáticamente.
    .help = Si dura más de un día, mira si hay una versión más reciente.
catalog_withdrawn = Este catálogo se retiró por seguridad, así que no hay modelos disponibles. Cuando haya uno corregido, se cargará automáticamente.
checking = «{ -model-catalog }» está buscando modelos y precios nuevos. Los que ya tienes siguen disponibles.
checks_stopped = «{ -model-catalog }» ha dejado de buscar modelos y precios nuevos. Los que ya tienes siguen disponibles.
    .help = Reinicia «{ -model-catalog }».
clock_behind = { $computer ->
        [here] El reloj de este equipo va { $behind } atrasado, así que los precios nuevos pueden aplicarse aquí demasiado tarde.
        [unnamed] El reloj de un equipo va { $behind } atrasado, así que los precios nuevos pueden aplicarse allí demasiado tarde.
       *[other] El reloj de { $computer } va { $behind } atrasado, así que los precios nuevos pueden aplicarse allí demasiado tarde.
    }
    .help = Pon el reloj en hora.
clock_or_certificate_date = { $computer ->
        [here] «{ -model-catalog }» no puede conectarse. Es posible que la fecha o la hora de este equipo no sean correctas.
        [unnamed] «{ -model-catalog }» no puede conectarse. Es posible que la fecha o la hora de ese equipo no sean correctas.
       *[other] «{ -model-catalog }» no puede conectarse. Es posible que la fecha o la hora de { $computer } no sean correctas.
    }
    .help = Pon el reloj en hora. Después se conectará automáticamente.
connection_not_secure = «{ -model-catalog }» no puede establecer una conexión segura.
    .help = Si esta red tiene una página de inicio de sesión, ábrela en el navegador. En la red de una empresa, el departamento de informática puede ayudarte.
could_not_start = «{ -model-catalog }» no pudo iniciarse, así que no hay modelos disponibles.
    .help = Reinicia «{ -model-catalog }».
data_damaged = Es posible que los datos de «{ -model-catalog }» estén dañados.
    .help = Restaura una copia de seguridad o empieza con datos vacíos. El catálogo se vuelve a cargar automáticamente. De la copia solo se recuperan tus propias valoraciones, marcas y correcciones.
data_damaged_closed = Los datos de «{ -model-catalog }» están dañados, así que no hay modelos disponibles.
    .help = Restaura una copia de seguridad o empieza con datos vacíos. El catálogo se vuelve a cargar automáticamente. De la copia solo se recuperan tus propias valoraciones, marcas y correcciones.
data_from_newer_version = Los datos son de una versión de «{ -model-catalog }» más reciente que la versión en uso, así que no hay modelos disponibles.
    .help = Instala la versión más reciente.
data_wont_open = «{ -model-catalog }» no puede abrir sus datos en este momento, así que no hay modelos disponibles. Lo sigue intentando automáticamente.
    .help = Si sigue así, comprueba que quede espacio en el disco o reinicia el equipo.
disk_full = El disco está demasiado lleno para guardar modelos y precios nuevos.
    .help = Libera espacio. Después se volverá a intentar automáticamente.
disk_full_closed = El disco está lleno. Por eso «{ -model-catalog }» no puede iniciarse y no hay modelos disponibles.
    .help = Libera espacio. Se iniciará automáticamente en un minuto como máximo.
file_not_saved = «{ -model-catalog }» no puede guardar uno de sus archivos. Lo sigue intentando automáticamente.
    .help = Comprueba que tu cuenta de usuario puede modificar los archivos de su carpeta de datos.
first_catalog_loading = «{ -model-catalog }» está cargando el catálogo por primera vez. Los modelos suelen estar listos en menos de un minuto.
news_delayed = En este momento, las novedades sobre modelos y precios pueden llegar un poco más tarde a otras partes de CortexKit.
own_entries_not_backed_up = Es posible que en este momento no se haga copia de seguridad de tus propias valoraciones, marcas y correcciones.
    .help = Comprueba que quede espacio en el disco y que tu cuenta de usuario pueda modificar los archivos de «{ -model-catalog }». Después, reinicia «{ -model-catalog }».
price_history_delayed = Los modelos y precios actuales ya están aquí, pero falta el historial de precios. «{ -model-catalog }» lo sigue intentando automáticamente.
proxy_unreachable = «{ -model-catalog }» no puede pasar por el proxy de esta red.
    .help = Revisa la dirección del proxy en los ajustes. En la red de una empresa, el departamento de informática puede ayudarte.
restore_needs_update = Los datos de la copia de seguridad son de una versión más reciente de «{ -model-catalog }» y la versión en uso no puede usarlos. { -cortexkit } está volviendo a poner tus datos anteriores en su sitio.
    .help = Instala la versión más reciente y vuelve a intentar la restauración.
restore_not_confirmed = «{ -model-catalog }» ya usa los datos de la copia de seguridad, pero no puede terminar la restauración. Lo sigue intentando automáticamente.
    .help = Comprueba que tu cuenta de usuario puede modificar los archivos de «{ -model-catalog }».
restore_unreadable = «{ -model-catalog }» no puede usar los datos de la copia de seguridad. { -cortexkit } está volviendo a poner tus datos anteriores en su sitio.
server_answer_unusable = «{ -model-catalog }» no recibe una respuesta útil de su servidor. Lo sigue intentando automáticamente.
    .help = Si esta red tiene una página de inicio de sesión, ábrela en el navegador. Si no, solo tienes que esperar.
server_unreachable = «{ -model-catalog }» no puede conectar con su servidor. Lo sigue intentando automáticamente.
    .help = Comprueba tu conexión a internet. Si otros sitios web funcionan, solo tienes que esperar.
starting = «{ -model-catalog }» se está iniciando. Los modelos estarán disponibles en un momento.
vault_locked = La «{ -credential-vault }» está bloqueada, así que «{ -model-catalog }» no puede comprobar su catálogo y no ofrece ningún modelo.
    .help = { $computer ->
        [here] Inicia sesión en este equipo o desbloquea la bóveda. Después, los modelos vuelven por sí solos.
        [unnamed] Inicia sesión en ese equipo o desbloquea la bóveda. Después, los modelos vuelven por sí solos.
       *[other] Inicia sesión en { $computer } o desbloquea la bóveda. Después, los modelos vuelven por sí solos.
    }
vault_not_answering = «{ -model-catalog }» espera a la «{ -credential-vault }». Hasta que la bóveda responda, el catálogo no ofrece ningún modelo.
    .help = Si sigue así, reinicia «{ -credential-vault }» o el equipo.
